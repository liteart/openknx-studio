// SPDX-License-Identifier: Apache-2.0
// Temporary protected store, disposable credentials and local sockets only.
use super::replacement::successor::preparation::placement::archive as diagnostic_archive;

struct ArchiveFixture {
    sample: Placement,
    files: String,
    acl: String,
}

impl ArchiveFixture {
    fn new() -> Self {
        Self::with_material(device_material())
    }
    fn with_material(material: Vec<u8>) -> Self {
        use nix::unistd::{getegid, geteuid};
        use std::{
            fs,
            os::unix::{fs::PermissionsExt, net::UnixListener},
        };
        let acl = crate::provisioning::native_operator_acl_uuid(geteuid().as_raw()).unwrap();
        let sample = Placement::with_material(&acl, material, |_| {});
        let report = sample.inspect().unwrap();
        let files = report.files_sha256;
        let old = &sample.old;
        nix::unistd::fchown(&old.parent, None, Some(getegid())).unwrap();
        let facts = || {
            let mut facts = placement_facts()?;
            facts.acl = acl.clone();
            Ok(facts)
        };
        assert!(
            placement::fixture(&old.parent, &sample.source, &files, || Ok(101), facts)
                .unwrap()
                .published
        );
        let socket = old.directory.path().join("replacement.sock");
        let listener = UnixListener::bind(&socket).unwrap();
        nix::unistd::chown(&socket, None, Some(getegid())).unwrap();
        fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).unwrap();
        exacl::setfacl(
            &[&socket],
            &[exacl::AclEntry::allow_user(
                &geteuid().to_string(),
                exacl::Perm::WRITE,
                None,
            )],
            Some(exacl::AclOption::SYMLINK_ACL),
        )
        .unwrap();
        drop(listener);
        let record = format!(
            "connection_check.correlation={}\nproposal_sha256={}\nexit=0\n",
            "1".repeat(64),
            report.proposal_sha256
        );
        for name in ["connection-host.txt", "connection-operator.txt"] {
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .mode(0o600)
                .write(true)
                .open(sample.folder.path().join(name))
                .unwrap();
            std::io::Write::write_all(&mut file, record.as_bytes()).unwrap();
        }
        Self { sample, files, acl }
    }

    fn store(&self) -> &std::path::Path {
        self.sample.old.directory.path()
    }
    fn inspect(&self) -> Result<diagnostic_archive::Receipt, PlacementError> {
        diagnostic_archive::inspect_fixture(&self.sample.source, self.store(), &self.files, 102)
    }
    fn facts(&self) -> Result<PlacementFacts, PlacementError> {
        let mut facts = placement_facts()?;
        facts.acl = self.acl.clone();
        Ok(facts)
    }

    fn preserve(&self, pin: &str) -> Result<diagnostic_archive::Receipt, PlacementError> {
        self.attempt(pin, || Ok(103), || self.facts())
    }

    fn attempt(
        &self,
        pin: &str,
        time: impl FnMut() -> Result<u64, PlacementError>,
        observe: impl FnMut() -> Result<PlacementFacts, PlacementError>,
    ) -> Result<diagnostic_archive::Receipt, PlacementError> {
        diagnostic_archive::fixture(
            &self.sample.old.parent,
            self.store(),
            &self.sample.source,
            &self.files,
            pin,
            time,
            observe,
        )
    }

    fn retained(&self) {
        assert!(self.store().join("replacement.sock").try_exists().unwrap());
        assert!(
            !self
                .store()
                .join("replacement-diagnostic.sock")
                .try_exists()
                .unwrap()
        );
        self.sample.old.unchanged();
    }
}

#[test]
fn archive_preserves_the_compared_inode_once_and_releases_a_fresh_socket_name() {
    use std::{
        fs,
        os::unix::{fs::MetadataExt, net::UnixListener},
    };
    let fixture = ArchiveFixture::new();
    let report = fixture.inspect().unwrap();
    assert!(!report.archived);
    let store = fixture.store();
    let source = store.join("replacement.sock");
    let archive = store.join("replacement-diagnostic.sock");
    let original = fs::symlink_metadata(&source).unwrap();
    // Reconstruct the documented pin independently from filesystem facts,
    // without the proof's snapshots, timestamp structs or framing helpers.
    let parent = fs::symlink_metadata(store).unwrap();
    let mut bytes = b"openknx-studio.closed-diagnostic.v1\0".to_vec();
    bytes.extend_from_slice(fixture.files.as_bytes());
    for field in [
        parent.dev(),
        parent.ino(),
        original.dev(),
        original.ino(),
        original.ctime() as u64,
        original.ctime_nsec() as u64,
    ] {
        bytes.extend(field.to_be_bytes());
    }
    for name in ["connection-host.txt", "connection-operator.txt"] {
        let path = fixture.sample.folder.path().join(name);
        let meta = fs::symlink_metadata(&path).unwrap();
        bytes.extend(name.bytes());
        bytes.push(0);
        for field in [
            meta.dev(),
            meta.ino(),
            meta.mtime() as u64,
            meta.mtime_nsec() as u64,
            meta.ctime() as u64,
            meta.ctime_nsec() as u64,
            meta.len(),
        ] {
            bytes.extend(field.to_be_bytes());
        }
        bytes.extend(fs::read(path).unwrap());
    }
    assert_eq!(
        report.diagnostic_sha256,
        knx_selected_product_parser::sha256(&bytes)
    );
    let read_history = || {
        PLACEMENT_NAMES[..4]
            .iter()
            .map(|name| fs::read(store.join(name)).unwrap())
            .collect::<Vec<_>>()
    };
    let history = read_history();
    let mut archived = fixture.preserve(&report.diagnostic_sha256).unwrap();
    assert!(archived.archived);
    archived.archived = false;
    assert_eq!(report, archived);
    assert!(!source.try_exists().unwrap());
    let retained = fs::symlink_metadata(&archive).unwrap();
    assert_eq!(
        (original.dev(), original.ino()),
        (retained.dev(), retained.ino())
    );
    assert!(fixture.preserve(&report.diagnostic_sha256).is_err());
    let listener = UnixListener::bind(&source).unwrap();
    assert_ne!(original.ino(), fs::symlink_metadata(&source).unwrap().ino());
    drop(listener);
    assert!(read_history() == history);
    assert_eq!(
        fs::read_dir(store.join("replacement-execution"))
            .unwrap()
            .count(),
        0
    );
    fixture.sample.old.unchanged();
}

#[test]
fn archive_requires_two_private_files_and_the_original_review() {
    use std::fs;
    let fixture = ArchiveFixture::new();
    let home = fixture.sample.folder.path();
    let report = fixture.inspect().unwrap();
    let host = home.join("connection-host.txt");
    let peer = home.join("connection-operator.txt");
    let body = fs::read_to_string(&host).unwrap();
    fs::File::options()
        .write(true)
        .open(&peer)
        .unwrap()
        .set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    fs::remove_file(&peer).unwrap();
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    fs::hard_link(&host, &peer).unwrap();
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    fs::remove_file(&peer).unwrap();
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .mode(0o600)
        .write(true)
        .open(&peer)
        .unwrap();
    std::io::Write::write_all(&mut file, &[1; 257]).unwrap();
    drop(file);
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    let other = body.replace(&"1".repeat(64), &"2".repeat(64));
    fs::write(&peer, &other).unwrap();
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    fs::write(&host, &other).unwrap();
    assert_ne!(
        fixture.inspect().unwrap().diagnostic_sha256,
        report.diagnostic_sha256
    );
    assert_eq!(
        fixture.preserve(&report.diagnostic_sha256),
        Err(PlacementError::Source)
    );
    for path in [host, peer] {
        fs::write(path, body.replace(&report.proposal_sha256, &"9".repeat(64))).unwrap();
    }
    assert_eq!(fixture.inspect(), Err(PlacementError::Source));
    assert_eq!(
        diagnostic_archive::inspect_fixture(
            &fixture.sample.source,
            fixture.store(),
            &"1".repeat(64),
            102
        ),
        Err(PlacementError::Source)
    );
    fixture.retained();
}

#[test]
fn archive_holds_the_original_lock_and_requires_a_fresh_empty_execution_directory() {
    use std::fs;
    let fixture = ArchiveFixture::new();
    let pin = fixture.inspect().unwrap().diagnostic_sha256;
    let hold = crate::enrollment_store::exclusive_store_lock(&fixture.sample.old.parent).unwrap();
    assert_eq!(fixture.preserve(&pin), Err(PlacementError::Predecessor));
    drop(hold);
    assert_eq!(
        fixture.preserve(&"9".repeat(64)),
        Err(PlacementError::Source)
    );
    assert_eq!(
        fixture.attempt(&pin, || Ok(103), || Err(PlacementError::Conflict)),
        Err(PlacementError::Conflict)
    );
    for change in ["acl", "image"] {
        let result = fixture.attempt(
            &pin,
            || Ok(103),
            || {
                assert!(
                    crate::enrollment_store::exclusive_store_lock(&fixture.sample.old.parent)
                        .is_err()
                );
                let mut facts = fixture.facts()?;
                if change == "acl" {
                    facts.acl.clear()
                } else {
                    facts.current[0] ^= 1
                }
                Ok(facts)
            },
        );
        assert_eq!(result, Err(PlacementError::Installation));
    }
    let pending = fixture
        .store()
        .join("replacement-execution/sampling.pending");
    fs::write(&pending, b"retained").unwrap();
    assert_eq!(fixture.preserve(&pin), Err(PlacementError::Predecessor));
    assert_eq!(fs::read(pending).unwrap(), b"retained");
    fixture.retained();
}

#[test]
fn archive_rechecks_the_deadline_record_and_host_before_preserving() {
    use std::fs;
    let fixture = ArchiveFixture::new();
    let pin = fixture.inspect().unwrap().diagnostic_sha256;
    for bad in [102, 150] {
        let mut times = [103, bad].into_iter();
        let result = fixture.attempt(&pin, || Ok(times.next().unwrap()), || fixture.facts());
        assert_eq!(result, Err(PlacementError::Expired));
    }
    assert_eq!(
        diagnostic_archive::inspect_fixture(
            &fixture.sample.source,
            fixture.store(),
            &fixture.files,
            150
        ),
        Err(PlacementError::Expired)
    );
    let path = fixture.sample.folder.path().join("connection-operator.txt");
    let result = fixture.attempt(
        &pin,
        || Ok(103),
        || {
            let original = path.with_extension("original");
            fs::rename(&path, &original).unwrap();
            fs::copy(&original, &path).unwrap();
            fixture.facts()
        },
    );
    assert_eq!(result, Err(PlacementError::Source));
    assert_eq!(fixture.preserve(&pin), Err(PlacementError::Source));
    let pin = fixture.inspect().unwrap().diagnostic_sha256;
    let host = fixture.store().join("replacement-host.json");
    let result = fixture.attempt(
        &pin,
        || Ok(103),
        || {
            fs::write(&host, b"{}").unwrap();
            fixture.facts()
        },
    );
    assert_eq!(result, Err(PlacementError::Predecessor));
    fixture.retained();
}

#[test]
fn archive_lost_confirmation_after_the_rename_is_never_a_clean_refusal() {
    let fixture = ArchiveFixture::new();
    let pin = fixture.inspect().unwrap().diagnostic_sha256;
    let archive = fixture.store().join("replacement-diagnostic.sock");
    let attempt = fixture.attempt(
        &pin,
        || Ok(103),
        || {
            if archive.try_exists().unwrap() {
                Err(PlacementError::Conflict)
            } else {
                fixture.facts()
            }
        },
    );
    assert_eq!(attempt, Err(PlacementError::Uncertain));
    assert!(archive.try_exists().unwrap());
    assert!(
        !fixture
            .store()
            .join("replacement.sock")
            .try_exists()
            .unwrap()
    );
    fixture.sample.old.unchanged();
}

#[test]
fn archive_reconstructs_the_stopped_plan_during_placement_and_preservation() {
    let plan = replacement_control_plan(3, true);
    let mut input: serde_json::Value = unique_json(&device_material()).unwrap();
    input["plan_sha256"] = plan.digest().into();
    let fixture = ArchiveFixture::with_material(serde_json::to_vec(&input).unwrap());
    let html = std::fs::read_to_string(
        fixture
            .sample
            .folder
            .path()
            .join("replacement-preview.html"),
    )
    .unwrap();
    assert!(html.contains("15 read object=0 pid=14 index=1 count=1 expect=01"));
    assert!(html.contains("16 write object=0 pid=14 index=1 count=1 data=05 expect=05"));
    let report = fixture.inspect().unwrap();
    let historical = ArchiveFixture::new();
    assert_ne!(
        historical.inspect().unwrap().proposal_sha256,
        report.proposal_sha256
    );
    assert!(
        fixture
            .preserve(&historical.inspect().unwrap().diagnostic_sha256)
            .is_err()
    );
    fixture.retained();
    let archived = fixture.preserve(&report.diagnostic_sha256).unwrap();
    assert!(archived.archived);
    assert_eq!(archived.proposal_sha256, report.proposal_sha256);
    assert!(fixture.preserve(&report.diagnostic_sha256).is_err());
}
