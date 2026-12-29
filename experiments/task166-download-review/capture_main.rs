// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    let args = std::env::args_os().skip(1).take(3).collect();
    match task153_broker_core::operator_browser::run_journal_capture(args) {
        Ok(pin) => {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "operator_journal_sha256={pin}")
                .and_then(|_| out.flush())
                .is_ok()
            {
                return ExitCode::SUCCESS;
            }
        }
        Err(reason) => {
            let _ = writeln!(
                std::io::stderr(),
                "journal_capture.inconclusive: No complete operator copy confirmed ({reason:?}). Inspect protected evidence before further action."
            );
        }
    }
    ExitCode::FAILURE
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("journal_capture.unsupported: Operator journal capture requires macOS.");
    std::process::ExitCode::FAILURE
}
