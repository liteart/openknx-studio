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
    Readback, ReadbackLoadState, ReadbackOutcome, ReadbackSpan, ReadbackStage, Reviewed, Target,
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

struct Driver<'a> {
    rt: &'a Runtime,
    target: Target,
    deadline: Instant,
    expires: u64,
    cancel: &'a AtomicBool,
    last_wall: Cell<Duration>,
}
impl Driver<'_> {
    fn budget(&self, limit: Duration) -> Result<Duration, Failure> {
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
            .map_err(|_| Failure::Identity)
    }
    fn read(
        &self,
        session: &mut ManagementSession<'_>,
        interface: CapacityObservation,
        record: &mut Record,
    ) -> Result<Vec<u8>, Failure> {
        self.rt
            .block_on(session.connect(self.budget(LIMIT)?))
            .map_err(|_| Failure::Session)?;
        let descriptor = self
            .rt
            .block_on(session.read_descriptor(self.budget(LIMIT)?))
            .map_err(|_| Failure::Identity)?;
        if descriptor.descriptor != 0 || descriptor.data != self.target.mask.to_be_bytes() {
            return Err(Failure::Identity);
        }
        if self.property(session, 0, 14, 1)? != [0] {
            return Err(Failure::Control);
        }
        let device = CapacityObservation::from_be_bytes(&self.property(session, 0, 56, 2)?)
            .map_err(|_| Failure::Capacity)?;
        let path = ManagementPathCapacity::evaluate(interface, device, RouterPath::Complete(&[]))
            .map_err(|_| Failure::Capacity)?;
        if !path.supports_long_frames() || !path.allows_info_length(55) {
            return Err(Failure::Capacity);
        }
        if self.property(session, 0, 11, 6)? != self.target.serial
            || self.property(session, 3, 1, 2)? != [0, 3]
            || self.property(session, 3, 13, 5)? != self.target.application
        {
            return Err(Failure::Identity);
        }
        for object in 1..=3 {
            let request = LoadStateRead::new(object).map_err(|_| Failure::Selection)?;
            if self
                .rt
                .block_on(session.read_load_state(request, self.budget(LIMIT)?))
                .map_err(|_| Failure::LoadState)?
                != LoadState::Loaded
            {
                return Err(Failure::LoadState);
            }
        }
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
            let value = self
                .rt
                .block_on(session.read_memory(request, limit))
                .map_err(|_| Failure::Memory)?;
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
        let limit = self.budget(LIMIT)?;
        let mut tunnel = Tunnel::new_udp_with_timeout(gateway.into(), limit);
        record.gateway_close = Some(false);
        // Await the fork's bounded setup directly. Never drop a dispatched
        // exchange because a separate cancellation/timeout future won a race.
        self.rt
            .block_on(tunnel.connect())
            .map_err(|_| Failure::Gateway)?;
        let limit = match self.budget(LIMIT) {
            Ok(limit) => limit,
            Err(error) => {
                self.close_gateway(tunnel, record);
                return Err(error);
            }
        };
        let mut capacity = TunnelMaxApduRead::new(tunnel);
        let interface = match self.rt.block_on(capacity.execute(limit)) {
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
                let result = self.read(
                    &mut session,
                    CapacityObservation::Advertised(interface),
                    record,
                );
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
        self.budget(LIMIT)?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
