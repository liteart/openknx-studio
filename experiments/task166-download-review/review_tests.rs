// SPDX-License-Identifier: Apache-2.0
// Only a software authenticator and a simulated DOM. Keep payloads out of logs.
fn review_clock() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

struct PageRun {
    child: std::process::Child,
    deadline: Instant,
    dir: tempfile::TempDir,
}

impl Drop for PageRun {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl PageRun {
    fn wait_step(&self) {
        assert!(Instant::now() < self.deadline, "simulated page timed out");
        std::thread::sleep(Duration::from_millis(10));
    }

    fn confirm(mut self, receipt: &[u8]) {
        use std::io::Write;
        assert!(receipt.len() <= 1024);
        self.child.stdin.take().unwrap().write_all(receipt).unwrap();
        loop {
            if let Some(status) = self.child.try_wait().unwrap() {
                assert!(status.success(), "page rejected the recorded receipt");
                return;
            }
            self.wait_step();
        }
    }
}

fn submit_in_simulated_page(ready: &[u8], authenticator: &mut SoftPasskey) -> (Vec<u8>, PageRun) {
    use std::{
        fs,
        process::{Command, Stdio},
    };
    let input: serde_json::Value = unique_json(ready).unwrap();
    assert!(input["options"]["publicKey"]["userVerification"] == "required");
    let options = serde_json::from_value(input["options"].clone()).unwrap();
    let assertion = sign(authenticator, options);
    let dir = private_journal_directory();
    fs::write(dir.path().join("ready.json"), ready).unwrap();
    fs::write(dir.path().join("assertion.json"), assertion).unwrap();
    let child = Command::new("node")
        .args(["src/operator_browser/review_test.mjs", "--roundtrip"])
        .arg(dir.path())
        .env_remove("NODE_OPTIONS")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut run = PageRun {
        child,
        deadline: Instant::now() + Duration::from_secs(10),
        dir,
    };
    let submission = crate::operator_browser::review_bridge::exercise(ready, |bytes| {
        assert!(bytes == ready);
        while !run.dir.path().join("submitted").exists() {
            assert!(
                run.child.try_wait().unwrap().is_none(),
                "page rejected the exchange"
            );
            run.wait_step();
        }
        let path = run.dir.path().join("submission.json");
        assert!(fs::symlink_metadata(&path).is_ok_and(|m| m.is_file() && m.len() <= 32_768));
        fs::read(path).unwrap()
    });
    (submission, run)
}

#[test]
fn selected_page_submits_its_own_assertion_once() {
    use super::replacement::successor::RouteLease;
    let mut fixture = SuccessorFixture::new();
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let mut scope = replacement_scope();
    let now = review_clock();
    scope.expires_at_utc_seconds = now + 300;
    let proposal = reviewed.propose_replacement(scope, &before, now).unwrap();
    stage_selection(
        &fixture,
        &serde_json::to_vec(&selected_input(&fixture, &proposal)).unwrap(),
    );
    let lease = RouteLease::selected_fixture(&fixture.parent, now).unwrap();
    let (pending, ready) = lease
        .present(test_review(&proposal), &reviewed, scope, &before, now)
        .unwrap();
    let page: serde_json::Value = unique_json(&ready).unwrap();
    assert!(page["proposal"] == proposal.private_record());
    assert!(page["proposal_digest"] == proposal.digest());
    assert!(page["expires_at_utc_seconds"] == now + LIFETIME);
    assert!(page["effects"] == TEST_EFFECTS && page["recovery"] == TEST_RECOVERY);
    let (submission, run) = submit_in_simulated_page(&ready, &mut fixture.authenticator);
    let (journal, recorded) = pending
        .submit(&submission, &reviewed, scope, &before, review_clock())
        .unwrap();
    run.confirm(&recorded);
    let receipt: serde_json::Value = unique_json(&recorded).unwrap();
    assert!(
        receipt
            == serde_json::json!({"schema":1, "status":"replacement_recorded",
        "proposal_digest":proposal.digest()})
    );
    let path = fixture.directory.path().join("replacement-execution");
    assert_eq!(journal_records(&path).len(), 1);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
    drop(journal);
    assert!(RouteLease::selected_fixture(&fixture.parent, review_clock()).is_err());
    fixture.unchanged();
}

#[test]
fn page_denies_wrong_material_replay_and_client_selected_fields() {
    use super::replacement::successor::RouteLease;
    let mut fixture = SuccessorFixture::new();
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    stage_selection(
        &fixture,
        &serde_json::to_vec(&selected_input(&fixture, &proposal)).unwrap(),
    );
    let open = |scope| {
        RouteLease::selected_fixture(&fixture.parent, 100)
            .unwrap()
            .present(test_review(&proposal), &reviewed, scope, &before, 100)
    };
    let mut wrong = scope;
    wrong.operation_id[0] ^= 1;
    assert!(open(wrong).is_err());
    let (pending, ready) = open(scope).unwrap();
    let page: serde_json::Value = unique_json(&ready).unwrap();
    assert!(page["expires_at_utc_seconds"] == 150);
    let options = serde_json::from_value(page["options"].clone()).unwrap();
    let signed = sign(&mut fixture.authenticator, options);
    let assertion = std::str::from_utf8(&signed).unwrap();
    let valid = format!(r#"{{"credential":{assertion}}}"#);
    let extra = format!(r#"{{"credential":{assertion},"proposal_digest":"alternate"}}"#);
    let duplicate = format!(r#"{{"credential":{assertion},"credential":{assertion}}}"#);
    assert!(
        pending
            .submit(extra.as_bytes(), &reviewed, scope, &before, 101)
            .is_err()
    );
    for bytes in [
        valid.as_bytes(),
        duplicate.as_bytes(),
        b"[]",
        b"{}",
        &vec![b' '; 32_769],
    ] {
        let (pending, _) = open(scope).unwrap();
        assert!(
            pending
                .submit(bytes, &reviewed, scope, &before, 101)
                .is_err()
        );
    }
    assert_eq!(
        std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    fixture.unchanged();
}
