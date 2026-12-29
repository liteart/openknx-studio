// SPDX-License-Identifier: Apache-2.0
//! Keep the original selection and the files created by this invocation.
//! Opening a pathname alone can never create a binding.
use super::{
    Digest, Error, File, Mode, OFlag, RECEIPT, REJECT, RouteLease, Sha256, Source, macos_config,
    openat,
    step_journal::{MAX_TOTAL, RECORD},
};
use knx_selected_product_parser::glass_lite_plan::DownloadProposal;
use std::{io::Read, os::unix::fs::MetadataExt};

pub(crate) struct ExecutionBinding {
    lease: RouteLease,
    receipt: File,
    receipt_length: usize,
    receipt_digest: [u8; 32],
}

fn checked_record(
    parent: &File,
    name: &str,
    held: &File,
    length: usize,
    expected: [u8; 32],
) -> Result<Vec<u8>, Error> {
    let file = File::from(
        openat(
            parent,
            name,
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| REJECT)?,
    );
    let original = held.metadata().map_err(|_| REJECT)?;
    let stamp = || {
        let m = file.metadata().map_err(|_| REJECT)?;
        if !m.is_file()
            || m.nlink() != 1
            || m.len() != length as u64
            || m.mode() & 0o7777 != 0o600
            || m.uid() != nix::unistd::geteuid().as_raw()
            || (m.dev(), m.ino()) != (original.dev(), original.ino())
        {
            return Err(REJECT);
        }
        macos_config::no_granting_acl(&file).map_err(|_| REJECT)?;
        Ok((m.mtime(), m.mtime_nsec(), m.ctime(), m.ctime_nsec()))
    };
    let before = stamp()?;
    let mut bytes = Vec::with_capacity(length);
    (&file)
        .take(length as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| REJECT)?;
    if before != stamp()?
        || bytes.len() != length
        || <[u8; 32]>::from(Sha256::digest(&bytes)) != expected
    {
        return Err(REJECT);
    }
    Ok(bytes)
}

impl ExecutionBinding {
    pub(super) fn new(
        lease: RouteLease,
        receipt: File,
        receipt_length: usize,
        receipt_digest: [u8; 32],
    ) -> Self {
        Self {
            lease,
            receipt,
            receipt_length,
            receipt_digest,
        }
    }

    pub(crate) fn assertion_sha256(&self) -> &[u8; 32] {
        &self.receipt_digest
    }

    fn store(&self) -> Result<(), Error> {
        // In the installed build also verify the fixed path from its root.
        // Unprivileged fixtures have no authority over that directory.
        #[cfg(not(test))]
        {
            let parent = macos_config::checked_directory(
                std::path::Path::new(macos_config::CONFIGURATION)
                    .parent()
                    .ok_or(REJECT)?,
            )
            .map_err(|_| REJECT)?;
            self.lease.check_store(&parent)?;
            if nix::unistd::geteuid().as_raw() != 0 || nix::unistd::getegid().as_raw() != 0 {
                return Err(REJECT);
            }
        }
        let m = self.lease.parent.metadata().map_err(|_| REJECT)?;
        let mode = if cfg!(test) { 0o700 } else { 0o711 };
        if !m.is_dir() || m.mode() & 0o7777 != mode || m.uid() != nix::unistd::geteuid().as_raw() {
            return Err(REJECT);
        }
        macos_config::no_granting_acl(&self.lease.parent).map_err(|_| REJECT)
    }

    fn receipt(&self) -> Result<(), Error> {
        if self.receipt_length == 0 || self.receipt_length > macos_config::MAX_CONFIGURATION_BYTES {
            return Err(REJECT);
        }
        checked_record(
            &self.lease.directory,
            RECEIPT,
            &self.receipt,
            self.receipt_length,
            self.receipt_digest,
        )
        .map(drop)
    }

    // A device review may be recorded offline. The stronger, bound host
    // requirement applies before even the first device intent.
    pub(crate) fn directory(&self, proposal: &DownloadProposal, now: u64) -> Result<File, Error> {
        if proposal.is_device_replacement() {
            self.store()?;
            let digest = match &self.lease.source {
                Source::Protected { proposal, .. } => proposal,
                #[cfg(test)]
                Source::Synthetic => return Err(REJECT),
            };
            if *digest != <[u8; 32]>::from(Sha256::digest(proposal.private_record().as_bytes())) {
                return Err(REJECT);
            }
            self.lease.recheck_for(now, &[RECEIPT])?;
            self.receipt()?;
        }
        self.lease.directory.try_clone().map_err(|_| REJECT)
    }

    // Outcome recording can still be necessary after expiry. Check the
    // record destinations independently of eligibility for new work.
    pub(crate) fn checked_journal(
        &self,
        journal: &File,
        length: usize,
        digest: [u8; 32],
    ) -> Result<Vec<u8>, Error> {
        if length > MAX_TOTAL {
            return Err(REJECT);
        }
        self.store()?;
        self.lease.check_directory(&[RECEIPT, RECORD])?;
        self.receipt()?;
        checked_record(&self.lease.directory, RECORD, journal, length, digest)
    }

    pub(crate) fn check_selection(&self, now: u64) -> Result<(), Error> {
        self.lease.recheck_for(now, &[RECEIPT, RECORD]).map(drop)
    }

    pub(crate) fn check_host(&self, now: u64) -> Result<(), Error> {
        if self.lease.host.is_none() {
            return Err(REJECT);
        }
        self.check_selection(now)
    }
}
