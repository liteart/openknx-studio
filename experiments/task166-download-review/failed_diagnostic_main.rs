// SPDX-License-Identifier: Apache-2.0
//! Offline failure comparison only. No service or device operation.
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_failed_diagnostic};

    let arguments = std::env::args_os().skip(1).take(3).collect();
    let receipt = match run_failed_diagnostic(arguments) {
        Ok(receipt) => receipt,
        Err(reason) => {
            let _ = writeln!(
                std::io::stderr().lock(),
                "failed_diagnostic.refused: The failed diagnostic records could not be verified. ({reason:?})"
            );
            return ExitCode::FAILURE;
        }
    };
    let mut output = std::io::stdout().lock();
    if writeln!(
        output,
        "diagnostic=failed\nprotected_state=unknown\nauthorization=false\nevidence_sha256={}\nfiles_sha256={}\nproposal_sha256={}",
        receipt.evidence_sha256, receipt.files_sha256, receipt.proposal_sha256
    )
    .and_then(|_| output.flush())
    .is_err()
    {
        let reason = PlacementFailure::Uncertain;
        let _ = writeln!(
            std::io::stderr().lock(),
            "failed_diagnostic.refused: The failed diagnostic records could not be verified. ({reason:?})"
        );
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
