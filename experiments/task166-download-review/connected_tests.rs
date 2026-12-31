// SPDX-License-Identifier: Apache-2.0
// Only in the isolated development build. The peer is a separate executable.
use super::replacement::{
    step_journal::connected::{Failure as LinkFailure, SamplingReport},
    successor::RouteLease,
};
use std::io::{BufRead as _, Read as _};

#[test]
fn connected_restart_categories_retain_only_the_returned_public_error() {
    use knust::transport::management_session::ManagementSessionError as Error;
    let cases = [
        (Error::Deadline, "download_link.restart_deadline"),
        (Error::Budget, "download_link.restart_budget"),
        (
            Error::GatewayRejected(0x21),
            "download_link.restart_gateway_rejected",
        ),
        (
            Error::GatewayRejected(0xff),
            "download_link.restart_gateway_rejected",
        ),
        (
            Error::NetworkRejected,
            "download_link.restart_network_rejected",
        ),
        (
            Error::PeerDisconnected,
            "download_link.restart_peer_disconnected",
        ),
        (
            Error::TargetSequence,
            "download_link.restart_target_sequence",
        ),
        (Error::TargetNak, "download_link.restart_target_nak"),
        (
            Error::TargetAckTimeout,
            "download_link.restart_target_ack_timeout",
        ),
        (Error::IdleExpired, "download_link.restart_idle_expired"),
        (Error::InvalidState, "download_link.restart_invalid_state"),
        (
            Error::InvalidRestartTimeout,
            "download_link.restart_invalid_timeout",
        ),
        (
            Error::Transport(knust::KnxError::Protocol(
                knust::error::ProtocolError::InvalidFrame {
                    details: "private-payload-must-not-escape".to_owned(),
                },
            )),
            "download_link.restart_transport",
        ),
        (Error::InvalidResponse, "download_link.restart"),
        (Error::InvalidTimeout, "download_link.restart"),
    ];
    for (error, expected) in cases {
        let failure = LinkFailure::restart(error);
        assert_eq!(failure.key(), expected);
        assert!(!format!("{failure:?}").contains("private-payload"));
    }
}

#[test]
fn connected_restart_failure_stops_at_unknown_and_survives_terminal_filing() {
    use super::replacement::step_journal::connected::{Cleanup, Report};
    use knust::transport::management_session::ManagementSessionError as Error;
    let plan = replacement_plan(3);
    for (error, expected) in [
        (Error::Deadline, "download_link.restart_deadline"),
        (
            Error::TargetAckTimeout,
            "download_link.restart_target_ack_timeout",
        ),
        (
            Error::GatewayRejected(0x21),
            "download_link.restart_gateway_rejected",
        ),
        (Error::InvalidResponse, "download_link.restart"),
    ] {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
        // Reuse the existing synthetic outcomes; this is a filing test with
        // no transport, device effect or newly inferred restart phase.
        for index in 0..50 {
            let attempt = journal.next(104, false).unwrap().unwrap();
            assert_eq!(attempt.index, index);
            journal
                .record(index, exact_outcome(attempt.step), 104, false)
                .unwrap();
            if index == 16 {
                journal.confirm_control(&[4], 104, false).unwrap();
            }
        }
        let attempt = journal.next(104, false).unwrap().unwrap();
        assert_eq!(attempt.index, 50);
        assert!(matches!(attempt.step, Step::Restart));
        let result =
            journal.record_exchange_for_fixture(50, Err(LinkFailure::restart(error)), 104, false);
        assert_eq!(result.as_ref().unwrap_err().key(), expected);
        assert!(matches!(
            journal.next(104, false),
            Err(JournalError::Stopped)
        ));
        let records = journal_records(directory.path());
        let outcome = records
            .iter()
            .rev()
            .find(|r| r["kind"] == "outcome")
            .unwrap();
        assert_eq!(outcome["index"], 50);
        assert_eq!(outcome["through_index"], 52);
        assert_eq!(outcome["matches"], false);
        assert_eq!(outcome["evidence"], serde_json::json!({"type":"unknown"}));
        assert_eq!(records.last().unwrap()["kind"], "stopped");
        assert_eq!(
            records
                .iter()
                .filter(|r| r["kind"] == "attempted" && r["index"] == 50)
                .count(),
            1
        );
        assert!(!records.iter().any(|r| matches!(
            r["kind"].as_str(),
            Some(
                "cleanup_accounted" | "independent_postconditions_pending" | "independent_readback"
            )
        )));
        // Model cleanup evidence supplied by with_session. Filing must retain
        // it, keep session two absent and preserve quarantine after unload.
        let report = Report {
            result: result.map(|_| unreachable!()),
            sessions: [
                Cleanup {
                    device_close: Some(false),
                    gateway_close: Some(true),
                },
                Cleanup::default(),
            ],
            quarantine: true,
        };
        journal.finish_for_fixture(&report).unwrap();
        let terminal: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.path().join("loopback-terminal.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(terminal["result"], expected);
        assert_eq!(terminal["index"], 50);
        assert_eq!(terminal["quarantine"], true);
        assert_eq!(terminal["physical_success"], false);
        assert_eq!(terminal["functional_effect"], "not_tested");
        assert_eq!(
            terminal["sessions"],
            serde_json::to_value(&report.sessions).unwrap()
        );
        assert!(report.result.is_err());
    }
}

#[test]
fn connected_restart_error_keeps_journal_cancellation_expiry_and_persistence_precedence() {
    use knust::transport::management_session::ManagementSessionError as Error;
    let plan = replacement_plan(3);
    for mode in ["cancelled", "expired", "persistence"] {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal =
            synthetic_journal(&plan, &parent, (mode == "persistence").then_some(6)).unwrap();
        journal.next(104, false).unwrap().unwrap();
        if mode == "expired" {
            journal.expire_monotonic();
        }
        let result = journal.record_exchange_for_fixture(
            0,
            Err(LinkFailure::restart(Error::TargetAckTimeout)),
            104,
            mode == "cancelled",
        );
        assert_eq!(
            result,
            Err(LinkFailure::Journal(match mode {
                "cancelled" => JournalError::Cancelled,
                "expired" => JournalError::Expired,
                "persistence" => JournalError::Persistence,
                _ => unreachable!(),
            }))
        );
        assert!(matches!(
            journal.next(104, false),
            Err(JournalError::Stopped)
        ));
    }
}

struct SyntheticPeer(std::process::Child);
impl Drop for SyntheticPeer {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn connected_peer_runs_only_on_loopback() {
    use knx_selected_product_parser::glass_lite_plan::ReadbackOutcome;
    use std::{
        net::Ipv4Addr,
        process::{Command, Stdio},
        sync::atomic::AtomicBool,
    };
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    for mode in [
        "wrong_preflight",
        "wrong_serial",
        "changed_before",
        "cancelled",
        "stock",
        "insufficient",
        "intent_expired",
        "intent_shortened",
        "verify_shortened",
        "filing_expired",
        "complete",
    ] {
        let extended = matches!(
            mode,
            "complete"
                | "insufficient"
                | "intent_expired"
                | "intent_shortened"
                | "verify_shortened"
                | "filing_expired"
        );
        let mut cmd = Command::new(if extended {
            env!("TASK027_PLAN_SIM_EXTENDED")
        } else {
            env!("TASK027_PLAN_SIM")
        });
        cmd.arg("--synthetic");
        if matches!(mode, "wrong_serial" | "wrong_preflight") {
            cmd.arg("--wrong-serial");
        }
        let mut peer = SyntheticPeer(
            cmd.stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut ready = String::new();
        std::io::BufReader::new(peer.0.stdout.take().unwrap())
            .take(96)
            .read_line(&mut ready)
            .unwrap();
        let mut parts = ready.split_whitespace();
        assert!(parts.next() == Some("READY"));
        let mut scope = replacement_scope();
        scope.gateway = parts.next().unwrap().parse().unwrap();
        assert_eq!(*scope.gateway.ip(), Ipv4Addr::LOCALHOST);
        assert!(parts.next().is_none());
        let clock = || {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs()
        };
        let mut fixture = SuccessorFixture::on_route(scope.gateway);
        scope.expires_at_utc_seconds = clock() + if mode == "insufficient" { 60 } else { 90 };
        let (lease, material) = if extended {
            // The independently inspected peer starts every selected cell at
            // zero. Pin this known synthetic baseline before taking a sample.
            let mut spans = replacement_start().spans.to_vec();
            spans[0].data = &[0];
            let expected = Readback {
                spans: &spans,
                ..replacement_start()
            };
            let proposal = reviewed
                .propose_replacement(scope, &expected, clock())
                .unwrap();
            let selection = selected_input(&fixture, &proposal);
            stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
            let (lease, material) =
                RouteLease::prepared_fixture(&fixture.parent, clock(), &AtomicBool::new(false))
                    .unwrap();
            (lease, Some(material))
        } else {
            (
                RouteLease::synthetic(&fixture.parent, fixture.pins, clock()).unwrap(),
                None,
            )
        };
        let reviewed = material.as_ref().map_or_else(
            || plan.review(plan.digest()).unwrap(),
            |material| material.reviewed().unwrap(),
        );
        let scope = material.as_ref().map_or(scope, |material| material.scope());
        let target = material
            .as_ref()
            .map_or(REPLACEMENT_TARGET, |material| material.target());
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
        let mut approve = |lease: RouteLease, before: Readback<'_>| {
            let proposal = material.as_ref().map_or_else(
                || {
                    reviewed
                        .propose_replacement(scope, &before, clock())
                        .unwrap()
                },
                |material| material.proposal(&before, clock()).unwrap(),
            );
            let review = material.as_ref().map_or_else(
                || test_review(&proposal),
                |material| material.review(&proposal).unwrap(),
            );
            let journal = channel_review(
                lease,
                review,
                &reviewed,
                scope,
                &before,
                &mut fixture.authenticator,
            );
            (journal, proposal.digest().to_owned())
        };
        let (journal, digest) = if mode == "wrong_serial" {
            // Deliberately supply stale synthetic evidence to exercise the
            // separate serial check directly before authorization.
            approve(lease, replacement_start())
        } else {
            let mut report = SamplingReport::default();
            let sampled = lease.sample_loopback(
                &reviewed,
                target,
                &AtomicBool::new(false),
                scope.expires_at_utc_seconds,
                &mut report,
            );
            assert_eq!(report.sections[0].cleanup.device_close, Some(true));
            assert_eq!(report.sections[0].cleanup.gateway_close, Some(true));
            if mode == "wrong_preflight" {
                assert!(matches!(sampled, Err(LinkFailure::Identity)));
                assert_eq!(
                    std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                        .unwrap()
                        .count(),
                    0
                );
                assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
                fixture.unchanged();
                eprintln!(
                    "connected proof wrong_preflight: rejected before challenge, clean closure"
                );
                continue;
            }
            let (lease, sample) = sampled.unwrap();
            assert!(
                report
                    .sections
                    .iter()
                    .all(|section| section.section.is_some()
                        && section.failure.is_none()
                        && section.cleanup.device_close == Some(true)
                        && section.cleanup.gateway_close == Some(true))
            );
            assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
            sample.with_readback(|before| {
                if extended {
                    assert!(
                        before
                            .spans
                            .iter()
                            .all(|span| span.data.iter().all(|byte| *byte == 0))
                    );
                }
                if mode == "changed_before" {
                    // Alter only the last reviewed byte as a negative test.
                    let mut spans = before.spans.to_vec();
                    let mut data = spans[4].data.to_vec();
                    *data.last_mut().unwrap() ^= 1;
                    spans[4].data = &data;
                    approve(
                        lease,
                        Readback {
                            spans: &spans,
                            ..before
                        },
                    )
                } else {
                    approve(lease, before)
                }
            })
        };
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
        let mut journal = journal;
        journal.expire_after_terminal = mode == "filing_expired";
        let verify_index = if mode == "verify_shortened" {
            Some(
                journal
                    .shorten_after_verify_outcome_for_fixture(Duration::from_secs(30))
                    .unwrap(),
            )
        } else {
            None
        };
        if mode == "intent_expired" {
            journal.shorten_after_unload_intent_for_fixture(Duration::ZERO);
        }
        if mode == "intent_shortened" {
            journal.shorten_after_unload_intent_for_fixture(Duration::from_secs(75));
        }
        let cancel = AtomicBool::new(mode == "cancelled");
        let report = journal.run_loopback(
            &reviewed,
            &cancel,
            knust::protocol::AuthorizeRequest::new(0x1234_abcd),
        );
        fixture.unchanged();
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
        let directory = fixture.directory.path().join("replacement-execution");
        let path = directory.join("loopback-terminal.json");
        use std::os::unix::fs::MetadataExt;
        assert_eq!(path.metadata().unwrap().mode() & 0o777, 0o600);
        let terminal: serde_json::Value =
            serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        let refusal = directory.join("loopback-filing-refusal.json");
        let outcome = if mode == "filing_expired" {
            assert_eq!(terminal["result"], "matching_after");
            assert_eq!(refusal.metadata().unwrap().mode() & 0o777, 0o600);
            let saved: serde_json::Value =
                serde_json::from_slice(&std::fs::read(refusal).unwrap()).unwrap();
            assert_eq!(saved["kind"], "download_loopback_filing_refusal.v1");
            assert_eq!(saved["proposal_sha256"], digest);
            assert_eq!(saved["physical_success"], false);
            assert_eq!(saved["quarantine"], true);
            saved
        } else {
            assert!(!refusal.exists());
            terminal.clone()
        };
        assert_eq!(
            outcome["result"],
            report
                .result
                .as_ref()
                .map_or_else(LinkFailure::key, |_| "matching_after")
        );
        assert_eq!(
            terminal["sessions"],
            serde_json::to_value(&report.sessions).unwrap()
        );
        assert_eq!(terminal["quarantine"], report.quarantine);
        assert_eq!(terminal["proposal_sha256"], digest);
        assert_eq!(terminal["physical_success"], false);
        assert_eq!(terminal["functional_effect"], "not_tested");
        let records = journal_records(&directory);
        let attempts = records.iter().filter(|r| r["kind"] == "attempted").count();
        eprintln!("connected proof {mode}: {report:?}, {attempts} attempts");
        match mode {
            "wrong_serial" => assert_eq!(report.result, Err(LinkFailure::Identity)),
            "changed_before" => assert_eq!(report.result, Err(LinkFailure::Changed)),
            "cancelled" => assert_eq!(report.result, Err(LinkFailure::Cancelled)),
            "insufficient" => {
                assert_eq!(report.result, Err(LinkFailure::Budget));
                assert_eq!(attempts, 10);
                assert!(!report.quarantine);
                assert_eq!(report.sessions[0].device_close, Some(true));
                assert_eq!(report.sessions[0].gateway_close, Some(true));
                assert!(
                    records
                        .iter()
                        .any(|record| record["kind"] == "timing_refused"
                            && record["index"] == 10
                            && record["reason"] == "download_link.insufficient_window")
                );
                assert!(
                    !records
                        .iter()
                        .any(|record| record["kind"] == "attempted" && record["index"] == 10)
                );
            }
            "filing_expired" => {
                assert_eq!(report.result, Err(LinkFailure::Expired));
                assert!(report.quarantine);
                assert_eq!(attempts, 51);
                assert_eq!(report.sessions[1].device_close, Some(true));
                assert_eq!(report.sessions[1].gateway_close, Some(true));
                assert_eq!(records.last().unwrap()["kind"], "independent_readback");
            }
            "intent_expired" => {
                use super::replacement::step_journal::JournalError;
                assert_eq!(
                    report.result,
                    Err(LinkFailure::Journal(JournalError::Expired))
                );
                assert_eq!(attempts, 11);
                assert!(report.quarantine);
                assert_eq!(records.last().unwrap()["kind"], "stopped");
                assert_eq!(records.last().unwrap()["index"], 10);
                assert!(
                    !records
                        .iter()
                        .any(|r| r["kind"] == "outcome" && r["index"] == 10)
                );
            }
            "intent_shortened" => {
                assert_eq!(report.result, Err(LinkFailure::Budget));
                assert_eq!(attempts, 11);
                assert!(report.quarantine);
                assert_eq!(records.last().unwrap()["kind"], "timing_refused");
                assert_eq!(records.last().unwrap()["index"], 10);
                assert!(!records.iter().any(|record| record["kind"] == "outcome"
                    && record["index"].as_u64().is_some_and(|index| index >= 10)));
                assert!(!records.iter().any(|record| record["kind"] == "attempted"
                    && record["index"].as_u64().is_some_and(|index| index > 10)));
            }
            "verify_shortened" => {
                assert_eq!(report.result, Err(LinkFailure::Budget));
                assert!(report.quarantine);
                let index = verify_index.unwrap();
                assert_eq!(attempts, index + 1);
                let outcome = records
                    .iter()
                    .find(|record| record["kind"] == "outcome" && record["index"] == index)
                    .unwrap();
                assert_eq!(outcome["matches"], true);
                assert_eq!(records.last().unwrap()["kind"], "outcome");
                assert_eq!(records.last().unwrap()["index"], index);
                assert!(!records.iter().any(|record| {
                    record["kind"] == "attempted"
                        && record["index"]
                            .as_u64()
                            .is_some_and(|later| later > index as u64)
                }));
            }
            "stock" => {
                assert_eq!(attempts, 31);
                assert_eq!(report.result, Err(LinkFailure::MemoryDeadline));
                assert_eq!(report.sessions[0].gateway_close, Some(true));
                assert_eq!(report.sessions[0].device_close, Some(false));
                assert!(report.quarantine);
                assert_eq!(records.last().unwrap()["kind"], "stopped");
                assert_eq!(records.last().unwrap()["index"], 30);
            }
            _ => {
                assert_eq!(report.result, Ok(ReadbackOutcome::MatchingAfter));
                assert_eq!(attempts, 51);
                assert_eq!(report.sessions[1].device_close, Some(true));
                assert_eq!(report.sessions[1].gateway_close, Some(true));
                assert!(report.quarantine);
                assert_eq!(records.last().unwrap()["kind"], "independent_readback");
            }
        }
        if !extended && mode != "stock" {
            assert!(!report.quarantine && attempts <= 10);
        }
        if mode != "cancelled" && mode != "stock" {
            assert_eq!(report.sessions[0].gateway_close, Some(true));
            assert_eq!(report.sessions[0].device_close, Some(true));
        }
        assert!(records.iter().all(|r| r["physical_success"] != true));
    }
}

#[test]
fn connected_dispatch_rejects_external_route_and_preserves_existing_receipt() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    for conflict in [false, true] {
        let directory = private_journal_directory();
        let dir = std::fs::File::open(directory.path()).unwrap();
        let journal = synthetic_journal(&plan, &dir, None).unwrap();
        let path = directory.path().join("loopback-terminal.json");
        if conflict {
            std::fs::write(&path, b"existing").unwrap();
        }
        let report = journal.run_loopback(
            &reviewed,
            &std::sync::atomic::AtomicBool::new(false),
            knust::protocol::AuthorizeRequest::new(0x1234_abcd),
        );
        assert_eq!(journal_records(directory.path()).len(), 1);
        assert!(
            report
                .sessions
                .iter()
                .all(|s| s.gateway_close.is_none() && s.device_close.is_none())
        );
        if conflict {
            assert_eq!(std::fs::read(path).unwrap(), b"existing");
            assert_eq!(
                report.result,
                Err(LinkFailure::Journal(JournalError::Persistence))
            );
            assert!(report.quarantine);
        } else {
            assert_eq!(report.result, Err(LinkFailure::Route));
            let terminal: serde_json::Value =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            assert_eq!(terminal["result"], "download_link.route");
        }
    }
}

#[test]
fn connected_sample_refuses_bad_route_cancel_and_expiry_before_connecting() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    for (case, expected) in [
        ("route", LinkFailure::Route),
        ("address", LinkFailure::Route),
        ("expired", LinkFailure::Expired),
        ("cancel", LinkFailure::Cancelled),
    ] {
        let gateway = if case == "route" {
            replacement_scope().gateway
        } else {
            "127.0.0.1:1".parse().unwrap()
        };
        let fixture = SuccessorFixture::on_route(gateway);
        let lease = RouteLease::synthetic(&fixture.parent, fixture.pins, 100).unwrap();
        let mut report = SamplingReport::default();
        let mut target = REPLACEMENT_TARGET;
        if case == "address" {
            target.address ^= 1;
        }
        let result = lease.sample_loopback(
            &reviewed,
            target,
            &std::sync::atomic::AtomicBool::new(case == "cancel"),
            if case == "expired" { 1 } else { u64::MAX },
            &mut report,
        );
        assert_eq!(result.err(), Some(expected));
        assert_eq!(report, SamplingReport::default());
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
        fixture.unchanged();
    }
}

#[test]
fn lost_gateway_reply_blocks_reacquisition_after_sample() {
    let sink = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = sink.local_addr().unwrap() else {
        unreachable!()
    };
    let fixture = SuccessorFixture::on_route(gateway);
    let acquire = || RouteLease::synthetic(&fixture.parent, fixture.pins, 100);
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut report = SamplingReport::default();
    let result = acquire().unwrap().sample_loopback(
        &reviewed,
        REPLACEMENT_TARGET,
        &std::sync::atomic::AtomicBool::new(false),
        u64::MAX,
        &mut report,
    );
    assert_eq!(result.err(), Some(LinkFailure::Gateway));
    sink.set_nonblocking(true).unwrap();
    assert!(sink.recv(&mut [0; 128]).unwrap() > 0);
    assert_eq!(report.sections[0].cleanup.gateway_close, Some(false));
    assert_eq!(report.sections[0].cleanup.device_close, None);
    assert_eq!(report.sections[0].failure, Some("download_link.gateway"));
    assert!(
        report.sections[1..]
            .iter()
            .all(|section| section.section.is_none())
    );
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(acquire().is_err());
    let next = fixture.directory.path().join("replacement-execution");
    assert_eq!(std::fs::read_dir(&next).unwrap().count(), 1);
    assert!(next.join("sampling.pending").is_file());
    fixture.unchanged();
}

fn review_sockets() -> (
    std::os::unix::net::UnixStream,
    std::os::unix::net::UnixStream,
) {
    use std::os::unix::net::{UnixListener, UnixStream};
    let dir = private_journal_directory();
    let path = dir.path().join("operator");
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    let client = UnixStream::connect(path).unwrap();
    let server = listener.accept().unwrap().0;
    (server, client)
}

fn review_policy() -> crate::macos_peer::ExpectedOperator {
    use nix::unistd::{getegid, geteuid};
    crate::macos_peer::ExpectedOperator::same_account(geteuid().as_raw(), getegid().as_raw())
        .unwrap()
}

#[test]
fn replacement_channel_refuses_ordinary_service_wrong_peer_and_bad_begin() {
    use crate::operator_connection::Error as LinkError;
    use crate::operator_connection::review_channel::Operator;
    use std::io::Write;
    let policy = review_policy();
    let (server, client) = review_sockets();
    assert!(matches!(
        Operator::accept(server, &policy),
        Err(LinkError::RootServiceRequired)
    ));
    assert!(!crate::operator_browser::review_client::trusted_service(
        &client
    ));
    let wrong = crate::macos_peer::ExpectedOperator::same_account(
        nix::unistd::geteuid().as_raw() + 1,
        nix::unistd::getegid().as_raw(),
    )
    .unwrap();
    let (server, _client) = review_sockets();
    assert!(matches!(
        Operator::synthetic(server, &wrong),
        Err(LinkError::OperatorPeerDenied)
    ));
    for body in [
        &b""[..],
        br#"{"schema":1,"operation":"begin_assertion"}"#,
        br#"{"schema":1,"operation":"begin_replacement","target":"other"}"#,
        br#"{"schema":1,"schema":1,"operation":"begin_replacement"}"#,
        &vec![0; 32769],
    ] {
        let (server, mut client) = review_sockets();
        client
            .write_all(&(body.len() as u32).to_be_bytes())
            .unwrap();
        if body.len() <= 32768 {
            client.write_all(body).unwrap();
        }
        client.shutdown(std::net::Shutdown::Write).unwrap();
        assert!(Operator::synthetic(server, &policy).is_err());
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
    }
}

fn channel_review<'p>(
    lease: RouteLease,
    review: knx_selected_product_parser::glass_lite_plan::OperatorReview<'_>,
    reviewed: &knx_selected_product_parser::glass_lite_plan::Reviewed<'p>,
    scope: ProposalScope,
    before: &Readback<'_>,
    authenticator: &mut SoftPasskey,
) -> StepJournal<'p> {
    use crate::{
        operator_browser::review_client::Client, operator_connection::review_channel::Operator,
    };
    let (server, client) = review_sockets();
    std::thread::scope(|threads| {
        let page = threads.spawn(move || {
            let (link, ready) = Client::synthetic(client).unwrap();
            let (submission, run) = submit_in_simulated_page(&ready, authenticator);
            let receipt = link.finish(&submission).unwrap();
            run.confirm(&receipt);
        });
        let operator = Operator::synthetic(server, &review_policy()).unwrap();
        let journal = operator
            .review(lease, review, reviewed, scope, before)
            .unwrap();
        page.join().unwrap();
        journal
    })
}

#[test]
fn replacement_channel_consumes_lost_receipt_and_rejects_trailing_submission() {
    use crate::{
        operator_browser::review_client::Client, operator_connection::review_channel::Operator,
    };
    use std::{io::Write, net::Shutdown};
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    for lost_receipt in [false, true] {
        let mut fixture = SuccessorFixture::new();
        let mut scope = replacement_scope();
        let now = review_clock();
        scope.expires_at_utc_seconds = now + 90;
        let proposal = reviewed.propose_replacement(scope, &before, now).unwrap();
        let selected = selected_input(&fixture, &proposal);
        stage_selection(&fixture, &serde_json::to_vec(&selected).unwrap());
        let acquire = || RouteLease::selected_fixture(&fixture.parent, review_clock());
        let lease = acquire().unwrap();
        let (server, client) = review_sockets();
        let mut inject = client.try_clone().unwrap();
        let key = &mut fixture.authenticator;
        std::thread::scope(|threads| {
            let page = threads.spawn(move || {
                let (link, ready) = Client::synthetic(client).unwrap();
                let view: serde_json::Value = unique_json(&ready).unwrap();
                let assertion = sign(
                    key,
                    serde_json::from_value(view["options"].clone()).unwrap(),
                );
                let credential: serde_json::Value = unique_json(&assertion).unwrap();
                let body =
                    serde_json::to_vec(&serde_json::json!({"credential":credential})).unwrap();
                if lost_receipt {
                    assert!(link.finish(&body).is_err());
                } else {
                    let mut frame = (body.len() as u32).to_be_bytes().to_vec();
                    frame.extend_from_slice(&body);
                    frame.push(1);
                    inject.write_all(&frame).unwrap();
                    inject.shutdown(Shutdown::Write).unwrap();
                    // Keep the read half open until the server rejects the
                    // extra byte. A full peer close can fail socket setup
                    // before the trailing data check on macOS.
                    inject.set_nonblocking(false).unwrap();
                    inject
                        .set_read_timeout(Some(Duration::from_secs(3)))
                        .unwrap();
                    assert_eq!(inject.read(&mut [0]).unwrap(), 0);
                }
            });
            let mut operator = Operator::synthetic(server, &review_policy()).unwrap();
            operator.interrupt_receipt = lost_receipt;
            let result = operator.review(lease, test_review(&proposal), &reviewed, scope, &before);
            use crate::operator_connection::Error as LinkError;
            assert_eq!(
                result.err(),
                Some(if lost_receipt {
                    LinkError::Io
                } else {
                    LinkError::InvalidFrame
                })
            );
            page.join().unwrap();
        });
        let next = fixture.directory.path().join("replacement-execution");
        if lost_receipt {
            assert!(next.join("replacement-assertion.json").is_file());
            assert_eq!(journal_records(&next).len(), 1);
            assert!(acquire().is_err());
        } else {
            assert_eq!(std::fs::read_dir(&next).unwrap().count(), 0);
            assert!(acquire().is_ok());
        }
        fixture.unchanged();
    }
}

#[test]
fn sampling_deadline_also_bounds_gateway_setup_and_keeps_uncertain_route_fenced() {
    use std::sync::atomic::AtomicBool;
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    // A local sink observes the attempt but cannot confirm a gateway close.
    let sink = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = sink.local_addr().unwrap() else {
        unreachable!()
    };
    let fixture = SuccessorFixture::on_route(gateway);
    let acquire = || RouteLease::synthetic(&fixture.parent, fixture.pins, 100);
    let lease = acquire().unwrap();
    let mut report = SamplingReport::default();
    let started = Instant::now();
    let result = lease.sample_loopback(
        &reviewed,
        REPLACEMENT_TARGET,
        &AtomicBool::new(false),
        review_clock() + 2,
        &mut report,
    );
    assert!(matches!(result, Err(LinkFailure::Gateway)));
    assert!(started.elapsed() < Duration::from_secs(6));
    assert!(report.sections[1..].iter().all(|s| s.section.is_none()));
    assert_eq!(report.sections[0].cleanup.gateway_close, Some(false));
    assert_eq!(report.sections[0].failure, Some("download_link.gateway"));
    sink.set_nonblocking(true).unwrap();
    assert!(sink.recv(&mut [0; 128]).unwrap() > 0);
    assert!(acquire().is_err());
    fixture.unchanged();
}

fn handler_material(
    gateway: std::net::SocketAddrV4,
) -> (
    SuccessorFixture,
    RouteLease,
    super::replacement::successor::material::Prepared,
    crate::macos_peer::ExpectedOperator,
) {
    let fixture = SuccessorFixture::on_route(gateway);
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut scope = replacement_scope();
    scope.gateway = gateway;
    scope.expires_at_utc_seconds = review_clock() + 90;
    // Independent peer baseline, pinned before any sample or challenge.
    let mut spans = replacement_start().spans.to_vec();
    spans[0].data = &[0];
    let before = Readback {
        spans: &spans,
        ..replacement_start()
    };
    let proposal = reviewed
        .propose_replacement(scope, &before, review_clock())
        .unwrap();
    let selection = selected_input(&fixture, &proposal);
    stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
    let uid = nix::unistd::geteuid().as_raw();
    let gid = nix::unistd::getegid().as_raw();
    stage_test_host(&fixture, gateway, uid, gid);
    let (mut lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        review_clock(),
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let policy =
        crate::macos_service::replacement_host::fixture(&mut lease, review_clock(), uid, gid)
            .unwrap();
    (fixture, lease, material, policy)
}

#[test]
fn replacement_handler_denies_expiry_cancel_and_changed_inputs_before_contact() {
    use crate::operator_connection::review_channel::{
        Cancellation, Handler, HandlerFailure, Operator, Recording,
    };
    use std::io::Write;
    for case in [
        "expired",
        "cancelled",
        "changed",
        "host",
        "unbound",
        "crossed",
    ] {
        let sink = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
        let std::net::SocketAddr::V4(gateway) = sink.local_addr().unwrap() else {
            unreachable!()
        };
        let (fixture, mut lease, mut material, policy) = handler_material(gateway);
        let (server, mut client) = review_sockets();
        let begin = br#"{"schema":1,"operation":"begin_replacement"}"#;
        client
            .write_all(&(begin.len() as u32).to_be_bytes())
            .unwrap();
        client.write_all(begin).unwrap();
        let mut operator = Operator::synthetic(server, &policy).unwrap();
        let cancellation = Cancellation::default();
        match case {
            "expired" => operator.expire_for_fixture(),
            "cancelled" => cancellation.cancel(),
            "crossed" => {
                let other = std::net::SocketAddrV4::new(*gateway.ip(), gateway.port() ^ 1);
                material = handler_material(other).2;
            }
            "unbound" => {
                drop(lease);
                lease = RouteLease::selected_fixture(&fixture.parent, review_clock()).unwrap();
            }
            "changed" | "host" => {
                let name = if case == "host" {
                    "replacement-host.json"
                } else {
                    "replacement-material.json"
                };
                let path = fixture.directory.path().join(name);
                let mut changed = std::fs::read(&path).unwrap();
                changed.push(b'\n');
                std::fs::write(path, changed).unwrap();
            }
            _ => unreachable!(),
        }
        let report = Handler::new(operator, lease, material, cancellation)
            .run_loopback(knust::protocol::AuthorizeRequest::new(0x1234_abcd));
        assert_eq!(report.sampling, SamplingReport::default());
        assert_eq!(report.recording, Recording::NotStarted);
        assert!(report.dispatch.is_none());
        match case {
            "expired" => assert!(matches!(
                report.result,
                Err(HandlerFailure::Operator(
                    crate::operator_connection::Error::Timeout
                ))
            )),
            "cancelled" => assert_eq!(report.result, Err(HandlerFailure::Cancelled)),
            "changed" | "host" | "unbound" | "crossed" => {
                assert!(matches!(report.result, Err(HandlerFailure::Material(_))))
            }
            _ => unreachable!(),
        }
        sink.set_nonblocking(true).unwrap();
        assert_eq!(
            sink.recv(&mut [0; 128]).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(client.read(&mut [0]).unwrap(), 0);
        assert_eq!(
            std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
                .unwrap()
                .count(),
            0
        );
        fixture.unchanged();
    }
}

#[test]
fn replacement_handler_composes_review_and_preserves_terminal_on_cancel_or_lost_receipt() {
    use crate::{
        operator_browser::review_client::Client,
        operator_connection::review_channel::{Cancellation, HandlerFailure, Recording},
    };
    use knx_selected_product_parser::glass_lite_plan::ReadbackOutcome;
    use std::{
        process::{Command, Stdio},
        sync::atomic::AtomicBool,
    };
    for outcome in ["recorded", "cancelled", "lost"] {
        let mut peer = SyntheticPeer(
            Command::new(env!("TASK027_PLAN_SIM_EXTENDED"))
                .arg("--synthetic")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap(),
        );
        let mut ready = String::new();
        std::io::BufReader::new(peer.0.stdout.take().unwrap())
            .take(96)
            .read_line(&mut ready)
            .unwrap();
        let mut parts = ready.split_whitespace();
        assert_eq!(parts.next(), Some("READY"));
        let gateway: std::net::SocketAddrV4 = parts.next().unwrap().parse().unwrap();
        assert_eq!(*gateway.ip(), std::net::Ipv4Addr::LOCALHOST);
        assert!(parts.next().is_none());
        let (mut fixture, lease, material, policy) = handler_material(gateway);
        let endpoint_directory = &fixture.directory;
        let decoy =
            std::os::unix::net::UnixListener::bind(endpoint_directory.path().join("operator.sock"))
                .unwrap();
        decoy.set_nonblocking(true).unwrap();
        let cancellation = Cancellation::default();
        let signal = cancellation.clone();
        let parent = fixture.parent.try_clone().unwrap();
        let mut endpoint = crate::macos_service::review_endpoint::Endpoint::fixture(
            endpoint_directory.path(),
            lease,
            material,
            policy,
            cancellation,
            Instant::now() + Duration::from_secs(110),
        )
        .unwrap();
        endpoint.interrupt_receipt = outcome == "lost";
        let client_directory = endpoint_directory.path();
        let key = &mut fixture.authenticator;
        let report = std::thread::scope(|threads| {
            let page = threads.spawn(move || {
                let (link, ready) = Client::fixture_connect(
                    client_directory,
                    Instant::now() + Duration::from_secs(110),
                    false,
                )
                .unwrap();
                assert!(
                    std::os::unix::net::UnixStream::connect(
                        client_directory.join("replacement.sock")
                    )
                    .is_err()
                );
                let (submission, page) = submit_in_simulated_page(&ready, key);
                if outcome == "cancelled" {
                    signal.cancel();
                    signal.cancel();
                }
                let receipt = link.finish(&submission);
                if outcome == "lost" {
                    assert!(receipt.is_err());
                } else {
                    page.confirm(&receipt.unwrap());
                }
                // Neither receipt nor a surviving reservation can be reopened
                // as another invocation, whether the first handler still runs.
                assert!(
                    RouteLease::prepared_fixture(&parent, review_clock(), &AtomicBool::new(false))
                        .is_err()
                );
            });
            let report = endpoint
                .admit()
                .unwrap()
                .run_loopback(knust::protocol::AuthorizeRequest::new(0x1234_abcd));
            page.join().unwrap();
            report
        });
        assert_eq!(
            decoy.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(endpoint_directory.path().join("replacement.sock").exists());
        assert!(
            report
                .sampling
                .sections
                .iter()
                .all(|section| section.section.is_some()
                    && section.failure.is_none()
                    && section.cleanup.device_close == Some(true)
                    && section.cleanup.gateway_close == Some(true))
        );
        let dispatch = report.dispatch.as_ref().unwrap();
        let directory = fixture.directory.path().join("replacement-execution");
        let terminal: serde_json::Value = serde_json::from_slice(
            &std::fs::read(directory.join("loopback-terminal.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            terminal["sessions"],
            serde_json::to_value(&dispatch.sessions).unwrap()
        );
        assert_eq!(terminal["quarantine"], dispatch.quarantine);
        assert_eq!(terminal["physical_success"], false);
        assert!(directory.join("replacement-assertion.json").is_file());
        if outcome == "recorded" {
            assert_eq!(report.result, Ok(()));
            assert_eq!(report.recording, Recording::ReceiptSent);
            assert_eq!(dispatch.result, Ok(ReadbackOutcome::MatchingAfter));
            assert_eq!(terminal["result"], "matching_after");
        } else {
            assert_eq!(dispatch.result, Err(LinkFailure::Cancelled));
            assert!(!dispatch.quarantine);
            assert!(
                dispatch.sessions.iter().all(
                    |session| session.device_close.is_none() && session.gateway_close.is_none()
                )
            );
            assert_eq!(terminal["result"], "download_link.cancelled");
            if outcome == "cancelled" {
                assert_eq!(report.result, Err(HandlerFailure::Cancelled));
                assert_eq!(report.recording, Recording::ReceiptSent);
            } else {
                assert_eq!(
                    report.result,
                    Err(HandlerFailure::Operator(
                        crate::operator_connection::Error::Io
                    ))
                );
                assert_eq!(report.recording, Recording::Uncertain);
            }
        }
        assert!(
            RouteLease::prepared_fixture(&fixture.parent, review_clock(), &AtomicBool::new(false))
                .is_err()
        );
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
        fixture.unchanged();
    }
}

#[test]
fn loopback_cannot_use_a_device_journal_or_publish_a_rehearsal_receipt() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = ProposalScope {
        gateway: "10.18.3.9:3671".parse().unwrap(),
        ..replacement_scope()
    };
    let proposal = reviewed
        .propose_device_replacement(scope, &before, 100)
        .unwrap();
    let (mut verifier, mut authenticator) = verifier_fixture();
    let response = sign(
        &mut authenticator,
        verifier.begin_replacement(&proposal, 100).unwrap(),
    );
    let reservation = private_journal_directory();
    let parent = std::fs::File::open(reservation.path()).unwrap();
    let directory = private_journal_directory();
    let file = std::fs::File::open(directory.path()).unwrap();
    let journal = verifier
        .synthetic_replacement(&proposal, &response, 101, &parent, false)
        .unwrap()
        .synthetic_journal(&reviewed, scope, &before, 102, &file, None)
        .unwrap();
    let report = journal.run_loopback(
        &reviewed,
        &std::sync::atomic::AtomicBool::new(false),
        knust::protocol::AuthorizeRequest::new(0x1234_abcd),
    );
    assert_eq!(report.result, Err(LinkFailure::Route));
    assert!(report.quarantine);
    assert!(
        report
            .sessions
            .iter()
            .all(|s| s.device_close.is_none() && s.gateway_close.is_none())
    );
    assert_eq!(journal_records(directory.path()).len(), 1);
    assert!(!directory.path().join("loopback-terminal.json").exists());
}
