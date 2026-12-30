// SPDX-License-Identifier: Apache-2.0
// Synthetic incident, native local sockets, test-only account and service facts.
use failed_diagnostic::preservation as failed_archive;

struct FailedArchive {
    sample: FailedDiagnosticFixture,
    acl: String,
    closed: String,
    evidence: String,
    _shelter: tempfile::TempDir,
}

impl FailedArchive {
    fn new() -> Self {
        use nix::unistd::{fchown, getegid, geteuid};
        use std::{fs, os::unix::net::UnixListener};
        let uid = geteuid().as_raw();
        let acl = crate::provisioning::native_operator_acl_uuid(uid).unwrap();
        let shelter = tempfile::Builder::new()
            .prefix("fa")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let sample = FailedDiagnosticFixture::with_events(&acl, |sample, name, files| {
            let store = &mut sample.old;
            if name == "publication.stdout" {
                // A native UNIX socket has a short maximum name. Contain the
                // synthetic searchable store inside a private parent.
                let target = tempfile::Builder::new()
                    .prefix("s")
                    .permissions(fs::Permissions::from_mode(0o700))
                    .tempdir_in(&shelter)
                    .unwrap();
                let parent = fs::File::open(target.path()).unwrap();
                fchown(&parent, None, Some(getegid())).unwrap();
                for entry in fs::read_dir(store.directory.path()).unwrap() {
                    let entry = entry.unwrap();
                    let path = target.path().join(entry.file_name());
                    fs::rename(entry.path(), &path).unwrap();
                    fchown(fs::File::open(path).unwrap(), None, Some(getegid())).unwrap();
                }
                parent
                    .set_permissions(fs::Permissions::from_mode(0o711))
                    .unwrap();
                store.directory = target;
                store.parent = parent;
                let receipt = placement::fixture(
                    &store.parent,
                    &sample.source,
                    files,
                    || Ok(101),
                    || {
                        let mut facts = placement_facts()?;
                        facts.acl = acl.clone();
                        Ok(facts)
                    },
                )
                .unwrap();
                assert!(receipt.published);
            }
            if name == "operator-exchange.stderr" {
                let sock = store.directory.path().join("replacement.sock");
                let listener = UnixListener::bind(&sock).unwrap();
                nix::unistd::chown(&sock, None, Some(getegid())).unwrap();
                fs::set_permissions(&sock, fs::Permissions::from_mode(0o600)).unwrap();
                exacl::setfacl(
                    &[&sock],
                    &[exacl::AclEntry::allow_user(
                        &uid.to_string(),
                        exacl::Perm::WRITE,
                        None,
                    )],
                    Some(exacl::AclOption::SYMLINK_ACL),
                )
                .unwrap();
                drop(listener);
            }
        });
        let mut test = Self {
            sample,
            acl,
            closed: String::new(),
            evidence: String::new(),
            _shelter: shelter,
        };
        let record = test.request().record(test.now()).unwrap();
        let path = test.sample.path("failed-diagnostic-closed.txt");
        FailedDiagnosticFixture::write(&path, &record);
        test.closed = knx_selected_product_parser::sha256(&record);
        test.evidence = test.sample.inspect().unwrap().evidence_sha256;
        test
    }

    fn now(&self) -> u64 {
        self.sample.expires + 1
    }

    fn path(&self) -> &std::path::Path {
        self.sample.sample.old.directory.path()
    }

    fn facts(&self) -> Result<PlacementFacts, PlacementError> {
        let mut facts = placement_facts()?;
        facts.acl = self.acl.clone();
        Ok(facts)
    }

    fn request(&self) -> failed_archive::Fixture<'_> {
        failed_archive::Fixture {
            store: &self.sample.sample.old.parent,
            path: self.path(),
            operator: &self.sample.parent,
            files: &self.sample.files,
            evidence: &self.evidence,
            closed: &self.closed,
        }
    }

    fn preserve(&self) -> Result<failed_archive::Receipt, PlacementError> {
        self.request()
            .preserve(|| Ok(self.now()), || self.facts(), || Ok(()))
    }

    fn place_fresh(&self) -> Result<placement::Receipt, PlacementError> {
        use super::replacement::successor::preparation;
        use std::fs;
        let fresh = private_journal_directory();
        for name in [
            "preparation.json",
            "replacement-material.json",
            "replacement.knxprod",
        ] {
            let mut bytes = fs::read(self.sample.sample.folder.path().join(name)).unwrap();
            if name == "preparation.json" {
                let mut input: serde_json::Value = unique_json(&bytes).unwrap();
                input["expires_at_utc_seconds"] = (self.now() + 180).into();
                bytes = serde_json::to_vec(&input).unwrap();
            }
            FailedDiagnosticFixture::write(&fresh.path().join(name), &bytes);
        }
        let files = fs::File::open(fresh.path()).unwrap();
        preparation::fixture(&files, || Ok(self.now())).unwrap();
        preparation::preview_fixture(&files, || Ok(self.now())).unwrap();
        let new = placement::inspect_fixture(&files, || Ok(self.now())).unwrap();
        assert_ne!(new.files_sha256, self.sample.files);
        placement::fixture(
            &self.sample.sample.old.parent,
            &files,
            &new.files_sha256,
            || Ok(self.now()),
            || self.facts(),
        )
    }

    fn intact(&self) {
        self.sample.sample.old.unchanged();
        for name in PLACEMENT_NAMES[..4]
            .iter()
            .copied()
            .chain(["replacement-execution", "replacement.sock"])
        {
            assert!(self.path().join(name).try_exists().unwrap());
        }
        assert!(
            !self
                .path()
                .join("replacement-execution.staging")
                .try_exists()
                .unwrap()
        );
        assert!(!self.path().join("replacement-failed").try_exists().unwrap());
    }
}

#[test]
fn failed_preservation_leaves_only_the_archive_and_requires_a_fresh_placement() {
    use std::{fs, os::unix::fs::MetadataExt};
    let test = FailedArchive::new();
    let old = &test.sample.sample.old;
    let source = test.sample.sample.folder.path();
    let named = test.path().join("replacement-execution");
    let identity = fs::metadata(&named).unwrap().ino();
    let receipt = test.preserve().unwrap();
    assert_eq!(receipt.files_sha256, test.sample.files);
    assert_eq!(receipt.evidence_sha256, test.evidence);
    assert_eq!(receipt.closed_sha256, test.closed);
    let archive = test.path().join("replacement-failed");
    assert_eq!(fs::metadata(&archive).unwrap().ino(), identity);
    assert_eq!(fs::read_dir(&archive).unwrap().count(), 5);
    for name in &PLACEMENT_NAMES[..4] {
        assert_eq!(
            fs::read(archive.join(name)).unwrap(),
            fs::read(source.join(name)).unwrap()
        );
    }
    old.unchanged();
    assert!(test.preserve().is_err());
    assert!(matches!(
        placement::fixture(
            &old.parent,
            &test.sample.sample.source,
            &test.sample.files,
            || Ok(test.now()),
            || test.facts()
        ),
        Err(PlacementError::Expired)
    ));
    assert!(!named.try_exists().unwrap());
    assert!(test.place_fresh().unwrap().published);
    assert!(named.is_dir());
    assert_ne!(fs::metadata(&named).unwrap().ino(), identity);
    assert_eq!(fs::metadata(&archive).unwrap().ino(), identity);
    assert_eq!(fs::read_dir(&archive).unwrap().count(), 5);
    old.unchanged();
}

#[test]
fn failed_preservation_staging_blocks_both_previous_operations() {
    use super::replacement::successor::RouteLease;
    for all_moved in [false, true] {
        let test = FailedArchive::new();
        let old = &test.sample.sample.old;
        let staging = test.path().join("replacement-execution.staging");
        // The same synthetic selector must work before quarantine. Its
        // failure below cannot be explained by the expired review alone.
        assert!(RouteLease::selected_fixture(&old.parent, 101).is_ok());
        let result = test.request().preserve(
            || Ok(test.now()),
            || {
                if staging.is_dir() && (!all_moved || staging.join("replacement.sock").exists()) {
                    Err(PlacementError::Installation)
                } else {
                    test.facts()
                }
            },
            || Ok(()),
        );
        assert_eq!(result, Err(PlacementError::Uncertain));
        assert_eq!(
            std::fs::read_dir(&staging).unwrap().count(),
            if all_moved { 5 } else { 0 }
        );
        assert!(RouteLease::selected_fixture(&old.parent, 101).is_err());
        assert_eq!(test.place_fresh(), Err(PlacementError::Conflict));
        assert!(!test.path().join("replacement-execution").exists());
        assert!(staging.is_dir());
        old.unchanged();
    }
}

#[test]
fn failed_preservation_checks_all_pins_and_the_exact_closed_inventory_before_moves() {
    let test = FailedArchive::new();
    let wrong = "d".repeat(64);
    for field in 0..3 {
        let mut req = test.request();
        match field {
            0 => req.closed = &wrong,
            1 => req.files = &wrong,
            _ => req.evidence = &wrong,
        }
        assert_eq!(
            req.preserve(|| Ok(test.now()), || test.facts(), || Ok(())),
            Err(PlacementError::Source)
        );
        test.intact();
    }
    // A later empty execution directory cannot take the original one's place.
    let dir = test.path().join("replacement-execution");
    std::fs::rename(&dir, test._shelter.path().join("original")).unwrap();
    std::fs::create_dir(&dir).unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    assert!(test.preserve().is_err());
    test.intact();
}

#[test]
fn failed_preservation_requires_the_enrollment_lock_account_quiet_hosts_and_real_expiry() {
    let test = FailedArchive::new();
    let lock = std::fs::File::open(test.path().join("enrollment.lock")).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).unwrap();
    assert_eq!(test.preserve(), Err(PlacementError::Predecessor));
    drop(lock);
    assert_eq!(
        test.request()
            .preserve(|| Ok(test.sample.expires - 1), || test.facts(), || Ok(())),
        Err(PlacementError::ReviewActive)
    );
    let mut now = test.now() + 5;
    assert_eq!(
        test.request().preserve(
            || {
                now -= 1;
                Ok(now)
            },
            || test.facts(),
            || Ok(())
        ),
        Err(PlacementError::Clock)
    );
    for drift in 0..3 {
        assert_eq!(
            test.request().preserve(
                || Ok(test.now()),
                || {
                    let mut facts = test.facts()?;
                    match drift {
                        0 => facts.uid += 1,
                        1 => facts.current = [3; 32],
                        _ => facts.acl.clear(),
                    }
                    Ok(facts)
                },
                || Ok(())
            ),
            Err(PlacementError::Installation)
        );
    }
    assert_eq!(
        test.request().preserve(
            || Ok(test.now()),
            || test.facts(),
            || Err(PlacementError::Conflict)
        ),
        Err(PlacementError::Conflict)
    );
    test.intact();
}

#[test]
fn failed_preservation_handles_replaced_lock_and_rechecks_private_input_before_moving() {
    use std::fs;
    for replace_lock in [true, false] {
        let test = FailedArchive::new();
        let mut calls = 0;
        let result = test.request().preserve(
            || Ok(test.now()),
            || {
                calls += 1;
                if calls == 1 {
                    let path = if replace_lock {
                        test.path().join("enrollment.lock")
                    } else {
                        test.sample.path("retained-failure/connection-host.txt")
                    };
                    let bytes = fs::read(&path).unwrap();
                    fs::rename(&path, test._shelter.path().join("held")).unwrap();
                    FailedDiagnosticFixture::write(&path, &bytes);
                }
                test.facts()
            },
            || Ok(()),
        );
        assert!(result.is_err());
        test.intact();
    }
}

#[test]
fn failed_preservation_lost_process_confirmation_keeps_archived_failure_uncertain() {
    let test = FailedArchive::new();
    let mut checks = 0;
    let result = test.request().preserve(
        || Ok(test.now()),
        || test.facts(),
        || {
            checks += 1;
            if checks == 1 {
                Ok(())
            } else {
                Err(PlacementError::Conflict)
            }
        },
    );
    assert_eq!(result, Err(PlacementError::Uncertain));
    assert_eq!(checks, 2);
    assert_eq!(
        std::fs::read_dir(test.path().join("replacement-failed"))
            .unwrap()
            .count(),
        5
    );
    assert!(
        !test
            .path()
            .join("replacement-execution")
            .try_exists()
            .unwrap()
    );
    test.sample.sample.old.unchanged();
}
