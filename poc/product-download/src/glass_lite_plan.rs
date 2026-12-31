//! Pure, offline Glass Lite plan. No connection, credential or execution capability.
mod proposal;
pub use proposal::{DownloadProposal, OperatorReview, ProposalError, ProposalScope};
mod readback;
pub use readback::{
    Readback, ReadbackComparison, ReadbackError, ReadbackLoadState, ReadbackMismatch,
    ReadbackOutcome, ReadbackSpan, ReadbackStage,
};

use crate::glass_lite_procedure::{self as procedure, CONTROLS, Control, ProcedureError};
use crate::{
    AssociationEncodingError, Error, GLASS_LITE_APPLICATION_ID, GLASS_LITE_REGISTERED_SHA256,
    GlassLiteBinding, InspectionProfile, OfflineTable, ParameterEncodingError,
    glass_lite_association, glass_lite_encoding, inspect_archive_with_profile, sha256,
};
use std::fmt::Write;
use std::sync::atomic::{AtomicBool, Ordering};

pub const FORK_REVISION: &str = "a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0";
const APPLICATION: [u8; 5] = [0, 0x83, 0, 0x90, 0x13];
const BLOCK: usize = 52;

/// Exact device property observations for this registered profile only.
/// The interface capacity is evaluated independently by the selected path.
pub const PROFILE_DEVICE_CAPACITY: [u8; 2] = [0, 55];
/// Compare the complete six bytes on each of the two Task-158 reads.
/// The distinct ten-byte XML constant is validated by the procedure parser.
pub const PROFILE_COMPARISON: [u8; 6] = [0, 0, 0, 0, 1, 0x2c];

/// Expected offline peer. Never use a serial number as proof of a physical variant.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct Target {
    pub address: u16,
    pub serial: [u8; 6],
    pub mask: u16,
    pub application: [u8; 5],
    pub secure_required: bool,
}
impl Target {
    fn validate(self) -> Result<(), PlanError> {
        if self.secure_required {
            return Err(PlanError::SecureRequired);
        }
        if self.address == 0
            || self.mask != 0x0705
            || self.application != APPLICATION
            || self.serial == [0; 6]
            || self.serial == [0xff; 6]
        {
            return Err(PlanError::Identity);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PlanError {
    Cancelled,
    Identity,
    SecureRequired,
    UnsupportedStep,
    Sequence,
    Segment,
    ReviewMismatch,
    Archive(Error),
    Parameter(ParameterEncodingError),
    Association(AssociationEncodingError),
}
impl PlanError {
    pub fn key(self) -> &'static str {
        match self {
            Self::Cancelled => "download_plan.cancelled",
            Self::Identity => "download_plan.identity_mismatch",
            Self::SecureRequired => "download_plan.secure_required",
            Self::UnsupportedStep => "download_plan.unsupported_step",
            Self::Sequence => "download_plan.invalid_sequence",
            Self::Segment => "download_plan.invalid_segment",
            Self::ReviewMismatch => "download_plan.review_mismatch",
            Self::Archive(e) => e.key(),
            Self::Parameter(e) => e.key(),
            Self::Association(e) => e.key(),
        }
    }
    pub fn english_fallback(self) -> &'static str {
        match self {
            Self::Cancelled => "Download planning was cancelled.",
            Self::Identity => "The target or product identity does not match the selected profile.",
            Self::SecureRequired => "Secure-required targets are unsupported.",
            Self::UnsupportedStep => "The procedure contains an unsupported load operation.",
            Self::Sequence => "The required load sequence or its control fields differ.",
            Self::Segment => "A required segment is absent or its layout is unsupported.",
            Self::ReviewMismatch => "The reviewed digest does not match this dry run.",
            Self::Archive(e) => e.english_fallback(),
            Self::Parameter(e) => e.english_fallback(),
            Self::Association(e) => e.english_fallback(),
        }
    }
}
impl std::fmt::Display for PlanError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.key(), self.english_fallback())
    }
}
impl std::error::Error for PlanError {}
impl From<ProcedureError> for PlanError {
    fn from(error: ProcedureError) -> Self {
        match error {
            ProcedureError::UnsupportedStep => Self::UnsupportedStep,
            ProcedureError::InvalidSequence => Self::Sequence,
            ProcedureError::InvalidSegment => Self::Segment,
            ProcedureError::InvalidIdentity => Self::Identity,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Event {
    Unload,
    Start,
    Complete,
}
pub use crate::glass_lite_procedure::Storage;

/// Fixed Device Control expectation after allocation for the selected plan.
/// This is chosen offline, never inferred from a device response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum VerifyMode {
    Running,
    Stopped,
}
impl VerifyMode {
    pub const fn before(self) -> u8 {
        match self {
            Self::Running => 0,
            Self::Stopped => 1,
        }
    }

    pub const fn enabled(self) -> u8 {
        self.before() | (1 << 2)
    }
}

/// Typed intent only. Property selections are one element at index one.
/// There is deliberately no generic command or arbitrary property writer.
#[derive(Eq, PartialEq)]
pub enum Step {
    Connect,
    Descriptor(u16),
    Property {
        object: u8,
        pid: u8,
        expected: Vec<u8>,
    },
    AuthorizeOnce,
    Load {
        object: u8,
        event: Event,
    },
    Allocate {
        object: u8,
        start: u16,
        length: u16,
        access: u8,
        storage: Storage,
    },
    EnableVerifyMode(VerifyMode),
    Memory {
        address: u16,
        data: Vec<u8>,
    },
    Task {
        object: u8,
        start: u16,
        pei: u8,
        application: [u8; 5],
    },
    Restart,
    Disconnect,
    Retire,
    CheckPostconditions,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Purpose {
    Rehearsal,
    DeviceReplacement,
}

pub struct Plan {
    target: Target,
    startup_seconds: u32,
    group: knust::protocol::GroupAddress,
    steps: Vec<Step>,
    preview: String,
    digest: String,
}

/// A digest match binds the offline comparison to immutable contents.
/// This is neither a human approval nor a capability to use hardware.
pub struct Reviewed<'a>(&'a Plan);
impl Plan {
    /// Private material including the target serial and every intended byte.
    pub fn preview(&self) -> &str {
        &self.preview
    }
    pub fn digest(&self) -> &str {
        &self.digest
    }
    pub fn review(&self, reviewed_sha256: &str) -> Result<Reviewed<'_>, PlanError> {
        if reviewed_sha256 != self.digest {
            return Err(PlanError::ReviewMismatch);
        }
        Ok(Reviewed(self))
    }
}
impl<'a> Reviewed<'a> {
    pub fn simulation_steps(&self, observed: Target) -> Result<&'a [Step], PlanError> {
        observed.validate()?;
        if self.0.target != observed {
            return Err(PlanError::Identity);
        }
        Ok(&self.0.steps)
    }
}

fn check(cancel: &AtomicBool) -> Result<(), PlanError> {
    if cancel.load(Ordering::Relaxed) {
        Err(PlanError::Cancelled)
    } else {
        Ok(())
    }
}

/// Build from the registered, initially unlinked four-fold profile and one explicit binding.
pub fn build(
    archive: &[u8],
    target: Target,
    seconds: u32,
    binding: &GlassLiteBinding,
    cancel: &AtomicBool,
) -> Result<Plan, PlanError> {
    build_selected(
        archive,
        target,
        seconds,
        binding,
        cancel,
        Selection::Mode(VerifyMode::Running),
    )
}

/// Build the separate fixed plan expecting a stopped user program after allocation.
/// Loaded starting-state requirements and the historical builder remain unchanged.
pub fn build_stopped(
    archive: &[u8],
    target: Target,
    seconds: u32,
    binding: &GlassLiteBinding,
    cancel: &AtomicBool,
) -> Result<Plan, PlanError> {
    build_selected(
        archive,
        target,
        seconds,
        binding,
        cancel,
        Selection::Mode(VerifyMode::Stopped),
    )
}

/// Select only a complete, fixed offline plan matching the supplied immutable digest.
/// Neither candidate is adapted using observations or made executable by selection.
pub fn build_pinned(
    archive: &[u8],
    target: Target,
    seconds: u32,
    binding: &GlassLiteBinding,
    cancel: &AtomicBool,
    digest: &str,
) -> Result<Plan, PlanError> {
    build_selected(
        archive,
        target,
        seconds,
        binding,
        cancel,
        Selection::Digest(digest),
    )
}

enum Selection<'a> {
    Mode(VerifyMode),
    Digest(&'a str),
}

fn build_selected(
    archive: &[u8],
    target: Target,
    seconds: u32,
    binding: &GlassLiteBinding,
    cancel: &AtomicBool,
    selection: Selection<'_>,
) -> Result<Plan, PlanError> {
    check(cancel)?;
    target.validate()?;
    let snapshot = inspect_archive_with_profile(
        archive,
        GLASS_LITE_APPLICATION_ID,
        InspectionProfile::GlassLiteV13,
        cancel,
    )
    .map_err(|e| match e {
        Error::Cancelled => PlanError::Cancelled,
        _ => PlanError::Archive(e),
    })?;
    procedure::validate(&snapshot)?;
    let parameters =
        glass_lite_encoding::compile(&snapshot, seconds, cancel).map_err(|e| match e {
            ParameterEncodingError::Cancelled => PlanError::Cancelled,
            _ => PlanError::Parameter(e),
        })?;
    let tables = glass_lite_association::compile(&snapshot, std::slice::from_ref(binding), cancel)
        .map_err(|e| match e {
            AssociationEncodingError::Cancelled => PlanError::Cancelled,
            _ => PlanError::Association(e),
        })?;
    // Compile the archive once. Digest selection compares at most two fixed
    // candidates; no device observation can choose or modify either candidate.
    let modes: &[VerifyMode] = match selection {
        Selection::Mode(VerifyMode::Running) => &[VerifyMode::Running],
        Selection::Mode(VerifyMode::Stopped) => &[VerifyMode::Stopped],
        Selection::Digest(_) => &[VerifyMode::Running, VerifyMode::Stopped],
    };
    for &mode in modes {
        check(cancel)?;
        let steps = assemble(
            target,
            [
                &tables.address_table,
                &tables.association_table,
                &tables.object_table,
            ],
            &parameters.bytes,
            mode,
        )?;
        check(cancel)?;
        let preview = render(
            target,
            seconds,
            binding.group_address.raw(),
            &steps,
            Purpose::Rehearsal,
        );
        let digest = sha256(preview.as_bytes());
        check(cancel)?;
        if matches!(selection, Selection::Digest(pin) if pin != digest) {
            continue;
        }
        return Ok(Plan {
            target,
            startup_seconds: seconds,
            group: binding.group_address,
            steps,
            preview,
            digest,
        });
    }
    Err(PlanError::ReviewMismatch)
}

fn read(object: u8, pid: u8, expected: &[u8]) -> Step {
    Step::Property {
        object,
        pid,
        expected: expected.to_vec(),
    }
}

fn append_blocks(steps: &mut Vec<Step>, base: u16, data: &[u8]) -> Result<(), PlanError> {
    for (index, bytes) in data.chunks(BLOCK).enumerate() {
        let offset = u16::try_from(index * BLOCK).map_err(|_| PlanError::Segment)?;
        steps.push(Step::Memory {
            address: base.checked_add(offset).ok_or(PlanError::Segment)?,
            data: bytes.to_vec(),
        });
    }
    Ok(())
}

fn table_blocks(
    steps: &mut Vec<Step>,
    table: &OfflineTable,
    base: u16,
    spans: &[(usize, usize)],
) -> Result<(), PlanError> {
    if table.segment_id != format!("{GLASS_LITE_APPLICATION_ID}_AS-{base:04X}")
        || table.chunks.len() != spans.len()
    {
        return Err(PlanError::Segment);
    }
    for (chunk, &(offset, size)) in table.chunks.iter().zip(spans) {
        if chunk.offset != offset || chunk.bytes.len() != size {
            return Err(PlanError::Segment);
        }
        let start = base
            .checked_add(u16::try_from(offset).map_err(|_| PlanError::Segment)?)
            .ok_or(PlanError::Segment)?;
        append_blocks(steps, start, &chunk.bytes)?;
    }
    Ok(())
}

fn assemble(
    target: Target,
    tables: [&OfflineTable; 3],
    parameters: &[u8],
    verify_mode: VerifyMode,
) -> Result<Vec<Step>, PlanError> {
    // Both PID78 observations must equal the six-byte Task-158 fixture. The XML
    // ten-byte constant is validated separately. No prefix comparison is inferred.
    let compare = || read(0, 78, &PROFILE_COMPARISON);
    let mut steps = Vec::new();
    for control in CONTROLS {
        match control {
            Control::Connect => steps.extend([
                Step::Connect,
                Step::Descriptor(target.mask),
                read(0, 56, &PROFILE_DEVICE_CAPACITY),
                Step::AuthorizeOnce,
                read(0, 11, &target.serial),
                read(0, 12, &APPLICATION[..2]),
            ]),
            Control::Compare => steps.extend([
                compare(),
                compare(),
                // Extra identity guard from Task-155, before the first unload.
                read(3, 1, &[0, 3]),
                read(3, 13, &target.application),
            ]),
            Control::State(event, object) => steps.push(Step::Load { object, event }),
            Control::Allocate(spec) => {
                let object = spec.object;
                let storage = spec.kind;
                let start = spec.start;
                steps.push(Step::Allocate {
                    object,
                    start,
                    length: spec.length,
                    access: spec.access,
                    storage,
                });
                if storage != Storage::ChecksummedEeprom {
                    continue;
                }
                match start {
                    0x4000 => {
                        steps.push(read(0, 14, &[verify_mode.before()]));
                        steps.push(Step::EnableVerifyMode(verify_mode));
                        table_blocks(&mut steps, tables[0], start, &[(0, 1), (3, 2)])?;
                    }
                    0x4201 => table_blocks(&mut steps, tables[1], start, &[(0, 3)])?,
                    0x4400 => table_blocks(&mut steps, tables[2], start, &[(0, 364)])?,
                    0x456c if parameters.len() == usize::from(spec.length) => {
                        append_blocks(&mut steps, start, parameters)?
                    }
                    _ => return Err(PlanError::Segment),
                }
            }
            Control::Task(object, start) => steps.push(Step::Task {
                object,
                start,
                pei: 0,
                application: APPLICATION,
            }),
            Control::Restart => steps.push(Step::Restart),
            Control::Disconnect => {
                steps.extend([Step::Disconnect, Step::Retire, Step::CheckPostconditions])
            }
        }
    }
    Ok(steps)
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

// Versioned, locale-independent review records. Never format credentials or
// use derived Debug text for the digest.
fn render(target: Target, seconds: u32, group: u16, steps: &[Step], purpose: Purpose) -> String {
    let header = match purpose {
        Purpose::Rehearsal => "glass_lite_plan.v1 offline_only",
        Purpose::DeviceReplacement => "glass_lite_plan.v2 physical_device",
    };
    let mut out = format!(
        "{header} fork={FORK_REVISION}\narchive={GLASS_LITE_REGISTERED_SHA256} application={GLASS_LITE_APPLICATION_ID} target={:04x} serial={}\nstartup_s={seconds} object=0 ref=O-0_R-51 group={group:04x} dpt=1.001 secure=false\npath=complete_required cemi_min=55 retry=never after_dispatch=stop_quarantine_no_rollback\n",
        target.address,
        hex(&target.serial)
    );
    for (i, step) in steps.iter().enumerate() {
        let line = match step {
            Step::Connect => "connect".into(),
            Step::Descriptor(mask) => format!("descriptor 0 mask={mask:04x}"),
            Step::Property {
                object,
                pid,
                expected,
            } => format!(
                "read object={object} pid={pid} index=1 count=1 expect={}",
                hex(expected)
            ),
            Step::AuthorizeOnce => match purpose {
                Purpose::Rehearsal => "authorize_once external_input simulator_level=0",
                Purpose::DeviceReplacement => "authorize_once external_input required_level=0",
            }
            .into(),
            Step::Load { object, event } => {
                let (name, state) = match event {
                    Event::Unload => ("unload", "unloaded"),
                    Event::Start => ("start", "loading"),
                    Event::Complete => ("complete", "loaded"),
                };
                format!("pid5 object={object} {name} expect={state}")
            }
            Step::Allocate {
                object,
                start,
                length,
                access,
                storage,
            } => {
                let kind = match storage {
                    Storage::Ram => "ram_data flags=00",
                    Storage::Stack => "ram_stack flags=00",
                    Storage::ChecksummedEeprom => "eeprom_data flags=80",
                };
                format!(
                    "pid5 object={object} allocate={kind} start={start:04x} length={length} access={access:02x} expect=loading"
                )
            }
            Step::EnableVerifyMode(mode) => {
                let enabled = mode.enabled();
                format!(
                    "write object=0 pid=14 index=1 count=1 data={enabled:02x} expect={enabled:02x}"
                )
            }
            Step::Memory { address, data } => format!(
                "memory_write start={address:04x} length={} data={} verify=exact",
                data.len(),
                hex(data)
            ),
            Step::Task {
                object,
                start,
                pei,
                application,
            } => format!(
                "pid5 object={object} task={start:04x} pei={pei:02x} application={} expect=loading",
                hex(application)
            ),
            Step::Restart => "basic_restart expect=transport_ack".into(),
            Step::Disconnect => "disconnect".into(),
            Step::Retire => "retire min_seconds=6".into(),
            Step::CheckPostconditions => {
                "requires_independent_check identity loaded=1,2,3 startup_s group_transmit".into()
            }
        };
        let _ = writeln!(out, "{i:02} {line}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::OfflineTableChunk;

    fn table(base: u16, spans: &[(usize, usize)]) -> OfflineTable {
        OfflineTable {
            segment_id: format!("{GLASS_LITE_APPLICATION_ID}_AS-{base:04X}"),
            chunks: spans
                .iter()
                .map(|&(offset, size)| OfflineTableChunk {
                    offset,
                    bytes: vec![0xa5; size],
                })
                .collect(),
        }
    }

    #[test]
    fn purpose_renderer_preserves_every_step_and_the_historical_offline_header() {
        let target = Target {
            address: 0x1101,
            serial: [0, 0x83, 1, 2, 3, 4],
            mask: 0x0705,
            application: APPLICATION,
            secure_required: false,
        };
        let address = table(0x4000, &[(0, 1), (3, 2)]);
        let links = table(0x4201, &[(0, 3)]);
        let objects = table(0x4400, &[(0, 364)]);
        let steps = assemble(
            target,
            [&address, &links, &objects],
            &[0x5a; 498],
            VerifyMode::Running,
        )
        .unwrap();
        let offline = render(target, 3, 0x0a03, &steps, Purpose::Rehearsal);
        let device = render(target, 3, 0x0a03, &steps, Purpose::DeviceReplacement);
        let offline_lines = offline.lines().collect::<Vec<_>>();
        let device_lines = device.lines().collect::<Vec<_>>();
        assert_eq!(offline_lines.len(), 58);
        assert_eq!(offline_lines.len(), device_lines.len());
        assert_eq!(
            offline_lines[0],
            format!("glass_lite_plan.v1 offline_only fork={FORK_REVISION}")
        );
        assert_eq!(
            device_lines[0],
            format!("glass_lite_plan.v2 physical_device fork={FORK_REVISION}")
        );
        assert_eq!(
            offline_lines[7],
            "03 authorize_once external_input simulator_level=0"
        );
        assert_eq!(
            device_lines[7],
            "03 authorize_once external_input required_level=0"
        );
        for (index, (before, after)) in offline_lines.iter().zip(&device_lines).enumerate() {
            if index != 0 && index != 7 {
                assert_eq!(before, after);
            }
        }
        assert_eq!(
            device_lines[1],
            format!(
                "archive={GLASS_LITE_REGISTERED_SHA256} application={GLASS_LITE_APPLICATION_ID} target=1101 serial=008301020304"
            )
        );
        assert_eq!(
            device_lines[2],
            "startup_s=3 object=0 ref=O-0_R-51 group=0a03 dpt=1.001 secure=false"
        );
        assert_eq!(
            device_lines[3],
            "path=complete_required cemi_min=55 retry=never after_dispatch=stop_quarantine_no_rollback"
        );
        for (index, step) in steps.iter().enumerate() {
            if let Step::Memory { address, data } = step {
                assert_eq!(
                    device_lines[index + 4],
                    format!(
                        "{index:02} memory_write start={address:04x} length={} data={} verify=exact",
                        data.len(),
                        hex(data)
                    )
                );
            }
        }
        assert_eq!(
            &device_lines[54..],
            &[
                "50 basic_restart expect=transport_ack",
                "51 disconnect",
                "52 retire min_seconds=6",
                "53 requires_independent_check identity loaded=1,2,3 startup_s group_transmit"
            ]
        );
        assert!(!device.contains("offline_only") && !device.contains("simulator_level"));
        assert!(offline.ends_with('\n') && device.ends_with('\n'));
    }

    #[test]
    fn synthetic_device_proposal_rechecks_purpose_and_preserves_legacy_record_bytes() {
        let target = Target {
            address: 0x1101,
            serial: [0, 0x83, 1, 2, 3, 4],
            mask: 0x0705,
            application: APPLICATION,
            secure_required: false,
        };
        let address = table(0x4000, &[(0, 1), (3, 2)]);
        let links = table(0x4201, &[(0, 3)]);
        let objects = table(0x4400, &[(0, 364)]);
        let steps = assemble(
            target,
            [&address, &links, &objects],
            &[0x5a; 498],
            VerifyMode::Running,
        )
        .unwrap();
        let preview = render(target, 3, 0x0a03, &steps, Purpose::Rehearsal);
        let plan = Plan {
            target,
            startup_seconds: 3,
            group: knust::protocol::GroupAddress::try_new(1, 2, 3).unwrap(),
            digest: sha256(preview.as_bytes()),
            preview,
            steps,
        };
        let reviewed = plan.review(plan.digest()).unwrap();
        let data: [Vec<u8>; 5] = [
            vec![0; 1],
            vec![0; 2],
            vec![0; 3],
            vec![0; 364],
            vec![0; 498],
        ];
        let spans: [ReadbackSpan<'_>; 5] = std::array::from_fn(|index| ReadbackSpan {
            address: [0x4000, 0x4003, 0x4201, 0x4400, 0x456c][index],
            data: &data[index],
        });
        let before = Readback {
            target,
            load_states: [ReadbackLoadState::Loaded; 3],
            spans: &spans,
        };
        let scope = ProposalScope {
            operation_id: [1; 16],
            gateway: "192.168.2.10:3671".parse().unwrap(),
            direct_line_confirmed: true,
            installed_firmware: "test-1.0",
            firmware_record_sha256: [5; 32],
            effects_record_sha256: [2; 32],
            recovery_record_sha256: [3; 32],
            expires_at_utc_seconds: 200,
        };
        let comparison = reviewed
            .compare_readback(ReadbackStage::Before, &before)
            .unwrap();
        let legacy = reviewed.propose_replacement(scope, &before, 100).unwrap();
        // Historical v1 layout is an independent byte-level test oracle.
        let expected = format!(
            "glass_lite_replacement.v1 proposal_only id={} expires_utc_seconds=200\n\
             gateway=192.168.2.10:3671 path=knxnetip_udp_direct target=1.1.1 profile=BE-GTL4Tx.01\n\
             installed_firmware=test-1.0 firmware_record_sha256={}\n\
             purpose=temporary_toggle replace_all_links=true transmit_object=0 group=1/2/3 feedback=false\n\
             recover=operator_ets_only automatic_retry=false automatic_rollback=false\n\
             effects_sha256={} recovery_sha256={}\n\
             before=loaded,loaded,loaded before_image_sha256={} planned_image_sha256={}\n\
             plan_sha256={}\n{}",
            "01".repeat(16),
            "05".repeat(32),
            "02".repeat(32),
            "03".repeat(32),
            comparison.observed_image_sha256,
            comparison.planned_image_sha256,
            plan.digest(),
            plan.preview()
        );
        assert_eq!(legacy.private_record().as_bytes(), expected.as_bytes());
        let device = reviewed
            .propose_device_replacement(scope, &before, 100)
            .unwrap();
        assert_ne!(device.digest(), legacy.digest());
        assert_eq!(device.digest(), sha256(device.private_record().as_bytes()));
        assert!(device.is_device_replacement() && !legacy.is_device_replacement());
        assert!(std::ptr::eq(
            device.device_steps(&reviewed, scope, &before, 199).unwrap(),
            reviewed.simulation_steps(target).unwrap()
        ));
        assert!(matches!(
            legacy.device_steps(&reviewed, scope, &before, 101),
            Err(ProposalError::Scope)
        ));
        assert!(matches!(
            device.device_steps(&reviewed, scope, &before, 200),
            Err(ProposalError::Expired)
        ));
        assert!(matches!(
            device.device_steps(
                &reviewed,
                ProposalScope {
                    effects_record_sha256: [4; 32],
                    ..scope
                },
                &before,
                101
            ),
            Err(ProposalError::Changed)
        ));
        assert!(matches!(
            device.recheck(
                &reviewed,
                ProposalScope {
                    gateway: "127.0.0.1:3671".parse().unwrap(),
                    ..scope
                },
                &before,
                101
            ),
            Err(ProposalError::Scope)
        ));
        assert!(device.private_record().contains("approval_required=true access_established=false authorization=external_once required_level=0 recovery=operator_ets_only\n"));
    }

    #[test]
    fn synthetic_plan_retains_sparse_ranges_and_rejects_missing_or_shifted_data() {
        let target = Target {
            address: 0x1234,
            serial: [0, 0x83, 1, 2, 3, 4],
            mask: 0x0705,
            application: APPLICATION,
            secure_required: false,
        };
        let mut address = table(0x4000, &[(0, 1), (3, 2)]);
        let links = table(0x4201, &[(0, 3)]);
        let objects = table(0x4400, &[(0, 364)]);
        let params = [0x5a; 498];
        let make = |address: &OfflineTable, params: &[u8]| {
            assemble(
                target,
                [address, &links, &objects],
                params,
                VerifyMode::Running,
            )
        };
        let steps = make(&address, &params).unwrap();
        assert_eq!(steps.len(), 54);
        let writes: Vec<_> = steps
            .iter()
            .filter_map(|s| match s {
                Step::Memory { address, data } => Some((*address, data.len())),
                _ => None,
            })
            .collect();
        assert_eq!(writes.len(), 20);
        assert_eq!(writes[..3], [(0x4000, 1), (0x4003, 2), (0x4201, 3)]);
        assert_eq!(writes[3], (0x4400, 52));
        assert_eq!(writes[10], (0x456c, 52));
        assert_eq!(writes[19], (0x4740, 30));
        assert!(matches!(
            make(&address, &params[..497]),
            Err(PlanError::Segment)
        ));
        address.chunks[1].offset = 1;
        assert!(matches!(make(&address, &params), Err(PlanError::Segment)));
        address.chunks.pop();
        assert!(matches!(make(&address, &params), Err(PlanError::Segment)));
    }
}
