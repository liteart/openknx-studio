// SPDX-License-Identifier: Apache-2.0
//! Ordinary-account, read-only expired pair comparison. No live mode.
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_expired_pair};
    let receipt = match run_expired_pair(std::env::args_os().skip(1).take(4).collect()) {
        Ok(receipt) => receipt,
        Err(reason) => {
            let _ = writeln!(
                std::io::stderr().lock(),
                "expired_pair.refused: The expired diagnostic pair could not be verified. ({reason:?})"
            );
            return ExitCode::FAILURE;
        }
    };
    let mut output = std::io::stdout().lock();
    if writeln!(output,
        "files_sha256={}\nproposal_sha256={}\ndiagnostic_sha256={}\nrecorded_pair_sha256={}\nauthorization=false",
        receipt.files_sha256, receipt.proposal_sha256, receipt.diagnostic_sha256, receipt.recorded_pair_sha256,
    ).and_then(|_| output.flush()).is_err() {
        let reason = PlacementFailure::Uncertain;
        let _ = writeln!(std::io::stderr().lock(), "expired_pair.refused: The expired diagnostic pair could not be verified. ({reason:?})");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
