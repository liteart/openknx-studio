//! Test-only adapter for the pinned, unpublished fork and the separate
//! Task-158 System 7 peer. No socket, tunnel, real clock wait or hardware.
#![forbid(unsafe_code)]

mod selections;
use knust::protocol::{
    AdditionalLoadControlWrite, Address, AuthorizeRequest, BasicRestart, CemiFrame,
    DeviceDescriptorRead, DeviceDescriptorResponse, ExtendedControlField, FrameType, LoadState,
    MessageCode, Priority, PropertyValueRead, TpciFrame,
    path_capacity::{CapacityObservation, ManagementPathCapacity, RouterPath},
};
use knx_selected_product_parser::{
    GLASS_LITE_APPLICATION_ID, GlassLiteBinding,
    glass_lite_plan::{
        self, Readback, ReadbackLoadState, ReadbackOutcome, ReadbackSpan, ReadbackStage, Reviewed,
        Step, Target,
    },
    sha256,
};
use knx_sim::{
    bus::event::RecordingSink,
    device::{Device, LoadState as PeerState, ProfileOverrides, Sys7GroupComm},
    prod::read_knxprod_bytes,
    wire::{Apdu, CemiLData, IndividualAddress, Tpci},
};
use selections::{Connected, Rejection, Request, Selections};
use std::sync::{Arc, atomic::AtomicBool};

const TARGET: Target = Target {
    address: 0x1101,
    mask: 0x0705,
    serial: [0, 0x83, 1, 2, 3, 4],
    application: [0, 0x83, 0, 0x90, 0x13],
    secure_required: false,
};
const REVIEW: &str = "48be7bef180d86b3863e9d0a89732375e01273054117522101cfb9913eeb0cec";

#[derive(Debug, PartialEq)]
struct Failure {
    step: usize,
    quarantine: bool,
}

struct Peer {
    step: usize,
    drop_at: Option<usize>,
    fixture_control: Option<u8>,
    disconnects: usize,
    restarted: bool,
    retired: bool,
    checked: bool,
    expected_group: u16,
    bus: knx_sim::bus::Bus,
    writes: usize,
    exchange: u8,
}

impl Peer {
    fn new(archive: &[u8], mask: &str, version: [u8; 5]) -> Self {
        let product = read_knxprod_bytes(archive, Some(GLASS_LITE_APPLICATION_ID)).unwrap();
        let options = ProfileOverrides {
            mask: Some(mask.into()),
            ..Default::default()
        };
        let device = Device::from_product_with_overrides(
            IndividualAddress(TARGET.address),
            &product,
            PeerState::Unloaded,
            options,
            Arc::new(RecordingSink::new()),
        )
        .unwrap()
        .with_property(0, 11, TARGET.serial.to_vec())
        .with_property(0, 56, vec![0, 55])
        .with_property(0, 78, vec![0, 0, 0, 0, 1, 0x2c])
        .with_property(3, 1, vec![0, 3])
        .with_property(3, 13, version.to_vec());
        let mut bus = knx_sim::bus::Bus::new(Arc::new(RecordingSink::new()));
        bus.add_device(device);
        Self {
            bus,
            step: 0,
            drop_at: None,
            fixture_control: None,
            disconnects: 0,
            restarted: false,
            retired: false,
            checked: false,
            expected_group: 0x0a03,
            writes: 0,
            exchange: 0,
        }
    }

    // Fixed in-memory peer fixture. The simulator owns connected framing.
    fn input(&mut self, tpdu: Vec<u8>) -> Vec<CemiLData> {
        use knust::protocol::IndividualAddress as Address16;
        let mut request = CemiFrame::new(
            MessageCode::LDataReq,
            Address16::from_raw(0x11fe),
            Address::Individual(Address16::from_raw(TARGET.address)),
            tpdu[1..].to_vec(),
        );
        request.tpci = tpdu[0];
        request.control_field.priority = Priority::System;
        if request.data_length > 15 {
            request.control_field.frame_type = FrameType::Extended;
            request.extended_control_field = Some(ExtendedControlField {
                extended_frame_format: 0,
            });
        }
        let frame = CemiLData::decode(&request.serialize()).unwrap();
        let replies = self.bus.deliver_from_tool(&frame);
        if self.drop_at == Some(self.step) && !replies.is_empty() {
            self.drop_at = None;
            return Vec::new();
        }
        replies
    }
    fn control(&mut self, frame: TpciFrame) {
        if matches!(frame, TpciFrame::Disconnect) {
            self.disconnects += 1;
        }
        assert!(self.input(vec![frame.encode()]).is_empty());
    }
    fn exchange(&mut self, request: &[u8]) -> Result<Vec<u8>, usize> {
        let seq = self.exchange % 16;
        self.exchange += 1;
        let q = Apdu::parse(request).unwrap();
        let responses = self.input(Apdu::encode_connected(seq, q.apci_raw, &q.data));
        let [ack, data] = responses.as_slice() else {
            return Err(self.step);
        };
        if ack.tpdu.first().copied().map(Tpci::from_byte) != Some(Tpci::Ack(seq))
            || data.tpdu.first().copied().map(Tpci::from_byte) != Some(Tpci::DataConnected(seq))
        {
            return Err(self.step);
        }
        let answer = Apdu::parse(&data.tpdu).ok_or(self.step)?;
        self.control(TpciFrame::Ack { sequence: seq });
        Ok([answer.apci_raw.to_be_bytes().as_slice(), &answer.data].concat())
    }

    fn additional(&mut self, request: AdditionalLoadControlWrite) -> Result<(), usize> {
        self.writes += 1;
        let response = self.exchange(&request.encode())?;
        if request.decode_response(&response).map_err(|_| self.step)? != LoadState::Loading {
            return Err(self.step);
        }
        Ok(())
    }

    // Use the simulated device's storage independently of the step payloads.
    // Identity is the synthetic expectation checked by the preflight exchanges.
    fn compare_device(
        &self,
        reviewed: &Reviewed<'_>,
        stage: ReadbackStage,
    ) -> Result<ReadbackOutcome, usize> {
        let device = self
            .bus
            .device(IndividualAddress(TARGET.address))
            .ok_or(self.step)?;
        let load_states = [1, 2, 3].map(|object| match device.load_state(object) {
            Some(PeerState::Loaded) => ReadbackLoadState::Loaded,
            Some(PeerState::Unloaded) => ReadbackLoadState::Unloaded,
            _ => ReadbackLoadState::Unknown,
        });
        let regions = [
            (0x4000_u16, 1),
            (0x4003, 2),
            (0x4201, 3),
            (0x4400, 364),
            (0x456c, 498),
        ];
        let data = regions.map(|(start, length)| device.memory().read(u32::from(start), length));
        let spans: [_; 5] = std::array::from_fn(|i| ReadbackSpan {
            address: regions[i].0,
            data: &data[i],
        });
        let evidence = Readback {
            target: TARGET,
            load_states,
            spans: &spans,
        };
        reviewed
            .compare_readback(stage, &evidence)
            .map(|result| result.outcome)
            .map_err(|_| self.step)
    }

    fn run(&mut self, reviewed: &Reviewed<'_>, route: RouterPath<'_>) -> Result<(), Failure> {
        let steps = reviewed.simulation_steps(TARGET).unwrap();
        self.process(reviewed, steps, route).map_err(|step| {
            if self.disconnects == 0 {
                self.control(TpciFrame::Disconnect);
            }
            // Model retirement after any possible restart, including lost ACK.
            self.retired |= self.restarted;
            Failure {
                step,
                quarantine: self.writes > 0,
            }
        })
    }

    fn process(
        &mut self,
        reviewed: &Reviewed<'_>,
        steps: &[Step],
        route: RouterPath<'_>,
    ) -> Result<(), usize> {
        let mut writes = None;
        for (i, step) in steps.iter().enumerate() {
            self.step = i;
            if i == 15
                && let Some(value) = self.fixture_control.take()
            {
                // The pinned peer does not set User Stopped on unload. Seed its
                // writable property through an extra in-memory fixture exchange.
                // This is never a plan operation or a connected-device adapter.
                let seed =
                    knust::protocol::PropertyValueWrite::new(0, 14, 1, 1, 1, vec![value]).unwrap();
                seed.decode_response(&self.exchange(&seed.encode()).unwrap())
                    .unwrap();
            }
            // Before the first possible unload, the initial state must differ.
            if i == 10
                && self.compare_device(reviewed, ReadbackStage::Before)?
                    != ReadbackOutcome::DifferentBefore
            {
                return Err(i);
            }
            match step {
                Step::Connect => self.control(TpciFrame::Connect),
                Step::Descriptor(mask) => {
                    let request = DeviceDescriptorRead { descriptor: 0 };
                    let response =
                        DeviceDescriptorResponse::decode(&self.exchange(&request.encode())?)
                            .map_err(|_| i)?;
                    if response.descriptor != 0 || response.data != mask.to_be_bytes() {
                        return Err(i);
                    }
                }
                Step::Property {
                    object,
                    pid,
                    expected,
                } => {
                    let request =
                        PropertyValueRead::new(*object, *pid, 1, 1, expected.len() as u16).unwrap();
                    let response = request
                        .decode_response(&self.exchange(&request.encode())?)
                        .map_err(|_| i)?;
                    if &response.data != expected {
                        return Err(i);
                    }
                    if (*object, *pid) == (0, 56) {
                        let interface = CapacityObservation::from_be_bytes(&[0, 55]).unwrap();
                        let target = CapacityObservation::from_be_bytes(&response.data).unwrap();
                        let path =
                            ManagementPathCapacity::evaluate(interface, target, route).unwrap();
                        writes = Some(Selections::prepare(reviewed, TARGET, path).map_err(|_| i)?);
                    }
                }
                Step::AuthorizeOnce => {
                    let request = AuthorizeRequest::new(0x1234_abcd); // synthetic free-access peer
                    if request
                        .decode_response(&self.exchange(&request.encode())?)
                        .map_err(|_| i)?
                        .raw()
                        != 0
                    {
                        return Err(i);
                    }
                }
                Step::Load { .. }
                | Step::Allocate { .. }
                | Step::Task { .. }
                | Step::EnableVerifyMode(_)
                | Step::Memory { .. } => {
                    let selected = writes.as_mut().ok_or(i)?.take(i).map_err(|_| i)?;
                    match selected.request() {
                        Request::Basic(request, expected) => {
                            self.writes += 1;
                            let response = self.exchange(&request.encode())?;
                            if request.decode_response(&response).map_err(|_| i)? != *expected {
                                return Err(i);
                            }
                        }
                        Request::Additional(request) => self.additional(*request)?,
                        Request::Verify(request) => {
                            self.writes += 1;
                            request
                                .decode_response(&self.exchange(&request.encode())?)
                                .map_err(|_| i)?;
                            if let Step::EnableVerifyMode(glass_lite_plan::VerifyMode::Stopped) =
                                step
                            {
                                assert_eq!(request.data(), &[5]);
                                let read = request.selection();
                                if read
                                    .decode_response(&self.exchange(&read.encode())?)
                                    .map_err(|_| i)?
                                    .data
                                    != [5]
                                {
                                    return Err(i);
                                }
                            }
                        }
                        Request::Memory(request) => {
                            self.writes += 1;
                            request
                                .decode_verify_response(&self.exchange(&request.encode())?)
                                .map_err(|_| i)?;
                        }
                    }
                }
                Step::Restart => {
                    if !writes.as_ref().is_some_and(Selections::exhausted) {
                        return Err(i);
                    }
                    self.restarted = true;
                    let seq = self.exchange % 16;
                    let restart = Apdu::parse(&BasicRestart.encode()).unwrap();
                    let responses =
                        self.input(Apdu::encode_connected(seq, restart.apci_raw, &restart.data));
                    if responses
                        .first()
                        .and_then(|ack| ack.tpdu.first())
                        .copied()
                        .map(Tpci::from_byte)
                        != Some(Tpci::Ack(seq))
                    {
                        return Err(i);
                    }
                }
                Step::Disconnect => self.control(TpciFrame::Disconnect),
                Step::Retire => {
                    assert_eq!(i, 52);
                    self.retired = true;
                } // no physical session to retire
                Step::CheckPostconditions => {
                    self.checked = true;
                    if self.compare_device(reviewed, ReadbackStage::After)?
                        != ReadbackOutcome::MatchingAfter
                    {
                        return Err(i);
                    }
                    let device = self
                        .bus
                        .device(IndividualAddress(TARGET.address))
                        .ok_or(i)?;
                    let mem = device.memory();
                    if !(1..=3).all(|object| device.load_state(object) == Some(PeerState::Loaded))
                        || sha256(&mem.read(0x456c, 498))
                            != "9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719"
                        || sha256(&mem.read(0x4400, 364))
                            != "0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81"
                    {
                        return Err(i);
                    }
                    let groups = Sys7GroupComm::from_tables(mem, 0x4000, 0x4201, 0x4400);
                    if groups.objects().len() != 1
                        || groups.send_ga(0).map(|ga| ga.0) != Some(self.expected_group)
                    {
                        return Err(i);
                    }
                }
            }
        }
        Ok(())
    }
}

fn fixture() -> (Vec<u8>, glass_lite_plan::Plan) {
    fixture_for(false)
}
fn fixture_for(stopped: bool) -> (Vec<u8>, glass_lite_plan::Plan) {
    use knust_types::protocol::{GroupAddress, dpt::DptType};
    assert_eq!(glass_lite_plan::FORK_REVISION, env!("PLAN_FORK_REVISION"));
    use std::io::Read;
    let mut archive = Vec::new();
    std::fs::File::open(std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap())
        .unwrap()
        .take(2 * 1024 * 1024 + 1)
        .read_to_end(&mut archive)
        .unwrap();
    let binding = GlassLiteBinding {
        object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
        object_number: 0,
        group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
        dpt: DptType::Switch,
        secure_required: false,
    };
    let compile = if stopped {
        glass_lite_plan::build_stopped
    } else {
        glass_lite_plan::build
    };
    let plan = compile(&archive, TARGET, 3, &binding, &AtomicBool::new(false)).unwrap();
    (archive, plan)
}

#[test]
fn selected_peer_checks_every_exchange_and_fails_before_writes_on_mismatch() {
    let (archive, plan) = fixture();
    let reviewed = plan.review(REVIEW).unwrap();
    let mut peer = Peer::new(&archive, "0705", TARGET.application);
    assert_eq!(peer.run(&reviewed, RouterPath::Complete(&[])), Ok(()));
    assert_eq!((peer.exchange, peer.writes), (49, 39));
    assert_eq!(
        peer.compare_device(&reviewed, ReadbackStage::Before),
        Ok(ReadbackOutcome::AlreadyMatchingBefore)
    );
    assert!(peer.checked && peer.restarted && peer.retired && peer.disconnects == 1);
    for (mask, app, route, failed_at) in [
        ("0701", TARGET.application, RouterPath::Complete(&[]), 1),
        (
            "0705",
            [0, 0x83, 0, 0x90, 0x12],
            RouterPath::Complete(&[]),
            9,
        ),
        ("0705", TARGET.application, RouterPath::Unknown, 2),
    ] {
        let mut peer = Peer::new(&archive, mask, app);
        assert_eq!(
            peer.run(&reviewed, route),
            Err(Failure {
                step: failed_at,
                quarantine: false
            })
        );
        assert_eq!(peer.writes, 0);
    }
}

#[test]
fn missing_reply_stops_the_plan_even_if_the_peer_applied_the_write() {
    let (archive, plan) = fixture();
    let reviewed = plan.review(REVIEW).unwrap();
    for step in 1..=50 {
        let mut peer = Peer::new(&archive, "0705", TARGET.application);
        peer.drop_at = Some(step);
        assert_eq!(
            peer.run(&reviewed, RouterPath::Complete(&[])),
            Err(Failure {
                step,
                quarantine: step >= 10
            })
        );
        assert_eq!(peer.drop_at, None);
        assert_eq!(peer.disconnects, 1);
        assert_eq!(peer.restarted, step == 50);
        assert_eq!(peer.retired, step == 50);
        assert!(!peer.checked);
        assert_eq!(peer.exchange as usize, step.min(49));
        assert_eq!(
            peer.writes,
            step.min(49).saturating_sub(9) - usize::from(step >= 15)
        );
        if step == 30 {
            let device = peer.bus.device(IndividualAddress(TARGET.address)).unwrap();
            assert_eq!(device.load_state(3), Some(PeerState::Loading));
            let Step::Memory { address, data } = &reviewed.simulation_steps(TARGET).unwrap()[step]
            else {
                panic!("first long block")
            };
            assert!(data.iter().any(|&byte| byte != 0));
            assert!(device.memory().read(u32::from(*address), 52) == *data);
        }
    }
}

#[test]
fn loaded_objects_and_restart_ack_cannot_mask_a_wrong_binding() {
    let (archive, plan) = fixture();
    let reviewed = plan.review(REVIEW).unwrap();
    let mut peer = Peer::new(&archive, "0705", TARGET.application);
    peer.expected_group ^= 1;
    assert_eq!(
        peer.run(&reviewed, RouterPath::Complete(&[])),
        Err(Failure {
            step: 53,
            quarantine: true
        })
    );
    assert_eq!((peer.exchange, peer.writes, peer.disconnects), (49, 39, 1));
    assert!(peer.restarted && peer.retired && peer.checked);
}

#[test]
fn every_selected_write_fits_before_unload_and_binds_to_a_fresh_attempt() {
    use knust::transport::management_session::{ConnectedWriteStatus, ExperimentalWriteStatus};
    let (_, plan) = fixture();
    let reviewed = plan.review(REVIEW).unwrap();
    let observed = CapacityObservation::from_be_bytes(&[0, 55]).unwrap();
    let direct = RouterPath::Complete(&[]);
    let path = ManagementPathCapacity::evaluate(observed, observed, direct).unwrap();
    let mut wrong = TARGET;
    wrong.serial[5] ^= 1;
    assert!(matches!(
        Selections::prepare(&reviewed, wrong, path),
        Err(Rejection::Identity)
    ));
    let short = CapacityObservation::from_be_bytes(&[0, 54]).unwrap();
    for (interface, target, route) in [
        (short, observed, direct),
        (observed, short, direct),
        (observed, observed, RouterPath::Unknown),
    ] {
        let capacity = ManagementPathCapacity::evaluate(interface, target, route).unwrap();
        assert!(matches!(
            Selections::prepare(&reviewed, TARGET, capacity),
            Err(Rejection::Path)
        ));
    }
    let mut order = Selections::prepare(&reviewed, TARGET, path).unwrap();
    assert!(matches!(order.take(11), Err(Rejection::Order)));
    assert!(matches!(order.take(10), Err(Rejection::Order)));
    let mut selections = Selections::prepare(&reviewed, TARGET, path).unwrap();
    let mut counts = [0; 3];
    for (index, step) in reviewed
        .simulation_steps(TARGET)
        .unwrap()
        .iter()
        .enumerate()
    {
        if !matches!(
            step,
            Step::Load { .. }
                | Step::Allocate { .. }
                | Step::Task { .. }
                | Step::EnableVerifyMode(_)
                | Step::Memory { .. }
        ) {
            continue;
        }
        let selection = selections.take(index).unwrap();
        if let Step::Memory { address, data } = step {
            let Request::Memory(request) = selection.request() else {
                panic!("expected memory")
            };
            assert_eq!(request.selection().address(), *address);
            assert!(request.data() == data);
        }
        match (step, selection.into_connected()) {
            (
                Step::Load { .. } | Step::Allocate { .. } | Step::Task { .. },
                Connected::Control(attempt),
            ) => {
                assert_eq!(attempt.status(), ExperimentalWriteStatus::NotDispatched);
                counts[0] += 1;
            }
            (Step::EnableVerifyMode(_), Connected::Verify(attempt)) => {
                assert_eq!(attempt.status(), ConnectedWriteStatus::NotDispatched);
                counts[1] += 1;
            }
            (Step::Memory { .. }, Connected::Memory(attempt)) => {
                assert_eq!(attempt.status(), ExperimentalWriteStatus::NotDispatched);
                counts[2] += 1;
            }
            _ => panic!("wrong connected service"),
        }
    }
    assert!(selections.exhausted());
    assert_eq!(counts, [18, 1, 20]);
}

#[test]
fn allocation_control_is_fixed_before_review_and_never_selected_from_a_reply() {
    for (stopped, value, accepted) in [
        (false, 1, false),
        (true, 0, false),
        (true, 1, true),
        (true, 3, false),
        (true, 5, false),
        (true, 9, false),
        (true, 0x81, false),
    ] {
        let (archive, plan) = fixture_for(stopped);
        let reviewed = plan.review(plan.digest()).unwrap();
        let mut peer = Peer::new(&archive, "0705", TARGET.application);
        peer.fixture_control = Some(value);
        let result = peer.run(&reviewed, RouterPath::Complete(&[]));
        assert_eq!(peer.fixture_control, None);
        if accepted {
            assert_eq!(result, Ok(()));
            assert_eq!(peer.writes, 39);
            assert!(peer.checked && peer.restarted && peer.retired);
        } else {
            assert_eq!(
                result,
                Err(Failure {
                    step: 15,
                    quarantine: true
                })
            );
            assert_eq!(peer.writes, 5);
            assert!(!peer.checked && !peer.restarted);
        }
        assert_eq!(peer.disconnects, 1);
    }
}
