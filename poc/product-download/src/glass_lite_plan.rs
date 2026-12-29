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
    EnableVerifyMode,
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

pub struct Plan {
    target: Target,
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
    let steps = assemble(
        target,
        [
            &tables.address_table,
            &tables.association_table,
            &tables.object_table,
        ],
        &parameters.bytes,
    )?;
    check(cancel)?;
    let preview = render(target, seconds, binding.group_address.raw(), &steps);
    let digest = sha256(preview.as_bytes());
    check(cancel)?;
    Ok(Plan {
        target,
        group: binding.group_address,
        steps,
        preview,
        digest,
    })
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
) -> Result<Vec<Step>, PlanError> {
    // Both PID78 observations must equal the six-byte Task-158 fixture. The XML
    // ten-byte constant is validated separately. No prefix comparison is inferred.
    let compare = || read(0, 78, &[0, 0, 0, 0, 1, 0x2c]);
    let mut steps = Vec::new();
    for control in CONTROLS {
        match control {
            Control::Connect => steps.extend([
                Step::Connect,
                Step::Descriptor(target.mask),
                read(0, 56, &[0, 55]),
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
                        steps.push(read(0, 14, &[0]));
                        steps.push(Step::EnableVerifyMode);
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
fn render(target: Target, seconds: u32, group: u16, steps: &[Step]) -> String {
    let mut out = format!(
        "glass_lite_plan.v1 offline_only fork={FORK_REVISION}\narchive={GLASS_LITE_REGISTERED_SHA256} application={GLASS_LITE_APPLICATION_ID} target={:04x} serial={}\nstartup_s={seconds} object=0 ref=O-0_R-51 group={group:04x} dpt=1.001 secure=false\npath=complete_required cemi_min=55 retry=never after_dispatch=stop_quarantine_no_rollback\n",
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
            Step::AuthorizeOnce => "authorize_once external_input simulator_level=0".into(),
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
            Step::EnableVerifyMode => {
                "write object=0 pid=14 index=1 count=1 data=04 expect=04".into()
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
            assemble(target, [address, &links, &objects], params)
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
