// SPDX-License-Identifier: Apache-2.0
// Offline synthetic successor proofs only. No transport or terminal input.

fn with_execution_binding(
    bound_host: bool,
    inspect: impl FnOnce(&SuccessorFixture, &mut StepJournal<'_>),
) {
    use super::replacement::successor::RouteLease;
    let gateway = "10.18.6.9:3671".parse().unwrap();
    let mut fixture = SuccessorFixture::on_route(gateway);
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut scope = replacement_scope();
    scope.gateway = gateway;
    scope.expires_at_utc_seconds = review_clock() + 300;
    let before = replacement_start();
    let proposal = reviewed
        .propose_device_replacement(scope, &before, review_clock())
        .unwrap();
    let selection = selected_input_with_material(&fixture, &proposal, device_material());
    stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
    let uid = nix::unistd::geteuid().as_raw();
    let gid = nix::unistd::getegid().as_raw();
    if bound_host {
        stage_test_host(&fixture, gateway, uid, gid);
    }
    let (mut lease, material) = RouteLease::prepared_fixture(
        &fixture.parent,
        review_clock(),
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    if bound_host {
        crate::macos_service::replacement_host::fixture(&mut lease, review_clock(), uid, gid)
            .unwrap();
    }
    let reviewed = material.reviewed().unwrap();
    let proposal = material.proposal(&before, review_clock()).unwrap();
    let (pending, ready) = lease
        .present(
            material.review(&proposal).unwrap(),
            &reviewed,
            material.scope(),
            &before,
            review_clock(),
        )
        .unwrap();
    let ready: serde_json::Value = unique_json(&ready).unwrap();
    let signed = sign(
        &mut fixture.authenticator,
        serde_json::from_value(ready["options"].clone()).unwrap(),
    );
    let credential: serde_json::Value = unique_json(&signed).unwrap();
    let body = serde_json::to_vec(&serde_json::json!({"credential":credential})).unwrap();
    let (mut journal, receipt) = pending
        .submit(&body, &reviewed, material.scope(), &before, review_clock())
        .unwrap();
    let receipt: serde_json::Value = unique_json(&receipt).unwrap();
    assert_eq!(receipt["status"], "device_replacement_recorded");
    let records = journal_records(&fixture.directory.path().join("replacement-execution"));
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["kind"], "device_step_journal.v2");
    assert_eq!(records[0]["proposal_sha256"], proposal.digest());
    assert_eq!(records[0]["physical_success"], false);
    inspect(&fixture, &mut journal);
    drop(journal);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(RouteLease::selected_fixture(&fixture.parent, review_clock()).is_err());
    fixture.unchanged();
}

#[test]
fn execution_binding_keeps_the_original_lock_through_all_synthetic_outcomes() {
    with_execution_binding(true, |fixture, journal| {
        let started = Instant::now();
        for expected in 0..51 {
            let attempt = journal.next(review_clock(), false).unwrap().unwrap();
            assert_eq!(attempt.index, expected);
            if expected < 2 {
                assert!(matches!(
                    (expected, attempt.step),
                    (0, Step::Connect) | (1, Step::Descriptor(0x0705))
                ));
            }
            journal
                .record(expected, exact_outcome(attempt.step), review_clock(), false)
                .unwrap();
            if expected == 16 {
                journal
                    .confirm_control(&[4], review_clock(), false)
                    .unwrap();
            }
            assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
        }
        let records = journal_records(&fixture.directory.path().join("replacement-execution"));
        assert!(journal.next(review_clock(), false).unwrap().is_none());
        assert_eq!(records.len(), 105);
        assert_eq!(records[104]["kind"], "independent_postconditions_pending");
        assert_eq!(records[104]["physical_success"], false);
        println!(
            "Synthetic device journal only, 51 supplied outcomes and 105 records in {} ms",
            started.elapsed().as_millis()
        );
        assert_eq!(records[3]["kind"], "attempted");
        assert_eq!(records[3]["index"], 1);
        assert_eq!(records[4]["kind"], "outcome");
        assert_eq!(records[4]["matches"], true);
        assert!(
            records
                .iter()
                .all(|record| record["physical_success"] != true)
        );
    });
}

#[test]
fn execution_binding_genuine_device_review_without_host_cannot_expose_an_intent() {
    with_execution_binding(false, |fixture, journal| {
        let path = fixture
            .directory
            .path()
            .join("replacement-execution/download-steps.jsonl");
        let original = std::fs::read(&path).unwrap();
        assert!(journal.next(review_clock(), false).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), original);
        assert_eq!(
            journal.next(review_clock(), false).err(),
            Some(JournalError::Stopped)
        );
        assert_eq!(std::fs::read(&path).unwrap(), original);
    });
}

#[test]
fn execution_binding_tamper_after_durable_connect_never_appends_or_revives() {
    // Each mutation consumes a separate witness.
    for case in [
        "journal",
        "journal_inode",
        "receipt",
        "receipt_inode",
        "extra",
        "extra_dir",
        "directory",
        "lock",
        "prior",
        "prior_execution",
        "selection",
        "host",
        "material",
        "product",
        "mode",
        "link",
    ] {
        with_execution_binding(true, |fixture, journal| {
            let attempt = journal.next(review_clock(), false).unwrap().unwrap();
            assert!(matches!(attempt.step, Step::Connect));
            journal
                .record(
                    attempt.index,
                    exact_outcome(attempt.step),
                    review_clock(),
                    false,
                )
                .unwrap();
            let root = fixture.directory.path();
            let directory = root.join("replacement-execution");
            let record = directory.join("download-steps.jsonl");
            let clean = std::fs::read(&record).unwrap();
            let backup = private_journal_directory();
            let saved = backup.path().join("saved");
            let path = match case {
                "receipt" | "receipt_inode" | "link" => {
                    directory.join("replacement-assertion.json")
                }
                "lock" => root.join("enrollment.lock"),
                "prior" => root.join("verified-assertion.json"),
                "prior_execution" => root
                    .join("execution")
                    .join(fixture.prior_files.keys().next().unwrap()),
                "selection" => root.join("replacement-selection.json"),
                "host" => root.join("replacement-host.json"),
                "material" => root.join("replacement-material.json"),
                "product" => root.join("replacement.knxprod"),
                _ => record.clone(),
            };
            let original = std::fs::read(&path).unwrap();
            match case {
                "extra" => {
                    std::fs::write(directory.join("unexpected"), b"retained evidence").unwrap()
                }
                "extra_dir" => std::fs::create_dir(directory.join("unexpected")).unwrap(),
                "directory" => {
                    std::fs::rename(&directory, &saved).unwrap();
                    std::fs::create_dir(&directory).unwrap();
                    std::fs::set_permissions(&directory, std::fs::Permissions::from_mode(0o700))
                        .unwrap();
                    for name in ["download-steps.jsonl", "replacement-assertion.json"] {
                        std::fs::copy(saved.join(name), directory.join(name)).unwrap();
                    }
                }
                "journal_inode" | "receipt_inode" | "lock" => {
                    std::fs::rename(&path, &saved).unwrap();
                    std::fs::copy(&saved, &path).unwrap();
                }
                "mode" => {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap()
                }
                "link" => std::fs::hard_link(&path, &saved).unwrap(),
                _ => {
                    let mut changed = original.clone();
                    let index = changed.len() / 2;
                    changed[index] ^= 1;
                    std::fs::write(&path, changed).unwrap();
                }
            }
            let untrusted = std::fs::read(&record).unwrap();
            assert!(journal.next(review_clock(), false).is_err(), "{case}");
            assert_eq!(std::fs::read(&record).unwrap(), untrusted, "{case}");
            if matches!(case, "directory" | "journal_inode") {
                assert_eq!(
                    std::fs::read(if case == "directory" {
                        saved.join("download-steps.jsonl")
                    } else {
                        saved.clone()
                    })
                    .unwrap(),
                    clean
                );
            }
            // Restore the original evidence to prove that failure is latched.
            match case {
                "extra" => std::fs::remove_file(directory.join("unexpected")).unwrap(),
                "extra_dir" => std::fs::remove_dir(directory.join("unexpected")).unwrap(),
                "directory" => {
                    std::fs::remove_dir_all(&directory).unwrap();
                    std::fs::rename(&saved, &directory).unwrap();
                }
                "journal_inode" | "receipt_inode" | "lock" => {
                    std::fs::remove_file(&path).unwrap();
                    std::fs::rename(&saved, &path).unwrap();
                }
                "mode" => {
                    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap()
                }
                "link" => std::fs::remove_file(&saved).unwrap(),
                _ => std::fs::write(&path, original).unwrap(),
            }
            assert_eq!(
                journal.next(review_clock(), false).err(),
                Some(JournalError::Stopped),
                "{case}"
            );
            assert_eq!(std::fs::read(&record).unwrap(), clean, "{case}");
        });
    }
}

#[test]
fn execution_binding_post_intent_substitution_preserves_untrusted_evidence() {
    with_execution_binding(true, |fixture, journal| {
        let path = fixture
            .directory
            .path()
            .join("replacement-execution/download-steps.jsonl");
        let header_len = std::fs::read(&path).unwrap().len();
        journal.substitute_after_device_intent_for_fixture();
        assert!(journal.next(review_clock(), false).is_err());
        let altered = std::fs::read(&path).unwrap();
        assert!(altered.len() > header_len);
        assert_eq!(altered[0], b'[');
        assert_eq!(altered.iter().filter(|b| **b == b'\n').count(), 2);
        assert!(
            !altered
                .windows(b"\"kind\":\"outcome\"".len())
                .any(|part| part == b"\"kind\":\"outcome\"")
        );
        assert_eq!(
            journal.next(review_clock(), false).err(),
            Some(JournalError::Stopped)
        );
        assert_eq!(std::fs::read(&path).unwrap(), altered);
    });
}

#[test]
fn execution_binding_interrupted_intent_never_reopens_after_a_partial_write() {
    for boundary in 0..=2 {
        with_execution_binding(true, |fixture, journal| {
            let directory = fixture.directory.path().join("replacement-execution");
            journal.fault_after(boundary);
            assert_eq!(
                journal.next(review_clock(), false).err(),
                Some(JournalError::Persistence)
            );
            assert_eq!(
                journal.next(review_clock(), false).err(),
                Some(JournalError::Stopped)
            );
            let records = journal_records(&directory);
            assert_eq!(records.len(), 1 + usize::from(boundary > 0));
            assert!(records.iter().all(|record| record["kind"] != "outcome"));
        });
    }
}

#[test]
fn execution_binding_in_flight_outcome_depends_on_evidence_integrity() {
    for case in ["expired", "host", "receipt", "journal"] {
        with_execution_binding(true, |fixture, journal| {
            let attempt = journal.next(review_clock(), false).unwrap().unwrap();
            let root = fixture.directory.path();
            let directory = root.join("replacement-execution");
            let file = directory.join("download-steps.jsonl");
            match case {
                "expired" => journal.expire_monotonic(),
                "host" => std::fs::write(root.join("replacement-host.json"), b"changed").unwrap(),
                "receipt" => {
                    std::fs::write(directory.join("replacement-assertion.json"), b"changed")
                        .unwrap()
                }
                "journal" => std::fs::write(&file, b"changed").unwrap(),
                _ => unreachable!(),
            }
            let prior = std::fs::read(&file).unwrap();
            assert!(
                journal
                    .record(attempt.index, StepOutcome::Connected, review_clock(), false)
                    .is_err()
            );
            assert_eq!(
                journal.next(review_clock(), false).err(),
                Some(JournalError::Stopped)
            );
            if matches!(case, "receipt" | "journal") {
                assert_eq!(std::fs::read(&file).unwrap(), prior);
            } else {
                let records = journal_records(&directory);
                assert_eq!(records[2]["kind"], "outcome");
                assert_eq!(records[2]["index"], 0);
                assert_eq!(records[2]["matches"], true);
                assert_eq!(records.len(), if case == "expired" { 4 } else { 3 });
                if case == "expired" {
                    assert_eq!(records[3]["kind"], "stopped");
                }
            }
        });
    }
}
