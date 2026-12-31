// SPDX-License-Identifier: Apache-2.0
// Ordinary-account temporary stores and native sockets; all identities and
// installed-image observations are synthetic. No installed path is opened.
use expired_pair::Profile as ExpiredProfile;

const UNUSED_PRIORS: [&str; 5] = [
    "replacement-failed",
    "replacement-checked",
    "replacement-stopped",
    "replacement-interrupted",
    "replacement-refused-control",
];
impl ExpiredPairFixture {
    fn unused() -> Self {
        use nix::unistd::{fchown, getegid};
        use std::{fs, os::unix::fs::PermissionsExt};
        let mut sample = Self::preserved_profile(false);
        for name in [
            "config.json",
            "service-manifest.json",
            "write-plan.json",
            "verified-assertion.json",
            "enrollment.lock",
            "execution",
        ] {
            fchown(
                fs::File::open(sample.path(name)).unwrap(),
                None,
                Some(getegid()),
            )
            .unwrap();
        }
        for name in UNUSED_PRIORS {
            let path = sample.path(name);
            if name != "replacement-failed" {
                fs::create_dir(&path).unwrap();
                fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
                fchown(fs::File::open(&path).unwrap(), None, Some(getegid())).unwrap();
            }
            FailedDiagnosticFixture::write(&path.join("earlier"), name.as_bytes());
        }
        sample.expected = sample.unused_digest();
        sample
    }

    fn unused_digest(&self) -> String {
        use std::{fs, os::unix::fs::MetadataExt};
        let sha = knx_selected_product_parser::sha256;
        let diagnostic = self.independent_pair();
        assert_eq!(diagnostic, self.diagnostic);
        let mut text = format!(
            "openknx-studio.unused-pair.v1\nfiles_sha256={}\ninspection_sha256={}\nbefore_sha256={}\n",
            self.files,
            sha(format!(
                "archived=false\ndiagnostic_sha256={diagnostic}\nproposal_sha256={}\n",
                self.proposal
            )
            .as_bytes()),
            sha(format!("closed-pair.v1 {} {diagnostic}\n", self.original).as_bytes()),
        );
        for name in [
            ".",
            "replacement-failed",
            "replacement-execution",
            "replacement.sock",
            "replacement.knxprod",
            "replacement-material.json",
            "replacement-selection.json",
            "replacement-host.json",
            "replacement-checked",
            "replacement-stopped",
            "replacement-interrupted",
            "replacement-refused-control",
        ] {
            let m = fs::symlink_metadata(self.path(name)).unwrap();
            text.push_str(&format!(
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
        sha(text.as_bytes())
    }

    fn preserve_unused(&self) -> Result<expired_pair::Receipt, PlacementError> {
        self.checked_request().preserve_profile(
            ExpiredProfile::Unused,
            || Ok(self.expires),
            || self.checked_facts(),
            || Ok(()),
        )
    }

    fn unused_priors_retained(&self) {
        self.genuine.as_ref().unwrap().sample.old.unchanged();
        for name in UNUSED_PRIORS {
            assert_eq!(
                std::fs::read(self.path(name).join("earlier")).unwrap(),
                name.as_bytes()
            );
        }
    }

    fn unused_unmoved(&self) {
        for name in PLACEMENT_NAMES[..4]
            .iter()
            .copied()
            .chain(["replacement-execution", "replacement.sock"])
        {
            assert!(self.path(name).try_exists().unwrap());
        }
        assert!(
            !self
                .path("replacement-execution.staging")
                .try_exists()
                .unwrap()
        );
        self.unused_priors_retained();
    }
}

#[test]
fn unused_review_preserves_only_original_socket_and_empty_selection() {
    use std::fs;
    let sample = ExpiredPairFixture::unused();
    let receipt = sample.preserve_unused().unwrap();
    assert_eq!(receipt.recorded_pair_sha256, sample.expected);
    assert_eq!(receipt.diagnostic_sha256, sample.diagnostic);
    let archive = sample.path("replacement-unused");
    assert_eq!(fs::read_dir(&archive).unwrap().count(), 5);
    assert!(archive.join("replacement.sock").try_exists().unwrap());
    assert!(
        !sample
            .path("replacement-diagnostic.sock")
            .try_exists()
            .unwrap()
    );
    for name in PLACEMENT_NAMES[..4]
        .iter()
        .copied()
        .chain(["replacement-execution", "replacement.sock"])
    {
        assert!(!sample.path(name).try_exists().unwrap());
    }
    sample.unused_priors_retained();
    assert!(sample.preserve_unused().is_err());
}

#[test]
fn unused_review_refuses_active_changed_receipts_metadata_fences_and_nonempty_execution() {
    use std::{fs, os::unix::fs::symlink};
    for change in 0..9 {
        let sample = ExpiredPairFixture::unused();
        match change {
            0 => {}
            1 => fs::write(sample.operator.join("connection-host.txt"), b"exit=0\n").unwrap(),
            2 => fs::write(sample.path("replacement-host.json"), b"{}\n").unwrap(),
            3 => FailedDiagnosticFixture::write(
                &sample.path("replacement-execution/unexpected"),
                b"x",
            ),
            4 => symlink("missing", sample.path("replacement-diagnostic.sock")).unwrap(),
            5 => symlink("missing", sample.path("replacement-unused")).unwrap(),
            6 => fs::create_dir(sample.path("operator.sock")).unwrap(),
            7 => fs::create_dir(sample.path("activation.pending")).unwrap(),
            _ => fs::rename(sample.path("replacement-interrupted"), sample.path("held")).unwrap(),
        }
        let result = sample.checked_request().preserve_profile(
            ExpiredProfile::Unused,
            || {
                Ok(if change == 0 {
                    sample.expires - 1
                } else {
                    sample.expires
                })
            },
            || sample.checked_facts(),
            || Ok(()),
        );
        if change == 0 {
            assert_eq!(result, Err(PlacementError::ReviewActive));
        } else {
            assert!(result.is_err(), "case {change}");
        }
        assert!(sample.path("replacement.sock").try_exists().unwrap());
        assert!(
            !sample
                .path("replacement-execution.staging")
                .try_exists()
                .unwrap()
        );
    }
}

#[test]
fn unused_review_refuses_changed_original_time_and_prior_archive_substitution() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let sample = ExpiredPairFixture::unused();
    let wrong = (sample.original.parse::<u64>().unwrap() - 1).to_string();
    let mut request = sample.checked_request();
    request.original = &wrong;
    assert!(
        request
            .preserve_profile(
                ExpiredProfile::Unused,
                || Ok(sample.expires),
                || sample.checked_facts(),
                || Ok(())
            )
            .is_err()
    );
    sample.unused_unmoved();
    for name in UNUSED_PRIORS {
        let sample = ExpiredPairFixture::unused();
        let mut replaced = false;
        let result = sample.checked_request().preserve_profile(
            ExpiredProfile::Unused,
            || Ok(sample.expires),
            || sample.checked_facts(),
            || {
                if !replaced {
                    replaced = true;
                    fs::rename(sample.path(name), sample.operator.join("held")).unwrap();
                    fs::create_dir(sample.path(name)).unwrap();
                    fs::set_permissions(sample.path(name), fs::Permissions::from_mode(0o700))
                        .unwrap();
                }
                Ok(())
            },
        );
        assert_eq!(result, Err(PlacementError::Conflict), "{name}");
        assert!(sample.path("replacement.sock").try_exists().unwrap());
        assert!(
            !sample
                .path("replacement-execution.staging")
                .try_exists()
                .unwrap()
        );
    }
}

#[test]
fn unused_review_refuses_busy_socket_without_sending_request_bytes() {
    use nix::unistd::{chown, getegid, geteuid};
    use std::{
        fs,
        io::Read,
        os::unix::{
            fs::{MetadataExt, PermissionsExt},
            net::UnixListener,
        },
    };
    let mut sample = ExpiredPairFixture::unused();
    let path = sample.path("replacement.sock");
    fs::remove_file(&path).unwrap();
    let listener = UnixListener::bind(&path).unwrap();
    listener.set_nonblocking(true).unwrap();
    chown(&path, None, Some(getegid())).unwrap();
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
    let m = fs::symlink_metadata(path).unwrap();
    sample.original =
        (i128::from(m.ctime()) * 1_000_000_000 + i128::from(m.ctime_nsec())).to_string();
    for name in ["connection-host.txt", "connection-operator.txt"] {
        let path = sample.operator.join(name);
        let bytes = fs::read(&path).unwrap();
        fs::write(path, bytes).unwrap();
    }
    sample.diagnostic = sample.independent_pair();
    sample.expected = sample.unused_digest();
    assert_eq!(sample.preserve_unused(), Err(PlacementError::Conflict));
    let (mut stream, _) = listener.accept().unwrap();
    let mut byte = [0];
    assert_eq!(stream.read(&mut byte).unwrap(), 0);
    sample.unused_unmoved();
}

#[test]
fn unused_review_retains_partial_staging_and_lost_confirmation_without_retry() {
    for after_publication in [false, true] {
        let sample = ExpiredPairFixture::unused();
        let mut quiet = 0;
        let result = sample.checked_request().preserve_profile(
            ExpiredProfile::Unused,
            || Ok(sample.expires),
            || {
                if !after_publication
                    && sample
                        .path("replacement-execution.staging/replacement.sock")
                        .try_exists()
                        .unwrap()
                {
                    return Err(PlacementError::Installation);
                }
                sample.checked_facts()
            },
            || {
                quiet += 1;
                if after_publication && quiet == 2 {
                    Err(PlacementError::Conflict)
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result, Err(PlacementError::Uncertain));
        let retained = if after_publication {
            "replacement-unused"
        } else {
            "replacement-execution.staging"
        };
        assert_eq!(std::fs::read_dir(sample.path(retained)).unwrap().count(), 5);
        assert!(sample.preserve_unused().is_err());
        sample.unused_priors_retained();
    }
}
