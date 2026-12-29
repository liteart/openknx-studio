// SPDX-License-Identifier: Apache-2.0
//! The temporary broker uses a single synchronous driver and a private,
//! synthetic UDP route. No installed entry point or physical approval.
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
    Readback, ReadbackComparison, ReadbackLoadState, ReadbackOutcome, ReadbackSpan, ReadbackStage,
    Reviewed, Step, Target,
};
use selections::{Connected, Selections};
use std::{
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

#[derive(Clone, Copy)]
enum Phase {
    Dispatch,
    Sampling,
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
    Restart,
    Cleanup,
    Cancelled,
    Expired,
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
            Self::Restart => "download_link.restart",
            Self::Cleanup => "download_link.cleanup",
            Self::Cancelled => "download_link.cancelled",
            Self::Expired => "download_link.expired",
            Self::Journal(error) => error.key(),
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
    phase: Phase,
    rt: Runtime,
    cancel: &'a AtomicBool,
    reviewed: &'a Reviewed<'a>,
    target: Target,
    expires: u64,
    deadline: Instant,
    last_time: u64,
}

impl Driver<'_> {
    fn ready(&self) -> Result<(), Failure> {
        if self.cancel.load(Ordering::Acquire) {
            return Err(Failure::Cancelled);
        }
        let time = now();
        if time < self.last_time || time >= self.expires || Instant::now() >= self.deadline {
            return Err(Failure::Expired);
        }
        Ok(())
    }

    fn budget(&self, limit: Duration) -> Result<Duration, Failure> {
        self.ready()?;
        if matches!(self.phase, Phase::Dispatch) {
            return Ok(limit);
        }
        let wall = Duration::from_secs(self.expires)
            .checked_sub(
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_err(|_| Failure::Expired)?,
            )
            .ok_or(Failure::Expired)?;
        let monotonic = self
            .deadline
            .checked_duration_since(Instant::now())
            .ok_or(Failure::Expired)?;
        let budget = limit.min(wall).min(monotonic);
        if budget.is_zero() {
            return Err(Failure::Expired);
        }
        Ok(budget)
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
        if self.property(session, 0, 11, 6)? != self.target.serial
            || self.property(session, 3, 1, 2)? != [0, 3]
            || self.property(session, 3, 13, 5)? != self.target.application
        {
            return Err(Failure::Identity);
        }
        Ok(())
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

    fn section(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        section: Section,
    ) -> Result<Vec<u8>, Failure> {
        self.rt
            .block_on(session.connect(self.budget(LIMIT)?))
            .map_err(|_| Failure::Session)?;
        if self.descriptor(session)? != self.target.mask || self.property(session, 0, 14, 1)? != [0]
        {
            return Err(Failure::Identity);
        }
        let device = CapacityObservation::from_be_bytes(&self.property(session, 0, 56, 2)?)
            .map_err(|_| Failure::Capacity)?;
        let path = ManagementPathCapacity::evaluate(interface, device, RouterPath::Complete(&[]))
            .map_err(|_| Failure::Capacity)?;
        Selections::prepare(self.reviewed, self.target, path).map_err(|_| Failure::Capacity)?;
        self.identity(session)?;
        self.loaded(session)?;
        self.memory(session, section.address, section.length)
    }

    fn exchange<'b>(
        &self,
        session: &mut ManagementSession<'_>,
        sequence: &mut Sequence,
        attempt: Attempt<'_>,
        bytes: &'b mut Vec<u8>,
    ) -> Result<StepOutcome<'b>, Failure> {
        self.ready()?;
        let address = IndividualAddress::from_raw(self.target.address);
        match attempt.step {
            Step::Connect => {
                self.rt
                    .block_on(session.connect(LIMIT))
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
                    sequence.writes = Some(
                        Selections::prepare(self.reviewed, self.target, path)
                            .map_err(|_| Failure::Capacity)?,
                    );
                }
                Ok(StepOutcome::Property(bytes))
            }
            Step::AuthorizeOnce => {
                // Never send even the synthetic credential to a mismatched peer.
                self.identity(session)?;
                self.ready()?;
                let key = sequence.key.take().ok_or(Failure::Authorization)?;
                let mut request = ConnectedAuthorize::new(address, key);
                let level = self
                    .rt
                    .block_on(session.authorize(&mut request, LIMIT))
                    .map_err(|_| Failure::Authorization)?;
                Ok(StepOutcome::AuthorizationLevel(level.raw()))
            }
            Step::Load { .. }
            | Step::Allocate { .. }
            | Step::Task { .. }
            | Step::Memory { .. }
            | Step::EnableVerifyMode => {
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
                            .block_on(session.write_load_control(&mut request, LIMIT))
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
                            .block_on(session.write_property(&mut request, LIMIT))
                            .map_err(|_| Failure::Exchange)?
                            .data;
                        if bytes.as_slice() == [4] {
                            sequence.verify_echo = self.property(session, 0, 14, 1)? == [4];
                            if !sequence.verify_echo {
                                return Err(Failure::Exchange);
                            }
                        }
                        Ok(StepOutcome::VerifyMode(bytes))
                    }
                    Connected::Memory(mut request) => {
                        if !sequence.verify_echo {
                            return Err(Failure::Selection);
                        }
                        let observed = self
                            .rt
                            .block_on(session.write_qualified_memory(&mut request, LIMIT))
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
                let mut request = ConnectedBasicRestart::new(address);
                let started = Instant::now();
                let BasicRestartObservation::TransportAcknowledgedUnverified = self
                    .rt
                    .block_on(session.restart_basic(&mut request, RETIRE))
                    .map_err(|_| Failure::Restart)?;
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
        if loopback(self.gateway)
            && self.state == State::Ready
            && self.index == 0
            && reviewed
                .simulation_steps(self.target)
                .is_ok_and(|steps| std::ptr::eq(self.steps, steps))
        {
            report.result = self.drive(reviewed, cancel, key, &mut report);
        }
        if report
            .sessions
            .iter()
            .any(|s| s.device_close == Some(false) || s.gateway_close == Some(false))
        {
            report.quarantine = true;
        }
        if self.finish(&report).is_err() {
            report.result = Err(Failure::Journal(JournalError::Persistence));
            report.quarantine = true;
        }
        report
    }

    // An outcome remains recordable even after a partial step journal write.
    // Never append to a possibly torn line or resume a stopped run.
    fn finish(self, report: &Report) -> Result<(), JournalError> {
        let mut receipt = super::reserve(&self.parent, "loopback-terminal.json")?;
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
    ) -> Result<ReadbackOutcome, Failure> {
        let rt = runtime()?;
        let mut driver = Driver {
            phase: Phase::Dispatch,
            rt,
            cancel,
            reviewed,
            target: self.target,
            expires: self.expires,
            deadline: self.deadline,
            last_time: self.last_time,
        };
        // Always retire the first tunnel before independent postconditions.
        with_session(
            &mut driver,
            self.gateway,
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
        with_session(
            &mut driver,
            self.gateway,
            &mut report.sessions[1],
            |driver, session, _| self.after(driver, session),
        )?;
        Ok(ReadbackOutcome::MatchingAfter)
    }

    fn run_steps(
        &mut self,
        driver: &mut Driver<'_>,
        session: &mut ManagementSession<'_>,
        sequence: &mut Sequence,
        quarantine: &mut bool,
    ) -> Result<(), Failure> {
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
                self.persist(serde_json::json!({"kind":"before_confirmed","observed_image_sha256":evidence.observed_image_sha256,"at_utc_seconds":now()}))?;
                sequence.start_checked = true;
            }
            let Some(attempt) = self.next(now(), driver.cancel.load(Ordering::Acquire))? else {
                return Ok(());
            };
            let index = attempt.index;
            driver.last_time = self.last_time;
            if index >= 10 {
                *quarantine = true;
            }
            let mut bytes = Vec::new();
            let observed = driver.exchange(session, sequence, attempt, &mut bytes);
            let (evidence, error) = match observed {
                Ok(outcome) => (outcome, None),
                Err(reason) => (StepOutcome::Unknown, Some(reason)),
            };
            let result = self.record(
                index,
                evidence,
                now(),
                driver.cancel.load(Ordering::Acquire),
            );
            if let Some(reason) = error
                && matches!(result, Err(JournalError::InvalidOutcome))
            {
                return Err(reason);
            }
            result?;
            driver.last_time = self.last_time;
        }
    }

    fn after(
        &mut self,
        driver: &Driver<'_>,
        session: &mut ManagementSession<'_>,
    ) -> Result<(), Failure> {
        if self.state != State::PostconditionsPending {
            return Err(Failure::Selection);
        }
        driver.ready()?;
        driver
            .rt
            .block_on(session.connect(LIMIT))
            .map_err(|_| Failure::Session)?;
        if driver.descriptor(session)? != self.target.mask {
            return Err(Failure::Identity);
        }
        if driver.property(session, 0, 14, 1)? != [0] {
            return Err(Failure::Readback);
        }
        let evidence = driver.snapshot(session, ReadbackStage::After)?;
        let matches = evidence.outcome == ReadbackOutcome::MatchingAfter;
        self.persist(serde_json::json!({"kind":"independent_readback","matches":matches,
            "observed_image_sha256":evidence.observed_image_sha256,"physical_success":false,"at_utc_seconds":now()}))?;
        if !matches {
            return Err(Failure::Readback);
        }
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

fn with_session<T>(
    driver: &mut Driver<'_>,
    gateway: SocketAddrV4,
    cleanup: &mut Cleanup,
    run: impl FnOnce(
        &mut Driver<'_>,
        &mut ManagementSession<'_>,
        CapacityObservation,
    ) -> Result<T, Failure>,
) -> Result<T, Failure> {
    if !loopback(gateway) {
        return Err(Failure::Route);
    }
    let connect_limit = driver.budget(RETIRE)?;
    let mut tunnel = Tunnel::new_udp(gateway.into());
    let rt = &driver.rt;
    cleanup.gateway_close = Some(false);
    cleanup.device_close = None;
    rt.block_on(async { tokio::time::timeout(connect_limit, tunnel.connect()).await })
        .map_err(|_| Failure::Gateway)?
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
            phase: Phase::Sampling,
            rt: runtime()?,
            cancel,
            reviewed,
            target,
            expires,
            deadline: Instant::now() + Duration::from_secs(90),
            last_time: now(),
        };
        driver.ready()?;
        self.reserve_sample(now(), expires)?;
        let mut index = 0;
        let result = assemble_sections(target, |section| {
            let entry = report.sections.get_mut(index).ok_or(Failure::Selection)?;
            index += 1;
            entry.section = Some(section);
            let result = with_session(
                &mut driver,
                gateway,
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
            self.release_closed_sample()?;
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
