// SPDX-License-Identifier: Apache-2.0
// Rehearsal only. Both accounts are emulated in one private test process.

#[test]
fn journal_transfer_rejects_crossed_requests_and_wrong_proposals_before_review() {
    use crate::operator_browser::review_client::capture;
    use std::{io::Write, os::unix::net::UnixStream};
    for case in [
        "ordinary",
        "probe",
        "wrong",
        "extra",
        "to_review",
        "to_probe",
    ] {
        let (fixture, endpoint, _, proposal) = connection_endpoint(Duration::from_secs(8));
        let mut request = capture::command(&proposal);
        match case {
            "ordinary" => request = serde_json::json!({"schema":1,"operation":"begin_replacement"}),
            "probe" => {
                request = serde_json::json!({"schema":1,"operation":"check_replacement_connection","correlation":"a".repeat(64)})
            }
            "wrong" => request["proposal_sha256"] = "b".repeat(64).into(),
            "extra" => request["path"] = "unsupported".into(),
            _ => {}
        }
        let mut client =
            UnixStream::connect(fixture.directory.path().join("replacement.sock")).unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let body = serde_json::to_vec(&request).unwrap();
        client
            .write_all(&(body.len() as u32).to_be_bytes())
            .unwrap();
        client.write_all(&body).unwrap();
        let refused = match case {
            "to_review" => endpoint.admit().is_err(),
            "to_probe" => endpoint.probe().is_err(),
            _ => endpoint.capture().is_err(),
        };
        assert!(refused, "{case}");
        assert_endpoint_eof(client);
        connection_no_operation(&fixture);
    }
}

#[test]
fn journal_transfer_stops_after_admission_before_any_device_contact() {
    use crate::{
        macos_service::foreground::{Failure, deliver},
        operator_browser::review_client::capture,
    };
    use std::{
        io::Write,
        net::{SocketAddr, UdpSocket},
        os::unix::net::UnixStream,
    };
    for interrupted in [true, false] {
        let sink = UdpSocket::bind("127.0.0.1:0").unwrap();
        let SocketAddr::V4(peer) = sink.local_addr().unwrap() else {
            unreachable!()
        };
        let (fixture, endpoint, cancellation, proposal) =
            connection_endpoint(Duration::from_secs(8));
        let mut client =
            UnixStream::connect(fixture.directory.path().join("replacement.sock")).unwrap();
        client
            .set_write_timeout(Some(Duration::from_secs(1)))
            .unwrap();
        let body = serde_json::to_vec(&capture::command(&proposal)).unwrap();
        client
            .write_all(&(body.len() as u32).to_be_bytes())
            .unwrap();
        client.write_all(&body).unwrap();
        let capture = endpoint.capture().unwrap();
        let deadline = if interrupted {
            cancellation.cancel();
            Instant::now() + Duration::from_secs(5)
        } else {
            Instant::now()
        };
        let result = deliver(Ok(capture), &cancellation, deadline, peer, |_, _| {
            panic!("unexpected input")
        });
        assert_eq!(result, Err(Failure::Admission));
        sink.set_nonblocking(true).unwrap();
        assert_eq!(
            sink.recv(&mut [0; 128]).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_endpoint_eof(client);
        connection_no_operation(&fixture);
    }
}

fn exercise_journal_transfer(
    case: &str,
    inspect: impl FnOnce(&std::path::Path, std::net::SocketAddrV4, &str, &str),
) {
    use crate::{
        macos_service::review_endpoint::Endpoint, operator_browser::review_client::capture,
        operator_connection::review_channel::Cancellation,
    };
    use knx_selected_product_parser::sha256;
    use std::{fs, os::unix::fs::MetadataExt};
    let (_peer, gateway) = selected_device_peer(None, true);
    assert_eq!(*gateway.ip(), std::net::Ipv4Addr::LOCALHOST);
    let (mut fixture, lease, material, policy, digest) = device_before_material_until(true, 0, 300);
    let directory = fixture.directory.path();
    let output = private_journal_directory();
    let path = output.path();
    let file = path.join("download-steps.jsonl");
    let deadline = Instant::now() + Duration::from_secs(120);
    let cancellation = Cancellation::default();
    let endpoint = Endpoint::fixture(
        directory,
        lease,
        material,
        policy,
        cancellation.clone(),
        deadline,
    )
    .unwrap();
    let key = &mut fixture.authenticator;
    let proposal = &digest;
    let (delivery, delivered) = std::sync::mpsc::sync_channel(1);
    let (sent, received) = std::thread::scope(|threads| {
        let client = threads.spawn(move || {
            let (client, body, receiver) =
                capture::fixture(directory, path, proposal, deadline).unwrap();
            assert_eq!(
                fs::metadata(path.join("download-steps.jsonl"))
                    .unwrap()
                    .len(),
                0
            );
            let shown: serde_json::Value = unique_json(&body).unwrap();
            assert_eq!(shown["proposal_digest"], proposal.as_str());
            assert!(shown["expires_at_utc_seconds"].as_u64().unwrap() <= review_clock() + 22);
            let (request, page) = submit_in_simulated_page(&body, key);
            page.confirm(&client.finish(&request).unwrap());
            if case == "lost" {
                drop(receiver);
                delivery.send(()).unwrap();
                return None;
            }
            delivery.send(()).unwrap();
            receiver.collect().ok()
        });
        let captured = endpoint
            .capture()
            .map_err(crate::macos_service::review_endpoint::delivery::Failure::Admission);
        let result = crate::macos_service::foreground::deliver(
            captured,
            &cancellation,
            deadline,
            gateway,
            |_, _| {
                delivered.recv_timeout(Duration::from_secs(10)).unwrap();
                if case == "denied" {
                    return None;
                }
                if case == "cancel" {
                    cancellation.cancel();
                }
                if case == "changed" {
                    fs::write(&file, b"other").unwrap();
                }
                Some(knust::protocol::AuthorizeRequest::new(0x1234_abcd))
            },
        );
        (result, client.join().unwrap())
    });
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    fixture.unchanged();
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    if case == "changed" {
        assert!(received.is_none());
        assert_eq!(fs::read(file).unwrap(), b"other");
        return;
    }
    if case != "complete" {
        assert!(received.is_none() && sent.is_err());
        use crate::macos_service::foreground::Failure;
        if case == "lost" {
            assert_eq!(sent, Err(Failure::Delivery));
        } else {
            assert_eq!(sent, Err(Failure::Session));
        }
        assert_eq!(fs::metadata(file).unwrap().len(), 0);
        return;
    }
    let released = sent.unwrap();
    let original = directory.join("replacement-execution/download-steps.jsonl");
    let bytes = fs::read(&original).unwrap();
    assert_eq!(sha256(&bytes), released);
    assert_eq!(received.as_deref(), Some(released.as_str()));
    assert!(fs::read(&file).unwrap() == bytes);
    assert_ne!(
        fs::metadata(&original).unwrap().ino(),
        fs::metadata(&file).unwrap().ino()
    );
    assert_eq!(fs::metadata(file).unwrap().mode() & 0o7777, 0o600);
    assert!(!path.join("replacement-assertion.json").exists());
    inspect(path, gateway, proposal, &released);
}

#[test]
fn journal_transfer_uses_the_same_connection_for_one_exact_private_copy() {
    exercise_journal_transfer("complete", |_, _, _, _| {});
}

#[test]
fn journal_transfer_withholds_a_pair_after_lost_peer_cancellation_or_substitution() {
    for case in ["lost", "cancel", "changed", "denied"] {
        exercise_journal_transfer(case, |_, _, _, _| panic!("unexpected usable transfer"));
    }
}
