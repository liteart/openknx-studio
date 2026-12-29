// SPDX-License-Identifier: Apache-2.0
// Disposable same-account Unix sockets only. No installed endpoint or process.
use super::*;
use std::os::unix::{
    fs::{PermissionsExt, symlink},
    net::UnixListener,
};

struct Fixture {
    root: tempfile::TempDir,
    parent: File,
    listener: Option<UnixListener>,
    property: UnixListener,
    acl: String,
    expected: Stamp,
}
impl Fixture {
    fn new(live: bool) -> Self {
        let root = tempfile::Builder::new()
            .prefix("t199-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let directory = root.path().join("store");
        fs::create_dir(&directory).unwrap();
        // New sockets inherit their parent group on macOS. Model the
        // installed store with the test account's effective group.
        nix::unistd::chown(&directory, None, Some(getegid())).unwrap();
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o711)).unwrap();
        let property = UnixListener::bind(directory.join("operator.sock")).unwrap();
        property.set_nonblocking(true).unwrap();
        let listener = UnixListener::bind(directory.join(SOURCE)).unwrap();
        let source = directory.join(SOURCE);
        fs::set_permissions(&source, fs::Permissions::from_mode(0o600)).unwrap();
        exacl::setfacl(
            &[&source],
            &[AclEntry::allow_user(
                &geteuid().as_raw().to_string(),
                Perm::WRITE,
                None,
            )],
            Some(AclOption::SYMLINK_ACL),
        )
        .unwrap();
        let acl = getfacl(&source, Some(AclOption::NATIVE_ID | AclOption::SYMLINK_ACL)).unwrap()[0]
            .name
            .clone();
        let expected = identify(&directory, geteuid().as_raw(), getegid().as_raw()).unwrap();
        let listener = if live {
            Some(listener)
        } else {
            drop(listener);
            None
        };
        Self {
            parent: File::open(&directory).unwrap(),
            root,
            listener,
            property,
            acl,
            expected,
        }
    }
    fn directory(&self) -> std::path::PathBuf {
        self.root.path().join("store")
    }
    fn run(&self) -> Result<(), Failure> {
        preserve(
            &self.parent,
            &self.directory(),
            &self.acl,
            self.expected,
            || true,
        )
    }
    fn untouched_property(&self) {
        assert_eq!(
            self.property.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        let named = fs::symlink_metadata(self.directory().join("operator.sock")).unwrap();
        assert!(named.file_type().is_socket());
    }
}

#[test]
fn archive_socket_preserves_closed_identity_and_allows_fresh_bind() {
    let f = Fixture::new(false);
    let property = fs::symlink_metadata(f.directory().join("operator.sock")).unwrap();
    assert_eq!(f.run(), Ok(()));
    assert!(!f.directory().join(SOURCE).exists());
    let saved = socket_stamp(&f.parent, &f.directory(), ARCHIVE, &f.acl).unwrap();
    assert_eq!((saved.dev, saved.ino), (f.expected.dev, f.expected.ino));
    let fresh = UnixListener::bind(f.directory().join(SOURCE)).unwrap();
    fs::set_permissions(
        f.directory().join(SOURCE),
        fs::Permissions::from_mode(0o600),
    )
    .unwrap();
    let next = identify(&f.directory(), geteuid().as_raw(), getegid().as_raw()).unwrap();
    assert_ne!((next.dev, next.ino), (saved.dev, saved.ino));
    assert_eq!(f.run(), Err(Failure::Refused));
    assert_eq!(
        socket_stamp(&f.parent, &f.directory(), ARCHIVE, &f.acl).unwrap(),
        saved
    );
    let after = fs::symlink_metadata(f.directory().join("operator.sock")).unwrap();
    assert_eq!((property.dev(), property.ino()), (after.dev(), after.ino()));
    drop(fresh);
    f.untouched_property();
}

#[test]
fn archive_socket_refuses_live_listener_without_sending_request_bytes() {
    use std::io::Read;
    let f = Fixture::new(true);
    assert_eq!(f.run(), Err(Failure::Refused));
    let listener = f.listener.as_ref().unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut connection = listener.accept().unwrap().0;
    connection.set_nonblocking(true).unwrap();
    assert_eq!(connection.read(&mut [0]).unwrap(), 0);
    assert!(f.directory().join(SOURCE).exists());
    assert!(!f.directory().join(ARCHIVE).exists());
    f.untouched_property();
}

#[test]
fn archive_socket_refuses_metadata_acl_conflicts_and_untrusted_parent() {
    for case in [
        "mode",
        "acl",
        "wrong_acl",
        "ctime",
        "inode",
        "symlink",
        "archive",
        "activation",
        "staging",
        "parent",
        "callback",
    ] {
        let f = Fixture::new(false);
        let source = f.directory().join(SOURCE);
        match case {
            "mode" => fs::set_permissions(&source, fs::Permissions::from_mode(0o640)).unwrap(),
            "acl" => exacl::setfacl(&[&source], &[], Some(AclOption::SYMLINK_ACL)).unwrap(),
            "ctime" => {
                fs::set_permissions(&source, fs::Permissions::from_mode(0o640)).unwrap();
                fs::set_permissions(&source, fs::Permissions::from_mode(0o600)).unwrap();
            }
            "inode" | "symlink" => {
                fs::rename(&source, f.directory().join("retained.sock")).unwrap();
                if case == "symlink" {
                    symlink("retained.sock", &source).unwrap();
                } else {
                    drop(UnixListener::bind(&source).unwrap());
                    fs::set_permissions(&source, fs::Permissions::from_mode(0o600)).unwrap();
                }
            }
            "archive" => fs::write(f.directory().join(ARCHIVE), b"retained").unwrap(),
            "activation" => fs::write(f.directory().join(FENCES[0]), b"retained").unwrap(),
            "staging" => fs::create_dir(f.directory().join(FENCES[1])).unwrap(),
            "parent" => {
                fs::set_permissions(f.directory(), fs::Permissions::from_mode(0o700)).unwrap()
            }
            _ => {}
        }
        assert!(identify(&f.directory(), geteuid().as_raw() + 1, getegid().as_raw()).is_err());
        assert!(identify(&f.directory(), geteuid().as_raw(), getegid().as_raw() + 1).is_err());
        let acl = if case == "wrong_acl" {
            "invalid-native-principal"
        } else {
            &f.acl
        };
        assert_eq!(
            preserve(&f.parent, &f.directory(), acl, f.expected, || case
                != "callback"),
            Err(Failure::Refused),
            "{case}"
        );
        assert!(fs::symlink_metadata(&source).is_ok());
        if case == "archive" {
            assert_eq!(fs::read(f.directory().join(ARCHIVE)).unwrap(), b"retained");
        } else {
            assert!(!f.directory().join(ARCHIVE).exists());
        }
        f.untouched_property();
    }
}

#[test]
fn archive_socket_preserves_uncertainty_at_commit_and_sync_boundaries() {
    for point in [Point::Probed, Point::Rename, Point::Renamed, Point::Sync] {
        let f = Fixture::new(false);
        assert_eq!(
            preserve_with(
                &f.parent,
                &f.directory(),
                &f.acl,
                f.expected,
                || true,
                |current| current != point
            ),
            Err(if matches!(point, Point::Renamed | Point::Sync) {
                Failure::Uncertain
            } else {
                Failure::Refused
            })
        );
        let committed = matches!(point, Point::Renamed | Point::Sync);
        assert_eq!(f.directory().join(ARCHIVE).exists(), committed);
        assert_eq!(f.directory().join(SOURCE).exists(), !committed);
        if committed {
            assert_eq!(f.run(), Err(Failure::Refused));
        } else {
            assert_eq!(
                identify(&f.directory(), geteuid().as_raw(), getegid().as_raw()),
                Ok(f.expected)
            );
        }
        f.untouched_property();
    }
}

#[test]
fn archive_socket_detects_drift_and_never_clobbers_retained_names() {
    for case in ["drift", "clobber", "after_acl", "directory"] {
        let f = Fixture::new(false);
        let result = preserve_with(
            &f.parent,
            &f.directory(),
            &f.acl,
            f.expected,
            || true,
            |point| {
                match (case, point) {
                    ("drift", Point::Probed) => fs::set_permissions(
                        f.directory().join(SOURCE),
                        fs::Permissions::from_mode(0o640),
                    )
                    .unwrap(),
                    ("clobber", Point::Rename) => {
                        fs::write(f.directory().join(ARCHIVE), b"retained").unwrap()
                    }
                    ("after_acl", Point::Renamed) => exacl::setfacl(
                        &[f.directory().join(ARCHIVE)],
                        &[],
                        Some(AclOption::SYMLINK_ACL),
                    )
                    .unwrap(),
                    ("directory", Point::Sync) => {
                        fs::rename(f.directory(), f.root.path().join("retained-store")).unwrap();
                        fs::create_dir(f.directory()).unwrap();
                        fs::set_permissions(f.directory(), fs::Permissions::from_mode(0o711))
                            .unwrap();
                    }
                    _ => {}
                }
                true
            },
        );
        assert_eq!(
            result,
            Err(if matches!(case, "after_acl" | "directory") {
                Failure::Uncertain
            } else {
                Failure::Refused
            }),
            "{case}"
        );
        if case == "clobber" {
            assert_eq!(fs::read(f.directory().join(ARCHIVE)).unwrap(), b"retained");
        }
        if case == "directory" {
            assert!(f.root.path().join("retained-store").join(ARCHIVE).exists());
        } else {
            f.untouched_property();
        }
    }
}
