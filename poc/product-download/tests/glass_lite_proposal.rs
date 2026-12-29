//! Offline only. The example addresses and record IDs are synthetic.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::glass_lite_plan::{
    ProposalError, ProposalScope, Readback, ReadbackError, ReadbackLoadState, ReadbackSpan, Target,
    build,
};
use knx_selected_product_parser::{GlassLiteBinding, sha256};
use sha2::{Digest, Sha256};
use std::sync::atomic::AtomicBool;

#[test]
fn proposal_errors_have_distinct_keys_and_fallbacks() {
    let mut keys = std::collections::BTreeSet::new();
    for error in [
        ProposalError::Scope,
        ProposalError::Expired,
        ProposalError::UnstableStart,
        ProposalError::AlreadyMatching,
        ProposalError::Changed,
        ProposalError::Evidence,
        ProposalError::Readback(ReadbackError::Identity),
    ] {
        assert!(keys.insert(error.key()));
        assert!(!error.english_fallback().is_empty());
        assert!(error.to_string().contains(error.english_fallback()));
    }
}

#[test]
#[ignore = "requires the private registered archive"]
fn proposal_requires_a_stable_different_before_image_and_identical_operation() {
    let archive = std::fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
    let target = Target {
        address: 0x1101,
        serial: [0, 0x83, 1, 2, 3, 4],
        mask: 0x0705,
        application: [0, 0x83, 0, 0x90, 0x13],
        secure_required: false,
    };
    let make = |sub| {
        build(
            &archive,
            target,
            3,
            &GlassLiteBinding {
                object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
                object_number: 0,
                group_address: GroupAddress::try_new(1, 2, sub).unwrap(),
                dpt: DptType::Switch,
                secure_required: false,
            },
            &AtomicBool::new(false),
        )
        .unwrap()
    };
    let plan = make(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut regions = [
        ReadbackSpan {
            address: 0x4000,
            data: &[1],
        },
        ReadbackSpan {
            address: 0x4003,
            data: &[0; 2],
        },
        ReadbackSpan {
            address: 0x4201,
            data: &[0; 3],
        },
        ReadbackSpan {
            address: 0x4400,
            data: &[0; 364],
        },
        ReadbackSpan {
            address: 0x456c,
            data: &[0; 498],
        },
    ];
    let mut evidence = Readback {
        target,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &regions,
    };
    let scope = ProposalScope {
        operation_id: [1; 16],
        gateway: "192.0.2.10:3671".parse().unwrap(),
        direct_line_confirmed: true,
        installed_firmware: "test-1.0",
        firmware_record_sha256: [5; 32],
        effects_record_sha256: [2; 32],
        recovery_record_sha256: [3; 32],
        expires_at_utc_seconds: 200,
    };
    let proposal = reviewed.propose_replacement(scope, &evidence, 100).unwrap();
    let effects = "Temporary loss of blind control.\n";
    let recovery = "Use the operator's current project.\nCheck the original links.\n";
    let with_text = |effects: &str, recovery: &str| {
        reviewed
            .propose_replacement(
                ProposalScope {
                    effects_record_sha256: Sha256::digest(effects.as_bytes()).into(),
                    recovery_record_sha256: Sha256::digest(recovery.as_bytes()).into(),
                    ..scope
                },
                &evidence,
                100,
            )
            .unwrap()
    };
    let bound = with_text(effects, recovery);
    let view = bound.operator_review(effects, recovery).unwrap();
    assert!(std::ptr::eq(view.proposal(), &bound));
    assert!(view.effects() == effects && view.recovery() == recovery);
    for (first, second) in [
        (recovery, effects),
        (effects.trim(), recovery),
        (effects, recovery.trim()),
    ] {
        assert!(matches!(
            bound.operator_review(first, second),
            Err(ProposalError::Evidence)
        ));
    }
    for invalid in ["", "  \n", "x\0", "a\u{202e}b", &"x".repeat(8193)] {
        assert!(matches!(
            with_text(invalid, recovery).operator_review(invalid, recovery),
            Err(ProposalError::Evidence)
        ));
        assert!(matches!(
            with_text(effects, invalid).operator_review(effects, invalid),
            Err(ProposalError::Evidence)
        ));
    }
    let limit = "x".repeat(8192);
    assert!(
        with_text(&limit, recovery)
            .operator_review(&limit, recovery)
            .is_ok()
    );
    let record = proposal.private_record();
    assert_eq!(proposal.digest(), sha256(record.as_bytes()));
    assert!(record.ends_with(plan.preview()) && record.contains(plan.digest()));
    assert!(record.contains("group=1/2/3 ") && record.contains("target=1.1.1 "));
    assert!(record.contains(&format!(
        "\ninstalled_firmware=test-1.0 firmware_record_sha256={}\n",
        "05".repeat(32)
    )));
    for version in ["", "unknown", "1 2", "1\n2", "1\u{202e}", &"1".repeat(33)] {
        let invalid = ProposalScope {
            installed_firmware: version,
            ..scope
        };
        assert!(matches!(
            reviewed.propose_replacement(invalid, &evidence, 100),
            Err(ProposalError::Scope)
        ));
    }
    assert!(proposal.recheck(&reviewed, scope, &evidence, 199).is_ok());
    assert_eq!(
        proposal.recheck(&reviewed, scope, &evidence, 200),
        Err(ProposalError::Expired)
    );
    for bad in [
        ProposalScope {
            firmware_record_sha256: [0; 32],
            ..scope
        },
        ProposalScope {
            gateway: "0.0.0.0:3671".parse().unwrap(),
            ..scope
        },
        ProposalScope {
            gateway: "224.0.23.12:3671".parse().unwrap(),
            ..scope
        },
        ProposalScope {
            gateway: "192.0.2.10:0".parse().unwrap(),
            ..scope
        },
        ProposalScope {
            operation_id: [0; 16],
            ..scope
        },
        ProposalScope {
            direct_line_confirmed: false,
            ..scope
        },
        ProposalScope {
            effects_record_sha256: [0; 32],
            ..scope
        },
        ProposalScope {
            recovery_record_sha256: [0; 32],
            ..scope
        },
    ] {
        assert_eq!(
            proposal.recheck(&reviewed, bad, &evidence, 101),
            Err(ProposalError::Scope)
        );
    }
    for changed in [
        ProposalScope {
            installed_firmware: "test-1.1",
            ..scope
        },
        ProposalScope {
            firmware_record_sha256: [6; 32],
            ..scope
        },
        ProposalScope {
            gateway: "192.0.2.11:3671".parse().unwrap(),
            ..scope
        },
        ProposalScope {
            operation_id: [2; 16],
            ..scope
        },
        ProposalScope {
            expires_at_utc_seconds: 201,
            ..scope
        },
        ProposalScope {
            effects_record_sha256: [4; 32],
            ..scope
        },
        ProposalScope {
            recovery_record_sha256: [4; 32],
            ..scope
        },
    ] {
        assert_eq!(
            proposal.recheck(&reviewed, changed, &evidence, 101),
            Err(ProposalError::Changed)
        );
    }
    // Same immutable intent and Before, with a separate purpose-bound digest.
    let device_scope = ProposalScope {
        gateway: "192.168.2.10:3671".parse().unwrap(),
        ..scope
    };
    let device = reviewed
        .propose_device_replacement(device_scope, &evidence, 100)
        .unwrap();
    let legacy_private = reviewed
        .propose_replacement(device_scope, &evidence, 100)
        .unwrap();
    assert!(device.is_device_replacement());
    assert!(!legacy_private.is_device_replacement());
    assert_ne!(device.digest(), legacy_private.digest());
    assert_eq!(device.digest(), sha256(device.private_record().as_bytes()));
    assert_eq!(
        device.private_record().lines().next().unwrap(),
        format!(
            "glass_lite_replacement.v2 physical_device id={} expires_utc_seconds=200",
            "01".repeat(16)
        )
    );
    assert_eq!(
        legacy_private.private_record().lines().next().unwrap(),
        format!(
            "glass_lite_replacement.v1 proposal_only id={} expires_utc_seconds=200",
            "01".repeat(16)
        )
    );
    let common = legacy_private
        .private_record()
        .split_once('\n')
        .unwrap()
        .1
        .strip_suffix(plan.preview())
        .unwrap();
    let device_common = device
        .private_record()
        .split_once('\n')
        .unwrap()
        .1
        .split_once("risks=")
        .unwrap()
        .0;
    assert_eq!(common, device_common);
    assert!(
        device
            .private_record()
            .contains(&format!("\nplan_sha256={}\n", plan.digest()))
    );
    assert!(device.private_record().contains("risks=loss_of_existing_functions device_restart=true automatic_retry=false automatic_rollback=false quarantine_on_uncertainty=true\n"));
    assert!(device.private_record().contains("approval_required=true access_established=false authorization=external_once required_level=0 recovery=operator_ets_only\n"));
    assert!(
        device
            .private_record()
            .contains("\nglass_lite_plan.v2 physical_device fork=")
    );
    assert!(
        device
            .private_record()
            .contains("\n03 authorize_once external_input required_level=0\n")
    );
    assert!(
        !device.private_record().contains("offline_only")
            && !device.private_record().contains("simulator_level")
    );
    let device_steps = device
        .device_steps(&reviewed, device_scope, &evidence, 199)
        .unwrap();
    assert!(std::ptr::eq(
        device_steps,
        reviewed.simulation_steps(target).unwrap()
    ));
    assert!(matches!(
        legacy_private.device_steps(&reviewed, device_scope, &evidence, 101),
        Err(ProposalError::Scope)
    ));
    assert!(
        device
            .recheck(&reviewed, device_scope, &evidence, 199)
            .is_ok()
    );
    assert!(matches!(
        device.device_steps(&reviewed, device_scope, &evidence, 200),
        Err(ProposalError::Expired)
    ));
    assert!(matches!(
        device.device_steps(
            &reviewed,
            ProposalScope {
                installed_firmware: "test-1.1",
                ..device_scope
            },
            &evidence,
            101
        ),
        Err(ProposalError::Changed)
    ));
    for gateway in [
        "127.0.0.1:3671",
        "192.0.2.10:3671",
        "172.32.1.1:3671",
        "192.168.2.10:3672",
    ] {
        let invalid = ProposalScope {
            gateway: gateway.parse().unwrap(),
            ..device_scope
        };
        assert!(matches!(
            reviewed.propose_device_replacement(invalid, &evidence, 100),
            Err(ProposalError::Scope)
        ));
        assert!(matches!(
            device.device_steps(&reviewed, invalid, &evidence, 101),
            Err(ProposalError::Scope)
        ));
    }
    assert!(matches!(
        device.recheck(
            &reviewed,
            ProposalScope {
                direct_line_confirmed: false,
                ..device_scope
            },
            &evidence,
            101
        ),
        Err(ProposalError::Scope)
    ));
    let two = build(
        &archive,
        target,
        2,
        &GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
            object_number: 0,
            group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
            dpt: DptType::Switch,
            secure_required: false,
        },
        &AtomicBool::new(false),
    )
    .unwrap();
    let two_reviewed = two.review(two.digest()).unwrap();
    assert!(
        two_reviewed
            .propose_replacement(device_scope, &evidence, 100)
            .is_ok()
    );
    assert!(matches!(
        two_reviewed.propose_device_replacement(device_scope, &evidence, 100),
        Err(ProposalError::Scope)
    ));
    assert!(matches!(
        device.device_steps(&two_reviewed, device_scope, &evidence, 101),
        Err(ProposalError::Scope)
    ));
    let mut changed_regions = regions;
    changed_regions[0].data = &[2];
    let changed = Readback {
        spans: &changed_regions,
        ..evidence
    };
    assert!(matches!(
        device.recheck(&reviewed, device_scope, &changed, 101),
        Err(ProposalError::Changed)
    ));
    let missing = Readback {
        spans: &regions[..4],
        ..evidence
    };
    assert!(matches!(
        device.recheck(&reviewed, device_scope, &missing, 101),
        Err(ProposalError::Readback(ReadbackError::SpanLayout))
    ));
    let mut altered_target = target;
    altered_target.serial[5] ^= 1;
    assert!(matches!(
        device.recheck(
            &reviewed,
            device_scope,
            &Readback {
                target: altered_target,
                ..evidence
            },
            101
        ),
        Err(ProposalError::Readback(ReadbackError::Identity))
    ));
    assert!(matches!(
        device.recheck(
            &reviewed,
            device_scope,
            &Readback {
                load_states: [ReadbackLoadState::Loading; 3],
                ..evidence
            },
            101
        ),
        Err(ProposalError::UnstableStart)
    ));
    let mut image: [Vec<u8>; 5] = std::array::from_fn(|index| vec![0; regions[index].data.len()]);
    for step in device_steps {
        if let knx_selected_product_parser::glass_lite_plan::Step::Memory { address, data } = step {
            let index = regions
                .iter()
                .position(|span| {
                    *address >= span.address
                        && usize::from(*address - span.address) < span.data.len()
                })
                .unwrap();
            let offset = usize::from(*address - regions[index].address);
            image[index][offset..offset + data.len()].copy_from_slice(data);
        }
    }
    let matching_spans: [ReadbackSpan<'_>; 5] = std::array::from_fn(|index| ReadbackSpan {
        address: regions[index].address,
        data: &image[index],
    });
    let matching = Readback {
        spans: &matching_spans,
        ..evidence
    };
    assert!(matches!(
        reviewed.propose_device_replacement(device_scope, &matching, 101),
        Err(ProposalError::AlreadyMatching)
    ));
    assert!(matches!(
        device.device_steps(&reviewed, device_scope, &matching, 101),
        Err(ProposalError::AlreadyMatching)
    ));
    let other = make(4);
    assert_eq!(
        proposal.recheck(
            &other.review(other.digest()).unwrap(),
            scope,
            &evidence,
            101
        ),
        Err(ProposalError::Changed)
    );
    evidence.load_states[0] = ReadbackLoadState::Loading;
    assert_eq!(
        proposal.recheck(&reviewed, scope, &evidence, 101),
        Err(ProposalError::UnstableStart)
    );
    regions[0].data = &[2];
    let different = Readback {
        target,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &regions,
    };
    assert_eq!(
        proposal.recheck(&reviewed, scope, &different, 101),
        Err(ProposalError::Changed)
    );
}
