// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    use task153_broker_core::macos_service::connection_check::{ResultKind, run};

    let result = run(std::env::args_os().skip(1).take(2).collect());
    let mut output = std::io::stdout().lock();
    let written = match result {
        Ok(ResultKind::InputsChecked) => writeln!(
            output,
            "replacement_check.inputs_verified: Protected host inputs checked. No connection was started."
        ),
        Ok(ResultKind::Connection {
            correlation,
            proposal_sha256,
        }) => writeln!(
            output,
            "connection_check.correlation={correlation}\nproposal_sha256={proposal_sha256}"
        ),
        Err(reason) => {
            let _ = writeln!(
                std::io::stderr(),
                "connection_check.failed: No connection check confirmed ({reason:?})."
            );
            return ExitCode::FAILURE;
        }
    };
    if written.and_then(|_| output.flush()).is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("connection_check.unsupported: The connection check requires macOS.");
    std::process::ExitCode::FAILURE
}
