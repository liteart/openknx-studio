// SPDX-License-Identifier: Apache-2.0
// Included only in a temporary copy of root_passkey::tests.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GlassLiteBinding,
    glass_lite_plan::{
        DownloadProposal, Plan, ProposalScope, Readback, ReadbackLoadState, ReadbackSpan, Target,
        build,
    },
};

const REPLACEMENT_TARGET: Target = Target {
    address: 0x1101,
    mask: 0x0705,
    serial: [0, 0x83, 1, 2, 3, 4],
    application: [0, 0x83, 0, 0x90, 0x13],
    secure_required: false,
};

fn replacement_plan(group: u8) -> Plan {
    replacement_control_plan(group, false)
}

fn replacement_control_plan(group: u8, stopped: bool) -> Plan {
    use std::{io::Read, sync::atomic::AtomicBool};
    let mut archive = Vec::new();
    std::fs::File::open(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap())
        .unwrap()
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut archive)
        .unwrap();
    let compile = if stopped {
        knx_selected_product_parser::glass_lite_plan::build_stopped
    } else {
        build
    };
    compile(
        &archive,
        REPLACEMENT_TARGET,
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
    .unwrap()
}

fn replacement_start() -> Readback<'static> {
    const SPANS: [ReadbackSpan; 5] = [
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
    Readback {
        target: REPLACEMENT_TARGET,
        load_states: [ReadbackLoadState::Loaded; 3],
        spans: &SPANS,
    }
}

const TEST_EFFECTS: &str = "Synthetic temporary replacement. All former links are removed.\n";
const TEST_RECOVERY: &str = "Synthetic manual restoration and verification.\n";

fn replacement_scope() -> ProposalScope<'static> {
    ProposalScope {
        operation_id: [1; 16],
        gateway: "192.0.2.5:3671".parse().unwrap(),
        direct_line_confirmed: true,
        installed_firmware: "test-1.0",
        firmware_record_sha256: Sha256::digest(b"Synthetic firmware observation").into(),
        effects_record_sha256: Sha256::digest(TEST_EFFECTS.as_bytes()).into(),
        recovery_record_sha256: Sha256::digest(TEST_RECOVERY.as_bytes()).into(),
        expires_at_utc_seconds: 150,
    }
}

fn replacement(group: u8) -> DownloadProposal {
    let plan = replacement_plan(group);
    plan.review(plan.digest())
        .unwrap()
        .propose_replacement(replacement_scope(), &replacement_start(), 100)
        .unwrap()
}

#[test]
fn changed_firmware_evidence_invalidates_the_pending_replacement() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let original = replacement(3);
    let scope = replacement_scope();
    for changed in [
        ProposalScope {
            installed_firmware: "test-1.1",
            ..scope
        },
        ProposalScope {
            firmware_record_sha256: [7; 32],
            ..scope
        },
    ] {
        let other = reviewed
            .propose_replacement(changed, &replacement_start(), 100)
            .unwrap();
        let (mut verifier, mut authenticator) = verifier_fixture();
        let options = verifier.begin_replacement(&original, 100).unwrap();
        let response = sign(&mut authenticator, options);
        assert_eq!(
            verifier
                .finish_replacement(&other, &response, 101)
                .unwrap_err(),
            Error::PlanMismatch
        );
        assert_eq!(
            verifier
                .finish_replacement(&original, &response, 101)
                .unwrap_err(),
            Error::ChallengeUnavailable
        );
    }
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

#[test]
fn replacement_reservation_survives_reopen_and_interruption() {
    let proposal = replacement(3);
    for interrupt in [true, false] {
        let directory = private_journal_directory();
        let path = directory.path().join("verified-assertion.json");
        let (mut verifier, mut authenticator) = verifier_fixture();
        let response = sign(
            &mut authenticator,
            verifier.begin_replacement(&proposal, 100).unwrap(),
        );
        let parent = std::fs::File::open(directory.path()).unwrap();
        let result = verifier.synthetic_replacement(&proposal, &response, 101, &parent, interrupt);
        let original = std::fs::read(&path).unwrap();
        if interrupt {
            assert!(matches!(result, Err(Error::ProtectedLedgerUnavailable)));
            assert!(original.is_empty());
        } else {
            assert!(result.is_ok());
            let json: serde_json::Value = serde_json::from_slice(&original).unwrap();
            assert_eq!(json["schema"], 2);
            assert_eq!(json["replacement"]["kind"], "glass_lite_replacement.v1");
            assert!(
                json["replacement"]["proposal"] == proposal.private_record(),
                "proposal mismatch"
            );
            assert_eq!(
                json["plan_digest"],
                serde_json::json!(Sha256::digest(proposal.private_record()).as_slice())
            );
            assert_eq!(
                json["assertion_sha256"],
                serde_json::json!(Sha256::digest(&response).as_slice())
            );
            assert!(
                json["credential"] == serde_json::to_value(&verifier.credential).unwrap(),
                "credential mismatch"
            );
            assert_eq!(json["verified_at_utc_seconds"], 101);
            assert_eq!(json["expires_at_utc_seconds"], 150);
            assert_eq!(json["physical_authorization"], false);
        }
        assert!(matches!(
            verifier.synthetic_replacement(&proposal, &response, 102, &parent, false),
            Err(Error::ChallengeUnavailable)
        ));
        drop(parent);
        let reopened = std::fs::File::open(directory.path()).unwrap();
        let (mut verifier, mut authenticator) = verifier_fixture();
        let response = sign(
            &mut authenticator,
            verifier.begin_replacement(&proposal, 103).unwrap(),
        );
        assert!(matches!(
            verifier.synthetic_replacement(&proposal, &response, 104, &reopened, false),
            Err(Error::ProtectedLedgerUnavailable)
        ));
        assert!(
            std::fs::read(&path).unwrap() == original,
            "reservation changed"
        );
    }
}

#[test]
fn persisted_replacement_rechecks_current_plan_scope_state_and_both_deadlines() {
    let plan = replacement_plan(3);
    let other = replacement_plan(4);
    let reviewed = plan.review(plan.digest()).unwrap();
    let changed = other.review(other.digest()).unwrap();
    for case in 0..8 {
        let mut scope = replacement_scope();
        if case == 6 {
            scope.expires_at_utc_seconds = 500;
        }
        let mut before = replacement_start();
        let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
        let (mut verifier, mut authenticator) = verifier_fixture();
        let response = sign(
            &mut authenticator,
            verifier.begin_replacement(&proposal, 100).unwrap(),
        );
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let witness = verifier
            .synthetic_replacement(&proposal, &response, 101, &parent, false)
            .unwrap();
        let mut spans = before.spans.to_vec();
        if case == 1 {
            scope.gateway.set_port(3672);
        }
        if case == 2 {
            spans[0].data = &[2];
            before.spans = &spans;
        }
        if case == 7 {
            scope.recovery_record_sha256[0] ^= 1;
        }
        let now = match case {
            4 => 100,
            5 => 150,
            6 => 220,
            _ => 102,
        };
        let result = witness.synthetic_journal(
            if case == 3 { &changed } else { &reviewed },
            scope,
            &before,
            now,
            &parent,
            None,
        );
        assert_eq!(
            result.map(|_| ()).map_err(|e| match e {
                super::replacement::step_journal::JournalError::Review(e) => e,
                _ => panic!("unexpected journal failure"),
            }),
            match case {
                0 => Ok(()),
                4 => Err(Error::InvalidTime),
                5 | 6 => Err(Error::Expired),
                _ => Err(Error::PlanMismatch),
            }
        );
    }
}

#[test]
fn replacement_rejects_monotonic_expiry_or_cancel_before_reservation() {
    let proposal = replacement(3);
    for cancel in [false, true] {
        let (mut verifier, mut authenticator) = verifier_fixture();
        let response = sign(
            &mut authenticator,
            verifier.begin_replacement(&proposal, 100).unwrap(),
        );
        if cancel {
            verifier.cancel();
        } else {
            verifier.pending.as_mut().unwrap().started -= Duration::from_secs(51);
        }
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let result = verifier.synthetic_replacement(&proposal, &response, 101, &parent, false);
        assert_eq!(
            result.err(),
            Some(if cancel {
                Error::ChallengeUnavailable
            } else {
                Error::Expired
            })
        );
        assert!(verifier.pending.is_none());
        assert!(!directory.path().join("verified-assertion.json").exists());
    }
}

#[test]
fn replacement_device_journal_has_its_own_fixed_expiry_and_v1_stays_short() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    for (device, proposal_expiry, expiry) in [(true, 500, 300), (true, 150, 150), (false, 500, 220)]
    {
        for at_expiry in [false, true] {
            let scope = ProposalScope {
                expires_at_utc_seconds: proposal_expiry,
                gateway: "10.18.3.9:3671".parse().unwrap(),
                ..replacement_scope()
            };
            let proposal = if device {
                reviewed.propose_device_replacement(scope, &before, 100)
            } else {
                reviewed.propose_replacement(scope, &before, 100)
            }
            .unwrap();
            let (mut verifier, mut authenticator) = verifier_fixture();
            let options = verifier.begin_replacement(&proposal, 100).unwrap();
            let pending = verifier.pending.as_ref().unwrap();
            let started = pending.started;
            assert_eq!(pending.expires, proposal_expiry.min(220));
            assert_eq!(pending.operational_expiry(), expiry);
            let (authentication, _) = pending.authentication_limits().unwrap();
            assert!(authentication <= pending.started + Duration::from_secs(120));
            let response = sign(&mut authenticator, options);
            let directory = private_journal_directory();
            let parent = std::fs::File::open(directory.path()).unwrap();
            let witness = verifier
                .synthetic_replacement(&proposal, &response, 101, &parent, false)
                .unwrap();
            assert_eq!(
                witness.limits_for_fixture(),
                (started + Duration::from_secs(expiry - 100), expiry)
            );
            let record: serde_json::Value = serde_json::from_slice(
                &std::fs::read(directory.path().join("verified-assertion.json")).unwrap(),
            )
            .unwrap();
            assert_eq!(record["expires_at_utc_seconds"], expiry);
            let now = if at_expiry { expiry } else { expiry - 1 };
            let journal = witness.synthetic_journal(&reviewed, scope, &before, now, &parent, None);
            if at_expiry {
                assert!(matches!(
                    journal,
                    Err(super::replacement::step_journal::JournalError::Review(
                        Error::Expired
                    ))
                ));
                assert!(!directory.path().join("download-steps.jsonl").exists());
            } else {
                drop(journal.unwrap());
                assert_eq!(
                    journal_records(directory.path())[0]["expires_at_utc_seconds"],
                    expiry
                );
            }
        }
    }
}

#[test]
fn replacement_device_authentication_expires_at_120_on_either_clock_before_filing() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = ProposalScope {
        expires_at_utc_seconds: 500,
        gateway: "10.18.3.9:3671".parse().unwrap(),
        ..replacement_scope()
    };
    let proposal = reviewed
        .propose_device_replacement(scope, &before, 100)
        .unwrap();
    for (wall, elapsed, valid) in [(219, 0, true), (220, 0, false), (101, 120, false)] {
        let (mut verifier, mut authenticator) = verifier_fixture();
        let options = verifier.begin_replacement(&proposal, 100).unwrap();
        let response = sign(&mut authenticator, options);
        verifier.pending.as_mut().unwrap().started -= Duration::from_secs(elapsed);
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let result = verifier.synthetic_replacement(&proposal, &response, wall, &parent, false);
        assert_eq!(result.is_ok(), valid);
        if !valid {
            assert!(matches!(result, Err(Error::Expired)));
        }
        assert!(verifier.pending.is_none());
        assert_eq!(
            directory.path().join("verified-assertion.json").exists(),
            valid
        );
    }
}

#[test]
fn device_review_kind_must_match_both_challenge_and_saved_proposal() {
    let plan = replacement_plan(3);
    let reviewed = plan.review(plan.digest()).unwrap();
    let scope = ProposalScope {
        gateway: "10.18.3.9:3671".parse().unwrap(),
        ..replacement_scope()
    };
    let before = replacement_start();
    let device = reviewed
        .propose_device_replacement(scope, &before, 100)
        .unwrap();
    let simulation = reviewed.propose_replacement(scope, &before, 100).unwrap();
    for (proposal, wrong_kind) in [
        (&device, "glass_lite_replacement.v1"),
        (&simulation, "glass_lite_replacement.v2"),
    ] {
        let (mut verifier, mut authenticator) = verifier_fixture();
        let wrong = CeremonySubject {
            kind: wrong_kind,
            digest: Sha256::digest(proposal.private_record().as_bytes()).into(),
            expires: proposal.expires_at_utc_seconds(),
        };
        let response = sign(
            &mut authenticator,
            verifier.begin_replacement(proposal, 100).unwrap(),
        );
        assert_eq!(
            verifier.finish_subject(wrong, &response, 101).unwrap_err(),
            Error::PlanMismatch
        );
        let response = sign(
            &mut authenticator,
            verifier.begin_subject(wrong, 102).unwrap(),
        );
        let result = verifier.finish_subject_with_store(
            wrong,
            Some(proposal.private_record()),
            &response,
            103,
            |_| panic!("a mislabelled proposal must never reach storage"),
        );
        assert_eq!(result.unwrap_err(), Error::PlanMismatch);
    }
}
