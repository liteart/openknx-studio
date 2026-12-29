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

fn device_material() -> Vec<u8> {
    let mut value: serde_json::Value = unique_json(&input_bytes()).unwrap();
    value["schema"] = 2.into();
    value["purpose"] = "temporary_physical_replacement".into();
    serde_json::to_vec(&value).unwrap()
}

#[test]
fn device_purpose_survives_preparation_display_assertion_and_journal() {
    use super::replacement::successor::{RouteLease, preparation};
    let gateway = "10.18.3.9:3671".parse().unwrap();
    let (mut fixture, mut value) = preparation_on_route(gateway, device_material());
    let now = review_clock();
    value["expires_at_utc_seconds"] = (now + 300).into();
    write_preparation(&fixture, &value);
    preparation::fixture(&fixture.parent, || Ok(now)).unwrap();
    let (lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        now,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let reviewed = material.reviewed().unwrap();
    let scope = material.scope();
    let before = replacement_start();
    let rehearsal = reviewed.propose_replacement(scope, &before, now).unwrap();
    assert!(material.review(&rehearsal).is_err());
    let proposal = material.proposal(&before, now).unwrap();
    assert!(proposal.is_device_replacement() && material.is_device_replacement());
    assert_ne!(rehearsal.digest(), proposal.digest());
    let (pending, ready) = lease
        .present(
            material.review(&proposal).unwrap(),
            &reviewed,
            scope,
            &before,
            now,
        )
        .unwrap();
    let page: serde_json::Value = unique_json(&ready).unwrap();
    assert!(page["schema"] == 2 && page["status"] == "device_replacement_ready");
    assert!(page["proposal"] == proposal.private_record());
    assert!(page["physical_authorization"] == false);
    let (submission, run) = submit_in_simulated_page(&ready, &mut fixture.authenticator);
    let (journal, recorded) = pending
        .submit(&submission, &reviewed, scope, &before, review_clock())
        .unwrap();
    run.confirm(&recorded);
    let receipt: serde_json::Value = unique_json(&recorded).unwrap();
    assert_eq!(
        receipt,
        serde_json::json!({"schema":2,"status":"device_replacement_recorded","proposal_digest":proposal.digest()})
    );
    let path = fixture.directory.path().join("replacement-execution");
    let records = journal_records(&path);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["kind"], "device_step_journal.v2");
    let saved: serde_json::Value =
        unique_json(&std::fs::read(path.join("replacement-assertion.json")).unwrap()).unwrap();
    let binding = &saved["replacement_assertion"]["replacement"];
    assert_eq!(binding["kind"], "glass_lite_replacement.v2");
    assert!(binding["proposal"] == proposal.private_record());
    assert_eq!(records[0]["physical_success"], false);
    assert_eq!(records[0]["proposal_sha256"], proposal.digest());
    drop(journal);
    assert!(RouteLease::selected_fixture(&fixture.parent, review_clock()).is_err());
    fixture.unchanged();
}

#[test]
fn unselected_device_purpose_never_issues_a_challenge() {
    use super::replacement::successor::{RouteLease, preparation};
    let gateway = "10.18.3.9:3671".parse().unwrap();
    let now = 100;
    let scope = ProposalScope {
        gateway,
        ..replacement_scope()
    };
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let device = reviewed
        .propose_device_replacement(scope, &before, now)
        .unwrap();
    let rehearsal = reviewed.propose_replacement(scope, &before, now).unwrap();
    for (material, pin) in [(input_bytes(), &device), (device_material(), &rehearsal)] {
        let fixture = SuccessorFixture::on_route(gateway);
        let selected = selected_input(&fixture, pin);
        stage_selection(&fixture, &serde_json::to_vec(&selected).unwrap());
        replace_input(&fixture, &selected, &material);
        let (lease, prepared) = RouteLease::prepared_fixture(
            &fixture.parent,
            now,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
        assert!(prepared.proposal(&before, now).is_err());
        assert!(
            lease
                .present(test_review(pin), &reviewed, scope, &before, now)
                .is_err()
        );
        fixture.unchanged();
    }
    for (schema, purpose) in [
        (1, serde_json::json!("temporary_physical_replacement")),
        (1, serde_json::json!(null)),
        (2, serde_json::json!(null)),
        (2, serde_json::json!("Rehearsal")),
        (2, serde_json::json!("device")),
        (
            2,
            serde_json::json!({"temporary_physical_replacement":null}),
        ),
    ] {
        let mut value: serde_json::Value = unique_json(&input_bytes()).unwrap();
        value["schema"] = schema.into();
        value["purpose"] = purpose;
        let (fixture, value) = preparation_on_route(gateway, serde_json::to_vec(&value).unwrap());
        write_preparation(&fixture, &value);
        assert!(preparation::fixture(&fixture.parent, || Ok(now)).is_err());
        assert!(
            !fixture
                .directory
                .path()
                .join("replacement-selection.json")
                .exists()
        );
    }
    let (fixture, value) =
        preparation_on_route("127.0.0.1:3671".parse().unwrap(), device_material());
    write_preparation(&fixture, &value);
    assert!(preparation::fixture(&fixture.parent, || Ok(now)).is_err());
}
