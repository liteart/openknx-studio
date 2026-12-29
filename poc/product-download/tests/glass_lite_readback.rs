//! Offline readback comparisons only. No observation in this test is physical.
use knx_selected_product_parser::glass_lite_plan::{ReadbackError, ReadbackOutcome};

#[test]
fn errors_and_outcomes_have_unique_keys_and_english_fallbacks() {
    let mut keys = std::collections::BTreeSet::new();
    for error in [
        ReadbackError::Identity,
        ReadbackError::IncompleteLoadState,
        ReadbackError::SpanLayout,
        ReadbackError::PlanLayout,
    ] {
        assert!(keys.insert(error.key()));
        assert!(!error.english_fallback().is_empty());
        assert_eq!(
            error.to_string(),
            format!("{}: {}", error.key(), error.english_fallback())
        );
    }
    for outcome in [
        ReadbackOutcome::DifferentBefore,
        ReadbackOutcome::AlreadyMatchingBefore,
        ReadbackOutcome::MatchingAfter,
        ReadbackOutcome::MismatchAfter,
    ] {
        assert!(keys.insert(outcome.key()));
        assert!(!outcome.english_fallback().is_empty());
    }
}

#[test]
#[ignore = "requires the private registered archive"]
fn registered_readback_requires_complete_exact_identity_states_and_sparse_spans() {
    use knust::protocol::{GroupAddress, dpt::DptType};
    use knx_selected_product_parser::glass_lite_plan::{
        Readback, ReadbackLoadState, ReadbackMismatch, ReadbackSpan, ReadbackStage, Step, Target,
        build,
    };
    use knx_selected_product_parser::{GlassLiteBinding, sha256};
    let target = Target {
        address: 0x1101,
        serial: [0, 0x83, 1, 2, 3, 4],
        mask: 0x0705,
        application: [0, 0x83, 0, 0x90, 0x13],
        secure_required: false,
    };
    let archive = std::fs::read(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap()).unwrap();
    let plan = build(
        &archive,
        target,
        3,
        &GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
            object_number: 0,
            group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
            dpt: DptType::Switch,
            secure_required: false,
        },
        &std::sync::atomic::AtomicBool::new(false),
    )
    .unwrap();
    let reviewed = plan.review(plan.digest()).unwrap();
    let layout = [
        (0x4000, 1),
        (0x4003, 2),
        (0x4201, 3),
        (0x4400, 364),
        (0x456c, 498),
    ];
    let mut images: [Vec<u8>; 5] = std::array::from_fn(|i| vec![0; layout[i].1]);
    for step in reviewed.simulation_steps(target).unwrap() {
        if let Step::Memory { address, data } = step {
            let i = layout
                .iter()
                .position(|&(base, length)| {
                    *address >= base && usize::from(*address - base) < length
                })
                .unwrap();
            let offset = usize::from(*address - layout[i].0);
            images[i][offset..offset + data.len()].copy_from_slice(data);
        }
    }
    let spans: [_; 5] = std::array::from_fn(|i| ReadbackSpan {
        address: layout[i].0,
        data: &images[i],
    });
    let mut observation = Readback {
        target,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &spans,
    };
    let result = reviewed
        .compare_readback(ReadbackStage::After, &observation)
        .unwrap();
    assert_eq!(result.outcome, ReadbackOutcome::MatchingAfter);
    assert_eq!(result.first_mismatch, None);
    assert_eq!(result.plan_sha256, plan.digest());
    // Independently construct the documented local framing, including sparse addresses.
    let mut frame = b"glass_lite_sparse_image.v1\0".to_vec();
    for (span, &(_, length)) in spans.iter().zip(&layout) {
        frame.extend(span.address.to_be_bytes());
        frame.extend((length as u16).to_be_bytes());
        frame.extend(span.data);
    }
    assert_eq!(result.planned_image_sha256, sha256(&frame));
    assert_eq!(result.observed_image_sha256, sha256(&frame));
    assert_eq!(
        reviewed
            .compare_readback(ReadbackStage::Before, &observation)
            .unwrap()
            .outcome,
        ReadbackOutcome::AlreadyMatchingBefore
    );

    use knx_selected_product_parser::glass_lite_plan::{ProposalError, ProposalScope};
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
    assert!(matches!(
        reviewed.propose_replacement(scope, &observation, 100),
        Err(ProposalError::AlreadyMatching)
    ));

    for changed in [
        Target {
            address: 0x1102,
            ..target
        },
        Target {
            serial: [0, 0x83, 1, 2, 3, 5],
            ..target
        },
        Target {
            mask: 0x0701,
            ..target
        },
        Target {
            application: [0; 5],
            ..target
        },
        Target {
            secure_required: true,
            ..target
        },
    ] {
        observation.target = changed;
        assert_eq!(
            reviewed.compare_readback(ReadbackStage::After, &observation),
            Err(ReadbackError::Identity)
        );
    }
    observation.target = target;
    for i in 0..3 {
        observation.load_states[i] = ReadbackLoadState::Unknown;
        assert_eq!(
            reviewed.compare_readback(ReadbackStage::After, &observation),
            Err(ReadbackError::IncompleteLoadState)
        );
        observation.load_states[i] = ReadbackLoadState::Loaded;
    }
    // Exact span boundaries are required even if the bytes themselves match.
    let compare_spans = |spans: &[ReadbackSpan<'_>]| {
        reviewed.compare_readback(
            ReadbackStage::After,
            &Readback {
                target,
                load_states: [ReadbackLoadState::Loaded; 3],
                spans,
            },
        )
    };
    for i in 0..5 {
        let mut malformed = spans.to_vec();
        malformed.remove(i);
        assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
        let mut malformed = spans.to_vec();
        malformed[i].address += 1;
        assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
        let mut malformed = spans.to_vec();
        malformed[i].data = &spans[i].data[..spans[i].data.len() - 1];
        assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
        let mut malformed = spans.to_vec();
        malformed.insert(i, spans[i]);
        assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
    }
    let mut malformed = spans.to_vec();
    malformed.swap(0, 1);
    assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
    let mut malformed = spans.to_vec();
    malformed[1] = ReadbackSpan {
        address: 0x4001,
        data: &[0, 0],
    };
    assert_eq!(compare_spans(&malformed), Err(ReadbackError::SpanLayout));
    let mut changed = images.clone();
    changed[4][497] ^= 1;
    let changed_spans: [_; 5] = std::array::from_fn(|i| ReadbackSpan {
        address: layout[i].0,
        data: &changed[i],
    });
    observation.spans = &changed_spans;
    let result = reviewed
        .compare_readback(ReadbackStage::Before, &observation)
        .unwrap();
    assert_eq!(result.outcome, ReadbackOutcome::DifferentBefore);
    assert_eq!(
        result.first_mismatch,
        Some(ReadbackMismatch::Memory { address: 0x475d })
    );
    assert_eq!(
        reviewed
            .compare_readback(ReadbackStage::After, &observation)
            .unwrap()
            .outcome,
        ReadbackOutcome::MismatchAfter
    );
}
