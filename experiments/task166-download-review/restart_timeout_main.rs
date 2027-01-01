// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_restart_timeout_preservation};
    let args = std::env::args_os().skip(1).take(7).collect();
    match run_restart_timeout_preservation(args) {
        Ok(()) => {
            let mut out = std::io::stdout().lock();
            if writeln!(
                out,
                "archived=true\nrestart_timeout=true\nauthorization=false"
            )
            .and_then(|_| out.flush())
            .is_ok()
            {
                return ExitCode::SUCCESS;
            }
            let _ = writeln!(
                std::io::stderr().lock(),
                "restart_timeout_archive.output: Reconcile the archive before further action."
            );
        }
        Err(reason) => {
            let message = match reason {
                PlacementFailure::Uncertain | PlacementFailure::Partial => {
                    "restart_timeout_archive.uncertain: Keep every entry. Do not retry."
                }
                _ => {
                    "restart_timeout_archive.refused: The restart target acknowledgement timeout review could not be preserved."
                }
            };
            let _ = writeln!(std::io::stderr().lock(), "{message} ({reason:?})");
        }
    }
    ExitCode::FAILURE
}
#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    std::process::ExitCode::FAILURE
}
