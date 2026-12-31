// SPDX-License-Identifier: Apache-2.0
// Only in the temporary verifier tests. Never access an installed store.
fn input_bytes() -> Vec<u8> {
    use std::sync::OnceLock;
    static PLAN: OnceLock<String> = OnceLock::new();
    serde_json::to_vec(&serde_json::json!({
        "schema":1,
        "operation_id":replacement_scope().operation_id,
        "individual":[1,1,1],
        "group":[1,2,3],
        "serial":REPLACEMENT_TARGET.serial,
        "mask":REPLACEMENT_TARGET.mask,
        "application":REPLACEMENT_TARGET.application,
        "direct_line_confirmed":true,
        "secure_required":false,
        "plan_sha256":PLAN.get_or_init(|| replacement_plan(3).digest().to_owned()),
        "installed_firmware":replacement_scope().installed_firmware,
        "firmware_record_sha256":replacement_scope().firmware_record_sha256,
        "effects":TEST_EFFECTS,
        "recovery":TEST_RECOVERY
    }))
    .unwrap()
}

fn stage_material(fixture: &SuccessorFixture, bytes: &[u8]) {
    let archive = std::fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
    for (name, data) in [
        ("replacement-material.json", bytes),
        ("replacement.knxprod", archive.as_slice()),
    ] {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(fixture.directory.path().join(name))
            .unwrap();
        std::io::Write::write_all(&mut file, data).unwrap();
    }
}

#[test]
fn protected_material_rebuilds_the_exact_review_from_a_separate_sample() {
    use super::replacement::successor::RouteLease;
    use std::sync::atomic::AtomicBool;
    let mut fixture = SuccessorFixture::new();
    let original = replacement(3);
    stage_selection(
        &fixture,
        &serde_json::to_vec(&selected_input(&fixture, &original)).unwrap(),
    );
    let cancel = AtomicBool::new(false);
    let (lease, material) = RouteLease::prepared_fixture(&fixture.parent, 100, &cancel).unwrap();
    let before = replacement_start();
    let reviewed = material.reviewed().unwrap();
    let scope = material.scope();
    let proposal = material.proposal(&before, 101).unwrap();
    assert_eq!(proposal.digest(), original.digest());
    assert!(material.target() == REPLACEMENT_TARGET);
    let review = material.review(&proposal).unwrap();
    let (pending, ready) = lease
        .present(review, &reviewed, scope, &before, 102)
        .unwrap();
    let ready: serde_json::Value = unique_json(&ready).unwrap();
    let assertion = sign(
        &mut fixture.authenticator,
        serde_json::from_value(ready["options"].clone()).unwrap(),
    );
    let credential: serde_json::Value = unique_json(&assertion).unwrap();
    let body = serde_json::to_vec(&serde_json::json!({"credential":credential})).unwrap();
    let (journal, receipt) = pending
        .submit(&body, &reviewed, scope, &before, 103)
        .unwrap();
    assert_eq!(
        unique_json::<serde_json::Value>(&receipt).unwrap()["proposal_digest"],
        original.digest()
    );
    drop(journal);
    fixture.unchanged();
}

fn prepared_input_fixture() -> (SuccessorFixture, serde_json::Value) {
    let fixture = SuccessorFixture::new();
    let selection = selected_input(&fixture, &replacement(3));
    stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
    (fixture, selection)
}

fn replace_input(fixture: &SuccessorFixture, selection: &serde_json::Value, bytes: &[u8]) {
    let mut updated = selection.clone();
    updated["material_sha256"] = serde_json::json!(<[u8; 32]>::from(Sha256::digest(bytes)));
    std::fs::write(
        fixture.directory.path().join("replacement-material.json"),
        bytes,
    )
    .unwrap();
    std::fs::write(
        fixture.directory.path().join("replacement-selection.json"),
        serde_json::to_vec(&updated).unwrap(),
    )
    .unwrap();
}

#[test]
fn protected_material_refuses_untrusted_shapes_and_other_operations_even_if_pinned() {
    use super::replacement::successor::RouteLease;
    use std::sync::atomic::AtomicBool;
    let (fixture, selection) = prepared_input_fixture();
    let acquire = |time, cancel| {
        RouteLease::prepared_fixture(&fixture.parent, time, &AtomicBool::new(cancel))
    };
    assert!(acquire(100, true).is_err());
    assert!(acquire(150, false).is_err());
    let valid = input_bytes();
    let record: serde_json::Value = unique_json(&valid).unwrap();
    let mut invalid = vec![
        String::from_utf8(valid)
            .unwrap()
            .replacen('{', "{\"schema\":1,", 1)
            .into_bytes(),
        serde_json::to_vec(&serde_json::json!([
            1,
            record["operation_id"],
            record["individual"],
            record["group"],
            record["serial"],
            record["mask"],
            record["application"],
            true,
            false,
            record["plan_sha256"],
            record["installed_firmware"],
            record["firmware_record_sha256"],
            TEST_EFFECTS,
            TEST_RECOVERY
        ]))
        .unwrap(),
        {
            let mut padded = input_bytes();
            padded.resize(16_385, b' ');
            padded
        },
    ];
    for (field, value) in [
        ("schema", serde_json::json!(2)),
        ("archive", serde_json::json!("alternate")),
        ("credential", serde_json::json!({})),
        ("before", serde_json::json!([])),
        ("physical_authorization", serde_json::json!(true)),
        ("secure_required", serde_json::json!(true)),
        ("direct_line_confirmed", serde_json::json!(false)),
        ("operation_id", serde_json::json!(vec![0; 16])),
        ("firmware_record_sha256", serde_json::json!(vec![0; 32])),
        ("individual", serde_json::json!([1, 1, 2])),
        ("individual", serde_json::json!([16, 1, 1])),
        ("group", serde_json::json!([1, 8, 3])),
        ("group", serde_json::json!([1, 2, 4])),
        ("serial", serde_json::json!([0, 0x83, 1, 2, 3, 5])),
        ("application", serde_json::json!([0, 0x83, 0, 0x90, 0x14])),
        ("mask", serde_json::json!(0)),
        ("plan_sha256", serde_json::json!("0".repeat(64))),
    ] {
        let mut changed = record.clone();
        changed[field] = value;
        invalid.push(serde_json::to_vec(&changed).unwrap());
    }
    for (i, bytes) in invalid.iter().enumerate() {
        replace_input(&fixture, &selection, bytes);
        assert!(
            acquire(100, false).is_err(),
            "unexpected input accepted at index {i}"
        );
    }
    fixture.unchanged();
}

#[test]
fn protected_material_requires_the_selected_sample_and_review_bytes() {
    use super::replacement::successor::RouteLease;
    use std::sync::atomic::AtomicBool;
    let (fixture, selection) = prepared_input_fixture();
    let acquire =
        || RouteLease::prepared_fixture(&fixture.parent, 100, &AtomicBool::new(false)).unwrap();
    let before = replacement_start();
    {
        let (_lease, material) = acquire();
        let mut spans = before.spans.to_vec();
        spans[0].data = &[7];
        assert!(
            material
                .proposal(
                    &Readback {
                        spans: &spans,
                        ..before
                    },
                    101
                )
                .is_err()
        );
        assert!(
            material
                .proposal(
                    &Readback {
                        spans: &before.spans[..4],
                        ..before
                    },
                    101
                )
                .is_err()
        );
        assert!(material.proposal(&before, 150).is_err());
        assert!(material.review(&replacement(4)).is_err());
    }
    for field in ["installed_firmware", "effects", "recovery"] {
        let mut record: serde_json::Value = unique_json(&input_bytes()).unwrap();
        record[field] = serde_json::json!("different-1.0");
        replace_input(&fixture, &selection, &serde_json::to_vec(&record).unwrap());
        let (_lease, material) = acquire();
        assert!(material.proposal(&before, 101).is_err());
    }
    fixture.unchanged();
}

#[test]
fn replacement_archive_rejects_wrong_digest_size_permissions_and_links() {
    use super::replacement::successor::RouteLease;
    use std::sync::atomic::AtomicBool;
    let (fixture, _) = prepared_input_fixture();
    let path = fixture.directory.path().join("replacement.knxprod");
    let acquire = || RouteLease::prepared_fixture(&fixture.parent, 100, &AtomicBool::new(false));
    let mut product = std::fs::read(&path).unwrap();
    product[123] ^= 1;
    std::fs::write(&path, &product).unwrap();
    assert!(acquire().is_err());
    product[123] ^= 1;
    std::fs::write(&path, &product[..product.len() - 1]).unwrap();
    assert!(acquire().is_err());
    std::fs::write(&path, &product).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(acquire().is_err());
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    let alias = fixture.directory.path().join("alias");
    std::fs::hard_link(&path, &alias).unwrap();
    assert!(acquire().is_err());
    std::fs::remove_file(&path).unwrap();
    assert!(acquire().is_err());
    std::os::unix::fs::symlink(&alias, &path).unwrap();
    assert!(acquire().is_err());
    fixture.unchanged();
}

#[test]
fn changed_protected_product_or_material_blocks_sampling_and_durable_reservation() {
    use super::replacement::successor::RouteLease;
    use std::sync::atomic::AtomicBool;
    for name in ["replacement.knxprod", "replacement-material.json"] {
        for pending_time in [false, true] {
            let (mut fixture, _) = prepared_input_fixture();
            let (lease, material) =
                RouteLease::prepared_fixture(&fixture.parent, 100, &AtomicBool::new(false))
                    .unwrap();
            let replace =
                || std::fs::write(fixture.directory.path().join(name), b"changed").unwrap();
            if pending_time {
                let before = replacement_start();
                let proposal = material.proposal(&before, 101).unwrap();
                let (pending, options) = lease
                    .begin(material.review(&proposal).unwrap(), 101)
                    .unwrap();
                let response = sign(&mut fixture.authenticator, options);
                replace();
                assert!(
                    pending
                        .finish(
                            &response,
                            &material.reviewed().unwrap(),
                            material.scope(),
                            &before,
                            102
                        )
                        .is_err()
                );
            } else {
                replace();
                assert!(lease.reserve_sample(101, 150).is_err());
            }
            let dir = fixture.directory.path().join("replacement-execution");
            assert_eq!(std::fs::read_dir(dir).unwrap().count(), 0);
            fixture.unchanged();
        }
    }
}

#[test]
fn protected_material_binds_the_stopped_control_pair_before_any_response() {
    use super::replacement::successor::RouteLease;
    let plan = replacement_control_plan(3, true);
    let original = plan
        .review(plan.digest())
        .unwrap()
        .propose_replacement(replacement_scope(), &replacement_start(), 100)
        .unwrap();
    let mut input: serde_json::Value = serde_json::from_slice(&input_bytes()).unwrap();
    input["plan_sha256"] = plan.digest().into();
    let fixture = SuccessorFixture::new();
    let selection =
        selected_input_with_material(&fixture, &original, serde_json::to_vec(&input).unwrap());
    stage_selection(&fixture, &serde_json::to_vec(&selection).unwrap());
    let cancel = std::sync::atomic::AtomicBool::new(false);
    let (_lease, material) = RouteLease::prepared_fixture(&fixture.parent, 100, &cancel).unwrap();
    let proposal = material.proposal(&replacement_start(), 101).unwrap();
    assert_eq!(proposal.digest(), original.digest());
    assert!(material.review(&proposal).is_ok());
    assert!(material.review(&replacement(3)).is_err());
}
