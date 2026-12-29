// SPDX-License-Identifier: Apache-2.0
// Only in the isolated development build. The peer is a separate executable.
use super::replacement::{
    step_journal::connected::{Cleanup as LinkCleanup, Failure as LinkFailure},
    successor::RouteLease,
};
use std::io::{BufRead as _, Read as _};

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
        "complete",
    ] {
        let mut cmd = Command::new(if mode == "complete" {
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
        let lease = RouteLease::synthetic(&fixture.parent, fixture.pins, clock()).unwrap();
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
        scope.expires_at_utc_seconds = clock() + 90;
        let mut approve = |lease: RouteLease, before: Readback<'_>| {
            let proposal = reviewed
                .propose_replacement(scope, &before, clock())
                .unwrap();
            let (pending, ready) = lease
                .present(test_review(&proposal), &reviewed, scope, &before, clock())
                .unwrap();
            let (submission, run) = submit_in_simulated_page(&ready, &mut fixture.authenticator);
            let (journal, receipt) = pending
                .submit(&submission, &reviewed, scope, &before, clock())
                .unwrap();
            run.confirm(&receipt);
            (journal, proposal.digest().to_owned())
        };
        let (journal, digest) = if mode == "wrong_serial" {
            // Deliberately supply stale synthetic evidence to exercise the
            // separate serial check directly before authorization.
            approve(lease, replacement_start())
        } else {
            let mut cleanup = LinkCleanup::default();
            let sampled = lease.sample_loopback(
                &reviewed,
                REPLACEMENT_TARGET,
                &AtomicBool::new(false),
                scope.expires_at_utc_seconds,
                &mut cleanup,
            );
            assert_eq!(cleanup.device_close, Some(true));
            assert_eq!(cleanup.gateway_close, Some(true));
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
            assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
            sample.with_readback(|before| {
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
        assert_eq!(
            terminal["result"],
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
        if mode != "complete" && mode != "stock" {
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
        let mut cleanup = LinkCleanup::default();
        let mut target = REPLACEMENT_TARGET;
        if case == "address" {
            target.address ^= 1;
        }
        let result = lease.sample_loopback(
            &reviewed,
            target,
            &std::sync::atomic::AtomicBool::new(case == "cancel"),
            if case == "expired" { 1 } else { u64::MAX },
            &mut cleanup,
        );
        assert_eq!(result.err(), Some(expected));
        assert_eq!(cleanup, LinkCleanup::default());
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
    let mut cleanup = LinkCleanup::default();
    let result = acquire().unwrap().sample_loopback(
        &reviewed,
        REPLACEMENT_TARGET,
        &std::sync::atomic::AtomicBool::new(false),
        u64::MAX,
        &mut cleanup,
    );
    assert_eq!(result.err(), Some(LinkFailure::Gateway));
    sink.set_nonblocking(true).unwrap();
    assert!(sink.recv(&mut [0; 128]).unwrap() > 0);
    assert_eq!(cleanup.gateway_close, Some(false));
    assert_eq!(cleanup.device_close, None);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(acquire().is_err());
    let next = fixture.directory.path().join("replacement-execution");
    assert_eq!(std::fs::read_dir(&next).unwrap().count(), 1);
    assert!(next.join("sampling.pending").is_file());
    fixture.unchanged();
}
