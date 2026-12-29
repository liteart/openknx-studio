// SPDX-License-Identifier: Apache-2.0
fn main() {
    #[cfg(target_os = "macos")]
    if let Err(error) = task153_broker_core::operator_browser::run_replacement_review(
        std::env::args_os().skip(1).collect(),
    ) {
        // No token, bootstrap path, proposal, credential or receipt is logged.
        eprintln!(
            "replacement_browser.unavailable: Replacement review unavailable ({error:?}). Device changes may have started. Inspect protected evidence and do not retry automatically."
        );
        std::process::exit(1);
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!(
            "replacement_browser.unsupported: Replacement review unavailable on this platform."
        );
        std::process::exit(1);
    }
}
