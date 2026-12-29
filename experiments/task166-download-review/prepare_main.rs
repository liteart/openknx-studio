// SPDX-License-Identifier: Apache-2.0
fn main() {
    #[cfg(target_os = "macos")]
    {
        if let Err(error) = task153_broker_core::root_passkey::run_prepare_review(
            std::env::args_os().skip(1).collect(),
        ) {
            eprintln!(
                "review_preparation.failed: Offline preparation failed ({error:?}). Existing files were retained. No authorization was issued."
            );
            std::process::exit(1);
        }
        println!(
            "review_preparation.prepared: Offline review files prepared. No authorization was issued."
        );
    }
    #[cfg(not(target_os = "macos"))]
    {
        eprintln!("review_preparation.unsupported: Offline preparation requires macOS.");
        std::process::exit(1);
    }
}
