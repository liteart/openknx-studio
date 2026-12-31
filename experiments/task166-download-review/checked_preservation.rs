// SPDX-License-Identifier: Apache-2.0
//! One expired, previously preserved diagnostic. No service, admission or
//! authority to use the selection again. There is no general archive mode.
#![forbid(unsafe_code)]
use super::super::super::{PRIOR, history, host_binding, identity, snapshot};
use super::super::failed_store::{Attempt, Original};
use super::{
    Accounts, Evidence, Failure, Observation, Profile, RECORDED, Receipt, Time, checked_hex,
    original_time,
};
use nix::unistd::{getegid, geteuid};
use sha2::{Digest, Sha256};
use std::{ffi::OsString, fs::File, path::Path};

// The ordinary comparison pinned these bytes before privileged parsing.
// The independent recorded digest also covers the original socket time.
const FILES: &str = "a3b0807db4343555923855f4a5d138995a38211a0587eb5edece7103534d91ba";
const PRIOR_REFUSAL: Failure = Failure::Predecessor;
const BAD: Failure = Failure::Installation;

fn identity_at(observed: &Observation) -> Original {
    Original {
        dev: observed.dev,
        ino: observed.ino,
        changed: observed.changed,
    }
}

pub(super) struct Request<'a> {
    pub(super) profile: Profile,
    pub(super) parent: &'a File,
    pub(super) directory: &'a Path,
    pub(super) operator: &'a File,
    pub(super) files: &'a str,
    pub(super) original: Time,
    pub(super) recorded: &'a str,
}

impl Request<'_> {
    pub(super) fn preserve(
        self,
        mut clock: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut(&[u8], &[u8]) -> Result<identity::Observed, Failure>,
        mut quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<Receipt, Failure> {
        let parent = self.parent;
        let lock = host_binding::existing_lock(parent).map_err(|_| PRIOR_REFUSAL)?;
        let previous = snapshot(parent, PRIOR).map_err(|_| PRIOR_REFUSAL)?;
        let uid = identity::operator(&previous).map_err(|_| PRIOR_REFUSAL)?;
        let account = (geteuid().as_raw(), getegid().as_raw());
        let mut last = clock()?;
        let evidence = Evidence::load_profile(
            self.operator,
            self.directory,
            Accounts {
                operator: uid,
                store: account,
            },
            self.files,
            self.original,
            self.recorded,
            last,
            self.profile,
        )?;
        let initial_time = last;
        let review = &evidence.pair.review;
        let prior = history(parent, review, last)?;
        let [_, _, selection, host] = review.protected();
        let mut validate = || {
            let now = clock()?;
            if now < last || now < review.input.expires_at_utc_seconds {
                return Err(Failure::Clock);
            }
            last = now;
            if account != (geteuid().as_raw(), getegid().as_raw()) {
                return Err(BAD);
            }
            host_binding::same_lock(parent, &lock).map_err(|_| PRIOR_REFUSAL)?;
            let seen = observe(host, &previous)?;
            seen.check(
                host,
                &previous,
                Sha256::digest(selection).into(),
                review.input.property_plan_sha256,
                review.input.gateway,
            )
            .map_err(|_| BAD)?;
            if seen.uid != uid
                || snapshot(parent, PRIOR).map_err(|_| PRIOR_REFUSAL)? != previous
                || history(parent, review, now)? != prior
            {
                return Err(PRIOR_REFUSAL);
            }
            evidence.pair.check(self.operator)?;
            host_binding::same_lock(parent, &lock).map_err(|_| PRIOR_REFUSAL)?;
            Ok(seen.acl)
        };
        let acl = validate()?;
        quiet()?;
        let observed = &evidence.observed;
        let (failed, execution, socket) = (&observed[1], &observed[2], &observed[3]);
        let attempt = Attempt {
            parent,
            directory: self.directory,
            acl: &acl,
            execution: identity_at(execution),
            socket: identity_at(socket),
            files: review.protected(),
        };
        let initial =
            // Compare all original names again while the store holds each
            // descriptor. After the first move it tracks their new locations.
            || {
                evidence
                    .recheck(self.operator, self.directory, initial_time)
                    .is_ok()
            };
        match self.profile {
            Profile::Archived => attempt.preserve_checked(
                identity_at(failed),
                initial,
                || validate().is_ok_and(|actual| actual == acl),
                || quiet().is_ok(),
            ),
            Profile::Unused => attempt.preserve_unused(
                [
                    identity_at(failed),
                    identity_at(&observed[8]),
                    identity_at(&observed[9]),
                    identity_at(&observed[10]),
                    identity_at(&observed[11]),
                ],
                initial,
                || validate().is_ok_and(|actual| actual == acl),
                || quiet().is_ok(),
            ),
        }?;
        Ok(evidence.receipt())
    }
}

#[cfg(not(test))]
fn preserve(original: Time, image: &str, code: &str) -> Result<Receipt, Failure> {
    use super::super::super::{Tool, clock, installed, operator_directory};
    let (parent, id) = installed(Tool::CheckedPreservation, image, code)?;
    let operator = operator_directory()?;
    let request = Request {
        profile: Profile::Archived,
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
            if installed(Tool::CheckedPreservation, image, code)?.1 != id {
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
    if action != "--preserve-expired-pair" || files != FILES || recorded != RECORDED {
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

#[cfg(test)]
pub(crate) struct Fixture<'a> {
    pub(crate) store: &'a File,
    pub(crate) path: &'a Path,
    pub(crate) operator: &'a File,
    pub(crate) files: &'a str,
    pub(crate) original: &'a str,
    pub(crate) recorded: &'a str,
}

#[cfg(test)]
impl Fixture<'_> {
    pub(crate) fn preserve(
        self,
        clock: impl FnMut() -> Result<u64, Failure>,
        observe: impl FnMut() -> Result<identity::Observed, Failure>,
        quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<Receipt, Failure> {
        self.preserve_profile(Profile::Archived, clock, observe, quiet)
    }

    pub(crate) fn preserve_profile(
        self,
        profile: Profile,
        clock: impl FnMut() -> Result<u64, Failure>,
        mut observe: impl FnMut() -> Result<identity::Observed, Failure>,
        quiet: impl FnMut() -> Result<(), Failure>,
    ) -> Result<Receipt, Failure> {
        Request {
            profile,
            parent: self.store,
            directory: self.path,
            operator: self.operator,
            files: self.files,
            original: original_time(self.original.as_ref())?,
            recorded: self.recorded,
        }
        .preserve(clock, |_, _| observe(), quiet)
    }
}
