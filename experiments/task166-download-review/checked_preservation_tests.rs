// SPDX-License-Identifier: Apache-2.0
// Temporary stores only. The account, historical operation and installed
// images are synthetic. Use native locks, ACLs, sockets and durable moves.
use expired_pair::preservation as checked_archive;

impl ExpiredPairFixture {
    fn for_preservation() -> Self {
        use nix::unistd::{fchown, getegid};
        use std::fs::File;
        let mut sample = Self::preserved();
        // Model the protected group even on volumes which inherit the
        // enclosing temporary directory's group at creation time.
        for name in [
            "config.json",
            "service-manifest.json",
            "write-plan.json",
            "verified-assertion.json",
            "enrollment.lock",
            "execution",
        ] {
            fchown(
                File::open(sample.path(name)).unwrap(),
                None,
                Some(getegid()),
            )
            .unwrap();
        }
        FailedDiagnosticFixture::write(&sample.path("replacement-failed/earlier"), b"retained");
        sample.expected = sample.independent_digest();
        sample
    }

    fn checked_request(&self) -> checked_archive::Fixture<'_> {
        checked_archive::Fixture {
            store: &self.genuine.as_ref().unwrap().sample.old.parent,
            path: &self.store,
            operator: &self.source,
            files: &self.files,
            original: &self.original,
            recorded: &self.expected,
        }
    }

    fn checked_facts(&self) -> Result<PlacementFacts, PlacementError> {
        let mut facts = placement_facts()?;
        facts.acl = self.genuine.as_ref().unwrap().acl.clone();
        Ok(facts)
    }

    fn preserve_checked(&self) -> Result<expired_pair::Receipt, PlacementError> {
        self.checked_request()
            .preserve(|| Ok(self.expires), || self.checked_facts(), || Ok(()))
    }

    fn check_retained(&self) {
        self.genuine.as_ref().unwrap().sample.old.unchanged();
        assert_eq!(
            std::fs::read(self.path("replacement-failed/earlier")).unwrap(),
            b"retained"
        );
    }

    fn no_moves(&self) {
        for name in PLACEMENT_NAMES[..4]
            .iter()
            .copied()
            .chain(["replacement-execution", "replacement-diagnostic.sock"])
        {
            assert!(self.path(name).try_exists().unwrap());
        }
        for name in ["replacement-checked", "replacement-execution.staging"] {
            assert!(!self.path(name).try_exists().unwrap());
        }
        self.check_retained();
    }

    fn place_another(&self) -> Result<placement::Receipt, PlacementError> {
        use super::replacement::successor::preparation;
        use std::fs;
        let fresh = private_journal_directory();
        for name in [
            "preparation.json",
            "replacement-material.json",
            "replacement.knxprod",
        ] {
            let mut bytes = fs::read(self.operator.join(name)).unwrap();
            if name == "preparation.json" {
                let mut input: serde_json::Value = unique_json(&bytes).unwrap();
                input["expires_at_utc_seconds"] = (self.expires + 180).into();
                bytes = serde_json::to_vec(&input).unwrap();
            }
            FailedDiagnosticFixture::write(&fresh.path().join(name), &bytes);
        }
        let files = fs::File::open(fresh.path()).unwrap();
        let now = || Ok(self.expires);
        preparation::fixture(&files, || Ok(self.expires)).unwrap();
        preparation::preview_fixture(&files, || Ok(self.expires)).unwrap();
        let new = placement::inspect_fixture(&files, now).unwrap();
        assert_ne!(new.files_sha256, self.files);
        placement::fixture(
            self.checked_request().store,
            &files,
            &new.files_sha256,
            now,
            || self.checked_facts(),
        )
    }
}

#[test]
fn checked_preservation_binds_the_ordinary_review_and_only_releases_a_fresh_placement() {
    use std::{fs, os::unix::fs::MetadataExt};
    let sample = ExpiredPairFixture::for_preservation();
    let before = sample.inspect().unwrap();
    let inode = |path| fs::symlink_metadata(path).unwrap().ino();
    let failed = inode(sample.path("replacement-failed"));
    let execution = inode(sample.path("replacement-execution"));
    let socket = inode(sample.path("replacement-diagnostic.sock"));
    let archive = sample.path("replacement-checked");
    assert_eq!(sample.preserve_checked(), Ok(before));
    assert_eq!(inode(archive.clone()), execution);
    assert_eq!(fs::read_dir(&archive).unwrap().count(), 5);
    assert_eq!(inode(archive.join("replacement-diagnostic.sock")), socket);
    for name in &PLACEMENT_NAMES[..4] {
        assert_eq!(
            fs::read(archive.join(name)).unwrap(),
            fs::read(sample.operator.join(name)).unwrap()
        );
    }
    sample.genuine.as_ref().unwrap().sample.absent();
    assert!(sample.preserve_checked().is_err());
    assert!(sample.inspect().is_err());
    assert_eq!(
        placement::fixture(
            sample.checked_request().store,
            &sample.source,
            &sample.files,
            || Ok(sample.expires),
            || sample.checked_facts(),
        ),
        Err(PlacementError::Expired)
    );
    assert!(sample.place_another().unwrap().published);
    assert_ne!(inode(sample.path("replacement-execution")), execution);
    assert_eq!(inode(sample.path("replacement-failed")), failed);
    assert_eq!(inode(archive), execution);
    sample.check_retained();
}

#[test]
fn checked_preservation_requires_pins_expiry_stable_clocks_and_quiet_hosts() {
    let sample = ExpiredPairFixture::for_preservation();
    let bad = "2".repeat(64);
    let wrong_time = format!("{}", sample.original.parse::<u64>().unwrap() + 1);
    for field in 0..3 {
        let mut request = sample.checked_request();
        match field {
            0 => request.files = &bad,
            1 => request.recorded = &bad,
            _ => request.original = &wrong_time,
        }
        assert_eq!(
            request.preserve(|| Ok(sample.expires), || sample.checked_facts(), || Ok(()),),
            Err(PlacementError::Source)
        );
    }
    assert_eq!(
        sample.checked_request().preserve(
            || Ok(sample.expires - 1),
            || sample.checked_facts(),
            || Ok(()),
        ),
        Err(PlacementError::ReviewActive)
    );
    let mut now = sample.expires + 3;
    assert_eq!(
        sample.checked_request().preserve(
            || {
                now -= 1;
                Ok(now)
            },
            || sample.checked_facts(),
            || Ok(()),
        ),
        Err(PlacementError::Clock)
    );
    assert_eq!(
        sample.checked_request().preserve(
            || Ok(sample.expires),
            || sample.checked_facts(),
            || Err(PlacementError::Conflict),
        ),
        Err(PlacementError::Conflict)
    );
    sample.no_moves();
}

#[test]
fn checked_preservation_rejects_account_and_image_changes_or_a_busy_lock() {
    let sample = ExpiredPairFixture::for_preservation();
    let lock = std::fs::File::open(sample.path("enrollment.lock")).unwrap();
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive).unwrap();
    assert_eq!(sample.preserve_checked(), Err(PlacementError::Predecessor));
    drop(lock);
    for field in 0..5 {
        let result = sample.checked_request().preserve(
            || Ok(sample.expires),
            || {
                let mut facts = sample.checked_facts()?;
                match field {
                    0 => facts.uid += 1,
                    1 => facts.gid += 1,
                    2 => facts.current = [9; 32],
                    3 => facts.prior = [9; 32],
                    _ => facts.acl.clear(),
                }
                Ok(facts)
            },
            || Ok(()),
        );
        assert_eq!(result, Err(PlacementError::Installation));
    }
    sample.no_moves();
}

#[test]
fn checked_preservation_rechecks_lock_operator_records_and_original_stamps_under_lock() {
    use std::fs;
    for field in 0..4 {
        let sample = ExpiredPairFixture::for_preservation();
        let mut replaced = false;
        let result = sample.checked_request().preserve(
            || Ok(sample.expires),
            || sample.checked_facts(),
            || {
                assert!(!replaced);
                replaced = true;
                let path = match field {
                    0 => sample.path("enrollment.lock"),
                    1 => sample.operator.join("connection-operator.txt"),
                    2 => sample.path("replacement-material.json"),
                    _ => sample.path("replacement-failed/earlier"),
                };
                let bytes = fs::read(&path).unwrap();
                fs::rename(&path, sample.operator.join("held")).unwrap();
                FailedDiagnosticFixture::write(&path, &bytes);
                Ok(())
            },
        );
        assert!(replaced);
        assert!(matches!(result, Err(PlacementError::Conflict)));
        sample.no_moves();
    }
}

#[test]
fn checked_preservation_retains_interrupted_staging_and_blocks_reuse() {
    use super::replacement::successor::RouteLease;
    let sample = ExpiredPairFixture::for_preservation();
    let store = sample.checked_request().store;
    let staging = sample.path("replacement-execution.staging");
    assert!(RouteLease::selected_fixture(store, 101).is_ok());
    let result = sample.checked_request().preserve(
        || Ok(sample.expires),
        || {
            if staging
                .join("replacement-diagnostic.sock")
                .try_exists()
                .unwrap()
            {
                return Err(PlacementError::Installation);
            }
            sample.checked_facts()
        },
        || Ok(()),
    );
    assert_eq!(result, Err(PlacementError::Uncertain));
    assert_eq!(std::fs::read_dir(&staging).unwrap().count(), 5);
    assert!(RouteLease::selected_fixture(store, 101).is_err());
    assert_eq!(sample.place_another(), Err(PlacementError::Conflict));
    assert!(sample.preserve_checked().is_err());
    assert!(staging.is_dir());
    assert!(!sample.path("replacement-checked").try_exists().unwrap());
    sample.check_retained();
}

#[test]
fn checked_preservation_lost_confirmation_never_grants_a_second_attempt() {
    let sample = ExpiredPairFixture::for_preservation();
    let mut checks = 0;
    let result = sample.checked_request().preserve(
        || Ok(sample.expires),
        || sample.checked_facts(),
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
        std::fs::read_dir(sample.path("replacement-checked"))
            .unwrap()
            .count(),
        5
    );
    assert!(sample.preserve_checked().is_err());
    sample.check_retained();
}

#[test]
fn checked_preservation_checks_retained_descriptors_after_the_last_process_observation() {
    use std::fs;
    let sample = ExpiredPairFixture::for_preservation();
    let mut checks = 0;
    let result = sample.checked_request().preserve(
        || Ok(sample.expires),
        || sample.checked_facts(),
        || {
            checks += 1;
            if checks == 2 {
                let archived = sample.path("replacement-checked/replacement-host.json");
                let bytes = fs::read(&archived).unwrap();
                fs::rename(&archived, sample.operator.join("held")).unwrap();
                FailedDiagnosticFixture::write(&archived, &bytes);
            }
            Ok(())
        },
    );
    assert_eq!(checks, 2);
    assert_eq!(result, Err(PlacementError::Uncertain));
    assert!(sample.preserve_checked().is_err());
    sample.check_retained();
}
