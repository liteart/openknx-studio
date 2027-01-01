// SPDX-License-Identifier: Apache-2.0
//! Read-only installer refusal checks; no installation, repair or execution.
#[cfg(target_os = "macos")]
#[derive(Debug, PartialEq, Eq)]
struct Refusal {
    code: &'static str,
    path: &'static str,
}

#[cfg(target_os = "macos")]
fn destination_absent(path: &std::path::Path) -> Result<(), &'static str> {
    match std::fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Ok(_) => Err("destination_exists"),
        Err(_) => Err("destination_inspection_failed"),
    }
}

#[cfg(target_os = "macos")]
fn destinations(arguments: &[std::ffi::OsString]) -> Result<&'static [&'static str], Refusal> {
    match arguments {
        [argument] if argument == "--helpers" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.operator",
            "/Library/PrivilegedHelperTools/org.openknxstudio.operator-browser",
            "/Library/PrivilegedHelperTools/org.openknxstudio.operator-enrollment",
        ]),
        [argument] if argument == "--daemon" => {
            Ok(&["/Library/LaunchDaemons/org.openknxstudio.operator.plist"])
        }
        [argument] if argument == "--provisioner" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.operator-provision"])
        }
        // An additive recovery package may only add its own fixed helper. It
        // does not replace any installed service or perform recovery itself.
        [argument] if argument == "--recovery" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.operator-recover"])
        }
        [argument] if argument == "--service-upgrade" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.operator-service-upgrade",
            "/Library/PrivilegedHelperTools/org.openknxstudio.operator-service-next",
        ]),
        [argument] if argument == "--replacement" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive",
        ]),
        [argument] if argument == "--replacement-retire" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire"])
        }
        [argument] if argument == "--replacement-checked" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-checked"])
        }
        [argument] if argument == "--replacement-stopped" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-stopped"])
        }
        [argument] if argument == "--replacement-interrupted" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-interrupted"])
        }
        [argument] if argument == "--replacement-refused-control" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-control"])
        }
        [argument] if argument == "--replacement-unused" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-unused"])
        }
        [argument] if argument == "--replacement-restart-uncertain" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-uncertain"])
        }
        [argument] if argument == "--replacement-refused-restart" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-restart"])
        }
        [argument] if argument == "--replacement-restart-timeout" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-timeout"])
        }
        [argument] if argument == "--replacement-update" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next",
        ]),
        [argument] if argument == "--replacement-update236" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update236",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next233",
        ]),
        [argument] if argument == "--replacement-update226" => {
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update226"])
        }
        [argument] if argument == "--replacement-update220" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update220",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next220",
        ]),
        [argument] if argument == "--replacement-place220" => Ok(&[
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place220",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive220",
        ]),
        _ => Err(Refusal {
            code: "arguments_rejected",
            path: "",
        }),
    }
}

#[cfg(target_os = "macos")]
fn check() -> Result<(), Refusal> {
    use std::{fs, os::unix::fs::MetadataExt, path::Path};
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    let destinations = destinations(&arguments)?;
    if nix::unistd::geteuid().as_raw() != 0 || nix::unistd::getegid().as_raw() != 0 {
        return Err(Refusal {
            code: "root_wheel_required",
            path: "",
        });
    }
    // Component roots match these exact pre-existing modes. A package never
    // chooses a replacement mode for a differently configured host.
    for (path, mode) in [
        ("/Library", 0o755),
        ("/Library/PrivilegedHelperTools", 0o1755),
        ("/Library/LaunchDaemons", 0o755),
    ] {
        if task153_broker_core::macos_config::inspect_root_owned_directory(Path::new(path)).is_err()
        {
            return Err(Refusal {
                code: "parent_protection_rejected",
                path,
            });
        }
        let Ok(metadata) = fs::symlink_metadata(path) else {
            return Err(Refusal {
                code: "parent_inspection_failed",
                path,
            });
        };
        if metadata.gid() != 0 || metadata.mode() & 0o7777 != mode {
            return Err(Refusal {
                code: "parent_group_or_mode_mismatch",
                path,
            });
        }
    }
    for path in destinations {
        destination_absent(Path::new(path)).map_err(|code| Refusal { code, path })?;
    }
    Ok(())
}
fn main() {
    #[cfg(target_os = "macos")]
    match check() {
        Ok(()) => return,
        Err(refusal) => {
            eprintln!(
                "Installer preflight refused [{}]: {}. This preflight made no changes.",
                refusal.code, refusal.path
            );
            if refusal.code == "destination_exists" {
                eprintln!(
                    "Existing installed files are never overwritten. Compare the installed artifacts and package inventory before deciding whether installation is needed; do not delete files or retry blindly."
                );
            }
        }
    }
    #[cfg(not(target_os = "macos"))]
    eprintln!(
        "Installer preflight refused [platform_unsupported]. This preflight made no changes."
    );
    std::process::exit(1);
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    #[test]
    fn stopped_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-stopped";
        let mode = "--replacement-stopped";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-stopped=",
            "--replacement-stopped ",
            "--Replacement-stopped",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn interrupted_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-interrupted";
        let mode = "--replacement-interrupted";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-interrupted=",
            "--replacement-interrupted ",
            "--Replacement-interrupted",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn refused_control_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-control";
        let mode = "--replacement-refused-control";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-interrupted",
            "--replacement-update220",
            "--replacement-place220",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-refused-control=",
            "--replacement-refused-control ",
            "--Replacement-refused-control",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn unused_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-unused";
        let mode = "--replacement-unused";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-refused-control",
            "--replacement-interrupted",
            "--replacement-update220",
            "--replacement-place220",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-unused=",
            "--replacement-unused ",
            "--Replacement-unused",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn restart_uncertain_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-uncertain";
        let mode = "--replacement-restart-uncertain";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-unused",
            "--replacement-refused-control",
            "--replacement-interrupted",
            "--replacement-update220",
            "--replacement-place220",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-restart-uncertain=",
            "--replacement-restart-uncertain ",
            "--Replacement-restart-uncertain",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn refused_restart_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-restart";
        let mode = "--replacement-refused-restart";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-unused",
            "--replacement-restart-uncertain",
            "--replacement-update236",
            "--replacement-refused-control",
            "--replacement-interrupted",
            "--replacement-update220",
            "--replacement-place220",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-refused-restart=",
            "--replacement-refused-restart ",
            "--Replacement-refused-restart",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn restart_timeout_review_helper_checks_one_new_destination_only() {
        let leaf = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-timeout";
        let mode = "--replacement-restart-timeout";
        assert_eq!(destinations(&[mode.into()]), Ok(&[leaf][..]));
        for other in [
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-unused",
            "--replacement-restart-uncertain",
            "--replacement-refused-restart",
            "--replacement-update236",
            "--replacement-refused-control",
            "--replacement-interrupted",
            "--replacement-update220",
            "--replacement-place220",
            "--replacement-update",
            "--helpers",
            "--daemon",
            "--provisioner",
            "--service-upgrade",
            "--recovery",
        ] {
            assert!(!destinations(&[other.into()]).unwrap().contains(&leaf));
            assert!(destinations(&[other.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), other.into()]).is_err());
        }
        for bad in [
            "--replacement-restart-timeout=",
            "--replacement-restart-timeout ",
            "--Replacement-restart-timeout",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
        assert!(destinations(&[mode.into(), mode.into()]).is_err());
    }

    #[test]
    fn replacement_update_component_checks_only_its_two_unused_names() {
        let expected = [
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next",
        ];
        assert_eq!(
            destinations(&["--replacement-update".into()]),
            Ok(&expected[..])
        );
        for previous in [
            "--helpers",
            "--daemon",
            "--provisioner",
            "--recovery",
            "--service-upgrade",
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
        ] {
            assert!(
                !destinations(&[previous.into()])
                    .unwrap()
                    .iter()
                    .any(|path| expected.contains(path))
            );
            for args in [
                vec![previous.into(), "--replacement-update".into()],
                vec!["--replacement-update".into(), previous.into()],
            ] {
                assert!(destinations(&args).is_err());
            }
        }
        for args in [
            vec![],
            vec!["--replacement-update", ""],
            vec!["--replacement-update", "/arbitrary"],
            vec!["--replacement-update="],
            vec!["--Replacement-update"],
            vec![" --replacement-update"],
        ] {
            let args: Vec<_> = args.into_iter().map(std::ffi::OsString::from).collect();
            assert!(destinations(&args).is_err());
        }
        let fixture = tempfile::tempdir().unwrap();
        for target in expected {
            let target = fixture
                .path()
                .join(std::path::Path::new(target).file_name().unwrap());
            assert_eq!(destination_absent(&target), Ok(()));
            std::fs::write(&target, b"must remain").unwrap();
            assert_eq!(destination_absent(&target), Err("destination_exists"));
            assert_eq!(std::fs::read(&target).unwrap(), b"must remain");
        }
    }

    #[test]
    fn control_placement_is_an_independent_additive_pair() {
        let mode = "--replacement-place220";
        let pair = destinations(&[mode.into()]).unwrap();
        assert_eq!(
            pair,
            &[
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place220",
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive220",
            ]
        );
        for other in [
            "--replacement",
            "--replacement-update",
            "--replacement-update220",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-interrupted",
        ] {
            assert!(
                destinations(&[other.into()])
                    .unwrap()
                    .iter()
                    .all(|old| !pair.contains(old))
            );
            assert!(destinations(&[mode.into(), other.into()]).is_err());
            assert!(destinations(&[other.into(), mode.into()]).is_err());
        }
        for bad in [
            "--replacement-place220=",
            "--replacement-archive220",
            "--replacement-place220 ",
        ] {
            assert!(destinations(&[bad.into()]).is_err());
        }
    }

    #[test]
    fn inspection_fix_installs_only_the_new_updater() {
        let mode = "--replacement-update226";
        let expected = ["/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update226"];
        assert_eq!(destinations(&[mode.into()]), Ok(&expected[..]));
        for previous in [
            "--replacement-update",
            "--replacement-update220",
            "--replacement-place220",
        ] {
            assert!(
                destinations(&[previous.into()])
                    .unwrap()
                    .iter()
                    .all(|p| !expected.contains(p))
            );
            assert!(destinations(&[previous.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), previous.into()]).is_err());
        }
        for invalid in [
            "--replacement-update226=",
            "--replacement-update226 ",
            "--replacement-next220",
        ] {
            assert!(destinations(&[invalid.into()]).is_err());
        }
    }

    #[test]
    fn restart_diagnostic_update_is_an_independent_additive_pair() {
        let mode = "--replacement-update236";
        let expected = [
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update236",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next233",
        ];
        assert_eq!(destinations(&[mode.into()]), Ok(&expected[..]));
        for previous in [
            "--helpers",
            "--daemon",
            "--provisioner",
            "--recovery",
            "--service-upgrade",
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-interrupted",
            "--replacement-refused-control",
            "--replacement-unused",
            "--replacement-update",
            "--replacement-update220",
            "--replacement-update226",
            "--replacement-place220",
        ] {
            assert!(
                destinations(&[previous.into()])
                    .unwrap()
                    .iter()
                    .all(|path| !expected.contains(path))
            );
            assert!(destinations(&[previous.into(), mode.into()]).is_err());
            assert!(destinations(&[mode.into(), previous.into()]).is_err());
        }
        for invalid in [
            vec![],
            vec![mode, ""],
            vec![mode, mode],
            vec![mode, "/arbitrary"],
            vec!["--replacement-update236="],
            vec!["--replacement-update236 "],
            vec![" --replacement-update236"],
            vec!["--Replacement-update236"],
            vec!["--replacement-next233"],
        ] {
            let args: Vec<_> = invalid.into_iter().map(std::ffi::OsString::from).collect();
            assert!(destinations(&args).is_err());
        }
    }

    #[test]
    fn control_update_component_checks_only_its_two_unused_names() {
        let expected = [
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-update220",
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-next220",
        ];
        assert_eq!(
            destinations(&["--replacement-update220".into()]),
            Ok(&expected[..])
        );
        for previous in [
            "--helpers",
            "--daemon",
            "--provisioner",
            "--recovery",
            "--service-upgrade",
            "--replacement",
            "--replacement-retire",
            "--replacement-checked",
            "--replacement-stopped",
            "--replacement-interrupted",
            "--replacement-update",
        ] {
            assert!(
                !destinations(&[previous.into()])
                    .unwrap()
                    .iter()
                    .any(|path| expected.contains(path))
            );
            for args in [
                vec![previous.into(), "--replacement-update220".into()],
                vec!["--replacement-update220".into(), previous.into()],
            ] {
                assert!(destinations(&args).is_err());
            }
        }
        for args in [
            vec![],
            vec!["--replacement-update220", ""],
            vec!["--replacement-update220", "/arbitrary"],
            vec!["--replacement-update220="],
            vec!["--Replacement-update220"],
            vec![" --replacement-update220"],
        ] {
            let args: Vec<_> = args.into_iter().map(std::ffi::OsString::from).collect();
            assert!(destinations(&args).is_err());
        }
        let fixture = tempfile::tempdir().unwrap();
        for target in expected {
            let target = fixture
                .path()
                .join(std::path::Path::new(target).file_name().unwrap());
            assert_eq!(destination_absent(&target), Ok(()));
            std::fs::write(&target, b"must remain").unwrap();
            assert_eq!(destination_absent(&target), Err("destination_exists"));
            assert_eq!(std::fs::read(&target).unwrap(), b"must remain");
        }
    }

    #[test]
    fn replacement_component_checks_exactly_three_fixed_new_helpers() {
        assert_eq!(
            destinations(&["--replacement".into()]),
            Ok(&[
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place",
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive",
            ][..])
        );
    }

    #[test]
    fn replacement_retirement_component_checks_only_its_fixed_new_helper() {
        let retirement = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire";
        assert_eq!(
            destinations(&["--replacement-retire".into()]),
            Ok(&[retirement][..])
        );
        for legacy in [
            "--helpers",
            "--daemon",
            "--provisioner",
            "--recovery",
            "--service-upgrade",
            "--replacement",
        ] {
            assert!(
                !destinations(&[legacy.into()])
                    .unwrap()
                    .contains(&retirement)
            );
            for arguments in [
                vec![legacy.into(), "--replacement-retire".into()],
                vec!["--replacement-retire".into(), legacy.into()],
            ] {
                assert_eq!(
                    destinations(&arguments),
                    Err(Refusal {
                        code: "arguments_rejected",
                        path: ""
                    })
                );
            }
        }
    }

    #[test]
    fn replacement_retirement_component_rejects_malformed_or_extended_selections() {
        for arguments in [
            vec![],
            vec!["--replacement-retire", ""],
            vec!["--replacement-retire", "--replacement-retire"],
            vec!["--replacement-retire", "/arbitrary/path"],
            vec!["--Replacement-retire"],
            vec!["--replacement-retire="],
            vec!["--replacement-retire "],
            vec![" --replacement-retire"],
        ] {
            let arguments: Vec<_> = arguments
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect();
            assert_eq!(
                destinations(&arguments),
                Err(Refusal {
                    code: "arguments_rejected",
                    path: ""
                })
            );
        }
    }

    #[test]
    fn replacement_checked_component_checks_only_its_fixed_new_helper() {
        let checked = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-checked";
        assert_eq!(
            destinations(&["--replacement-checked".into()]),
            Ok(&[checked][..])
        );
        for previous in [
            "--helpers",
            "--daemon",
            "--provisioner",
            "--recovery",
            "--service-upgrade",
            "--replacement",
            "--replacement-retire",
        ] {
            assert!(!destinations(&[previous.into()]).unwrap().contains(&checked));
            for arguments in [
                vec![previous.into(), "--replacement-checked".into()],
                vec!["--replacement-checked".into(), previous.into()],
            ] {
                assert_eq!(
                    destinations(&arguments),
                    Err(Refusal {
                        code: "arguments_rejected",
                        path: ""
                    })
                );
            }
        }
    }

    #[test]
    fn replacement_checked_component_rejects_malformed_or_extended_selections() {
        for arguments in [
            vec![],
            vec!["--replacement-checked", ""],
            vec!["--replacement-checked", "--replacement-checked"],
            vec!["--replacement-checked", "/arbitrary/path"],
            vec!["--Replacement-checked"],
            vec!["--replacement-checked="],
            vec!["--replacement-checked "],
            vec![" --replacement-checked"],
        ] {
            let arguments: Vec<_> = arguments
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect();
            assert_eq!(
                destinations(&arguments),
                Err(Refusal {
                    code: "arguments_rejected",
                    path: ""
                })
            );
        }
    }

    #[test]
    fn replacement_component_rejects_malformed_or_multiple_selections() {
        for arguments in [
            vec![],
            vec!["--replacement", ""],
            vec!["--replacement", "--replacement"],
            vec!["--replacement", "--helpers"],
            vec!["--helpers", "--replacement"],
            vec!["--replacement", "--daemon"],
            vec!["--replacement", "--provisioner"],
            vec!["--replacement", "--recovery"],
            vec!["--replacement", "--service-upgrade"],
            vec!["--replacement", "/arbitrary/path"],
            vec!["--Replacement"],
            vec!["--replacement="],
            vec!["--replacement "],
            vec![" --replacement"],
            vec!["/arbitrary/path"],
        ] {
            let arguments: Vec<_> = arguments
                .into_iter()
                .map(std::ffi::OsString::from)
                .collect();
            assert_eq!(
                destinations(&arguments),
                Err(Refusal {
                    code: "arguments_rejected",
                    path: ""
                })
            );
        }
    }

    #[test]
    fn replacement_component_conflicts_preserve_disposable_objects_and_symlinks() {
        use std::{fs, os::unix::fs::MetadataExt, path::Path};
        let selected = destinations(&["--replacement".into()])
            .unwrap()
            .iter()
            .chain(destinations(&["--replacement-retire".into()]).unwrap())
            .chain(destinations(&["--replacement-checked".into()]).unwrap())
            .chain(destinations(&["--replacement-stopped".into()]).unwrap())
            .chain(destinations(&["--replacement-interrupted".into()]).unwrap())
            .chain(destinations(&["--replacement-refused-control".into()]).unwrap())
            .chain(destinations(&["--replacement-unused".into()]).unwrap())
            .chain(destinations(&["--replacement-restart-uncertain".into()]).unwrap())
            .chain(destinations(&["--replacement-refused-restart".into()]).unwrap())
            .chain(destinations(&["--replacement-restart-timeout".into()]).unwrap())
            .chain(destinations(&["--replacement-update236".into()]).unwrap())
            .chain(destinations(&["--replacement-update220".into()]).unwrap())
            .chain(destinations(&["--replacement-place220".into()]).unwrap());
        for fixed in selected {
            for kind in ["file", "directory", "symlink", "dangling"] {
                let directory = tempfile::tempdir().unwrap();
                // Use only the fixed leaf in a disposable directory. Never
                // inspect the real installation paths selected above.
                let candidate = directory.path().join(Path::new(fixed).file_name().unwrap());
                assert_eq!(destination_absent(&candidate), Ok(()));
                let retained = directory.path().join("retained");
                fs::write(&retained, b"retained artifact").unwrap();
                match kind {
                    "file" => fs::write(&candidate, b"existing artifact").unwrap(),
                    "directory" => fs::create_dir(&candidate).unwrap(),
                    "symlink" => symlink(&retained, &candidate).unwrap(),
                    "dangling" => symlink(directory.path().join("missing"), &candidate).unwrap(),
                    _ => unreachable!(),
                }
                let before = fs::symlink_metadata(&candidate).unwrap();
                assert_eq!(destination_absent(&candidate), Err("destination_exists"));
                let after = fs::symlink_metadata(&candidate).unwrap();
                assert_eq!(
                    (before.dev(), before.ino(), before.mode()),
                    (after.dev(), after.ino(), after.mode())
                );
                assert_eq!(fs::read(&retained).unwrap(), b"retained artifact");
                match kind {
                    "file" => assert_eq!(fs::read(&candidate).unwrap(), b"existing artifact"),
                    "directory" => assert_eq!(fs::read_dir(&candidate).unwrap().count(), 0),
                    _ => assert_eq!(
                        fs::read_link(&candidate).unwrap(),
                        if kind == "symlink" {
                            retained
                        } else {
                            directory.path().join("missing")
                        }
                    ),
                }
            }
        }
    }

    #[test]
    fn recovery_component_checks_only_its_fixed_new_helper() {
        assert_eq!(
            destinations(&["--recovery".into()]),
            Ok(&["/Library/PrivilegedHelperTools/org.openknxstudio.operator-recover"][..])
        );
        for arguments in [
            vec![],
            vec!["--recovery".into(), "extra".into()],
            vec!["/arbitrary/path".into()],
        ] {
            assert_eq!(
                destinations(&arguments),
                Err(Refusal {
                    code: "arguments_rejected",
                    path: ""
                })
            );
        }
    }

    #[test]
    fn destination_diagnostics_distinguish_missing_and_existing_objects_without_changes() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("destination");
        assert_eq!(destination_absent(&path), Ok(()));
        std::fs::write(&path, b"existing artifact").unwrap();
        assert_eq!(destination_absent(&path), Err("destination_exists"));
        let link = directory.path().join("link");
        symlink(&path, &link).unwrap();
        assert_eq!(destination_absent(&link), Err("destination_exists"));
        assert_eq!(
            destination_absent(directory.path()),
            Err("destination_exists")
        );
        assert_eq!(std::fs::read(&path).unwrap(), b"existing artifact");
    }
}
