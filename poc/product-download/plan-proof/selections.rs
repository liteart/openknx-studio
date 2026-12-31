//! Construct the entire selected set before exposing the first destructive
//! request. No authorization, network or dispatch capability is provided.
use knust::protocol::{
    AbsoluteSegmentAllocation, AbsoluteTaskAllocation, AdditionalLoadControl,
    AdditionalLoadControlWrite, ClassicMemoryWrite, IndividualAddress, LoadApplicationId,
    LoadControlEvent, LoadControlWrite, LoadState, PropertyValueWrite, SegmentAccess,
    SegmentMemoryType, path_capacity::ManagementPathCapacity,
};
use knust::transport::management_session::{
    ConnectedLoadControlWrite, ConnectedPropertyWrite, ConnectedQualifiedMemoryWrite,
};
use knx_selected_product_parser::glass_lite_plan::{Event, Reviewed, Step, Storage, Target};
use std::collections::VecDeque;

pub(super) struct Selections {
    rejected: bool,
    requests: VecDeque<(usize, Selection)>,
}

pub(super) struct Selection {
    target: IndividualAddress,
    path: ManagementPathCapacity,
    request: Request,
}

pub(super) enum Request {
    Basic(LoadControlWrite, LoadState),
    Additional(AdditionalLoadControlWrite),
    Verify(PropertyValueWrite),
    Memory(ClassicMemoryWrite),
}

pub(super) enum Connected {
    Control(ConnectedLoadControlWrite),
    Verify(ConnectedPropertyWrite),
    Memory(ConnectedQualifiedMemoryWrite),
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Rejection {
    Identity,
    Path,
    Control,
    Memory,
    Layout,
    Order,
}

impl Selections {
    // Preflight can validate the actual path without creating a write request.
    pub(super) fn require_path(path: ManagementPathCapacity) -> Result<(), Rejection> {
        if !path.supports_long_frames() || !path.allows_info_length(55) {
            return Err(Rejection::Path);
        }
        Ok(())
    }

    pub(super) fn prepare(
        reviewed: &Reviewed<'_>,
        observed: Target,
        path: ManagementPathCapacity,
    ) -> Result<Self, Rejection> {
        let steps = reviewed
            .simulation_steps(observed)
            .map_err(|_| Rejection::Identity)?;
        Self::from_bound_steps(steps, observed, path)
    }

    // This helper is private to the containing adapter. The plan proof
    // obtains its slice from simulation_steps. The device journal already
    // owns the exact immutable slice returned by device_steps.
    pub(super) fn from_bound_steps(
        steps: &[Step],
        observed: Target,
        path: ManagementPathCapacity,
    ) -> Result<Self, Rejection> {
        Self::require_path(path)?;
        let target = IndividualAddress::from_raw(observed.address);
        let mut requests = VecDeque::new();
        let mut counts = [0usize; 3];
        for (index, step) in steps.iter().enumerate() {
            let request = match step {
                Step::Load { object, event } => {
                    let (event, expected) = match event {
                        Event::Unload => (LoadControlEvent::Unload, LoadState::Unloaded),
                        Event::Start => (LoadControlEvent::StartLoading, LoadState::Loading),
                        Event::Complete => (LoadControlEvent::LoadCompleted, LoadState::Loaded),
                    };
                    Request::Basic(
                        LoadControlWrite::new(*object, event).map_err(|_| Rejection::Control)?,
                        expected,
                    )
                }
                Step::Allocate {
                    object,
                    start,
                    length,
                    access,
                    storage,
                } => {
                    let levels = SegmentAccess::new(access >> 4, access & 15)
                        .map_err(|_| Rejection::Control)?;
                    let memory = match storage {
                        Storage::ChecksummedEeprom => SegmentMemoryType::Eeprom,
                        Storage::Ram | Storage::Stack => SegmentMemoryType::Ram,
                    };
                    let segment = AbsoluteSegmentAllocation::new(*start, *length, levels, memory)
                        .map_err(|_| Rejection::Control)?;
                    let control = if *storage == Storage::Stack {
                        AdditionalLoadControl::AbsoluteStack(segment)
                    } else {
                        AdditionalLoadControl::AbsoluteData(segment)
                    };
                    let request = AdditionalLoadControlWrite::new(*object, control)
                        .map_err(|_| Rejection::Control)?;
                    Request::Additional(if *storage == Storage::ChecksummedEeprom {
                        request
                            .with_eeprom_checksum()
                            .map_err(|_| Rejection::Control)?
                    } else {
                        request
                    })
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
                    Request::Additional(
                        AdditionalLoadControlWrite::new(
                            *object,
                            AdditionalLoadControl::AbsoluteTask(task),
                        )
                        .map_err(|_| Rejection::Control)?,
                    )
                }
                Step::EnableVerifyMode(mode) => {
                    // Refuse a mismatched read/write pair before exposing any unload.
                    if index != 16
                        || !matches!(&steps[15],
                        Step::Property { object: 0, pid: 14, expected }
                            if expected.as_slice() == [mode.before()])
                    {
                        return Err(Rejection::Layout);
                    }
                    Request::Verify(
                        PropertyValueWrite::new(0, 14, 1, 1, 1, vec![mode.enabled()])
                            .map_err(|_| Rejection::Control)?,
                    )
                }
                Step::Memory { address, data } => {
                    if counts[1] != 1 {
                        return Err(Rejection::Layout);
                    }
                    let request = ClassicMemoryWrite::new(*address, data.clone())
                        .map_err(|_| Rejection::Memory)?;
                    if !path.allows_info_length(request.cemi_length().into())
                        || !path
                            .allows_info_length(request.selection().response_cemi_length().into())
                    {
                        return Err(Rejection::Path);
                    }
                    Request::Memory(request)
                }
                Step::Connect
                | Step::Descriptor(_)
                | Step::Property { .. }
                | Step::AuthorizeOnce
                | Step::Restart
                | Step::Disconnect
                | Step::Retire
                | Step::CheckPostconditions => continue,
            };
            counts[match request {
                Request::Basic(..) | Request::Additional(_) => 0,
                Request::Verify(_) => 1,
                Request::Memory(_) => 2,
            }] += 1;
            requests.push_back((
                index,
                Selection {
                    target,
                    path,
                    request,
                },
            ));
        }
        if counts != [18, 1, 20] {
            return Err(Rejection::Layout);
        }
        Ok(Self {
            requests,
            rejected: false,
        })
    }

    pub(super) fn take(&mut self, index: usize) -> Result<Selection, Rejection> {
        if let Some((step, selection)) = self.requests.pop_front()
            && step == index
        {
            return Ok(selection);
        }
        self.rejected = true;
        self.requests.clear();
        Err(Rejection::Order)
    }

    pub(super) fn exhausted(&self) -> bool {
        !self.rejected && self.requests.is_empty()
    }
}

impl Selection {
    pub(super) fn request(&self) -> &Request {
        &self.request
    }
    // A connected attempt is still inert. The caller must independently
    // check durable intent, active Verify Mode, route and session identity.
    pub(super) fn into_connected(self) -> Connected {
        match self.request {
            Request::Basic(request, _) => {
                Connected::Control(ConnectedLoadControlWrite::new(self.target, request))
            }
            Request::Additional(request) => Connected::Control(
                ConnectedLoadControlWrite::new_additional(self.target, request),
            ),
            Request::Verify(request) => {
                Connected::Verify(ConnectedPropertyWrite::new(self.target, request))
            }
            Request::Memory(request) => Connected::Memory(ConnectedQualifiedMemoryWrite::new(
                self.target,
                request,
                self.path,
            )),
        }
    }
}
