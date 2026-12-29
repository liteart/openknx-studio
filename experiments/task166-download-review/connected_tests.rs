// SPDX-License-Identifier: Apache-2.0
// Only in the isolated development build. The peer is a separate executable.
use super::replacement::step_journal::connected::Failure as LinkFailure;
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
        if mode == "wrong_serial" {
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
            .take(1850)
            .read_line(&mut ready)
            .unwrap();
        let mut parts = ready.split_whitespace();
        assert!(parts.next() == Some("READY"));
        let mut scope = replacement_scope();
        scope.gateway = parts.next().unwrap().parse().unwrap();
        assert_eq!(*scope.gateway.ip(), Ipv4Addr::LOCALHOST);
        let hex = parts.next().unwrap();
        assert!(hex.len() == 1736 && hex.is_ascii() && parts.next().is_none());
        let mut image: Vec<_> = (0..1736)
            .step_by(2)
            .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
            .collect();
        if mode == "changed_before" {
            image[867] ^= 1;
        }
        let spans = [
            (0x4000, 0, 1),
            (0x4003, 1, 3),
            (0x4201, 3, 6),
            (0x4400, 6, 370),
            (0x456c, 370, 868),
        ]
        .map(|(address, start, end)| ReadbackSpan {
            address,
            data: &image[start..end],
        });
        let before = Readback {
            target: REPLACEMENT_TARGET,
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        scope.expires_at_utc_seconds = now + 90;
        let proposal = reviewed.propose_replacement(scope, &before, now).unwrap();
        let mut fixture = SuccessorFixture::on_route(scope.gateway);
        let (pending, challenge) =
            Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), now)
                .unwrap();
        let response = sign(&mut fixture.authenticator, challenge);
        let journal = pending
            .finish(&response, &reviewed, scope, &before, now)
            .unwrap();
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
        assert_eq!(terminal["proposal_sha256"], proposal.digest());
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
