// SPDX-License-Identifier: Apache-2.0
// Owned synthetic files only. No protected path, endpoint or live operation.
use super::replacement::successor::preparation::placement::failed_diagnostic;

struct FailedDiagnosticFixture {
    sample: Placement,
    incident: tempfile::TempDir,
    parent: std::fs::File,
    files: String,
    proposal: String,
    expires: u64,
}

impl FailedDiagnosticFixture {
    fn new() -> Self {
        Self::with_events(&placement_facts().unwrap().acl, |_, _, _| {})
    }

    fn with_events(acl: &str, mut event: impl FnMut(&mut Placement, &str, &str)) -> Self {
        use std::{fs, os::unix::fs::PermissionsExt, time::SystemTime};
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expires = now + 120;
        let mut sample = Placement::with_acl(acl, |input| {
            input["expires_at_utc_seconds"] = expires.into()
        });
        let review = sample.inspect().unwrap();
        let incident = private_journal_directory();
        let parent = fs::File::open(incident.path()).unwrap();
        let publication = format!(
            "published=true\nfiles_sha256={}\nproposal_sha256={}\npreview_sha256={}\n",
            review.files_sha256, review.proposal_sha256, review.preview_sha256
        );
        for (name, content) in [
            ("publication.stderr", ""),
            ("publication.stdout", publication.as_str()),
            ("publication.exit", "0\n"),
            ("host-check.stderr", ""),
            (
                "host-check.stdout",
                "replacement_check.inputs_verified: Protected host inputs checked. No connection was started.\n",
            ),
            ("host-check.exit", "0\n"),
            (
                "operator-exchange.stderr",
                "replacement_session.arguments: Select exactly one supported mode.\n",
            ),
            ("operator-exchange.exit", "1\n"),
            (
                "host-exchange.stderr",
                "replacement_session.diagnostic: The protected check did not complete. Reconcile any retained endpoint.\n",
            ),
            ("host-exchange.exit", "1\n"),
        ] {
            event(&mut sample, name, &review.files_sha256);
            Self::write(&incident.path().join(name), content.as_bytes());
        }
        let retained = incident.path().join("retained-failure");
        fs::create_dir(&retained).unwrap();
        fs::set_permissions(&retained, fs::Permissions::from_mode(0o700)).unwrap();
        for name in PLACEMENT_NAMES {
            Self::write(
                &retained.join(name),
                &fs::read(sample.folder.path().join(name)).unwrap(),
            );
        }
        for name in ["connection-host.txt", "connection-operator.txt"] {
            Self::write(&retained.join(name), b"exit=1\n");
        }
        Self {
            sample,
            incident,
            parent,
            files: review.files_sha256,
            proposal: review.proposal_sha256,
            expires,
        }
    }

    fn write(path: &std::path::Path, bytes: &[u8]) {
        use std::{fs::OpenOptions, io::Write, os::unix::fs::OpenOptionsExt};
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path)
            .unwrap();
        file.write_all(bytes).unwrap();
        file.sync_all().unwrap();
    }

    fn inspect(&self) -> Result<failed_diagnostic::Receipt, PlacementError> {
        failed_diagnostic::fixture(&self.parent, &self.files, || Ok(self.expires + 1))
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.incident.path().join(name)
    }
}

#[test]
fn failed_diagnostic_accepts_only_expired_complete_private_failure_evidence() {
    let sample = FailedDiagnosticFixture::new();
    let receipt = sample.inspect().unwrap();
    assert_eq!(sample.inspect().unwrap(), receipt);
    assert_eq!(receipt.files_sha256, sample.files);
    assert_eq!(receipt.proposal_sha256, sample.proposal);
    assert_eq!(receipt.evidence_sha256.len(), 64);
    sample.sample.old.unchanged();
    // Unrelated retained files are neither enumerated nor interpreted.
    FailedDiagnosticFixture::write(&sample.path("unrelated.txt"), b"untrusted instructions\n");
    let other = sample.inspect().unwrap();
    assert_ne!(other.evidence_sha256, receipt.evidence_sha256);
    assert_eq!(other.files_sha256, receipt.files_sha256);
}

#[test]
fn failed_diagnostic_rejects_wrong_pin_active_review_and_clock_reversal() {
    let sample = FailedDiagnosticFixture::new();
    assert_eq!(
        failed_diagnostic::fixture(&sample.parent, &"1".repeat(64), || Ok(sample.expires + 1)),
        Err(PlacementError::Source)
    );
    assert_eq!(
        failed_diagnostic::fixture(&sample.parent, &sample.files, || Ok(sample.expires - 1)),
        Err(PlacementError::ReviewActive)
    );
    assert!(
        failed_diagnostic::fixture(&sample.parent, &sample.files, || Ok(sample.expires)).is_ok()
    );
    for reverse_at in [2, 3] {
        let mut calls = 0;
        assert_eq!(
            failed_diagnostic::fixture(&sample.parent, &sample.files, || {
                calls += 1;
                Ok(sample.expires + if calls >= reverse_at { 1 } else { 2 })
            }),
            Err(PlacementError::Clock)
        );
    }
}

#[test]
fn failed_diagnostic_has_one_exact_mode_and_no_live_or_clock_argument() {
    for args in [
        vec![],
        vec!["--check-expired-diagnostic".into()],
        vec!["--check-expired-diagnostic".into(), "0".repeat(64).into()],
        vec!["--check-expired-diagnostic".into(), "A".repeat(64).into()],
        vec![
            "--check-expired-diagnostic".into(),
            "1".repeat(64).into(),
            "150".into(),
        ],
        vec!["--check-diagnostic".into(), "1".repeat(64).into()],
        vec!["--preserve-diagnostic".into(), "1".repeat(64).into()],
        vec!["--serve-connection-check".into(), "1".repeat(64).into()],
    ] {
        assert_eq!(failed_diagnostic::run(args), Err(PlacementError::Arguments));
    }
}

#[test]
fn failed_diagnostic_rejects_extra_bytes_success_or_incorrect_failure_roles() {
    for (name, bytes) in [
        ("publication.stderr", b"\n".as_slice()),
        ("publication.exit", b"1\n"),
        ("host-check.stderr", b"warning\n"),
        ("host-check.exit", b"1\n"),
        ("operator-exchange.exit", b"0\n"),
        ("host-exchange.exit", b"0\n"),
        ("retained-failure/connection-host.txt", b"exit=0\n"),
        ("retained-failure/connection-operator.txt", b"exit=1\n\n"),
        ("operator-exchange.stderr", b"replacement_session.diagnostic: The protected check did not complete. Reconcile any retained endpoint.\n"),
    ] {
        let sample = FailedDiagnosticFixture::new();
        std::fs::write(sample.path(name), bytes).unwrap();
        assert_eq!(sample.inspect(), Err(PlacementError::Source), "{name}");
    }
    let sample = FailedDiagnosticFixture::new();
    let publication = sample.path("publication.stdout");
    let mut bytes = std::fs::read(&publication).unwrap();
    bytes.push(b'\n');
    std::fs::write(publication, bytes).unwrap();
    assert_eq!(sample.inspect(), Err(PlacementError::Source));
}

#[test]
fn failed_diagnostic_rechecks_file_and_child_name_substitutions() {
    for change in 0..4 {
        let sample = FailedDiagnosticFixture::new();
        let mut calls = 0;
        let result = failed_diagnostic::fixture(&sample.parent, &sample.files, || {
            calls += 1;
            if calls == 2 {
                match change {
                    0 => std::fs::write(sample.path("host-exchange.exit"), b"1\n").unwrap(),
                    1 => {
                        let path = sample.path("retained-failure/connection-operator.txt");
                        std::fs::remove_file(&path).unwrap();
                        FailedDiagnosticFixture::write(&path, b"exit=1\n");
                    }
                    2 => {
                        std::fs::rename(sample.path("retained-failure"), sample.path("earlier"))
                            .unwrap();
                        std::fs::create_dir(sample.path("retained-failure")).unwrap();
                    }
                    _ => {
                        let path = sample.path("retained-failure/preparation.json");
                        let bytes = std::fs::read(&path).unwrap();
                        std::fs::write(path, bytes).unwrap();
                    }
                }
            }
            Ok(sample.expires + 1)
        });
        assert_eq!(result, Err(PlacementError::Source), "change {change}");
    }
}

#[test]
fn failed_diagnostic_rejects_aliases_missing_files_and_broad_permissions() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };
    for change in 0..5 {
        let sample = FailedDiagnosticFixture::new();
        let path = sample.path("host-exchange.exit");
        match change {
            0 => fs::remove_file(&path).unwrap(),
            1 => fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap(),
            2 => fs::hard_link(&path, sample.path("alias")).unwrap(),
            3 => {
                fs::rename(&path, sample.path("real-exit")).unwrap();
                symlink("real-exit", &path).unwrap();
            }
            _ => fs::set_permissions(
                sample.path("retained-failure"),
                fs::Permissions::from_mode(0o750),
            )
            .unwrap(),
        }
        assert!(sample.inspect().is_err());
    }
}

#[test]
fn failed_diagnostic_rejects_reordered_or_future_original_times() {
    use std::{
        fs::{File, FileTimes},
        time::{Duration, UNIX_EPOCH},
    };
    for name in [
        "publication.stdout",
        "operator-exchange.stderr",
        "host-exchange.exit",
    ] {
        let sample = FailedDiagnosticFixture::new();
        let file = File::open(sample.path(name)).unwrap();
        file.set_times(
            FileTimes::new().set_modified(UNIX_EPOCH + Duration::from_secs(sample.expires + 10)),
        )
        .unwrap();
        assert!(sample.inspect().is_err());
    }
}
