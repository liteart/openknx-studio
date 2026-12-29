// SPDX-License-Identifier: Apache-2.0
//! Independent selected-profile reads only. No authorization, writes, restart
//! or inference of physical effect. The caller qualifies the direct route.
use knust::{
    protocol::{
        IndividualAddress, LoadState, LoadStateRead, MemoryRead, PropertyValueRead,
        path_capacity::{CapacityObservation, ManagementPathCapacity, RouterPath},
    },
    transport::{
        Tunnel,
        gateway_disconnect::GatewayDisconnectAttempt,
        management_session::{ManagementSession, ManagementSessionStatus},
        tunnelling_features::TunnelMaxApduRead,
    },
};
use knx_selected_product_parser::glass_lite_plan::{
    Event, Readback, ReadbackLoadState, ReadbackOutcome, ReadbackSpan, ReadbackStage, Reviewed,
    Step, Target,
};
use serde_json::{Value, json};
use std::{
    cell::Cell,
    net::SocketAddrV4,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::runtime::{Runtime, RuntimeFlavor};

const LIMIT: Duration = Duration::from_secs(5);
const CLOSE: Duration = Duration::from_secs(12);
const SPANS: [(u16, usize); 5] = [
    (0x4000, 1),
    (0x4003, 2),
    (0x4201, 3),
    (0x4400, 364),
    (0x456c, 498),
];
const COUNT: usize = 13;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Route,
    Runtime,
    Selection,
    Cancelled,
    Expired,
    Identity,
    Capacity,
    LoadState,
    Control,
    Memory,
    Cleanup,
    Gateway,
    Session,
    Comparison,
}
impl Failure {
    fn key(self) -> &'static str {
        match self {
            Self::Route => "postcheck.route",
            Self::Runtime => "postcheck.runtime",
            Self::Selection => "postcheck.selection",
            Self::Cancelled => "postcheck.cancelled",
            Self::Expired => "postcheck.expired",
            Self::Identity => "postcheck.identity",
            Self::Capacity => "postcheck.capacity",
            Self::LoadState => "postcheck.load_state",
            Self::Control => "postcheck.control",
            Self::Memory => "postcheck.memory",
            Self::Cleanup => "postcheck.cleanup",
            Self::Gateway => "postcheck.gateway",
            Self::Session => "postcheck.session",
            Self::Comparison => "postcheck.comparison",
        }
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
struct Section {
    span: usize,
    base: u16,
    length: usize,
}

fn schedule() -> Result<[Section; COUNT], Failure> {
    let mut sections = [Section::default(); COUNT];
    let mut index = 0;
    for (span, (base, length)) in SPANS.into_iter().enumerate() {
        let mut offset = 0;
        while offset < length {
            let section = sections.get_mut(index).ok_or(Failure::Selection)?;
            *section = Section {
                span,
                base: base.checked_add(offset as u16).ok_or(Failure::Selection)?,
                length: (length - offset).min(96),
            };
            offset += section.length;
            index += 1;
        }
    }
    if index != COUNT {
        return Err(Failure::Selection);
    }
    Ok(sections)
}

struct Accumulator {
    data: [Vec<u8>; 5],
    next: usize,
}
impl Accumulator {
    fn new() -> Self {
        Self {
            data: Default::default(),
            next: 0,
        }
    }
    fn push(&mut self, section: Section, bytes: &[u8]) -> Result<(), Failure> {
        if schedule()?.get(self.next) != Some(&section) || bytes.len() != section.length {
            return Err(Failure::Memory);
        }
        let slot = &mut self.data[section.span];
        if SPANS[section.span].0.checked_add(slot.len() as u16) != Some(section.base) {
            return Err(Failure::Memory);
        }
        slot.extend_from_slice(bytes);
        self.next += 1;
        Ok(())
    }
    fn finish(self) -> Result<[Vec<u8>; 5], Failure> {
        if self.next != COUNT
            || self
                .data
                .iter()
                .zip(SPANS)
                .any(|(bytes, (_, length))| bytes.len() != length)
        {
            return Err(Failure::Memory);
        }
        Ok(self.data)
    }
}

struct Record {
    section: Section,
    actual_length: usize,
    device_close: Option<bool>,
    gateway_close: Option<bool>,
    error: Option<Failure>,
}
impl Record {
    fn new(section: Section) -> Self {
        Self {
            section,
            actual_length: 0,
            device_close: None,
            gateway_close: None,
            error: None,
        }
    }
    fn confirmed(&self) -> bool {
        self.device_close == Some(true) && self.gateway_close == Some(true)
    }
    fn json(&self) -> Value {
        json!({"base":self.section.base,"length":self.section.length,"actual_length":self.actual_length,
        "device_close":self.device_close,"gateway_close":self.gateway_close,"error":self.error.map(Failure::key)})
    }
}

fn remaining(
    wall: Duration,
    last: Duration,
    expires: u64,
    monotonic: Duration,
    cancelled: bool,
) -> Result<Duration, Failure> {
    if cancelled {
        return Err(Failure::Cancelled);
    }
    if wall < last {
        return Err(Failure::Expired);
    }
    Duration::from_secs(expires)
        .checked_sub(wall)
        .map(|left| left.min(monotonic))
        .filter(|left| !left.is_zero())
        .ok_or(Failure::Expired)
}

const MEASUREMENT_LIMIT: Duration = Duration::from_secs(30);

fn millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

struct Timing {
    started: Instant,
    memory_reads: Cell<usize>,
    successful_memory_reads: Cell<usize>,
    first_memory: Cell<Option<u64>>,
    last_memory: Cell<Option<u64>>,
    observation_finished: Cell<Option<u64>>,
    slowest: Cell<Option<(&'static str, Duration)>>,
}
impl Timing {
    fn new(started: Instant) -> Self {
        Self {
            started,
            memory_reads: Cell::new(0),
            successful_memory_reads: Cell::new(0),
            first_memory: Cell::new(None),
            last_memory: Cell::new(None),
            observation_finished: Cell::new(None),
            slowest: Cell::new(None),
        }
    }
    fn success(&self, name: &'static str, elapsed: Duration) {
        if self
            .slowest
            .get()
            .is_none_or(|(_, previous)| elapsed > previous)
        {
            self.slowest.set(Some((name, elapsed)));
        }
    }
    fn memory_started(&self) {
        self.memory_reads.set(self.memory_reads.get() + 1);
        if self.first_memory.get().is_none() {
            self.first_memory.set(Some(millis(self.started.elapsed())));
        }
    }
    fn memory_finished(&self, succeeded: bool) {
        self.last_memory.set(Some(millis(self.started.elapsed())));
        if succeeded {
            self.successful_memory_reads
                .set(self.successful_memory_reads.get() + 1);
        }
    }
    fn json(&self) -> Value {
        json!({"first_memory_started_ms":self.first_memory.get(),
        "last_memory_finished_ms":self.last_memory.get(),"observation_elapsed_ms":self.observation_finished.get(),
        "slowest_successful_request":self.slowest.get().map(|(name,_)|name),
        "slowest_successful_request_ms":self.slowest.get().map(|(_,elapsed)|millis(elapsed))})
    }
}

// Only this exact read-only prefix may borrow expected bytes from the plan.
// AuthorizeOnce is a delimiter, never an operation executed by this module.
fn profile_reads(steps: &[Step]) -> Result<&[Step], Failure> {
    if !matches!(steps.first(), Some(Step::Connect))
        || !matches!(steps.get(1), Some(Step::Descriptor(0x0705)))
        || !matches!(steps.get(2),Some(Step::Property {object:0,pid:56,expected}) if expected.as_slice()==[0,55])
    {
        return Err(Failure::Selection);
    }
    if !matches!(steps.get(3), Some(Step::AuthorizeOnce))
        || !matches!(
            steps.get(10),
            Some(Step::Load {
                object: 1,
                event: Event::Unload
            })
        )
    {
        return Err(Failure::Selection);
    }
    let reads = steps.get(4..10).ok_or(Failure::Selection)?;
    for (step, (object, pid, length)) in reads.iter().zip([
        (0, 11, 6),
        (0, 12, 2),
        (0, 78, 6),
        (0, 78, 6),
        (3, 1, 2),
        (3, 13, 5),
    ]) {
        if !matches!(step,Step::Property {object:actual_object,pid:actual_pid,expected}
            if *actual_object==object && *actual_pid==pid && expected.len()==length)
        {
            return Err(Failure::Selection);
        }
    }
    Ok(reads)
}

struct Driver<'a> {
    rt: &'a Runtime,
    target: Target,
    deadline: Instant,
    expires: u64,
    cancel: &'a AtomicBool,
    last_wall: Cell<Duration>,
    timing: Option<&'a Timing>,
    work_deadline: Option<Instant>,
}
impl Driver<'_> {
    fn observe<T>(
        &self,
        name: &'static str,
        run: impl FnOnce() -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let started = self.timing.map(|_| Instant::now());
        let result = run();
        if let (Some(timing), Some(started)) = (self.timing, started)
            && result.is_ok()
        {
            timing.success(name, started.elapsed());
        }
        result
    }
    fn authority(&self, limit: Duration) -> Result<Duration, Failure> {
        let wall = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|_| Failure::Expired)?;
        let monotonic = self
            .deadline
            .checked_duration_since(Instant::now())
            .unwrap_or(Duration::ZERO);
        let left = remaining(
            wall,
            self.last_wall.get(),
            self.expires,
            monotonic,
            self.cancel.load(Ordering::Acquire),
        )?;
        self.last_wall.set(wall);
        Ok(limit.min(left))
    }
    fn budget(&self, limit: Duration) -> Result<Duration, Failure> {
        let left = self.authority(limit)?;
        match self.work_deadline {
            None => Ok(left),
            Some(deadline) => deadline
                .checked_duration_since(Instant::now())
                .map(|work| left.min(work))
                .filter(|left| !left.is_zero())
                .ok_or(Failure::Expired),
        }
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
        self.observe("property", || {
            self.rt
                .block_on(session.read_property(request, limit))
                .map(|value| value.data)
                .map_err(|_| Failure::Identity)
        })
    }
    fn check_session(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        expected_capacity: Option<&[u8]>,
    ) -> Result<(), Failure> {
        let limit = self.budget(LIMIT)?;
        self.observe("session_connect", || {
            self.rt
                .block_on(session.connect(limit))
                .map_err(|_| Failure::Session)
        })?;
        let limit = self.budget(LIMIT)?;
        let descriptor = self.observe("descriptor", || {
            self.rt
                .block_on(session.read_descriptor(limit))
                .map_err(|_| Failure::Identity)
        })?;
        if descriptor.descriptor != 0 || descriptor.data != self.target.mask.to_be_bytes() {
            return Err(Failure::Identity);
        }
        if self.property(session, 0, 14, 1)? != [0] {
            return Err(Failure::Control);
        }
        let capacity = self.property(session, 0, 56, 2)?;
        if expected_capacity.is_some_and(|expected| capacity != expected) {
            return Err(Failure::Capacity);
        }
        let device =
            CapacityObservation::from_be_bytes(&capacity).map_err(|_| Failure::Capacity)?;
        let path = ManagementPathCapacity::evaluate(interface, device, RouterPath::Complete(&[]))
            .map_err(|_| Failure::Capacity)?;
        if !path.supports_long_frames() || !path.allows_info_length(55) {
            return Err(Failure::Capacity);
        }
        self.identity(session)?;
        self.loaded(session)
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
            let request = LoadStateRead::new(object).map_err(|_| Failure::Selection)?;
            let limit = self.budget(LIMIT)?;
            if self.observe("load_state", || {
                self.rt
                    .block_on(session.read_load_state(request, limit))
                    .map_err(|_| Failure::LoadState)
            })? != LoadState::Loaded
            {
                return Err(Failure::LoadState);
            }
        }
        Ok(())
    }
    fn read(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        record: &mut Record,
    ) -> Result<Vec<u8>, Failure> {
        self.check_session(session, interface, None)?;
        self.memory(session, record)
    }
    fn memory(
        &self,
        session: &mut ManagementSession<'_>,
        record: &mut Record,
    ) -> Result<Vec<u8>, Failure> {
        let mut bytes = Vec::with_capacity(record.section.length);
        while bytes.len() < record.section.length {
            let limit = self.budget(LIMIT)?;
            let address = record
                .section
                .base
                .checked_add(bytes.len() as u16)
                .ok_or(Failure::Selection)?;
            let length = (record.section.length - bytes.len()).min(12);
            let request = MemoryRead::new(address, length as u8).map_err(|_| Failure::Selection)?;
            if let Some(timing) = self.timing {
                timing.memory_started();
            }
            let result = self.observe("memory", || {
                self.rt
                    .block_on(session.read_memory(request, limit))
                    .map_err(|_| Failure::Memory)
            });
            if let Some(timing) = self.timing {
                timing.memory_finished(
                    result
                        .as_ref()
                        .is_ok_and(|value| value.address == address && value.data.len() == length),
                );
            }
            let value = result?;
            record.actual_length = bytes.len() + value.data.len();
            if value.address != address || value.data.len() != length {
                return Err(Failure::Memory);
            }
            bytes.extend_from_slice(&value.data);
        }
        self.budget(LIMIT)?;
        Ok(bytes)
    }
    fn section(&self, gateway: SocketAddrV4, record: &mut Record) -> Result<Vec<u8>, Failure> {
        self.with_session(gateway, record, |session, interface, record| {
            self.read(session, interface, record)
        })
    }
    fn with_session<T>(
        &self,
        gateway: SocketAddrV4,
        record: &mut Record,
        run: impl FnOnce(
            &mut ManagementSession<'_>,
            CapacityObservation,
            &mut Record,
        ) -> Result<T, Failure>,
    ) -> Result<T, Failure> {
        let limit = self.budget(LIMIT)?;
        let mut tunnel = Tunnel::new_udp_with_timeout(gateway.into(), limit);
        record.gateway_close = Some(false);
        // Await the fork's bounded setup directly. Never drop a dispatched
        // exchange because a separate cancellation/timeout future won a race.
        self.observe("gateway_connect", || {
            self.rt
                .block_on(tunnel.connect())
                .map_err(|_| Failure::Gateway)
        })?;
        let limit = match self.budget(LIMIT) {
            Ok(limit) => limit,
            Err(error) => {
                self.close_gateway(tunnel, record);
                return Err(error);
            }
        };
        let mut capacity = TunnelMaxApduRead::new(tunnel);
        let interface = match self.observe("capacity", || {
            self.rt
                .block_on(capacity.execute(limit))
                .map_err(|_| Failure::Capacity)
        }) {
            Ok(interface) => interface,
            Err(_) => {
                if let Some(mut close) = capacity.into_disconnect() {
                    record.gateway_close = Some(self.rt.block_on(close.execute(LIMIT)).is_ok());
                }
                return Err(Failure::Capacity);
            }
        };
        let Some(mut tunnel) = capacity.take_confirmed_tunnel() else {
            if let Some(mut close) = capacity.into_disconnect() {
                record.gateway_close = Some(self.rt.block_on(close.execute(LIMIT)).is_ok());
            }
            return Err(Failure::Capacity);
        };
        let result = match ManagementSession::new(
            &mut tunnel,
            IndividualAddress::from_raw(self.target.address),
        ) {
            Err(_) => Err(Failure::Session),
            Ok(mut session) => {
                let mut result = run(
                    &mut session,
                    CapacityObservation::Advertised(interface),
                    record,
                );
                if let Some(timing) = self.timing {
                    timing
                        .observation_finished
                        .set(Some(millis(timing.started.elapsed())));
                    // Account for the final synchronous boundary before
                    // cleanup begins. Cleanup cannot revive late read work.
                    if result.is_ok()
                        && let Err(reason) = self.budget(LIMIT)
                    {
                        result = Err(reason);
                    }
                }
                record.device_close = match session.status() {
                    ManagementSessionStatus::Ready => None,
                    ManagementSessionStatus::Closed => Some(true),
                    _ => Some(self.rt.block_on(session.close(CLOSE)).is_ok()),
                };
                result
            }
        };
        self.close_gateway(tunnel, record);
        let bytes = result?;
        if !record.confirmed() {
            return Err(Failure::Cleanup);
        }
        self.authority(LIMIT)?;
        Ok(bytes)
    }
    fn close_gateway(&self, tunnel: Tunnel, record: &mut Record) {
        let mut close = GatewayDisconnectAttempt::new(tunnel);
        // Closure has its own bound even after the acquisition lifetime ends.
        record.gateway_close = Some(self.rt.block_on(close.execute(LIMIT)).is_ok());
    }
}

pub(crate) fn acquire(
    rt: &Runtime,
    gateway: SocketAddrV4,
    target: Target,
    reviewed: &Reviewed<'_>,
    deadline: Instant,
    expires: u64,
    cancel: &AtomicBool,
) -> Value {
    let mut records = Vec::with_capacity(COUNT);
    let mut comparison = None;
    let driver = Driver {
        rt,
        target,
        deadline,
        expires,
        cancel,
        last_wall: Cell::new(Duration::ZERO),
        timing: None,
        work_deadline: None,
    };
    let result = (|| {
        if tokio::runtime::Handle::try_current().is_ok()
            || !matches!(rt.handle().runtime_flavor(), RuntimeFlavor::CurrentThread)
        {
            return Err(Failure::Runtime);
        }
        if gateway.port() == 0
            || gateway.ip().is_unspecified()
            || gateway.ip().is_multicast()
            || gateway.ip().is_broadcast()
        {
            return Err(Failure::Route);
        }
        if target.secure_required
            || target.address == 0
            || reviewed.simulation_steps(target).is_err()
        {
            return Err(Failure::Selection);
        }
        driver.budget(LIMIT)?;
        let mut assembled = Accumulator::new();
        for section in schedule()? {
            let mut record = Record::new(section);
            let read = driver.section(gateway, &mut record);
            record.error = read.as_ref().err().copied();
            records.push(record.json());
            let bytes = read?;
            assembled.push(section, &bytes)?;
        }
        let data = assembled.finish()?;
        driver.budget(LIMIT)?;
        let spans: [ReadbackSpan<'_>; 5] = std::array::from_fn(|index| ReadbackSpan {
            address: SPANS[index].0,
            data: &data[index],
        });
        let observed = Readback {
            target,
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        };
        let compared = reviewed
            .compare_readback(ReadbackStage::After, &observed)
            .map_err(|_| Failure::Comparison)?;
        let matches = compared.outcome == ReadbackOutcome::MatchingAfter;
        comparison = Some(compared);
        driver.budget(LIMIT)?;
        Ok(matches)
    })();
    let mut value = json!({"outcome":match result {Ok(true)=>"matching_after",Ok(false)=>"different_after",Err(error)=>error.key()},"sections":records});
    if let Some(compared) = comparison {
        value["plan_sha256"] = json!(compared.plan_sha256);
        value["observed_image_sha256"] = json!(compared.observed_image_sha256);
        value["planned_image_sha256"] = json!(compared.planned_image_sha256);
    }
    value
}

/// One uninterrupted read-only Before measurement. The local work cap covers
/// setup, profile checks and the final read, while cleanup has its own bounds.
/// A comparison still requires the original caller scope after both closes.
pub(crate) fn measure_before(
    rt: &Runtime,
    gateway: SocketAddrV4,
    target: Target,
    reviewed: &Reviewed<'_>,
    deadline: Instant,
    expires: u64,
    cancel: &AtomicBool,
) -> Value {
    let started = Instant::now();
    let timing = Timing::new(started);
    let mut cleanup = Record::new(Section::default());
    let mut sections = Vec::with_capacity(5);
    let mut comparison = None;
    let driver = Driver {
        rt,
        target,
        deadline,
        expires,
        cancel,
        last_wall: Cell::new(Duration::ZERO),
        timing: Some(&timing),
        work_deadline: started.checked_add(MEASUREMENT_LIMIT),
    };
    let result = (|| {
        if driver.work_deadline.is_none()
            || tokio::runtime::Handle::try_current().is_ok()
            || !matches!(rt.handle().runtime_flavor(), RuntimeFlavor::CurrentThread)
        {
            return Err(Failure::Runtime);
        }
        if gateway.port() == 0
            || gateway.ip().is_unspecified()
            || gateway.ip().is_multicast()
            || gateway.ip().is_broadcast()
        {
            return Err(Failure::Route);
        }
        if target.secure_required || target.address == 0 {
            return Err(Failure::Selection);
        }
        let steps = reviewed
            .simulation_steps(target)
            .map_err(|_| Failure::Selection)?;
        let reads = profile_reads(steps)?;
        let expected_capacity = match &steps[2] {
            Step::Property { expected, .. } => expected.as_slice(),
            _ => return Err(Failure::Selection),
        };
        driver.budget(LIMIT)?;
        let data = driver.with_session(gateway, &mut cleanup, |session, interface, _| {
            driver.check_session(session, interface, Some(expected_capacity))?;
            for step in reads {
                let Step::Property {
                    object,
                    pid,
                    expected,
                } = step
                else {
                    return Err(Failure::Selection);
                };
                if driver.property(session, *object, *pid, expected.len() as u16)? != *expected {
                    return Err(Failure::Identity);
                }
            }
            // Repeat the selected identities and all Loaded states immediately
            // before the continuous five-span snapshot, with no authorization.
            driver.identity(session)?;
            driver.loaded(session)?;
            let mut data: [Vec<u8>; 5] = Default::default();
            for (span, (base, length)) in SPANS.into_iter().enumerate() {
                let mut record = Record::new(Section { span, base, length });
                let bytes = driver.memory(session, &mut record);
                sections.push(
                    json!({"base":base,"length":length,"actual_length":record.actual_length}),
                );
                data[span] = bytes?;
            }
            // The final successful read and all prior checks must finish in
            // the same original 30-second work window, without renewal.
            driver.budget(LIMIT)?;
            Ok(data)
        })?;
        driver.authority(LIMIT)?;
        let spans: [ReadbackSpan<'_>; 5] = std::array::from_fn(|index| ReadbackSpan {
            address: SPANS[index].0,
            data: &data[index],
        });
        let observed = Readback {
            target,
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        };
        let compared = reviewed
            .compare_readback(ReadbackStage::Before, &observed)
            .map_err(|_| Failure::Comparison)?;
        let different = match compared.outcome {
            ReadbackOutcome::DifferentBefore => true,
            ReadbackOutcome::AlreadyMatchingBefore => false,
            _ => return Err(Failure::Comparison),
        };
        comparison = Some(compared);
        driver.authority(LIMIT)?;
        Ok(different)
    })();
    let mut value = json!({"outcome":match result {Ok(true)=>"different_before",Ok(false)=>"already_matching_before",Err(error)=>error.key()},
        "device_close":cleanup.device_close,"gateway_close":cleanup.gateway_close,"sections":sections,
        "elapsed_ms":millis(started.elapsed()),"memory_reads":timing.memory_reads.get(),
        "successful_memory_reads":timing.successful_memory_reads.get(),"timing":timing.json()});
    if let Some(compared) = comparison {
        value["plan_sha256"] = json!(compared.plan_sha256);
        value["observed_image_sha256"] = json!(compared.observed_image_sha256);
        value["planned_image_sha256"] = json!(compared.planned_image_sha256);
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn selected_prefix() -> Vec<Step> {
        let mut steps = vec![
            Step::Connect,
            Step::Descriptor(0x0705),
            Step::Property {
                object: 0,
                pid: 56,
                expected: vec![0, 55],
            },
            Step::AuthorizeOnce,
        ];
        for (object, pid, length) in [
            (0, 11, 6),
            (0, 12, 2),
            (0, 78, 6),
            (0, 78, 6),
            (3, 1, 2),
            (3, 13, 5),
        ] {
            steps.push(Step::Property {
                object,
                pid,
                expected: vec![0; length],
            });
        }
        steps.push(Step::Load {
            object: 1,
            event: Event::Unload,
        });
        steps
    }

    #[test]
    fn pure_before_profile_reads_have_one_fixed_pattern_and_capacity() {
        let steps = selected_prefix();
        assert_eq!(profile_reads(&steps).unwrap().len(), 6);
        for index in 0..steps.len() {
            let mut changed = selected_prefix();
            changed[index] = Step::Connect;
            if index == 0 {
                continue;
            }
            assert!(matches!(profile_reads(&changed), Err(Failure::Selection)));
        }
        let mut wrong = selected_prefix();
        wrong[2] = Step::Property {
            object: 0,
            pid: 56,
            expected: vec![0, 54],
        };
        assert!(matches!(profile_reads(&wrong), Err(Failure::Selection)));
        wrong = selected_prefix();
        wrong[6] = Step::Property {
            object: 0,
            pid: 78,
            expected: vec![0; 5],
        };
        assert!(matches!(profile_reads(&wrong), Err(Failure::Selection)));
        assert!(matches!(
            profile_reads(&steps[..10]),
            Err(Failure::Selection)
        ));
    }

    #[test]
    fn pure_before_timing_distinguishes_attempted_and_successful_memory_reads() {
        assert_eq!(MEASUREMENT_LIMIT, Duration::from_secs(30));
        let timing = Timing::new(Instant::now());
        assert!(timing.json()["first_memory_started_ms"].is_null());
        timing.memory_started();
        timing.memory_finished(true);
        timing.memory_started();
        timing.memory_finished(false);
        timing.success("property", Duration::from_millis(10));
        timing.success("memory", Duration::from_millis(9));
        assert_eq!(timing.memory_reads.get(), 2);
        assert_eq!(timing.successful_memory_reads.get(), 1);
        assert!(timing.json()["first_memory_started_ms"].is_u64());
        assert!(timing.json()["last_memory_finished_ms"].is_u64());
        assert_eq!(timing.json()["slowest_successful_request"], "property");
        assert_eq!(timing.json()["slowest_successful_request_ms"], 10);
    }

    #[test]
    fn pure_schedule_and_exact_assembly_are_bounded() {
        let sections = schedule().unwrap();
        assert_eq!(
            sections.map(|section| (section.base, section.length)),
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
                (0x474c, 18)
            ]
        );
        let mut data = Accumulator::new();
        for section in sections {
            data.push(section, &vec![0; section.length]).unwrap();
        }
        assert_eq!(
            data.finish().unwrap().each_ref().map(Vec::len),
            [1, 2, 3, 364, 498]
        );
    }

    #[test]
    fn pure_short_missing_wrong_order_or_duplicate_sections_never_complete() {
        let sections = schedule().unwrap();
        let mut data = Accumulator::new();
        assert_eq!(data.push(sections[0], &[]), Err(Failure::Memory));
        assert_eq!(data.push(sections[1], &[0; 2]), Err(Failure::Memory));
        data.push(sections[0], &[0]).unwrap();
        assert_eq!(data.push(sections[0], &[0]), Err(Failure::Memory));
        assert_eq!(data.finish(), Err(Failure::Memory));
        let mut data = Accumulator::new();
        for section in &sections[..12] {
            data.push(*section, &vec![0; section.length]).unwrap();
        }
        assert_eq!(data.finish(), Err(Failure::Memory));
    }

    #[test]
    fn pure_cleanup_requires_both_confirmations_and_retains_failure() {
        let mut record = Record::new(schedule().unwrap()[0]);
        for device in [None, Some(false), Some(true)] {
            for gateway in [None, Some(false), Some(true)] {
                record.device_close = device;
                record.gateway_close = gateway;
                assert_eq!(
                    record.confirmed(),
                    device == Some(true) && gateway == Some(true)
                );
            }
        }
        record.error = Some(Failure::Identity);
        record.gateway_close = Some(false);
        assert_eq!(record.json()["error"], "postcheck.identity");
        assert_eq!(record.json()["gateway_close"], false);
    }

    #[test]
    fn pure_cancel_expiry_and_fractional_rollback_refuse_new_work() {
        let wall = Duration::from_millis(9500);
        assert_eq!(
            remaining(wall, wall, 10, LIMIT, false),
            Ok(Duration::from_millis(500))
        );
        assert_eq!(
            remaining(wall, wall, 10, Duration::from_millis(50), false),
            Ok(Duration::from_millis(50))
        );
        assert_eq!(
            remaining(wall, wall, 10, LIMIT, true),
            Err(Failure::Cancelled)
        );
        assert_eq!(
            remaining(wall, wall, 10, Duration::ZERO, false),
            Err(Failure::Expired)
        );
        assert_eq!(
            remaining(Duration::from_secs(10), wall, 10, LIMIT, false),
            Err(Failure::Expired)
        );
        assert_eq!(
            remaining(wall, wall + Duration::from_nanos(1), 10, LIMIT, false),
            Err(Failure::Expired)
        );
    }
}
