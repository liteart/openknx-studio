// SPDX-License-Identifier: Apache-2.0
//! Offline review inspection or explicit, separately pinned placement.
#[cfg(target_os = "macos")]
fn main() {
    use std::io::Write;
    use task153_broker_core::root_passkey::{PlacementFailure, run_placement};

    let arguments = std::env::args_os().skip(1).take(5).collect();
    let receipt = match run_placement(arguments) {
        Ok(receipt) => receipt,
        Err(cause) => {
            let message = match cause {
                PlacementFailure::Partial => {
                    "review_files.partial: Incomplete placement. Preserve the store for inspection and do not retry."
                }
                PlacementFailure::Uncertain => {
                    "review_files.uncertain: Publication could not be confirmed. Do not start the service or retry."
                }
                PlacementFailure::Conflict => {
                    "review_files.conflict: The protected store is unavailable or has retained state. Inspect it before continuing."
                }
                _ => "review_files.refused: The review file check was refused.",
            };
            let _ = writeln!(std::io::stderr().lock(), "{message} ({cause:?})");
            std::process::exit(1);
        }
    };
    let mut output = std::io::stdout().lock();
    if writeln!(
        output,
        "published={}\nfiles_sha256={}\nproposal_sha256={}\npreview_sha256={}",
        receipt.published, receipt.files_sha256, receipt.proposal_sha256, receipt.preview_sha256,
    )
    .and_then(|_| output.flush())
    .is_err()
    {
        let _ = writeln!(
            std::io::stderr().lock(),
            "review_files.output_failed: No reliable receipt. Do not retry placement."
        );
        std::process::exit(1);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {
    std::process::exit(1);
}
