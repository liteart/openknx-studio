// SPDX-License-Identifier: Apache-2.0
// Shared foreground flow with disposable admission and synthetic input only.

fn exercise_host_device_dispatch(case: &str) {
    use crate::{
        macos_service::review_endpoint::Endpoint,
        operator_browser::review_client::Client,
        operator_connection::review_channel::{
            BeforeReport, Cancellation, HandlerFailure, Recording,
        },
    };
    use knx_selected_product_parser::{glass_lite_plan::ReadbackOutcome, sha256};
    use std::{os::unix::net::UnixStream, sync::atomic::Ordering};
    let (_peer, observed_gateway) = selected_device_peer(None, case != "stock");
    let (mut fixture, lease, material, policy, digest) = device_before_material_until(true, 0, 300);
    let directory = fixture.directory.path();
    let parent = &fixture.parent;
    let execution = directory.join("replacement-execution");
    let deadline = Instant::now()
        + Duration::from_secs(match case {
            "short" => 80,
            "late" => 102,
            _ => 120,
        });
    let endpoint = Endpoint::fixture(
        directory,
        lease,
        material,
        policy,
        Cancellation::default(),
        deadline,
    )
    .unwrap();
    let gateway = if case == "route" {
        "192.0.2.1:3671".parse().unwrap()
    } else {
        observed_gateway
    };
    let key = &mut fixture.authenticator;
    let mut input_calls = 0;
    let (delivery, delivered) = std::sync::mpsc::sync_channel(1);
    let run = std::thread::scope(|threads| {
        let page = threads.spawn(move || {
            let mut unfinished = None;
            let connected = if case == "late" {
                let stream = UnixStream::connect(directory.join("replacement.sock")).unwrap();
                unfinished = Some(stream.try_clone().unwrap());
                Client::synthetic(stream)
            } else {
                Client::fixture_connect(directory, deadline, false)
            };
            if matches!(case, "short" | "route") {
                assert!(
                    connected.is_err(),
                    "rejected run must not issue a challenge"
                );
                return;
            }
            let (client, ready) = connected.unwrap();
            assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
            let shown: serde_json::Value = unique_json(&ready).unwrap();
            let cutoff = shown["expires_at_utc_seconds"].as_u64().unwrap();
            // The original operator cap is 120 seconds. At least 96 remain
            // reserved for the dispatch, even with a fast local peer.
            assert!(cutoff > review_clock() && cutoff <= review_clock() + 24);
            let (submission, page) = submit_in_simulated_page(&ready, key);
            if let Some(mut stream) = unfinished {
                use std::io::{Read, Write};
                // Withhold only EOF after a valid review. The service must
                // enforce the displayed submission time on its own while
                // execution authority would still have over a minute left.
                stream.set_nonblocking(false).unwrap();
                stream
                    .set_write_timeout(Some(Duration::from_secs(3)))
                    .unwrap();
                stream
                    .set_read_timeout(Some(Duration::from_secs(14)))
                    .unwrap();
                stream
                    .write_all(&(submission.len() as u32).to_be_bytes())
                    .unwrap();
                stream.write_all(&submission).unwrap();
                assert_eq!(stream.read(&mut [0]).unwrap(), 0);
                assert!(review_clock() >= cutoff);
                return;
            }
            page.confirm(&client.finish(&submission).unwrap());
            delivery.send(()).unwrap();
        });
        let run = endpoint
            .admit()
            .unwrap()
            .run_device(gateway, |input_deadline, cancelled| {
                input_calls += 1;
                assert!(
                    delivered.recv_timeout(Duration::from_secs(10)).is_ok(),
                    "input preceded successful receipt delivery"
                );
                assert!(input_deadline > Instant::now());
                assert!(!cancelled.load(Ordering::Acquire));
                assert_eq!(
                    crate::enrollment_store::exclusive_store_lock(parent).map(drop),
                    Err(crate::enrollment_store::StoreError::Busy)
                );
                // Input must follow the synchronously filed assertion and initial
                // header, without any earlier execution intent or device request.
                let assertion =
                    std::fs::read(execution.join("replacement-assertion.json")).unwrap();
                let assertion: serde_json::Value = unique_json(&assertion).unwrap();
                assert!(assertion.is_object());
                let initial = journal_records(&execution);
                assert_eq!(initial.len(), 1);
                assert_eq!(initial[0]["kind"], "device_step_journal.v2");
                assert_eq!(initial[0]["proposal_sha256"], digest);
                if case == "dismissed" {
                    return None;
                }
                if case == "changed_input" {
                    let path = directory.join("replacement-selection.json");
                    let mut bytes = std::fs::read(&path).unwrap();
                    bytes.push(b'\n');
                    std::fs::write(path, bytes).unwrap();
                }
                Some(knust::protocol::AuthorizeRequest::new(0x1234_abcd))
            });
        page.join().unwrap();
        run
    });
    assert_eq!(
        crate::enrollment_store::exclusive_store_lock(&fixture.parent).map(drop),
        Ok(()),
        "immediate store reacquisition after {case}"
    );
    assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
    assert_eq!(
        input_calls,
        usize::from(!matches!(case, "short" | "route" | "late"))
    );
    if case == "route" {
        assert_eq!(run.before, BeforeReport::default());
    } else {
        assert_eq!(run.before.cleanup.device_close, Some(true));
        assert_eq!(run.before.cleanup.gateway_close, Some(true));
        assert!(run.before.elapsed_ms.is_some());
    }
    if matches!(case, "short" | "route" | "late") {
        assert!(run.result.is_err());
        if case == "late" {
            assert_eq!(run.result, Err(HandlerFailure::Deadline));
            assert!(deadline.saturating_duration_since(Instant::now()) > Duration::from_secs(80));
        }
        assert_eq!(run.recording, Recording::NotStarted);
        assert!(run.dispatch.is_none());
        assert!(run.closed_journal.is_none());
        assert_eq!(std::fs::read_dir(&execution).unwrap().count(), 0);
    } else {
        assert_eq!(run.recording, Recording::ReceiptSent);
        let dispatch = run.dispatch.as_ref().unwrap();
        let records = journal_records(&execution);
        assert_eq!(records[0]["kind"], "device_step_journal.v2");
        assert_eq!(records[0]["proposal_sha256"], digest);
        assert!(records.iter().all(|r| r["physical_success"] != true));
        let mut names: Vec<_> = std::fs::read_dir(&execution)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        names.sort();
        assert_eq!(
            names,
            ["download-steps.jsonl", "replacement-assertion.json"]
        );
        if matches!(case, "dismissed" | "changed_input") {
            assert!(run.result.is_err());
            assert!(dispatch.result.is_err());
            assert!(
                dispatch.sessions.iter().all(
                    |session| session.device_close.is_none() && session.gateway_close.is_none()
                )
            );
            assert!(run.closed_journal.is_none());
            assert_eq!(records.len(), 2);
            assert_eq!(records[1]["kind"], "stopped");
            assert!(
                records.iter().all(
                    |r| r["kind"] != "attempted" && r["kind"] != "device_rehearsal_terminal.v1"
                )
            );
        } else {
            let terminal_index = records
                .iter()
                .position(|r| r["kind"] == "device_rehearsal_terminal.v1")
                .unwrap();
            let terminal = &records[terminal_index];
            assert_eq!(terminal["proposal_sha256"], digest);
            assert_eq!(terminal["observed_gateway"], observed_gateway.to_string());
            assert_eq!(terminal["plan_sha256"], replacement_plan(3).digest());
            assert_eq!(
                terminal["assertion_sha256"],
                sha256(&std::fs::read(execution.join("replacement-assertion.json")).unwrap())
            );
            assert_eq!(
                terminal["sessions"],
                serde_json::to_value(&dispatch.sessions).unwrap()
            );
            assert_eq!(terminal["physical_success"], false);
            assert_eq!(terminal["functional_effect"], "not_tested");
            assert_eq!(terminal["quarantine"], true);
            assert!(dispatch.quarantine);
            assert_eq!(dispatch.sessions[0].gateway_close, Some(true));
            let bytes = std::fs::read(execution.join("download-steps.jsonl")).unwrap();
            assert_eq!(bytes.last(), Some(&b'\n'));
            let prefix_length = bytes
                .split_inclusive(|b| *b == b'\n')
                .take(terminal_index)
                .map(<[u8]>::len)
                .sum::<usize>();
            assert_eq!(
                terminal["journal_prefix_sha256"],
                sha256(&bytes[..prefix_length])
            );
            if case == "stock" {
                assert!(run.result.is_err());
                assert_eq!(dispatch.result, Err(LinkFailure::MemoryDeadline));
                assert_eq!(dispatch.sessions[0].device_close, Some(false));
                assert!(dispatch.sessions[1].gateway_close.is_none());
                assert!(run.closed_journal.is_none());
                assert!(
                    records
                        .iter()
                        .any(|r| r["kind"] == "attempted" && r["index"] == 10)
                );
                assert!(records.iter().all(|r| r["kind"] != "independent_readback"));
            } else {
                assert_eq!(run.result, Ok(()));
                assert_eq!(dispatch.result, Ok(ReadbackOutcome::MatchingAfter));
                assert!(
                    dispatch
                        .sessions
                        .iter()
                        .all(|s| s.device_close == Some(true) && s.gateway_close == Some(true))
                );
                assert_eq!(records.len(), 108);
                let comparison = records
                    .iter()
                    .position(|r| r["kind"] == "independent_readback")
                    .unwrap();
                assert!(comparison < terminal_index);
                assert_eq!(records[comparison]["matches"], true);
                assert_eq!(terminal_index, records.len() - 1);
                assert_eq!(terminal["result"], "matching_after");
                assert_eq!(
                    run.closed_journal.as_ref().map(|closed| closed.digest()),
                    Some(sha256(&bytes).as_str())
                );
                assert!(
                    run.closed_journal
                        .as_ref()
                        .is_some_and(|closed| closed.bytes() == bytes)
                );
            }
        }
    }
    fixture.unchanged();
}

#[test]
fn device_dispatch_host_releases_only_a_complete_closed_journal_digest() {
    exercise_host_device_dispatch("complete");
}

#[test]
fn device_dispatch_host_refuses_dismissed_or_changed_input_without_contact() {
    for case in ["dismissed", "changed_input"] {
        exercise_host_device_dispatch(case);
    }
}

#[test]
fn device_dispatch_host_checks_route_and_remaining_time_before_review_or_input() {
    for case in ["short", "route"] {
        exercise_host_device_dispatch(case);
    }
}

#[test]
fn device_dispatch_host_withholds_digest_after_uncertain_stock_peer_write() {
    exercise_host_device_dispatch("stock");
}

#[test]
fn device_dispatch_host_refuses_a_complete_review_without_eof_at_the_earlier_deadline() {
    exercise_host_device_dispatch("late");
}
