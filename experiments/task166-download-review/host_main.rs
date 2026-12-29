// SPDX-License-Identifier: Apache-2.0
fn main() {
    #[cfg(target_os = "macos")]
    match task153_broker_core::macos_service::replacement_host::run(
        std::env::args_os().skip(1).collect(),
    ) {
        Ok(()) => println!(
            "replacement_check.inputs_verified: Protected host inputs checked. No approval, connection or device operation occurred."
        ),
        Err(error) => {
            eprintln!(
                "replacement_check.unavailable: Protected replacement inputs could not be verified ({error:?})."
            );
            std::process::exit(1);
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("replacement_check.unsupported: The replacement host requires macOS.");
        std::process::exit(1);
    }
}
