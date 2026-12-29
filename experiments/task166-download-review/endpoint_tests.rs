// SPDX-License-Identifier: Apache-2.0
// Temporary filesystem socket fixtures only. No installed endpoints or root peer.
// On macOS, setting a read timeout after the peer has closed can fail
// with EINVAL. Check EOF without changing a disconnected socket.
fn assert_endpoint_eof(stream: std::os::unix::net::UnixStream) {
    use nix::sys::socket::{MsgFlags, recv};
    use std::os::fd::AsRawFd;
    let deadline = Instant::now() + Duration::from_secs(1);
    loop {
        match recv(stream.as_raw_fd(), &mut [0], MsgFlags::MSG_DONTWAIT) {
            Ok(0) => break,
            Err(nix::errno::Errno::EAGAIN) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(1));
            }
            result => panic!("expected a closed connection without any frame, got {result:?}"),
        }
    }
}

#[test]
fn replacement_endpoint_client_rejects_nonroot_before_frame_and_never_falls_back() {
    use crate::operator_browser::review_client::{Client, REPLACEMENT_SOCKET};
    use std::os::unix::net::UnixListener;
    assert_eq!(
        REPLACEMENT_SOCKET,
        "/private/var/db/org.openknxstudio.operator/replacement.sock"
    );
    assert_eq!(
        std::path::Path::new(REPLACEMENT_SOCKET).parent().unwrap(),
        std::path::Path::new("/private/var/db/org.openknxstudio.operator")
    );
    assert_eq!(
        std::path::Path::new(REPLACEMENT_SOCKET)
            .file_name()
            .unwrap(),
        "replacement.sock"
    );
    let directory = private_journal_directory();
    let decoy = UnixListener::bind(directory.path().join("operator.sock")).unwrap();
    decoy.set_nonblocking(true).unwrap();
    assert!(
        Client::fixture_connect(
            directory.path(),
            Instant::now() + Duration::from_secs(1),
            false
        )
        .is_err()
    );
    assert_eq!(
        decoy.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    let replacement = UnixListener::bind(directory.path().join("replacement.sock")).unwrap();
    // Verify rejection before receipt of any request. A failed connect
    // must not strand the test in a blocking accept.
    replacement.set_nonblocking(true).unwrap();
    let result = Client::fixture_connect(
        directory.path(),
        Instant::now() + Duration::from_secs(1),
        true,
    );
    assert_eq!(
        result.err().unwrap(),
        crate::operator_browser::Error::ServiceUnavailable
    );
    let (stream, _) = replacement.accept().unwrap();
    assert_endpoint_eof(stream);
    assert_eq!(
        decoy.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn replacement_endpoint_stale_name_policy_cancel_and_expiry_never_replace_or_bind() {
    use crate::{
        macos_service::review_endpoint::{Endpoint, Error},
        operator_connection::review_channel::Cancellation,
    };
    use std::os::unix::fs::MetadataExt;
    for case in ["stale", "policy", "cancelled", "expired"] {
        let (fixture, lease, prepared, policy) = handler_material("127.0.0.1:1".parse().unwrap());
        let directory = &fixture.directory;
        let path = directory.path().join("replacement.sock");
        let cancellation = Cancellation::default();
        if case == "stale" {
            std::fs::write(&path, b"stale endpoint blocker").unwrap();
        }
        let before = std::fs::symlink_metadata(&path)
            .ok()
            .map(|meta| (meta.dev(), meta.ino()));
        if case == "cancelled" {
            cancellation.cancel();
        }
        let policy = if case == "policy" {
            crate::macos_peer::ExpectedOperator::same_account(policy.uid() + 1, policy.gid())
                .unwrap()
        } else {
            policy
        };
        let deadline = if case == "expired" {
            Instant::now()
        } else {
            Instant::now() + Duration::from_secs(1)
        };
        let error = Endpoint::fixture(
            directory.path(),
            lease,
            prepared,
            policy,
            cancellation,
            deadline,
        )
        .err()
        .unwrap();
        assert_eq!(
            error,
            match case {
                "stale" => Error::Endpoint,
                "policy" => Error::Policy,
                "cancelled" => Error::Cancelled,
                "expired" => Error::Expired,
                _ => unreachable!(),
            }
        );
        assert_eq!(
            std::fs::symlink_metadata(&path)
                .ok()
                .map(|meta| (meta.dev(), meta.ino())),
            before
        );
        if case == "stale" {
            assert_eq!(std::fs::read(path).unwrap(), b"stale endpoint blocker");
        }
        fixture.unchanged();
    }
}

#[test]
fn replacement_endpoint_first_admission_is_bounded_cancelled_and_single_use() {
    use crate::{
        macos_service::review_endpoint::{Endpoint, Error},
        operator_connection::{Error as AdmissionError, review_channel::Cancellation},
    };
    use std::{io::Write, os::unix::net::UnixStream};
    for case in [
        "timeout",
        "cancel_wait",
        "partial",
        "cancel_frame",
        "bad_begin",
        "changed",
    ] {
        let (fixture, lease, prepared, policy) = handler_material("127.0.0.1:1".parse().unwrap());
        let directory = &fixture.directory;
        let cancellation = Cancellation::default();
        let deadline = Instant::now()
            + if matches!(case, "timeout" | "partial") {
                Duration::from_millis(250)
            } else {
                Duration::from_secs(2)
            };
        let endpoint = Endpoint::fixture(
            directory.path(),
            lease,
            prepared,
            policy,
            cancellation.clone(),
            deadline,
        )
        .unwrap();
        let path = directory.path().join("replacement.sock");
        let mut client = if matches!(case, "partial" | "cancel_frame" | "bad_begin" | "changed") {
            Some(UnixStream::connect(&path).unwrap())
        } else {
            None
        };
        if case == "bad_begin" {
            let body = br#"{"schema":1,"operation":"begin_assertion"}"#;
            let stream = client.as_mut().unwrap();
            stream
                .write_all(&(body.len() as u32).to_be_bytes())
                .unwrap();
            stream.write_all(body).unwrap();
        }
        if case == "partial" {
            client.as_mut().unwrap().write_all(&[0]).unwrap();
        }
        if case == "changed" {
            let material = fixture.directory.path().join("replacement-material.json");
            let mut bytes = std::fs::read(&material).unwrap();
            bytes.push(b'\n');
            std::fs::write(material, bytes).unwrap();
        }
        let result = std::thread::scope(|threads| {
            let signal = threads.spawn(|| {
                if matches!(case, "cancel_wait" | "cancel_frame") {
                    std::thread::sleep(Duration::from_millis(20));
                    cancellation.cancel();
                }
            });
            let result = endpoint.admit().err().unwrap();
            signal.join().unwrap();
            result
        });
        assert_eq!(
            result,
            match case {
                "timeout" => Error::Expired,
                "cancel_wait" | "cancel_frame" => Error::Cancelled,
                "partial" => Error::Admission(AdmissionError::Timeout),
                "bad_begin" => Error::Admission(AdmissionError::InvalidRequest),
                "changed" => Error::Policy,
                _ => unreachable!(),
            }
        );
        if let Some(stream) = client {
            assert_endpoint_eof(stream);
        }
        assert!(path.exists(), "the endpoint is retained without unlinking");
        assert!(
            UnixStream::connect(&path).is_err(),
            "no second connection after any admission outcome"
        );
        assert_eq!(
            std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        fixture.unchanged();
    }
}

// Scope unwinding must interrupt a worker waiting for the withheld final byte.
// It cannot strand the test until a long operator admission lifetime expires.
struct EndpointTestCancellation(crate::operator_connection::review_channel::Cancellation);
impl Drop for EndpointTestCancellation {
    fn drop(&mut self) {
        self.0.cancel();
    }
}

#[test]
fn replacement_endpoint_rechecks_socket_acl_inputs_and_lock_after_complete_command() {
    use crate::{
        macos_service::review_endpoint::{Endpoint, Error},
        operator_connection::review_channel::Cancellation,
    };
    use exacl::{AclOption, getfacl, setfacl};
    use std::{
        fs::{self, OpenOptions},
        io::Write,
        os::unix::{
            fs::{FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt},
            net::{UnixListener, UnixStream},
        },
        sync::mpsc,
    };
    for case in ["acl", "socket", "host", "selection", "lock"] {
        let (fixture, lease, prepared, policy) = handler_material("127.0.0.1:1".parse().unwrap());
        let cancellation = Cancellation::default();
        let mut endpoint = Endpoint::fixture(
            fixture.directory.path(),
            lease,
            prepared,
            policy,
            cancellation.clone(),
            Instant::now() + Duration::from_secs(8),
        )
        .unwrap();
        let (before_frame, reading_frame) = mpsc::sync_channel(1);
        endpoint.before_frame = Some(before_frame);
        let path = fixture.directory.path().join("replacement.sock");
        let original_socket = fs::symlink_metadata(&path).unwrap();
        let original_stamp = (original_socket.dev(), original_socket.ino());
        let acl_options = Some(AclOption::SYMLINK_ACL | AclOption::NATIVE_ID);
        let original_acl = getfacl(&path, acl_options).unwrap();
        assert!(!original_acl.is_empty());
        let mut client = UnixStream::connect(&path).unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let command = br#"{"schema":1,"operation":"begin_replacement"}"#;
        client
            .write_all(&(command.len() as u32).to_be_bytes())
            .unwrap();
        client.write_all(&command[..command.len() - 1]).unwrap();
        let mut replacement_socket = None;
        let mut retained_input = None;
        let mut replacement_stamp = None;
        let result = std::thread::scope(|threads| {
            let _cancel_on_failure = EndpointTestCancellation(cancellation);
            let (finished, completed) = mpsc::sync_channel(1);
            let worker = threads.spawn(move || {
                // A legacy implementation might return a Handler here. Drop
                // it without running it, then fail the admission assertion.
                let result = endpoint.admit().err();
                let _ = finished.send(result);
            });
            reading_frame
                .recv_timeout(Duration::from_secs(3))
                .expect("admission did not reach the first-frame boundary");
            match case {
                "acl" => {
                    // Clearing the named-user grant retains owner mode 0600
                    // and permits this same-account fixture to finish sending.
                    setfacl(&[&path], &[], Some(AclOption::SYMLINK_ACL)).unwrap();
                    assert!(getfacl(&path, acl_options).unwrap().is_empty());
                    let meta = fs::symlink_metadata(&path).unwrap();
                    assert_eq!((meta.dev(), meta.ino()), original_stamp);
                    assert_eq!(meta.mode() & 0o7777, 0o600);
                }
                "socket" => {
                    // Retain the original node. The replacement has the exact
                    // same ACL and mode so inode substitution alone must fail.
                    fs::rename(
                        &path,
                        fixture.directory.path().join("replacement-original.sock"),
                    )
                    .unwrap();
                    let substituted = UnixListener::bind(&path).unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
                    setfacl(&[&path], &original_acl, Some(AclOption::SYMLINK_ACL)).unwrap();
                    substituted.set_nonblocking(true).unwrap();
                    let meta = fs::symlink_metadata(&path).unwrap();
                    let stamp = (meta.dev(), meta.ino());
                    assert_ne!(stamp, original_stamp);
                    assert_eq!(getfacl(&path, acl_options).unwrap(), original_acl);
                    replacement_stamp = Some(stamp);
                    replacement_socket = Some(substituted);
                }
                "host" | "selection" => {
                    let name = if case == "host" {
                        "replacement-host.json"
                    } else {
                        "replacement-selection.json"
                    };
                    let original = fixture.directory.path().join(name);
                    let bytes = fs::read(&original).unwrap();
                    let saved = fixture.directory.path().join(format!("retained-{name}"));
                    let mut file = OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o600)
                        .open(&saved)
                        .unwrap();
                    file.write_all(&bytes).unwrap();
                    file.sync_all().unwrap();
                    let mut changed = bytes.clone();
                    changed.push(b'\n');
                    fs::write(&original, &changed).unwrap();
                    retained_input = Some((original, changed, saved, bytes));
                }
                "lock" => {
                    let lock = fixture.directory.path().join("enrollment.lock");
                    let old = fs::symlink_metadata(&lock).unwrap();
                    let held = fixture.directory.path().join("enrollment-original.lock");
                    fs::rename(&lock, &held).unwrap();
                    let file = OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o600)
                        .open(&lock)
                        .unwrap();
                    file.sync_all().unwrap();
                    let new = file.metadata().unwrap();
                    assert_ne!((new.dev(), new.ino()), (old.dev(), old.ino()));
                    replacement_stamp = Some((new.dev(), new.ino()));
                    assert_eq!(fs::metadata(held).unwrap().ino(), old.ino());
                }
                _ => unreachable!(),
            }
            // Every mutation is now complete, after the pre-frame check and
            // before this valid command can become a complete first command.
            // Immediate rejection during the mutation is also fail-closed.
            // The endpoint result and absence of any response are checked below.
            let _ = client.write_all(&command[command.len() - 1..]);
            let result = completed
                .recv_timeout(Duration::from_secs(3))
                .expect("admission did not stop after the complete first command");
            worker.join().unwrap();
            result
        });
        assert_eq!(
            result,
            Some(if matches!(case, "acl" | "socket") {
                Error::Endpoint
            } else {
                Error::Policy
            })
        );
        assert_endpoint_eof(client);
        assert!(
            path.exists(),
            "failed admission must retain the endpoint evidence"
        );
        if case == "acl" {
            assert!(getfacl(&path, acl_options).unwrap().is_empty());
            let current = fs::symlink_metadata(&path).unwrap();
            assert_eq!((current.dev(), current.ino()), original_stamp);
        }
        if let Some(socket) = replacement_socket {
            assert_eq!(
                socket.accept().unwrap_err().kind(),
                std::io::ErrorKind::WouldBlock
            );
            let original =
                fs::symlink_metadata(fixture.directory.path().join("replacement-original.sock"))
                    .unwrap();
            assert!(original.file_type().is_socket());
            assert_eq!((original.dev(), original.ino()), original_stamp);
            let current = fs::symlink_metadata(&path).unwrap();
            assert_eq!(Some((current.dev(), current.ino())), replacement_stamp);
        } else {
            assert!(UnixStream::connect(&path).is_err());
        }
        if let Some((path, changed, saved, original)) = retained_input {
            assert_eq!(fs::read(path).unwrap(), changed);
            assert_eq!(fs::read(saved).unwrap(), original);
        }
        if case == "lock" {
            let current =
                fs::symlink_metadata(fixture.directory.path().join("enrollment.lock")).unwrap();
            assert_eq!(Some((current.dev(), current.ino())), replacement_stamp);
            assert!(
                fixture
                    .directory
                    .path()
                    .join("enrollment-original.lock")
                    .exists()
            );
        }
        assert_eq!(
            fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-execution/replacement-assertion.json")
                .exists()
        );
        fixture.unchanged();
    }
}

#[test]
fn replacement_endpoint_refuses_a_private_directory_outside_its_held_store() {
    use crate::{
        macos_service::review_endpoint::{Endpoint, Error},
        operator_connection::review_channel::Cancellation,
    };
    let (fixture, lease, prepared, policy) = handler_material("127.0.0.1:1".parse().unwrap());
    let other = private_journal_directory();
    let result = Endpoint::fixture(
        other.path(),
        lease,
        prepared,
        policy,
        Cancellation::default(),
        Instant::now() + Duration::from_secs(2),
    )
    .err();
    assert_eq!(result, Some(Error::Directory));
    assert!(!other.path().join("replacement.sock").exists());
    assert!(!fixture.directory.path().join("replacement.sock").exists());
    fixture.unchanged();
}
