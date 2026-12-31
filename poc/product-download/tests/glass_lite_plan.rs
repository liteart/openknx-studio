//! Fixed dry-run regressions. Keep fixture payloads out of assertion logs.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GlassLiteBinding,
    glass_lite_plan::{
        Event, PlanError, ProposalScope, Readback, ReadbackLoadState, ReadbackSpan, Step, Target,
        VerifyMode, build, build_pinned, build_stopped,
    },
    sha256,
};
use std::sync::atomic::AtomicBool;
const TARGET: Target = Target {
    address: 0x1101,
    mask: 0x0705,
    serial: [0, 0x83, 1, 2, 3, 4],
    application: [0, 0x83, 0, 0x90, 0x13],
    secure_required: false,
};
fn switch(sub: u8) -> GlassLiteBinding {
    GlassLiteBinding {
        object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
        object_number: 0,
        group_address: GroupAddress::try_new(1, 2, sub).unwrap(),
        dpt: DptType::Switch,
        secure_required: false,
    }
}

#[test]
fn cancellation_and_wrong_targets_precede_archive_access() {
    for build in [build, build_stopped] {
        let cancel = AtomicBool::new(false);
        let request = |target| build(&[], target, 3, &switch(3), &cancel).err();
        for target in [
            Target {
                address: 0,
                ..TARGET
            },
            Target {
                serial: [0; 6],
                ..TARGET
            },
            Target {
                serial: [255; 6],
                ..TARGET
            },
            Target {
                application: [0; 5],
                ..TARGET
            },
            Target {
                mask: 0x0701,
                ..TARGET
            },
        ] {
            assert_eq!(request(target), Some(PlanError::Identity));
        }
        assert_eq!(
            request(Target {
                secure_required: true,
                ..TARGET
            }),
            Some(PlanError::SecureRequired)
        );
        assert!(matches!(request(TARGET), Some(PlanError::Archive(_))));
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
        assert_eq!(request(TARGET), Some(PlanError::Cancelled));
    }
}

#[test]
fn plan_errors_have_unique_keys_and_english_fallbacks() {
    let mut keys = std::collections::BTreeSet::new();
    for err in [
        PlanError::Identity,
        PlanError::Cancelled,
        PlanError::SecureRequired,
        PlanError::UnsupportedStep,
        PlanError::Sequence,
        PlanError::Segment,
        PlanError::ReviewMismatch,
    ] {
        assert!(err.key().starts_with("download_plan.") && keys.insert(err.key()));
        assert!(!err.english_fallback().is_empty());
    }
}

#[test]
#[ignore = "requires the private registered archive"]
fn registered_lite_plan_binds_identity_order_and_all_writes_to_review() {
    let archive = std::fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
    let cancel = AtomicBool::new(false);
    let make =
        |target, seconds, binding| build(&archive, target, seconds, &binding, &cancel).unwrap();
    let plan = make(TARGET, 3, switch(3));
    assert_eq!(plan.digest(), sha256(plan.preview().as_bytes()));
    assert_eq!(
        plan.digest(),
        "48be7bef180d86b3863e9d0a89732375e01273054117522101cfb9913eeb0cec"
    );
    // The Task-026 digest covered the former fork. Re-pinning requires a fresh review.
    assert!(matches!(
        plan.review("4aa5efcbc7d3faaa9ad30b04b0c3d6d9855a3b44f8ec90678edcb442a17a61a2"),
        Err(PlanError::ReviewMismatch)
    ));
    assert!(plan.preview() == make(TARGET, 3, switch(3)).preview());
    let other = Target {
        address: 0x1102,
        ..TARGET
    };
    let serial = Target {
        serial: [0, 0x83, 1, 2, 3, 5],
        ..TARGET
    };
    for changed in [
        make(other, 3, switch(3)),
        make(serial, 3, switch(3)),
        make(TARGET, 2, switch(3)),
        make(TARGET, 3, switch(4)),
    ] {
        assert!(matches!(
            changed.review(plan.digest()),
            Err(PlanError::ReviewMismatch)
        ));
    }
    let reviewed = plan.review(plan.digest()).unwrap();
    for target in [
        other,
        serial,
        Target {
            mask: 0x0701,
            ..TARGET
        },
        Target {
            application: [0; 5],
            ..TARGET
        },
    ] {
        assert!(matches!(
            reviewed.simulation_steps(target),
            Err(PlanError::Identity)
        ));
    }
    let steps = reviewed.simulation_steps(TARGET).unwrap();
    assert_eq!(steps.len(), 54);
    assert!(matches!(steps[0], Step::Connect));
    assert!(matches!(
        steps[9],
        Step::Property {
            object: 3,
            pid: 13,
            ..
        }
    ));
    assert!(matches!(
        steps[16],
        Step::EnableVerifyMode(VerifyMode::Running)
    ));
    assert!(matches!(
        steps[50..],
        [
            Step::Restart,
            Step::Disconnect,
            Step::Retire,
            Step::CheckPostconditions
        ]
    ));
    let events: Vec<_> = steps
        .iter()
        .filter_map(|step| match step {
            Step::Load { object, event } => Some((*object, *event)),
            _ => None,
        })
        .collect();
    use Event::*;
    assert_eq!(
        events,
        [
            (1, Unload),
            (2, Unload),
            (3, Unload),
            (1, Start),
            (1, Complete),
            (2, Start),
            (2, Complete),
            (3, Start),
            (3, Complete)
        ]
    );
    let memory: Vec<_> = steps
        .iter()
        .filter_map(|step| match step {
            Step::Memory { address, data } => Some((*address, data.as_slice())),
            _ => None,
        })
        .collect();
    assert_eq!(memory.len(), 20);
    assert!(
        memory[0] == (0x4000, &[2][..])
            && memory[1] == (0x4003, &[10, 3][..])
            && memory[2] == (0x4201, &[1, 1, 0][..])
    );
    for (blocks, start, len, hash) in [
        (
            &memory[3..10],
            0x4400,
            364,
            "0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81",
        ),
        (
            &memory[10..],
            0x456c,
            498,
            "9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719",
        ),
    ] {
        let mut data = vec![];
        for &(address, block) in blocks {
            assert_eq!(address, start + data.len() as u16);
            assert_eq!(block.len(), 52.min(len - data.len()));
            data.extend_from_slice(block);
        }
        assert_eq!(data.len(), len);
        assert_eq!(sha256(&data), hash);
    }
    let mut secure = switch(3);
    secure.secure_required = true;
    assert!(matches!(
        build(&archive, TARGET, 3, &secure, &cancel),
        Err(PlanError::Association(_))
    ));
    assert!(matches!(
        build(&archive, TARGET, 4, &switch(3), &cancel),
        Err(PlanError::Parameter(_))
    ));
}

#[test]
fn verify_modes_preserve_the_stopped_bit_when_enabling_bit_two() {
    const RUNNING: (u8, u8) = (VerifyMode::Running.before(), VerifyMode::Running.enabled());
    const STOPPED: (u8, u8) = (VerifyMode::Stopped.before(), VerifyMode::Stopped.enabled());
    assert_eq!(RUNNING, (0, 4));
    assert_eq!(STOPPED, (1, 5));
}

#[test]
#[ignore = "requires the private registered archive"]
fn registered_stopped_plan_changes_only_the_two_post_allocation_control_steps() {
    let archive = std::fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
    let cancel = AtomicBool::new(false);
    let binding = switch(3);
    let running = build(&archive, TARGET, 3, &binding, &cancel).unwrap();
    let stopped = build_stopped(&archive, TARGET, 3, &binding, &cancel).unwrap();
    assert_eq!(
        running.digest(),
        "48be7bef180d86b3863e9d0a89732375e01273054117522101cfb9913eeb0cec"
    );
    // Independent oracle: change only the two exact lines of the historical preview.
    assert_eq!(
        stopped.digest(),
        "6efe457875634bcf206d5d837329532a383c8d83d3a47e22b3bde9b0987bc303"
    );
    assert_eq!(stopped.digest(), sha256(stopped.preview().as_bytes()));
    assert_ne!(running.digest(), stopped.digest());
    assert!(matches!(
        stopped.review(running.digest()),
        Err(PlanError::ReviewMismatch)
    ));
    assert!(matches!(
        running.review(stopped.digest()),
        Err(PlanError::ReviewMismatch)
    ));
    let reviewed_running = running.review(running.digest()).unwrap();
    let reviewed_stopped = stopped.review(stopped.digest()).unwrap();
    let running_steps = reviewed_running.simulation_steps(TARGET).unwrap();
    let stopped_steps = reviewed_stopped.simulation_steps(TARGET).unwrap();
    assert_eq!(running_steps.len(), 54);
    assert_eq!(running_steps.len(), stopped_steps.len());
    assert!(matches!(
        running_steps[14],
        Step::Allocate { start: 0x4000, .. }
    ));
    for (index, (before, after)) in running_steps.iter().zip(stopped_steps).enumerate() {
        if index == 15 {
            assert!(
                matches!(before, Step::Property { object: 0, pid: 14, expected } if expected == &[0])
            );
            assert!(
                matches!(after, Step::Property { object: 0, pid: 14, expected } if expected == &[1])
            );
        } else if index == 16 {
            assert!(matches!(
                before,
                Step::EnableVerifyMode(VerifyMode::Running)
            ));
            assert!(matches!(after, Step::EnableVerifyMode(VerifyMode::Stopped)));
        } else {
            assert!(before == after, "unexpected change at step {index}");
        }
    }

    // Synthetic, loaded Before data allows the unchanged proposal API to render
    // both physical previews without representing hardware evidence or approval.
    let data = [
        vec![0; 1],
        vec![0; 2],
        vec![0; 3],
        vec![0; 364],
        vec![0; 498],
    ];
    let spans: [ReadbackSpan<'_>; 5] = std::array::from_fn(|index| ReadbackSpan {
        address: [0x4000, 0x4003, 0x4201, 0x4400, 0x456c][index],
        data: &data[index],
    });
    let before = Readback {
        target: TARGET,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &spans,
    };
    let scope = ProposalScope {
        operation_id: [1; 16],
        gateway: "192.168.2.10:3671".parse().unwrap(),
        direct_line_confirmed: true,
        installed_firmware: "test-1.0",
        firmware_record_sha256: [5; 32],
        effects_record_sha256: [2; 32],
        recovery_record_sha256: [3; 32],
        expires_at_utc_seconds: 200,
    };
    let running_device = reviewed_running
        .propose_device_replacement(scope, &before, 100)
        .unwrap();
    let stopped_device = reviewed_stopped
        .propose_device_replacement(scope, &before, 100)
        .unwrap();
    let device_preview = |record: &str| {
        record[record.find("glass_lite_plan.v2 physical_device").unwrap()..].to_owned()
    };
    assert_ne!(running_device.digest(), stopped_device.digest());
    for (before, after) in [
        (running.preview().to_owned(), stopped.preview().to_owned()),
        (
            device_preview(running_device.private_record()),
            device_preview(stopped_device.private_record()),
        ),
    ] {
        assert_eq!(before.lines().count(), 58);
        assert_eq!(after.lines().count(), 58);
        for (index, (old, new)) in before.lines().zip(after.lines()).enumerate() {
            match index {
                19 => {
                    assert_eq!(old, "15 read object=0 pid=14 index=1 count=1 expect=00");
                    assert_eq!(new, "15 read object=0 pid=14 index=1 count=1 expect=01");
                }
                20 => {
                    assert_eq!(
                        old,
                        "16 write object=0 pid=14 index=1 count=1 data=04 expect=04"
                    );
                    assert_eq!(
                        new,
                        "16 write object=0 pid=14 index=1 count=1 data=05 expect=05"
                    );
                }
                _ => assert_eq!(old, new, "unexpected preview change at line {index}"),
            }
        }
    }

    for expected in [&running, &stopped] {
        let pinned =
            build_pinned(&archive, TARGET, 3, &binding, &cancel, expected.digest()).unwrap();
        assert_eq!(pinned.digest(), expected.digest());
        assert!(pinned.preview() == expected.preview());
    }
    assert!(matches!(
        build_pinned(&archive, TARGET, 3, &binding, &cancel, &"00".repeat(32)),
        Err(PlanError::ReviewMismatch)
    ));
}
