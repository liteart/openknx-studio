// SPDX-License-Identifier: Apache-2.0
//! One fixed follow-up to the reviewed property operation. No IPC, device
//! selection, installation, recovery decision or import of a stored grant.
use super::{
    Digest, Error, ProposalScope, Readback, RequestChallengeResponse, Reviewed,
    RootPasskeyVerifier, Sha256,
    step_journal::{self, StepJournal},
};
#[cfg(test)]
use crate::enrollment_store;
use crate::{assertion_store, macos_config, root_passkey::unique_json};
use knx_selected_product_parser::glass_lite_plan::OperatorReview;
use nix::fcntl::{OFlag, openat};
use nix::sys::stat::Mode;
use serde::{Deserialize, Serialize};
use std::{fs::File, io::Write, os::unix::fs::MetadataExt};
use webauthn_rs::prelude::Passkey;

#[path = "execution_binding.rs"]
mod execution_binding;
pub(super) use execution_binding::ExecutionBinding;

#[path = "host_binding.rs"]
mod host_binding;
#[path = "material.rs"]
pub(crate) mod material;
#[path = "presentation.rs"]
pub(crate) mod presentation;
#[path = "property_history.rs"]
mod property_history;

#[path = "preparation.rs"]
pub(crate) mod preparation;

const REJECT: Error = Error::ProtectedLedgerUnavailable;
const NEXT: &str = "replacement-execution";
const SAMPLING: &str = "sampling.pending";
const RECEIPT: &str = "replacement-assertion.json";
const SELECTION: &str = "replacement-selection.json";

/// The previous operation must have been restored and closed.
#[derive(Clone, Copy)]
pub(crate) struct Pins {
    pub(crate) property_plan: [u8; 32],
    pub(crate) assertion: [u8; 32],
}

/// A protected selection limits review to one precomputed proposal.
/// It carries neither the assertion itself nor a grant.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Selection {
    schema: u8,
    property_plan_sha256: [u8; 32],
    property_file_sha256: [u8; 32],
    spent_assertion_sha256: [u8; 32],
    material_sha256: [u8; 32],
    proposal_sha256: [u8; 32],
    expires_at_utc_seconds: u64,
}

enum Source {
    Protected {
        file: [u8; 32],
        material: [u8; 32],
        proposal: [u8; 32],
        expires: u64,
    },
    #[cfg(test)]
    Synthetic,
}

impl Source {
    fn check(&self, parent: &File, now: u64) -> Result<(), Error> {
        match self {
            Self::Protected {
                file,
                material,
                expires,
                ..
            } => {
                if now >= *expires {
                    return Err(Error::Expired);
                }
                if <[u8; 32]>::from(Sha256::digest(snapshot(parent, SELECTION)?)) != *file {
                    return Err(REJECT);
                }
                material::checked_files(parent, *material)?;
            }
            #[cfg(test)]
            Self::Synthetic => {}
        }
        Ok(())
    }

    fn matches(&self, parent: &File, review: &OperatorReview<'_>) -> bool {
        match self {
            Self::Protected {
                proposal,
                expires,
                material,
                ..
            } => {
                let actual = review.proposal();
                actual.expires_at_utc_seconds() == *expires
                    && material::matching_purpose(parent, *material, actual.is_device_replacement())
                    && <[u8; 32]>::from(Sha256::digest(actual.private_record().as_bytes()))
                        == *proposal
            }
            #[cfg(test)]
            Self::Synthetic => !review.proposal().is_device_replacement(),
        }
    }
}

// Task-153 schema 1, before replacement reviews were supported.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Spent {
    schema: u8,
    issuer: String,
    enrollment_sha256: [u8; 32],
    assertion_sha256: [u8; 32],
    plan_digest: [u8; 32],
    verified_at_utc_seconds: u64,
    expires_at_utc_seconds: u64,
    credential: Passkey,
    physical_authorization: bool,
}

fn snapshot(parent: &File, name: &str) -> Result<Vec<u8>, Error> {
    #[cfg(not(test))]
    {
        macos_config::read_checked_leaf(parent, std::ffi::OsStr::new(name))
            .map(|value| value.as_bytes().to_vec())
            .map_err(|_| REJECT)
    }
    #[cfg(test)]
    {
        // Same fixed filenames under a private owner-controlled test directory.
        use std::io::Read;
        let file = File::from(
            openat(
                parent,
                name,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| REJECT)?,
        );
        let m = file.metadata().map_err(|_| REJECT)?;
        if !m.is_file()
            || m.mode() & 0o7777 != 0o600
            || m.nlink() != 1
            || m.uid() != nix::unistd::geteuid().as_raw()
        {
            return Err(REJECT);
        }
        macos_config::no_granting_acl(&file).map_err(|_| REJECT)?;
        let mut bytes = Vec::new();
        file.take(macos_config::MAX_CONFIGURATION_BYTES as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| REJECT)?;
        if bytes.len() > macos_config::MAX_CONFIGURATION_BYTES || m.len() != bytes.len() as u64 {
            return Err(REJECT);
        }
        Ok(bytes)
    }
}

fn load(
    parent: &File,
    pins: Pins,
    now: u64,
) -> Result<(RootPasskeyVerifier, property_history::History), Error> {
    macos_config::ensure_no_activation_fence(parent).map_err(|_| REJECT)?;
    let bytes = snapshot(parent, "verified-assertion.json")?;
    if pins.property_plan == [0; 32]
        || pins.assertion == [0; 32]
        || <[u8; 32]>::from(Sha256::digest(&bytes)) != pins.assertion
    {
        return Err(REJECT);
    }
    let spent: Spent = unique_json(&bytes).map_err(|_| REJECT)?;
    let mut verifier = RootPasskeyVerifier::from_record(&snapshot(parent, "config.json")?)?;
    if spent.schema != 1
        || spent.physical_authorization
        || spent.plan_digest != pins.property_plan
        || spent.assertion_sha256 == [0; 32]
        || spent.verified_at_utc_seconds == 0
        || spent.verified_at_utc_seconds > now
        || spent.verified_at_utc_seconds >= spent.expires_at_utc_seconds
        || spent.enrollment_sha256 != verifier.enrollment_sha256
        || spent.issuer != verifier.issuer
        || spent.credential.cred_id() != verifier.credential.cred_id()
        || spent.credential.get_public_key() != verifier.credential.get_public_key()
    {
        return Err(REJECT);
    }
    // Keep the updated counter and backup state, never a pending challenge.
    let history = property_history::checked_history(parent, &spent, now)?;
    verifier.credential = spent.credential;
    Ok((verifier, history))
}

fn private_directory(parent: &File, name: &str) -> Result<File, Error> {
    let dir = File::from(
        openat(
            parent,
            name,
            OFlag::O_DIRECTORY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_RDONLY,
            Mode::empty(),
        )
        .map_err(|_| REJECT)?,
    );
    let m = dir.metadata().map_err(|_| REJECT)?;
    if !m.is_dir() || m.uid() != nix::unistd::geteuid().as_raw() || m.mode() & 0o7777 != 0o700 {
        return Err(REJECT);
    }
    macos_config::no_granting_acl(&dir).map_err(|_| REJECT)?;
    Ok(dir)
}

fn execution_directory(parent: &File, names: &[&str]) -> Result<File, Error> {
    let dir = private_directory(parent, NEXT)?;
    let mut entries = rustix::fs::Dir::read_from(&dir).map_err(|_| REJECT)?;
    let mut count = 0;
    while let Some(entry) = entries.read() {
        let entry = entry.map_err(|_| REJECT)?;
        let name = entry.file_name().to_bytes();
        if matches!(name, b"." | b"..") {
            continue;
        }
        if count >= names.len() || !names.iter().any(|wanted| wanted.as_bytes() == name) {
            return Err(REJECT);
        }
        count += 1;
    }
    if count != names.len() {
        return Err(REJECT);
    }
    Ok(dir)
}

fn fresh(parent: &File) -> Result<File, Error> {
    execution_directory(parent, &[])
}

/// Holding the exclusive file through cleanup prevents an inode from being
/// recycled and a different reservation being mistaken for our own.
pub(crate) struct PendingSample(File);

/// The predecessor identifies a single local commissioning path. Keep
/// its shared store locked before opening even the first read session.
/// This excludes cooperating brokers, not independent tools on the bus.
pub(crate) struct RouteLease {
    host: Option<host_binding::Binding>,
    parent: File,
    directory: File,
    history: property_history::History,
    lock: File,
    pins: Pins,
    source: Source,
    acquired: u64,
}

impl RouteLease {
    #[cfg(not(test))]
    pub(crate) fn acquire(
        now: u64,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<(Self, material::Prepared), Error> {
        if nix::unistd::geteuid().as_raw() != 0 || nix::unistd::getegid().as_raw() != 0 {
            return Err(REJECT);
        }
        let parent = macos_config::checked_directory(
            std::path::Path::new(macos_config::CONFIGURATION)
                .parent()
                .ok_or(REJECT)?,
        )
        .map_err(|_| REJECT)?;
        Self::selected(parent, now)?.prepare(cancel)
    }

    #[cfg(test)]
    pub(crate) fn selected_fixture(parent: &File, now: u64) -> Result<Self, Error> {
        Self::selected(parent.try_clone().map_err(|_| REJECT)?, now)
    }

    fn selected(parent: File, now: u64) -> Result<Self, Error> {
        let lock = host_binding::existing_lock(&parent)?;
        let bytes = snapshot(&parent, SELECTION)?;
        // Serde can also decode a struct from a positional array.
        if bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{') {
            return Err(REJECT);
        }
        let selection: Selection = unique_json(&bytes).map_err(|_| REJECT)?;
        if selection.schema != 2
            || selection.proposal_sha256 == [0; 32]
            || selection.material_sha256 == [0; 32]
        {
            return Err(REJECT);
        }
        let pins = Pins {
            property_plan: selection.property_plan_sha256,
            assertion: selection.spent_assertion_sha256,
        };
        let source = Source::Protected {
            file: Sha256::digest(bytes).into(),
            material: selection.material_sha256,
            proposal: selection.proposal_sha256,
            expires: selection.expires_at_utc_seconds,
        };
        let lease = Self::locked(parent, lock, pins, source, now)?;
        if lease.history.property_file != selection.property_file_sha256 {
            return Err(REJECT);
        }
        lease.source.check(&lease.parent, now)?;
        Ok(lease)
    }

    #[cfg(test)]
    pub(crate) fn synthetic(parent: &File, pins: Pins, now: u64) -> Result<Self, Error> {
        let m = parent.metadata().map_err(|_| REJECT)?;
        if !m.is_dir() || m.uid() != nix::unistd::geteuid().as_raw() || m.mode() & 0o7777 != 0o700 {
            return Err(REJECT);
        }
        let lock = enrollment_store::exclusive_store_lock(parent).map_err(|_| REJECT)?;
        Self::locked(
            parent.try_clone().map_err(|_| REJECT)?,
            lock,
            pins,
            Source::Synthetic,
            now,
        )
    }

    fn locked(
        parent: File,
        lock: File,
        pins: Pins,
        source: Source,
        now: u64,
    ) -> Result<Self, Error> {
        let directory = fresh(&parent)?;
        let (_, history) = load(&parent, pins, now)?;
        Ok(Self {
            host: None,
            parent,
            directory,
            history,
            lock,
            pins,
            source,
            acquired: now,
        })
    }

    pub(crate) fn route(&self) -> (std::net::SocketAddrV4, &str) {
        (self.history.gateway, &self.history.target)
    }

    /// Reserve before first possible contact. A crash or uncertain close
    /// leaves a nonempty directory, so a later process cannot reacquire.
    pub(crate) fn reserve_sample(
        &self,
        now: u64,
        expires: u64,
    ) -> Result<PendingSample, step_journal::JournalError> {
        let limit = match self.source {
            Source::Protected { expires, .. } => expires,
            #[cfg(test)]
            Source::Synthetic => u64::MAX,
        };
        if expires > limit || now >= expires {
            return Err(step_journal::JournalError::Expired);
        }
        self.recheck(now)
            .map_err(step_journal::JournalError::Review)?;
        step_journal::reserve(&self.directory, SAMPLING).map(PendingSample)
    }

    fn check_marker(&self, pending: &PendingSample) -> Result<(), Error> {
        let file = File::from(
            openat(
                &self.directory,
                SAMPLING,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| REJECT)?,
        );
        let held = pending.0.metadata().map_err(|_| REJECT)?;
        let current = file.metadata().map_err(|_| REJECT)?;
        if (current.dev(), current.ino()) != (held.dev(), held.ino())
            || !current.is_file()
            || current.nlink() != 1
            || current.len() != 0
            || current.uid() != nix::unistd::geteuid().as_raw()
            || current.mode() & 0o7777 != 0o600
        {
            return Err(REJECT);
        }
        macos_config::no_granting_acl(&file).map_err(|_| REJECT)
    }

    pub(crate) fn check_sampling(&self, now: u64, pending: &PendingSample) -> Result<(), Error> {
        self.recheck_for(now, &[SAMPLING])?;
        self.check_marker(pending)
    }

    pub(crate) fn release_closed_sample(
        &self,
        pending: PendingSample,
    ) -> Result<(), step_journal::JournalError> {
        use nix::unistd::{UnlinkatFlags, unlinkat};
        self.check_directory(&[SAMPLING])
            .and_then(|()| self.check_marker(&pending))
            .map_err(step_journal::JournalError::Review)?;
        unlinkat(&self.directory, SAMPLING, UnlinkatFlags::NoRemoveDir)
            .map_err(|_| step_journal::JournalError::Persistence)?;
        self.directory
            .sync_all()
            .map_err(|_| step_journal::JournalError::Persistence)
    }

    fn check_directory(&self, names: &[&str]) -> Result<(), Error> {
        let current = execution_directory(&self.parent, names)?;
        let old = self.directory.metadata().map_err(|_| REJECT)?;
        let new = current.metadata().map_err(|_| REJECT)?;
        if (old.dev(), old.ino()) != (new.dev(), new.ino()) {
            return Err(REJECT);
        }
        Ok(())
    }

    fn recheck(&self, now: u64) -> Result<RootPasskeyVerifier, Error> {
        self.recheck_for(now, &[])
    }

    fn recheck_for(&self, now: u64, names: &[&str]) -> Result<RootPasskeyVerifier, Error> {
        if now < self.acquired {
            return Err(Error::InvalidTime);
        }
        self.source.check(&self.parent, now)?;
        host_binding::same_lock(&self.parent, &self.lock)?;
        if let Some(bound) = &self.host {
            bound.check(&self.parent)?;
        }
        let (verifier, history) = load(&self.parent, self.pins, now)?;
        self.check_directory(names)?;
        if history != self.history {
            return Err(REJECT);
        }
        Ok(verifier)
    }

    pub(crate) fn begin(
        self,
        review: OperatorReview<'_>,
        now: u64,
    ) -> Result<(Successor<'_>, RequestChallengeResponse), Error> {
        let (gateway, target) = review.proposal().route();
        if gateway != self.history.gateway
            || target.to_string() != self.history.target
            || !self.source.matches(&self.parent, &review)
        {
            return Err(Error::PlanMismatch);
        }
        let mut verifier = self.recheck(now)?;
        let challenge = verifier.begin_replacement(review.proposal(), now)?;
        Ok((
            Successor {
                lease: self,
                verifier,
                review,
            },
            challenge,
        ))
    }
}

pub(crate) struct Successor<'a> {
    lease: RouteLease,
    verifier: RootPasskeyVerifier,
    review: OperatorReview<'a>,
}

impl<'a> Successor<'a> {
    #[cfg(test)]
    pub(crate) fn synthetic(
        parent: &File,
        pins: Pins,
        review: OperatorReview<'a>,
        now: u64,
    ) -> Result<(Self, RequestChallengeResponse), Error> {
        RouteLease::synthetic(parent, pins, now)?.begin(review, now)
    }

    /// Keep the exact verified records available through the ceremony.
    pub(crate) fn review(&self) -> &OperatorReview<'a> {
        &self.review
    }

    pub(crate) fn finish<'p>(
        self,
        response: &[u8],
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<StepJournal<'p>, Error> {
        self.complete(response, reviewed, scope, before, now, false)
    }

    #[cfg(test)]
    pub(crate) fn carries_credential(&self, value: &serde_json::Value) -> bool {
        serde_json::to_value(&self.verifier.credential).is_ok_and(|actual| &actual == value)
    }

    #[cfg(test)]
    pub(crate) fn interrupt<'p>(
        self,
        response: &[u8],
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<StepJournal<'p>, Error> {
        self.complete(response, reviewed, scope, before, now, true)
    }

    fn complete<'p>(
        mut self,
        response: &[u8],
        reviewed: &Reviewed<'p>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
        interrupt: bool,
    ) -> Result<StepJournal<'p>, Error> {
        let proposal = self.review.proposal();
        proposal
            .recheck(reviewed, scope, before, now)
            .map_err(|_| Error::PlanMismatch)?;
        let mut written = None;
        let witness = self
            .verifier
            .store_replacement(proposal, response, now, |record| {
                use assertion_store::Error as Store;
                // Check again under the same lock after the operator interaction.
                self.lease
                    .recheck(now)
                    .map_err(|_| Store::ConfigurationChanged)?;
                #[derive(serde::Serialize)]
                struct Receipt<'r> {
                    schema: u8,
                    predecessor_sha256: [u8; 32],
                    property_history_sha256: [u8; 32],
                    replacement_assertion: &'r super::VerifiedAssertionRecord<'r>,
                }
                let bytes = serde_json::to_vec(&Receipt {
                    schema: 2,
                    predecessor_sha256: self.lease.pins.assertion,
                    property_history_sha256: self.lease.history.digest,
                    replacement_assertion: record,
                })
                .map_err(|_| Store::RecordRejected)?;
                if bytes.len() > macos_config::MAX_CONFIGURATION_BYTES {
                    return Err(Store::RecordRejected);
                }
                let mut file = step_journal::reserve(&self.lease.directory, RECEIPT)
                    .map_err(|_| Store::Unavailable)?;
                if interrupt {
                    return Err(Store::Io);
                }
                file.write_all(&bytes)
                    .and_then(|_| file.sync_all())
                    .and_then(|_| self.lease.directory.sync_all())
                    .map_err(|_| Store::Io)?;
                written = Some((file, bytes.len(), Sha256::digest(&bytes).into()));
                Ok(())
            })?;
        let (file, length, digest) = written.ok_or(REJECT)?;
        let binding = ExecutionBinding::new(self.lease, file, length, digest);
        witness
            .successor_journal(reviewed, scope, before, now, binding)
            .map_err(|_| REJECT)
    }
}
