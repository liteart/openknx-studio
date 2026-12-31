// SPDX-License-Identifier: Apache-2.0
//! One admitted device review selects the foreground writer's route.
//! The separate rehearsal and all test transports are loopback only.
mod device_dispatch;
use crate::operator_connection::review_channel::device_before::{DeviceRoute, SelectedBefore};
pub(crate) use device_dispatch::ClosedJournal;
mod selections;

use super::super::successor::RouteLease;
use super::{Attempt, JournalError, State, StepJournal, StepOutcome};
use knust::{
    protocol::{
        AuthorizeRequest, IndividualAddress, LoadState, LoadStateRead, MemoryRead,
        PropertyValueRead,
        path_capacity::{CapacityObservation, ManagementPathCapacity, RouterPath},
    },
    transport::{
        Tunnel,
        gateway_disconnect::GatewayDisconnectAttempt,
        management_session::{
            BasicRestartObservation, ConnectedAuthorize, ConnectedBasicRestart, ManagementSession,
            ManagementSessionError, ManagementSessionStatus,
        },
        tunnelling_features::TunnelMaxApduRead,
    },
};
use knx_selected_product_parser::glass_lite_plan::{
    PROFILE_COMPARISON, PROFILE_DEVICE_CAPACITY, Readback, ReadbackComparison, ReadbackLoadState,
    ReadbackOutcome, ReadbackSpan, ReadbackStage, Reviewed, Step, Target,
};
use selections::{Connected, Selections};
use std::{
    cell::Cell,
    io::Write,
    net::{Ipv4Addr, SocketAddrV4},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::runtime::Runtime;

const LIMIT: Duration = Duration::from_secs(5);
const RETIRE: Duration = Duration::from_secs(12);
const SPANS: [(u16, usize); 5] = [
    (0x4000, 1),
    (0x4003, 2),
    (0x4201, 3),
    (0x4400, 364),
    (0x456c, 498),
];
const SECTION_COUNT: usize = 13;
const SECTION_BYTES: usize = 96;

// The continuous Before measured on the selected device in Task-182.
// A single observation sets a refusal floor, never a timing guarantee.
const OBSERVED_BEFORE: Duration = Duration::from_millis(12_533);
const JOURNAL_MARGIN: Duration = Duration::from_secs(2);
const POST_TAIL: Duration = RETIRE.saturating_add(LIMIT).saturating_add(JOURNAL_MARGIN);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Schedule {
    stage: Duration,
    restart_tail: Duration,
    configure_tail: Duration,
    unload: Duration,
    pub(crate) dispatch: Duration,
}

impl Schedule {
    // Reserve one work interval for each full comparison and the intervening
    // configuration. Keep the fork's retirement and cleanup caps separate.
    const fn new(stage: Duration) -> Self {
        let restart_tail = LIMIT.saturating_add(stage).saturating_add(POST_TAIL);
        let configure_tail = RETIRE.saturating_add(restart_tail);
        let unload = stage.saturating_add(configure_tail);
        Self {
            stage,
            restart_tail,
            configure_tail,
            unload,
            dispatch: stage.saturating_add(unload),
        }
    }

    pub(crate) fn for_locked_before(observed: Duration) -> Result<Self, Failure> {
        if observed.is_zero() || observed > Duration::from_secs(90) {
            return Err(Failure::Budget);
        }
        // Keep at least one whole observed cycle, one full request timeout
        // and a filing margin per interval. Round up, never truncate.
        let sample = observed.max(OBSERVED_BEFORE);
        let seconds = sample.as_secs() + u64::from(sample.subsec_nanos() != 0);
        Ok(Self::new(
            Duration::from_secs(seconds) + LIMIT + JOURNAL_MARGIN,
        ))
    }
}

// The original rehearsal has no locked continuous measurement.
const SIMULATION: Schedule = Schedule::new(Duration::from_secs(20));

struct WorkWindow {
    deadline: Instant,
    reserve: Duration,
}

fn authority_remaining(
    wall: Duration,
    expires: u64,
    monotonic: Duration,
    last_wall: Duration,
    cancelled: bool,
) -> Result<Duration, Failure> {
    if cancelled {
        return Err(Failure::Cancelled);
    }
    if wall < last_wall {
        return Err(Failure::Expired);
    }
    Duration::from_secs(expires)
        .checked_sub(wall)
        .map(|left| left.min(monotonic))
        .filter(|left| !left.is_zero())
        .ok_or(Failure::Expired)
}

fn work_budget(
    left: Duration,
    stage_left: Duration,
    reserve: Duration,
    limit: Duration,
) -> Result<Duration, Failure> {
    left.checked_sub(reserve)
        .map(|left| left.min(stage_left).min(limit))
        .filter(|left| !left.is_zero())
        .ok_or(Failure::Budget)
}

fn require_window(left: Duration, required: Duration) -> Result<(), Failure> {
    if left <= required {
        Err(Failure::Budget)
    } else {
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Section {
    pub(crate) span: usize,
    pub(crate) address: u16,
    pub(crate) length: usize,
}

fn section_schedule() -> Result<[Section; SECTION_COUNT], Failure> {
    let mut sections = [Section::default(); SECTION_COUNT];
    let mut index = 0;
    for (span, (base, length)) in SPANS.into_iter().enumerate() {
        let mut offset = 0;
        while offset < length {
            let slot = sections.get_mut(index).ok_or(Failure::Selection)?;
            let size = (length - offset).min(SECTION_BYTES);
            *slot = Section {
                span,
                address: base.checked_add(offset as u16).ok_or(Failure::Selection)?,
                length: size,
            };
            offset += size;
            index += 1;
        }
    }
    if index != SECTION_COUNT {
        return Err(Failure::Selection);
    }
    Ok(sections)
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SectionReport {
    pub(crate) section: Option<Section>,
    pub(crate) cleanup: Cleanup,
    pub(crate) failure: Option<&'static str>,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct SamplingReport {
    pub(crate) sections: [SectionReport; SECTION_COUNT],
}

impl SamplingReport {
    fn closure_known(&self) -> bool {
        self.sections.iter().all(|section| {
            section.cleanup.device_close != Some(false)
                && section.cleanup.gateway_close != Some(false)
        })
    }
}

// Accept exactly the next scheduled section. Neither partial vectors nor a
// resumable cursor escape this function on any error.
fn assemble_sections(
    target: Target,
    mut read: impl FnMut(Section) -> Result<(Section, Vec<u8>), Failure>,
) -> Result<Sample, Failure> {
    let mut data: [Vec<u8>; 5] = Default::default();
    for expected in section_schedule()? {
        let (observed, bytes) = read(expected)?;
        if observed != expected
            || bytes.len() != expected.length
            || SPANS[expected.span]
                .0
                .checked_add(data[expected.span].len() as u16)
                != Some(expected.address)
        {
            return Err(Failure::Readback);
        }
        data[expected.span].extend_from_slice(&bytes);
    }
    if data
        .iter()
        .zip(SPANS)
        .any(|(bytes, (_, length))| bytes.len() != length)
    {
        return Err(Failure::Readback);
    }
    Ok(Sample { target, data })
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    Route,
    Runtime,
    Gateway,
    Capacity,
    Session,
    Identity,
    LoadState,
    Readback,
    Changed,
    Authorization,
    Selection,
    Exchange,
    MemoryDeadline,
    Restart(RestartFailure),
    Cleanup,
    Cancelled,
    Expired,
    Budget,
    Journal(JournalError),
}
impl Failure {
    pub(crate) fn key(&self) -> &'static str {
        match self {
            Self::Route => "download_link.route",
            Self::Runtime => "download_link.runtime",
            Self::Gateway => "download_link.gateway",
            Self::Capacity => "download_link.capacity",
            Self::Session => "download_link.session",
            Self::Identity => "download_link.identity",
            Self::LoadState => "download_link.load_state",
            Self::Readback => "download_link.readback",
            Self::Changed => "download_link.changed",
            Self::Authorization => "download_link.authorization",
            Self::Selection => "download_link.selection",
            Self::Exchange => "download_link.exchange",
            Self::MemoryDeadline => "download_link.memory_deadline",
            Self::Restart(reason) => reason.key(),
            Self::Cleanup => "download_link.cleanup",
            Self::Cancelled => "download_link.cancelled",
            Self::Expired => "download_link.expired",
            Self::Budget => "download_link.insufficient_window",
            Self::Journal(error) => error.key(),
        }
    }

    pub(crate) fn restart(error: ManagementSessionError) -> Self {
        Self::Restart(match error {
            ManagementSessionError::Deadline => RestartFailure::Deadline,
            ManagementSessionError::Budget => RestartFailure::Budget,
            ManagementSessionError::GatewayRejected(_) => RestartFailure::GatewayRejected,
            ManagementSessionError::NetworkRejected => RestartFailure::NetworkRejected,
            ManagementSessionError::PeerDisconnected => RestartFailure::PeerDisconnected,
            ManagementSessionError::TargetSequence => RestartFailure::TargetSequence,
            ManagementSessionError::TargetNak => RestartFailure::TargetNak,
            ManagementSessionError::TargetAckTimeout => RestartFailure::TargetAckTimeout,
            ManagementSessionError::IdleExpired => RestartFailure::IdleExpired,
            ManagementSessionError::InvalidState => RestartFailure::InvalidState,
            ManagementSessionError::InvalidRestartTimeout => RestartFailure::InvalidRestartTimeout,
            ManagementSessionError::Transport(_) => RestartFailure::Transport,
            _ => RestartFailure::Other,
        })
    }
}

// Categories describe only the error returned by the pinned combined restart,
// disconnect and retirement API. They identify neither the failing phase nor
// an earlier error masked by cleanup. Never retain payloads or raw error text.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RestartFailure {
    Deadline,
    Budget,
    GatewayRejected,
    NetworkRejected,
    PeerDisconnected,
    TargetSequence,
    TargetNak,
    TargetAckTimeout,
    IdleExpired,
    InvalidState,
    InvalidRestartTimeout,
    Transport,
    Other,
}

impl RestartFailure {
    fn key(&self) -> &'static str {
        match self {
            Self::Deadline => "download_link.restart_deadline",
            Self::Budget => "download_link.restart_budget",
            Self::GatewayRejected => "download_link.restart_gateway_rejected",
            Self::NetworkRejected => "download_link.restart_network_rejected",
            Self::PeerDisconnected => "download_link.restart_peer_disconnected",
            Self::TargetSequence => "download_link.restart_target_sequence",
            Self::TargetNak => "download_link.restart_target_nak",
            Self::TargetAckTimeout => "download_link.restart_target_ack_timeout",
            Self::IdleExpired => "download_link.restart_idle_expired",
            Self::InvalidState => "download_link.restart_invalid_state",
            Self::InvalidRestartTimeout => "download_link.restart_invalid_timeout",
            Self::Transport => "download_link.restart_transport",
            Self::Other => "download_link.restart",
        }
    }
}
impl From<JournalError> for Failure {
    fn from(value: JournalError) -> Self {
        Self::Journal(value)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub(crate) result: Result<ReadbackOutcome, Failure>,
    pub(crate) sessions: [Cleanup; 2],
    pub(crate) quarantine: bool,
}

#[derive(Default, Debug, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Cleanup {
    pub(crate) device_close: Option<bool>,
    pub(crate) gateway_close: Option<bool>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(u64::MAX, |t| t.as_secs())
}

struct Driver<'a> {
    schedule: Schedule,
    work: Option<WorkWindow>,
    last_wall: Cell<Duration>,
    rt: Runtime,
    cancel: &'a AtomicBool,
    reviewed: &'a Reviewed<'a>,
    target: Target,
    expires: u64,
    deadline: Instant,
    last_time: u64,
}

impl Driver<'_> {
    fn remaining(&self) -> Result<Duration, Failure> {
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Failure::Expired)?;
        let monotonic = self
            .deadline
            .checked_duration_since(Instant::now())
            .unwrap_or(Duration::ZERO);
        let last_wall = self
            .last_wall
            .get()
            .max(Duration::from_secs(self.last_time));
        let left = authority_remaining(
            wall,
            self.expires,
            monotonic,
            last_wall,
            self.cancel.load(Ordering::Acquire),
        )?;
        self.last_wall.set(wall);
        Ok(left)
    }

    fn ready(&self) -> Result<(), Failure> {
        self.remaining().map(|_| ())
    }

    fn budget(&self, limit: Duration) -> Result<Duration, Failure> {
        let left = self.remaining()?;
        match &self.work {
            Some(work) => work_budget(
                left,
                work.deadline
                    .checked_duration_since(Instant::now())
                    .ok_or(Failure::Budget)?,
                work.reserve,
                limit,
            ),
            None => Ok(left.min(limit)),
        }
    }

    fn begin_window(&mut self, work: Duration, reserve: Duration) -> Result<(), Failure> {
        require_window(
            self.remaining()?,
            work.checked_add(reserve).ok_or(Failure::Budget)?,
        )?;
        self.work = Some(WorkWindow {
            deadline: Instant::now().checked_add(work).ok_or(Failure::Budget)?,
            reserve,
        });
        Ok(())
    }

    fn property(
        &self,
        session: &mut ManagementSession<'_>,
        object: u8,
        pid: u8,
        size: u16,
    ) -> Result<Vec<u8>, Failure> {
        let limit = self.budget(LIMIT)?;
        let request =
            PropertyValueRead::new(object, pid, 1, 1, size).map_err(|_| Failure::Selection)?;
        self.rt
            .block_on(session.read_property(request, limit))
            .map(|value| value.data)
            .map_err(|_| Failure::Exchange)
    }

    fn identity(&self, session: &mut ManagementSession<'_>) -> Result<(), Failure> {
        if self.property(session, 0, 11, 6)? != self.target.serial {
            return Err(Failure::Identity);
        }
        self.application(session)
    }

    fn application(&self, session: &mut ManagementSession<'_>) -> Result<(), Failure> {
        if self.property(session, 3, 1, 2)? != [0, 3]
            || self.property(session, 3, 13, 5)? != self.target.application
        {
            return Err(Failure::Identity);
        }
        Ok(())
    }

    fn selected_profile(&self, session: &mut ManagementSession<'_>) -> Result<(), Failure> {
        if self.property(session, 0, 11, 6)? != self.target.serial
            || self.property(session, 0, 12, 2)? != self.target.application[..2]
            || self.property(session, 0, 78, 6)? != PROFILE_COMPARISON
            || self.property(session, 0, 78, 6)? != PROFILE_COMPARISON
        {
            return Err(Failure::Identity);
        }
        self.application(session)
    }

    fn loaded(&self, session: &mut ManagementSession<'_>) -> Result<(), Failure> {
        for object in 1..=3 {
            let limit = self.budget(LIMIT)?;
            let request = LoadStateRead::new(object).map_err(|_| Failure::Selection)?;
            if self
                .rt
                .block_on(session.read_load_state(request, limit))
                .map_err(|_| Failure::LoadState)?
                != LoadState::Loaded
            {
                return Err(Failure::LoadState);
            }
        }
        Ok(())
    }

    fn memory(
        &self,
        session: &mut ManagementSession<'_>,
        base: u16,
        length: usize,
    ) -> Result<Vec<u8>, Failure> {
        let mut bytes = Vec::with_capacity(length);
        while bytes.len() < length {
            let limit = self.budget(LIMIT)?;
            let address = base
                .checked_add(bytes.len() as u16)
                .ok_or(Failure::Selection)?;
            let count = (length - bytes.len()).min(12);
            let request = MemoryRead::new(address, count as u8).map_err(|_| Failure::Selection)?;
            let value = self
                .rt
                .block_on(session.read_memory(request, limit))
                .map_err(|_| Failure::Readback)?;
            if value.address != address || value.data.len() != count {
                return Err(Failure::Readback);
            }
            bytes.extend_from_slice(&value.data);
        }
        Ok(bytes)
    }

    fn snapshot(
        &self,
        session: &mut ManagementSession<'_>,
        stage: ReadbackStage,
    ) -> Result<ReadbackComparison, Failure> {
        self.sample(session)?.compare(self.reviewed, stage)
    }

    fn sample(&self, session: &mut ManagementSession<'_>) -> Result<Sample, Failure> {
        self.identity(session)?;
        self.loaded(session)?;
        let mut data: [Vec<u8>; 5] = Default::default();
        for (slot, (base, length)) in data.iter_mut().zip(SPANS) {
            *slot = self.memory(session, base, length)?;
        }
        Ok(Sample {
            target: self.target,
            data,
        })
    }

    fn descriptor(&self, session: &mut ManagementSession<'_>) -> Result<u16, Failure> {
        let value = self
            .rt
            .block_on(session.read_descriptor(self.budget(LIMIT)?))
            .map_err(|_| Failure::Identity)?;
        if value.descriptor != 0 {
            return Err(Failure::Identity);
        }
        Ok(u16::from_be_bytes(
            value.data.try_into().map_err(|_| Failure::Identity)?,
        ))
    }

    fn start_read_only(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        exact_profile: bool,
    ) -> Result<ManagementPathCapacity, Failure> {
        self.rt
            .block_on(session.connect(self.budget(LIMIT)?))
            .map_err(|_| Failure::Session)?;
        if self.descriptor(session)? != self.target.mask || self.property(session, 0, 14, 1)? != [0]
        {
            return Err(Failure::Identity);
        }
        let capacity = self.property(session, 0, 56, 2)?;
        if exact_profile && capacity != PROFILE_DEVICE_CAPACITY {
            return Err(Failure::Capacity);
        }
        let device =
            CapacityObservation::from_be_bytes(&capacity).map_err(|_| Failure::Capacity)?;
        let path = ManagementPathCapacity::evaluate(interface, device, RouterPath::Complete(&[]))
            .map_err(|_| Failure::Capacity)?;
        Selections::require_path(path).map_err(|_| Failure::Capacity)?;
        Ok(path)
    }

    fn section(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        section: Section,
    ) -> Result<Vec<u8>, Failure> {
        let path = self.start_read_only(session, interface, false)?;
        Selections::prepare(self.reviewed, self.target, path).map_err(|_| Failure::Capacity)?;
        self.identity(session)?;
        self.loaded(session)?;
        self.memory(session, section.address, section.length)
    }

    fn exchange<'b>(
        &self,
        session: &mut ManagementSession<'_>,
        sequence: &mut Sequence,
        journal: &StepJournal<'_>,
        attempt: Attempt<'_>,
        bytes: &'b mut Vec<u8>,
    ) -> Result<StepOutcome<'b>, Failure> {
        self.ready()?;
        let address = IndividualAddress::from_raw(self.target.address);
        match attempt.step {
            Step::Connect => {
                self.rt
                    .block_on(session.connect(self.budget(LIMIT)?))
                    .map_err(|_| Failure::Session)?;
                Ok(StepOutcome::Connected)
            }
            Step::Descriptor(_) => Ok(StepOutcome::Descriptor(self.descriptor(session)?)),
            Step::Property {
                object,
                pid,
                expected,
            } => {
                *bytes = self.property(session, *object, *pid, expected.len() as u16)?;
                if (*object, *pid) == (0, 56) {
                    let device =
                        CapacityObservation::from_be_bytes(bytes).map_err(|_| Failure::Capacity)?;
                    let path = ManagementPathCapacity::evaluate(
                        sequence.interface,
                        device,
                        RouterPath::Complete(&[]),
                    )
                    .map_err(|_| Failure::Capacity)?;
                    let writes = if journal.device_replacement {
                        if bytes.as_slice() != PROFILE_DEVICE_CAPACITY {
                            return Err(Failure::Capacity);
                        }
                        Selections::from_bound_steps(journal.steps, self.target, path)
                    } else {
                        Selections::prepare(self.reviewed, self.target, path)
                    };
                    sequence.writes = Some(writes.map_err(|_| Failure::Capacity)?);
                }
                Ok(StepOutcome::Property(bytes))
            }
            Step::AuthorizeOnce => {
                // Never send even the synthetic credential to a mismatched peer.
                if journal.device_replacement {
                    if sequence.writes.is_none() || self.property(session, 0, 14, 1)? != [0] {
                        return Err(Failure::Identity);
                    }
                    self.selected_profile(session)?;
                    self.loaded(session)?;
                    journal.check_binding(now())?;
                } else {
                    self.identity(session)?;
                }
                self.ready()?;
                let key = sequence.key.take().ok_or(Failure::Authorization)?;
                let mut request = ConnectedAuthorize::new(address, key);
                let level = self
                    .rt
                    .block_on(session.authorize(&mut request, self.budget(LIMIT)?))
                    .map_err(|_| Failure::Authorization)?;
                Ok(StepOutcome::AuthorizationLevel(level.raw()))
            }
            Step::Load { .. }
            | Step::Allocate { .. }
            | Step::Task { .. }
            | Step::Memory { .. }
            | Step::EnableVerifyMode(_) => {
                let selected = sequence
                    .writes
                    .as_mut()
                    .ok_or(Failure::Selection)?
                    .take(attempt.index)
                    .map_err(|_| Failure::Selection)?;
                if sequence.key.is_some() || !sequence.start_checked {
                    return Err(Failure::Selection);
                }
                self.ready()?;
                match selected.into_connected() {
                    Connected::Control(mut request) => {
                        let state = self
                            .rt
                            .block_on(session.write_load_control(&mut request, self.budget(LIMIT)?))
                            .map_err(|_| Failure::Exchange)?;
                        Ok(StepOutcome::LoadState(match state {
                            LoadState::Loading => ReadbackLoadState::Loading,
                            LoadState::Loaded => ReadbackLoadState::Loaded,
                            LoadState::Unloaded => ReadbackLoadState::Unloaded,
                            _ => ReadbackLoadState::Unknown,
                        }))
                    }
                    Connected::Verify(mut request) => {
                        *bytes = self
                            .rt
                            .block_on(session.write_property(&mut request, self.budget(LIMIT)?))
                            .map_err(|_| Failure::Exchange)?
                            .data;
                        Ok(StepOutcome::VerifyMode(bytes))
                    }
                    Connected::Memory(mut request) => {
                        if !sequence.verify_echo {
                            return Err(Failure::Selection);
                        }
                        let observed = self
                            .rt
                            .block_on(
                                session.write_qualified_memory(&mut request, self.budget(LIMIT)?),
                            )
                            .map_err(|error| match error {
                                ManagementSessionError::Deadline => Failure::MemoryDeadline,
                                _ => Failure::Exchange,
                            })?;
                        *bytes = observed.data;
                        Ok(StepOutcome::Memory {
                            address: observed.address,
                            data: bytes,
                        })
                    }
                }
            }
            Step::Restart => {
                if !sequence.writes.as_ref().is_some_and(Selections::exhausted) {
                    return Err(Failure::Selection);
                }
                require_window(self.remaining()?, RETIRE + self.schedule.restart_tail)?;
                let mut request = ConnectedBasicRestart::new(address);
                let started = Instant::now();
                let BasicRestartObservation::TransportAcknowledgedUnverified = self
                    .rt
                    .block_on(session.restart_basic(&mut request, RETIRE))
                    .map_err(Failure::restart)?;
                Ok(StepOutcome::RestartRetired {
                    acknowledged: true,
                    disconnected: session.status() == ManagementSessionStatus::Closed,
                    seconds: started.elapsed().as_secs(),
                })
            }
            _ => Err(Failure::Selection),
        }
    }
}

struct Sequence {
    interface: CapacityObservation,
    key: Option<AuthorizeRequest>,
    writes: Option<Selections>,
    start_checked: bool,
    verify_echo: bool,
}

impl StepJournal<'_> {
    /// Only this in-process proof can consume the synthetic journal. The
    /// scope and target were bound during the one-use proposal recheck.
    pub(crate) fn run_loopback(
        mut self,
        reviewed: &Reviewed<'_>,
        cancel: &AtomicBool,
        key: AuthorizeRequest,
    ) -> Report {
        let mut report = Report {
            result: Err(Failure::Route),
            sessions: Default::default(),
            quarantine: false,
        };
        if self.device_replacement {
            // The consumed review remains blocked for reconciliation.
            // Never file rehearsal evidence for a physical proposal.
            report.quarantine = true;
            return report;
        }
        let mut last_wall = Duration::from_secs(self.last_time);
        if loopback(self.gateway)
            && self.state == State::Ready
            && self.index == 0
            && reviewed
                .simulation_steps(self.target)
                .is_ok_and(|steps| std::ptr::eq(self.steps, steps))
        {
            report.result = self
                .drive(reviewed, cancel, key, &mut report, None, last_wall)
                .map(|observed| {
                    last_wall = observed;
                    ReadbackOutcome::MatchingAfter
                });
        }
        if report
            .sessions
            .iter()
            .any(|s| s.device_close == Some(false) || s.gateway_close == Some(false))
        {
            report.quarantine = true;
        }
        // Carry the last precise clock observation across both filing boundaries.
        if report.result.is_ok() {
            match self.filing_time(last_wall, cancel) {
                Ok(started) => last_wall = started,
                Err(reason) => {
                    report.result = Err(reason);
                    report.quarantine = true;
                }
            }
        }
        if self.finish(&report).is_err() {
            report.result = Err(Failure::Journal(JournalError::Persistence));
            report.quarantine = true;
        } else if report.result.is_ok() {
            #[cfg(test)]
            if self.expire_after_terminal {
                self.deadline = Instant::now();
            }
            if let Err(reason) = self.filing_time(last_wall, cancel) {
                // The sealed comparison cannot be rewritten. Publish a separate
                // refusal overriding its disposition, never a second success.
                let refusal = serde_json::json!({
                    "kind": "download_loopback_filing_refusal.v1",
                    "proposal_sha256": self.proposal_sha256,
                    "at_utc_seconds": now(),
                    "result": reason.key(),
                    "quarantine": true,
                    "physical_success": false,
                });
                report.result = match self.seal("loopback-filing-refusal.json", refusal) {
                    Ok(()) => Err(reason),
                    Err(_) => Err(Failure::Journal(JournalError::Persistence)),
                };
                report.quarantine = true;
            }
        }
        report
    }

    fn filing_time(&self, last_wall: Duration, cancel: &AtomicBool) -> Result<Duration, Failure> {
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Failure::Expired)?;
        authority_remaining(
            wall,
            self.expires,
            self.deadline.saturating_duration_since(Instant::now()),
            last_wall,
            cancel.load(Ordering::Acquire),
        )?;
        Ok(wall)
    }

    // An outcome remains recordable even after a partial step journal write.
    // Never append to a possibly torn line or resume a stopped run.
    fn finish(&self, report: &Report) -> Result<(), JournalError> {
        let record = serde_json::json!({
            "kind": "download_loopback_terminal.v1",
            "proposal_sha256": self.proposal_sha256,
            "at_utc_seconds": now(),
            "index": self.index,
            "result": report.result.as_ref().map_or_else(Failure::key, |_| "matching_after"),
            "sessions": report.sessions,
            "quarantine": report.quarantine,
            "physical_success": false,
            "functional_effect": "not_tested",
        });
        self.seal("loopback-terminal.json", record)
    }

    fn seal(&self, name: &str, record: serde_json::Value) -> Result<(), JournalError> {
        let mut receipt = super::reserve(&self.parent, name)?;
        let bytes = serde_json::to_vec(&record).map_err(|_| JournalError::Persistence)?;
        if bytes.len() > super::MAX_RECORD {
            return Err(JournalError::Persistence);
        }
        receipt
            .write_all(&bytes)
            .and_then(|_| receipt.sync_all())
            .and_then(|_| self.parent.sync_all())
            .map_err(|_| JournalError::Persistence)
    }

    fn drive(
        &mut self,
        reviewed: &Reviewed<'_>,
        cancel: &AtomicBool,
        key: AuthorizeRequest,
        report: &mut Report,
        device: Option<&DeviceRoute>,
        last_wall: Duration,
    ) -> Result<Duration, Failure> {
        let (peer, schedule) = match device {
            Some(bound) if self.device_replacement => {
                bound.destination(self.gateway, self.target)?;
                (Peer::Device(bound, self.gateway), bound.schedule()?)
            }
            None if !self.device_replacement && loopback(self.gateway) => {
                (Peer::Loopback(self.gateway), SIMULATION)
            }
            _ => return Err(Failure::Route),
        };
        let rt = runtime()?;
        let mut driver = Driver {
            schedule,
            work: None,
            last_wall: Cell::new(last_wall),
            rt,
            cancel,
            reviewed,
            target: self.target,
            expires: self.expires,
            deadline: self.deadline,
            last_time: self.last_time,
        };
        if self.device_replacement {
            self.check_binding(now())?;
            driver.begin_window(schedule.stage, schedule.unload)?;
        }
        // Always retire the first tunnel before independent postconditions.
        with_session(
            &mut driver,
            peer,
            &mut report.sessions[0],
            |driver, session, interface| {
                let mut sequence = Sequence {
                    interface,
                    key: Some(key),
                    writes: None,
                    start_checked: false,
                    verify_echo: false,
                };
                self.run_steps(driver, session, &mut sequence, &mut report.quarantine)
            },
        )?;
        self.check_binding(now())?;
        driver.begin_window(schedule.stage, POST_TAIL)?;
        with_session(
            &mut driver,
            peer,
            &mut report.sessions[1],
            |driver, session, interface| self.after(driver, session, interface),
        )?;
        self.check_binding(now())?;
        require_window(driver.remaining()?, JOURNAL_MARGIN)?;
        Ok(driver.last_wall.get())
    }

    fn refuse_timing(&mut self, reason: Failure) -> Failure {
        self.state = State::Stopped;
        if self.persist(serde_json::json!({"kind":"timing_refused","index":self.index,"reason":reason.key(),"at_utc_seconds":now()})).is_err() {
            return Failure::Journal(JournalError::Persistence);
        }
        reason
    }

    fn run_steps(
        &mut self,
        driver: &mut Driver<'_>,
        session: &mut ManagementSession<'_>,
        sequence: &mut Sequence,
        quarantine: &mut bool,
    ) -> Result<(), Failure> {
        let schedule = driver.schedule;
        // Keep blocking journal I/O outside the Tokio runtime. No detached
        // work or timeout can discard a response after possible dispatch.
        loop {
            if self.index == 10 {
                let evidence = driver.snapshot(session, ReadbackStage::Before)?;
                if evidence.outcome != ReadbackOutcome::DifferentBefore
                    || evidence.observed_image_sha256 != self.before_sha256
                {
                    return Err(Failure::Changed);
                }
                if let Err(reason) = driver.begin_window(schedule.stage, schedule.configure_tail) {
                    return Err(self.refuse_timing(reason));
                }
                self.persist(serde_json::json!({"kind":"before_confirmed","observed_image_sha256":evidence.observed_image_sha256,"at_utc_seconds":now()}))?;
                if let Err(reason) = driver
                    .remaining()
                    .and_then(|left| require_window(left, schedule.unload))
                {
                    return Err(self.refuse_timing(reason));
                }
                sequence.start_checked = true;
                // next() can fail after an intent has reached durable storage.
                // Quarantine before attempting it, even if no intent is returned.
                *quarantine = true;
            }
            if self.index == 50
                && let Err(reason) = driver
                    .budget(LIMIT)
                    .and_then(|_| driver.begin_window(RETIRE, schedule.restart_tail))
            {
                return Err(self.refuse_timing(reason));
            }
            let Some(attempt) = self.next(now(), driver.cancel.load(Ordering::Acquire))? else {
                return Ok(());
            };
            let index = attempt.index;
            driver.last_time = self.last_time;
            driver.deadline = self.deadline;
            if index == 10
                && let Err(reason) = driver
                    .remaining()
                    .and_then(|left| require_window(left, schedule.unload))
            {
                return Err(self.refuse_timing(reason));
            }
            if index == 50
                && let Err(reason) = driver
                    .remaining()
                    .and_then(|left| require_window(left, RETIRE + schedule.restart_tail))
            {
                return Err(self.refuse_timing(reason));
            }
            let mut bytes = Vec::new();
            let observed = driver.exchange(session, sequence, self, attempt, &mut bytes);
            self.record_exchange(
                index,
                observed,
                now(),
                driver.cancel.load(Ordering::Acquire),
            )?;
            driver.last_time = self.last_time;
            driver.deadline = self.deadline;
            driver.budget(JOURNAL_MARGIN)?;
            if matches!(self.steps[index], Step::EnableVerifyMode(_)) {
                let observed = driver.property(session, 0, 14, 1)?;
                self.confirm_control(&observed, now(), driver.cancel.load(Ordering::Acquire))?;
                sequence.verify_echo = true;
            }
        }
    }

    fn record_exchange(
        &mut self,
        index: usize,
        observed: Result<StepOutcome<'_>, Failure>,
        at: u64,
        cancelled: bool,
    ) -> Result<(), Failure> {
        let (evidence, error) = match observed {
            Ok(outcome) => (outcome, None),
            Err(reason) => (StepOutcome::Unknown, Some(reason)),
        };
        let result = self.record(index, evidence, at, cancelled);
        if let Some(reason) = error
            && matches!(result, Err(JournalError::InvalidOutcome))
        {
            return Err(reason);
        }
        result.map_err(Failure::from)
    }

    #[cfg(test)]
    pub(crate) fn record_exchange_for_fixture(
        &mut self,
        index: usize,
        observed: Result<StepOutcome<'_>, Failure>,
        at: u64,
        cancelled: bool,
    ) -> Result<(), Failure> {
        self.record_exchange(index, observed, at, cancelled)
    }

    #[cfg(test)]
    pub(crate) fn finish_for_fixture(&self, report: &Report) -> Result<(), JournalError> {
        self.finish(report)
    }

    fn after(
        &mut self,
        driver: &Driver<'_>,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
    ) -> Result<(), Failure> {
        if self.state != State::PostconditionsPending {
            return Err(Failure::Selection);
        }
        driver.ready()?;
        if self.device_replacement {
            self.check_binding(now())?;
            driver.start_read_only(session, interface, true)?;
            driver.selected_profile(session)?;
        } else {
            driver
                .rt
                .block_on(session.connect(driver.budget(LIMIT)?))
                .map_err(|_| Failure::Session)?;
            if driver.descriptor(session)? != self.target.mask {
                return Err(Failure::Identity);
            }
            if driver.property(session, 0, 14, 1)? != [0] {
                return Err(Failure::Readback);
            }
        }
        let evidence = driver.snapshot(session, ReadbackStage::After)?;
        self.check_binding(now())?;
        let matches = evidence.outcome == ReadbackOutcome::MatchingAfter;
        self.persist(serde_json::json!({"kind":"independent_readback","matches":matches,
            "observed_image_sha256":evidence.observed_image_sha256,"physical_success":false,"at_utc_seconds":now()}))?;
        if !matches {
            return Err(Failure::Readback);
        }
        driver.budget(JOURNAL_MARGIN)?;
        Ok(())
    }
}

fn loopback(address: SocketAddrV4) -> bool {
    *address.ip() == Ipv4Addr::LOCALHOST && address.port() != 0
}

fn runtime() -> Result<Runtime, Failure> {
    if tokio::runtime::Handle::try_current().is_ok() {
        return Err(Failure::Runtime);
    }
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Failure::Runtime)
}

#[derive(Clone, Copy)]
enum Peer<'a> {
    Device(&'a DeviceRoute, SocketAddrV4),
    Loopback(SocketAddrV4),
    Before(&'a SelectedBefore<'a>),
}

fn with_session<T>(
    driver: &mut Driver<'_>,
    route: Peer<'_>,
    cleanup: &mut Cleanup,
    run: impl FnOnce(
        &mut Driver<'_>,
        &mut ManagementSession<'_>,
        CapacityObservation,
    ) -> Result<T, Failure>,
) -> Result<T, Failure> {
    let gateway = match route {
        Peer::Loopback(gateway) if loopback(gateway) => gateway,
        Peer::Device(sealed, expected) => sealed.destination(expected, driver.target)?,
        Peer::Before(selected) => selected.destination(driver.target)?,
        _ => return Err(Failure::Route),
    };
    let connect_limit = driver.budget(RETIRE)?;
    let mut tunnel = Tunnel::new_udp_with_timeout(gateway.into(), connect_limit);
    let rt = &driver.rt;
    cleanup.gateway_close = Some(false);
    cleanup.device_close = None;
    // Use the fork's bounded setup instead of dropping an in-flight
    // connect future when an independent timeout wins a race.
    rt.block_on(tunnel.connect())
        .map_err(|_| Failure::Gateway)?;
    // No new capacity request after a cancelled or expired preflight.
    // A session already opened still needs an independent close budget.
    let capacity_limit = match driver.budget(LIMIT) {
        Ok(limit) => limit,
        Err(reason) => {
            let mut close = GatewayDisconnectAttempt::new(tunnel);
            cleanup.gateway_close = Some(rt.block_on(close.execute(LIMIT)).is_ok());
            return Err(reason);
        }
    };
    let mut query = TunnelMaxApduRead::new(tunnel);
    let capacity = match rt.block_on(query.execute(capacity_limit)) {
        Ok(value) => value,
        Err(_) => {
            if let Some(mut close) = query.into_disconnect() {
                cleanup.gateway_close = Some(rt.block_on(close.execute(LIMIT)).is_ok());
            }
            return Err(Failure::Capacity);
        }
    };
    let mut tunnel = query.take_confirmed_tunnel().ok_or(Failure::Capacity)?;
    let result = match ManagementSession::new(
        &mut tunnel,
        IndividualAddress::from_raw(driver.target.address),
    ) {
        Err(_) => Err(Failure::Session),
        Ok(mut session) => {
            let result = run(
                driver,
                &mut session,
                CapacityObservation::Advertised(capacity),
            );
            cleanup.device_close = match session.status() {
                ManagementSessionStatus::Ready => None,
                ManagementSessionStatus::Closed => Some(true),
                _ => Some(driver.rt.block_on(session.close(RETIRE)).is_ok()),
            };
            result
        }
    };
    let mut close = GatewayDisconnectAttempt::new(tunnel);
    cleanup.gateway_close = Some(driver.rt.block_on(close.execute(LIMIT)).is_ok());

    let value = result?;
    if cleanup.device_close != Some(true) || cleanup.gateway_close != Some(true) {
        return Err(Failure::Cleanup);
    }
    Ok(value)
}

/// The sealed selection comes from an admitted operator. This entry accepts
/// no caller-supplied host, alternate plan, key or dispatch callback.
pub(crate) fn continuous_before(
    selected: &SelectedBefore<'_>,
    last_wall: &mut Duration,
    cleanup: &mut Cleanup,
) -> Result<Sample, Failure> {
    let mut driver = Driver {
        schedule: SIMULATION,
        work: None,
        last_wall: Cell::new(*last_wall),
        rt: runtime()?,
        cancel: selected.cancel,
        reviewed: &selected.reviewed,
        target: selected.target,
        expires: selected.expires,
        deadline: selected.deadline,
        last_time: last_wall.as_secs(),
    };
    let sample = with_session(
        &mut driver,
        Peer::Before(selected),
        cleanup,
        |driver, session, interface| {
            driver.start_read_only(session, interface, true)?;
            // The same accessible profile as the Task-182 measurement.
            // No credential or executable step list is available in this path.
            driver.selected_profile(session)?;
            driver.sample(session)
        },
    )?;
    driver.ready()?;
    *last_wall = driver.last_wall.get();
    if sample
        .compare(driver.reviewed, ReadbackStage::Before)?
        .outcome
        != ReadbackOutcome::DifferentBefore
    {
        return Err(Failure::Changed);
    }
    Ok(sample)
}

/// Five private owned spans returned only after complete checks and cleanup.
pub(crate) struct Sample {
    target: Target,
    data: [Vec<u8>; 5],
}

impl Sample {
    fn spans(&self) -> [ReadbackSpan<'_>; 5] {
        std::array::from_fn(|i| ReadbackSpan {
            address: SPANS[i].0,
            data: &self.data[i],
        })
    }

    pub(crate) fn with_readback<T>(&self, inspect: impl FnOnce(Readback<'_>) -> T) -> T {
        let spans = self.spans();
        inspect(Readback {
            target: self.target,
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        })
    }

    fn compare(
        &self,
        reviewed: &Reviewed<'_>,
        stage: ReadbackStage,
    ) -> Result<ReadbackComparison, Failure> {
        self.with_readback(|evidence| reviewed.compare_readback(stage, &evidence))
            .map_err(|_| Failure::Readback)
    }
}

impl RouteLease {
    /// No key or write capability is required to prepare a review. On
    /// error, consume the lease and expose no partial or unclosed sample.
    pub(crate) fn sample_loopback(
        self,
        reviewed: &Reviewed<'_>,
        target: Target,
        cancel: &AtomicBool,
        expires: u64,
        report: &mut SamplingReport,
    ) -> Result<(Self, Sample), Failure> {
        *report = SamplingReport::default();
        let (gateway, address) = self.route();
        if !loopback(gateway)
            || IndividualAddress::from_raw(target.address).to_string() != address
            || reviewed.simulation_steps(target).is_err()
        {
            return Err(Failure::Route);
        }
        let mut driver = Driver {
            schedule: SIMULATION,
            work: None,
            last_wall: Cell::new(Duration::ZERO),
            rt: runtime()?,
            cancel,
            reviewed,
            target,
            expires,
            deadline: Instant::now() + Duration::from_secs(90),
            last_time: now(),
        };
        driver.ready()?;
        let pending = self.reserve_sample(now(), expires)?;
        let mut index = 0;
        let result = assemble_sections(target, |section| {
            let entry = report.sections.get_mut(index).ok_or(Failure::Selection)?;
            index += 1;
            entry.section = Some(section);
            let result = with_session(
                &mut driver,
                Peer::Loopback(gateway),
                &mut entry.cleanup,
                |driver, session, interface| driver.section(session, interface, section),
            )
            .and_then(|bytes| {
                driver.ready()?;
                Ok((section, bytes))
            });
            entry.failure = result.as_ref().err().map(Failure::key);
            result
        });
        if report.closure_known() {
            self.release_closed_sample(pending)?;
        }
        let sample = result?;
        driver.ready()?;
        if sample.compare(reviewed, ReadbackStage::Before)?.outcome
            != ReadbackOutcome::DifferentBefore
        {
            return Err(Failure::Changed);
        }
        Ok((self, sample))
    }
}

#[cfg(test)]
mod sampling_tests {
    use super::*;

    #[test]
    fn timing_exclusive_precise_wall_and_monotonic_edges_and_cancellation() {
        let wall = Duration::from_millis(9500);
        assert_eq!(
            authority_remaining(wall, 10, LIMIT, wall, false),
            Ok(Duration::from_millis(500))
        );
        assert_eq!(
            authority_remaining(wall, 10, Duration::from_millis(100), wall, false),
            Ok(Duration::from_millis(100))
        );
        for (time, monotonic, last) in [
            (Duration::from_secs(10), LIMIT, wall),
            (wall, Duration::ZERO, wall),
            (wall, LIMIT, wall + Duration::from_nanos(1)),
        ] {
            assert_eq!(
                authority_remaining(time, 10, monotonic, last, false),
                Err(Failure::Expired)
            );
        }
        assert_eq!(
            authority_remaining(wall, 10, LIMIT, wall, true),
            Err(Failure::Cancelled)
        );
    }

    #[test]
    fn device_dispatch_reserves_observed_time_without_extending_the_deadline() {
        for observed in [Duration::ZERO, Duration::from_secs(91), Duration::MAX] {
            assert_eq!(Schedule::for_locked_before(observed), Err(Failure::Budget));
        }
        let prior = Schedule::for_locked_before(Duration::from_millis(12_533)).unwrap();
        assert_eq!(prior.stage, Duration::from_secs(20));
        assert_eq!(prior.dispatch, Duration::from_secs(96));
        assert_eq!(prior.unload, Duration::from_secs(76));
        // A faster sample cannot lower the recorded floor. A slower one
        // increases all three work windows, including the read after restart.
        assert_eq!(
            Schedule::for_locked_before(Duration::from_millis(200)),
            Ok(prior)
        );
        assert_eq!(
            Schedule::for_locked_before(Duration::from_secs(13)),
            Ok(prior)
        );
        let slow = Schedule::for_locked_before(Duration::from_millis(13_001)).unwrap();
        assert_eq!(slow.stage, Duration::from_secs(21));
        assert_eq!(slow.dispatch, Duration::from_secs(99));
        assert_eq!(slow.unload, Duration::from_secs(78));
        assert_eq!(slow.configure_tail, Duration::from_secs(57));
        assert_eq!(slow.restart_tail, Duration::from_secs(45));
        assert_eq!(
            require_window(slow.dispatch, slow.dispatch),
            Err(Failure::Budget)
        );
        let late = Schedule::for_locked_before(Duration::from_secs(16)).unwrap();
        assert_eq!(
            require_window(Duration::from_secs(104), late.dispatch),
            Err(Failure::Budget)
        );
    }

    #[test]
    fn timing_synthetic_window_and_persistence_loss_never_renew_authority() {
        assert_eq!(SIMULATION.unload, Duration::from_secs(76));
        assert_eq!(
            require_window(SIMULATION.unload, SIMULATION.unload),
            Err(Failure::Budget)
        );
        assert_eq!(
            require_window(
                SIMULATION.unload + Duration::from_nanos(1),
                SIMULATION.unload
            ),
            Ok(())
        );
        // The same signed deadline can pass before persistence and fail after
        // it. No newly allocated stage window can restore the missing time.
        assert_eq!(
            require_window(Duration::from_secs(77), SIMULATION.unload),
            Ok(())
        );
        assert_eq!(
            require_window(Duration::from_secs(75), SIMULATION.unload),
            Err(Failure::Budget)
        );
        assert_eq!(
            work_budget(
                SIMULATION.unload,
                SIMULATION.stage,
                SIMULATION.configure_tail,
                LIMIT
            ),
            Ok(LIMIT)
        );
        assert_eq!(
            work_budget(
                SIMULATION.configure_tail,
                SIMULATION.stage,
                SIMULATION.configure_tail,
                LIMIT
            ),
            Err(Failure::Budget)
        );
        assert_eq!(
            work_budget(
                SIMULATION.unload,
                Duration::ZERO,
                SIMULATION.configure_tail,
                LIMIT
            ),
            Err(Failure::Budget)
        );
        assert_eq!(
            work_budget(
                SIMULATION.unload,
                Duration::from_millis(1),
                SIMULATION.configure_tail,
                LIMIT
            ),
            Ok(Duration::from_millis(1))
        );
        assert_eq!(
            work_budget(POST_TAIL, SIMULATION.stage, POST_TAIL, LIMIT),
            Err(Failure::Budget)
        );
    }

    fn target() -> Target {
        Target {
            address: 0x1101,
            mask: 0x0705,
            serial: [0, 0x83, 1, 2, 3, 4],
            application: [0, 0x83, 0, 0x90, 0x13],
            secure_required: false,
        }
    }

    #[test]
    fn section_schedule_covers_exactly_five_spans_without_gaps() {
        let schedule = section_schedule().unwrap();
        assert_eq!(
            schedule.map(|section| (section.address, section.length)),
            [
                (0x4000, 1),
                (0x4003, 2),
                (0x4201, 3),
                (0x4400, 96),
                (0x4460, 96),
                (0x44c0, 96),
                (0x4520, 76),
                (0x456c, 96),
                (0x45cc, 96),
                (0x462c, 96),
                (0x468c, 96),
                (0x46ec, 96),
                (0x474c, 18),
            ]
        );
        assert_eq!(
            schedule.map(|section| section.span),
            [0, 1, 2, 3, 3, 3, 3, 4, 4, 4, 4, 4, 4]
        );
        let sample = assemble_sections(target(), |section| {
            Ok((section, vec![section.span as u8; section.length]))
        })
        .unwrap();
        assert_eq!(sample.data.each_ref().map(Vec::len), [1, 2, 3, 364, 498]);
        assert_eq!(sample.data.iter().map(Vec::len).sum::<usize>(), 868);
        for (span, bytes) in sample.data.iter().enumerate() {
            assert!(bytes.iter().all(|byte| *byte == span as u8));
        }
    }

    #[test]
    fn sections_reject_short_missing_changed_duplicate_or_reordered_data() {
        for case in ["short", "missing", "address", "span", "length", "reordered"] {
            let mut calls = 0;
            let result = assemble_sections(target(), |mut section| {
                calls += 1;
                if calls == 5 {
                    match case {
                        "short" => return Ok((section, vec![0; section.length - 1])),
                        "missing" => return Err(Failure::Readback),
                        "address" => section.address -= 1,
                        "span" => section.span = 4,
                        "length" => section.length -= 1,
                        "reordered" => section = section_schedule().unwrap()[3],
                        _ => unreachable!(),
                    }
                }
                Ok((section, vec![0; section.length]))
            });
            assert!(matches!(result, Err(Failure::Readback)));
            assert_eq!(calls, 5);
        }
    }

    #[test]
    fn sections_stop_without_partial_output_on_identity_state_cancel_or_expiry() {
        for failure in [
            Failure::Identity,
            Failure::LoadState,
            Failure::Cancelled,
            Failure::Expired,
        ] {
            let expected = failure.key();
            let mut failure = Some(failure);
            let mut calls = 0;
            let result = assemble_sections(target(), |section| {
                calls += 1;
                if calls == 2 {
                    return Err(failure.take().unwrap());
                }
                Ok((section, vec![0; section.length]))
            });
            assert_eq!(result.err().unwrap().key(), expected);
            assert_eq!(calls, 2);
        }
    }

    #[test]
    fn section_cleanup_retains_earlier_evidence_and_blocks_uncertain_closure() {
        let mut report = SamplingReport::default();
        assert!(report.closure_known());
        report.sections[0].section = Some(section_schedule().unwrap()[0]);
        report.sections[0].cleanup = Cleanup {
            device_close: Some(true),
            gateway_close: Some(true),
        };
        report.sections[1].section = Some(section_schedule().unwrap()[1]);
        report.sections[1].failure = Some(Failure::Identity.key());
        report.sections[1].cleanup = Cleanup {
            device_close: Some(false),
            gateway_close: Some(true),
        };
        assert!(!report.closure_known());
        assert_eq!(report.sections[0].cleanup.device_close, Some(true));
        assert_eq!(report.sections[1].failure, Some("download_link.identity"));
        report.sections[1].cleanup = Cleanup {
            device_close: Some(true),
            gateway_close: Some(false),
        };
        assert!(!report.closure_known());
        assert!(
            report.sections[2..]
                .iter()
                .all(|entry| entry.section.is_none())
        );
    }
}
