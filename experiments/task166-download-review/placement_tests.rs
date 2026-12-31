// SPDX-License-Identifier: Apache-2.0
// The store, account facts, property credentials and gateway are disposable.
use super::replacement::successor::preparation::placement::{self, Failure as PlacementError};
use crate::macos_service::replacement_host::placement_identity::Observed as PlacementFacts;

const PLACEMENT_NAMES: [&str; 6] = [
    "replacement.knxprod",
    "replacement-material.json",
    "replacement-selection.json",
    "replacement-host.json",
    "preparation.json",
    "replacement-preview.html",
];

fn placement_facts() -> Result<PlacementFacts, PlacementError> {
    Ok(PlacementFacts {
        uid: nix::unistd::geteuid().as_raw(),
        gid: 20,
        acl: "{00000000-0000-4000-8000-000000000001}".into(),
        current: [8; 32],
        prior: [7; 32],
    })
}

struct Placement {
    old: SuccessorFixture,
    folder: tempfile::TempDir,
    source: std::fs::File,
}

impl Placement {
    fn new() -> Self {
        Self::prepare(|_| {})
    }

    fn prepare(edit: impl FnOnce(&mut serde_json::Value)) -> Self {
        Self::with_acl(&placement_facts().unwrap().acl, edit)
    }

    fn with_acl(acl: &str, edit: impl FnOnce(&mut serde_json::Value)) -> Self {
        Self::with_material(acl, device_material(), edit)
    }
    fn with_material(
        acl: &str,
        material: Vec<u8>,
        edit: impl FnOnce(&mut serde_json::Value),
    ) -> Self {
        use super::replacement::successor::preparation;
        use std::{fs, os::unix::fs::PermissionsExt};
        let (mut old, mut value) =
            preparation_on_route("10.19.1.9:3671".parse().unwrap(), material);
        let uid = nix::unistd::geteuid().as_raw();
        let prior = old.directory.path().join("service-manifest.json");
        let mut manifest: serde_json::Value = unique_json(&fs::read(&prior).unwrap()).unwrap();
        manifest["operator_uid"] = uid.into();
        manifest["agent_uid"] = uid.into();
        manifest["operator_acl_uuid"] = acl.into();
        let bytes = serde_json::to_vec(&manifest).unwrap();
        fs::write(&prior, &bytes).unwrap();
        value["property_manifest_sha256"] =
            serde_json::json!(<[u8; 32]>::from(Sha256::digest(&bytes)));
        edit(&mut value);
        write_preparation(&old, &value);
        preparation::fixture(&old.parent, || Ok(100)).unwrap();
        preparation::preview_fixture(&old.parent, || Ok(100)).unwrap();
        let folder = private_journal_directory();
        let source = fs::File::open(folder.path()).unwrap();
        for name in PLACEMENT_NAMES {
            fs::rename(old.directory.path().join(name), folder.path().join(name)).unwrap();
        }
        // Keep the synthetic 0711 store within a private outer directory.
        fs::remove_dir(old.directory.path().join("replacement-execution")).unwrap();
        let inner = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(folder.path())
            .unwrap();
        for entry in fs::read_dir(old.directory.path()).unwrap() {
            let entry = entry.unwrap();
            fs::rename(entry.path(), inner.path().join(entry.file_name())).unwrap();
        }
        old.directory = inner;
        old.parent = fs::File::open(old.directory.path()).unwrap();
        old.parent
            .set_permissions(fs::Permissions::from_mode(0o711))
            .unwrap();
        Self {
            old,
            folder,
            source,
        }
    }

    fn inspect(&self) -> Result<placement::Receipt, PlacementError> {
        placement::inspect_fixture(&self.source, || Ok(101))
    }

    fn publish(&self, pin: &str) -> Result<placement::Receipt, PlacementError> {
        placement::fixture(
            &self.old.parent,
            &self.source,
            pin,
            || Ok(101),
            placement_facts,
        )
    }

    fn absent(&self) {
        for name in PLACEMENT_NAMES.into_iter().chain([
            "replacement-execution",
            "replacement-execution.staging",
            "replacement.sock",
        ]) {
            assert!(!self.old.directory.path().join(name).try_exists().unwrap());
        }
    }
}

#[test]
fn placement_reopens_protected_material_history_and_host_without_admission() {
    use super::replacement::successor::RouteLease;
    use std::fs;
    let sample = Placement::new();
    let report = sample.inspect().unwrap();
    assert!(!report.published);
    assert_eq!(report.files_sha256.len(), 64);
    let source = |name| fs::read(sample.folder.path().join(name)).unwrap();
    let dst = sample.old.directory.path();
    let saved = PLACEMENT_NAMES.map(source);
    let mut placed = sample.publish(&report.files_sha256).unwrap();
    assert!(placed.published);
    placed.published = false;
    assert_eq!(report, placed);
    assert!(PLACEMENT_NAMES.map(source) == saved);
    for (i, name) in PLACEMENT_NAMES.iter().enumerate() {
        if i < 4 {
            assert!(fs::read(dst.join(name)).unwrap() == saved[i]);
        } else {
            assert!(!dst.join(name).try_exists().unwrap());
        }
    }
    assert_eq!(
        fs::read_dir(dst.join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    assert!(!dst.join("replacement.sock").try_exists().unwrap());
    let (mut lease, material) = RouteLease::prepared_fixture(
        &sample.old.parent,
        101,
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    assert!(material.is_device_replacement());
    assert_eq!(
        report.proposal_sha256,
        knx_selected_product_parser::sha256(
            material
                .proposal(&replacement_start(), 101)
                .unwrap()
                .private_record()
                .as_bytes()
        )
    );
    assert!(
        crate::macos_service::replacement_host::fixture(
            &mut lease,
            101,
            nix::unistd::geteuid().as_raw(),
            20
        )
        .is_ok()
    );
    drop(lease);
    assert_eq!(
        sample.publish(&report.files_sha256),
        Err(PlacementError::Conflict)
    );
    sample.old.unchanged();
}

#[test]
fn placement_requires_an_independent_pin_and_existing_exclusive_lease() {
    use std::fs;
    let sample = Placement::new();
    let pin = sample.inspect().unwrap().files_sha256;
    assert_eq!(sample.publish(&"1".repeat(64)), Err(PlacementError::Source));
    let lock = crate::enrollment_store::exclusive_store_lock(&sample.old.parent).unwrap();
    assert_eq!(sample.publish(&pin), Err(PlacementError::Predecessor));
    drop(lock);
    let name = sample.old.directory.path().join("enrollment.lock");
    fs::remove_file(&name).unwrap();
    assert_eq!(sample.publish(&pin), Err(PlacementError::Predecessor));
    assert!(!name.try_exists().unwrap());
    sample.absent();
    sample.old.unchanged();
}

#[test]
fn placement_binds_every_operator_file_even_when_the_json_meaning_is_unchanged() {
    use std::fs;
    let sample = Placement::new();
    let pin = sample.inspect().unwrap().files_sha256;
    for name in PLACEMENT_NAMES {
        let path = sample.folder.path().join(name);
        let bytes = fs::read(&path).unwrap();
        let mut changed = bytes.clone();
        if name == "preparation.json" {
            changed.push(b' ');
        } else {
            changed[0] ^= 1;
        }
        fs::write(&path, changed).unwrap();
        if name == "preparation.json" {
            assert_ne!(sample.inspect().unwrap().files_sha256, pin);
        } else {
            assert_eq!(sample.inspect(), Err(PlacementError::Source));
        }
        assert_eq!(sample.publish(&pin), Err(PlacementError::Source));
        sample.absent();
        fs::write(path, bytes).unwrap();
    }
    assert_eq!(sample.inspect().unwrap().files_sha256, pin);
    sample.old.unchanged();
}

#[test]
fn placement_refuses_rehearsal_untrusted_sources_bad_target_and_expired_input() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };
    let sample = Placement::new();
    let folder = sample.folder.path();
    let preview = folder.join("replacement-preview.html");
    let rehearsal = prepared_preview_fixture(input_bytes());
    let fake = rehearsal.directory.path().join("replacement-preview.html");
    fs::copy(&preview, fake).unwrap();
    assert_eq!(
        placement::inspect_fixture(&rehearsal.parent, || Ok(101)),
        Err(PlacementError::Source)
    );
    assert_eq!(
        placement::inspect_fixture(&sample.source, || Ok(150)),
        Err(PlacementError::Expired)
    );
    for into in [99, 150] {
        let mut times = [101, into].into_iter();
        assert_eq!(
            placement::inspect_fixture(&sample.source, || Ok(times.next().unwrap())),
            Err(PlacementError::Expired)
        );
    }
    fs::set_permissions(folder, fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    fs::set_permissions(folder, fs::Permissions::from_mode(0o700)).unwrap();
    fs::set_permissions(&preview, fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    fs::set_permissions(&preview, fs::Permissions::from_mode(0o600)).unwrap();
    let extra = folder.join("copy");
    fs::hard_link(&preview, &extra).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    fs::remove_file(&preview).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    symlink(&extra, &preview).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    fs::remove_file(&preview).unwrap();
    fs::rename(&extra, &preview).unwrap();
    let base = folder.join("preparation.json");
    let mut value: serde_json::Value = unique_json(&fs::read(&base).unwrap()).unwrap();
    value["baseline"]["individual"][2] = 2.into();
    fs::write(base, serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
    sample.absent();
    sample.old.unchanged();
}

#[test]
fn placement_compares_original_route_property_assertion_and_host_before_creating() {
    for field in [
        "spent_assertion_sha256",
        "property_plan_sha256",
        "property_file_sha256",
        "gateway",
        "property_manifest_sha256",
        "executable_sha256",
    ] {
        let sample = Placement::prepare(|input| {
            input[field] = if field == "gateway" {
                "10.19.1.10:3671".into()
            } else {
                serde_json::json!(vec![65; 32])
            };
        });
        let pin = sample.inspect().unwrap().files_sha256;
        let expected = if matches!(field, "executable_sha256" | "property_manifest_sha256") {
            PlacementError::Installation
        } else {
            PlacementError::Predecessor
        };
        assert_eq!(sample.publish(&pin), Err(expected), "{field}");
        sample.absent();
        sample.old.unchanged();
    }
}

#[test]
fn placement_refuses_image_or_enrolled_account_drift_and_unclosed_history() {
    let sample = Placement::new();
    let pin = sample.inspect().unwrap().files_sha256;
    for field in ["uid", "gid", "acl", "prior", "current"] {
        let attempt = placement::fixture(
            &sample.old.parent,
            &sample.source,
            &pin,
            || Ok(101),
            || {
                let mut seen = placement_facts()?;
                match field {
                    "uid" => seen.uid += 1,
                    "gid" => seen.gid += 1,
                    "acl" => seen.acl.clear(),
                    "prior" => seen.prior[0] ^= 1,
                    _ => seen.current[0] ^= 1,
                }
                Ok(seen)
            },
        );
        assert_eq!(attempt, Err(PlacementError::Installation), "{field}");
        sample.absent();
    }
    sample.old.unchanged();
    std::fs::write(
        sample.old.directory.path().join("execution/unresolved"),
        b"?",
    )
    .unwrap();
    assert_eq!(sample.publish(&pin), Err(PlacementError::Predecessor));
    sample.absent();
}

#[test]
fn placement_detects_replaced_lock_and_identical_source_swap_under_lease() {
    use std::fs;
    for field in ["lock", "source"] {
        let sample = Placement::new();
        let pin = sample.inspect().unwrap().files_sha256;
        let path = if field == "lock" {
            sample.old.directory.path().join("enrollment.lock")
        } else {
            sample.folder.path().join("replacement-preview.html")
        };
        let result = placement::fixture(
            &sample.old.parent,
            &sample.source,
            &pin,
            || Ok(101),
            || {
                assert!(crate::enrollment_store::exclusive_store_lock(&sample.old.parent).is_err());
                let detached = path.with_file_name("detached");
                fs::rename(&path, &detached).unwrap();
                fs::copy(detached, &path).unwrap();
                placement_facts()
            },
        );
        assert_eq!(
            result,
            Err(if field == "lock" {
                PlacementError::Predecessor
            } else {
                PlacementError::Source
            })
        );
        sample.absent();
        sample.old.unchanged();
    }
}

#[test]
fn placement_retains_interrupted_output_and_distinguishes_a_post_commit_change() {
    use std::fs;
    for (trigger, time) in [
        ("replacement-execution.staging", 99),
        ("replacement-material.json", 150),
        ("replacement-execution", 150),
    ] {
        let sample = Placement::new();
        let pin = sample.inspect().unwrap().files_sha256;
        let store = sample.old.directory.path();
        let result = placement::fixture(
            &sample.old.parent,
            &sample.source,
            &pin,
            || {
                Ok(if store.join(trigger).try_exists().unwrap() {
                    time
                } else {
                    101
                })
            },
            placement_facts,
        );
        let committed = trigger == "replacement-execution";
        assert_eq!(
            result,
            Err(if committed {
                PlacementError::Uncertain
            } else {
                PlacementError::Partial
            })
        );
        assert_eq!(
            store.join("replacement-execution").try_exists().unwrap(),
            committed
        );
        assert_ne!(
            store
                .join("replacement-execution.staging")
                .try_exists()
                .unwrap(),
            committed
        );
        let count = fs::read_dir(store).unwrap().count();
        assert_eq!(sample.publish(&pin), Err(PlacementError::Conflict));
        assert_eq!(fs::read_dir(store).unwrap().count(), count);
        sample.old.unchanged();
    }
}
