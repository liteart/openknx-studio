// SPDX-License-Identifier: Apache-2.0
// Ordinary-account synthetic reviews and temporary local sockets only.
use diagnostic_archive::expired_pair;

#[derive(Clone)]
struct ExpiredPairTemplate {
    originals: [Vec<u8>; 6],
    files: String,
    proposal: String,
    expires: u64,
}

struct ExpiredPairFixture {
    source: std::fs::File,
    operator: std::path::PathBuf,
    store: std::path::PathBuf,
    files: String,
    proposal: String,
    genuine: Option<Box<ArchiveFixture>>,
    _operator: Option<tempfile::TempDir>,
    _store: Option<tempfile::TempDir>,
    original: String,
    diagnostic: String,
    expected: String,
    expires: u64,
}

impl ExpiredPairFixture {
    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    fn new() -> Self {
        use nix::unistd::{fchown, getegid, geteuid};
        use std::{
            fs,
            os::unix::{
                fs::{MetadataExt, PermissionsExt},
                net::UnixListener,
            },
            sync::Mutex,
        };
        static TEMPLATE: Mutex<Option<ExpiredPairTemplate>> = Mutex::new(None);
        let template = {
            let mut cached = TEMPLATE.lock().unwrap();
            // Refresh before expiry even when a long-running test process
            // retains the template. Each check still receives real FS times.
            if cached
                .as_ref()
                .is_none_or(|value| value.expires <= Self::now() + 120)
            {
                let genuine = Self::preserved();
                *cached = Some(ExpiredPairTemplate {
                    originals: PLACEMENT_NAMES
                        .map(|name| fs::read(genuine.operator.join(name)).unwrap()),
                    files: genuine.files.clone(),
                    proposal: genuine.proposal.clone(),
                    expires: genuine.expires,
                });
            }
            cached.as_ref().unwrap().clone()
        };
        let operator = tempfile::Builder::new()
            .prefix("ep")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let source = fs::File::open(operator.path()).unwrap();
        for (name, bytes) in PLACEMENT_NAMES.into_iter().zip(&template.originals) {
            FailedDiagnosticFixture::write(&operator.path().join(name), bytes);
        }
        let store = tempfile::Builder::new()
            .prefix("s")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in(operator.path())
            .unwrap();
        // A private umask can remove the search bits during mkdir. Model
        // the real store inside the still-private operator directory.
        fs::set_permissions(store.path(), fs::Permissions::from_mode(0o711)).unwrap();
        fchown(fs::File::open(store.path()).unwrap(), None, Some(getegid())).unwrap();
        for (name, bytes) in PLACEMENT_NAMES.into_iter().take(4).zip(&template.originals) {
            let path = store.path().join(name);
            FailedDiagnosticFixture::write(&path, bytes);
            fchown(fs::File::open(path).unwrap(), None, Some(getegid())).unwrap();
        }
        for name in ["replacement-failed", "replacement-execution"] {
            let path = store.path().join(name);
            fs::create_dir(&path).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
            fchown(fs::File::open(path).unwrap(), None, Some(getegid())).unwrap();
        }
        let path = store.path().join("replacement.sock");
        let listener = UnixListener::bind(&path).unwrap();
        nix::unistd::chown(&path, None, Some(getegid())).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        exacl::setfacl(
            &[&path],
            &[exacl::AclEntry::allow_user(
                &geteuid().to_string(),
                exacl::Perm::WRITE,
                None,
            )],
            Some(exacl::AclOption::SYMLINK_ACL),
        )
        .unwrap();
        drop(listener);
        let socket = fs::symlink_metadata(&path).unwrap();
        let original = (i128::from(socket.ctime()) * 1_000_000_000
            + i128::from(socket.ctime_nsec()))
        .to_string();
        let record = format!(
            "connection_check.correlation={}\nproposal_sha256={}\nexit=0\n",
            "1".repeat(64),
            template.proposal
        );
        for name in ["connection-host.txt", "connection-operator.txt"] {
            FailedDiagnosticFixture::write(&operator.path().join(name), record.as_bytes());
        }
        // This test-only rename prepares fresh metadata for table mutations.
        // preserved() separately exercises the genuine archive implementation.
        fs::rename(path, store.path().join("replacement-diagnostic.sock")).unwrap();
        let mut fixture = Self {
            source,
            operator: operator.path().to_path_buf(),
            store: store.path().to_path_buf(),
            files: template.files,
            proposal: template.proposal,
            genuine: None,
            _operator: Some(operator),
            _store: Some(store),
            original,
            diagnostic: String::new(),
            expected: String::new(),
            expires: template.expires,
        };
        fixture.diagnostic = fixture.independent_pair();
        fixture.expected = fixture.independent_digest();
        fixture
    }

    fn preserved() -> Self {
        Self::preserved_profile(true)
    }

    fn preserved_profile(archive_diagnostic: bool) -> Self {
        use nix::unistd::{fchown, getegid, geteuid};
        use std::{
            fs,
            os::unix::{
                fs::{MetadataExt, PermissionsExt},
                net::UnixListener,
            },
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expires = now + 600;
        let acl = crate::provisioning::native_operator_acl_uuid(geteuid().as_raw()).unwrap();
        let sample = Placement::with_acl(&acl, |input| {
            input["expires_at_utc_seconds"] = expires.into()
        });
        let files = sample.inspect().unwrap().files_sha256;
        fchown(&sample.old.parent, None, Some(getegid())).unwrap();
        let facts = || {
            let mut facts = placement_facts()?;
            facts.acl = acl.clone();
            Ok(facts)
        };
        assert!(
            placement::fixture(
                &sample.old.parent,
                &sample.source,
                &files,
                || Ok(101),
                facts
            )
            .unwrap()
            .published
        );
        // Existing store files can inherit a different group on macOS.
        for name in PLACEMENT_NAMES
            .into_iter()
            .take(4)
            .chain(["replacement-execution"])
        {
            fchown(
                fs::File::open(sample.old.directory.path().join(name)).unwrap(),
                None,
                Some(getegid()),
            )
            .unwrap();
        }
        let path = sample.old.directory.path().join("replacement.sock");
        let listener = UnixListener::bind(&path).unwrap();
        nix::unistd::chown(&path, None, Some(getegid())).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        exacl::setfacl(
            &[&path],
            &[exacl::AclEntry::allow_user(
                &geteuid().to_string(),
                exacl::Perm::WRITE,
                None,
            )],
            Some(exacl::AclOption::SYMLINK_ACL),
        )
        .unwrap();
        drop(listener);
        let socket = fs::symlink_metadata(&path).unwrap();
        let original = (i128::from(socket.ctime()) * 1_000_000_000
            + i128::from(socket.ctime_nsec()))
        .to_string();
        let proposal = sample.inspect().unwrap().proposal_sha256;
        let record = format!(
            "connection_check.correlation={}\nproposal_sha256={proposal}\nexit=0\n",
            "1".repeat(64)
        );
        for name in ["connection-host.txt", "connection-operator.txt"] {
            FailedDiagnosticFixture::write(&sample.folder.path().join(name), record.as_bytes());
        }
        let archive = ArchiveFixture { sample, files, acl };
        let diagnostic = archive.inspect().unwrap().diagnostic_sha256;
        if archive_diagnostic {
            assert!(archive.preserve(&diagnostic).unwrap().archived);
        }
        let failed = archive.store().join("replacement-failed");
        fs::create_dir(&failed).unwrap();
        fs::set_permissions(&failed, fs::Permissions::from_mode(0o700)).unwrap();
        fchown(fs::File::open(&failed).unwrap(), None, Some(getegid())).unwrap();
        let mut fixture = Self {
            source: archive.sample.source.try_clone().unwrap(),
            operator: archive.sample.folder.path().to_path_buf(),
            store: archive.store().to_path_buf(),
            files: archive.files.clone(),
            proposal,
            genuine: Some(Box::new(archive)),
            _operator: None,
            _store: None,
            original,
            diagnostic,
            expected: String::new(),
            expires,
        };
        if archive_diagnostic {
            fixture.expected = fixture.independent_digest();
        }
        fixture
    }

    fn path(&self, name: &str) -> std::path::PathBuf {
        self.store.as_path().join(name)
    }

    fn independent_pair(&self) -> String {
        // Independent public recipe, no checker helpers or generated receipt.
        use std::{fs, os::unix::fs::MetadataExt};
        let mut bytes = b"openknx-studio.closed-diagnostic.v1\0".to_vec();
        bytes.extend(self.files.bytes());
        let root = fs::symlink_metadata(self.store.as_path()).unwrap();
        let sock = fs::symlink_metadata(self.path("replacement-diagnostic.sock"))
            .or_else(|_| fs::symlink_metadata(self.path("replacement.sock")))
            .unwrap();
        let ns: u64 = self.original.parse().unwrap();
        for value in [
            root.dev(),
            root.ino(),
            sock.dev(),
            sock.ino(),
            ns / 1_000_000_000,
            ns % 1_000_000_000,
        ] {
            bytes.extend(value.to_be_bytes());
        }
        for name in ["connection-host.txt", "connection-operator.txt"] {
            let path = self.operator.as_path().join(name);
            let meta = fs::symlink_metadata(&path).unwrap();
            bytes.extend(name.bytes());
            bytes.push(0);
            for value in [
                meta.dev(),
                meta.ino(),
                meta.mtime() as u64,
                meta.mtime_nsec() as u64,
                meta.ctime() as u64,
                meta.ctime_nsec() as u64,
                meta.len(),
            ] {
                bytes.extend(value.to_be_bytes());
            }
            bytes.extend(fs::read(path).unwrap());
        }
        knx_selected_product_parser::sha256(&bytes)
    }

    fn independent_digest(&self) -> String {
        use std::{fs, os::unix::fs::MetadataExt};
        let digest = self.independent_pair();
        assert_eq!(digest, self.diagnostic);
        let proposal = &self.proposal;
        let receipt = |archived| {
            format!("archived={archived}\ndiagnostic_sha256={digest}\nproposal_sha256={proposal}\n")
        };
        let sha = knx_selected_product_parser::sha256;
        let mut lines = format!(
            "openknx-studio.expired-pair.v1\nfiles_sha256={}\ninspection_sha256={}\nbefore_sha256={}\npreservation_sha256={}\n",
            self.files,
            sha(receipt(false).as_bytes()),
            sha(format!("closed-pair.v1 {} {digest}\n", self.original).as_bytes()),
            sha(receipt(true).as_bytes())
        );
        for name in [
            ".",
            "replacement-failed",
            "replacement-execution",
            "replacement-diagnostic.sock",
            "replacement.knxprod",
            "replacement-material.json",
            "replacement-selection.json",
            "replacement-host.json",
        ] {
            let m = fs::symlink_metadata(if name == "." {
                self.store.as_path().to_path_buf()
            } else {
                self.path(name)
            })
            .unwrap();
            lines.push_str(&format!(
                "{name} {} {} {} {} {} {} {} {} {}\n",
                m.dev(),
                m.ino(),
                m.mode(),
                m.uid(),
                m.gid(),
                m.nlink(),
                m.len(),
                i128::from(m.mtime()) * 1_000_000_000 + i128::from(m.mtime_nsec()),
                i128::from(m.ctime()) * 1_000_000_000 + i128::from(m.ctime_nsec())
            ));
        }
        sha(lines.as_bytes())
    }

    fn inspect(&self) -> Result<expired_pair::Receipt, PlacementError> {
        self.inspect_with(|| Ok(self.expires))
    }

    fn inspect_with(
        &self,
        clock: impl FnMut() -> Result<u64, PlacementError>,
    ) -> Result<expired_pair::Receipt, PlacementError> {
        expired_pair::fixture(
            &self.source,
            self.store.as_path(),
            &self.files,
            &self.original,
            &self.expected,
            clock,
        )
    }
}

#[test]
fn expired_pair_matches_independent_reconstruction_without_mutation_or_connection() {
    let sample = ExpiredPairFixture::preserved();
    let receipt = sample.inspect().unwrap();
    assert_eq!(receipt.recorded_pair_sha256, sample.expected);
    assert_eq!(receipt.diagnostic_sha256, sample.diagnostic);
    assert_eq!(receipt.files_sha256, sample.files);
    assert_eq!(receipt.proposal_sha256, sample.proposal);
    assert_eq!(sample.inspect().unwrap(), receipt);
    assert_eq!(sample.independent_digest(), sample.expected);
    // Emptiness and continuous inactivity are intentionally not established.
    sample.genuine.as_ref().unwrap().sample.old.unchanged();
}

#[test]
fn expired_pair_requires_actual_expiry_independent_pin_and_nondecreasing_clock() {
    let sample = ExpiredPairFixture::new();
    assert_eq!(
        sample.inspect().unwrap().recorded_pair_sha256,
        sample.expected
    );
    assert_eq!(
        sample.inspect_with(|| Ok(sample.expires - 1)),
        Err(PlacementError::ReviewActive)
    );
    for call in [2, 3] {
        let mut calls = 0;
        assert_eq!(
            sample.inspect_with(|| {
                calls += 1;
                Ok(sample.expires + if calls < call { 2 } else { 1 })
            }),
            Err(PlacementError::Clock)
        );
    }
    for (files, original, expected) in [
        (
            "1".repeat(64),
            sample.original.clone(),
            sample.expected.clone(),
        ),
        (
            sample.files.clone(),
            sample.original.clone(),
            "2".repeat(64),
        ),
        (
            sample.files.clone(),
            "1000000000000000000".into(),
            sample.expected.clone(),
        ),
        (
            sample.files.clone(),
            "9999999999999999999".into(),
            sample.expected.clone(),
        ),
    ] {
        assert!(
            expired_pair::fixture(
                &sample.source,
                sample.store.as_path(),
                &files,
                &original,
                &expected,
                || Ok(sample.expires)
            )
            .is_err()
        );
    }
}

#[test]
fn expired_pair_refuses_missing_partial_noisy_failed_and_substituted_records() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };
    for name in ["connection-host.txt", "connection-operator.txt"] {
        for change in 0..11 {
            let sample = ExpiredPairFixture::new();
            let path = sample.operator.as_path().join(name);
            let bytes = fs::read(&path).unwrap();
            match change {
                0 => fs::remove_file(&path).unwrap(),
                1 => fs::write(&path, b"").unwrap(),
                2 => fs::write(&path, &bytes[..bytes.len() - 1]).unwrap(),
                3 => fs::write(&path, [bytes.as_slice(), b"noise\n"].concat()).unwrap(),
                4 => fs::write(
                    &path,
                    String::from_utf8(bytes)
                        .unwrap()
                        .replace("exit=0", "exit=1"),
                )
                .unwrap(),
                5 => fs::write(&path, [0xff; 257]).unwrap(),
                6 => {
                    fs::remove_file(&path).unwrap();
                    FailedDiagnosticFixture::write(&path, &bytes);
                }
                7 => {
                    fs::remove_file(&path).unwrap();
                    symlink("absent", &path).unwrap();
                }
                8 => fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap(),
                9 => fs::File::options()
                    .write(true)
                    .open(&path)
                    .unwrap()
                    .set_modified(std::time::UNIX_EPOCH)
                    .unwrap(),
                _ => {
                    fs::rename(&path, path.with_extension("saved")).unwrap();
                    fs::hard_link(path.with_extension("saved"), &path).unwrap();
                }
            }
            assert!(sample.inspect().is_err(), "{name} change {change}");
        }
    }
}

#[test]
fn expired_pair_rejects_changed_originals_named_metadata_and_all_fences() {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
    };
    for name in PLACEMENT_NAMES {
        let sample = ExpiredPairFixture::new();
        let path = sample.operator.as_path().join(name);
        let bytes = fs::read(&path).unwrap();
        fs::write(path, bytes).unwrap();
        assert!(sample.inspect().is_err(), "source {name}");
    }
    for name in [
        "replacement.sock",
        "operator.sock",
        "activation.pending",
        "replacement-execution.staging",
    ] {
        let sample = ExpiredPairFixture::new();
        symlink("missing", sample.path(name)).unwrap();
        assert!(sample.inspect().is_err(), "fence {name}");
    }
    for name in [
        "replacement-failed",
        "replacement-execution",
        "replacement-diagnostic.sock",
        "replacement.knxprod",
        "replacement-material.json",
        "replacement-selection.json",
        "replacement-host.json",
    ] {
        for change in 0..4 {
            let sample = ExpiredPairFixture::new();
            let path = sample.path(name);
            match change {
                0 => fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap(),
                1 => fs::rename(&path, sample.path("retained-other")).unwrap(),
                2 => {
                    fs::rename(&path, sample.path("retained-other")).unwrap();
                    symlink("retained-other", &path).unwrap();
                }
                _ => {
                    fs::rename(&path, sample.path("retained-other")).unwrap();
                    fs::create_dir(&path).unwrap();
                    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
                }
            }
            assert!(sample.inspect().is_err(), "{name} change {change}");
        }
    }
}

#[test]
fn expired_pair_rechecks_metadata_sources_fences_and_store_target_swaps() {
    use std::fs;
    for at in [2, 3] {
        for change in 0..5 {
            let sample = ExpiredPairFixture::new();
            let mut calls = 0;
            let result = sample.inspect_with(|| {
                calls += 1;
                if calls == at {
                    match change {
                        0 => {
                            fs::write(
                                sample.operator.as_path().join("connection-host.txt"),
                                b"exit=0\n",
                            )
                            .unwrap();
                        }
                        1 => {
                            let path = sample.operator.as_path().join("replacement-host.json");
                            let bytes = fs::read(&path).unwrap();
                            fs::write(path, bytes).unwrap();
                        }
                        2 => {
                            fs::create_dir(sample.path("activation.pending")).unwrap();
                        }
                        3 => {
                            fs::rename(
                                sample.path("replacement-diagnostic.sock"),
                                sample.path("another.sock"),
                            )
                            .unwrap();
                        }
                        _ => {
                            let old = sample.store.as_path().with_extension("earlier");
                            fs::rename(sample.store.as_path(), &old).unwrap();
                            fs::create_dir(sample.store.as_path()).unwrap();
                        }
                    }
                }
                Ok(sample.expires)
            });
            assert!(result.is_err(), "at {at} change {change}");
        }
    }
}

#[test]
fn expired_pair_has_only_one_exact_ordinary_read_only_command() {
    for original in [
        "",
        "0",
        "0".repeat(19).as_str(),
        "0189000000123456789",
        "+1890000000123456789",
        "1890000000123456789\n",
        "189000000012345678",
        "18900000001234567890",
    ] {
        assert_eq!(
            expired_pair::run(vec![
                "--check-expired-pair".into(),
                "1".repeat(64).into(),
                original.into()
            ]),
            Err(PlacementError::Arguments)
        );
    }
    for args in [
        vec![],
        vec!["--help"],
        vec!["--check-expired-pair"],
        vec!["--approve", "1", "2"],
        vec!["--check-expired-pair", "1", "1890000000123456789"],
        vec!["--check-expired-pair", "1", "1890000000123456789", "extra"],
    ] {
        assert_eq!(
            expired_pair::run(args.into_iter().map(Into::into).collect()),
            Err(PlacementError::Arguments)
        );
    }
}

#[test]
fn expired_pair_allows_passive_preview_metadata_after_preservation_before_expiry() {
    use std::fs;
    let sample = ExpiredPairFixture::new();
    let path = sample.operator.as_path().join("replacement-preview.html");
    let modified = fs::metadata(&path).unwrap().modified().unwrap();
    // Reproduce a passive viewer's metadata update while retaining the
    // original content, modification time, and identity.
    fs::OpenOptions::new()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(modified)
        .unwrap();
    assert!(sample.inspect().is_ok());
    assert_eq!(sample.independent_digest(), sample.expected);
}
