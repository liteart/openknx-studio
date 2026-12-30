// SPDX-License-Identifier: Apache-2.0
//! One explicitly requested local preservation. No service or connection mode.
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_failed_preservation};

    let arguments = std::env::args_os().skip(1).take(6).collect();
    let record = match run_failed_preservation(arguments) {
        Ok(receipt) => receipt,
        Err(reason) => {
            let message = match reason {
                PlacementFailure::Uncertain | PlacementFailure::Partial => {
                    "failed_archive.uncertain: Preserve all state. Do not retry or start a service."
                }
                _ => "failed_archive.refused: The expired diagnostic archive was refused.",
            };
            let _ = writeln!(std::io::stderr().lock(), "{message} ({reason:?})");
            return ExitCode::FAILURE;
        }
    };
    let mut out = std::io::stdout().lock();
    if writeln!(out,
        "archived=true\ndiagnostic=failed\nauthorization=false\nfiles_sha256={}\nevidence_sha256={}\nclosed_sha256={}",
        record.files_sha256, record.evidence_sha256, record.closed_sha256
    ).and_then(|_| out.flush()).is_err() {
        let _ = writeln!(
            std::io::stderr().lock(),
            "failed_archive.uncertain: Preservation may have completed. Reconcile the store and do not retry."
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
