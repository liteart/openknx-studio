// SPDX-License-Identifier: Apache-2.0
// Disposable operator endpoint, synthetic passkey and loopback observation only.

fn exercise_device_review(case: &str) {
    use crate::{
        macos_service::review_endpoint::Endpoint,
        operator_browser::review_client::Client,
        operator_connection::{
            Error as LinkError,
            review_channel::{BeforeReport, Cancellation, HandlerFailure, Recording},
        },
    };
    use std::{io::Write, net::Shutdown, os::unix::net::UnixStream};
    let (_peer, gateway) = device_before_peer(None);
    let (mut fixture, lease, material, policy, digest) = device_before_material(true, 0);
    let directory = fixture.directory.path();
    let cancellation = Cancellation::default();
    let deadline = Instant::now() + Duration::from_secs(60);
    let mut endpoint = Endpoint::fixture(
        directory,
        lease,
        material,
        policy,
        cancellation.clone(),
        deadline,
    )
    .unwrap();
    endpoint.interrupt_receipt = case == "lost";
    let parent = &fixture.parent;
    let key = &mut fixture.authenticator;
    let mut recording = Recording::NotStarted;
    let mut report = BeforeReport::default();
    std::thread::scope(|threads| {
        let page = threads.spawn(move || {
            // A clone permits adversarial framing without adding a client API.
            // Both routes still pass through the actual one-shot endpoint.
            let mut injection = None;
            let connected = if matches!(case, "extra_frame" | "duplicate") {
                let stream = UnixStream::connect(directory.join("replacement.sock")).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(30)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(30)))
                    .unwrap();
                injection = Some(stream.try_clone().unwrap());
                Client::synthetic(stream)
            } else {
                Client::fixture_connect(directory, deadline, false)
            };
            if matches!(case, "changed" | "cancelled" | "expired") {
                assert!(connected.is_err(), "no challenge after failed recheck");
                return;
            }
            let (client, ready) = connected.unwrap();
            assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
            let view: serde_json::Value = unique_json(&ready).unwrap();
            assert_eq!(view["schema"], 2);
            assert_eq!(view["status"], "device_replacement_ready");
            assert_eq!(view["physical_authorization"], false);
            let (submission, page) = submit_in_simulated_page(&ready, key);
            if let Some(mut stream) = injection {
                let mut frame = (submission.len() as u32).to_be_bytes().to_vec();
                frame.extend_from_slice(&submission);
                if case == "duplicate" {
                    frame.extend_from_within(..);
                } else {
                    frame.extend_from_slice(&2u32.to_be_bytes());
                    frame.extend_from_slice(b"{}");
                }
                // The regular framed client made the shared socket
                // nonblocking. Restore bounded blocking I/O for the raw
                // injector before sending the malformed submission.
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                stream.write_all(&frame).unwrap();
                let _ = stream.shutdown(Shutdown::Write);
                // No receipt byte may precede closure.
                match stream.read(&mut [0]) {
                    Ok(count) => assert_eq!(count, 0),
                    Err(error) => assert_eq!(error.kind(), std::io::ErrorKind::ConnectionReset),
                }
                drop(client);
                drop(page);
            } else {
                if case == "changed_during" {
                    std::fs::write(directory.join("replacement-material.json"), b"changed")
                        .unwrap();
                }
                let receipt = client.finish(&submission);
                if matches!(case, "lost" | "changed_during") {
                    assert!(receipt.is_err());
                } else {
                    page.confirm(&receipt.unwrap());
                }
            }
        });
        let mut review = endpoint
            .admit()
            .unwrap()
            .prepare_device(gateway, &mut report)
            .unwrap();
        assert_eq!(report.cleanup.device_close, Some(true));
        assert_eq!(report.cleanup.gateway_close, Some(true));
        assert!(crate::enrollment_store::exclusive_store_lock(parent).is_err());
        if case == "changed" {
            let path = directory.join("replacement-selection.json");
            let mut bytes = std::fs::read(&path).unwrap();
            bytes.push(b'\n');
            std::fs::write(path, bytes).unwrap();
        } else if case == "cancelled" {
            cancellation.cancel();
        } else if case == "expired" {
            review.expire_for_fixture();
        } else if case == "cancel_after" {
            review.cancel_after_receipt = true;
        }
        let result = review.confirm_device(&mut recording);
        if case == "recorded" {
            let recorded = result.unwrap();
            assert_eq!(recorded.proposal_sha256(), digest);
            assert_eq!(recording, Recording::ReceiptSent);
            assert!(crate::enrollment_store::exclusive_store_lock(parent).is_err());
            drop(recorded);
            assert!(crate::enrollment_store::exclusive_store_lock(parent).is_ok());
        } else {
            let failure = result.err().unwrap();
            match case {
                "lost" => assert_eq!(recording, Recording::Uncertain),
                "expired" => {
                    assert_eq!(failure, HandlerFailure::Deadline);
                    assert_eq!(recording, Recording::NotStarted);
                }
                "cancel_after" => {
                    assert_eq!(failure, HandlerFailure::Cancelled);
                    assert_eq!(recording, Recording::ReceiptSent);
                }
                "changed" | "changed_during" => {
                    assert!(matches!(failure, HandlerFailure::Material(_)));
                    assert_eq!(recording, Recording::NotStarted);
                }
                "cancelled" => {
                    assert_eq!(failure, HandlerFailure::Cancelled);
                    assert_eq!(recording, Recording::NotStarted);
                }
                "extra_frame" | "duplicate" => {
                    assert!(matches!(
                        failure,
                        HandlerFailure::Operator(
                            LinkError::InvalidFrame | LinkError::VerificationFailed | LinkError::Io
                        )
                    ));
                    assert!(matches!(
                        recording,
                        Recording::NotStarted | Recording::Uncertain
                    ));
                }
                _ => unreachable!(),
            }
        }
        assert!(
            review.confirm_device(&mut recording).is_err(),
            "consumed review cannot be replayed"
        );
        page.join().unwrap();
    });
    assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
    let execution = directory.join("replacement-execution");
    if matches!(case, "recorded" | "lost" | "cancel_after") {
        let records = journal_records(&execution);
        assert_eq!(records.len(), if case == "recorded" { 1 } else { 2 });
        assert_eq!(records[0]["kind"], "device_step_journal.v2");
        assert_eq!(records[0]["proposal_sha256"], digest);
        assert_eq!(records[0]["physical_success"], false);
        if case != "recorded" {
            assert_eq!(records[1]["kind"], "stopped");
            assert_eq!(records[1]["reason"], "download_journal.handoff_refused");
        }
        assert!(records.iter().all(|record| record["kind"] != "attempted"));
        assert!(execution.join("replacement-assertion.json").is_file());
        assert_eq!(std::fs::read_dir(&execution).unwrap().count(), 2);
    } else {
        assert_eq!(std::fs::read_dir(&execution).unwrap().count(), 0);
    }
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    fixture.unchanged();
}

#[test]
fn device_review_endpoint_records_once_and_preserves_lost_delivery_refusal() {
    for case in ["recorded", "lost", "cancel_after"] {
        exercise_device_review(case);
    }
}

#[test]
fn device_review_rechecks_changed_selection_and_cancellation_before_challenge() {
    for case in ["changed", "cancelled", "expired", "changed_during"] {
        exercise_device_review(case);
    }
}

#[test]
fn device_review_rejects_extra_framed_and_duplicate_pipelined_submissions() {
    for case in ["extra_frame", "duplicate"] {
        exercise_device_review(case);
    }
}
