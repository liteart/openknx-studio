//! Exact qualification of the Task-158 D12F procedure, not a load interpreter.
//! Constants come from the pinned project/11 application and its reviewed
//! Task-158 evidence. They describe product data, never KNX wire encodings.

use crate::glass_lite_plan::Event;
use crate::{
    GLASS_LITE_APPLICATION_ID, GLASS_LITE_APPLICATION_MEMBER, GLASS_LITE_NAMESPACE,
    GLASS_LITE_REGISTERED_SHA256, LoadStep, Snapshot, sha256,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProcedureError {
    UnsupportedStep,
    InvalidSequence,
    InvalidSegment,
    InvalidIdentity,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Storage {
    Ram,
    Stack,
    ChecksummedEeprom,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Allocation {
    pub(crate) object: u8,
    pub(crate) start: u16,
    pub(crate) length: u16,
    pub(crate) access: u8,
    pub(crate) kind: Storage,
}

/// The six XML allocations in procedure order. EEPROM checksum flags remain
/// enabled in the qualified declaration; this does not authorize execution.
pub(crate) const ALLOCATIONS: [Allocation; 6] = [
    Allocation {
        object: 1,
        start: 0x4000,
        length: 513,
        access: 255,
        kind: Storage::ChecksummedEeprom,
    },
    Allocation {
        object: 2,
        start: 0x4201,
        length: 511,
        access: 255,
        kind: Storage::ChecksummedEeprom,
    },
    Allocation {
        object: 3,
        start: 0x0700,
        length: 316,
        access: 0,
        kind: Storage::Ram,
    },
    Allocation {
        object: 3,
        start: 0x083c,
        length: 1,
        access: 0,
        kind: Storage::Stack,
    },
    Allocation {
        object: 3,
        start: 0x4400,
        length: 364,
        access: 255,
        kind: Storage::ChecksummedEeprom,
    },
    Allocation {
        object: 3,
        start: 0x456c,
        length: 498,
        access: 255,
        kind: Storage::ChecksummedEeprom,
    },
];

const APPLICATION_SHA256: &str = "8b4142ac7d695e0d8536525a23781ecd45ddb52650d88d90627f2782eeb272a8";
const PID78_COMPARISON: &str = "00000000012C00000000";

#[derive(Clone, Copy)]
pub(crate) enum Control {
    Connect,
    Restart,
    Disconnect,
    Compare,
    State(Event, u8),
    Allocate(Allocation),
    Task(u8, u16),
}

pub(crate) const CONTROLS: [Control; 22] = [
    Control::Connect,
    Control::Compare,
    Control::State(Event::Unload, 1),
    Control::State(Event::Unload, 2),
    Control::State(Event::Unload, 3),
    Control::State(Event::Start, 1),
    Control::Allocate(ALLOCATIONS[0]),
    Control::Task(1, 0x4000),
    Control::State(Event::Complete, 1),
    Control::State(Event::Start, 2),
    Control::Allocate(ALLOCATIONS[1]),
    Control::Task(2, 0x4201),
    Control::State(Event::Complete, 2),
    Control::State(Event::Start, 3),
    Control::Allocate(ALLOCATIONS[2]),
    Control::Allocate(ALLOCATIONS[3]),
    Control::Allocate(ALLOCATIONS[4]),
    Control::Allocate(ALLOCATIONS[5]),
    Control::Task(3, 0x4400),
    Control::State(Event::Complete, 3),
    Control::Restart,
    Control::Disconnect,
];

impl Control {
    fn name(self) -> &'static str {
        match self {
            Self::Connect => "LdCtrlConnect",
            Self::Restart => "LdCtrlRestart",
            Self::Disconnect => "LdCtrlDisconnect",
            Self::State(Event::Start, _) => "LdCtrlLoad",
            Self::State(Event::Complete, _) => "LdCtrlLoadCompleted",
            Self::State(Event::Unload, _) => "LdCtrlUnload",
            Self::Compare => "LdCtrlCompareProp",
            Self::Allocate(_) => "LdCtrlAbsSegment",
            Self::Task(_, _) => "LdCtrlTaskSegment",
        }
    }

    fn attributes(self) -> BTreeMap<String, String> {
        let mut attributes = BTreeMap::new();
        let mut insert = |key: &str, value: String| {
            attributes.insert(key.into(), value);
        };
        match self {
            Self::Connect | Self::Restart | Self::Disconnect => {}
            Self::Compare => {
                insert("ObjIdx", "0".into());
                insert("PropId", "78".into());
                insert("InlineData", PID78_COMPARISON.into());
            }
            Self::State(_, object) => insert("LsmIdx", object.to_string()),
            Self::Task(object, address) => {
                insert("LsmIdx", object.to_string());
                insert("Address", address.to_string());
            }
            Self::Allocate(allocation) => {
                let eeprom = allocation.kind == Storage::ChecksummedEeprom;
                insert("LsmIdx", allocation.object.to_string());
                insert("Address", allocation.start.to_string());
                insert("Size", allocation.length.to_string());
                insert("Access", allocation.access.to_string());
                insert(
                    "SegType",
                    if allocation.kind == Storage::Stack {
                        "1"
                    } else {
                        "0"
                    }
                    .into(),
                );
                insert("MemType", if eeprom { "3" } else { "2" }.into());
                insert("SegFlags", if eeprom { "128" } else { "0" }.into());
            }
        }
        attributes
    }
}

fn validate_steps(steps: &[LoadStep]) -> Result<(), ProcedureError> {
    // Inspect at most the expected sequence plus one extra control, including
    // unknown controls in short or one-step-long malformed procedures.
    if steps
        .iter()
        .take(CONTROLS.len() + 1)
        .any(|step| !CONTROLS.iter().any(|control| control.name() == step.name))
    {
        return Err(ProcedureError::UnsupportedStep);
    }
    if steps.len() != CONTROLS.len() {
        return Err(ProcedureError::InvalidSequence);
    }
    for (step, expected) in steps.iter().zip(CONTROLS) {
        if step.name != expected.name() || step.attributes != expected.attributes() {
            return Err(ProcedureError::InvalidSequence);
        }
    }
    Ok(())
}

fn validate_segments(segments: &[crate::Segment]) -> Result<(), ProcedureError> {
    use ProcedureError::InvalidSegment;
    if segments.len() != ALLOCATIONS.len() {
        return Err(InvalidSegment);
    }
    for allocation in ALLOCATIONS {
        let id = format!("{GLASS_LITE_APPLICATION_ID}_AS-{:04X}", allocation.start);
        let mut matching = segments
            .iter()
            .filter(|segment| segment.declaration.id == id);
        let segment = matching.next().ok_or(InvalidSegment)?;
        if matching.next().is_some() {
            return Err(InvalidSegment);
        }
        validate_segment(segment, allocation)?;
    }
    Ok(())
}

fn validate_segment(
    segment: &crate::Segment,
    allocation: Allocation,
) -> Result<(), ProcedureError> {
    use ProcedureError::InvalidSegment;
    let id = format!("{GLASS_LITE_APPLICATION_ID}_AS-{:04X}", allocation.start);
    if segment.declaration.id != id
        || segment.address != u32::from(allocation.start)
        || segment.declared_size != u32::from(allocation.length)
        || segment.declaration.module_scope.is_some()
    {
        return Err(InvalidSegment);
    }
    let mut attributes: BTreeMap<String, String> = [
        ("Id".into(), id),
        ("Address".into(), allocation.start.to_string()),
        ("Size".into(), allocation.length.to_string()),
    ]
    .into();
    match allocation.kind {
        Storage::Ram | Storage::Stack => {
            attributes.insert("MemoryType".into(), "RAM".into());
            if segment.data.is_some() {
                return Err(InvalidSegment);
            }
        }
        Storage::ChecksummedEeprom => {
            if allocation.start == 0x456c {
                attributes.insert("MemoryType".into(), "EEPROM".into());
            }
            let expected = match allocation.start {
                0x4000 => "a0156c509d52a36447a597c1ea05c481cc73e8ac5fd8a534cf92e204c7dec3df",
                0x4201 => "91c016343ed9ee07c1ec8002640a0df42047c7129a8356ac8f44c770b72888a9",
                0x4400 => "6bda85f9af535c7c387936a45b3014d3f6af1cfefe750a42885562b94cd46592",
                0x456c => "3f582b662f226574b85d284ac6d629386468bcdc94e7b03bf90787864bde84be",
                _ => return Err(InvalidSegment),
            };
            let data = segment.data.as_ref().ok_or(InvalidSegment)?;
            if data.bytes.len() != usize::from(allocation.length)
                || data.sha256 != expected
                || sha256(&data.bytes) != expected
            {
                return Err(InvalidSegment);
            }
        }
    }
    if segment.declaration.attributes != attributes {
        return Err(InvalidSegment);
    }
    if allocation.start == 0x4000 {
        let mask = segment.mask.as_ref().ok_or(InvalidSegment)?;
        if mask.bytes.len() != usize::from(allocation.length)
            || mask
                .bytes
                .iter()
                .enumerate()
                .any(|(index, &byte)| byte != if matches!(index, 1 | 2) { 0 } else { 255 })
            || mask.sha256 != sha256(&mask.bytes)
        {
            return Err(InvalidSegment);
        }
    } else if segment.mask.is_some() {
        return Err(InvalidSegment);
    }
    Ok(())
}

/// Qualify the immutable inspected manufacturer snapshot only. This neither
/// compiles mutations nor grants execution eligibility. PEI 0 is pinned by the
/// exact source application hash; it is not inferred from a target response.
pub(crate) fn validate(snapshot: &Snapshot) -> Result<(), ProcedureError> {
    use ProcedureError::InvalidIdentity;
    if snapshot.ir_version != 3
        || snapshot.archive_sha256 != GLASS_LITE_REGISTERED_SHA256
        || snapshot.namespace != GLASS_LITE_NAMESPACE
        || snapshot.application_id != GLASS_LITE_APPLICATION_ID
        || snapshot.application_number != 144
        || snapshot.application_version != 19
        || snapshot.mask_version != "MV-0705"
        || snapshot.load_procedure_style != "ProductProcedure"
        || snapshot.catalog_id != "M-0083_H-142-1_HP-0090-13-D12F_CI-BE.2DGTL4Tx.2E01-1"
        || snapshot.product_id != "M-0083_H-142-1_P-BE.2DGTL4Tx.2E01"
        || snapshot.hardware_program_id != "M-0083_H-142-1_HP-0090-13-D12F"
        || snapshot.sources.len() > 16
    {
        return Err(InvalidIdentity);
    }
    let mut sources = snapshot
        .sources
        .iter()
        .filter(|s| s.name == GLASS_LITE_APPLICATION_MEMBER);
    let application = sources.next().ok_or(InvalidIdentity)?;
    if sources.next().is_some()
        || application.bytes.len() > 4 * 1024 * 1024
        || application.sha256 != APPLICATION_SHA256
        || sha256(&application.bytes) != APPLICATION_SHA256
    {
        return Err(InvalidIdentity);
    }
    validate_steps(&snapshot.load_steps)?;
    validate_segments(&snapshot.segments)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps() -> Vec<LoadStep> {
        CONTROLS
            .into_iter()
            .map(|control| LoadStep {
                name: control.name().into(),
                attributes: control.attributes(),
                source_range: 0..0,
            })
            .collect()
    }

    #[test]
    fn exact_controls_accept_and_missing_extra_reordered_controls_reject() {
        assert_eq!(validate_steps(&steps()), Ok(()));
        for index in 0..22 {
            let mut missing = steps();
            missing.remove(index);
            assert_eq!(
                validate_steps(&missing),
                Err(ProcedureError::InvalidSequence)
            );
            let mut extra = steps();
            extra.insert(index, extra[index].clone());
            assert_eq!(validate_steps(&extra), Err(ProcedureError::InvalidSequence));
        }
        for index in 0..21 {
            let mut reordered = steps();
            reordered.swap(index, index + 1);
            assert_eq!(
                validate_steps(&reordered),
                Err(ProcedureError::InvalidSequence)
            );
        }
    }

    #[test]
    fn unknown_steps_and_every_changed_or_extra_attribute_reject() {
        let mut unknown = steps();
        unknown[14].name = "LdCtrlUnqualified".into();
        assert_eq!(
            validate_steps(&unknown),
            Err(ProcedureError::UnsupportedStep)
        );
        let extra = unknown[14].clone();
        let mut appended = steps();
        appended.push(extra.clone());
        assert_eq!(
            validate_steps(&appended),
            Err(ProcedureError::UnsupportedStep)
        );
        assert_eq!(
            validate_steps(&[extra]),
            Err(ProcedureError::UnsupportedStep)
        );
        for (index, step) in steps().iter().enumerate() {
            for key in step.attributes.keys() {
                let mut modified = steps();
                modified[index]
                    .attributes
                    .insert(key.clone(), "unqualified".into());
                assert_eq!(
                    validate_steps(&modified),
                    Err(ProcedureError::InvalidSequence)
                );
                modified[index].attributes.remove(key);
                assert_eq!(
                    validate_steps(&modified),
                    Err(ProcedureError::InvalidSequence)
                );
            }
            let mut extra = steps();
            extra[index].attributes.insert("Unknown".into(), "1".into());
            assert_eq!(validate_steps(&extra), Err(ProcedureError::InvalidSequence));
        }
    }

    #[test]
    fn bad_segments_reject_without_a_private_fixture() {
        use crate::{Declaration, EmbeddedResource, Segment};
        let segment = Segment {
            declaration: Declaration {
                id: format!("{GLASS_LITE_APPLICATION_ID}_AS-0700"),
                module_scope: None,
                attributes: [
                    ("Id", format!("{GLASS_LITE_APPLICATION_ID}_AS-0700")),
                    ("MemoryType", "RAM".into()),
                    ("Address", "1792".into()),
                    ("Size", "316".into()),
                ]
                .map(|(k, v)| (k.into(), v))
                .into(),
                source_range: 0..0,
            },
            address: 1792,
            declared_size: 316,
            data: None,
            mask: None,
        };
        assert_eq!(validate_segments(&[]), Err(ProcedureError::InvalidSegment));
        assert_eq!(validate_segment(&segment, ALLOCATIONS[2]), Ok(()));
        for field in [
            "id",
            "address",
            "size",
            "scope",
            "attributes",
            "data",
            "mask",
        ] {
            let mut modified = segment.clone();
            match field {
                "id" => modified.declaration.id.push('x'),
                "address" => modified.address += 1,
                "size" => modified.declared_size += 1,
                "scope" => modified.declaration.module_scope = Some("unknown".into()),
                "attributes" => {
                    modified
                        .declaration
                        .attributes
                        .insert("Unknown".into(), "1".into());
                }
                "data" | "mask" => {
                    let resource = Some(EmbeddedResource {
                        sha256: sha256(&[0]),
                        bytes: vec![0].into(),
                        source_range: 0..0,
                    });
                    if field == "data" {
                        modified.data = resource;
                    } else {
                        modified.mask = resource;
                    }
                }
                _ => unreachable!("fixed test cases"),
            }
            assert_eq!(
                validate_segment(&modified, ALLOCATIONS[2]),
                Err(ProcedureError::InvalidSegment)
            );
        }
        let mut segments = vec![segment; 6];
        assert_eq!(
            validate_segments(&segments),
            Err(ProcedureError::InvalidSegment)
        );
        segments[0].data = Some(EmbeddedResource {
            sha256: sha256(&[0]),
            bytes: vec![0].into(),
            source_range: 0..0,
        });
        assert_eq!(
            validate_segments(&segments),
            Err(ProcedureError::InvalidSegment)
        );
    }

    #[test]
    #[ignore = "requires private registered archive via KNXPROD_GLASS_LITE_FIXTURE"]
    fn registered_procedure_identity_sequence_and_segment_guards() {
        let archive = std::fs::read(
            std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE")
                .expect("explicit private fixture path required"),
        )
        .unwrap();
        let original = crate::inspect_archive_with_profile(
            &archive,
            GLASS_LITE_APPLICATION_ID,
            crate::InspectionProfile::GlassLiteV13,
            &std::sync::atomic::AtomicBool::new(false),
        )
        .unwrap();
        assert_eq!(validate(&original), Ok(()));
        let mut modified = original.clone();
        modified.mask_version = "MV-5705".into();
        assert_eq!(validate(&modified), Err(ProcedureError::InvalidIdentity));
        let mut modified = original.clone();
        modified.load_steps[1]
            .attributes
            .insert("InlineData".into(), "00000000012C".into());
        assert_eq!(validate(&modified), Err(ProcedureError::InvalidSequence));
        for index in 0..6 {
            let mut modified = original.clone();
            modified.segments.remove(index);
            assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
            let mut modified = original.clone();
            modified.segments[index].declared_size += 1;
            assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
            let mut modified = original.clone();
            modified.segments[index].address += 1;
            assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
            let mut modified = original.clone();
            modified.segments[index].declaration.id.push('x');
            assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
        }
        for index in [4, 5] {
            let mut modified = original.clone();
            modified.segments[index].data = original.segments[0].data.clone();
            assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
        }
        let mut modified = original.clone();
        modified.segments[0].mask = None;
        assert_eq!(validate(&modified), Err(ProcedureError::InvalidSegment));
        let mut modified = original;
        modified
            .sources
            .iter_mut()
            .find(|source| source.name == GLASS_LITE_APPLICATION_MEMBER)
            .unwrap()
            .sha256 = "unqualified".into();
        assert_eq!(validate(&modified), Err(ProcedureError::InvalidIdentity));
    }
}
