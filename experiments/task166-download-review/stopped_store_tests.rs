// SPDX-License-Identifier: Apache-2.0
// Synthetic files and local sockets in disposable current-account stores.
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

const RECORDS: [&[u8]; 2] = [
    b"synthetic spent assertion\n",
    b"synthetic refusal record\n",
];

struct Fixture {
    root: tempfile::TempDir,
    parent: File,
    archive: Vec<u8>,
    acl: String,
    execution: Original,
    archives: [Original; 2],
    sockets: [Original; 2],
    listeners: Vec<UnixListener>,
}

impl Fixture {
    fn write(path: &Path, bytes: &[u8]) {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)
            .unwrap();
        file.write_all(bytes).unwrap();
    }

    fn new(live: Option<usize>) -> Self {
        let root = tempfile::Builder::new()
            .prefix("t218-")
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
        for name in [JOURNAL, EXECUTION, ARCHIVE, CHECKED_ARCHIVE] {
            fs::create_dir(path.join(name)).unwrap();
            fs::set_permissions(path.join(name), fs::Permissions::from_mode(0o700)).unwrap();
        }
        Self::write(&path.join(JOURNAL).join("receipt"), b"restored");
        for (name, bytes) in STOPPED_FILES.into_iter().zip(RECORDS) {
            Self::write(&path.join(EXECUTION).join(name), bytes);
        }
        for name in [ARCHIVE, CHECKED_ARCHIVE] {
            Self::write(&path.join(name).join("earlier-evidence"), b"retained");
            // Earlier contents must stay unopened, including this broken link.
            symlink("absent", path.join(name).join("unopened")).unwrap();
        }
        let original = |name: &str| {
            stamp(&File::open(path.join(name)).unwrap(), true)
                .unwrap()
                .original
        };
        let execution = original(EXECUTION);
        let archives = [original(ARCHIVE), original(CHECKED_ARCHIVE)];
        let mut listeners = vec![];
        let sockets = [SOCKET, CHECKED_SOCKET].map(|name| {
            let listener = UnixListener::bind(path.join(name)).unwrap();
            fs::set_permissions(path.join(name), fs::Permissions::from_mode(0o600)).unwrap();
            exacl::setfacl(
                &[&path.join(name)],
                &[AclEntry::allow_user(
                    &geteuid().to_string(),
                    Perm::WRITE,
                    None,
                )],
                Some(AclOption::SYMLINK_ACL),
            )
            .unwrap();
            listeners.push(listener);
            let acl = exacl::getfacl(
                &path.join(name),
                Some(AclOption::NATIVE_ID | AclOption::SYMLINK_ACL),
            )
            .unwrap()[0]
                .name
                .clone();
            let found = socket::socket_stamp(&parent, &path, name, &acl).unwrap();
            Original {
                dev: found.dev,
                ino: found.ino,
                changed: found.changed,
            }
        });
        let acl = exacl::getfacl(
            &path.join(SOCKET),
            Some(AclOption::NATIVE_ID | AclOption::SYMLINK_ACL),
        )
        .unwrap()[0]
            .name
            .clone();
        listeners = listeners
            .into_iter()
            .enumerate()
            .filter_map(|(index, listener)| (live == Some(index)).then_some(listener))
            .collect();
        Self {
            root,
            parent,
            archive,
            acl,
            execution,
            archives,
            sockets,
            listeners,
        }
    }

    fn path(&self) -> PathBuf {
        self.root.path().join("s")
    }
    fn files(&self) -> [&[u8]; 4] {
        [&self.archive, b"material", b"selection", b"host"]
    }
    fn attempt<'a>(&'a self, path: &'a Path) -> Attempt<'a> {
        Attempt {
            parent: &self.parent,
            directory: path,
            acl: &self.acl,
            execution: self.execution,
            socket: self.sockets[0],
            files: self.files(),
        }
    }
    fn mode(&self) -> Preservation<'static> {
        Preservation::Stopped {
            archives: self.archives,
            diagnostic: self.sockets[1],
            files: RECORDS,
        }
    }
    fn run(&self) -> Result<(), Failure> {
        self.attempt(&self.path()).preserve_stopped(
            self.archives,
            self.sockets[1],
            RECORDS,
            || true,
            || true,
            || true,
        )
    }
    fn untouched(&self) {
        for (index, name) in [ARCHIVE, CHECKED_ARCHIVE].into_iter().enumerate() {
            assert_eq!(
                stamp(&File::open(self.path().join(name)).unwrap(), true)
                    .unwrap()
                    .original,
                self.archives[index]
            );
            assert_eq!(
                fs::read(self.path().join(name).join("earlier-evidence")).unwrap(),
                b"retained"
            );
            assert_eq!(
                fs::read_link(self.path().join(name).join("unopened")).unwrap(),
                Path::new("absent")
            );
        }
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

    fn interrupted_archives(&self) -> [Original; 3] {
        let saved = self.path().join(STOPPED_ARCHIVE);
        fs::create_dir(&saved).unwrap();
        fs::set_permissions(&saved, fs::Permissions::from_mode(0o700)).unwrap();
        Self::write(&saved.join("earlier-evidence"), b"retained");
        symlink("absent", saved.join("unopened")).unwrap();
        let original = stamp(&File::open(saved).unwrap(), true).unwrap().original;
        [self.archives[0], self.archives[1], original]
    }

    fn run_interrupted(&self, archives: [Original; 3]) -> Result<(), Failure> {
        self.attempt(&self.path()).preserve_interrupted(
            archives,
            self.sockets[1],
            RECORDS,
            || true,
            || true,
            || true,
        )
    }

    fn interrupted_untouched(&self, archives: [Original; 3]) {
        self.untouched();
        let saved = self.path().join(STOPPED_ARCHIVE);
        assert_eq!(
            stamp(&File::open(&saved).unwrap(), true).unwrap().original,
            archives[2]
        );
        assert_eq!(
            fs::read(saved.join("earlier-evidence")).unwrap(),
            b"retained"
        );
        assert_eq!(
            fs::read_link(saved.join("unopened")).unwrap(),
            Path::new("absent")
        );
    }
}

#[test]
fn stopped_store_preserves_two_records_four_files_and_both_socket_identities() {
    let f = Fixture::new(None);
    let file_ids = FILES.map(|name| {
        let m = fs::metadata(f.path().join(name)).unwrap();
        (m.dev(), m.ino())
    });
    let record_ids = STOPPED_FILES.map(|name| {
        let m = fs::metadata(f.path().join(EXECUTION).join(name)).unwrap();
        (m.dev(), m.ino(), m.ctime(), m.ctime_nsec())
    });
    assert_eq!(f.run(), Ok(()));
    let saved = f.path().join(STOPPED_ARCHIVE);
    let directory = File::open(&saved).unwrap();
    let found = stamp(&directory, true).unwrap().original;
    assert_eq!((found.dev, found.ino), (f.execution.dev, f.execution.ino));
    listing(
        &directory,
        &[
            FILES[0],
            FILES[1],
            FILES[2],
            FILES[3],
            STOPPED_FILES[0],
            STOPPED_FILES[1],
            SOCKET,
            CHECKED_SOCKET,
        ],
    )
    .unwrap();
    for (index, name) in FILES.into_iter().enumerate() {
        let m = fs::metadata(saved.join(name)).unwrap();
        assert_eq!((m.dev(), m.ino()), file_ids[index]);
        assert_eq!(fs::read(saved.join(name)).unwrap(), f.files()[index]);
        assert!(!f.path().join(name).exists());
    }
    for (index, name) in STOPPED_FILES.into_iter().enumerate() {
        let m = fs::metadata(saved.join(name)).unwrap();
        assert_eq!(
            (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
            record_ids[index]
        );
        assert_eq!(fs::read(saved.join(name)).unwrap(), RECORDS[index]);
    }
    for (index, name) in [SOCKET, CHECKED_SOCKET].into_iter().enumerate() {
        let found = socket::socket_stamp(&directory, &saved, name, &f.acl).unwrap();
        assert_eq!(
            (found.dev, found.ino),
            (f.sockets[index].dev, f.sockets[index].ino)
        );
        assert!(!f.path().join(name).exists());
    }
    assert!(!f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    assert_eq!(f.run(), Err(Failure::Conflict));
    f.untouched();
}

#[test]
fn stopped_store_keeps_old_preservation_modes_strict() {
    let f = Fixture::new(None);
    assert_eq!(
        f.attempt(&f.path()).preserve(|| true),
        Err(Failure::Conflict)
    );
    assert_eq!(
        f.attempt(&f.path())
            .preserve_checked(f.archives[0], || true, || true, || true),
        Err(Failure::Conflict)
    );
    assert!(f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    f.untouched();
}

#[test]
fn stopped_store_refuses_either_live_socket_without_request_bytes() {
    for index in 0..2 {
        let f = Fixture::new(Some(index));
        assert_eq!(f.run(), Err(Failure::Conflict));
        let listener = &f.listeners[0];
        listener.set_nonblocking(true).unwrap();
        let mut accepted = listener.accept().unwrap().0;
        accepted.set_nonblocking(true).unwrap();
        assert_eq!(accepted.read(&mut [0]).unwrap(), 0);
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(!f.path().join(STAGING).exists());
        f.untouched();
    }
}

#[test]
fn stopped_store_initial_veto_precedes_both_probes_and_confirm_pins_descriptors() {
    let f = Fixture::new(Some(0));
    assert_eq!(
        f.attempt(&f.path()).preserve_stopped(
            f.archives,
            f.sockets[1],
            RECORDS,
            || false,
            || true,
            || true
        ),
        Err(Failure::Conflict)
    );
    f.listeners[0].set_nonblocking(true).unwrap();
    assert_eq!(
        f.listeners[0].accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    for mutate in [false, true] {
        let f = Fixture::new(None);
        assert_eq!(
            f.attempt(&f.path()).preserve_stopped(
                f.archives,
                f.sockets[1],
                RECORDS,
                || true,
                || true,
                || {
                    if mutate {
                        fs::write(
                            f.path().join(STOPPED_ARCHIVE).join(STOPPED_FILES[0]),
                            b"changed",
                        )
                        .unwrap();
                    }
                    mutate
                }
            ),
            Err(Failure::Uncertain)
        );
        assert!(f.path().join(STOPPED_ARCHIVE).is_dir());
        f.untouched();
    }
}

#[test]
fn stopped_store_requires_exact_bounded_record_bytes_and_safe_leaves() {
    for index in 0..2 {
        for case in [
            "missing", "bytes", "length", "symlink", "hardlink", "mode", "acl", "empty", "oversize",
        ] {
            let f = Fixture::new(None);
            let path = f.path().join(EXECUTION).join(STOPPED_FILES[index]);
            let outside = f.root.path().join("retained");
            let mut records = RECORDS;
            let oversized = vec![
                0;
                if index == 0 {
                    crate::macos_config::MAX_CONFIGURATION_BYTES + 1
                } else {
                    64 * 1024 + 1
                }
            ];
            match case {
                "missing" => fs::rename(&path, outside).unwrap(),
                "bytes" => fs::write(&path, vec![b'x'; RECORDS[index].len()]).unwrap(),
                "length" => fs::write(
                    &path,
                    b"extra trailing bytes beyond the exact record contents",
                )
                .unwrap(),
                "symlink" => {
                    fs::rename(&path, &outside).unwrap();
                    symlink(&outside, &path).unwrap();
                }
                "hardlink" => fs::hard_link(&path, outside).unwrap(),
                "mode" => fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap(),
                "acl" => exacl::setfacl(
                    &[&path],
                    &[AclEntry::allow_user(
                        &geteuid().to_string(),
                        Perm::READ,
                        None,
                    )],
                    None,
                )
                .unwrap(),
                "empty" => records[index] = b"",
                "oversize" => records[index] = &oversized,
                _ => unreachable!(),
            }
            assert_eq!(
                f.attempt(&f.path()).preserve_stopped(
                    f.archives,
                    f.sockets[1],
                    records,
                    || true,
                    || true,
                    || true
                ),
                Err(Failure::Conflict),
                "{index}/{case}"
            );
            assert!(!f.path().join(STAGING).exists());
            f.untouched();
        }
    }
}

#[test]
fn stopped_store_refuses_wrong_archive_socket_and_execution_pins_and_inventory() {
    for case in [
        "failed",
        "checked",
        "diagnostic",
        "primary",
        "execution",
        "extra-root",
        "extra-record",
        "staging",
        "archive",
        "missing-primary",
        "missing-diagnostic",
    ] {
        let mut f = Fixture::new(None);
        match case {
            "failed" => f.archives[0].ino += 1,
            "checked" => f.archives[1].changed.1 += 1,
            "diagnostic" => f.sockets[1].ino += 1,
            "primary" => f.sockets[0].changed.1 += 1,
            "execution" => f.execution.ino += 1,
            "extra-root" => Fixture::write(&f.path().join(".unexpected"), b"retained"),
            "extra-record" => {
                Fixture::write(&f.path().join(EXECUTION).join(".unexpected"), b"retained")
            }
            "staging" => fs::create_dir(f.path().join(STAGING)).unwrap(),
            "archive" => fs::create_dir(f.path().join(STOPPED_ARCHIVE)).unwrap(),
            "missing-primary" => {
                fs::rename(f.path().join(SOCKET), f.root.path().join("retained")).unwrap()
            }
            "missing-diagnostic" => fs::rename(
                f.path().join(CHECKED_SOCKET),
                f.root.path().join("retained"),
            )
            .unwrap(),
            _ => unreachable!(),
        }
        assert_eq!(f.run(), Err(Failure::Conflict), "{case}");
        assert!(f.path().join(EXECUTION).is_dir());
        assert!(!f.path().join(STOPPED_ARCHIVE).exists() || case == "archive");
    }
}

#[test]
fn stopped_store_retains_every_artifact_at_all_move_and_sync_failures() {
    let mut points = vec![Point::Probed];
    for step in 0..=7 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let f = Fixture::new(None);
        let result = f.attempt(&f.path()).preserve_mode(
            f.mode(),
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
        let retained = [EXECUTION, STAGING, STOPPED_ARCHIVE]
            .map(|name| f.path().join(name))
            .into_iter()
            .filter(|p| p.exists())
            .collect::<Vec<_>>();
        assert_eq!(retained.len(), 1, "{point:?}");
        for (name, expected) in STOPPED_FILES.into_iter().zip(RECORDS) {
            assert_eq!(
                fs::read(retained[0].join(name)).unwrap(),
                expected,
                "{point:?}/{name}"
            );
        }
        for (index, name) in FILES.into_iter().enumerate() {
            let paths = [f.path().join(name), retained[0].join(name)];
            let found = paths.iter().filter(|p| p.exists()).collect::<Vec<_>>();
            assert_eq!(found.len(), 1, "{point:?}/{name}");
            assert_eq!(fs::read(found[0]).unwrap(), f.files()[index]);
        }
        for name in [SOCKET, CHECKED_SOCKET] {
            assert_eq!(
                [f.path().join(name), retained[0].join(name)]
                    .iter()
                    .filter(|p| p.exists())
                    .count(),
                1,
                "{point:?}/{name}"
            );
        }
        if mutated {
            assert_eq!(f.run(), Err(Failure::Conflict));
        }
        f.untouched();
    }
}

#[test]
fn stopped_store_detects_mutations_and_retains_destination_conflicts() {
    for case in [
        "assertion",
        "journal",
        "failed",
        "checked",
        "property",
        "prior",
        "history",
        "socket-acl",
        "record-substitution",
        "publish",
    ] {
        let f = Fixture::new(None);
        let result = f.attempt(&f.path()).preserve_mode(
            f.mode(),
            || true,
            || true,
            || true,
            |point| {
                match (case, point) {
                    ("assertion", Point::Synced(1, 0)) => {
                        fs::write(f.path().join(STAGING).join(STOPPED_FILES[0]), b"changed")
                            .unwrap()
                    }
                    ("journal", Point::Moved(6)) => {
                        fs::write(f.path().join(STAGING).join(STOPPED_FILES[1]), b"changed")
                            .unwrap()
                    }
                    ("failed", Point::Move(2)) | ("checked", Point::Move(2)) => {
                        let name = if case == "failed" {
                            ARCHIVE
                        } else {
                            CHECKED_ARCHIVE
                        };
                        Fixture::write(&f.path().join(name).join("changed"), b"retain");
                    }
                    ("property", Point::Sync(3, 1)) => {
                        UnixListener::bind(f.path().join("operator.sock")).unwrap();
                    }
                    ("prior", Point::Move(3)) => {
                        fs::write(f.path().join(PRIOR[0]), b"changed").unwrap()
                    }
                    ("history", Point::Move(3)) => {
                        Fixture::write(&f.path().join(JOURNAL).join("changed"), b"retain")
                    }
                    ("socket-acl", Point::Synced(6, 1)) => exacl::setfacl(
                        &[&f.path().join(STAGING).join(CHECKED_SOCKET)],
                        &[],
                        Some(AclOption::SYMLINK_ACL),
                    )
                    .unwrap(),
                    ("record-substitution", Point::Move(4)) => {
                        let original = f.path().join(STAGING).join(STOPPED_FILES[0]);
                        fs::rename(&original, f.root.path().join("retained")).unwrap();
                        Fixture::write(&original, RECORDS[0]);
                    }
                    ("publish", Point::Move(7)) => {
                        fs::create_dir(f.path().join(STOPPED_ARCHIVE)).unwrap();
                        Fixture::write(&f.path().join(STOPPED_ARCHIVE).join("keep"), b"retain");
                    }
                    _ => {}
                }
                true
            },
        );
        assert_eq!(result, Err(Failure::Uncertain), "{case}");
        assert!(f.path().join(STAGING).is_dir(), "{case}");
        if case == "publish" {
            assert_eq!(
                fs::read(f.path().join(STOPPED_ARCHIVE).join("keep")).unwrap(),
                b"retain"
            );
        }
    }
}

#[test]
fn stopped_store_qualifies_longer_diagnostic_paths_before_any_probe() {
    let f = Fixture::new(Some(0));
    let long = (1..=104)
        .map(|length| f.root.path().join("x".repeat(length)))
        .find(|path| {
            socket2::SockAddr::unix(path.join(STAGING).join(SOCKET)).is_ok()
                && socket2::SockAddr::unix(path.join(STAGING).join(CHECKED_SOCKET)).is_err()
        })
        .unwrap();
    fs::rename(f.path(), &long).unwrap();
    assert!(socket2::SockAddr::unix(long.join(STAGING).join(SOCKET)).is_ok());
    assert!(socket2::SockAddr::unix(long.join(STAGING).join(CHECKED_SOCKET)).is_err());
    assert_eq!(
        f.attempt(&long).preserve_stopped(
            f.archives,
            f.sockets[1],
            RECORDS,
            || true,
            || true,
            || true
        ),
        Err(Failure::Conflict)
    );
    f.listeners[0].set_nonblocking(true).unwrap();
    assert_eq!(
        f.listeners[0].accept().unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert!(long.join(EXECUTION).is_dir());
    assert!(!long.join(STAGING).exists());
}

#[test]
fn interrupted_store_preserves_all_eight_entries_and_keeps_stopped_mode_strict() {
    let f = Fixture::new(None);
    let archives = f.interrupted_archives();
    assert_eq!(f.run(), Err(Failure::Conflict));
    let names = [
        FILES[0],
        FILES[1],
        FILES[2],
        FILES[3],
        STOPPED_FILES[0],
        STOPPED_FILES[1],
        SOCKET,
        CHECKED_SOCKET,
    ];
    let originals = names.map(|name| {
        let parent = if STOPPED_FILES.contains(&name) {
            f.path().join(EXECUTION)
        } else {
            f.path()
        };
        let m = fs::symlink_metadata(parent.join(name)).unwrap();
        (m.dev(), m.ino())
    });
    assert_eq!(f.run_interrupted(archives), Ok(()));
    let saved = f.path().join(INTERRUPTED_ARCHIVE);
    let directory = File::open(&saved).unwrap();
    listing(&directory, &names).unwrap();
    let found = stamp(&directory, true).unwrap().original;
    assert_eq!((found.dev, found.ino), (f.execution.dev, f.execution.ino));
    for (name, original) in names.into_iter().zip(originals) {
        let m = fs::symlink_metadata(saved.join(name)).unwrap();
        assert_eq!((m.dev(), m.ino()), original, "{name}");
        assert!(!f.path().join(name).exists());
    }
    for (name, expected) in FILES
        .into_iter()
        .zip(f.files())
        .chain(STOPPED_FILES.into_iter().zip(RECORDS))
    {
        assert_eq!(fs::read(saved.join(name)).unwrap(), expected, "{name}");
    }
    for name in [SOCKET, CHECKED_SOCKET] {
        socket::socket_stamp(&directory, &saved, name, &f.acl).unwrap();
    }
    assert!(!f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    assert_eq!(f.run_interrupted(archives), Err(Failure::Conflict));
    f.interrupted_untouched(archives);
}

#[test]
fn interrupted_store_requires_each_original_archive_and_exclusive_destination() {
    for name in [ARCHIVE, CHECKED_ARCHIVE, STOPPED_ARCHIVE] {
        for case in ["missing", "changed", "substituted", "wrong-pin"] {
            let f = Fixture::new(None);
            let mut archives = f.interrupted_archives();
            let index = [ARCHIVE, CHECKED_ARCHIVE, STOPPED_ARCHIVE]
                .iter()
                .position(|n| *n == name)
                .unwrap();
            match case {
                "missing" => {
                    fs::rename(f.path().join(name), f.root.path().join("retained")).unwrap()
                }
                "changed" => Fixture::write(&f.path().join(name).join("changed"), b"retained"),
                "substituted" => {
                    fs::rename(f.path().join(name), f.root.path().join("retained")).unwrap();
                    fs::create_dir(f.path().join(name)).unwrap();
                    fs::set_permissions(f.path().join(name), fs::Permissions::from_mode(0o700))
                        .unwrap();
                }
                "wrong-pin" => archives[index].ino += 1,
                _ => unreachable!(),
            }
            assert_eq!(
                f.run_interrupted(archives),
                Err(Failure::Conflict),
                "{name}/{case}"
            );
            assert!(f.path().join(EXECUTION).is_dir());
            assert!(!f.path().join(STAGING).exists());
            assert!(!f.path().join(INTERRUPTED_ARCHIVE).exists());
            for file in FILES {
                assert!(f.path().join(file).is_file());
            }
        }
    }
    let f = Fixture::new(None);
    let archives = f.interrupted_archives();
    fs::create_dir(f.path().join(INTERRUPTED_ARCHIVE)).unwrap();
    Fixture::write(
        &f.path().join(INTERRUPTED_ARCHIVE).join("keep"),
        b"retained",
    );
    assert_eq!(f.run_interrupted(archives), Err(Failure::Conflict));
    assert_eq!(
        fs::read(f.path().join(INTERRUPTED_ARCHIVE).join("keep")).unwrap(),
        b"retained"
    );
    assert!(f.path().join(EXECUTION).is_dir());
    assert!(!f.path().join(STAGING).exists());
    f.interrupted_untouched(archives);
}

#[test]
fn interrupted_store_pins_all_three_archives_through_final_confirmation() {
    for name in [ARCHIVE, CHECKED_ARCHIVE, STOPPED_ARCHIVE] {
        for point in [
            Point::Probed,
            Point::Move(0),
            Point::Synced(0, 0),
            Point::Move(4),
            Point::Move(7),
            Point::Synced(7, 1),
        ] {
            let f = Fixture::new(None);
            let archives = f.interrupted_archives();
            let result = f.attempt(&f.path()).preserve_mode(
                Preservation::Interrupted {
                    archives,
                    diagnostic: f.sockets[1],
                    files: RECORDS,
                },
                || true,
                || true,
                || true,
                |current| {
                    if current == point {
                        Fixture::write(&f.path().join(name).join("changed"), b"retained");
                    }
                    true
                },
            );
            assert_eq!(
                result,
                Err(if matches!(point, Point::Probed | Point::Move(0)) {
                    Failure::Conflict
                } else {
                    Failure::Uncertain
                }),
                "{name}/{point:?}"
            );
            assert_eq!(
                fs::read(f.path().join(name).join("changed")).unwrap(),
                b"retained"
            );
            assert_eq!(f.run_interrupted(archives), Err(Failure::Conflict));
        }
        let f = Fixture::new(None);
        let archives = f.interrupted_archives();
        assert_eq!(
            f.attempt(&f.path()).preserve_interrupted(
                archives,
                f.sockets[1],
                RECORDS,
                || true,
                || true,
                || {
                    Fixture::write(&f.path().join(name).join("changed"), b"retained");
                    true
                },
            ),
            Err(Failure::Uncertain),
            "{name}/confirm"
        );
        assert!(f.path().join(INTERRUPTED_ARCHIVE).is_dir());
    }
}

#[test]
fn interrupted_store_retains_a_destination_created_before_publication() {
    let f = Fixture::new(None);
    let archives = f.interrupted_archives();
    let result = f.attempt(&f.path()).preserve_mode(
        Preservation::Interrupted {
            archives,
            diagnostic: f.sockets[1],
            files: RECORDS,
        },
        || true,
        || true,
        || true,
        |point| {
            if point == Point::Move(7) {
                fs::create_dir(f.path().join(INTERRUPTED_ARCHIVE)).unwrap();
                Fixture::write(
                    &f.path().join(INTERRUPTED_ARCHIVE).join("keep"),
                    b"retained",
                );
            }
            true
        },
    );
    assert_eq!(result, Err(Failure::Uncertain));
    assert!(f.path().join(STAGING).is_dir());
    assert_eq!(
        fs::read(f.path().join(INTERRUPTED_ARCHIVE).join("keep")).unwrap(),
        b"retained"
    );
    for (name, expected) in FILES
        .into_iter()
        .zip(f.files())
        .chain(STOPPED_FILES.into_iter().zip(RECORDS))
    {
        assert_eq!(
            fs::read(f.path().join(STAGING).join(name)).unwrap(),
            expected
        );
    }
    assert_eq!(f.run_interrupted(archives), Err(Failure::Conflict));
    f.interrupted_untouched(archives);
}

#[test]
fn interrupted_store_retains_every_artifact_at_all_move_and_sync_interruptions() {
    let mut points = vec![Point::Probed];
    for step in 0..=7 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let f = Fixture::new(None);
        let archives = f.interrupted_archives();
        let result = f.attempt(&f.path()).preserve_mode(
            Preservation::Interrupted {
                archives,
                diagnostic: f.sockets[1],
                files: RECORDS,
            },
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
        let retained = [EXECUTION, STAGING, INTERRUPTED_ARCHIVE]
            .map(|name| f.path().join(name))
            .into_iter()
            .filter(|p| p.exists())
            .collect::<Vec<_>>();
        assert_eq!(retained.len(), 1, "{point:?}");
        for (name, expected) in STOPPED_FILES.into_iter().zip(RECORDS) {
            assert_eq!(
                fs::read(retained[0].join(name)).unwrap(),
                expected,
                "{point:?}/{name}"
            );
        }
        for (index, name) in FILES.into_iter().enumerate() {
            let paths = [f.path().join(name), retained[0].join(name)];
            let found = paths.iter().filter(|p| p.exists()).collect::<Vec<_>>();
            assert_eq!(found.len(), 1, "{point:?}/{name}");
            assert_eq!(fs::read(found[0]).unwrap(), f.files()[index]);
        }
        for name in [SOCKET, CHECKED_SOCKET] {
            assert_eq!(
                [f.path().join(name), retained[0].join(name)]
                    .iter()
                    .filter(|p| p.exists())
                    .count(),
                1,
                "{point:?}/{name}"
            );
        }
        if mutated {
            assert_eq!(f.run_interrupted(archives), Err(Failure::Conflict));
        }
        f.interrupted_untouched(archives);
    }
}

impl Fixture {
    fn refused_control_archives(&self) -> [Original; 4] {
        let earlier = self.interrupted_archives();
        let saved = self.path().join(INTERRUPTED_ARCHIVE);
        fs::create_dir(&saved).unwrap();
        fs::set_permissions(&saved, fs::Permissions::from_mode(0o700)).unwrap();
        Self::write(&saved.join("earlier-evidence"), b"retained");
        symlink("absent", saved.join("unopened")).unwrap();
        let original = stamp(&File::open(saved).unwrap(), true).unwrap().original;
        [earlier[0], earlier[1], earlier[2], original]
    }
    fn run_refused_control(&self, archives: [Original; 4]) -> Result<(), Failure> {
        self.attempt(&self.path()).preserve_refused_control(
            archives,
            self.sockets[1],
            RECORDS,
            || true,
            || true,
            || true,
        )
    }
    fn refused_control_untouched(&self, archives: [Original; 4]) {
        self.interrupted_untouched([archives[0], archives[1], archives[2]]);
        let saved = self.path().join(INTERRUPTED_ARCHIVE);
        assert_eq!(
            stamp(&File::open(&saved).unwrap(), true).unwrap().original,
            archives[3]
        );
        assert_eq!(
            fs::read(saved.join("earlier-evidence")).unwrap(),
            b"retained"
        );
        assert_eq!(
            fs::read_link(saved.join("unopened")).unwrap(),
            Path::new("absent")
        );
    }
}
#[test]
fn refused_control_store_preserves_all_eight_entries_and_keeps_stopped_mode_strict() {
    let f = Fixture::new(None);
    let archives = f.refused_control_archives();
    assert_eq!(f.run(), Err(Failure::Conflict));
    let names = [
        FILES[0],
        FILES[1],
        FILES[2],
        FILES[3],
        STOPPED_FILES[0],
        STOPPED_FILES[1],
        SOCKET,
        CHECKED_SOCKET,
    ];
    let originals = names.map(|name| {
        let parent = if STOPPED_FILES.contains(&name) {
            f.path().join(EXECUTION)
        } else {
            f.path()
        };
        let m = fs::symlink_metadata(parent.join(name)).unwrap();
        (m.dev(), m.ino())
    });
    assert_eq!(f.run_refused_control(archives), Ok(()));
    let saved = f.path().join(REFUSED_CONTROL_ARCHIVE);
    let directory = File::open(&saved).unwrap();
    listing(&directory, &names).unwrap();
    let found = stamp(&directory, true).unwrap().original;
    assert_eq!((found.dev, found.ino), (f.execution.dev, f.execution.ino));
    for (name, original) in names.into_iter().zip(originals) {
        let m = fs::symlink_metadata(saved.join(name)).unwrap();
        assert_eq!((m.dev(), m.ino()), original, "{name}");
        assert!(!f.path().join(name).exists());
    }
    for (name, expected) in FILES
        .into_iter()
        .zip(f.files())
        .chain(STOPPED_FILES.into_iter().zip(RECORDS))
    {
        assert_eq!(fs::read(saved.join(name)).unwrap(), expected, "{name}");
    }
    for name in [SOCKET, CHECKED_SOCKET] {
        socket::socket_stamp(&directory, &saved, name, &f.acl).unwrap();
    }
    assert!(!f.path().join(EXECUTION).exists());
    assert!(!f.path().join(STAGING).exists());
    assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
    f.refused_control_untouched(archives);
}

#[test]
fn refused_control_store_requires_each_original_archive_and_exclusive_destination() {
    for name in [
        ARCHIVE,
        CHECKED_ARCHIVE,
        STOPPED_ARCHIVE,
        INTERRUPTED_ARCHIVE,
    ] {
        for case in ["missing", "changed", "substituted", "wrong-pin"] {
            let f = Fixture::new(None);
            let mut archives = f.refused_control_archives();
            let index = [
                ARCHIVE,
                CHECKED_ARCHIVE,
                STOPPED_ARCHIVE,
                INTERRUPTED_ARCHIVE,
            ]
            .iter()
            .position(|n| *n == name)
            .unwrap();
            match case {
                "missing" => {
                    fs::rename(f.path().join(name), f.root.path().join("retained")).unwrap()
                }
                "changed" => Fixture::write(&f.path().join(name).join("changed"), b"retained"),
                "substituted" => {
                    fs::rename(f.path().join(name), f.root.path().join("retained")).unwrap();
                    fs::create_dir(f.path().join(name)).unwrap();
                    fs::set_permissions(f.path().join(name), fs::Permissions::from_mode(0o700))
                        .unwrap();
                }
                "wrong-pin" => archives[index].ino += 1,
                _ => unreachable!(),
            }
            assert_eq!(
                f.run_refused_control(archives),
                Err(Failure::Conflict),
                "{name}/{case}"
            );
            assert!(f.path().join(EXECUTION).is_dir());
            assert!(!f.path().join(STAGING).exists());
            assert!(!f.path().join(REFUSED_CONTROL_ARCHIVE).exists());
            for file in FILES {
                assert!(f.path().join(file).is_file());
            }
        }
    }
    let f = Fixture::new(None);
    let archives = f.refused_control_archives();
    fs::create_dir(f.path().join(REFUSED_CONTROL_ARCHIVE)).unwrap();
    Fixture::write(
        &f.path().join(REFUSED_CONTROL_ARCHIVE).join("keep"),
        b"retained",
    );
    assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
    assert_eq!(
        fs::read(f.path().join(REFUSED_CONTROL_ARCHIVE).join("keep")).unwrap(),
        b"retained"
    );
    assert!(f.path().join(EXECUTION).is_dir());
    assert!(!f.path().join(STAGING).exists());
    f.refused_control_untouched(archives);
}

#[test]
fn refused_control_store_pins_all_four_archives_through_final_confirmation() {
    for name in [
        ARCHIVE,
        CHECKED_ARCHIVE,
        STOPPED_ARCHIVE,
        INTERRUPTED_ARCHIVE,
    ] {
        for point in [
            Point::Probed,
            Point::Move(0),
            Point::Synced(0, 0),
            Point::Move(4),
            Point::Move(7),
            Point::Synced(7, 1),
        ] {
            let f = Fixture::new(None);
            let archives = f.refused_control_archives();
            let result = f.attempt(&f.path()).preserve_mode(
                Preservation::RefusedControl {
                    archives,
                    diagnostic: f.sockets[1],
                    files: RECORDS,
                },
                || true,
                || true,
                || true,
                |current| {
                    if current == point {
                        Fixture::write(&f.path().join(name).join("changed"), b"retained");
                    }
                    true
                },
            );
            assert_eq!(
                result,
                Err(if matches!(point, Point::Probed | Point::Move(0)) {
                    Failure::Conflict
                } else {
                    Failure::Uncertain
                }),
                "{name}/{point:?}"
            );
            assert_eq!(
                fs::read(f.path().join(name).join("changed")).unwrap(),
                b"retained"
            );
            assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
        }
        let f = Fixture::new(None);
        let archives = f.refused_control_archives();
        assert_eq!(
            f.attempt(&f.path()).preserve_refused_control(
                archives,
                f.sockets[1],
                RECORDS,
                || true,
                || true,
                || {
                    Fixture::write(&f.path().join(name).join("changed"), b"retained");
                    true
                },
            ),
            Err(Failure::Uncertain),
            "{name}/confirm"
        );
        assert!(f.path().join(REFUSED_CONTROL_ARCHIVE).is_dir());
    }
}

#[test]
fn refused_control_store_retains_a_destination_created_before_publication() {
    let f = Fixture::new(None);
    let archives = f.refused_control_archives();
    let result = f.attempt(&f.path()).preserve_mode(
        Preservation::RefusedControl {
            archives,
            diagnostic: f.sockets[1],
            files: RECORDS,
        },
        || true,
        || true,
        || true,
        |point| {
            if point == Point::Move(7) {
                fs::create_dir(f.path().join(REFUSED_CONTROL_ARCHIVE)).unwrap();
                Fixture::write(
                    &f.path().join(REFUSED_CONTROL_ARCHIVE).join("keep"),
                    b"retained",
                );
            }
            true
        },
    );
    assert_eq!(result, Err(Failure::Uncertain));
    assert!(f.path().join(STAGING).is_dir());
    assert_eq!(
        fs::read(f.path().join(REFUSED_CONTROL_ARCHIVE).join("keep")).unwrap(),
        b"retained"
    );
    for (name, expected) in FILES
        .into_iter()
        .zip(f.files())
        .chain(STOPPED_FILES.into_iter().zip(RECORDS))
    {
        assert_eq!(
            fs::read(f.path().join(STAGING).join(name)).unwrap(),
            expected
        );
    }
    assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
    f.refused_control_untouched(archives);
}

#[test]
fn refused_control_store_retains_every_artifact_at_all_move_and_sync_interruptions() {
    let mut points = vec![Point::Probed];
    for step in 0..=7 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let f = Fixture::new(None);
        let archives = f.refused_control_archives();
        let result = f.attempt(&f.path()).preserve_mode(
            Preservation::RefusedControl {
                archives,
                diagnostic: f.sockets[1],
                files: RECORDS,
            },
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
        let retained = [EXECUTION, STAGING, REFUSED_CONTROL_ARCHIVE]
            .map(|name| f.path().join(name))
            .into_iter()
            .filter(|p| p.exists())
            .collect::<Vec<_>>();
        assert_eq!(retained.len(), 1, "{point:?}");
        for (name, expected) in STOPPED_FILES.into_iter().zip(RECORDS) {
            assert_eq!(
                fs::read(retained[0].join(name)).unwrap(),
                expected,
                "{point:?}/{name}"
            );
        }
        for (index, name) in FILES.into_iter().enumerate() {
            let paths = [f.path().join(name), retained[0].join(name)];
            let found = paths.iter().filter(|p| p.exists()).collect::<Vec<_>>();
            assert_eq!(found.len(), 1, "{point:?}/{name}");
            assert_eq!(fs::read(found[0]).unwrap(), f.files()[index]);
        }
        for name in [SOCKET, CHECKED_SOCKET] {
            assert_eq!(
                [f.path().join(name), retained[0].join(name)]
                    .iter()
                    .filter(|p| p.exists())
                    .count(),
                1,
                "{point:?}/{name}"
            );
        }
        if mutated {
            assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
        }
        f.refused_control_untouched(archives);
    }
}

#[test]
fn refused_control_store_refuses_busy_endpoints_without_sending_bytes() {
    for index in 0..2 {
        let f = Fixture::new(Some(index));
        let archives = f.refused_control_archives();
        assert_eq!(f.run_refused_control(archives), Err(Failure::Conflict));
        let listener = &f.listeners[0];
        listener.set_nonblocking(true).unwrap();
        let mut accepted = listener.accept().unwrap().0;
        accepted.set_nonblocking(true).unwrap();
        assert_eq!(accepted.read(&mut [0]).unwrap(), 0);
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert!(!f.path().join(STAGING).exists());
        f.refused_control_untouched(archives);
    }
}
#[test]
fn refused_control_store_keeps_earlier_modes_strict() {
    let f = Fixture::new(None);
    let archives = f.refused_control_archives();
    assert_eq!(f.run(), Err(Failure::Conflict));
    assert_eq!(
        f.run_interrupted([archives[0], archives[1], archives[2]]),
        Err(Failure::Conflict)
    );
    assert!(!f.path().join(STAGING).exists());
    f.refused_control_untouched(archives);
}

#[path = "restart_store_tests.rs"]
mod restart_tests;
