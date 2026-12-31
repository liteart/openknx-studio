// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_refused_restart_preservation};
    let args = std::env::args_os().skip(1).take(7).collect();
    match run_refused_restart_preservation(args) {
        Ok(()) => {
            let mut out = std::io::stdout().lock();
            if writeln!(
                out,
                "archived=true\nstopped_before_dispatch=true\nauthorization=false"
            )
            .and_then(|_| out.flush())
            .is_ok()
            {
                return ExitCode::SUCCESS;
            }
            let _ = writeln!(
                std::io::stderr().lock(),
                "refused_restart_archive.output: Reconcile the archive before further action."
            );
        }
        Err(reason) => {
            let message = match reason {
                PlacementFailure::Uncertain | PlacementFailure::Partial => {
                    "refused_restart_archive.uncertain: Keep every entry. Do not retry."
                }
                _ => {
                    "refused_restart_archive.refused: The refused restart diagnostic review could not be preserved."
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
