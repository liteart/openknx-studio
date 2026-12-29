// SPDX-License-Identifier: Apache-2.0
//! Explicit administrator preservation of one compared diagnostic. The
//! operator must independently confirm both commands and exclude other
//! privileged writers. Neither a file nor a socket proves that outcome.
#[path = "archive_evidence.rs"]
mod evidence;
#[path = "archive_socket.rs"]
mod socket;

use super::super::super::{RouteLease, material::Prepared};
use super::{Failure, check_time, checked_hex, clock, identity, source, source_error};
use evidence::Pair;
use nix::unistd::{getegid, geteuid};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString, fs::File, os::unix::fs::MetadataExt, path::Path, sync::atomic::AtomicBool,
};

#[derive(Debug, Eq, PartialEq)]
pub struct Receipt {
    pub archived: bool,
    pub diagnostic_sha256: String,
    pub proposal_sha256: String,
}

impl Receipt {
    fn new(pair: Pair, archived: bool) -> Self {
        Self {
            archived,
            diagnostic_sha256: pair.digest,
            proposal_sha256: pair.review.proposal,
        }
    }
}

const BAD: Failure = Failure::Installation;
const REFUSE: Failure = Failure::Conflict;

fn store_path() -> Result<&'static Path, Failure> {
    Path::new(crate::macos_config::CONFIGURATION)
        .parent()
        .ok_or(BAD)
}

fn store_id(path: &Path, account: (u32, u32)) -> Result<(u64, u64), Failure> {
    let m = std::fs::symlink_metadata(path).map_err(|_| BAD)?;
    if !m.is_dir() || (m.uid(), m.gid()) != account || m.mode() & 0o7777 != 0o711 {
        return Err(BAD);
    }
    Ok((m.dev(), m.ino()))
}

fn observation(
    directory: &Path,
    account: (u32, u32),
) -> Result<((u64, u64), socket::Stamp), Failure> {
    let id = store_id(directory, account)?;
    let stamp = socket::identify(directory, account.0, account.1).map_err(|_| REFUSE)?;
    Ok((id, stamp))
}

// This account can stat the endpoint through the 0711 store. Do not open
// the store, inspect other entries, connect, or try to qualify a listener.
fn inspect(
    operator: &File,
    directory: &Path,
    account: (u32, u32),
    files: &str,
    mut time: impl FnMut() -> Result<u64, Failure>,
) -> Result<Receipt, Failure> {
    let uid = geteuid().as_raw();
    let mut last = time()?;
    let review = source::Set::load(operator, uid, last, Some(files)).map_err(source_error)?;
    let (id, stamp) = observation(directory, account)?;
    let pair = Pair::read(operator, uid, review, id, stamp)?;
    if observation(directory, account)? != (id, stamp) {
        return Err(REFUSE);
    }
    check_time(&mut last, time()?, &pair.review)?;
    Ok(Receipt::new(pair, false))
}

struct Locked<'a> {
    parent: &'a File,
    directory: &'a Path,
    operator: &'a File,
    lease: RouteLease,
    material: Prepared,
    acquired: u64,
}

impl Locked<'_> {
    fn preserve(
        self,
        files: &str,
        diagnostic: &str,
        mut time: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut(&[u8], &[u8]) -> Result<identity::Observed, Failure>,
    ) -> Result<Receipt, Failure> {
        let mut last = self.acquired;
        self.lease.check_store(self.parent).map_err(|_| BAD)?;
        let prior = self
            .lease
            .host_inputs(last)
            .map_err(|_| Failure::Predecessor)?;
        let uid = identity::operator(&prior.prior).map_err(|_| BAD)?;
        let review =
            source::Set::load(self.operator, uid, last, Some(files)).map_err(source_error)?;
        let [_, _, selection, host] = review.protected();
        if !self.material.is_device_replacement()
            || !self.material.matches(&self.lease)
            || source::hex(&self.material.selected_proposal_sha256()) != review.proposal
            || prior.host != host
            || prior.selection != <[u8; 32]>::from(Sha256::digest(selection))
            || prior.plan != review.input.property_plan_sha256
            || self.lease.route().0 != review.input.gateway
        {
            return Err(Failure::Predecessor);
        }
        let account = (geteuid().as_raw(), getegid().as_raw());
        let (id, stamp) = observation(self.directory, account)?;
        let pair = Pair::read(self.operator, uid, review, id, stamp)?;
        if pair.digest != diagnostic {
            return Err(Failure::Source);
        }
        let mut validate = || {
            check_time(&mut last, time()?, &pair.review)?;
            let seen = observe(&prior.host, &prior.prior)?;
            seen.check(
                &prior.host,
                &prior.prior,
                prior.selection,
                prior.plan,
                self.lease.route().0,
            )
            .map_err(|_| BAD)?;
            let m = self.parent.metadata().map_err(|_| BAD)?;
            if (m.dev(), m.ino()) != id || store_id(self.directory, account)? != id {
                return Err(BAD);
            }
            self.lease.check_store(self.parent).map_err(|_| BAD)?;
            let current = self
                .lease
                .host_inputs(last)
                .map_err(|_| Failure::Predecessor)?;
            if current.host != prior.host
                || current.prior != prior.prior
                || current.selection != prior.selection
            {
                return Err(Failure::Predecessor);
            }
            pair.check(self.operator)?;
            check_time(&mut last, time()?, &pair.review)?;
            Ok(seen.acl)
        };
        let acl = validate()?;
        socket::preserve(self.parent, self.directory, &acl, stamp, || {
            validate().is_ok_and(|current| current == acl)
        })
        .map_err(|error| match error {
            socket::Failure::Refused => REFUSE,
            socket::Failure::Uncertain => Failure::Uncertain,
        })?;
        Ok(Receipt::new(pair, true))
    }
}

#[cfg(not(test))]
fn archive(files: &str, diagnostic: &str, image: &str, cdhash: &str) -> Result<Receipt, Failure> {
    use super::{Tool, installed, operator_directory};
    const HOST: &str = "/Library/PrivilegedHelperTools/org.openknxstudio.replacement";
    let (parent, id) = installed(Tool::Preservation, image, cdhash)?;
    let operator = operator_directory()?;
    let acquired = clock()?;
    let (lease, material) =
        RouteLease::acquire(acquired, &AtomicBool::new(false)).map_err(|_| Failure::Predecessor)?;
    let locked = Locked {
        parent: &parent,
        directory: store_path()?,
        operator: &operator,
        lease,
        material,
        acquired,
    };
    locked.preserve(files, diagnostic, clock, |host, previous| {
        if installed(Tool::Preservation, image, cdhash)?.1 != id {
            return Err(BAD);
        }
        let actual = identity::installed(host, previous).map_err(|_| BAD)?;
        // Only an empty process observation with the documented no-match
        // exit code counts. The endpoint check also requires ECONNREFUSED.
        crate::service_upgrade::no_open_service_image(HOST).map_err(|_| REFUSE)?;
        Ok(actual)
    })
}

pub fn run(arguments: Vec<OsString>) -> Result<Receipt, Failure> {
    match arguments.as_slice() {
        [action, pin] if action == "--check-diagnostic" => {
            let files = checked_hex(pin, 64)?;
            let operator = super::super::current().map_err(|_| Failure::Source)?;
            inspect(&operator, store_path()?, (0, 0), files, clock)
        }
        [action, pin, evidence, image, cdhash] if action == "--preserve-diagnostic" => {
            let files = checked_hex(pin, 64)?;
            let diagnostic = checked_hex(evidence, 64)?;
            let code = (checked_hex(image, 64)?, checked_hex(cdhash, 40)?);
            if files == diagnostic || [files, diagnostic].contains(&code.0) {
                return Err(Failure::Arguments);
            }
            if geteuid().as_raw() != 0 || getegid().as_raw() != 0 {
                return Err(Failure::RootRequired);
            }
            #[cfg(not(test))]
            return archive(files, diagnostic, code.0, code.1);
            #[cfg(test)]
            Err(Failure::Installation)
        }
        _ => Err(Failure::Arguments),
    }
}

#[cfg(test)]
pub(crate) fn inspect_fixture(
    operator: &File,
    directory: &Path,
    files: &str,
    now: u64,
) -> Result<Receipt, Failure> {
    inspect(
        operator,
        directory,
        (geteuid().as_raw(), getegid().as_raw()),
        files,
        || Ok(now),
    )
}

#[cfg(test)]
pub(crate) fn fixture(
    parent: &File,
    directory: &Path,
    operator: &File,
    files: &str,
    diagnostic: &str,
    mut time: impl FnMut() -> Result<u64, Failure>,
    mut observe: impl FnMut() -> Result<identity::Observed, Failure>,
) -> Result<Receipt, Failure> {
    let acquired = time()?;
    let (lease, material) = RouteLease::prepared_fixture(parent, acquired, &AtomicBool::new(false))
        .map_err(|_| Failure::Predecessor)?;
    let locked = Locked {
        parent,
        directory,
        operator,
        lease,
        material,
        acquired,
    };
    locked.preserve(files, diagnostic, time, |_, _| observe())
}
