// SPDX-License-Identifier: Apache-2.0
//! One pinned successful diagnostic whose original endpoint was never archived.
//! This disjoint profile has no service or authorization mode.
#![forbid(unsafe_code)]
#[cfg(not(test))]
use super::super::super::identity;
use super::{Failure, Receipt, checked_hex, original_time};
#[cfg(not(test))]
use super::{Profile, Time, preservation::Request};
use nix::unistd::{getegid, geteuid};
use std::ffi::OsString;

const FILES: &str = "2ca98c15d5d15e3628002c8d9c2ab0b60e3cc47b7c45a9531c02f945eae053b1";
const RECORDED: &str = "107c9ba125a143da338d0d66d54630d6a7446b80b73cfdce84e3d167d7ae06f9";
const BAD: Failure = Failure::Installation;

#[cfg(not(test))]
fn preserve(original: Time, image: &str, code: &str) -> Result<Receipt, Failure> {
    use super::super::super::{Tool, clock, installed, operator_directory};
    let (parent, id) = installed(Tool::UnusedPreservation, image, code)?;
    let operator = operator_directory()?;
    let request = Request {
        profile: Profile::Unused,
        parent: &parent,
        directory: super::store_path()?,
        operator: &operator,
        files: FILES,
        original,
        recorded: RECORDED,
    };
    request.preserve(
        || clock().map_err(|_| Failure::Clock),
        |host, previous| {
            if installed(Tool::UnusedPreservation, image, code)?.1 != id {
                return Err(BAD);
            }
            identity::installed(host, previous).map_err(|_| BAD)
        },
        || {
            for path in [
                "/Library/PrivilegedHelperTools/org.openknxstudio.operator",
                "/Library/PrivilegedHelperTools/org.openknxstudio.replacement",
            ] {
                crate::service_upgrade::no_open_service_image(path)
                    .map_err(|_| Failure::Conflict)?;
            }
            Ok(())
        },
    )
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    let [action, files, original, recorded, image, code] = arguments.as_slice() else {
        return Err(Failure::Arguments);
    };
    if action != "--preserve-unused-review"
        || files != FILES
        || recorded != RECORDED
        || original != "1798725291179232018"
    {
        return Err(Failure::Arguments);
    }
    let original = original_time(original)?;
    let image = checked_hex(image, 64)?;
    let cdhash = checked_hex(code, 40)?;
    if [FILES, RECORDED].contains(&image) {
        return Err(Failure::Arguments);
    }
    if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
        return Err(Failure::RootRequired);
    }
    #[cfg(not(test))]
    return preserve(original, image, cdhash);
    #[cfg(test)]
    {
        let _ = (original, cdhash);
        Err(BAD)
    }
}
