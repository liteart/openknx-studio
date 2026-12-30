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

#[test]
fn journal_transfer_timing_debits_observed_before_and_refuses_late_input() {
    use crate::{
        macos_service::{foreground, review_endpoint::Endpoint},
        operator_browser::review_client::capture,
        operator_connection::review_channel::Cancellation,
    };
    use std::{
        fs,
        sync::atomic::Ordering,
        time::{SystemTime, UNIX_EPOCH},
    };
    const SESSION: Duration = Duration::from_secs(120);
    const OBSERVED_BEFORE: Duration = Duration::from_millis(12_533);
    const DELIVERY: Duration = Duration::from_secs(2);
    const DISPATCH: Duration = Duration::from_secs(96);
    // The up-front debit replaces a long synthetic sleep. The actual local
    // Before and page work are charged again, conservatively.
    // This is no model of hardware speed or a human's ability to review.
    let nominal = SESSION - OBSERVED_BEFORE - DELIVERY - DISPATCH;
    assert_eq!(nominal, Duration::from_millis(9467));
    let budget = nominal;
    let (_peer, gateway) = selected_device_peer(None, true);
    let (mut fixture, lease, material, policy, proposal) =
        device_before_material_until(true, 0, 300);
    let directory = fixture.directory.path();
    let output = private_journal_directory();
    let path = output.path();
    let parent = &fixture.parent;
    let key = &mut fixture.authenticator;
    let cancellation = Cancellation::default();
    // Bracket the monotonic origin with wall observations. Rounding and
    // sampling overhead must not increase the exclusive displayed cutoff.
    let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let start = Instant::now();
    let wall_after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let deadline = start + (SESSION - OBSERVED_BEFORE);
    let latest_input = start + budget;
    let cutoff_ceiling = wall + budget;
    let cutoff_latest = wall_after + budget;
    let endpoint = Endpoint::fixture(
        directory,
        lease,
        material,
        policy,
        cancellation.clone(),
        deadline,
    )
    .unwrap();
    let (times, observed) = std::sync::mpsc::sync_channel(1);
    let mut callback_count = 0;
    let mut allowance = Duration::ZERO;
    let result = std::thread::scope(|threads| {
        let client_cancellation = cancellation.clone();
        let client = threads.spawn(move || {
            let _cancel_on_failure = EndpointTestCancellation(client_cancellation);
            let (client, body, receiver) =
                capture::fixture(directory, path, &proposal, deadline).unwrap();
            let ready_at = Instant::now();
            let shown: serde_json::Value = unique_json(&body).unwrap();
            let cutoff = Duration::from_secs(shown["expires_at_utc_seconds"].as_u64().unwrap());
            assert_eq!(shown["proposal_digest"], proposal);
            assert!(cutoff.as_secs() <= cutoff_latest.as_secs());
            // Allow one lower whole second for clock sampling at a boundary.
            assert!(cutoff.as_secs() >= cutoff_ceiling.as_secs().saturating_sub(1));
            let (request, page) = submit_in_simulated_page(&body, key);
            let submitted_at = Instant::now();
            let receipt = client.finish(&request).unwrap();
            let receipt_at = Instant::now();
            page.confirm(&receipt);
            times
                .send((ready_at, submitted_at, receipt_at, cutoff))
                .unwrap();
            // A valid, acknowledged assertion must still not yield a usable
            // matching journal when the later input consumes its allowance.
            assert!(receiver.collect().is_err());
        });
        let captured = endpoint
            .capture()
            .map_err(crate::macos_service::review_endpoint::delivery::Failure::Admission);
        let admitted_at = Instant::now();
        let result = foreground::deliver(
            captured,
            &cancellation,
            deadline,
            gateway,
            |input_limit, cancelled| {
                callback_count += 1;
                let (ready_at, submitted_at, receipt_at, cutoff) =
                    observed.recv_timeout(Duration::from_secs(10)).unwrap();
                let input_at = Instant::now();
                assert!(start <= admitted_at && admitted_at <= ready_at);
                assert!(
                    ready_at <= submitted_at
                        && submitted_at <= receipt_at
                        && receipt_at <= input_at
                );
                assert!(!cancelled.load(Ordering::Acquire));
                assert!(input_limit > input_at);
                assert!(input_limit <= latest_input);
                allowance = input_limit.duration_since(input_at);
                assert!(allowance <= budget);
                let execution = directory.join("replacement-execution");
                assert!(execution.join("replacement-assertion.json").is_file());
                assert_eq!(journal_records(&execution).len(), 1);
                assert!(crate::enrollment_store::exclusive_store_lock(parent).is_err());
                // Wait only the small pre-debited input allowance, with an
                // explicit upper bound even if a regression extends the limit.
                let return_at = input_limit + Duration::from_millis(150);
                assert!(return_at < start + Duration::from_secs(11));
                while Instant::now() < return_at {
                    std::thread::sleep(
                        return_at
                            .saturating_duration_since(Instant::now())
                            .min(Duration::from_millis(10)),
                    );
                }
                eprintln!(
                    "Synthetic timing only: modeled_before_ms=12533 delivery_reserve_ms=2000 dispatch_reserve_ms=96000 remaining_review_input_ms={} admission_ms={} challenge_ms={} submission_ms={} receipt_ms={} input_allowance_ms={} displayed_cutoff_offset_ms={} returned_ms={} late_by_ms={}",
                    budget.as_millis(),
                    admitted_at.duration_since(start).as_millis(),
                    ready_at.duration_since(start).as_millis(),
                    submitted_at.duration_since(start).as_millis(),
                    receipt_at.duration_since(start).as_millis(),
                    allowance.as_millis(),
                    cutoff.saturating_sub(wall).as_millis(),
                    start.elapsed().as_millis(),
                    input_limit.elapsed().as_millis()
                );
                Some(knust::protocol::AuthorizeRequest::new(0x1234_abcd))
            },
        );
        client.join().unwrap();
        result
    });
    assert_eq!(callback_count, 1);
    assert!(!allowance.is_zero());
    assert_eq!(result, Err(foreground::Failure::Session));
    let execution = directory.join("replacement-execution");
    let records = journal_records(&execution);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0]["kind"], "device_step_journal.v2");
    assert_eq!(records[1]["kind"], "stopped");
    assert!(records.iter().all(|record| record["kind"] != "attempted"
        && record["kind"] != "independent_readback"
        && record["kind"] != "device_rehearsal_terminal.v1"));
    assert_eq!(
        fs::metadata(path.join("download-steps.jsonl"))
            .unwrap()
            .len(),
        0
    );
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    fixture.unchanged();
}

fn journal_capture_http_wait(wait: Duration, limit: Instant) -> Duration {
    let started = Instant::now();
    let until = started + wait;
    assert!(until < limit);
    while Instant::now() < until {
        std::thread::sleep(
            until
                .saturating_duration_since(Instant::now())
                .min(Duration::from_millis(10)),
        );
    }
    assert!(
        Instant::now() < limit,
        "synthetic wait exhausted the review"
    );
    started.elapsed()
}

fn exercise_journal_capture_http(expired: bool, device_window: bool) {
    use crate::{
        macos_service::{foreground, review_endpoint::Endpoint},
        operator_browser::{CaptureHttp, Error, review_client::capture},
        operator_connection::review_channel::Cancellation,
    };
    use std::{
        fs,
        sync::atomic::Ordering,
        time::{SystemTime, UNIX_EPOCH},
    };
    #[derive(Clone, Copy)]
    struct Timing {
        pre_client_wait: Duration,
        connecting: Instant,
        ready: Instant,
        browser_wait: Duration,
        page: Instant,
        challenge: Instant,
        submitted: Option<Instant>,
        receipt: Option<Instant>,
        http_deadline: Instant,
        cutoff: Duration,
    }
    let session = Duration::from_secs(if device_window { 200 } else { 120 });
    const BEFORE: Duration = Duration::from_millis(12_533);
    const DELIVERY: Duration = Duration::from_secs(2);
    const DISPATCH: Duration = Duration::from_secs(96);
    const PRE_CLIENT_WAIT: Duration = Duration::from_millis(250);
    const BROWSER_WAIT: Duration = Duration::from_millis(350);
    let budget = session - BEFORE - DELIVERY - DISPATCH;
    assert_eq!(
        budget,
        Duration::from_millis(if device_window { 89_467 } else { 9467 })
    );
    let (_peer, gateway) = selected_device_peer(None, true);
    assert_eq!(*gateway.ip(), std::net::Ipv4Addr::LOCALHOST);
    let (mut fixture, lease, material, policy, proposal) =
        device_before_material_until(true, 0, 300);
    let directory = fixture.directory.path();
    let output = private_journal_directory();
    let path = output.path();
    let parent = &fixture.parent;
    let key = &mut fixture.authenticator;
    let cancellation = Cancellation::default();
    // Charge the observed hardware Before without sleeping for it. Actual
    // local Before, both synthetic waits and all HTTP/page work cost extra.
    let wall = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let start = Instant::now();
    let wall_after = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let deadline = start + (session - BEFORE);
    let latest_input = start + budget;
    let make_endpoint = if device_window {
        Endpoint::device_fixture
    } else {
        Endpoint::fixture
    };
    let endpoint = make_endpoint(
        directory,
        lease,
        material,
        policy,
        cancellation.clone(),
        deadline,
    )
    .unwrap();
    let (events, observed) = std::sync::mpsc::sync_channel(1);
    let mut callback_count = 0;
    let mut input_allowance = Duration::ZERO;
    let mut callback_at = None;
    let mut refusal_at = None;
    let (result, timing, admission) = std::thread::scope(|threads| {
        let client_cancellation = cancellation.clone();
        let client = threads.spawn(move || {
            let _cancel_on_failure = EndpointTestCancellation(client_cancellation);
            let pre_client_wait = journal_capture_http_wait(PRE_CLIENT_WAIT, latest_input);
            let connecting = Instant::now();
            let (client, ready, receiver) =
                capture::fixture(directory, path, &proposal, deadline).unwrap();
            let ready_at = Instant::now();
            let shown: serde_json::Value = unique_json(&ready).unwrap();
            assert_eq!(shown["proposal_digest"], proposal);
            assert_eq!(shown["schema"], 2);
            assert_eq!(shown["physical_authorization"], false);
            let cutoff = Duration::from_secs(shown["expires_at_utc_seconds"].as_u64().unwrap());
            // Independently bracket the exclusive whole-second cutoff. No
            // admission, client connection or HTTP listener may renew it.
            assert!(cutoff.as_secs() <= (wall_after + budget).as_secs());
            assert!(cutoff.as_secs() >= (wall + budget).as_secs().saturating_sub(1));
            let http = CaptureHttp::from_capture(client, ready.clone());
            let http_deadline = http.deadline;
            assert!(ready_at < http_deadline && http_deadline <= latest_input);
            assert!(http.bootstrap_exists());
            let browser_wait = journal_capture_http_wait(BROWSER_WAIT, http_deadline);
            http.page();
            let page_at = Instant::now();
            let body = http.ceremony();
            let challenge_at = Instant::now();
            assert!(body == ready, "HTTP must deliver the exact bound proposal");
            assert!(!http.bootstrap_exists());
            assert!(challenge_at < http_deadline);
            let mut timing = Timing {
                pre_client_wait,
                connecting,
                ready: ready_at,
                browser_wait,
                page: page_at,
                challenge: challenge_at,
                submitted: None,
                receipt: None,
                http_deadline,
                cutoff,
            };
            if expired {
                // No simulated click or assertion at all: the real accept
                // loop must expire on the client's original reduced limit.
                http.finish(Err(Error::Timeout));
                assert!(Instant::now() >= http_deadline);
                assert!(Instant::now() < start + Duration::from_secs(11));
            } else {
                let (submission, page) = submit_in_simulated_page(&body, key);
                timing.submitted = Some(Instant::now());
                let receipt = http.submit(&submission);
                timing.receipt = Some(Instant::now());
                let expected = serde_json::json!({"schema":2,"status":"device_replacement_recorded","proposal_digest":proposal});
                assert!(unique_json::<serde_json::Value>(&receipt).is_ok_and(|v| v == expected));
                assert!(timing.receipt.unwrap() < http_deadline);
                // Confirm the same receipt in the existing simulated page.
                page.confirm(&receipt);
                http.finish(Ok(()));
                events.send(timing).unwrap();
            }
            assert!(receiver.collect().is_err(), "no successful journal transfer");
            timing
        });
        let captured = endpoint
            .capture()
            .map_err(crate::macos_service::review_endpoint::delivery::Failure::Admission);
        let admitted_at = Instant::now();
        let result = foreground::deliver(
            captured,
            &cancellation,
            deadline,
            gateway,
            |input_limit, cancelled| {
                callback_count += 1;
                assert!(!expired, "expired browser must not request terminal input");
                // The server can prompt before HTTP delivers its receipt. Wait
                // for the simulated page only in this test and charge that time.
                let entered = Instant::now();
                assert!(input_limit <= entered + Duration::from_secs(30));
                callback_at = Some(entered.duration_since(start));
                let remaining = input_limit
                    .min(latest_input)
                    .saturating_duration_since(Instant::now());
                let timing: Timing = observed.recv_timeout(remaining).unwrap();
                let input_at = Instant::now();
                assert!(timing.submitted.unwrap() <= entered && entered <= input_at);
                assert!(!cancelled.load(Ordering::Acquire));
                assert!(timing.receipt.unwrap() <= input_at && input_at < input_limit);
                assert!(input_limit <= latest_input);
                let execution = directory.join("replacement-execution");
                assert!(execution.join("replacement-assertion.json").is_file());
                assert_eq!(journal_records(&execution).len(), 1);
                assert_eq!(
                    crate::enrollment_store::exclusive_store_lock(parent).map(drop),
                    Err(crate::enrollment_store::StoreError::Busy)
                );
                // Deliberately decline while the input window is still open.
                let declined = Instant::now();
                assert!(declined < input_limit);
                refusal_at = Some(declined.duration_since(start));
                input_allowance = input_limit.duration_since(declined);
                assert!(input_allowance <= budget - timing.pre_client_wait - timing.browser_wait);
                if device_window {
                    assert!(input_allowance > Duration::from_secs(20));
                }
                None
            },
        );
        let timing = client.join().unwrap();
        assert!(start <= timing.connecting && timing.connecting <= admitted_at);
        assert!(admitted_at <= timing.ready);
        (result, timing, admitted_at.duration_since(start))
    });
    assert!(timing.pre_client_wait >= PRE_CLIENT_WAIT);
    assert!(timing.browser_wait >= BROWSER_WAIT);
    assert!(timing.ready <= timing.page && timing.page <= timing.challenge);
    if !expired {
        assert!(timing.challenge <= timing.submitted.unwrap());
        assert!(timing.submitted.unwrap() <= timing.receipt.unwrap());
    }
    assert_eq!(result, Err(foreground::Failure::Session));
    assert_eq!(callback_count, usize::from(!expired));
    let execution = directory.join("replacement-execution");
    if expired {
        assert!(timing.submitted.is_none() && timing.receipt.is_none());
        assert!(!execution.join("replacement-assertion.json").exists());
        device_before_no_authority(&fixture);
    } else {
        assert!(!input_allowance.is_zero());
        let records = journal_records(&execution);
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["kind"], "device_step_journal.v2");
        assert_eq!(records[1]["kind"], "stopped");
    }
    assert_eq!(fs::read_dir(path).unwrap().count(), 1);
    assert_eq!(
        fs::metadata(path.join("download-steps.jsonl"))
            .unwrap()
            .len(),
        0
    );
    assert_eq!(
        crate::enrollment_store::exclusive_store_lock(&fixture.parent).map(drop),
        Ok(()),
        "immediate store reacquisition after HTTP review, expired={expired}"
    );
    fixture.unchanged();
    eprintln!(
        "Synthetic capture HTTP timing only: expired={expired} modeled_before_ms=12533 delivery_reserve_ms=2000 dispatch_reserve_ms=96000 remaining_review_input_ms={} pre_client_wait_ms={} connecting_ms={} admission_ms={} ready_ms={} browser_wait_ms={} page_ms={} challenge_ms={} submission_ms={:?} receipt_ms={:?} http_limit_ms={} displayed_cutoff_offset_ms={} callback_ms={:?} refusal_ms={:?} input_allowance_ms={} elapsed_ms={}",
        budget.as_millis(),
        timing.pre_client_wait.as_millis(),
        timing.connecting.duration_since(start).as_millis(),
        admission.as_millis(),
        timing.ready.duration_since(start).as_millis(),
        timing.browser_wait.as_millis(),
        timing.page.duration_since(start).as_millis(),
        timing.challenge.duration_since(start).as_millis(),
        timing
            .submitted
            .map(|at| at.duration_since(start).as_millis()),
        timing
            .receipt
            .map(|at| at.duration_since(start).as_millis()),
        timing.http_deadline.duration_since(start).as_millis(),
        timing.cutoff.saturating_sub(wall).as_millis(),
        callback_at.map(|t| t.as_millis()),
        refusal_at.map(|t| t.as_millis()),
        input_allowance.as_millis(),
        start.elapsed().as_millis()
    );
}

#[test]
fn journal_transfer_http_waits_share_the_foreground_budget_and_declined_input_stops() {
    exercise_journal_capture_http(false, false);
}

#[test]
fn journal_transfer_http_expiry_never_submits_records_approval_or_requests_input() {
    exercise_journal_capture_http(true, false);
}

#[test]
fn journal_transfer_http_device_budget_preserves_reserves_and_terminal_cap() {
    exercise_journal_capture_http(false, true);
}
