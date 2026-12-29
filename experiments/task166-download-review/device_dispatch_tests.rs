// SPDX-License-Identifier: Apache-2.0
// Device-purpose dispatch only to the same owned loopback peer as Before.

fn exercise_device_dispatch(case: &str) {
    exercise_device_dispatch_with(case, |_, _, _| {});
}

fn exercise_device_dispatch_with(
    case: &str,
    transfer: impl FnOnce(&std::path::Path, std::net::SocketAddrV4, &str),
) {
    use crate::{
        macos_service::review_endpoint::Endpoint,
        operator_browser::review_client::Client,
        operator_connection::review_channel::{BeforeReport, Cancellation, Recording},
    };
    use knx_selected_product_parser::glass_lite_plan::ReadbackOutcome;
    use std::{os::unix::net::UnixStream, sync::atomic::Ordering};
    let (peer, gateway) = selected_device_peer(None, case != "stock");
    let mut current_peer = Some(peer);
    let (mut fixture, lease, material, policy, digest) = device_before_material_until(true, 0, 300);
    let directory = fixture.directory.path();
    let cancellation = Cancellation::default();
    let deadline = Instant::now() + Duration::from_secs(if case == "short" { 85 } else { 120 });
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
    let parent = &fixture.parent;
    let mut input_calls = 0;
    let started = Instant::now();
    let report = std::thread::scope(|threads| {
        let page = threads.spawn(move || {
            let (client, ready) = Client::fixture_connect(directory, deadline, false).unwrap();
            assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
            let (submission, page) = submit_in_simulated_page(&ready, key);
            page.confirm(&client.finish(&submission).unwrap());
        });
        let mut before = BeforeReport::default();
        let mut review = endpoint
            .admit()
            .unwrap()
            .prepare_device(gateway, &mut before)
            .unwrap();
        assert_eq!(before.cleanup.device_close, Some(true));
        assert_eq!(before.cleanup.gateway_close, Some(true));
        let mut recording = Recording::NotStarted;
        let mut recorded = review.confirm_device(&mut recording).unwrap();
        assert_eq!(recording, Recording::ReceiptSent);
        assert_eq!(recorded.proposal_sha256(), digest);
        page.join().unwrap();
        let receipt = directory.join("replacement-execution/replacement-assertion.json");
        let original_receipt = std::fs::read(&receipt).unwrap();
        let selection = directory.join("replacement-selection.json");
        let change_selection = || {
            let mut bytes = std::fs::read(&selection).unwrap();
            bytes.push(b'\n');
            std::fs::write(&selection, bytes).unwrap();
        };
        match case {
            "cancelled_before" => cancellation.cancel(),
            "changed_before" => change_selection(),
            "unload_shortened" => recorded.shorten_after_unload_for_fixture(),
            "filing_expired" => recorded.expire_at_filing_for_fixture(),
            _ => {}
        }
        // The target may change after review without a change of address.
        // Fully reap the first peer, then bind the replacement on that same
        // local UDP port. The service still sees only its retained endpoint.
        if matches!(case, "peer_profile" | "peer_image") {
            drop(current_peer.take());
            let switch = if case == "peer_profile" {
                "--rebind-profile"
            } else {
                "--rebind-image"
            };
            let (new_peer, same_gateway) =
                start_device_peer(Some(switch), true, Some(gateway.port()));
            assert_eq!(same_gateway, gateway);
            current_peer = Some(new_peer);
        }
        let report = recorded.rehearse_for_fixture(|input_deadline, cancelled| {
            input_calls += 1;
            assert!(input_deadline > Instant::now());
            assert!(!cancelled.load(Ordering::Acquire));
            assert!(crate::enrollment_store::exclusive_store_lock(parent).is_err());
            if case == "none" {
                return None;
            }
            if case == "changed_during" {
                change_selection();
            }
            if case == "cancelled_during" {
                cancellation.cancel();
            }
            Some(knust::protocol::AuthorizeRequest::new(0x1234_abcd))
        });
        assert_eq!(
            std::fs::read(receipt).unwrap(),
            original_receipt,
            "one-use receipt changed"
        );
        assert!(review.confirm_device(&mut recording).is_err());
        report
    });
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert_eq!(
        input_calls,
        usize::from(!matches!(
            case,
            "short" | "cancelled_before" | "changed_before"
        ))
    );
    assert!(UnixStream::connect(directory.join("replacement.sock")).is_err());
    let execution = directory.join("replacement-execution");
    let records = journal_records(&execution);
    assert_eq!(records[0]["kind"], "device_step_journal.v2");
    assert_eq!(records[0]["proposal_sha256"], digest);
    assert_eq!(
        records
            .iter()
            .filter(|r| r["kind"] == "device_step_journal.v2")
            .count(),
        1
    );
    assert!(records.iter().all(|r| r["physical_success"] != true));
    let attempts = records.iter().filter(|r| r["kind"] == "attempted").count();
    eprintln!(
        "Device rehearsal {case}: {attempts} attempts in {} ms including review and sampling",
        started.elapsed().as_millis()
    );
    // Terminal observations belong to the same protected journal. No new
    // file may weaken the exact assertion-plus-journal directory binding.
    let mut names: Vec<_> = std::fs::read_dir(&execution)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    names.sort();
    assert_eq!(
        names,
        ["download-steps.jsonl", "replacement-assertion.json"]
    );
    let terminal = records
        .iter()
        .position(|r| r["kind"] == "device_rehearsal_terminal.v1");
    let refusal = records
        .iter()
        .find(|r| r["kind"] == "device_rehearsal_filing_refusal.v1");
    if matches!(
        case,
        "short"
            | "cancelled_before"
            | "changed_before"
            | "none"
            | "changed_during"
            | "cancelled_during"
    ) {
        assert!(report.result.is_err());
        if case == "short" {
            assert_eq!(report.result, Err(LinkFailure::Budget));
        }
        assert!(
            report
                .sessions
                .iter()
                .all(|s| s.device_close.is_none() && s.gateway_close.is_none())
        );
        assert!(!report.quarantine);
        assert_eq!(attempts, 0);
        assert!(terminal.is_none() && refusal.is_none());
        // A changed selection prevents the operation. The receipt and
        // journal destinations are still trusted for recording refusal.
        assert_eq!(records.len(), 2);
        assert_eq!(records[1]["kind"], "stopped");
        assert_eq!(records[1]["reason"], "download_journal.handoff_refused");
    } else if matches!(case, "peer_profile" | "peer_image") {
        let mut peer = current_peer.take().unwrap();
        let events = peer.0.stderr.take().unwrap();
        drop(peer);
        let mut observed = Vec::new();
        events.take(96).read_to_end(&mut observed).unwrap();
        if case == "peer_profile" {
            assert_eq!(report.result, Err(LinkFailure::Identity));
            assert_eq!(attempts, 4);
            assert!(
                observed.is_empty(),
                "authorization reached a changed profile"
            );
        } else {
            assert_eq!(report.result, Err(LinkFailure::Changed));
            assert_eq!(attempts, 10);
            assert_eq!(observed, b"authorization\n");
        }
        assert!(records.iter().all(|row| row["kind"] != "before_confirmed"));
        assert!(
            records
                .iter()
                .all(|row| row["kind"] != "attempted" || row["index"].as_u64().unwrap() < 10)
        );
        assert_eq!(report.sessions[0].device_close, Some(true));
        assert_eq!(report.sessions[0].gateway_close, Some(true));
        assert_eq!(report.sessions[1].gateway_close, None);
        assert_eq!(
            records[terminal.unwrap()]["result"],
            report.result.unwrap_err().key()
        );
        assert!(!report.quarantine);
        assert!(refusal.is_none());
    } else {
        let terminal_index = terminal.unwrap();
        let terminal = &records[terminal_index];
        assert_eq!(terminal["proposal_sha256"], digest);
        assert_eq!(terminal["observed_gateway"], gateway.to_string());
        assert_eq!(terminal["plan_sha256"], replacement_plan(3).digest());
        assert_eq!(
            terminal["assertion_sha256"],
            knx_selected_product_parser::sha256(
                &std::fs::read(execution.join("replacement-assertion.json")).unwrap()
            )
        );
        let mut prefix = Vec::new();
        for row in &records[..terminal_index] {
            serde_json::to_writer(&mut prefix, row).unwrap();
            prefix.push(b'\n');
        }
        assert_eq!(
            terminal["journal_prefix_sha256"],
            knx_selected_product_parser::sha256(&prefix)
        );
        assert_eq!(terminal["physical_success"], false);
        assert_eq!(terminal["functional_effect"], "not_tested");
        assert_eq!(
            terminal["sessions"],
            serde_json::to_value(&report.sessions).unwrap()
        );
        assert_eq!(terminal["quarantine"], true);
        assert!(report.quarantine);
        assert_eq!(report.sessions[0].gateway_close, Some(true));
        assert_eq!(report.sessions[0].device_close, Some(case != "stock"));
        let outcomes: Vec<_> = records.iter().filter(|r| r["kind"] == "outcome").collect();
        assert_eq!(
            outcomes
                .iter()
                .filter(|r| r["evidence"]["type"] == "authorization_level")
                .count(),
            1
        );
        assert_eq!(outcomes[3]["evidence"]["value"], 0);
        let before = records
            .iter()
            .position(|r| r["kind"] == "before_confirmed")
            .unwrap();
        let unload = records
            .iter()
            .position(|r| r["kind"] == "attempted" && r["index"] == 10)
            .unwrap();
        assert!(before < unload);
        if case == "stock" {
            // The unmodified simulator does not flag its long response
            // correctly. The typed fork cannot confirm the memory echo.
            assert_eq!(report.result, Err(LinkFailure::MemoryDeadline));
            assert_eq!(attempts, 31);
            assert_eq!(outcomes.len(), 31);
            assert_eq!(outcomes[30]["matches"], false);
            assert_eq!(outcomes[30]["evidence"]["type"], "unknown");
            assert!(
                records
                    .iter()
                    .any(|r| r["kind"] == "stopped" && r["index"] == 30)
            );
            assert!(records.iter().all(|r| r["kind"] != "independent_readback"));
            assert_eq!(report.sessions[1].device_close, None);
            assert_eq!(report.sessions[1].gateway_close, None);
        } else if case == "unload_shortened" {
            assert_eq!(report.result, Err(LinkFailure::Budget));
            assert_eq!(attempts, 11);
            assert!(
                records
                    .iter()
                    .any(|r| r["kind"] == "attempted" && r["index"] == 10)
            );
            assert!(!records.iter().any(|r| r["kind"] == "outcome" && r["index"].as_u64().is_some_and(|i| i >= 10)));
            assert!(
                !records.iter().any(
                    |r| r["kind"] == "attempted" && r["index"].as_u64().is_some_and(|i| i > 10)
                )
            );
            assert_eq!(report.sessions[1].device_close, None);
            assert_eq!(report.sessions[1].gateway_close, None);
        } else {
            assert_eq!(attempts, 51);
            assert_eq!(outcomes.len(), 51);
            assert!(
                outcomes
                    .iter()
                    .enumerate()
                    .all(|(i, r)| r["matches"] == true && r["index"] == i)
            );
            let memory: Vec<_> = outcomes
                .iter()
                .filter(|r| r["evidence"]["type"] == "memory")
                .collect();
            assert_eq!(memory.len(), 20);
            assert_eq!(
                memory
                    .iter()
                    .map(|r| r["evidence"]["data"]["length"].as_u64().unwrap())
                    .sum::<u64>(),
                868
            );
            let restart = &outcomes[50]["evidence"];
            assert_eq!(restart["type"], "restart_retired");
            assert_eq!(restart["acknowledged"], true);
            assert_eq!(restart["disconnected"], true);
            assert!(restart["seconds"].as_u64().unwrap() >= 6);
            assert!(
                records
                    .iter()
                    .any(|r| r["kind"] == "independent_postconditions_pending")
            );

            assert_eq!(report.sessions[1].device_close, Some(true));
            assert_eq!(report.sessions[1].gateway_close, Some(true));
            let comparison = records
                .iter()
                .position(|r| r["kind"] == "independent_readback")
                .unwrap();
            assert!(comparison < terminal_index);
            assert_eq!(records[comparison]["matches"], true);
            assert_eq!(
                records[comparison]["observed_image_sha256"]
                    .as_str()
                    .unwrap()
                    .len(),
                64
            );
            assert_eq!(records[comparison]["physical_success"], false);
        }
        let outcome = if case == "filing_expired" {
            assert_eq!(report.result, Err(LinkFailure::Expired));
            assert_eq!(terminal["result"], "matching_after");
            let refusal = refusal.unwrap();
            assert_eq!(refusal["proposal_sha256"], digest);
            assert_eq!(refusal["physical_success"], false);
            assert_eq!(refusal["quarantine"], true);
            assert!(
                records
                    .iter()
                    .position(|r| r["kind"] == "device_rehearsal_filing_refusal.v1")
                    .unwrap()
                    > terminal_index
            );
            refusal
        } else {
            assert!(refusal.is_none());
            if case == "complete" {
                assert_eq!(report.result, Ok(ReadbackOutcome::MatchingAfter));
            }
            terminal
        };
        assert_eq!(
            outcome["result"],
            report
                .result
                .as_ref()
                .map_or_else(LinkFailure::key, |_| "matching_after")
        );
    }
    fixture.unchanged();
    transfer(&execution, gateway, &digest);
}

#[test]
fn device_dispatch_requires_time_and_binding_before_requesting_synthetic_input() {
    for case in [
        "short",
        "cancelled_before",
        "changed_before",
        "none",
        "changed_during",
        "cancelled_during",
    ] {
        exercise_device_dispatch(case);
    }
}

#[test]
fn device_dispatch_preserves_device_purpose_through_complete_typed_rehearsal() {
    exercise_device_dispatch("complete");
}

#[test]
fn device_dispatch_preserves_unload_uncertainty_and_filing_expiry() {
    for case in ["unload_shortened", "filing_expired"] {
        exercise_device_dispatch(case);
    }
}

#[test]
fn device_dispatch_quarantines_a_missing_memory_echo_and_unconfirmed_device_close() {
    exercise_device_dispatch("stock");
}

#[test]
fn device_dispatch_rechecks_profile_and_image_after_the_signed_review() {
    for case in ["peer_profile", "peer_image"] {
        exercise_device_dispatch(case);
    }
}
