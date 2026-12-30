// SPDX-License-Identifier: Apache-2.0
// Disposable current-account directories, synthetic files and native sockets.
use super::*;
use exacl::{AclEntry, AclOption, Perm};
use std::{
    fs,
    io::{Read, Write},
    os::unix::{
        fs::{OpenOptionsExt, PermissionsExt, symlink},
        net::UnixListener,
    },
    path::PathBuf,
};

struct Fixture {
    root: tempfile::TempDir,
    parent: File,
    archive: Vec<u8>,
    acl: String,
    execution: Original,
    socket: Original,
    listener: Option<UnixListener>,
}

impl Fixture {
    fn new(live: bool) -> Self {
        Self::with_socket(live, SOCKET)
    }

    fn checked(live: bool) -> (Self, Original) {
        let fixture = Self::with_socket(live, CHECKED_SOCKET);
        let archive = fixture.path().join(ARCHIVE);
        fs::create_dir(&archive).unwrap();
        fs::set_permissions(&archive, fs::Permissions::from_mode(0o700)).unwrap();
        Self::write(&archive.join("earlier-evidence"), b"retained failure");
        // The store must not inspect entries inside the earlier archive.
        symlink("absent", archive.join("unopened")).unwrap();
        let original = stamp(&File::open(archive).unwrap(), true).unwrap().original;
        (fixture, original)
    }

    fn with_socket(live: bool, socket_name: &str) -> Self {
        let root = tempfile::Builder::new()
            .prefix("t210-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let path = root.path().join("s");
        fs::create_dir(&path).unwrap();
        nix::unistd::chown(&path, None, Some(getegid())).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o711)).unwrap();
        let parent = File::open(&path).unwrap();
        let archive = vec![42; 601_604];
        for name in PRIOR {
            Self::write(
                &path.join(name),
                if name == "enrollment.lock" {
                    b""
                } else {
                    b"prior"
                },
            );
        }
        for (name, bytes) in
            FILES
                .into_iter()
                .zip([archive.as_slice(), b"material", b"selection", b"host"])
        {
            Self::write(&path.join(name), bytes);
        }
        fs::create_dir(path.join(JOURNAL)).unwrap();
        fs::set_permissions(path.join(JOURNAL), fs::Permissions::from_mode(0o700)).unwrap();
        Self::write(&path.join(JOURNAL).join("receipt"), b"restored");
        fs::create_dir(path.join(EXECUTION)).unwrap();
        fs::set_permissions(path.join(EXECUTION), fs::Permissions::from_mode(0o700)).unwrap();
        let execution = stamp(&File::open(path.join(EXECUTION)).unwrap(), true)
            .unwrap()
            .original;
        let listener = UnixListener::bind(path.join(socket_name)).unwrap();
        {
            let socket = path.join(socket_name);
            fs::set_permissions(&socket, fs::Permissions::from_mode(0o600)).unwrap();
            exacl::setfacl(
                &[&socket],
                &[AclEntry::allow_user(
                    &geteuid().to_string(),
                    Perm::WRITE,
                    None,
                )],
                Some(AclOption::SYMLINK_ACL),
            )
            .unwrap();
        }
        let acl = exacl::getfacl(
            &path.join(socket_name),
            Some(AclOption::NATIVE_ID | AclOption::SYMLINK_ACL),
        )
        .unwrap()[0]
            .name
            .clone();
        let found = socket::socket_stamp(&parent, &path, socket_name, &acl).unwrap();
        let socket = Original {
            dev: found.dev,
            ino: found.ino,
            changed: found.changed,
        };
        let listener = if live {
            Some(listener)
        } else {
            drop(listener);
            None
        };
        Self {
            root,
            parent,
            archive,
            acl,
            execution,
            socket,
            listener,
        }
    }

    fn write(path: &Path, bytes: &[u8]) {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .unwrap();
        file.write_all(bytes).unwrap();
    }

    fn path(&self) -> PathBuf {
        self.root.path().join("s")
    }
    fn files(&self) -> [&[u8]; 4] {
        [&self.archive, b"material", b"selection", b"host"]
    }
    fn attempt<'a>(&'a self, directory: &'a Path) -> Attempt<'a> {
        Attempt {
            parent: &self.parent,
            directory,
            acl: &self.acl,
            execution: self.execution,
            socket: self.socket,
            files: self.files(),
        }
    }
    fn run(&self) -> Result<(), Failure> {
        self.attempt(&self.path()).preserve(|| true)
    }
    fn untouched(&self) {
        assert_eq!(
            fs::read(self.path().join(JOURNAL).join("receipt")).unwrap(),
            b"restored"
        );
        for name in PRIOR {
            assert_eq!(
                fs::read(self.path().join(name)).unwrap(),
                if name == "enrollment.lock" {
                    b"".as_slice()
                } else {
                    b"prior"
                }
            );
        }
    }
}

#[test]
fn failed_store_preserves_exact_inodes_bytes_empty_directory_and_socket_acl() {
    let f = Fixture::new(false);
    let identities = FILES.map(|name| {
        let m = fs::metadata(f.path().join(name)).unwrap();
        (m.dev(), m.ino())
    });
    assert_eq!(f.run(), Ok(()));
    let saved = f.path().join(ARCHIVE);
    let directory = File::open(&saved).unwrap();
    let found = stamp(&directory, true).unwrap().original;
    assert_eq!((found.dev, found.ino), (f.execution.dev, f.execution.ino));
    for (index, name) in FILES.into_iter().enumerate() {
        let m = fs::metadata(saved.join(name)).unwrap();
        assert_eq!((m.dev(), m.ino()), identities[index]);
        assert_eq!(fs::read(saved.join(name)).unwrap(), f.files()[index]);
        assert!(!f.path().join(name).exists());
    }
    let socket = socket::socket_stamp(&directory, &saved, SOCKET, &f.acl).unwrap();
    assert_eq!((socket.dev, socket.ino), (f.socket.dev, f.socket.ino));
    assert!(!f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    assert!(!f.path().join(SOCKET).exists());
    assert_eq!(f.run(), Err(Failure::Conflict));
    f.untouched();
}

#[test]
fn failed_store_refuses_live_listener_and_sends_no_request_bytes() {
    let f = Fixture::new(true);
    assert_eq!(f.run(), Err(Failure::Conflict));
    let listener = f.listener.as_ref().unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut accepted = listener.accept().unwrap().0;
    accepted.set_nonblocking(true).unwrap();
    assert_eq!(accepted.read(&mut [0]).unwrap(), 0);
    assert!(f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    f.untouched();
}

#[test]
fn failed_store_refuses_unknown_hidden_nonempty_and_conflicting_names() {
    for case in [
        "unknown",
        "hidden",
        "nonempty",
        "staging",
        "archive",
        "activation",
        "many",
    ] {
        let f = Fixture::new(false);
        match case {
            "unknown" => Fixture::write(&f.path().join("unknown"), b"retained"),
            "hidden" => Fixture::write(&f.path().join(".hidden"), b"retained"),
            "nonempty" => Fixture::write(&f.path().join(EXECUTION).join(".hidden"), b"retained"),
            "staging" => fs::create_dir(f.path().join(STAGING)).unwrap(),
            "archive" => fs::create_dir(f.path().join(ARCHIVE)).unwrap(),
            "activation" => Fixture::write(&f.path().join("activation.pending"), b"retained"),
            _ => {
                for index in 0..20 {
                    Fixture::write(&f.path().join(format!("extra-{index}")), b"retained");
                }
            }
        }
        assert_eq!(f.run(), Err(Failure::Conflict), "{case}");
        assert!(f.path().join(EXECUTION).exists());
        f.untouched();
    }
}

#[test]
fn failed_store_refuses_changed_identity_bytes_aliases_and_permissions() {
    for case in [
        "execution",
        "socket",
        "leaf",
        "symlink",
        "link",
        "mode",
        "acl",
        "parent",
        "lock",
        "callback",
    ] {
        let f = Fixture::new(false);
        let leaf = f.path().join(FILES[1]);
        match case {
            "execution" => {
                fs::set_permissions(f.path().join(EXECUTION), fs::Permissions::from_mode(0o750))
                    .unwrap();
                fs::set_permissions(f.path().join(EXECUTION), fs::Permissions::from_mode(0o700))
                    .unwrap();
            }
            "socket" => {
                fs::set_permissions(f.path().join(SOCKET), fs::Permissions::from_mode(0o640))
                    .unwrap();
                fs::set_permissions(f.path().join(SOCKET), fs::Permissions::from_mode(0o600))
                    .unwrap();
            }
            "leaf" => fs::write(&leaf, b"changed!").unwrap(),
            "symlink" => {
                fs::remove_file(&leaf).unwrap();
                symlink(FILES[2], &leaf).unwrap();
            }
            "link" => {
                fs::remove_file(&leaf).unwrap();
                fs::hard_link(f.path().join(FILES[2]), &leaf).unwrap();
            }
            "mode" => fs::set_permissions(&leaf, fs::Permissions::from_mode(0o640)).unwrap(),
            "acl" => exacl::setfacl(
                &[&leaf],
                &[AclEntry::allow_user(
                    &geteuid().to_string(),
                    Perm::READ,
                    None,
                )],
                None,
            )
            .unwrap(),
            "parent" => fs::set_permissions(f.path(), fs::Permissions::from_mode(0o700)).unwrap(),
            "lock" => fs::write(f.path().join("enrollment.lock"), b"not empty").unwrap(),
            _ => {}
        }
        assert_eq!(
            f.attempt(&f.path()).preserve(|| case != "callback"),
            Err(Failure::Conflict),
            "{case}"
        );
        assert!(f.path().join(EXECUTION).exists());
    }
}

#[test]
fn failed_store_retains_every_partial_state_at_move_and_sync_failures() {
    let mut points = vec![Point::Probed];
    for step in 0..=6 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let f = Fixture::new(false);
        let result = f
            .attempt(&f.path())
            .preserve_with(|| true, |current| current != point);
        let mutated = !matches!(point, Point::Probed | Point::Move(0));
        assert_eq!(
            result,
            Err(if mutated {
                Failure::Uncertain
            } else {
                Failure::Conflict
            }),
            "{point:?}"
        );
        assert_eq!(f.path().join(EXECUTION).exists(), !mutated);
        if mutated {
            assert!(f.path().join(STAGING).exists() || f.path().join(ARCHIVE).exists());
            assert_eq!(f.run(), Err(Failure::Conflict));
        }
        for (index, name) in FILES.into_iter().enumerate() {
            let paths = [
                f.path().join(name),
                f.path().join(STAGING).join(name),
                f.path().join(ARCHIVE).join(name),
            ];
            let retained: Vec<_> = paths.iter().filter(|path| path.exists()).collect();
            assert_eq!(retained.len(), 1, "{point:?}/{name}");
            assert_eq!(fs::read(retained[0]).unwrap(), f.files()[index]);
        }
        f.untouched();
    }
}

#[test]
fn failed_store_detects_substitutions_and_never_clobbers_names() {
    for case in [
        "before",
        "inside",
        "property",
        "journal",
        "directory",
        "publish",
    ] {
        let f = Fixture::new(false);
        let result = f.attempt(&f.path()).preserve_with(
            || true,
            |point| {
                match (case, point) {
                    ("before", Point::Move(0)) => {
                        Fixture::write(&f.path().join(".unexpected"), b"retained")
                    }
                    ("inside", Point::Moved(1)) => {
                        Fixture::write(&f.path().join(STAGING).join(".unexpected"), b"retained")
                    }
                    ("property", Point::Sync(2, 0)) => {
                        UnixListener::bind(f.path().join("operator.sock")).unwrap();
                    }
                    ("journal", Point::Sync(3, 0)) => {
                        let journal = f.path().join(JOURNAL);
                        fs::rename(&journal, f.root.path().join("earlier")).unwrap();
                        fs::create_dir(&journal).unwrap();
                        fs::set_permissions(&journal, fs::Permissions::from_mode(0o700)).unwrap();
                        Fixture::write(&journal.join("receipt"), b"restored");
                    }
                    ("directory", Point::Moved(0)) => {
                        fs::rename(f.path(), f.root.path().join("earlier")).unwrap();
                        fs::create_dir(f.path()).unwrap();
                    }
                    ("publish", Point::Move(6)) => {
                        fs::create_dir(f.path().join(ARCHIVE)).unwrap();
                        Fixture::write(&f.path().join(ARCHIVE).join("retained"), b"existing");
                    }
                    _ => {}
                }
                true
            },
        );
        assert_eq!(
            result,
            Err(if case == "before" {
                Failure::Conflict
            } else {
                Failure::Uncertain
            }),
            "{case}"
        );
        if case == "publish" {
            assert_eq!(
                fs::read(f.path().join(ARCHIVE).join("retained")).unwrap(),
                b"existing"
            );
        }
    }
}

#[test]
fn failed_store_checks_all_future_socket_path_lengths_before_mutation() {
    let f = Fixture::new(false);
    let path = f.path().join("x".repeat(100));
    assert_eq!(f.attempt(&path).preserve(|| true), Err(Failure::Conflict));
    assert!(f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    f.untouched();
}

#[test]
fn failed_store_requires_original_identities_and_bounded_exact_file_pins() {
    let f = Fixture::new(false);
    let path = f.path();
    let mut wrong = f.attempt(&path);
    wrong.execution.ino += 1;
    assert_eq!(wrong.preserve(|| true), Err(Failure::Conflict));
    let mut wrong = f.attempt(&path);
    wrong.socket.ino += 1;
    assert_eq!(wrong.preserve(|| true), Err(Failure::Conflict));
    for bytes in [b"".as_slice(), b"different", &[0; 16_385]] {
        let mut wrong = f.attempt(&path);
        wrong.files[1] = bytes;
        assert_eq!(wrong.preserve(|| true), Err(Failure::Conflict));
    }
    let mut wrong = f.attempt(&path);
    wrong.files[0] = &f.archive[..f.archive.len() - 1];
    assert_eq!(wrong.preserve(|| true), Err(Failure::Conflict));
    assert!(path.join(EXECUTION).exists());
    assert!(!path.join(STAGING).exists());
    f.untouched();
}

#[test]
fn failed_store_refuses_new_property_endpoint_without_connecting() {
    let f = Fixture::new(false);
    let property = UnixListener::bind(f.path().join("operator.sock")).unwrap();
    property.set_nonblocking(true).unwrap();
    assert_eq!(f.run(), Err(Failure::Conflict));
    assert_eq!(
        property.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert!(f.path().join(EXECUTION).is_dir());
    f.untouched();
}

#[test]
fn failed_store_rechecks_prior_file_identity() {
    let f = Fixture::new(false);
    let result = f.attempt(&f.path()).preserve_with(
        || true,
        |point| {
            if point == Point::Move(3) {
                let path = f.path().join(PRIOR[0]);
                fs::remove_file(&path).unwrap();
                Fixture::write(&path, b"prior");
            }
            true
        },
    );
    assert_eq!(result, Err(Failure::Uncertain));
    assert!(f.path().join(STAGING).exists());
}

#[test]
fn checked_store_preserves_exact_set_and_leaves_failed_archive_unopened() {
    let (f, prior_failed) = Fixture::checked(false);
    let earlier = File::open(f.path().join(ARCHIVE)).unwrap();
    let earlier_stamp = stamp(&earlier, true).unwrap();
    let identities = FILES.map(|name| {
        let m = fs::metadata(f.path().join(name)).unwrap();
        (m.dev(), m.ino())
    });
    let mut initial_calls = 0;
    assert_eq!(
        f.attempt(&f.path()).preserve_checked(
            prior_failed,
            || {
                initial_calls += 1;
                true
            },
            || true,
            || true,
        ),
        Ok(())
    );
    assert_eq!(initial_calls, 1);
    let saved = f.path().join(CHECKED_ARCHIVE);
    let directory = File::open(&saved).unwrap();
    let found = stamp(&directory, true).unwrap().original;
    assert_eq!((found.dev, found.ino), (f.execution.dev, f.execution.ino));
    for (index, name) in FILES.into_iter().enumerate() {
        let m = fs::metadata(saved.join(name)).unwrap();
        assert_eq!((m.dev(), m.ino()), identities[index]);
        assert_eq!(m.mode() & 0o7777, 0o600);
        assert_eq!(fs::read(saved.join(name)).unwrap(), f.files()[index]);
        assert!(!f.path().join(name).exists());
    }
    listing(
        &directory,
        &[FILES[0], FILES[1], FILES[2], FILES[3], CHECKED_SOCKET],
    )
    .unwrap();
    let socket = socket::socket_stamp(&directory, &saved, CHECKED_SOCKET, &f.acl).unwrap();
    assert_eq!((socket.dev, socket.ino), (f.socket.dev, f.socket.ino));
    assert!(!f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    assert!(!f.path().join(CHECKED_SOCKET).exists());
    assert!(stamp(&earlier, true).unwrap() == earlier_stamp);
    assert!(stamp(&File::open(f.path().join(ARCHIVE)).unwrap(), true).unwrap() == earlier_stamp);
    assert_eq!(
        fs::read(f.path().join(ARCHIVE).join("earlier-evidence")).unwrap(),
        b"retained failure"
    );
    assert_eq!(
        fs::read_link(f.path().join(ARCHIVE).join("unopened")).unwrap(),
        Path::new("absent")
    );
    assert_eq!(
        f.attempt(&f.path())
            .preserve_checked(prior_failed, || true, || true, || true),
        Err(Failure::Conflict)
    );
    f.untouched();
}

#[test]
fn checked_store_initial_comparison_veto_and_mutations_precede_any_probe() {
    for case in ["veto", "file", "archive"] {
        let (f, prior_failed) = Fixture::checked(true);
        let mut calls = 0;
        assert_eq!(
            f.attempt(&f.path()).preserve_checked(
                prior_failed,
                || {
                    calls += 1;
                    match case {
                        "file" => fs::write(f.path().join(FILES[1]), b"modified").unwrap(),
                        "archive" => {
                            Fixture::write(&f.path().join(ARCHIVE).join("unexpected"), b"retained")
                        }
                        _ => {}
                    }
                    case != "veto"
                },
                || true,
                || true,
            ),
            Err(Failure::Conflict),
            "{case}"
        );
        assert_eq!(calls, 1);
        let listener = f.listener.as_ref().unwrap();
        listener.set_nonblocking(true).unwrap();
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(f.path().join(EXECUTION).is_dir());
        assert!(!f.path().join(STAGING).exists());
        f.untouched();
    }
}

#[test]
fn checked_store_requires_exact_safe_failed_archive_identity_and_change_time() {
    for case in [
        "missing", "inode", "ctime", "mode", "acl", "symlink", "file",
    ] {
        let (f, mut prior_failed) = Fixture::checked(false);
        let archive = f.path().join(ARCHIVE);
        match case {
            "missing" => fs::rename(&archive, f.root.path().join("earlier")).unwrap(),
            "inode" => prior_failed.ino += 1,
            "ctime" => prior_failed.changed.1 += 1,
            "mode" => fs::set_permissions(&archive, fs::Permissions::from_mode(0o750)).unwrap(),
            "acl" => exacl::setfacl(
                &[&archive],
                &[AclEntry::allow_user(
                    &geteuid().to_string(),
                    Perm::READ,
                    None,
                )],
                None,
            )
            .unwrap(),
            "symlink" | "file" => {
                fs::rename(&archive, f.root.path().join("earlier")).unwrap();
                if case == "symlink" {
                    symlink(f.root.path().join("earlier"), &archive).unwrap();
                } else {
                    Fixture::write(&archive, b"retained");
                }
            }
            _ => unreachable!(),
        }
        let mut initial_called = false;
        assert_eq!(
            f.attempt(&f.path()).preserve_checked(
                prior_failed,
                || {
                    initial_called = true;
                    true
                },
                || true,
                || true
            ),
            Err(Failure::Conflict),
            "{case}"
        );
        assert!(!initial_called);
        assert!(f.path().join(EXECUTION).is_dir());
        assert!(!f.path().join(STAGING).exists());
        f.untouched();
    }
}

#[test]
fn checked_store_requires_exact_inventory_and_keeps_failed_mode_distinct() {
    for case in [
        "original", "both", "extra", "staging", "checked", "nonempty", "property", "many",
    ] {
        let (f, prior_failed) = Fixture::checked(false);
        match case {
            "original" => fs::rename(f.path().join(CHECKED_SOCKET), f.path().join(SOCKET)).unwrap(),
            "both" => {
                UnixListener::bind(f.path().join(SOCKET)).unwrap();
            }
            "extra" => Fixture::write(&f.path().join(".unexpected"), b"retained"),
            "staging" => fs::create_dir(f.path().join(STAGING)).unwrap(),
            "checked" => fs::create_dir(f.path().join(CHECKED_ARCHIVE)).unwrap(),
            "nonempty" => Fixture::write(&f.path().join(EXECUTION).join("retained"), b"evidence"),
            "property" => {
                UnixListener::bind(f.path().join("operator.sock")).unwrap();
            }
            "many" => {
                for index in 0..20 {
                    Fixture::write(&f.path().join(format!("extra-{index}")), b"retained");
                }
            }
            _ => unreachable!(),
        }
        assert_eq!(
            f.attempt(&f.path())
                .preserve_checked(prior_failed, || true, || true, || true),
            Err(Failure::Conflict),
            "{case}"
        );
        assert_eq!(f.run(), Err(Failure::Conflict), "{case}");
        assert!(f.path().join(EXECUTION).is_dir());
        f.untouched();
    }
    let f = Fixture::new(false);
    assert_eq!(
        f.attempt(&f.path())
            .preserve_checked(f.execution, || true, || true, || true),
        Err(Failure::Conflict)
    );
}

#[test]
fn checked_store_refuses_live_listener_without_sending_bytes() {
    let (f, prior_failed) = Fixture::checked(true);
    assert_eq!(
        f.attempt(&f.path())
            .preserve_checked(prior_failed, || true, || true, || true),
        Err(Failure::Conflict)
    );
    let listener = f.listener.as_ref().unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut accepted = listener.accept().unwrap().0;
    accepted.set_nonblocking(true).unwrap();
    assert_eq!(accepted.read(&mut [0]).unwrap(), 0);
    assert_eq!(
        listener.accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert!(f.path().join(EXECUTION).is_dir());
    assert!(!f.path().join(STAGING).exists());
    f.untouched();
}

#[test]
fn checked_store_preflights_long_future_paths_and_bounds_file_pins() {
    let (f, prior_failed) = Fixture::checked(false);
    let path = f.path();
    for bytes in [b"".as_slice(), b"different", &[0; 16_385]] {
        let mut wrong = f.attempt(&path);
        wrong.files[1] = bytes;
        assert_eq!(
            wrong.preserve_checked(prior_failed, || true, || true, || true),
            Err(Failure::Conflict)
        );
    }
    let mut wrong = f.attempt(&path);
    wrong.files[0] = &f.archive[..f.archive.len() - 1];
    assert_eq!(
        wrong.preserve_checked(prior_failed, || true, || true, || true),
        Err(Failure::Conflict)
    );
    // The original socket still fits, while the staging socket does not.
    let long = f.root.path().join("x".repeat(35));
    fs::rename(&path, &long).unwrap();
    assert!(socket2::SockAddr::unix(long.join(CHECKED_SOCKET)).is_ok());
    assert!(socket2::SockAddr::unix(long.join(STAGING).join(CHECKED_SOCKET)).is_err());
    assert_eq!(
        f.attempt(&long)
            .preserve_checked(prior_failed, || true, || true, || true),
        Err(Failure::Conflict)
    );
    assert!(long.join(EXECUTION).is_dir());
    assert!(!long.join(STAGING).exists());
}

#[test]
fn checked_store_retains_every_move_and_sync_failure_without_retry() {
    let mut points = vec![Point::Probed];
    for step in 0..=6 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let (f, prior_failed) = Fixture::checked(false);
        let result = f.attempt(&f.path()).preserve_mode(
            Preservation::Checked(prior_failed),
            || true,
            || true,
            || true,
            |current| current != point,
        );
        let mutated = !matches!(point, Point::Probed | Point::Move(0));
        assert_eq!(
            result,
            Err(if mutated {
                Failure::Uncertain
            } else {
                Failure::Conflict
            }),
            "{point:?}"
        );
        assert_eq!(f.path().join(EXECUTION).exists(), !mutated);
        if mutated {
            assert!(f.path().join(STAGING).exists() || f.path().join(CHECKED_ARCHIVE).exists());
            assert_eq!(
                f.attempt(&f.path())
                    .preserve_checked(prior_failed, || true, || true, || true),
                Err(Failure::Conflict)
            );
        }
        for (index, name) in FILES.into_iter().enumerate() {
            let paths = [
                f.path().join(name),
                f.path().join(STAGING).join(name),
                f.path().join(CHECKED_ARCHIVE).join(name),
            ];
            let retained: Vec<_> = paths.iter().filter(|path| path.exists()).collect();
            assert_eq!(retained.len(), 1, "{point:?}/{name}");
            assert_eq!(fs::read(retained[0]).unwrap(), f.files()[index]);
        }
        assert_eq!(
            stamp(&File::open(f.path().join(ARCHIVE)).unwrap(), true)
                .unwrap()
                .original,
            prior_failed
        );
        assert_eq!(
            fs::read(f.path().join(ARCHIVE).join("earlier-evidence")).unwrap(),
            b"retained failure"
        );
        f.untouched();
    }
}

#[test]
fn checked_store_detects_archive_changes_and_preserves_publication_conflicts() {
    for case in [
        "before",
        "contents",
        "replacement",
        "ctime",
        "publish",
        "final",
    ] {
        let (f, prior_failed) = Fixture::checked(false);
        let result = f.attempt(&f.path()).preserve_mode(
            Preservation::Checked(prior_failed),
            || true,
            || true,
            || true,
            |point| {
                match (case, point) {
                    ("before", Point::Move(0)) | ("contents", Point::Synced(2, 0)) => {
                        Fixture::write(&f.path().join(ARCHIVE).join("unexpected"), b"retained");
                    }
                    ("replacement", Point::Move(3)) => {
                        fs::rename(f.path().join(ARCHIVE), f.root.path().join("earlier")).unwrap();
                        fs::create_dir(f.path().join(ARCHIVE)).unwrap();
                        fs::set_permissions(
                            f.path().join(ARCHIVE),
                            fs::Permissions::from_mode(0o700),
                        )
                        .unwrap();
                    }
                    ("ctime", Point::Synced(4, 1)) => {
                        fs::set_permissions(
                            f.path().join(ARCHIVE),
                            fs::Permissions::from_mode(0o750),
                        )
                        .unwrap();
                        fs::set_permissions(
                            f.path().join(ARCHIVE),
                            fs::Permissions::from_mode(0o700),
                        )
                        .unwrap();
                    }
                    ("publish", Point::Move(6)) => {
                        fs::create_dir(f.path().join(CHECKED_ARCHIVE)).unwrap();
                        Fixture::write(
                            &f.path().join(CHECKED_ARCHIVE).join("retained"),
                            b"existing",
                        );
                    }
                    ("final", Point::Synced(6, 1)) => return false,
                    _ => {}
                }
                true
            },
        );
        assert_eq!(
            result,
            Err(if case == "before" {
                Failure::Conflict
            } else {
                Failure::Uncertain
            }),
            "{case}"
        );
        if case == "publish" {
            assert_eq!(
                fs::read(f.path().join(CHECKED_ARCHIVE).join("retained")).unwrap(),
                b"existing"
            );
            assert!(f.path().join(STAGING).is_dir());
        }
        if case == "final" {
            assert!(f.path().join(CHECKED_ARCHIVE).is_dir());
        }
        f.untouched();
    }
}
