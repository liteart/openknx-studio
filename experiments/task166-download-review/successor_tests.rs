// SPDX-License-Identifier: Apache-2.0
// Included only in the isolated root_passkey::tests. Synthetic files and keys.
use super::replacement::successor::{Pins, Successor};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

fn test_review(
    proposal: &DownloadProposal,
) -> knx_selected_product_parser::glass_lite_plan::OperatorReview<'_> {
    proposal
        .operator_review(TEST_EFFECTS, TEST_RECOVERY)
        .unwrap()
}

struct SuccessorFixture {
    directory: tempfile::TempDir,
    parent: std::fs::File,
    authenticator: SoftPasskey,
    pins: Pins,
    config: Vec<u8>,
    assertion: Vec<u8>,
    property_response: Vec<u8>,
}
impl SuccessorFixture {
    fn new() -> Self {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let (config, mut authenticator) = enrollment_fixture();
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(directory.path().join("config.json"))
            .unwrap();
        std::io::Write::write_all(&mut file, &config).unwrap();
        let plan = ConfiguredPlan::new(input()).unwrap();
        let mut verifier = RootPasskeyVerifier::from_record(&config).unwrap();
        let response = sign(&mut authenticator, verifier.begin(&plan, 90).unwrap());
        verifier
            .finish_with_store(&plan, &response, 91, |record| {
                crate::assertion_store::store_synthetic_record_for_test(
                    &parent,
                    &serde_json::to_vec(record).unwrap(),
                )
            })
            .unwrap();
        let assertion = std::fs::read(directory.path().join("verified-assertion.json")).unwrap();
        for name in ["execution", "replacement-execution"] {
            let path = directory.path().join(name);
            std::fs::create_dir(&path).unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        std::fs::write(
            directory.path().join("execution/sentinel"),
            b"spent property evidence",
        )
        .unwrap();
        let pins = Pins {
            property_plan: plan.digest(),
            assertion: Sha256::digest(&assertion).into(),
        };
        Self {
            directory,
            parent,
            authenticator,
            pins,
            config,
            assertion,
            property_response: response,
        }
    }
    fn unchanged(&self) {
        let read = |name| std::fs::read(self.directory.path().join(name)).unwrap();
        assert!(read("config.json") == self.config, "enrollment changed");
        assert!(
            read("verified-assertion.json") == self.assertion,
            "predecessor changed"
        );
        assert!(
            read("execution/sentinel") == b"spent property evidence",
            "journal changed"
        );
    }
}

#[test]
fn successor_carries_public_credential_and_holds_lock_until_journal_drop() {
    let mut fixture = SuccessorFixture::new();
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    let (pending, challenge) =
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100).unwrap();
    let old: serde_json::Value = serde_json::from_slice(&fixture.assertion).unwrap();
    let enrollment: serde_json::Value = serde_json::from_slice(&fixture.config).unwrap();
    assert!(pending.review().effects() == TEST_EFFECTS);
    assert!(pending.review().recovery() == TEST_RECOVERY);
    assert!(std::ptr::eq(pending.review().proposal(), &proposal));
    assert!(pending.carries_credential(&old["credential"]));
    assert!(!pending.carries_credential(&enrollment["credential"]));
    assert!(
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100).is_err()
    );
    let response = sign(&mut fixture.authenticator, challenge);
    let journal = pending
        .finish(&response, &reviewed, scope, &before, 101)
        .unwrap();
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_err());
    let path = fixture
        .directory
        .path()
        .join("replacement-execution/replacement-assertion.json");
    let record: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    assert_eq!(record["schema"], 1);
    assert!(record["predecessor_sha256"] == serde_json::json!(fixture.pins.assertion));
    let replacement = &record["replacement_assertion"];
    assert_eq!(replacement["schema"], 2);
    assert!(replacement["replacement"]["proposal"] == proposal.private_record());
    assert!(replacement["credential"]["cred"]["cred"] == old["credential"]["cred"]["cred"]);
    assert!(
        replacement["credential"]["cred"]["counter"]
            .as_u64()
            .unwrap()
            > old["credential"]["cred"]["counter"].as_u64().unwrap()
    );
    fixture.unchanged();
    drop(journal);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 102).is_err()
    );
}

#[test]
fn successor_rejects_wrong_pins_schema_credentials_configuration_and_links() {
    let proposal = replacement(3);
    for case in 0..9 {
        let mut fixture = SuccessorFixture::new();
        let base = fixture.directory.path();
        match case {
            0 => fixture.pins.property_plan[0] ^= 1,
            1 => fixture.pins.assertion[0] ^= 1,
            2 | 3 => {
                let mut record: serde_json::Value =
                    serde_json::from_slice(&fixture.assertion).unwrap();
                if case == 2 {
                    record["schema"] = 2.into();
                } else {
                    let (other, _) = enrollment_fixture();
                    record["credential"] = serde_json::from_slice::<serde_json::Value>(&other)
                        .unwrap()["credential"]
                        .clone();
                }
                let bytes = serde_json::to_vec(&record).unwrap();
                std::fs::write(base.join("verified-assertion.json"), &bytes).unwrap();
                fixture.pins.assertion = Sha256::digest(&bytes).into();
            }
            4 => {
                let (other, _) = enrollment_fixture();
                std::fs::write(base.join("config.json"), other).unwrap();
            }
            5 | 6 => {
                let name = if case == 5 {
                    "config.json"
                } else {
                    "verified-assertion.json"
                };
                std::fs::rename(base.join(name), base.join("linked-file")).unwrap();
                std::os::unix::fs::symlink(base.join("linked-file"), base.join(name)).unwrap();
            }
            7 => {
                std::fs::remove_dir(base.join("replacement-execution")).unwrap();
                std::os::unix::fs::symlink(
                    base.join("execution"),
                    base.join("replacement-execution"),
                )
                .unwrap();
            }
            _ => std::fs::write(
                base.join("replacement-execution/replacement-assertion.json"),
                b"partial",
            )
            .unwrap(),
        }
        assert!(
            Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100)
                .is_err()
        );
    }
}

#[test]
fn successor_finish_rechecks_inputs_deadlines_and_rejects_replayed_property_assertion() {
    let plan = replacement_plan(3);
    let other = replacement_plan(4);
    let reviewed = plan.review(plan.digest()).unwrap();
    let changed = other.review(other.digest()).unwrap();
    for case in 0..10 {
        let mut fixture = SuccessorFixture::new();
        let before = replacement_start();
        let mut scope = replacement_scope();
        let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
        let (pending, challenge) =
            Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100)
                .unwrap();
        let mut response = sign(&mut fixture.authenticator, challenge);
        let mut now = 101;
        match case {
            0 => scope.recovery_record_sha256[0] ^= 1,
            1 => now = 150,
            2 => now = 99,
            3 => response = fixture.property_response.clone(),
            4 => std::fs::write(fixture.directory.path().join("config.json"), b"{}").unwrap(),
            5 => std::fs::write(
                fixture.directory.path().join("verified-assertion.json"),
                b"{}",
            )
            .unwrap(),
            7 => {
                let dir = fixture.directory.path().join("replacement-execution");
                std::fs::rename(&dir, fixture.directory.path().join("retained")).unwrap();
                std::fs::create_dir(&dir).unwrap();
                std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
            }
            8 => std::fs::write(fixture.directory.path().join("activation.pending"), b"").unwrap(),
            9 => std::fs::write(
                fixture
                    .directory
                    .path()
                    .join("replacement-execution/.partial"),
                b"",
            )
            .unwrap(),
            _ => {}
        }
        assert!(
            pending
                .finish(
                    &response,
                    if case == 6 { &changed } else { &reviewed },
                    scope,
                    &before,
                    now
                )
                .is_err()
        );
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    }
}

#[test]
fn successor_interrupted_reservation_is_retained_and_cannot_be_reopened() {
    let mut fixture = SuccessorFixture::new();
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    let (pending, challenge) =
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100).unwrap();
    let response = sign(&mut fixture.authenticator, challenge);
    assert!(
        pending
            .interrupt(&response, &reviewed, scope, &before, 101)
            .is_err()
    );
    let path = fixture
        .directory
        .path()
        .join("replacement-execution/replacement-assertion.json");
    let retained = std::fs::read(&path).unwrap();
    assert!(retained.is_empty());
    assert!(
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 102).is_err()
    );
    assert!(
        std::fs::read(path).unwrap() == retained,
        "reservation changed"
    );
    fixture.unchanged();
}
