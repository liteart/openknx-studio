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
        let directory = private_journal_directory();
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
        let directory = private_journal_directory();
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
