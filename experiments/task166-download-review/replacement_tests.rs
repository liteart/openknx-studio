// SPDX-License-Identifier: Apache-2.0
// Included only in a temporary copy of root_passkey::tests.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GlassLiteBinding,
    glass_lite_plan::{
        DownloadProposal, ProposalScope, Readback, ReadbackLoadState, ReadbackSpan, Target, build,
    },
};

fn replacement(group: u8) -> DownloadProposal {
    use std::{io::Read, sync::atomic::AtomicBool};
    let mut archive = Vec::new();
    std::fs::File::open(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap())
        .unwrap()
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut archive)
        .unwrap();
    let target = Target {
        address: 0x1101,
        mask: 0x0705,
        serial: [0, 0x83, 1, 2, 3, 4],
        application: [0, 0x83, 0, 0x90, 0x13],
        secure_required: false,
    };
    let plan = build(
        &archive,
        target,
        3,
        &GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
            object_number: 0,
            group_address: GroupAddress::try_new(1, 2, group).unwrap(),
            dpt: DptType::Switch,
            secure_required: false,
        },
        &AtomicBool::new(false),
    )
    .unwrap();
    let spans = [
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
    let before = Readback {
        target,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &spans,
    };
    let scope = ProposalScope {
        operation_id: [1; 16],
        gateway: "192.0.2.5:3671".parse().unwrap(),
        direct_line_confirmed: true,
        effects_record_sha256: [2; 32],
        recovery_record_sha256: [3; 32],
        expires_at_utc_seconds: 150,
    };
    plan.review(plan.digest())
        .unwrap()
        .propose_replacement(scope, &before, 100)
        .unwrap()
}

#[test]
fn verified_replacement_corresponds_to_exact_display_without_authority() {
    let proposal = replacement(3);
    let (mut verifier, mut authenticator) = verifier_fixture();
    let options = verifier.begin_replacement(&proposal, 100).unwrap();
    let response = sign(&mut authenticator, options);
    let observation = verifier
        .finish_replacement(&proposal, &response, 101)
        .unwrap();
    assert!(!observation.physical_authorization());
    assert!(observation.credential_update_pending());
    let digest: [u8; 32] = Sha256::digest(proposal.private_record().as_bytes()).into();
    assert_eq!(observation.plan_digest(), digest);
    let hex_digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex_digest, proposal.digest());
    assert_eq!(
        verifier
            .finish_replacement(&proposal, &response, 102)
            .unwrap_err(),
        Error::ChallengeUnavailable
    );
}

#[test]
fn replacement_cross_use_changes_expiry_and_missing_verification_consume_the_challenge() {
    let plan = replacement(3);
    let other = replacement(4);
    let property = ConfiguredPlan::new(input()).unwrap();
    for case in 0..6 {
        let (mut verifier, mut authenticator) = verifier_fixture();
        let mut options = if case == 0 {
            verifier.begin(&property, 100)
        } else {
            verifier.begin_replacement(&plan, 100)
        }
        .unwrap();
        if case == 4 {
            options.public_key.user_verification = serde_json::from_str("\"discouraged\"").unwrap();
        }
        let response = sign(&mut authenticator, options);
        let result = match case {
            1 => verifier.finish(&property, &response, 101),
            2 => verifier.finish_replacement(&other, &response, 101),
            3 => verifier.finish_replacement(&plan, &response, 150),
            5 => verifier.finish_replacement(&plan, &response, 99),
            _ => verifier.finish_replacement(&plan, &response, 101),
        };
        let expected = match case {
            3 => Error::Expired,
            4 => Error::VerificationFailed,
            5 => Error::InvalidTime,
            _ => Error::PlanMismatch,
        };
        assert_eq!(result.unwrap_err(), expected);
        assert_eq!(
            verifier
                .finish_replacement(&plan, &response, 101)
                .unwrap_err(),
            Error::ChallengeUnavailable
        );
    }
}

#[test]
fn same_digest_different_operation_is_not_interchangeable() {
    let (mut verifier, mut authenticator) = verifier_fixture();
    let property = ConfiguredPlan::new(input()).unwrap();
    let mut other = CeremonySubject::property(&property);
    other.kind = "glass_lite_replacement.v1";
    let options = verifier.begin_subject(other, 100).unwrap();
    let response = sign(&mut authenticator, options);
    assert_eq!(
        verifier.finish(&property, &response, 101).unwrap_err(),
        Error::PlanMismatch
    );
}
