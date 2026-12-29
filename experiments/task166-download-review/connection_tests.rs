// SPDX-License-Identifier: Apache-2.0
// Same-account disposable Unix sockets only. Never prepare a device operation.

fn connection_endpoint(
    remaining: Duration,
) -> (
    SuccessorFixture,
    crate::macos_service::review_endpoint::Endpoint,
    crate::operator_connection::review_channel::Cancellation,
    String,
) {
    use crate::{
        macos_service::review_endpoint::Endpoint, operator_connection::review_channel::Cancellation,
    };
    let (fixture, lease, material, policy, digest) = device_before_material(true, 0);
    let cancellation = Cancellation::default();
    let endpoint = Endpoint::fixture(
        fixture.directory.path(),
        lease,
        material,
        policy,
        cancellation.clone(),
        Instant::now() + remaining,
    )
    .unwrap();
    (fixture, endpoint, cancellation, digest)
}

fn connection_sources(fixture: &SuccessorFixture) -> Vec<Vec<u8>> {
    [
        "replacement-selection.json",
        "replacement-host.json",
        "replacement-material.json",
        "replacement.knxprod",
        "service-manifest.json",
        "write-plan.json",
    ]
    .map(|name| std::fs::read(fixture.directory.path().join(name)).unwrap())
    .into()
}

fn connection_no_operation(fixture: &SuccessorFixture) {
    use std::os::unix::net::UnixStream;
    let socket = fixture.directory.path().join("replacement.sock");
    assert!(socket.exists(), "retain the endpoint without unlinking");
    assert!(UnixStream::connect(socket).is_err(), "one admission only");
    assert_eq!(
        std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    fixture.unchanged();
}

#[test]
fn replacement_connection_probe_matches_fresh_proof_without_changing_protected_store() {
    use crate::operator_browser::review_client::connection_probe;
    use std::os::unix::fs::MetadataExt;
    let mut correlations = std::collections::BTreeSet::new();
    for _ in 0..2 {
        let (fixture, endpoint, _, digest) = connection_endpoint(Duration::from_secs(5));
        let sources = connection_sources(&fixture);
        let path = fixture.directory.path().join("replacement.sock");
        let before = std::fs::symlink_metadata(&path).unwrap();
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
        std::thread::scope(|threads| {
            let client = threads.spawn(|| {
                connection_probe::fixture(
                    fixture.directory.path(),
                    Instant::now() + Duration::from_secs(5),
                    false,
                )
            });
            let host = endpoint.probe().unwrap();
            let operator = client.join().unwrap().unwrap();
            assert_eq!(host, operator);
            assert_eq!(host.proposal_sha256, digest);
            assert_eq!(host.correlation.len(), 64);
            assert!(
                host.correlation
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            );
            assert!(host.correlation.bytes().any(|b| b != b'0'));
            assert!(correlations.insert(host.correlation));
        });
        let after = std::fs::symlink_metadata(&path).unwrap();
        assert_eq!((before.dev(), before.ino()), (after.dev(), after.ino()));
        assert_eq!(connection_sources(&fixture), sources);
        connection_no_operation(&fixture);
    }
}

#[test]
fn replacement_connection_probe_refuses_rehearsal_and_untrusted_service() {
    use crate::{
        macos_service::review_endpoint::{Endpoint, Error},
        operator_browser::{Error as ClientError, review_client::connection_probe},
    };
    use std::os::unix::net::UnixListener;
    let (fixture, lease, material, policy, _) = device_before_material(false, 0);
    let deadline = Instant::now() + Duration::from_secs(5);
    let endpoint = Endpoint::fixture(
        fixture.directory.path(),
        lease,
        material,
        policy,
        Default::default(),
        deadline,
    )
    .unwrap();
    assert_eq!(endpoint.probe(), Err(Error::Policy));
    connection_no_operation(&fixture);

    let directory = private_journal_directory();
    let decoy = UnixListener::bind(directory.path().join("replacement.sock")).unwrap();
    decoy.set_nonblocking(true).unwrap();
    let denied = connection_probe::fixture(directory.path(), deadline, true);
    assert_eq!(denied, Err(ClientError::ServiceUnavailable));
    let (stream, _) = decoy.accept().unwrap();
    assert_endpoint_eof(stream);
}

#[test]
fn replacement_connection_probe_refuses_stale_names_and_property_fallback() {
    use crate::operator_browser::review_client::connection_probe;
    use std::os::unix::net::UnixListener;
    let directory = private_journal_directory();
    let decoy = UnixListener::bind(directory.path().join("operator.sock")).unwrap();
    decoy.set_nonblocking(true).unwrap();
    for stale in [false, true] {
        let path = directory.path().join("replacement.sock");
        if stale {
            std::fs::write(&path, b"retained stale name").unwrap();
        }
        assert!(
            connection_probe::fixture(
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
        if stale {
            assert_eq!(std::fs::read(path).unwrap(), b"retained stale name");
        }
    }
}

#[test]
fn replacement_connection_probe_refuses_malformed_and_crossed_commands() {
    use std::{io::Write, net::Shutdown, os::unix::net::UnixStream};
    for case in [
        "review_to_probe",
        "probe_to_review",
        "duplicate_key",
        "oversized",
        "missing_half_close",
        "extra_field",
        "invalid_correlation",
        "uppercase",
        "trailing_frame",
    ] {
        let (fixture, endpoint, _, _) = connection_endpoint(Duration::from_secs(3));
        let sources = connection_sources(&fixture);
        let mut value = serde_json::json!({"schema":1,"operation":"check_replacement_connection","correlation":"a".repeat(64)});
        match case {
            "review_to_probe" => {
                value = serde_json::json!({"schema":1,"operation":"begin_replacement"})
            }
            "extra_field" => value["proposal_sha256"] = "b".repeat(64).into(),
            "invalid_correlation" => value["correlation"] = "0".repeat(64).into(),
            "uppercase" => value["correlation"] = "A".repeat(64).into(),
            _ => {}
        }
        let mut body = serde_json::to_vec(&value).unwrap();
        if case == "oversized" {
            body.resize(513, b' ');
        }
        if case == "duplicate_key" {
            body = String::from_utf8(body)
                .unwrap()
                .replacen('{', "{\"schema\":1,", 1)
                .into_bytes();
        }
        let mut client =
            UnixStream::connect(fixture.directory.path().join("replacement.sock")).unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let mut frame = (body.len() as u32).to_be_bytes().to_vec();
        frame.extend_from_slice(&body);
        if case == "trailing_frame" {
            frame.extend_from_within(..);
        }
        client.write_all(&frame).unwrap();
        if case != "missing_half_close" {
            client.shutdown(Shutdown::Write).unwrap();
        }
        if case == "probe_to_review" {
            assert!(
                endpoint.admit().is_err(),
                "probe cannot produce a review handler"
            );
        } else {
            assert!(endpoint.probe().is_err(), "{case}");
        }
        assert_endpoint_eof(client);
        assert_eq!(connection_sources(&fixture), sources);
        connection_no_operation(&fixture);
    }
}

#[test]
fn replacement_connection_probe_rechecks_paused_frame_policy_cancel_and_deadline() {
    use std::{io::Write, net::Shutdown, os::unix::net::UnixStream};
    for case in ["host", "selection", "socket_mode", "cancelled", "deadline"] {
        let remaining = Duration::from_millis(if case == "deadline" { 1500 } else { 5000 });
        let (fixture, mut endpoint, cancellation, _) = connection_endpoint(remaining);
        let (signal, reading) = std::sync::mpsc::sync_channel(1);
        endpoint.before_frame = Some(signal);
        let path = fixture.directory.path().join("replacement.sock");
        let mut client = UnixStream::connect(&path).unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let body = serde_json::to_vec(&serde_json::json!({"schema":1,"operation":"check_replacement_connection","correlation":"a".repeat(64)})).unwrap();
        client
            .write_all(&(body.len() as u32).to_be_bytes())
            .unwrap();
        client.write_all(&body[..body.len() - 1]).unwrap();
        let result = std::thread::scope(|threads| {
            let _cancel_on_failure = EndpointTestCancellation(cancellation.clone());
            let host = threads.spawn(move || endpoint.probe());
            reading.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
            match case {
                "host" | "selection" => {
                    let name = if case == "host" {
                        "replacement-host.json"
                    } else {
                        "replacement-selection.json"
                    };
                    let path = fixture.directory.path().join(name);
                    let mut bytes = std::fs::read(&path).unwrap();
                    bytes.push(b'\n');
                    std::fs::write(path, bytes).unwrap();
                }
                "socket_mode" => {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap()
                }
                "cancelled" => cancellation.cancel(),
                "deadline" => std::thread::sleep(Duration::from_millis(1600)),
                _ => unreachable!(),
            }
            let _ = client.write_all(&body[body.len() - 1..]);
            let _ = client.shutdown(Shutdown::Write);
            host.join().unwrap()
        });
        assert!(result.is_err(), "{case}");
        assert_endpoint_eof(client);
        connection_no_operation(&fixture);
    }
}
