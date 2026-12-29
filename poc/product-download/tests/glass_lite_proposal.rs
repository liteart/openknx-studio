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
