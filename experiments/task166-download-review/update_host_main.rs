// SPDX-License-Identifier: Apache-2.0
fn main() {
    #[cfg(target_os = "macos")]
    match task153_broker_core::update_host::run(std::env::args_os().skip(1).collect()) {
        Ok(()) => return,
        Err(error) => eprintln!("{}", error.message()),
    }
    #[cfg(not(target_os = "macos"))]
    eprintln!("replacement_update.platform: Host exchange is unavailable on this platform.");
    std::process::exit(1);
}
