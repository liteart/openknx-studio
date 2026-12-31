// SPDX-License-Identifier: Apache-2.0
//! Same-account fixtures only. Signatures and service observations are simulated;
//! renameat_with(EXCHANGE) and filesystem postconditions are exercised directly.
use super::*;
use std::{
    cell::Cell,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
};

const OLD_BYTES: &[u8] = b"Synthetic original reviewed host\n";
const NEW_BYTES: &[u8] = b"Synthetic replacement reviewed host\n";
const OLD_TEST_CODE: &str = "1111111111111111111111111111111111111111";
const NEW_TEST_CODE: &str = "2222222222222222222222222222222222222222";

struct Fixture {
    root: tempfile::TempDir,
    helpers: File,
    store: File,
}

fn write(path: &Path, bytes: &[u8], mode: u32) {
    fs::write(path, bytes).unwrap();
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

impl Fixture {
    fn new() -> Self {
        assert_ne!(
            geteuid().as_raw(),
            0,
            "same-account fixture must not run as root"
        );
        let root = tempfile::tempdir().unwrap();
        let helpers = root.path().join("helpers");
        let store = root.path().join("store");
        fs::create_dir(&helpers).unwrap();
        fs::create_dir(&store).unwrap();
        fs::set_permissions(&store, fs::Permissions::from_mode(0o711)).unwrap();
        write(&helpers.join(CURRENT), OLD_BYTES, 0o755);
        write(&helpers.join(NEXT), NEW_BYTES, 0o755);
        for name in FILES {
            write(
                &store.join(name),
                if name == "enrollment.lock" {
                    b""
                } else {
                    b"Preserved synthetic evidence\n"
                },
                0o600,
            );
        }
        for name in DIRECTORIES {
            fs::create_dir(store.join(name)).unwrap();
            fs::set_permissions(store.join(name), fs::Permissions::from_mode(0o700)).unwrap();
            // Deliberately opaque: the updater must not parse retired contents.
            write(
                &store.join(name).join("unopened-evidence"),
                b"opaque\n",
                0o600,
            );
        }
        Self {
            root,
            helpers: File::open(helpers).unwrap(),
            store: File::open(store).unwrap(),
        }
    }

    fn cx(&self) -> Context<'_> {
        Context {
            helpers: &self.helpers,
            store: &self.store,
            owner: geteuid().as_raw(),
            group: getegid().as_raw(),
        }
    }

    fn helper(&self, name: &str) -> std::path::PathBuf {
        self.root.path().join("helpers").join(name)
    }
    fn data(&self, name: &str) -> std::path::PathBuf {
        self.root.path().join("store").join(name)
    }

    fn pair(&self, activated: bool) {
        assert_eq!(
            fs::read(self.helper(CURRENT)).unwrap(),
            if activated { NEW_BYTES } else { OLD_BYTES }
        );
        assert_eq!(
            fs::read(self.helper(NEXT)).unwrap(),
            if activated { OLD_BYTES } else { NEW_BYTES }
        );
    }

    fn run(&self, action: Action) -> Result<(), Error> {
        exchange(
            &self.cx(),
            action,
            old(),
            new(),
            signature,
            || Ok(()),
            |_| Ok(()),
        )
    }
}

fn old() -> Pins<'static> {
    Pins {
        sha: Sha256::digest(OLD_BYTES).into(),
        code: OLD_TEST_CODE,
    }
}
fn new() -> Pins<'static> {
    Pins {
        sha: Sha256::digest(NEW_BYTES).into(),
        code: NEW_TEST_CODE,
    }
}

fn signature(name: &str, pins: Pins<'_>) -> Result<(), Error> {
    assert!([CURRENT, NEXT].contains(&name));
    if (pins.sha == old().sha && pins.code == OLD_TEST_CODE)
        || (pins.sha == new().sha && pins.code == NEW_TEST_CODE)
    {
        Ok(())
    } else {
        Err(Error::State)
    }
}

#[test]
fn update_host_exchange_and_explicit_restore_preserve_original_inodes_and_store() {
    let fixture = Fixture::new();
    let cx = fixture.cx();
    let history = retired(&cx).unwrap();
    let first = image(&cx, CURRENT, old()).unwrap();
    let second = image(&cx, NEXT, new()).unwrap();
    fixture.run(Action::Activate).unwrap();
    fixture.pair(true);
    assert_eq!(image(&cx, CURRENT, new()).unwrap().ino, second.ino);
    assert_eq!(image(&cx, NEXT, old()).unwrap().ino, first.ino);
    assert_eq!(fixture.run(Action::Activate), Err(Error::State));
    fixture.run(Action::Restore).unwrap();
    fixture.pair(false);
    assert_eq!(image(&cx, CURRENT, old()).unwrap().ino, first.ino);
    assert_eq!(image(&cx, NEXT, new()).unwrap().ino, second.ino);
    assert_eq!(fixture.run(Action::Restore), Err(Error::State));
    assert_eq!(retired(&cx).unwrap(), history);
    assert_eq!(entries(&fixture.helpers).unwrap().len(), 2);
}

#[test]
fn update_host_requires_exact_images_modes_and_unaliased_files() {
    for case in [
        "current",
        "next",
        "mode",
        "directory",
        "symlink",
        "hardlink",
    ] {
        let fixture = Fixture::new();
        match case {
            "current" => write(&fixture.helper(CURRENT), b"unreviewed", 0o755),
            "next" => write(&fixture.helper(NEXT), b"unreviewed", 0o755),
            "mode" => fs::set_permissions(fixture.helper(NEXT), fs::Permissions::from_mode(0o775))
                .unwrap(),
            "directory" => {
                fs::remove_file(fixture.helper(NEXT)).unwrap();
                fs::create_dir(fixture.helper(NEXT)).unwrap();
            }
            "symlink" => {
                fs::remove_file(fixture.helper(NEXT)).unwrap();
                symlink(fixture.helper(CURRENT), fixture.helper(NEXT)).unwrap();
            }
            "hardlink" => {
                fs::remove_file(fixture.helper(NEXT)).unwrap();
                fs::hard_link(fixture.helper(CURRENT), fixture.helper(NEXT)).unwrap();
            }
            _ => unreachable!(),
        }
        assert_eq!(fixture.run(Action::Activate), Err(Error::State), "{case}");
    }
}

#[test]
fn update_host_rejects_active_pending_unknown_or_missing_retired_state() {
    for name in [
        "operator.sock",
        "replacement.sock",
        "replacement-execution",
        "replacement-execution.staging",
        "replacement-diagnostic.sock",
        "activation.json",
        "unknown",
    ] {
        let fixture = Fixture::new();
        write(&fixture.data(name), b"must remain", 0o600);
        assert_eq!(fixture.run(Action::Activate), Err(Error::State), "{name}");
        fixture.pair(false);
        assert_eq!(fs::read(fixture.data(name)).unwrap(), b"must remain");
    }
    for name in std::iter::once("enrollment.lock").chain(DIRECTORIES) {
        let fixture = Fixture::new();
        if name == "enrollment.lock" {
            fs::remove_file(fixture.data(name)).unwrap();
        } else {
            fs::remove_dir_all(fixture.data(name)).unwrap();
        }
        assert_eq!(fixture.run(Action::Activate), Err(Error::State));
        assert!(
            !fixture.data(name).exists(),
            "must not recreate missing evidence"
        );
        fixture.pair(false);
    }
}

#[test]
fn update_host_rejects_busy_lock_and_simulated_active_service_before_exchange() {
    let fixture = Fixture::new();
    let cx = fixture.cx();
    let lock = existing_lock(&cx).unwrap();
    assert_eq!(fixture.run(Action::Activate), Err(Error::Busy));
    fixture.pair(false);
    drop(lock);
    assert_eq!(
        exchange(
            &cx,
            Action::Activate,
            old(),
            new(),
            signature,
            || Err(Error::Conflict),
            |_| Ok(())
        ),
        Err(Error::Conflict)
    );
    fixture.pair(false);
}

#[test]
fn update_host_never_retries_or_reverses_an_uncertain_exchange() {
    for stage in [Stage::Prepared, Stage::Exchanged, Stage::Synced] {
        let fixture = Fixture::new();
        let result = exchange(
            &fixture.cx(),
            Action::Activate,
            old(),
            new(),
            signature,
            || Ok(()),
            |observed| {
                if observed == stage {
                    Err(Error::State)
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(
            result,
            Err(if stage == Stage::Prepared {
                Error::State
            } else {
                Error::Uncertain
            })
        );
        fixture.pair(stage != Stage::Prepared);
        if stage != Stage::Prepared {
            assert_eq!(fixture.run(Action::Activate), Err(Error::State));
            fixture.run(Action::Restore).unwrap();
            fixture.pair(false);
        }
    }
}

#[test]
fn update_host_post_exchange_service_or_store_changes_are_uncertain_and_preserved() {
    for changed_store in [false, true] {
        let fixture = Fixture::new();
        let calls = Cell::new(0);
        let result = exchange(
            &fixture.cx(),
            Action::Activate,
            old(),
            new(),
            signature,
            || {
                calls.set(calls.get() + 1);
                if !changed_store && calls.get() == 2 {
                    Err(Error::Conflict)
                } else {
                    Ok(())
                }
            },
            |stage| {
                if changed_store && stage == Stage::Exchanged {
                    write(&fixture.data("unexpected"), b"preserve", 0o600);
                }
                Ok(())
            },
        );
        assert_eq!(result, Err(Error::Uncertain));
        fixture.pair(true);
        if changed_store {
            assert_eq!(fs::read(fixture.data("unexpected")).unwrap(), b"preserve");
        }
    }
}

#[test]
fn update_host_arguments_reject_paths_extensions_and_invalid_identity_pins() {
    let sha = "1".repeat(64);
    let code = "2".repeat(40);
    for action in ["--activate-reviewed-host", "--restore-reviewed-host"] {
        assert!(arguments(&[action.into(), sha.clone().into(), code.clone().into()]).is_ok());
    }
    for args in [
        vec![],
        vec!["--activate-reviewed-host".into()],
        vec![
            "--activate-reviewed-host".into(),
            sha.clone().into(),
            code.clone().into(),
            "/arbitrary".into(),
        ],
        vec![
            "--activate-reviewed-host=".into(),
            sha.clone().into(),
            code.clone().into(),
        ],
        vec![
            "--activate-reviewed-host".into(),
            "0".repeat(64).into(),
            code.clone().into(),
        ],
        vec![
            "--activate-reviewed-host".into(),
            "A".repeat(64).into(),
            code.clone().into(),
        ],
        vec![
            "--activate-reviewed-host".into(),
            sha.clone().into(),
            "2".repeat(39).into(),
        ],
        vec![
            "--restore-reviewed-host".into(),
            "/arbitrary".into(),
            code.into(),
        ],
    ] {
        assert_eq!(arguments(&args), Err(Error::Arguments));
    }
}

#[test]
fn update_host_keeps_the_prior_rollback_pair_unmodified() {
    let fixture = Fixture::new();
    let legacy = [
        "org.openknxstudio.replacement-next",
        "org.openknxstudio.replacement-update",
        "org.openknxstudio.replacement-update220",
        "org.openknxstudio.replacement-update226",
        "org.openknxstudio.replacement-next220",
    ];
    for name in legacy {
        write(&fixture.helper(name), b"prior rollback", 0o755);
    }
    let originals = legacy.map(|name| {
        stamp(
            &File::open(fixture.helper(name)).unwrap(),
            geteuid().as_raw(),
            getegid().as_raw(),
            0o755,
            false,
        )
        .unwrap()
    });
    for action in [Action::Activate, Action::Restore] {
        fixture.run(action).unwrap();
        for (name, original) in legacy.into_iter().zip(originals) {
            assert_eq!(fs::read(fixture.helper(name)).unwrap(), b"prior rollback");
            assert_eq!(
                stamp(
                    &File::open(fixture.helper(name)).unwrap(),
                    geteuid().as_raw(),
                    getegid().as_raw(),
                    0o755,
                    false,
                )
                .unwrap(),
                original
            );
        }
    }
}

#[test]
fn update_host_checks_the_actual_pair_against_the_shared_inspection_policy() {
    let root = "/Library/PrivilegedHelperTools";
    for (path, leaf) in
        SERVICE_IMAGES
            .into_iter()
            .zip(["org.openknxstudio.operator", CURRENT, NEXT])
    {
        assert_eq!(path, format!("{root}/{leaf}"));
        assert!(
            service_upgrade::check_service_image_path(path).is_ok(),
            "{leaf}"
        );
        for other in [
            format!("{path}0"),
            format!("{path}/"),
            format!("{root}/./{leaf}"),
            leaf.to_owned(),
        ] {
            assert!(service_upgrade::check_service_image_path(&other).is_err());
        }
    }
    assert!(
        service_upgrade::check_service_image_path(
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next"
        )
        .is_ok()
    );
    assert!(service_upgrade::check_service_image_path(EXECUTABLE).is_err());
}

#[test]
fn update_host_restart_profile_pins_the_control_and_restart_diagnostic_inventories() {
    assert_eq!(UPDATER, "org.openknxstudio.replacement-update236");
    assert_eq!(NEXT, "org.openknxstudio.replacement-next233");
    assert_eq!(EXECUTABLE, format!("{HELPERS}/{UPDATER}"));
    assert_eq!(
        OLD_SHA,
        "3976555d5a75541c696ce84fabaefbb6413fceddda1064a927245b67d904cd0a"
    );
    assert_eq!(OLD_CODE, "d21698bc6e97c9cee1df574b0c764ea0b01295bd");
    assert_eq!(
        NEW_SHA,
        "33028ed5ca06673bf69d207dede33b0e1702cc75fa799bf230b4db9ecd8b58cc"
    );
    assert_eq!(NEW_CODE, "8923ff99d48ba1c1d454856762b98e4804bf5477");
    assert_eq!(
        DIRECTORIES,
        [
            "execution",
            "replacement-failed",
            "replacement-checked",
            "replacement-stopped",
            "replacement-interrupted",
            "replacement-refused-control",
            "replacement-unused",
            "replacement-restart-uncertain",
        ]
    );
}

#[test]
fn update_host_restart_profile_refuses_missing_substituted_and_stale_state_in_both_directions() {
    for action in [Action::Activate, Action::Restore] {
        for name in DIRECTORIES {
            for substitute in [false, true] {
                let fixture = Fixture::new();
                if action == Action::Restore {
                    fixture.run(Action::Activate).unwrap();
                }
                fs::rename(
                    fixture.data(name),
                    fixture.root.path().join("retained-evidence"),
                )
                .unwrap();
                if substitute {
                    symlink(
                        fixture.root.path().join("retained-evidence"),
                        fixture.data(name),
                    )
                    .unwrap();
                }
                assert_eq!(
                    fixture.run(action),
                    Err(Error::State),
                    "{action:?}/{name}/{substitute}"
                );
                fixture.pair(action == Action::Restore);
                assert_eq!(
                    fs::read(
                        fixture
                            .root
                            .path()
                            .join("retained-evidence/unopened-evidence")
                    )
                    .unwrap(),
                    b"opaque\n"
                );
            }
        }
        for name in [CURRENT, NEXT] {
            for stale in [false, true] {
                let fixture = Fixture::new();
                if action == Action::Restore {
                    fixture.run(Action::Activate).unwrap();
                }
                let retained = fixture.root.path().join("retained-host");
                fs::rename(fixture.helper(name), &retained).unwrap();
                // A valid image under an older name must never substitute for
                // the required current/next233 leaf. A stale fixed leaf also fails.
                write(
                    &fixture.helper("org.openknxstudio.replacement-next220"),
                    NEW_BYTES,
                    0o755,
                );
                if stale {
                    write(&fixture.helper(name), b"stale candidate", 0o755);
                }
                assert_eq!(
                    fixture.run(action),
                    Err(Error::State),
                    "{action:?}/{name}/{stale}"
                );
                assert_eq!(
                    fs::read(retained).unwrap(),
                    if (name == CURRENT) == (action == Action::Activate) {
                        OLD_BYTES
                    } else {
                        NEW_BYTES
                    }
                );
                assert_eq!(
                    fs::read(fixture.helper("org.openknxstudio.replacement-next220")).unwrap(),
                    NEW_BYTES
                );
                if stale {
                    assert_eq!(fs::read(fixture.helper(name)).unwrap(), b"stale candidate");
                }
            }
        }
    }
}

#[test]
fn update_host_restart_profile_keeps_both_directions_locked_quiet_and_nonresuming() {
    for action in [Action::Activate, Action::Restore] {
        let setup = || {
            let fixture = Fixture::new();
            if action == Action::Restore {
                fixture.run(Action::Activate).unwrap();
            }
            fixture
        };
        let fixture = setup();
        let lock = existing_lock(&fixture.cx()).unwrap();
        assert_eq!(fixture.run(action), Err(Error::Busy));
        fixture.pair(action == Action::Restore);
        drop(lock);
        for stage in [Stage::Prepared, Stage::Exchanged, Stage::Synced] {
            let fixture = setup();
            let result = exchange(
                &fixture.cx(),
                action,
                old(),
                new(),
                signature,
                || Ok(()),
                |seen| {
                    if seen == stage {
                        Err(Error::State)
                    } else {
                        Ok(())
                    }
                },
            );
            assert_eq!(
                result,
                Err(if stage == Stage::Prepared {
                    Error::State
                } else {
                    Error::Uncertain
                })
            );
            fixture.pair((action == Action::Restore) == (stage == Stage::Prepared));
            if stage != Stage::Prepared {
                assert_eq!(fixture.run(action), Err(Error::State));
            }
        }
        for after in [false, true] {
            let fixture = setup();
            let calls = Cell::new(0);
            let result = exchange(
                &fixture.cx(),
                action,
                old(),
                new(),
                signature,
                || {
                    calls.set(calls.get() + 1);
                    if calls.get() == if after { 2 } else { 1 } {
                        Err(Error::Conflict)
                    } else {
                        Ok(())
                    }
                },
                |_| Ok(()),
            );
            assert_eq!(
                result,
                Err(if after {
                    Error::Uncertain
                } else {
                    Error::Conflict
                })
            );
            fixture.pair((action == Action::Restore) != after);
        }
    }
}

#[test]
fn update_host_restart_profile_keeps_all_archive_identities_through_exchange() {
    for action in [Action::Activate, Action::Restore] {
        for name in DIRECTORIES {
            let fixture = Fixture::new();
            if action == Action::Restore {
                fixture.run(Action::Activate).unwrap();
            }
            let result = exchange(
                &fixture.cx(),
                action,
                old(),
                new(),
                signature,
                || Ok(()),
                |stage| {
                    if stage == Stage::Exchanged {
                        fs::rename(
                            fixture.data(name),
                            fixture.root.path().join("retained-evidence"),
                        )
                        .unwrap();
                        fs::create_dir(fixture.data(name)).unwrap();
                        fs::set_permissions(fixture.data(name), fs::Permissions::from_mode(0o700))
                            .unwrap();
                    }
                    Ok(())
                },
            );
            assert_eq!(result, Err(Error::Uncertain), "{action:?}/{name}");
            fixture.pair(action == Action::Activate);
            assert_eq!(
                fs::read(
                    fixture
                        .root
                        .path()
                        .join("retained-evidence/unopened-evidence")
                )
                .unwrap(),
                b"opaque\n"
            );
            assert_eq!(fs::read_dir(fixture.data(name)).unwrap().count(), 0);
        }
    }
}
