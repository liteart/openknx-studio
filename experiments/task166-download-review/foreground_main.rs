// SPDX-License-Identifier: Apache-2.0
#[cfg(target_os = "macos")]
fn main() -> std::process::ExitCode {
    use std::{io::Write, process::ExitCode};
    let args = std::env::args_os().skip(1).take(2).collect();
    match task153_broker_core::macos_service::foreground::run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(std::io::stderr().lock(), "{}", error.message());
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() -> std::process::ExitCode {
    eprintln!("replacement_session.unsupported: The foreground host requires macOS.");
    std::process::ExitCode::FAILURE
}
