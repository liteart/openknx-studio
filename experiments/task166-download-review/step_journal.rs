// SPDX-License-Identifier: Apache-2.0
//! Internal synchronous intent journal. No dispatch, reopening, recovery,
//! permission issuer, IPC or hardware completion result exists here.
use super::{Digest, Error, PersistedReplacement, Sha256, successor::ExecutionBinding};
use knx_selected_product_parser::glass_lite_plan::{
    Event, ProposalScope, Readback, ReadbackLoadState, Reviewed, Step,
};
use knx_selected_product_parser::sha256;
use nix::fcntl::{OFlag, openat};
use nix::sys::stat::{Mode, fchmod};
use serde_json::{Value, json};
use std::{fs::File, io::Write, os::unix::fs::MetadataExt, path::Path, time::Instant};

const DIRECTORY: &str = "/private/var/db/org.openknxstudio.operator/execution";
pub(super) const RECORD: &str = "download-steps.jsonl";
const MAX_RECORD: usize = 2048;
pub(super) const MAX_TOTAL: usize = 64 * 1024;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum JournalError {
    Review(Error),
    Unavailable,
    Persistence,
    Stopped,
    InvalidOrder,
    InvalidOutcome,
    Cancelled,
    InvalidTime,
    Expired,
    UnsupportedPlan,
    HandoffRefused,
}
impl JournalError {
    pub(crate) fn key(&self) -> &'static str {
        match self {
            Self::Review(_) => "download_journal.review_rejected",
            Self::Unavailable => "download_journal.unavailable",
            Self::Persistence => "download_journal.persistence_failed",
            Self::Stopped => "download_journal.stopped",
            Self::InvalidOrder => "download_journal.invalid_order",
            Self::InvalidOutcome => "download_journal.invalid_outcome",
            Self::Cancelled => "download_journal.cancelled",
            Self::InvalidTime => "download_journal.clock_rollback",
            Self::Expired => "download_journal.expired",
            Self::UnsupportedPlan => "download_journal.unsupported_plan",
            Self::HandoffRefused => "download_journal.handoff_refused",
        }
    }
    pub(crate) fn english_fallback(&self) -> &'static str {
        "The one-shot download journal cannot advance. Independent inspection is required after any possible device operation."
    }
}

/// Supplied by a future internal adapter. These values never constitute proof
/// of physical origin. Bytes have no Debug or serialization implementation.
pub(crate) enum StepOutcome<'a> {
    Connected,
    Descriptor(u16),
    Property(&'a [u8]),
    AuthorizationLevel(u8),
    LoadState(ReadbackLoadState),
    VerifyMode(&'a [u8]),
    Memory {
        address: u16,
        data: &'a [u8],
    },
    RestartRetired {
        acknowledged: bool,
        disconnected: bool,
        seconds: u64,
    },
    Unknown,
    Failed,
}

pub(crate) struct Attempt<'a> {
    pub(crate) index: usize,
    pub(crate) step: &'a Step,
}

#[derive(PartialEq, Eq)]
enum State {
    Ready,
    ControlConfirmed(u8),
    Awaiting,
    Stopped,
    PostconditionsPending,
}

enum JournalHome {
    Standalone(File),
    Successor(Box<ExecutionBinding>),
}

pub(crate) struct StepJournal<'a> {
    steps: &'a [Step],
    device_replacement: bool,
    gateway: std::net::SocketAddrV4,
    target: knx_selected_product_parser::glass_lite_plan::Target,
    before_sha256: String,
    plan_sha256: String,
    proposal_sha256: String,
    // Keep cooperating enrollment and assertion writers excluded through cleanup.
    binding: Option<Box<ExecutionBinding>>,
    journal_hash: Sha256,
    parent: File,
    file: File,
    index: usize,
    state: State,
    last_time: u64,
    expires: u64,
    deadline: Instant,
    bytes: usize,
    #[cfg(test)]
    substitute_intent: bool,
    #[cfg(test)]
    fail_at: Option<usize>,
    #[cfg(test)]
    boundaries: usize,
    #[cfg(test)]
    expire_at_boundary: Option<usize>,
    #[cfg(test)]
    pub(crate) expire_after_terminal: bool,
    #[cfg(test)]
    shorten_after_persist: Option<(&'static str, usize, std::time::Duration)>,
}

pub(super) fn reserve(parent: &File, name: &str) -> Result<File, JournalError> {
    let file = openat(
        parent,
        name,
        OFlag::O_WRONLY | OFlag::O_CREAT | OFlag::O_EXCL | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
        Mode::S_IRUSR | Mode::S_IWUSR,
    )
    .map(File::from)
    .map_err(|_| JournalError::Unavailable)?;
    fchmod(&file, Mode::S_IRUSR | Mode::S_IWUSR).map_err(|_| JournalError::Unavailable)?;
    let meta = file.metadata().map_err(|_| JournalError::Unavailable)?;
    if !meta.is_file()
        || meta.uid() != nix::unistd::geteuid().as_raw()
        || meta.mode() & 0o7777 != 0o600
        || meta.nlink() != 1
    {
        return Err(JournalError::Unavailable);
    }
    crate::macos_config::no_granting_acl(&file).map_err(|_| JournalError::Unavailable)?;
    // An empty/partial reservation must block all future creation attempts.
    file.sync_all()
        .and_then(|_| parent.sync_all())
        .map_err(|_| JournalError::Persistence)?;
    Ok(file)
}

impl PersistedReplacement<'_> {
    /// Consumes the durable witness even when recheck or reservation fails.
    /// Caller must own the selected route lock; this creates no real adapter.
    pub(crate) fn journal<'a>(
        self,
        reviewed: &Reviewed<'a>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
    ) -> Result<StepJournal<'a>, JournalError> {
        self.recheck(reviewed, scope, before, now)
            .map_err(JournalError::Review)?;
        if self.proposal.is_device_replacement() {
            return Err(JournalError::Unavailable);
        }
        let parent = crate::macos_config::checked_fresh_execution_journal(Path::new(DIRECTORY))
            .map_err(|_| JournalError::Unavailable)?;
        StepJournal::create(
            self,
            reviewed,
            scope,
            before,
            now,
            JournalHome::Standalone(parent),
            None,
        )
    }

    pub(super) fn successor_journal<'a>(
        self,
        reviewed: &Reviewed<'a>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
        binding: ExecutionBinding,
    ) -> Result<StepJournal<'a>, JournalError> {
        self.recheck(reviewed, scope, before, now)
            .map_err(JournalError::Review)?;
        StepJournal::create(
            self,
            reviewed,
            scope,
            before,
            now,
            JournalHome::Successor(Box::new(binding)),
            None,
        )
    }

    #[cfg(test)]
    pub(crate) fn synthetic_journal<'a>(
        self,
        reviewed: &Reviewed<'a>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
        parent: &File,
        fail_at: Option<usize>,
    ) -> Result<StepJournal<'a>, JournalError> {
        self.recheck(reviewed, scope, before, now)
            .map_err(JournalError::Review)?;
        let metadata = parent.metadata().map_err(|_| JournalError::Unavailable)?;
        if !metadata.is_dir()
            || metadata.uid() != nix::unistd::geteuid().as_raw()
            || metadata.mode() & 0o777 != 0o700
        {
            return Err(JournalError::Unavailable);
        }
        StepJournal::create(
            self,
            reviewed,
            scope,
            before,
            now,
            JournalHome::Standalone(parent.try_clone().map_err(|_| JournalError::Unavailable)?),
            fail_at,
        )
    }
}

impl<'a> StepJournal<'a> {
    fn create(
        witness: PersistedReplacement<'_>,
        reviewed: &Reviewed<'a>,
        scope: ProposalScope,
        before: &Readback<'_>,
        now: u64,
        home: JournalHome,
        _fail_at: Option<usize>,
    ) -> Result<Self, JournalError> {
        let device_replacement = witness.proposal.is_device_replacement();
        let steps = if device_replacement {
            witness
                .proposal
                .device_steps(reviewed, scope, before, now)
                .map_err(|_| JournalError::UnsupportedPlan)?
        } else {
            reviewed
                .simulation_steps(before.target)
                .map_err(|_| JournalError::UnsupportedPlan)?
        };
        if steps.len() != 54
            || !matches!(
                steps[50..],
                [
                    Step::Restart,
                    Step::Disconnect,
                    Step::Retire,
                    Step::CheckPostconditions
                ]
            )
        {
            return Err(JournalError::UnsupportedPlan);
        }
        let comparison = reviewed
            .compare_readback(
                knx_selected_product_parser::glass_lite_plan::ReadbackStage::Before,
                before,
            )
            .map_err(|_| JournalError::UnsupportedPlan)?;
        let (parent, binding) = match home {
            JournalHome::Standalone(directory) => (directory, None),
            JournalHome::Successor(binding) => (
                binding
                    .directory(witness.proposal, now)
                    .map_err(JournalError::Review)?,
                Some(binding),
            ),
        };
        let file = reserve(&parent, RECORD)?;
        let expires = witness
            .expires
            .min(witness.proposal.expires_at_utc_seconds());
        let mut journal = Self {
            steps,
            device_replacement,
            gateway: scope.gateway,
            target: before.target,
            before_sha256: comparison.observed_image_sha256,
            plan_sha256: comparison.plan_sha256,
            proposal_sha256: witness.proposal.digest().to_owned(),
            binding,
            journal_hash: Sha256::new(),
            parent,
            file,
            index: 0,
            state: State::Ready,
            last_time: now,
            expires,
            deadline: witness.deadline,
            bytes: 0,
            #[cfg(test)]
            substitute_intent: false,
            #[cfg(test)]
            fail_at: _fail_at,
            #[cfg(test)]
            boundaries: 0,
            #[cfg(test)]
            expire_at_boundary: None,
            #[cfg(test)]
            expire_after_terminal: false,
            #[cfg(test)]
            shorten_after_persist: None,
        };
        let (schema, kind) = if journal.device_replacement {
            (2, "device_step_journal.v2")
        } else {
            (1, "download_step_journal.v1")
        };
        journal.persist(json!({"schema":schema,"kind":kind,
            "proposal_sha256":witness.proposal.digest(),"created_at_utc_seconds":now,
            "expires_at_utc_seconds":expires,"physical_success":false}))?;

        journal.finish_device_header(now)?;
        Ok(journal)
    }

    // The receipt and header have both reached disk. A failed handoff
    // must still leave a disposition if these destinations remain trusted.
    pub(in crate::root_passkey) fn finish_device_header(
        &mut self,
        now: u64,
    ) -> Result<(), JournalError> {
        let Some(binding) = self.binding.as_ref().filter(|_| self.device_replacement) else {
            return Ok(());
        };
        if self.index != 0 || self.state != State::Ready {
            return Err(JournalError::InvalidOrder);
        }
        let selection = binding.check_selection(now);
        if let Err(error) = self.check_records() {
            self.state = State::Stopped;
            return Err(error);
        }
        if let Err(error) = selection {
            return Err(self.stop(JournalError::Review(error), now));
        }
        if Instant::now() >= self.deadline {
            return Err(self.stop(JournalError::Expired, now));
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn substitute_after_device_intent_for_fixture(&mut self) {
        self.substitute_intent = true;
    }

    #[cfg(test)]
    pub(crate) fn review_digest_for_fixture(&self) -> &str {
        &self.proposal_sha256
    }

    #[cfg(test)]
    pub(crate) fn fault_after(&mut self, offset: usize) {
        self.fail_at = Some(self.boundaries + offset);
    }
    #[cfg(test)]
    pub(crate) fn expire_monotonic(&mut self) {
        self.deadline = Instant::now();
    }
    #[cfg(test)]
    pub(crate) fn expire_during_next_persist(&mut self) {
        self.expire_at_boundary = Some(self.boundaries + 2);
    }
    #[cfg(test)]
    pub(crate) fn shorten_after_unload_intent_for_fixture(
        &mut self,
        remaining: std::time::Duration,
    ) {
        self.shorten_after_persist = Some(("attempted", 10, remaining));
    }
    #[cfg(test)]
    pub(crate) fn shorten_after_verify_outcome_for_fixture(
        &mut self,
        remaining: std::time::Duration,
    ) -> Result<usize, JournalError> {
        let index = self
            .steps
            .iter()
            .position(|step| matches!(step, Step::EnableVerifyMode(_)))
            .ok_or(JournalError::UnsupportedPlan)?;
        self.shorten_after_persist = Some(("outcome", index, remaining));
        Ok(index)
    }
    fn boundary(&mut self) -> Result<(), JournalError> {
        #[cfg(test)]
        {
            let current = self.boundaries;
            self.boundaries += 1;
            if self.expire_at_boundary == Some(current) {
                self.deadline = Instant::now();
            }
            if self.fail_at == Some(current) {
                return Err(JournalError::Persistence);
            }
        }
        Ok(())
    }
    // Evidence writes and operation eligibility are separate. An actual
    // response must survive expiry if the evidence files remain intact.
    fn check_records(&self) -> Result<(), JournalError> {
        if self.device_replacement
            && let Some(binding) = &self.binding
        {
            binding
                .checked_journal(
                    &self.file,
                    self.bytes,
                    self.journal_hash.clone().finalize().into(),
                )
                .map(drop)
                .map_err(JournalError::Review)?;
        }
        Ok(())
    }

    fn check_binding(&self, now: u64) -> Result<(), JournalError> {
        if self.device_replacement {
            self.binding
                .as_ref()
                .ok_or(JournalError::Unavailable)?
                .check_host(now)
                .map_err(JournalError::Review)?;
            self.check_records()?;
        }
        Ok(())
    }

    fn persist(&mut self, record: Value) -> Result<(), JournalError> {
        // Stop first. No I/O error can leave a journal eligible to advance.
        let previous = std::mem::replace(&mut self.state, State::Stopped);
        let mut bytes = serde_json::to_vec(&record).map_err(|_| JournalError::Persistence)?;
        bytes.push(b'\n');
        if bytes.len() > MAX_RECORD || self.bytes + bytes.len() > MAX_TOTAL {
            return Err(JournalError::Persistence);
        }
        self.check_records()?;
        self.boundary()?;
        self.file
            .write_all(&bytes)
            .map_err(|_| JournalError::Persistence)?;
        self.boundary()?;
        self.file
            .sync_all()
            .map_err(|_| JournalError::Persistence)?;
        self.boundary()?;
        self.parent
            .sync_all()
            .map_err(|_| JournalError::Persistence)?;
        self.bytes += bytes.len();
        if self.device_replacement {
            self.journal_hash.update(&bytes);
            #[cfg(test)]
            if self.substitute_intent && record["kind"] == "attempted" {
                // Deterministic, same-length alteration in the temporary fixture.
                use std::os::unix::fs::FileExt;
                self.substitute_intent = false;
                self.file
                    .write_all_at(b"[", 0)
                    .map_err(|_| JournalError::Persistence)?;
            }
            self.check_records()?;
        }
        self.state = previous;
        #[cfg(test)]
        if let Some((kind, index, remaining)) = self.shorten_after_persist
            && record["kind"] == kind
            && record["index"].as_u64() == Some(index as u64)
        {
            // Trigger only after file and directory sync. The test can consume
            // authority, never create a new or longer witness lifetime.
            self.shorten_after_persist = None;
            if let Some(shortened) = Instant::now().checked_add(remaining) {
                self.deadline = self.deadline.min(shortened);
            }
        }
        Ok(())
    }
    fn stop(&mut self, error: JournalError, now: u64) -> JournalError {
        self.state = State::Stopped;
        if self
            .persist(json!({"kind":"stopped","index":self.index,
            "reason":error.key(),"observed_at_utc_seconds":now}))
            .is_err()
        {
            return JournalError::Persistence;
        }
        error
    }
    // The service connection may be older than the challenge. Its original
    // deadline remains a hard upper bound after the last reply.
    pub(crate) fn bind_device_review(
        &mut self,
        now: u64,
        deadline: Instant,
    ) -> Result<(), JournalError> {
        if !self.device_replacement || self.index != 0 || self.state != State::Ready {
            return Err(JournalError::InvalidOrder);
        }
        self.deadline = self.deadline.min(deadline);
        self.check_binding(now)?;
        if now < self.last_time {
            return Err(JournalError::InvalidTime);
        }
        if now >= self.expires || Instant::now() >= self.deadline {
            return Err(JournalError::Expired);
        }
        self.last_time = now;
        Ok(())
    }

    pub(crate) fn refuse_device_review(mut self, now: u64) -> Result<(), JournalError> {
        if !self.device_replacement || self.index != 0 || self.state != State::Ready {
            return Err(JournalError::InvalidOrder);
        }
        match self.stop(JournalError::HandoffRefused, now) {
            JournalError::HandoffRefused => Ok(()),
            error => Err(error),
        }
    }

    fn check(&mut self, now: u64, cancelled: bool) -> Result<(), JournalError> {
        if self.state == State::Stopped {
            return Err(JournalError::Stopped);
        }
        if let Err(error) = self.check_binding(now) {
            // Trust in the selection or evidence is lost. Never append
            // another record just to explain this failure.
            self.state = State::Stopped;
            return Err(error);
        }
        let error = if cancelled {
            Some(JournalError::Cancelled)
        } else if now < self.last_time {
            Some(JournalError::InvalidTime)
        } else if now >= self.expires || Instant::now() >= self.deadline {
            Some(JournalError::Expired)
        } else {
            None
        };
        if let Some(error) = error {
            return Err(self.stop(error, now));
        }
        self.last_time = now;
        Ok(())
    }
    // The write echo has already been durably recorded. A separate PID 14
    // read must match before the first memory intent can be persisted.
    pub(crate) fn confirm_control(
        &mut self,
        bytes: &[u8],
        now: u64,
        cancelled: bool,
    ) -> Result<(), JournalError> {
        self.check(now, cancelled)?;
        if self.index != 17 || self.state != State::Ready {
            return Err(self.stop(JournalError::InvalidOrder, now));
        }
        let Some(Step::EnableVerifyMode(mode)) = self.steps.get(16) else {
            return Err(self.stop(JournalError::InvalidOrder, now));
        };
        if bytes != [mode.enabled()] {
            return Err(self.stop(JournalError::InvalidOutcome, now));
        }
        self.state = State::ControlConfirmed(bytes[0]);
        Ok(())
    }

    /// None means only that independent postconditions are still required.
    /// A returned intent may be used once; a missing outcome prevents progress.
    pub(crate) fn next(
        &mut self,
        now: u64,
        cancelled: bool,
    ) -> Result<Option<Attempt<'a>>, JournalError> {
        self.check(now, cancelled)?;
        if self.state == State::PostconditionsPending {
            return Ok(None);
        }
        let mut intent = json!({"kind":"attempted","index":self.index,
            "through_index":if self.index == 50 {52} else {self.index},"at_utc_seconds":now});
        match (&self.state, self.index) {
            (State::ControlConfirmed(value), 17) => {
                intent["control_confirmation"] =
                    json!({"type":"property","length":1,"sha256":sha256(&[*value])});
            }
            (State::Ready, index) if index != 17 => {}
            _ => return Err(self.stop(JournalError::InvalidOrder, now)),
        }
        self.persist(intent)?;
        // Persistence may itself cross the monotonic deadline.
        self.check(now, cancelled)?;
        self.state = State::Awaiting;
        Ok(Some(Attempt {
            index: self.index,
            step: &self.steps[self.index],
        }))
    }
    pub(crate) fn record(
        &mut self,
        index: usize,
        outcome: StepOutcome<'_>,
        now: u64,
        cancelled: bool,
    ) -> Result<(), JournalError> {
        if self.state == State::Stopped {
            return Err(JournalError::Stopped);
        }
        if self.state != State::Awaiting || index != self.index {
            return Err(self.stop(JournalError::InvalidOrder, now));
        }
        let (matches, evidence) = outcome.compare(&self.steps[index]);
        self.persist(json!({"kind":"outcome","index":index,"at_utc_seconds":now,
            "through_index":if index == 50 {52} else {index},
            "matches":matches,"evidence":evidence}))?;
        // A response obtained during dispatch must survive cancellation,
        // expiry or clock rollback. Record it first, then stop without advancing.
        self.check(now, cancelled)?;
        if !matches {
            return Err(self.stop(JournalError::InvalidOutcome, now));
        }
        self.index += 1;
        self.state = State::Ready;
        if index == 50 {
            // The fork's restart service includes disconnect and retirement.
            // Preserve all approved intents without dispatching cleanup twice.
            self.persist(json!({"kind":"cleanup_accounted","indices":[51,52],
                "evidence":"included_in_restart_retirement","at_utc_seconds":now}))?;
            self.index = 53;
            self.persist(
                json!({"kind":"independent_postconditions_pending","index":53,
                "physical_success":false,"at_utc_seconds":now}),
            )?;
            self.state = State::PostconditionsPending;
        }
        Ok(())
    }
}

impl StepOutcome<'_> {
    fn compare(&self, step: &Step) -> (bool, Value) {
        let matches = match (step, self) {
            (Step::Connect, Self::Connected) => true,
            (Step::Descriptor(a), Self::Descriptor(b)) => a == b,
            (Step::Property { expected, .. }, Self::Property(bytes)) => expected == bytes,
            // The selected policy requires level zero. It grants no operator permission.
            (Step::AuthorizeOnce, Self::AuthorizationLevel(0)) => true,
            (Step::Load { event, .. }, Self::LoadState(state)) => {
                *state
                    == match event {
                        Event::Unload => ReadbackLoadState::Unloaded,
                        Event::Start => ReadbackLoadState::Loading,
                        Event::Complete => ReadbackLoadState::Loaded,
                    }
            }
            (
                Step::Allocate { .. } | Step::Task { .. },
                Self::LoadState(ReadbackLoadState::Loading),
            ) => true,
            (Step::EnableVerifyMode(mode), Self::VerifyMode(bytes)) => *bytes == [mode.enabled()],
            (
                Step::Memory { address, data },
                Self::Memory {
                    address: observed,
                    data: bytes,
                },
            ) => address == observed && data == bytes,
            (
                Step::Restart,
                Self::RestartRetired {
                    acknowledged: true,
                    disconnected: true,
                    seconds,
                },
            ) => *seconds >= 6,
            _ => false,
        };
        // Bound diagnostics before hashing any caller-owned slice. Raw bytes
        // never reach the journal, including rejected or unknown responses.
        let blob = |kind, bytes: &[u8]| {
            if bytes.len() > 52 {
                json!({"type":kind,"oversized":true})
            } else {
                json!({"type":kind,"length":bytes.len(),"sha256":sha256(bytes)})
            }
        };
        let evidence = match self {
            Self::Connected => json!({"type":"connected"}),
            Self::Descriptor(value) => json!({"type":"descriptor","value":value}),
            Self::Property(bytes) => blob("property", bytes),
            Self::AuthorizationLevel(level) => json!({"type":"authorization_level","value":level}),
            Self::LoadState(state) => json!({"type":"load_state","value":match state {
                ReadbackLoadState::Loaded => "loaded", ReadbackLoadState::Unloaded => "unloaded",
                ReadbackLoadState::Loading => "loading", ReadbackLoadState::Unknown => "unknown",
            }}),
            Self::VerifyMode(bytes) => blob("verify_mode", bytes),
            Self::Memory { address, data } => {
                json!({"type":"memory","address":address,"data":blob("bytes",data)})
            }
            Self::RestartRetired {
                acknowledged,
                disconnected,
                seconds,
            } => json!({"type":"restart_retired",
                "acknowledged":acknowledged,"disconnected":disconnected,"seconds":seconds}),
            Self::Unknown => json!({"type":"unknown"}),
            Self::Failed => json!({"type":"failed"}),
        };
        (matches, evidence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_memory_and_restart_require_exact_bytes_and_complete_retirement() {
        let step = Step::Memory {
            address: 0x456c,
            data: vec![0xa5; 52],
        };
        assert!(
            StepOutcome::Memory {
                address: 0x456c,
                data: &[0xa5; 52]
            }
            .compare(&step)
            .0
        );
        for outcome in [
            StepOutcome::Memory {
                address: 0x456d,
                data: &[0xa5; 52],
            },
            StepOutcome::Memory {
                address: 0x456c,
                data: &[0xa5; 51],
            },
            StepOutcome::Memory {
                address: 0x456c,
                data: &[0x5a; 52],
            },
            StepOutcome::Unknown,
        ] {
            assert!(!outcome.compare(&step).0);
        }
        for (acknowledged, disconnected, seconds) in
            [(false, true, 6), (true, false, 6), (true, true, 5)]
        {
            assert!(
                !StepOutcome::RestartRetired {
                    acknowledged,
                    disconnected,
                    seconds
                }
                .compare(&Step::Restart)
                .0
            );
        }
        assert!(!StepOutcome::Unknown.compare(&Step::Restart).0);
        assert!(
            StepOutcome::RestartRetired {
                acknowledged: true,
                disconnected: true,
                seconds: 6
            }
            .compare(&Step::Restart)
            .0
        );
    }
}
