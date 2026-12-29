// SPDX-License-Identifier: Apache-2.0
//! No service launch, approval, connection command or cleanup.
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_diagnostic_archive};

    let args = std::env::args_os().skip(1).take(6).collect();
    let receipt = match run_diagnostic_archive(args) {
        Ok(result) => result,
        Err(reason) => {
            let message = if reason == PlacementFailure::Uncertain {
                "diagnostic_archive.uncertain: Preservation could not be confirmed. Do not retry or start a service."
            } else {
                "diagnostic_archive.refused: The diagnostic record or requested operation was refused."
            };
            let _ = writeln!(std::io::stderr().lock(), "{message} ({reason:?})");
            return ExitCode::FAILURE;
        }
    };
    let mut out = std::io::stdout().lock();
    if writeln!(
        out,
        "archived={}\ndiagnostic_sha256={}\nproposal_sha256={}",
        receipt.archived, receipt.diagnostic_sha256, receipt.proposal_sha256
    )
    .and_then(|_| out.flush())
    .is_err()
    {
        let _ = writeln!(
            std::io::stderr().lock(),
            "diagnostic_archive.output_failed: The receipt is unavailable. Reconcile the endpoint before continuing."
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
