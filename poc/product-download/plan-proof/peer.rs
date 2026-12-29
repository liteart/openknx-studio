//! Test-only adapter for the pinned, unpublished fork and the separate
//! Task-158 System 7 peer. No socket, tunnel, real clock wait or hardware.
#![forbid(unsafe_code)]

use knust::protocol::{
    AbsoluteSegmentAllocation, AbsoluteTaskAllocation, AdditionalLoadControl,
    AdditionalLoadControlWrite, Address, AuthorizeRequest, BasicRestart, CemiFrame,
    ClassicMemoryWrite, DeviceDescriptorRead, DeviceDescriptorResponse, ExtendedControlField,
    FrameType, LoadApplicationId, LoadControlEvent, LoadControlWrite, LoadState, MessageCode,
    Priority, PropertyValueRead, PropertyValueWrite, SegmentAccess, SegmentMemoryType, TpciFrame,
    path_capacity::{CapacityObservation, ManagementPathCapacity, RouterPath},
};
use knx_selected_product_parser::{
    GLASS_LITE_APPLICATION_ID, GlassLiteBinding,
    glass_lite_plan::{self, Event, Reviewed, Step, Storage, Target},
    sha256,
};
use knx_sim::{
    bus::event::RecordingSink,
    device::{Device, LoadState as PeerState, ProfileOverrides, Sys7GroupComm},
    prod::read_knxprod_bytes,
    wire::{Apdu, CemiLData, IndividualAddress, Tpci},
};
use std::sync::{Arc, atomic::AtomicBool};

const TARGET: Target = Target {
    address: 0x1101,
    mask: 0x0705,
    serial: [0, 0x83, 1, 2, 3, 4],
    application: [0, 0x83, 0, 0x90, 0x13],
    secure_required: false,
};
const REVIEW: &str = "4aa5efcbc7d3faaa9ad30b04b0c3d6d9855a3b44f8ec90678edcb442a17a61a2";

struct Peer {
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
        self.bus.deliver_from_tool(&frame)
    }
    fn control(&mut self, frame: TpciFrame) {
        assert!(self.input(vec![frame.encode()]).is_empty());
    }
    fn exchange(&mut self, request: &[u8]) -> Vec<u8> {
        let seq = self.exchange % 16;
        self.exchange += 1;
        let q = Apdu::parse(request).unwrap();
        let responses = self.input(Apdu::encode_connected(seq, q.apci_raw, &q.data));
        assert_eq!(responses.len(), 2, "exchange {}", self.exchange);
        assert_eq!(Tpci::from_byte(responses[0].tpdu[0]), Tpci::Ack(seq));
        let reply = &responses[1].tpdu;
        assert_eq!(Tpci::from_byte(reply[0]), Tpci::DataConnected(seq));
        let answer = Apdu::parse(reply).unwrap();
        self.control(TpciFrame::Ack { sequence: seq });
        [answer.apci_raw.to_be_bytes().as_slice(), &answer.data].concat()
    }

    fn additional(&mut self, request: AdditionalLoadControlWrite) {
        self.writes += 1;
        let response = self.exchange(&request.encode());
        assert_eq!(
            request.decode_response(&response).unwrap(),
            LoadState::Loading
        );
    }

    fn run(&mut self, reviewed: &Reviewed<'_>, route: RouterPath<'_>) -> Result<(), usize> {
        let steps = reviewed.simulation_steps(TARGET).unwrap();
        let result = self.process(steps, route);
        if result.is_err() {
            self.control(TpciFrame::Disconnect);
        }
        result
    }

    fn process(&mut self, steps: &[Step], route: RouterPath<'_>) -> Result<(), usize> {
        for (i, step) in steps.iter().enumerate() {
            match step {
                Step::Connect => self.control(TpciFrame::Connect),
                Step::Descriptor(mask) => {
                    let request = DeviceDescriptorRead { descriptor: 0 };
                    let response =
                        DeviceDescriptorResponse::decode(&self.exchange(&request.encode()))
                            .unwrap();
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
                        .decode_response(&self.exchange(&request.encode()))
                        .map_err(|_| i)?;
                    if &response.data != expected {
                        return Err(i);
                    }
                    if (*object, *pid) == (0, 56) {
                        let interface = CapacityObservation::from_be_bytes(&[0, 55]).unwrap();
                        let target = CapacityObservation::from_be_bytes(&response.data).unwrap();
                        let path =
                            ManagementPathCapacity::evaluate(interface, target, route).unwrap();
                        if !path.allows_info_length(55) {
                            return Err(i);
                        }
                    }
                }
                Step::AuthorizeOnce => {
                    let request = AuthorizeRequest::new(0x1234_abcd); // synthetic free-access peer
                    if request
                        .decode_response(&self.exchange(&request.encode()))
                        .unwrap()
                        .raw()
                        != 0
                    {
                        return Err(i);
                    }
                }
                Step::Load { object, event } => {
                    let (event, expected) = match event {
                        Event::Unload => (LoadControlEvent::Unload, LoadState::Unloaded),
                        Event::Start => (LoadControlEvent::StartLoading, LoadState::Loading),
                        Event::Complete => (LoadControlEvent::LoadCompleted, LoadState::Loaded),
                    };
                    let request = LoadControlWrite::new(*object, event).unwrap();
                    self.writes += 1;
                    let response = self.exchange(&request.encode());
                    assert_eq!(request.decode_response(&response).unwrap(), expected);
                }
                Step::Allocate {
                    object,
                    start,
                    length,
                    access,
                    storage,
                } => {
                    let levels = SegmentAccess::new(access >> 4, access & 15).unwrap();
                    let memory = if *storage == Storage::ChecksummedEeprom {
                        SegmentMemoryType::Eeprom
                    } else {
                        SegmentMemoryType::Ram
                    };
                    let segment =
                        AbsoluteSegmentAllocation::new(*start, *length, levels, memory).unwrap();
                    let control = if *storage == Storage::Stack {
                        AdditionalLoadControl::AbsoluteStack(segment)
                    } else {
                        AdditionalLoadControl::AbsoluteData(segment)
                    };
                    let request = AdditionalLoadControlWrite::new(*object, control).unwrap();
                    self.additional(if *storage == Storage::ChecksummedEeprom {
                        request.with_eeprom_checksum().unwrap()
                    } else {
                        request
                    });
                }
                Step::Task {
                    object,
                    start,
                    pei,
                    application: [a, b, c, d, version],
                } => {
                    let app = LoadApplicationId::new(
                        u16::from_be_bytes([*a, *b]),
                        u16::from_be_bytes([*c, *d]),
                        *version,
                    );
                    let task = AbsoluteTaskAllocation::new(*start, *pei, app);
                    self.additional(
                        AdditionalLoadControlWrite::new(
                            *object,
                            AdditionalLoadControl::AbsoluteTask(task),
                        )
                        .unwrap(),
                    );
                }
                Step::EnableVerifyMode => {
                    let request = PropertyValueWrite::new(0, 14, 1, 1, 1, vec![4]).unwrap();
                    self.writes += 1;
                    request
                        .decode_response(&self.exchange(&request.encode()))
                        .unwrap();
                }
                Step::Memory { address, data } => {
                    let request = ClassicMemoryWrite::new(*address, data.clone()).unwrap();
                    assert!(request.cemi_length() <= 55);
                    self.writes += 1;
                    request
                        .decode_verify_response(&self.exchange(&request.encode()))
                        .unwrap();
                }
                Step::Restart => {
                    let seq = self.exchange % 16;
                    let restart = Apdu::parse(&BasicRestart.encode()).unwrap();
                    let responses =
                        self.input(Apdu::encode_connected(seq, restart.apci_raw, &restart.data));
                    assert_eq!(Tpci::from_byte(responses[0].tpdu[0]), Tpci::Ack(seq));
                }
                Step::Disconnect => self.control(TpciFrame::Disconnect),
                Step::Retire => assert_eq!(i, 52), // no physical session to retire
                Step::CheckPostconditions => {
                    let device = self.bus.device(IndividualAddress(TARGET.address)).unwrap();
                    for object in 1..=3 {
                        assert_eq!(device.load_state(object), Some(PeerState::Loaded));
                    }
                    let mem = device.memory();
                    assert_eq!(
                        sha256(&mem.read(0x456c, 498)),
                        "9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719"
                    );
                    assert_eq!(
                        sha256(&mem.read(0x4400, 364)),
                        "0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81"
                    );
                    let groups = Sys7GroupComm::from_tables(mem, 0x4000, 0x4201, 0x4400);
                    assert_eq!(groups.objects().len(), 1);
                    assert_eq!(groups.send_ga(0).unwrap().0, 0x0a03);
                }
            }
        }
        Ok(())
    }
}

#[test]
fn selected_peer_checks_every_exchange_and_fails_before_writes_on_mismatch() {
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
    let plan =
        glass_lite_plan::build(&archive, TARGET, 3, &binding, &AtomicBool::new(false)).unwrap();
    let reviewed = plan.review(REVIEW).unwrap();
    let mut peer = Peer::new(&archive, "0705", TARGET.application);
    assert_eq!(peer.run(&reviewed, RouterPath::Complete(&[])), Ok(()));
    assert_eq!((peer.exchange, peer.writes), (49, 39));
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
        assert_eq!(peer.run(&reviewed, route), Err(failed_at));
        assert_eq!(peer.writes, 0);
    }
}
