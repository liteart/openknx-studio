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

    fn property(
        &self,
        session: &mut ManagementSession<'_>,
        object: u8,
        pid: u8,
        size: u16,
    ) -> Result<Vec<u8>, Failure> {
        self.ready()?;
        let request =
            PropertyValueRead::new(object, pid, 1, 1, size).map_err(|_| Failure::Selection)?;
        self.rt
            .block_on(session.read_property(request, LIMIT))
            .map(|v| v.data)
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

    fn snapshot(
        &self,
        session: &mut ManagementSession<'_>,
        stage: ReadbackStage,
    ) -> Result<ReadbackComparison, Failure> {
        self.sample(session)?.compare(self.reviewed, stage)
    }

    fn sample(&self, session: &mut ManagementSession<'_>) -> Result<Sample, Failure> {
        self.identity(session)?;
        for object in 1..=3 {
            self.ready()?;
            let request = LoadStateRead::new(object).map_err(|_| Failure::Selection)?;
            if self
                .rt
                .block_on(session.read_load_state(request, LIMIT))
                .map_err(|_| Failure::LoadState)?
                != LoadState::Loaded
            {
                return Err(Failure::LoadState);
            }
        }
        let mut data: [Vec<u8>; 5] = Default::default();
        for (slot, (base, len)) in data.iter_mut().zip(SPANS) {
            let mut bytes = Vec::with_capacity(len);
            while bytes.len() < len {
                self.ready()?;
                let address = base
                    .checked_add(bytes.len() as u16)
                    .ok_or(Failure::Selection)?;
                let length = (len - bytes.len()).min(12);
                let req = MemoryRead::new(address, length as u8).map_err(|_| Failure::Selection)?;
                let value = self
                    .rt
                    .block_on(session.read_memory(req, LIMIT))
                    .map_err(|_| Failure::Readback)?;
                if value.address != address || value.data.len() != length {
                    return Err(Failure::Readback);
                }
                bytes.extend_from_slice(&value.data);
            }
            *slot = bytes;
        }
        Ok(Sample {
            target: self.target,
            data,
        })
    }

    fn descriptor(&self, session: &mut ManagementSession<'_>) -> Result<u16, Failure> {
        self.ready()?;
        let value = self
            .rt
            .block_on(session.read_descriptor(LIMIT))
            .map_err(|_| Failure::Identity)?;
        if value.descriptor != 0 {
            return Err(Failure::Identity);
        }
        Ok(u16::from_be_bytes(
            value.data.try_into().map_err(|_| Failure::Identity)?,
        ))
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
    driver.ready()?;
    let mut tunnel = Tunnel::new_udp(gateway.into());
    let rt = &driver.rt;
    cleanup.gateway_close = Some(false);
    cleanup.device_close = None;
    rt.block_on(async { tokio::time::timeout(RETIRE, tunnel.connect()).await })
        .map_err(|_| Failure::Gateway)?
        .map_err(|_| Failure::Gateway)?;
    let mut query = TunnelMaxApduRead::new(tunnel);
    let capacity = match rt.block_on(query.execute(LIMIT)) {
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
        cleanup: &mut Cleanup,
    ) -> Result<(Self, Sample), Failure> {
        *cleanup = Cleanup::default();
        let (gateway, address) = self.route();
        if !loopback(gateway)
            || IndividualAddress::from_raw(target.address).to_string() != address
            || reviewed.simulation_steps(target).is_err()
        {
            return Err(Failure::Route);
        }
        let mut driver = Driver {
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
        let result = with_session(
            &mut driver,
            gateway,
            cleanup,
            |driver, session, interface| {
                driver.ready()?;
                driver
                    .rt
                    .block_on(session.connect(LIMIT))
                    .map_err(|_| Failure::Session)?;
                if driver.descriptor(session)? != target.mask
                    || driver.property(session, 0, 14, 1)? != [0]
                {
                    return Err(Failure::Identity);
                }
                let device =
                    CapacityObservation::from_be_bytes(&driver.property(session, 0, 56, 2)?)
                        .map_err(|_| Failure::Capacity)?;
                let path =
                    ManagementPathCapacity::evaluate(interface, device, RouterPath::Complete(&[]))
                        .map_err(|_| Failure::Capacity)?;
                Selections::prepare(reviewed, target, path).map_err(|_| Failure::Capacity)?;
                driver.sample(session)
            },
        );
        if cleanup.gateway_close != Some(false) && cleanup.device_close != Some(false) {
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
