// SPDX-License-Identifier: Apache-2.0
// Unprivileged owner-controlled filesystem fixtures, never an installed store.
use super::*;
use std::{
    fs,
    os::unix::fs::{OpenOptionsExt, PermissionsExt, symlink},
};

struct Fixture {
    directory: tempfile::TempDir,
    parent: File,
    archive: Vec<u8>,
}
impl Fixture {
    fn new() -> Self {
        let directory = tempfile::Builder::new()
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let path = directory.path().join("store");
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o711)).unwrap();
        for name in ["operator.sock", "enrollment.lock", "service-manifest.json"] {
            let file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(path.join(name))
                .unwrap();
            file.write_all_at(b"historical", 0).unwrap();
        }
        Self {
            parent: File::open(&path).unwrap(),
            directory,
            archive: vec![42; 601_604],
        }
    }
    fn path(&self) -> std::path::PathBuf {
        self.directory.path().join("store")
    }
    fn files(&self) -> [&[u8]; 4] {
        [
            &self.archive,
            b"{\"material\":2}",
            b"{\"selection\":2}",
            b"{\"host\":1}",
        ]
    }
    fn history(&self) {
        for name in ["operator.sock", "enrollment.lock", "service-manifest.json"] {
            assert_eq!(fs::read(self.path().join(name)).unwrap(), b"historical");
        }
    }
}

#[test]
fn placement_store_publishes_exact_files_and_empty_execution_last() {
    let f = Fixture::new();
    let mut calls = 0;
    assert_eq!(
        publish(&f.parent, f.files(), || {
            calls += 1;
            true
        }),
        Ok(())
    );
    assert!(calls > 4);
    assert!(!f.path().join(STAGING).exists());
    let execution = open(&f.parent, DESTINATION, true).unwrap();
    assert!(empty(&execution).is_ok());
    assert_eq!(execution.metadata().unwrap().mode() & 0o7777, 0o700);
    for (name, expected) in NAMES.into_iter().zip(f.files()) {
        let path = f.path().join(name);
        assert_eq!(fs::read(&path).unwrap(), expected);
        let metadata = path.metadata().unwrap();
        assert_eq!(metadata.mode() & 0o7777, 0o600);
        assert_eq!(metadata.nlink(), 1);
        assert_eq!(metadata.uid(), geteuid().as_raw());
    }
    assert_eq!(
        publish(&f.parent, f.files(), || true),
        Err(Failure::Refused)
    );
    f.history();
}

#[test]
fn placement_store_preflight_refuses_without_mutation() {
    for name in NAMES.into_iter().chain(FENCES).chain([
        STAGING,
        DESTINATION,
        "bad_size",
        "bad_json",
        "large_json",
        "callback",
        "mode",
        "acl",
        "symlink",
    ]) {
        let f = Fixture::new();
        let oversized = vec![b'x'; 16_385];
        let mut files = f.files();
        match name {
            "bad_size" => files[0] = b"short",
            "bad_json" => files[3] = b"",
            "large_json" => files[1] = &oversized,
            "callback" => {}
            "mode" => fs::set_permissions(f.path(), fs::Permissions::from_mode(0o700)).unwrap(),
            "acl" => exacl::setfacl(
                &[f.path()],
                &[exacl::AclEntry::allow_user(
                    &geteuid().as_raw().to_string(),
                    exacl::Perm::READ,
                    None,
                )],
                Some(exacl::AclOption::SYMLINK_ACL),
            )
            .unwrap(),
            "symlink" => symlink("missing", f.path().join(NAMES[0])).unwrap(),
            _ => fs::write(f.path().join(name), b"retained").unwrap(),
        }
        let before: Vec<_> = fs::read_dir(f.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(
            publish(&f.parent, files, || name != "callback"),
            Err(Failure::Refused),
            "{name}"
        );
        let after: Vec<_> = fs::read_dir(f.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        let mut before = before;
        before.sort();
        let mut after = after;
        after.sort();
        assert_eq!(before, after, "{name}");
        if NAMES.contains(&name) || FENCES.contains(&name) || [STAGING, DESTINATION].contains(&name)
        {
            assert_eq!(fs::read(f.path().join(name)).unwrap(), b"retained");
        }
        f.history();
    }
}

#[test]
fn placement_store_retains_partial_and_uncertain_publication_at_io_boundaries() {
    for point in [
        Point::Staging,
        Point::Create(0),
        Point::Write(0),
        Point::FileSync(0),
        Point::ParentSync(0),
        Point::Write(3),
        Point::FileSync(3),
        Point::ParentSync(3),
        Point::Commit,
        Point::Committed,
        Point::FinalSync,
    ] {
        let f = Fixture::new();
        let expected = if matches!(point, Point::Committed | Point::FinalSync) {
            Failure::Uncertain
        } else {
            Failure::Partial
        };
        assert_eq!(
            publish_with(&f.parent, f.files(), || true, |current| current != point),
            Err(expected),
            "{point:?}"
        );
        assert!(
            f.path()
                .join(if matches!(point, Point::Committed | Point::FinalSync) {
                    DESTINATION
                } else {
                    STAGING
                })
                .exists()
        );
        let retained: Vec<_> = NAMES.map(|name| fs::read(f.path().join(name)).ok()).into();
        assert_eq!(
            publish(&f.parent, f.files(), || true),
            Err(Failure::Refused)
        );
        assert_eq!(
            NAMES
                .map(|name| fs::read(f.path().join(name)).ok())
                .as_slice(),
            retained.as_slice()
        );
        f.history();
    }
}

#[test]
fn placement_store_rechecks_callbacks_and_never_replaces_a_destination() {
    for committed in [false, true] {
        let f = Fixture::new();
        let trigger = if committed {
            Point::Committed
        } else {
            Point::Commit
        };
        let mut stop = false;
        assert_eq!(
            publish_with(
                &f.parent,
                f.files(),
                || true,
                |point| {
                    if point == trigger {
                        stop = true;
                        if !committed {
                            fs::create_dir(f.path().join(DESTINATION)).unwrap();
                        } else {
                            fs::write(f.path().join(DESTINATION).join("retained"), b"unexpected")
                                .unwrap();
                        }
                    }
                    true
                }
            ),
            Err(if committed {
                Failure::Uncertain
            } else {
                Failure::Partial
            })
        );
        assert!(stop);
        assert!(f.path().join(DESTINATION).is_dir());
        if !committed {
            assert!(f.path().join(STAGING).is_dir());
        }
        f.history();
    }
    let f = Fixture::new();
    let mut calls = 0;
    let result = publish(&f.parent, f.files(), || {
        calls += 1;
        calls < 4
    });
    assert_eq!(result, Err(Failure::Partial));
    assert!(f.path().join(STAGING).is_dir());
    assert!(!f.path().join(DESTINATION).exists());
}

#[test]
fn placement_store_rejects_owned_file_staging_and_parent_substitutions() {
    for case in [
        "bytes",
        "inode",
        "mode",
        "hardlink",
        "staging",
        "parent_mode",
        "fence",
        "file_acl",
    ] {
        let f = Fixture::new();
        let result = publish_with(
            &f.parent,
            f.files(),
            || true,
            |point| {
                if point == Point::Commit {
                    let path = f.path().join(NAMES[1]);
                    match case {
                        "bytes" => {
                            let mut bytes = fs::read(&path).unwrap();
                            bytes[0] ^= 1;
                            fs::write(&path, bytes).unwrap();
                        }
                        "inode" => {
                            fs::rename(&path, f.path().join("retained-material")).unwrap();
                            fs::copy(f.path().join("retained-material"), &path).unwrap();
                        }
                        "mode" => {
                            fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap()
                        }
                        "hardlink" => {
                            fs::hard_link(&path, f.path().join("retained-material")).unwrap()
                        }
                        "staging" => {
                            fs::rename(f.path().join(STAGING), f.path().join("retained-staging"))
                                .unwrap();
                            fs::create_dir(f.path().join(STAGING)).unwrap();
                            fs::set_permissions(
                                f.path().join(STAGING),
                                fs::Permissions::from_mode(0o700),
                            )
                            .unwrap();
                        }
                        "parent_mode" => {
                            fs::set_permissions(f.path(), fs::Permissions::from_mode(0o700))
                                .unwrap()
                        }
                        "fence" => {
                            fs::write(f.path().join("activation.pending"), b"retained").unwrap()
                        }
                        "file_acl" => exacl::setfacl(
                            &[&path],
                            &[exacl::AclEntry::allow_user(
                                &geteuid().as_raw().to_string(),
                                exacl::Perm::READ,
                                None,
                            )],
                            Some(exacl::AclOption::SYMLINK_ACL),
                        )
                        .unwrap(),
                        _ => unreachable!(),
                    }
                }
                true
            },
        );
        assert_eq!(result, Err(Failure::Partial), "{case}");
        assert!(!f.path().join(DESTINATION).exists());
        assert!(f.path().join(STAGING).is_dir());
        f.history();
    }
}
