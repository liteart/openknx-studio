// SPDX-License-Identifier: Apache-2.0
//! Explicit preservation of one previously compared and expired diagnostic.
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_unused_preservation};

    let arguments = std::env::args_os().skip(1).take(7).collect();
    let record = match run_unused_preservation(arguments) {
        Ok(receipt) => receipt,
        Err(reason) => {
            let message = match reason {
                PlacementFailure::Uncertain | PlacementFailure::Partial => {
                    "unused_archive.uncertain: Preserve all state. Do not retry or start a service."
                }
                _ => "unused_archive.refused: The expired review could not be preserved.",
            };
            let _ = writeln!(std::io::stderr().lock(), "{message} ({reason:?})");
            return ExitCode::FAILURE;
        }
    };
    let mut out = std::io::stdout().lock();
    if writeln!(out,
        "archived=true\ndiagnostic=unused\nauthorization=false\nfiles_sha256={}\nproposal_sha256={}\ndiagnostic_sha256={}\nrecorded_pair_sha256={}",
        record.files_sha256, record.proposal_sha256, record.diagnostic_sha256, record.recorded_pair_sha256
    ).and_then(|_| out.flush()).is_err() {
        let _ = writeln!(
            std::io::stderr().lock(),
            "unused_archive.uncertain: Preservation may have completed. Reconcile the store and do not retry."
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
