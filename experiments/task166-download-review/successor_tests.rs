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
    prior_files: std::collections::BTreeMap<std::ffi::OsString, Vec<u8>>,
}
impl SuccessorFixture {
    fn new() -> Self {
        Self::on_route(replacement_scope().gateway)
    }
    fn on_route(gateway: std::net::SocketAddrV4) -> Self {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        // The actual spent predecessor always leaves this lock behind.
        drop(crate::enrollment_store::exclusive_store_lock(&parent).unwrap());
        let (config, mut authenticator) = enrollment_fixture();
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(directory.path().join("config.json"))
            .unwrap();
        std::io::Write::write_all(&mut file, &config).unwrap();
        let mut selected = input();
        selected.route.gateway = gateway.to_string();
        selected.route.bus_path = "knxnetip-udp".into();
        selected.route.target = "1.1.1".into();
        selected.expires_at_utc_seconds = 150;
        let plan = ConfiguredPlan::new(selected).unwrap();
        let mut source = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(directory.path().join("write-plan.json"))
            .unwrap();
        std::io::Write::write_all(&mut source, plan.summary().as_bytes()).unwrap();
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
        let execution = directory.path().join("execution");
        let mut grant = [0; 16];
        grant.copy_from_slice(&Sha256::digest(&response)[..16]);
        crate::guard::synthetic_restored_property(&execution, plan.summary(), grant);
        let prior_files = Self::history(&execution);
        assert_eq!(prior_files.len(), 6);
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
            prior_files,
        }
    }
    fn history(
        directory: &std::path::Path,
    ) -> std::collections::BTreeMap<std::ffi::OsString, Vec<u8>> {
        std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), std::fs::read(entry.path()).unwrap())
            })
            .collect()
    }
    fn unchanged(&self) {
        let read = |name| std::fs::read(self.directory.path().join(name)).unwrap();
        assert!(read("config.json") == self.config, "enrollment changed");
        assert!(
            read("verified-assertion.json") == self.assertion,
            "predecessor changed"
        );
        assert!(
            Self::history(&self.directory.path().join("execution")) == self.prior_files,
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
    assert_eq!(record["schema"], 2);
    assert_eq!(
        record["property_history_sha256"].as_array().unwrap().len(),
        32
    );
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

#[test]
fn successor_requires_restoration_cleanup_and_no_unresolved_route() {
    let proposal = replacement(3);
    for suffix in [
        "intent",
        "consumed-grant",
        "desired-readback",
        "restore-intent",
        "complete",
        "cleanup",
        "unresolved-route",
    ] {
        let fixture = SuccessorFixture::new();
        let directory = fixture.directory.path().join("execution");
        if suffix == "unresolved-route" {
            std::fs::write(directory.join("old-unresolved-route.json"), b"pending").unwrap();
        } else {
            let key = fixture
                .prior_files
                .keys()
                .find(|key| {
                    key.to_string_lossy().split_once('-').unwrap().1 == format!("{suffix}.json")
                })
                .unwrap();
            std::fs::rename(
                directory.join(key),
                fixture.directory.path().join("missing"),
            )
            .unwrap();
        }
        assert!(
            Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100)
                .is_err(),
            "accepted incomplete property history for {suffix}"
        );
    }
}

#[test]
fn successor_rejects_broken_evidence_even_with_all_six_names() {
    let proposal = replacement(3);
    for case in 0..13 {
        let fixture = SuccessorFixture::new();
        let base = fixture.directory.path();
        let suffix = match case {
            0..=2 => "intent",
            3 => "consumed-grant",
            _ => "cleanup",
        };
        let file = fixture
            .prior_files
            .keys()
            .find(|key| {
                key.to_string_lossy().split_once('-').unwrap().1 == format!("{suffix}.json")
            })
            .unwrap();
        let path = base.join("execution").join(file);
        let mut record: serde_json::Value =
            serde_json::from_slice(&fixture.prior_files[file]).unwrap();
        match case {
            0 => record["approval_id"] = serde_json::to_value([0u8; 16]).unwrap(),
            1 => record["plan"]["purpose"] = "changed".into(),
            2 => record["consumed_at_utc_seconds"] = 90.into(),
            3 => record = "changed".into(),
            4 => record["state"] = "RESTORED_VERIFIED".into(),
            5 => record["at_utc_seconds"] = 94.into(),
            6 => record["at_utc_seconds"] = 101.into(),
            7 => record["plan_digest"] = serde_json::to_value([0u8; 32]).unwrap(),
            8 => std::fs::hard_link(&path, base.join("alias")).unwrap(),
            9 => {
                std::fs::rename(&path, base.join("outside")).unwrap();
                std::os::unix::fs::symlink(base.join("outside"), &path).unwrap();
            }
            10 => std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o666)).unwrap(),
            11 => std::fs::write(&path, vec![b'x'; 16385]).unwrap(),
            _ => {
                let changed =
                    serde_json::to_string(&record)
                        .unwrap()
                        .replacen('{', "{\"schema\":1,", 1);
                std::fs::write(&path, changed).unwrap();
            }
        }
        if case < 8 {
            std::fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
        }
        assert!(
            Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100)
                .is_err(),
            "accepted damaged property history case {case}"
        );
    }
    let other = SuccessorFixture::on_route("192.0.2.14:3671".parse().unwrap());
    assert!(Successor::synthetic(&other.parent, other.pins, test_review(&proposal), 100).is_err());
}

#[test]
fn successor_detects_changed_valid_history_during_confirmation() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    let mut fixture = SuccessorFixture::new();
    let (pending, challenge) =
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 100).unwrap();
    let response = sign(&mut fixture.authenticator, challenge);
    let key = fixture
        .prior_files
        .keys()
        .find(|k| k.to_string_lossy().ends_with("-cleanup.json"))
        .unwrap();
    let mut changed: serde_json::Value = serde_json::from_slice(&fixture.prior_files[key]).unwrap();
    changed["at_utc_seconds"] = 97.into();
    std::fs::write(
        fixture.directory.path().join("execution").join(key),
        serde_json::to_vec(&changed).unwrap(),
    )
    .unwrap();
    assert!(
        pending
            .finish(&response, &reviewed, scope, &before, 101)
            .is_err()
    );
    assert_eq!(
        std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn private_history_accepts_legacy_umask_and_restoration_after_start_expiry() {
    let fixture = SuccessorFixture::new();
    let directory = fixture.directory.path().join("execution");
    for (key, bytes) in &fixture.prior_files {
        let path = directory.join(key);
        if key.to_string_lossy().ends_with("-cleanup.json") {
            let mut record: serde_json::Value = serde_json::from_slice(bytes).unwrap();
            record["at_utc_seconds"] = 155.into();
            std::fs::write(&path, serde_json::to_vec(&record).unwrap()).unwrap();
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let scope = ProposalScope {
        expires_at_utc_seconds: 220,
        ..replacement_scope()
    };
    let proposal = reviewed
        .propose_replacement(scope, &replacement_start(), 160)
        .unwrap();
    assert!(
        Successor::synthetic(&fixture.parent, fixture.pins, test_review(&proposal), 160).is_ok()
    );
}

#[test]
fn route_lease_rechecks_history_and_time_after_sampling_before_challenge() {
    use super::replacement::successor::RouteLease;
    let proposal = replacement(3);
    for change in ["history", "clock", "directory", "route"] {
        let fixture = if change == "route" {
            SuccessorFixture::on_route("192.0.2.14:3671".parse().unwrap())
        } else {
            SuccessorFixture::new()
        };
        let lease = RouteLease::synthetic(&fixture.parent, fixture.pins, 100).unwrap();
        assert!(RouteLease::synthetic(&fixture.parent, fixture.pins, 100).is_err());
        let now = match change {
            "clock" => 99,
            "history" => {
                std::fs::write(fixture.directory.path().join("execution/pending"), b"").unwrap();
                101
            }
            "directory" => {
                std::fs::write(
                    fixture
                        .directory
                        .path()
                        .join("replacement-execution/partial"),
                    b"",
                )
                .unwrap();
                101
            }
            _ => 101,
        };
        assert!(lease.begin(test_review(&proposal), now).is_err());
        assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    }
}

#[test]
fn abandoned_sample_blocks_successor_even_after_unlock() {
    use super::replacement::successor::RouteLease;
    let fixture = SuccessorFixture::new();
    let acquire = || RouteLease::synthetic(&fixture.parent, fixture.pins, 100);
    let lease = acquire().unwrap();
    lease.reserve_sample(100, 150).unwrap();
    assert!(lease.reserve_sample(100, 150).is_err());
    drop(lease);
    assert!(crate::enrollment_store::exclusive_store_lock(&fixture.parent).is_ok());
    assert!(acquire().is_err());
    fixture.unchanged();
}

#[test]
fn sampling_rechecks_protected_material_after_sync_and_releases_only_its_own_marker() {
    use super::replacement::successor::RouteLease;
    use std::{fs, os::unix::fs::OpenOptionsExt};
    for case in ["changed", "swapped", "extra", "nonempty", "linked"] {
        let fixture = SuccessorFixture::new();
        let selected = selected_input(&fixture, &replacement(3));
        stage_selection(&fixture, &serde_json::to_vec(&selected).unwrap());
        let lease = RouteLease::selected_fixture(&fixture.parent, 100).unwrap();
        let pending = lease.reserve_sample(101, 150).unwrap();
        lease.check_sampling(102, &pending).unwrap();
        let parent = fixture.directory.path();
        let directory = parent.join("replacement-execution");
        let marker = directory.join("sampling.pending");
        match case {
            "changed" => fs::write(parent.join("replacement-material.json"), b"changed").unwrap(),
            "swapped" => {
                fs::rename(&marker, parent.join("retained-marker")).unwrap();
                fs::OpenOptions::new()
                    .create_new(true)
                    .write(true)
                    .mode(0o600)
                    .open(&marker)
                    .unwrap();
            }
            "extra" => fs::write(directory.join("extra"), b"").unwrap(),
            "nonempty" => fs::write(&marker, b"unexpected").unwrap(),
            "linked" => fs::hard_link(&marker, parent.join("link")).unwrap(),
            _ => unreachable!(),
        }
        assert!(lease.check_sampling(102, &pending).is_err());
        if case == "changed" {
            lease.release_closed_sample(pending).unwrap();
            assert!(!marker.exists());
        } else {
            assert!(lease.release_closed_sample(pending).is_err());
            assert!(marker.exists());
        }
    }
}

fn selected_input(fixture: &SuccessorFixture, proposal: &DownloadProposal) -> serde_json::Value {
    selected_input_with_material(fixture, proposal, input_bytes())
}

fn selected_input_with_material(
    fixture: &SuccessorFixture,
    proposal: &DownloadProposal,
    material: Vec<u8>,
) -> serde_json::Value {
    stage_material(fixture, &material);
    let raw = std::fs::read(fixture.directory.path().join("write-plan.json")).unwrap();
    serde_json::json!({
        "schema": 2,
        "material_sha256": <[u8; 32]>::from(Sha256::digest(material)),
        "property_plan_sha256": fixture.pins.property_plan,
        "property_file_sha256": <[u8; 32]>::from(Sha256::digest(raw)),
        "spent_assertion_sha256": fixture.pins.assertion,
        "proposal_sha256": <[u8; 32]>::from(Sha256::digest(proposal.private_record().as_bytes())),
        "expires_at_utc_seconds": proposal.expires_at_utc_seconds(),
    })
}

fn stage_selection(fixture: &SuccessorFixture, bytes: &[u8]) {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(fixture.directory.path().join("replacement-selection.json"))
        .unwrap();
    std::io::Write::write_all(&mut file, bytes).unwrap();
}

#[test]
fn protected_selection_rejects_missing_malformed_mismatched_and_stale_inputs() {
    use super::replacement::successor::RouteLease;
    let proposal = replacement(3);
    let fixture = SuccessorFixture::new();
    let path = fixture.directory.path().join("replacement-selection.json");
    let acquire = |now| RouteLease::selected_fixture(&fixture.parent, now);
    assert!(acquire(100).is_err());
    let selection = selected_input(&fixture, &proposal);
    let valid = selection.to_string();
    let positional = serde_json::json!([
        2,
        selection["property_plan_sha256"],
        selection["property_file_sha256"],
        selection["spent_assertion_sha256"],
        selection["material_sha256"],
        selection["proposal_sha256"],
        150
    ]);
    stage_selection(&fixture, positional.to_string().as_bytes());
    assert!(acquire(100).is_err());
    std::fs::remove_file(&path).unwrap();
    for key in [
        "schema",
        "property_plan_sha256",
        "property_file_sha256",
        "spent_assertion_sha256",
        "material_sha256",
        "proposal_sha256",
        "expires_at_utc_seconds",
        "physical_authorization",
    ] {
        let mut invalid = selection.clone();
        invalid[key] = match key {
            "schema" => serde_json::json!(1),
            "expires_at_utc_seconds" => serde_json::json!(100),
            "physical_authorization" => serde_json::json!(true),
            "proposal_sha256" => serde_json::json!([0u8; 32].to_vec()),
            _ => serde_json::json!([9u8; 32].to_vec()),
        };
        stage_selection(&fixture, &serde_json::to_vec(&invalid).unwrap());
        assert!(acquire(100).is_err(), "{key}");
        std::fs::remove_file(&path).unwrap();
    }
    stage_selection(
        &fixture,
        valid.replacen('{', "{\"schema\":2,", 1).as_bytes(),
    );
    assert!(acquire(100).is_err());
    std::fs::remove_file(&path).unwrap();
    std::os::unix::fs::symlink("config.json", &path).unwrap();
    assert!(acquire(100).is_err());
    std::fs::remove_file(&path).unwrap();
    stage_selection(&fixture, valid.as_bytes());
    assert!(acquire(150).is_err());
    assert!(acquire(100).unwrap().reserve_sample(101, 151).is_err());
    let lease = acquire(100).unwrap();
    let pending = lease.reserve_sample(101, 150).unwrap();
    lease.check_sampling(101, &pending).unwrap();
    lease.release_closed_sample(pending).unwrap();
    drop(lease);
    assert!(
        acquire(100)
            .unwrap()
            .begin(test_review(&replacement(4)), 101)
            .is_err()
    );
    let lease = acquire(100).unwrap();
    std::fs::write(&path, format!("{valid}\n")).unwrap();
    assert!(lease.begin(test_review(&proposal), 101).is_err());
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(acquire(100).is_err());
    fixture.unchanged();
}

#[test]
fn protected_selection_binds_exact_proposal_through_persistence() {
    use super::replacement::successor::RouteLease;
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    for changed in [true, false] {
        let mut fixture = SuccessorFixture::new();
        let input = selected_input(&fixture, &proposal);
        stage_selection(&fixture, &serde_json::to_vec(&input).unwrap());
        let lease = RouteLease::selected_fixture(&fixture.parent, 100).unwrap();
        let (pending, challenge) = lease.begin(test_review(&proposal), 101).unwrap();
        let response = sign(&mut fixture.authenticator, challenge);
        if changed {
            std::fs::remove_file(fixture.directory.path().join("replacement-selection.json"))
                .unwrap();
        }
        let result = pending.finish(&response, &reviewed, scope, &before, 102);
        assert_eq!(result.is_ok(), !changed);
        let entries = std::fs::read_dir(fixture.directory.path().join("replacement-execution"))
            .unwrap()
            .count();
        assert_eq!(entries, if changed { 0 } else { 2 });
        fixture.unchanged();
    }
}
