// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::root_passkey::{PlacementFailure, run_stopped_preservation};
    let args = std::env::args_os().skip(1).take(7).collect();
    match run_stopped_preservation(args) {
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
                "stopped_archive.output: Reconcile the archive before further action."
            );
        }
        Err(reason) => {
            let message = match reason {
                PlacementFailure::Uncertain | PlacementFailure::Partial => {
                    "stopped_archive.uncertain: Keep every entry. Do not retry."
                }
                _ => "stopped_archive.refused: The stopped review could not be preserved.",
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
