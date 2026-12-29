// SPDX-License-Identifier: Apache-2.0
//! Bind the replacement host to this locked store and selected operation.
use super::{
    Digest, Error, File, Mode, OFlag, REJECT, RouteLease, Sha256, Source, macos_config, openat,
    snapshot,
};
use crate::macos_service::replacement_host::Qualified;
use std::os::unix::fs::MetadataExt;

const LOCK: &str = "enrollment.lock";
const HOST: &str = "replacement-host.json";
const PRIOR: &str = "service-manifest.json";

fn checked_lock(parent: &File) -> Result<File, Error> {
    let file = File::from(
        openat(
            parent,
            LOCK,
            OFlag::O_RDWR | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| REJECT)?,
    );
    let metadata = file.metadata().map_err(|_| REJECT)?;
    if !metadata.is_file()
        || metadata.nlink() != 1
        || metadata.len() != 0
        || metadata.uid() != nix::unistd::geteuid().as_raw()
        || metadata.mode() & 0o7777 != 0o600
    {
        return Err(REJECT);
    }
    macos_config::no_granting_acl(&file).map_err(|_| REJECT)?;
    Ok(file)
}

// The predecessor must have completed enrollment already. Never create a
// replacement lock if that evidence is missing or held by another process.
pub(super) fn existing_lock(parent: &File) -> Result<File, Error> {
    let lock = checked_lock(parent)?;
    rustix::fs::flock(&lock, rustix::fs::FlockOperation::NonBlockingLockExclusive)
        .map_err(|_| REJECT)?;
    same_lock(parent, &lock)?;
    Ok(lock)
}

pub(super) fn same_lock(parent: &File, lock: &File) -> Result<(), Error> {
    let held = lock.metadata().map_err(|_| REJECT)?;
    let current = checked_lock(parent)?.metadata().map_err(|_| REJECT)?;
    if (current.dev(), current.ino()) != (held.dev(), held.ino()) {
        return Err(REJECT);
    }
    Ok(())
}

pub(crate) struct HostInputs {
    pub(crate) host: Vec<u8>,
    pub(crate) prior: Vec<u8>,
    pub(crate) plan: [u8; 32],
    pub(crate) selection: [u8; 32],
}

pub(super) struct Binding {
    token: Qualified,
}

impl Binding {
    pub(super) fn check(&self, parent: &File) -> Result<(), Error> {
        for (name, digest) in [(HOST, self.token.host), (PRIOR, self.token.prior)] {
            if <[u8; 32]>::from(Sha256::digest(snapshot(parent, name)?)) != digest {
                return Err(REJECT);
            }
        }
        Ok(())
    }
}

impl RouteLease {
    // Match the listener's directory to the actual locked store. A second
    // protected directory with the same leaf names is not interchangeable.
    pub(crate) fn check_store(&self, directory: &File) -> Result<(), Error> {
        let store = self.parent.metadata().map_err(|_| REJECT)?;
        let current = directory.metadata().map_err(|_| REJECT)?;
        if !current.is_dir() || (store.dev(), store.ino()) != (current.dev(), current.ino()) {
            return Err(REJECT);
        }
        Ok(())
    }

    pub(crate) fn host_inputs(&self, now: u64) -> Result<HostInputs, Error> {
        if self.host.is_some() {
            return Err(REJECT);
        }
        let selection = match self.source {
            Source::Protected { file, .. } => file,
            #[cfg(test)]
            Source::Synthetic => return Err(REJECT),
        };
        let host = snapshot(&self.parent, HOST)?;
        let prior = snapshot(&self.parent, PRIOR)?;
        self.recheck(now)?;
        Ok(HostInputs {
            host,
            prior,
            plan: self.pins.property_plan,
            selection,
        })
    }

    pub(crate) fn bind_host(&mut self, token: Qualified, now: u64) -> Result<(), Error> {
        let inputs = self.host_inputs(now)?;
        if <[u8; 32]>::from(Sha256::digest(inputs.host)) != token.host
            || <[u8; 32]>::from(Sha256::digest(inputs.prior)) != token.prior
        {
            return Err(REJECT);
        }
        self.host = Some(Binding { token });
        Ok(())
    }

    pub(crate) fn check_handler(
        &self,
        now: u64,
        account: (u32, u32),
        prepared: &super::material::Prepared,
    ) -> Result<(), Error> {
        self.check_bound_host(now)?;
        if self.host.as_ref().ok_or(REJECT)?.token.account != account || !prepared.matches(self) {
            return Err(REJECT);
        }
        Ok(())
    }

    pub(crate) fn check_bound_host(&self, now: u64) -> Result<(), Error> {
        if self.host.is_none() {
            return Err(REJECT);
        }
        self.recheck(now).map(drop)
    }
}
