// SPDX-License-Identifier: Apache-2.0
fn main() {
    #[cfg(target_os = "macos")]
    {
        use task153_broker_core::root_passkey::{run_device_preview, run_prepare_review};
        let arguments: Vec<_> = std::env::args_os().skip(1).take(2).collect();
        if matches!(arguments.as_slice(),[argument] if argument=="--preview-device-review") {
            match run_device_preview() {
                Ok(digest) => println!("preview_sha256={digest}"),
                Err(error) => {
                    eprintln!(
                        "review_preparation.preview_failed: The private preview could not be verified ({error:?}). Discard any incomplete copy."
                    );
                    std::process::exit(1);
                }
            }
            return;
        }
        if let Err(error) = run_prepare_review(arguments) {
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
