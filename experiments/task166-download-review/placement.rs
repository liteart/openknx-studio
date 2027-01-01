// SPDX-License-Identifier: Apache-2.0
//! Offline, one-use placement only. No listener, device client, assertion,
//! challenge, enrollment, service launch, retry or cleanup.
#[path = "archive.rs"]
pub(crate) mod archive;
#[path = "placement_source.rs"]
mod source;
#[path = "placement_store.rs"]
mod store;

use super::super::{Pins, host_binding, load, snapshot};
use crate::macos_service::replacement_host::placement_identity::{self as identity, Observed};
use nix::unistd::{getegid, geteuid};
use sha2::{Digest, Sha256};
use std::{
    ffi::{OsStr, OsString},
    fs::File,
};

#[derive(Debug, PartialEq, Eq)]
pub enum Failure {
    Arguments,
    RootRequired,
    Installation,
    Source,
    Expired,
    ReviewActive,
    Clock,
    Predecessor,
    Conflict,
    Partial,
    Uncertain,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Receipt {
    pub published: bool,
    pub files_sha256: String,
    pub proposal_sha256: String,
    pub preview_sha256: String,
}

impl Receipt {
    fn from_set(set: source::Set, published: bool) -> Self {
        Self {
            published,
            files_sha256: set.pin,
            proposal_sha256: set.proposal,
            preview_sha256: set.preview,
        }
    }
}

fn checked_hex(value: &OsStr, length: usize) -> Result<&str, Failure> {
    value
        .to_str()
        .filter(|s| {
            s.len() == length
                && s.bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
                && s.bytes().any(|b| b != b'0')
        })
        .ok_or(Failure::Arguments)
}

fn check_time(last: &mut u64, now: u64, set: &source::Set) -> Result<(), Failure> {
    if now < *last || now >= set.input.expires_at_utc_seconds {
        return Err(Failure::Expired);
    }
    *last = now;
    Ok(())
}

fn source_error(cause: super::Error) -> Failure {
    match cause {
        super::Error::Expired => Failure::Expired,
        _ => Failure::Source,
    }
}

fn inspect(
    operator: &File,
    mut clock: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    let mut last = clock()?;
    let set = source::Set::load(operator, geteuid().as_raw(), last, None).map_err(source_error)?;
    check_time(&mut last, clock()?, &set)?;
    Ok(Receipt::from_set(set, false))
}

const REJECT: Failure = Failure::Predecessor;
const PRIOR: &str = "service-manifest.json";

fn history(parent: &File, set: &source::Set, now: u64) -> Result<([u8; 32], [u8; 32]), Failure> {
    let input = &set.input;
    let pins = Pins {
        property_plan: input.property_plan_sha256,
        assertion: input.spent_assertion_sha256,
    };
    let config = snapshot(parent, "config.json").map_err(|_| REJECT)?;
    let (_, record) = load(parent, pins, now).map_err(|_| REJECT)?;
    if record.gateway != input.gateway
        || record.property_file != input.property_file_sha256
        || record.target != set.destination().map_err(|_| REJECT)?
    {
        return Err(REJECT);
    }
    Ok((Sha256::digest(config).into(), record.digest))
}

// The same descriptor and nonblocking exclusive lock cover the entire
// operation. The publication callback can only veto, never change the bytes.
fn place(
    parent: &File,
    operator: &File,
    pin: &str,
    mut clock: impl FnMut() -> Result<u64, Failure>,
    mut observe: impl FnMut(&[u8], &[u8]) -> Result<Observed, Failure>,
) -> Result<Receipt, Failure> {
    let lock = host_binding::existing_lock(parent).map_err(|_| REJECT)?;
    let previous = snapshot(parent, PRIOR).map_err(|_| REJECT)?;
    let uid = identity::operator(&previous).map_err(|_| REJECT)?;
    let mut last = clock()?;
    let set = source::Set::load(operator, uid, last, Some(pin)).map_err(source_error)?;
    let original = history(parent, &set, last)?;
    let [_, _, selection, host] = set.protected();
    let mut validate = || {
        check_time(&mut last, clock()?, &set)?;
        host_binding::same_lock(parent, &lock).map_err(|_| REJECT)?;
        observe(host, &previous)?
            .check(
                host,
                &previous,
                Sha256::digest(selection).into(),
                set.input.property_plan_sha256,
                set.input.gateway,
            )
            .map_err(|_| Failure::Installation)?;
        if snapshot(parent, PRIOR).map_err(|_| REJECT)? != previous
            || history(parent, &set, last)? != original
        {
            return Err(REJECT);
        }
        set.recheck(operator).map_err(|_| Failure::Source)?;
        host_binding::same_lock(parent, &lock).map_err(|_| REJECT)?;
        check_time(&mut last, clock()?, &set)
    };
    validate()?;
    store::publish(parent, set.protected(), || validate().is_ok()).map_err(
        |cause| match cause {
            store::Failure::Refused => Failure::Conflict,
            store::Failure::Partial => Failure::Partial,
            store::Failure::Uncertain => Failure::Uncertain,
        },
    )?;
    // An error here can no longer mean that no usable directory exists.
    validate().map_err(|_| Failure::Uncertain)?;
    Ok(Receipt::from_set(set, true))
}

fn clock() -> Result<u64, Failure> {
    super::now().map_err(|_| Failure::Expired)
}

#[cfg(not(test))]
fn operator_directory() -> Result<File, Failure> {
    use nix::{
        fcntl::{OFlag, open},
        sys::stat::Mode,
    };

    open(
        ".",
        OFlag::O_RDONLY | OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(|_| Failure::Source)
}

#[cfg(not(test))]
enum Tool {
    Placement,
    Preservation,
    FailedPreservation,
    CheckedPreservation,
    UnusedPreservation,
    StoppedPreservation,
    InterruptedPreservation,
    RefusedControlPreservation,
    RestartUncertainPreservation,
    RefusedRestartPreservation,
    RestartTimeoutPreservation,
}

#[cfg(not(test))]
fn installed(tool: Tool, image: &str, cdhash: &str) -> Result<(File, (u64, u64)), Failure> {
    use crate::{macos_config, macos_service, service_upgrade};
    use std::{os::unix::fs::MetadataExt, path::Path};

    let executable = match tool {
        Tool::Placement => "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place220",
        Tool::Preservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive220"
        }
        Tool::FailedPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire"
        }
        Tool::RestartTimeoutPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-timeout"
        }
        Tool::RefusedRestartPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-restart"
        }
        Tool::RestartUncertainPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-restart-uncertain"
        }
        Tool::RefusedControlPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-refused-control"
        }
        Tool::InterruptedPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-interrupted"
        }
        Tool::StoppedPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-stopped"
        }
        Tool::UnusedPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-unused"
        }
        Tool::CheckedPreservation => {
            "/Library/PrivilegedHelperTools/org.openknxstudio.replacement-checked"
        }
    };
    const BAD: Failure = Failure::Installation;
    let mut sha = [0u8; 32];
    // checked_hex has required exactly 64 ASCII digits in the lower-case
    // hexadecimal alphabet before any path is examined.
    for (pair, slot) in image.as_bytes().as_chunks::<2>().0.iter().zip(&mut sha) {
        *slot =
            u8::from_str_radix(std::str::from_utf8(pair).map_err(|_| BAD)?, 16).map_err(|_| BAD)?;
    }
    if std::env::current_exe().map_err(|_| BAD)? != Path::new(executable) {
        return Err(BAD);
    }
    macos_service::verify_running_image(cdhash).map_err(|_| BAD)?;
    service_upgrade::verify_installed_image(Path::new(executable), sha, cdhash).map_err(|_| BAD)?;
    let path = Path::new(macos_config::CONFIGURATION).parent().ok_or(BAD)?;
    let parent = macos_config::checked_directory(path).map_err(|_| BAD)?;
    let m = parent.metadata().map_err(|_| BAD)?;
    if m.gid() != 0 || m.mode() & 0o7777 != 0o711 {
        return Err(BAD);
    }
    Ok((parent, (m.dev(), m.ino())))
}

#[cfg(not(test))]
fn publish(files: &str, image: &str, cdhash: &str) -> Result<Receipt, Failure> {
    const BAD: Failure = Failure::Installation;
    let (parent, directory) = installed(Tool::Placement, image, cdhash)?;
    let operator = operator_directory()?;
    place(&parent, &operator, files, clock, |host, previous| {
        if installed(Tool::Placement, image, cdhash)?.1 != directory {
            return Err(BAD);
        }
        identity::installed(host, previous).map_err(|_| BAD)
    })
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    match arguments.as_slice() {
        [action] if action == "--check-review-files" => {
            inspect(&super::current().map_err(|_| Failure::Source)?, clock)
        }
        [action, files, image, cdhash] if action == "--publish-review-files" => {
            let files = checked_hex(files, 64)?;
            let image = checked_hex(image, 64)?;
            let code = (image, checked_hex(cdhash, 40)?);
            if code.0 == files {
                return Err(Failure::Arguments);
            }
            if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
                return Err(Failure::RootRequired);
            }
            #[cfg(not(test))]
            return publish(files, code.0, code.1);
            #[cfg(test)]
            Err(Failure::Installation)
        }
        _ => Err(Failure::Arguments),
    }
}

#[cfg(test)]
pub(crate) fn inspect_fixture(
    operator: &File,
    clock: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    inspect(operator, clock)
}

#[cfg(test)]
pub(crate) fn fixture(
    parent: &File,
    operator: &File,
    pin: &str,
    clock: impl FnMut() -> Result<u64, Failure>,
    observe: impl FnMut() -> Result<Observed, Failure>,
) -> Result<Receipt, Failure> {
    let mut observe = observe;
    place(parent, operator, pin, clock, |_, _| observe())
}
