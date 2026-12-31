// SPDX-License-Identifier: Apache-2.0
// Included only in root_passkey::tests in the isolated offline broker copy.
use super::replacement::step_journal::{JournalError, StepJournal, StepOutcome};
use knx_selected_product_parser::glass_lite_plan::{Event, Step};

fn private_journal_directory() -> tempfile::TempDir {
    use std::os::unix::fs::PermissionsExt;
    tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o700))
        .tempdir_in("/private/tmp")
        .unwrap()
}

fn synthetic_journal<'a>(
    plan: &'a Plan,
    directory: &std::fs::File,
    fail_at: Option<usize>,
) -> Result<StepJournal<'a>, JournalError> {
    let reviewed = plan.review(plan.digest()).unwrap();
    let before = replacement_start();
    let scope = replacement_scope();
    let proposal = reviewed.propose_replacement(scope, &before, 100).unwrap();
    let (mut verifier, mut authenticator) = verifier_fixture();
    let response = sign(
        &mut authenticator,
        verifier.begin_replacement(&proposal, 100).unwrap(),
    );
    let reservation = private_journal_directory();
    let parent = std::fs::File::open(reservation.path()).unwrap();
    verifier
        .synthetic_replacement(&proposal, &response, 101, &parent, false)
        .unwrap()
        .synthetic_journal(&reviewed, scope, &before, 102, directory, fail_at)
}

fn exact_outcome(step: &Step) -> StepOutcome<'_> {
    match step {
        Step::Connect => StepOutcome::Connected,
        Step::Descriptor(mask) => StepOutcome::Descriptor(*mask),
        Step::Property { expected, .. } => StepOutcome::Property(expected),
        Step::AuthorizeOnce => StepOutcome::AuthorizationLevel(0),
        Step::Load { event, .. } => StepOutcome::LoadState(match event {
            Event::Unload => ReadbackLoadState::Unloaded,
            Event::Start => ReadbackLoadState::Loading,
            Event::Complete => ReadbackLoadState::Loaded,
        }),
        Step::Allocate { .. } | Step::Task { .. } => {
            StepOutcome::LoadState(ReadbackLoadState::Loading)
        }
        Step::EnableVerifyMode(mode) => StepOutcome::VerifyMode(match mode {
            knx_selected_product_parser::glass_lite_plan::VerifyMode::Running => &[4],
            knx_selected_product_parser::glass_lite_plan::VerifyMode::Stopped => &[5],
        }),
        Step::Memory { address, data } => StepOutcome::Memory {
            address: *address,
            data,
        },
        Step::Restart => StepOutcome::RestartRetired {
            acknowledged: true,
            disconnected: true,
            seconds: 6,
        },
        _ => panic!("cleanup and postconditions must never be dispatched separately"),
    }
}

fn journal_records(directory: &std::path::Path) -> Vec<serde_json::Value> {
    std::fs::read_to_string(directory.join("download-steps.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

#[test]
fn journal_exact_order_durable_attempts_and_restart_never_claim_device_success() {
    use std::os::unix::fs::PermissionsExt;
    let plan = replacement_plan(3);
    let directory = private_journal_directory();
    let parent = std::fs::File::open(directory.path()).unwrap();
    let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
    assert_eq!(
        std::fs::metadata(directory.path().join("download-steps.jsonl"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );
    for index in 0..51 {
        let attempt = journal.next(104, false).unwrap().unwrap();
        assert_eq!(attempt.index, index);
        let records = journal_records(directory.path());
        let durable = records.last().unwrap();
        assert_eq!(durable["kind"], "attempted");
        assert_eq!(durable["index"], index);
        assert_eq!(
            durable["through_index"],
            if index == 50 { 52 } else { index }
        );
        journal
            .record(index, exact_outcome(attempt.step), 104, false)
            .unwrap();
        if index == 16 {
            journal.confirm_control(&[4], 104, false).unwrap();
        }
    }
    assert!(journal.next(104, false).unwrap().is_none());
    let records = journal_records(directory.path());
    assert_eq!(
        records.iter().filter(|r| r["kind"] == "attempted").count(),
        51
    );
    assert_eq!(
        records.last().unwrap()["kind"],
        "independent_postconditions_pending"
    );
    assert_eq!(records.last().unwrap()["physical_success"], false);
    drop(journal);
    assert!(matches!(
        synthetic_journal(&plan, &parent, None),
        Err(JournalError::Unavailable)
    ));
}

#[test]
fn journal_interruption_reopen_symlink_and_reservation_fail_closed() {
    let plan = replacement_plan(3);
    for mode in 0..3 {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let path = directory.path().join("download-steps.jsonl");
        if mode == 0 {
            let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
            journal.next(103, false).unwrap().unwrap();
            drop(journal); // In-flight intent remains uncertain, never resumed.
        } else if mode == 1 {
            std::fs::write(&path, []).unwrap();
        } else {
            std::os::unix::fs::symlink(directory.path().join("untouched"), &path).unwrap();
        }
        assert!(matches!(
            synthetic_journal(&plan, &parent, None),
            Err(JournalError::Unavailable)
        ));
        assert!(!directory.path().join("untouched").exists());
    }
}

#[test]
fn journal_write_file_sync_parent_sync_failures_never_expose_or_advance() {
    let plan = replacement_plan(3);
    for failure in 0..9 {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let result = synthetic_journal(&plan, &parent, Some(failure));
        if failure < 3 {
            assert!(matches!(result, Err(JournalError::Persistence)));
        } else {
            let mut journal = result.unwrap();
            let attempt = journal.next(103, false);
            if failure < 6 {
                assert!(matches!(attempt, Err(JournalError::Persistence)));
            } else {
                let attempt = attempt.unwrap().unwrap();
                assert_eq!(
                    journal.record(0, exact_outcome(attempt.step), 104, false),
                    Err(JournalError::Persistence)
                );
            }
            assert!(matches!(
                journal.next(104, false),
                Err(JournalError::Stopped)
            ));
            let length = std::fs::metadata(directory.path().join("download-steps.jsonl"))
                .unwrap()
                .len();
            assert_eq!(
                journal.record(0, StepOutcome::Unknown, 104, false),
                Err(JournalError::Stopped)
            );
            assert_eq!(
                std::fs::metadata(directory.path().join("download-steps.jsonl"))
                    .unwrap()
                    .len(),
                length
            );
        }
        assert!(directory.path().join("download-steps.jsonl").exists());
        assert!(matches!(
            synthetic_journal(&plan, &parent, None),
            Err(JournalError::Unavailable)
        ));
    }
}

#[test]
fn journal_wrong_unknown_cancelled_expired_or_rollback_outcomes_are_retained_then_stop() {
    let plan = replacement_plan(3);
    for mode in 0..7 {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
        let attempt = journal.next(103, false).unwrap().unwrap();
        if mode == 6 {
            journal.expire_monotonic();
        }
        let outcome = match mode {
            0 => StepOutcome::Unknown,
            1 => StepOutcome::Failed,
            2 => StepOutcome::Descriptor(0x0705),
            _ => exact_outcome(attempt.step),
        };
        let now = match mode {
            4 => 150,
            5 => 102,
            _ => 104,
        };
        assert_eq!(
            journal.record(0, outcome, now, mode == 3),
            Err(match mode {
                0..=2 => JournalError::InvalidOutcome,
                3 => JournalError::Cancelled,
                4 | 6 => JournalError::Expired,
                5 => JournalError::InvalidTime,
                _ => unreachable!(),
            })
        );
        let records = journal_records(directory.path());
        assert_eq!(records[2]["kind"], "outcome");
        assert_eq!(records[2]["index"], 0);
        assert_eq!(records.last().unwrap()["kind"], "stopped");
        assert!(matches!(
            journal.next(104, false),
            Err(JournalError::Stopped)
        ));
        let length = std::fs::metadata(directory.path().join("download-steps.jsonl"))
            .unwrap()
            .len();
        assert_eq!(
            journal.record(0, StepOutcome::Unknown, 104, false),
            Err(JournalError::Stopped)
        );
        assert_eq!(
            std::fs::metadata(directory.path().join("download-steps.jsonl"))
                .unwrap()
                .len(),
            length
        );
    }
}

#[test]
fn journal_wrong_order_cancel_before_attempt_and_failed_outcome_persistence_stop() {
    let plan = replacement_plan(3);
    for mode in 0..5 {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
        if mode == 4 {
            journal.expire_during_next_persist();
            assert!(matches!(
                journal.next(103, false),
                Err(JournalError::Expired)
            ));
        } else if mode == 0 {
            assert!(matches!(
                journal.next(103, true),
                Err(JournalError::Cancelled)
            ));
        } else {
            journal.next(103, false).unwrap().unwrap();
            if mode == 1 {
                assert!(matches!(
                    journal.next(103, false),
                    Err(JournalError::InvalidOrder)
                ));
            }
            if mode == 2 {
                assert_eq!(
                    journal.record(1, StepOutcome::Connected, 104, false),
                    Err(JournalError::InvalidOrder)
                );
            }
            if mode == 3 {
                journal.fault_after(0);
                assert_eq!(
                    journal.record(0, StepOutcome::Connected, 104, true),
                    Err(JournalError::Persistence)
                );
            }
        }
        assert!(matches!(
            journal.next(104, false),
            Err(JournalError::Stopped)
        ));
        let length = std::fs::metadata(directory.path().join("download-steps.jsonl"))
            .unwrap()
            .len();
        assert_eq!(
            journal.record(0, StepOutcome::Unknown, 104, false),
            Err(JournalError::Stopped)
        );
        assert_eq!(
            std::fs::metadata(directory.path().join("download-steps.jsonl"))
                .unwrap()
                .len(),
            length
        );
    }
    for error in [
        JournalError::Stopped,
        JournalError::InvalidOrder,
        JournalError::InvalidOutcome,
        JournalError::Cancelled,
        JournalError::InvalidTime,
        JournalError::Expired,
        JournalError::HandoffRefused,
    ] {
        assert!(error.key().starts_with("download_journal."));
        assert!(!error.english_fallback().is_empty());
    }
}

#[test]
fn device_header_expiry_and_changed_selection_leave_a_durable_stop() {
    for case in ["expired", "selection", "receipt"] {
        with_execution_binding(true, |fixture, journal| {
            let root = fixture.directory.path();
            let directory = root.join("replacement-execution");
            let path = match case {
                "selection" => Some(root.join("replacement-selection.json")),
                "receipt" => Some(directory.join("replacement-assertion.json")),
                _ => None,
            };
            if let Some(path) = path {
                let mut bytes = std::fs::read(&path).unwrap();
                bytes.push(b'\n');
                std::fs::write(path, bytes).unwrap();
            } else {
                journal.expire_monotonic();
            }
            let error = journal.finish_device_header(review_clock()).unwrap_err();
            let records = journal_records(&directory);
            if case == "receipt" {
                assert!(matches!(error, JournalError::Review(_)));
                assert_eq!(records.len(), 1);
            } else {
                assert!(matches!(
                    (case, &error),
                    ("expired", JournalError::Expired) | ("selection", JournalError::Review(_))
                ));
                assert_eq!(records.len(), 2);
                assert_eq!(records[1]["kind"], "stopped");
                assert_eq!(records[1]["reason"], error.key());
                assert_eq!(records[1]["index"], 0);
            }
            assert!(matches!(
                journal.next(review_clock(), false),
                Err(JournalError::Stopped)
            ));
        });
    }
}

#[test]
fn journal_stopped_control_rejects_crossed_or_partial_observations_before_memory() {
    let plan = replacement_control_plan(3, true);
    for (at, bytes) in [
        (15, &[0][..]),
        (15, &[3]),
        (16, &[4]),
        (16, &[5, 0]),
        (16, &[]),
        (17, &[5]),
    ] {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
        for index in 0..=16 {
            let attempt = journal.next(104, false).unwrap().unwrap();
            let outcome = if index != at {
                exact_outcome(attempt.step)
            } else if index == 15 {
                StepOutcome::Property(bytes)
            } else {
                StepOutcome::VerifyMode(bytes)
            };
            let result = journal.record(index, outcome, 104, false);
            if index == at {
                assert!(matches!(result, Err(JournalError::InvalidOutcome)));
                assert!(journal.next(104, false).is_err());
                break;
            }
            result.unwrap();
        }
        let rows = journal_records(directory.path());
        assert!(
            !rows
                .iter()
                .any(|row| row["kind"] == "attempted" && row["index"] == 17)
        );
        if at == 17 {
            journal.confirm_control(&[5], 104, false).unwrap();
            assert_eq!(journal.next(104, false).unwrap().unwrap().index, 17);
            let rows = journal_records(directory.path());
            assert_eq!(
                rows.last().unwrap()["control_confirmation"]["sha256"],
                knx_selected_product_parser::sha256(&[5])
            );
        } else {
            assert!(
                rows.iter()
                    .any(|row| row["kind"] == "stopped" && row["index"] == at)
            );
        }
    }
}

#[test]
fn journal_first_memory_requires_one_separate_exact_control_confirmation() {
    let plan = replacement_control_plan(3, true);
    for confirmation in [None, Some(&[4][..]), Some(&[5, 0]), Some(&[]), Some(&[5])] {
        let directory = private_journal_directory();
        let parent = std::fs::File::open(directory.path()).unwrap();
        let mut journal = synthetic_journal(&plan, &parent, None).unwrap();
        for index in 0..=16 {
            let attempt = journal.next(104, false).unwrap().unwrap();
            journal
                .record(index, exact_outcome(attempt.step), 104, false)
                .unwrap();
        }
        if let Some(bytes) = confirmation {
            if bytes == [5] {
                journal.confirm_control(bytes, 104, false).unwrap();
                assert!(journal.confirm_control(bytes, 104, false).is_err());
            } else {
                assert!(journal.confirm_control(bytes, 104, false).is_err());
            }
        }
        assert!(journal.next(104, false).is_err());
        let rows = journal_records(directory.path());
        assert!(
            !rows
                .iter()
                .any(|r| r["kind"] == "attempted" && r["index"] == 17)
        );
        assert_eq!(rows.last().unwrap()["kind"], "stopped");
    }
}
