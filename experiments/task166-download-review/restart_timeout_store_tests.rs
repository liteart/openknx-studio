// SPDX-License-Identifier: Apache-2.0
// Synthetic disposable stores only; no installed paths or private evidence.
use super::*;
const RESTART_TIMEOUT_ARCHIVE: &str = "replacement-restart-timeout";
impl Fixture {
    fn restart_timeout_archives(&self) -> [Original; 8] {
        let earlier = self.refused_restart_archives();
        let saved = self.path().join(REFUSED_RESTART_ARCHIVE);
        fs::create_dir(&saved).unwrap();
        fs::set_permissions(&saved, fs::Permissions::from_mode(0o700)).unwrap();
        Self::write(&saved.join("earlier-evidence"), b"retained");
        symlink("absent", saved.join("unopened")).unwrap();
        let extra = stamp(&File::open(saved).unwrap(), true).unwrap().original;
        [
            earlier[0], earlier[1], earlier[2], earlier[3], earlier[4], earlier[5], earlier[6],
            extra,
        ]
    }
    fn run_restart_timeout(&self, archives: [Original; 8]) -> Result<(), Failure> {
        self.attempt(&self.path()).preserve_restart_timeout(
            archives,
            self.sockets[1],
            RECORDS,
            || true,
            || true,
            || true,
        )
    }
    fn restart_timeout_untouched(&self, archives: [Original; 8]) {
        self.refused_restart_untouched([
            archives[0],
            archives[1],
            archives[2],
            archives[3],
            archives[4],
            archives[5],
            archives[6],
        ]);
        let saved = self.path().join(REFUSED_RESTART_ARCHIVE);
        assert_eq!(
            stamp(&File::open(&saved).unwrap(), true).unwrap().original,
            archives[7]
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
fn restart_timeout_store_preserves_all_eight_entries_and_keeps_stopped_mode_strict() {
    let f = Fixture::new(None);
    let archives = f.restart_timeout_archives();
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
    assert_eq!(f.run_restart_timeout(archives), Ok(()));
    let saved = f.path().join(RESTART_TIMEOUT_ARCHIVE);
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
    assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
    f.restart_timeout_untouched(archives);
}

#[test]
fn restart_timeout_store_requires_each_original_archive_and_exclusive_destination() {
    for name in [
        ARCHIVE,
        CHECKED_ARCHIVE,
        STOPPED_ARCHIVE,
        INTERRUPTED_ARCHIVE,
        REFUSED_CONTROL_ARCHIVE,
        UNUSED_ARCHIVE,
        RESTART_ARCHIVE,
        REFUSED_RESTART_ARCHIVE,
    ] {
        for case in ["missing", "changed", "substituted", "wrong-pin"] {
            let f = Fixture::new(None);
            let mut archives = f.restart_timeout_archives();
            let index = [
                ARCHIVE,
                CHECKED_ARCHIVE,
                STOPPED_ARCHIVE,
                INTERRUPTED_ARCHIVE,
                REFUSED_CONTROL_ARCHIVE,
                UNUSED_ARCHIVE,
                RESTART_ARCHIVE,
                REFUSED_RESTART_ARCHIVE,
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
                f.run_restart_timeout(archives),
                Err(Failure::Conflict),
                "{name}/{case}"
            );
            assert!(f.path().join(EXECUTION).is_dir());
            assert!(!f.path().join(STAGING).exists());
            assert!(!f.path().join(RESTART_TIMEOUT_ARCHIVE).exists());
            for file in FILES {
                assert!(f.path().join(file).is_file());
            }
        }
    }
    let f = Fixture::new(None);
    let archives = f.restart_timeout_archives();
    fs::create_dir(f.path().join(RESTART_TIMEOUT_ARCHIVE)).unwrap();
    Fixture::write(
        &f.path().join(RESTART_TIMEOUT_ARCHIVE).join("keep"),
        b"retained",
    );
    assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
    assert_eq!(
        fs::read(f.path().join(RESTART_TIMEOUT_ARCHIVE).join("keep")).unwrap(),
        b"retained"
    );
    assert!(f.path().join(EXECUTION).is_dir());
    assert!(!f.path().join(STAGING).exists());
    f.restart_timeout_untouched(archives);
}

#[test]
fn restart_timeout_store_pins_all_eight_archives_through_final_confirmation() {
    for name in [
        ARCHIVE,
        CHECKED_ARCHIVE,
        STOPPED_ARCHIVE,
        INTERRUPTED_ARCHIVE,
        REFUSED_CONTROL_ARCHIVE,
        UNUSED_ARCHIVE,
        RESTART_ARCHIVE,
        REFUSED_RESTART_ARCHIVE,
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
            let archives = f.restart_timeout_archives();
            let result = f.attempt(&f.path()).preserve_mode(
                Preservation::RestartTimeout {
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
            assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
        }
        let f = Fixture::new(None);
        let archives = f.restart_timeout_archives();
        assert_eq!(
            f.attempt(&f.path()).preserve_restart_timeout(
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
        assert!(f.path().join(RESTART_TIMEOUT_ARCHIVE).is_dir());
    }
}

#[test]
fn restart_timeout_store_retains_a_destination_created_before_publication() {
    let f = Fixture::new(None);
    let archives = f.restart_timeout_archives();
    let result = f.attempt(&f.path()).preserve_mode(
        Preservation::RestartTimeout {
            archives,
            diagnostic: f.sockets[1],
            files: RECORDS,
        },
        || true,
        || true,
        || true,
        |point| {
            if point == Point::Move(7) {
                fs::create_dir(f.path().join(RESTART_TIMEOUT_ARCHIVE)).unwrap();
                Fixture::write(
                    &f.path().join(RESTART_TIMEOUT_ARCHIVE).join("keep"),
                    b"retained",
                );
            }
            true
        },
    );
    assert_eq!(result, Err(Failure::Uncertain));
    assert!(f.path().join(STAGING).is_dir());
    assert_eq!(
        fs::read(f.path().join(RESTART_TIMEOUT_ARCHIVE).join("keep")).unwrap(),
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
    assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
    f.restart_timeout_untouched(archives);
}

#[test]
fn restart_timeout_store_retains_every_artifact_at_all_move_and_sync_interruptions() {
    let mut points = vec![Point::Probed];
    for step in 0..=7 {
        points.extend([Point::Move(step), Point::Moved(step)]);
        for directory in 0..2 {
            points.extend([Point::Sync(step, directory), Point::Synced(step, directory)]);
        }
    }
    for point in points {
        let f = Fixture::new(None);
        let archives = f.restart_timeout_archives();
        let result = f.attempt(&f.path()).preserve_mode(
            Preservation::RestartTimeout {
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
        let retained = [EXECUTION, STAGING, RESTART_TIMEOUT_ARCHIVE]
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
            assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
        }
        f.restart_timeout_untouched(archives);
    }
}

#[test]
fn restart_timeout_store_refuses_busy_endpoints_without_sending_bytes() {
    for index in 0..2 {
        let f = Fixture::new(Some(index));
        let archives = f.restart_timeout_archives();
        assert_eq!(f.run_restart_timeout(archives), Err(Failure::Conflict));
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
        f.restart_timeout_untouched(archives);
    }
}
#[test]
fn restart_timeout_store_keeps_earlier_modes_strict() {
    let f = Fixture::new(None);
    let archives = f.restart_timeout_archives();
    assert_eq!(f.run(), Err(Failure::Conflict));
    assert_eq!(
        f.run_interrupted([archives[0], archives[1], archives[2]]),
        Err(Failure::Conflict)
    );
    assert_eq!(
        f.run_refused_control([archives[0], archives[1], archives[2], archives[3]]),
        Err(Failure::Conflict)
    );
    assert_eq!(
        f.attempt(&f.path()).preserve_unused(
            [
                archives[0],
                archives[1],
                archives[2],
                archives[3],
                archives[4]
            ],
            || true,
            || true,
            || true,
        ),
        Err(Failure::Conflict)
    );
    assert_eq!(
        f.run_restart([
            archives[0],
            archives[1],
            archives[2],
            archives[3],
            archives[4],
            archives[5]
        ]),
        Err(Failure::Conflict)
    );
    assert_eq!(
        f.run_refused_restart([
            archives[0],
            archives[1],
            archives[2],
            archives[3],
            archives[4],
            archives[5],
            archives[6]
        ]),
        Err(Failure::Conflict)
    );
    assert!(!f.path().join(STAGING).exists());
    f.restart_timeout_untouched(archives);
}
