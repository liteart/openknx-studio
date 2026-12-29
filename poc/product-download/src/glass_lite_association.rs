//! Fixed, sparse Glass Lite association projection. No allocator or transport.
use crate::{
    Error, GLASS_LITE_APPLICATION_ID, InspectionProfile, Snapshot, TableKind, checkpoint,
    inspect_archive_with_profile, sha256,
};
use knust::protocol::{GroupAddress, dpt::DptType};
use std::sync::atomic::AtomicBool;

const SELECTED_REF: &str = "M-0083_A-0090-13-D12F_O-0_R-51";
const COMMUNICATION: u8 = 0x04;
const FIRST_GROUP: u8 = 1;
const UNLINKED_SHA256: &str = "ac08fff0d8bbc00c667ae982ad852728dd71d9be54c46a39acbb68cec5f6a920";
const LINKED_SHA256: &str = "0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81";
const TOGGLE_CONFIG: u8 = 0x43;
const STATUS_OR_DAY_NIGHT_CONFIG: u8 = 0xd3;
const PRESENCE_CONFIG: u8 = 0xc3;
const TEMPERATURE_CONFIG: u8 = 0x4b;

// Task-158 neutral four-fold profile. Each row records the object number,
// reference suffix and observed unlinked configuration. See POC-C-ASSOCIATION.md.
const ACTIVE: [(u32, u32, u8); 11] = [
    (0, 51, TOGGLE_CONFIG),
    (1, 52, STATUS_OR_DAY_NIGHT_CONFIG),
    (10, 227, TOGGLE_CONFIG),
    (11, 228, STATUS_OR_DAY_NIGHT_CONFIG),
    (20, 515, TOGGLE_CONFIG),
    (21, 516, STATUS_OR_DAY_NIGHT_CONFIG),
    (30, 707, TOGGLE_CONFIG),
    (31, 708, STATUS_OR_DAY_NIGHT_CONFIG),
    (71, 32, STATUS_OR_DAY_NIGHT_CONFIG),
    (72, 1, PRESENCE_CONFIG),
    (73, 1160, TEMPERATURE_CONFIG),
];

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GlassLiteBinding {
    pub object_ref_id: String,
    pub object_number: u32,
    pub group_address: GroupAddress,
    pub dpt: DptType,
    pub secure_required: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfflineTableChunk {
    /// Segment-relative offset, never a device address.
    pub offset: usize,
    pub bytes: Vec<u8>,
}

/// Only listed spans are known output. Gaps must never be zero-filled.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfflineTable {
    pub segment_id: String,
    pub chunks: Vec<OfflineTableChunk>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AssociationSummary {
    pub binding: Option<GlassLiteBinding>,
}
impl AssociationSummary {
    pub fn key(&self) -> &'static str {
        if self.binding.is_some() {
            "association_encoding.summary_bound"
        } else {
            "association_encoding.summary_unbound"
        }
    }
    pub fn english_fallback(&self) -> String {
        match &self.binding {
            None => "No group binding. No transmit association.".into(),
            Some(binding) => format!(
                "Object {} ({}) is bound to {} using DPT {}. Transmit is enabled through the first association.",
                binding.object_number,
                binding.object_ref_id,
                binding.group_address,
                binding.dpt.number_str(),
            ),
        }
    }
}

/// Offline table contents only; no load controls or device execution authority.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OfflineAssociationTables {
    pub address_table: OfflineTable,
    pub association_table: OfflineTable,
    pub object_table: OfflineTable,
    pub summary: AssociationSummary,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AssociationEncodingError {
    Cancelled,
    Limit,
    UnsupportedReference,
    LayoutEvidenceMissing,
    Capacity,
    DuplicateBinding,
    MultipleBindingsUnsupported,
    UnsupportedObject,
    InvalidGroupAddress,
    UnsupportedDpt,
    SecureRequired,
}
impl AssociationEncodingError {
    pub fn key(self) -> &'static str {
        match self {
            Self::Cancelled => "association_encoding.cancelled",
            Self::Limit => "association_encoding.limit",
            Self::UnsupportedReference => "association_encoding.reference_unsupported",
            Self::LayoutEvidenceMissing => "association_encoding.layout_evidence_missing",
            Self::Capacity => "association_encoding.capacity",
            Self::DuplicateBinding => "association_encoding.binding_duplicate",
            Self::MultipleBindingsUnsupported => {
                "association_encoding.multiple_bindings_unsupported"
            }
            Self::UnsupportedObject => "association_encoding.object_unsupported",
            Self::InvalidGroupAddress => "association_encoding.group_address_invalid",
            Self::UnsupportedDpt => "association_encoding.dpt_unsupported",
            Self::SecureRequired => "association_encoding.secure_required",
        }
    }
    pub fn english_fallback(self) -> &'static str {
        match self {
            Self::Cancelled => "Association compilation was cancelled.",
            Self::Limit => "Association compilation exceeds a fixed inspection limit.",
            Self::UnsupportedReference => "The product archive is unsupported.",
            Self::LayoutEvidenceMissing => {
                "The reviewed table layout evidence is missing or unsupported."
            }
            Self::Capacity => "The table count exceeds its declared capacity or segment size.",
            Self::DuplicateBinding => "The group binding is duplicated.",
            Self::MultipleBindingsUnsupported => "Only zero or one group binding is qualified.",
            Self::UnsupportedObject => {
                "Only the selected active object 0 reference is qualified for binding."
            }
            Self::InvalidGroupAddress => {
                "The group address must be non-broadcast and within the validated range."
            }
            Self::UnsupportedDpt => "Only DPT 1.001 Switch is qualified for this binding.",
            Self::SecureRequired => "Secure-required bindings are unsupported.",
        }
    }
}
impl std::fmt::Display for AssociationEncodingError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.key(), self.english_fallback())
    }
}
impl std::error::Error for AssociationEncodingError {}

/// Reconstruct the unlinked Glass Lite four-fold reference, optionally adding
/// one non-secure Switch binding for object 0 (O-0_R-51). This does not merge
/// with an existing installation. Only the returned spans have defined contents.
pub fn compile_glass_lite_association(
    archive: &[u8],
    bindings: &[GlassLiteBinding],
    cancelled: &AtomicBool,
) -> Result<OfflineAssociationTables, AssociationEncodingError> {
    check_cancelled(cancelled)?;
    validate_bindings(bindings)?;
    let snapshot = inspect_archive_with_profile(
        archive,
        GLASS_LITE_APPLICATION_ID,
        InspectionProfile::GlassLiteV13,
        cancelled,
    )
    .map_err(|error| match error {
        Error::Cancelled => AssociationEncodingError::Cancelled,
        Error::Limit => AssociationEncodingError::Limit,
        _ => AssociationEncodingError::UnsupportedReference,
    })?;
    compile(&snapshot, bindings, cancelled)
}

fn check_cancelled(cancelled: &AtomicBool) -> Result<(), AssociationEncodingError> {
    checkpoint(cancelled).map_err(|_| AssociationEncodingError::Cancelled)
}
fn missing() -> AssociationEncodingError {
    AssociationEncodingError::LayoutEvidenceMissing
}
fn unique<T>(mut matches: impl Iterator<Item = T>) -> Result<T, AssociationEncodingError> {
    let result = matches.next().ok_or_else(missing)?;
    if matches.next().is_some() {
        return Err(missing());
    }
    Ok(result)
}

fn validate_bindings(bindings: &[GlassLiteBinding]) -> Result<(), AssociationEncodingError> {
    if bindings.len() > 1 {
        if bindings[0].object_ref_id == SELECTED_REF && bindings[0] == bindings[1] {
            return Err(AssociationEncodingError::DuplicateBinding);
        }
        return Err(AssociationEncodingError::MultipleBindingsUnsupported);
    }
    if let Some(binding) = bindings.first() {
        if binding.secure_required {
            return Err(AssociationEncodingError::SecureRequired);
        }
        if binding.object_number != 0 || binding.object_ref_id != SELECTED_REF {
            return Err(AssociationEncodingError::UnsupportedObject);
        }
        if binding.dpt != DptType::Switch {
            return Err(AssociationEncodingError::UnsupportedDpt);
        }
        if GroupAddress::try_from_raw(binding.group_address.raw()).is_err()
            || binding.group_address.is_broadcast()
        {
            return Err(AssociationEncodingError::InvalidGroupAddress);
        }
    }
    Ok(())
}

fn capacity(
    count: usize,
    reserved: usize,
    max: u32,
    size: usize,
    prefix: usize,
) -> Result<(), AssociationEncodingError> {
    let total = count
        .checked_add(reserved)
        .ok_or(AssociationEncodingError::Capacity)?;
    let end = count
        .checked_mul(2)
        .and_then(|n| n.checked_add(prefix))
        .ok_or(AssociationEncodingError::Capacity)?;
    if total > u8::MAX as usize || total > max as usize || end > size {
        return Err(AssociationEncodingError::Capacity);
    }
    Ok(())
}

fn table_layout(
    snapshot: &Snapshot,
    kind: TableKind,
    address: u32,
    size: usize,
    max: Option<u32>,
) -> Result<&crate::Segment, AssociationEncodingError> {
    let table = unique(snapshot.tables.iter().filter(|t| t.kind == kind))?;
    let id = format!("{GLASS_LITE_APPLICATION_ID}_AS-{address:04X}");
    let segment = unique(snapshot.segments.iter().filter(|s| s.declaration.id == id))?;
    if table.code_segment != id
        || table.declared_offset != 0
        || table.max_entries != max
        || segment.address != address
        || segment.declared_size as usize != size
    {
        return Err(missing());
    }
    Ok(segment)
}

fn object_bytes(
    snapshot: &Snapshot,
    initial: &[u8],
    cancelled: &AtomicBool,
) -> Result<Vec<u8>, AssociationEncodingError> {
    if initial.len() != 364 || snapshot.communication_objects.len() != 88 {
        return Err(missing());
    }
    let mut bytes = initial.to_vec();
    for number in 0..88 {
        check_cancelled(cancelled)?;
        let object = unique(
            snapshot
                .communication_objects
                .iter()
                .filter(|o| o.declared_number == number),
        )?;
        if object.declaration.module_scope.is_some()
            || object.declaration.id != format!("{GLASS_LITE_APPLICATION_ID}_O-{number}")
        {
            return Err(missing());
        }
        bytes[5 + 4 * number as usize] &= !COMMUNICATION;
    }
    for (number, suffix, config) in ACTIVE {
        check_cancelled(cancelled)?;
        let id = format!("{GLASS_LITE_APPLICATION_ID}_O-{number}");
        let ref_id = format!("{id}_R-{suffix}");
        let object = unique(
            snapshot
                .communication_objects
                .iter()
                .filter(|o| o.declaration.id == id),
        )?;
        let reference = unique(
            snapshot
                .communication_object_refs
                .iter()
                .filter(|r| r.declaration.id == ref_id),
        )?;
        if reference.target != id || reference.declaration.module_scope.is_some() {
            return Err(missing());
        }
        let effective = |key: &str| {
            reference
                .declaration
                .attributes
                .get(key)
                .or_else(|| object.declaration.attributes.get(key))
                .map(String::as_str)
        };
        let expected_size = if number == 73 { "2 Bytes" } else { "1 Bit" };
        if effective("ObjectSize") != Some(expected_size) {
            return Err(missing());
        }
        if number == 0 {
            for (key, expected) in [
                ("DatapointType", "DPST-1-1"),
                ("CommunicationFlag", "Enabled"),
                ("TransmitFlag", "Enabled"),
                ("ReadFlag", "Disabled"),
                ("WriteFlag", "Disabled"),
                ("UpdateFlag", "Disabled"),
                ("ReadOnInitFlag", "Disabled"),
            ] {
                if effective(key) != Some(expected) {
                    return Err(missing());
                }
            }
        }
        bytes[5 + 4 * number as usize] = config;
        bytes[6 + 4 * number as usize] = if number == 73 { 8 } else { 0 };
    }
    if sha256(&bytes) != UNLINKED_SHA256 {
        return Err(missing());
    }
    Ok(bytes)
}

pub(super) fn compile(
    snapshot: &Snapshot,
    bindings: &[GlassLiteBinding],
    cancelled: &AtomicBool,
) -> Result<OfflineAssociationTables, AssociationEncodingError> {
    check_cancelled(cancelled)?;
    validate_bindings(bindings)?;
    let address = table_layout(snapshot, TableKind::Addresses, 0x4000, 513, Some(255))?;
    let association = table_layout(snapshot, TableKind::Associations, 0x4201, 511, Some(255))?;
    let objects = table_layout(snapshot, TableKind::CommunicationObjects, 0x4400, 364, None)?;
    let mask = address.mask.as_ref().ok_or_else(missing)?;
    if mask.bytes.len() != 513
        || mask
            .bytes
            .iter()
            .enumerate()
            .any(|(i, &value)| value != if matches!(i, 1 | 2) { 0 } else { 0xff })
    {
        return Err(missing());
    }
    capacity(bindings.len(), 1, 255, address.declared_size as usize, 3)?;
    capacity(
        bindings.len(),
        0,
        255,
        association.declared_size as usize,
        1,
    )?;
    let mut object_data = object_bytes(
        snapshot,
        &objects.data.as_ref().ok_or_else(missing)?.bytes,
        cancelled,
    )?;
    let mut address_chunks = vec![OfflineTableChunk {
        offset: 0,
        bytes: vec![1 + bindings.len() as u8],
    }];
    let association_bytes = if let Some(binding) = bindings.first() {
        address_chunks.push(OfflineTableChunk {
            offset: 3,
            bytes: binding.group_address.raw().to_be_bytes().to_vec(),
        });
        let object = u8::try_from(binding.object_number).map_err(|_| missing())?;
        object_data[5 + 4 * usize::from(object)] |= COMMUNICATION;
        if sha256(&object_data) != LINKED_SHA256 {
            return Err(missing());
        }
        // Count, sending TSAP and the caller's validated object number.
        vec![1, FIRST_GROUP, object]
    } else {
        vec![0]
    };
    let output = OfflineAssociationTables {
        address_table: OfflineTable {
            segment_id: address.declaration.id.clone(),
            chunks: address_chunks,
        },
        association_table: OfflineTable {
            segment_id: association.declaration.id.clone(),
            chunks: vec![OfflineTableChunk {
                offset: 0,
                bytes: association_bytes,
            }],
        },
        object_table: OfflineTable {
            segment_id: objects.declaration.id.clone(),
            chunks: vec![OfflineTableChunk {
                offset: 0,
                bytes: object_data,
            }],
        },
        summary: AssociationSummary {
            binding: bindings.first().cloned(),
        },
    };
    check_cancelled(cancelled)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding() -> GlassLiteBinding {
        GlassLiteBinding {
            object_ref_id: SELECTED_REF.into(),
            object_number: 0,
            group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
            dpt: DptType::Switch,
            secure_required: false,
        }
    }

    #[test]
    fn zero_one_duplicate_and_multiple_bindings_are_distinct() {
        assert_eq!(validate_bindings(&[]), Ok(()));
        assert_eq!(validate_bindings(&[binding()]), Ok(()));
        assert_eq!(
            validate_bindings(&[binding(), binding()]),
            Err(AssociationEncodingError::DuplicateBinding)
        );
        let mut second = binding();
        second.group_address = GroupAddress::try_new(1, 2, 4).unwrap();
        assert_eq!(
            validate_bindings(&[binding(), second]),
            Err(AssociationEncodingError::MultipleBindingsUnsupported)
        );
    }

    #[test]
    fn identity_type_secure_and_address_errors_block_output() {
        let mut cases = Vec::new();
        for (id, number) in [
            (SELECTED_REF, 1),
            ("M-0083_A-0090-13-D12F_O-0_R-1", 0),
            ("M-0083_A-0090-13-D12F_O-2_R-53", 2),
            ("M-0083_A-018B-31-369F_O-0_R-51", 0),
        ] {
            let mut b = binding();
            b.object_ref_id = id.into();
            b.object_number = number;
            cases.push((b, AssociationEncodingError::UnsupportedObject));
        }
        let mut b = binding();
        b.dpt = DptType::Bool;
        cases.push((b, AssociationEncodingError::UnsupportedDpt));
        let mut b = binding();
        b.secure_required = true;
        cases.push((b, AssociationEncodingError::SecureRequired));
        for raw in [0, 0x8000, 0xffff] {
            let mut b = binding();
            b.group_address = GroupAddress::from_raw_unchecked(raw);
            cases.push((b, AssociationEncodingError::InvalidGroupAddress));
        }
        for (b, error) in cases {
            assert_eq!(
                compile_glass_lite_association(&[], &[b], &AtomicBool::new(false)),
                Err(error)
            );
        }
        let mut maximum = binding();
        maximum.group_address = GroupAddress::try_from_raw(0x7fff).unwrap();
        assert_eq!(validate_bindings(&[maximum]), Ok(()));
    }

    #[test]
    fn address_and_association_capacities_are_checked_separately() {
        // Address count includes the reserved individual-address entry.
        assert_eq!(capacity(254, 1, 255, 513, 3), Ok(()));
        assert_eq!(
            capacity(255, 1, 255, 513, 3),
            Err(AssociationEncodingError::Capacity)
        );
        assert_eq!(capacity(255, 0, 255, 511, 1), Ok(()));
        assert_eq!(
            capacity(256, 0, 255, 1024, 1),
            Err(AssociationEncodingError::Capacity)
        );
        for (count, reserved, max, size, prefix) in [
            (254, 1, 254, 513, 3),
            (255, 0, 254, 511, 1),
            (254, 1, 255, 510, 3),
            (255, 0, 255, 510, 1),
            (usize::MAX, 1, 255, 513, 3),
            (usize::MAX, 0, 255, 511, 1),
        ] {
            assert_eq!(
                capacity(count, reserved, max, size, prefix),
                Err(AssociationEncodingError::Capacity)
            );
        }
        assert_eq!(capacity(1, 1, 2, 5, 3), Ok(()));
        assert_eq!(capacity(1, 0, 1, 3, 1), Ok(()));
    }

    #[test]
    fn cancellation_precedes_inputs_and_archive_work() {
        assert_eq!(
            compile_glass_lite_association(&[], &[], &AtomicBool::new(true)),
            Err(AssociationEncodingError::Cancelled)
        );
        assert_eq!(
            compile_glass_lite_association(&[], &[binding(), binding()], &AtomicBool::new(true)),
            Err(AssociationEncodingError::Cancelled)
        );
        assert_eq!(
            compile_glass_lite_association(&[], &[], &AtomicBool::new(false)),
            Err(AssociationEncodingError::UnsupportedReference)
        );
    }

    #[test]
    fn errors_and_structured_summary_have_keys_and_fallbacks() {
        let errors = [
            AssociationEncodingError::Cancelled,
            AssociationEncodingError::Limit,
            AssociationEncodingError::UnsupportedReference,
            AssociationEncodingError::LayoutEvidenceMissing,
            AssociationEncodingError::Capacity,
            AssociationEncodingError::DuplicateBinding,
            AssociationEncodingError::MultipleBindingsUnsupported,
            AssociationEncodingError::UnsupportedObject,
            AssociationEncodingError::InvalidGroupAddress,
            AssociationEncodingError::UnsupportedDpt,
            AssociationEncodingError::SecureRequired,
        ];
        let keys: std::collections::BTreeSet<_> = errors.iter().map(|e| e.key()).collect();
        assert_eq!(keys.len(), errors.len());
        for e in errors {
            assert!(!e.english_fallback().is_empty());
            assert_eq!(
                e.to_string(),
                format!("{}: {}", e.key(), e.english_fallback())
            );
        }
        let summary = AssociationSummary {
            binding: Some(binding()),
        };
        assert_eq!(summary.key(), "association_encoding.summary_bound");
        assert!(summary.english_fallback().contains(SELECTED_REF));
        for value in [
            "Object 0",
            "1/2/3",
            "DPT 1.001",
            "Transmit",
            "first association",
        ] {
            assert!(summary.english_fallback().contains(value));
        }
        let empty = AssociationSummary { binding: None };
        assert_eq!(empty.key(), "association_encoding.summary_unbound");
        assert!(!empty.english_fallback().is_empty());
    }

    #[test]
    #[ignore = "requires private registered archive via KNXPROD_GLASS_LITE_FIXTURE"]
    fn registered_association_tables_and_evidence_guards() {
        let archive = std::fs::read(
            std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE")
                .expect("explicit private fixture path required"),
        )
        .unwrap();
        let cancelled = AtomicBool::new(false);
        let original = inspect_archive_with_profile(
            &archive,
            GLASS_LITE_APPLICATION_ID,
            InspectionProfile::GlassLiteV13,
            &cancelled,
        )
        .unwrap();
        assert!(compile(&original, &[], &cancelled).is_ok());
        assert!(compile(&original, &[binding()], &cancelled).is_ok());

        let mut snapshot = original.clone();
        snapshot.tables.push(snapshot.tables[0].clone());
        assert_eq!(compile(&snapshot, &[], &cancelled).err(), Some(missing()));
        let mut snapshot = original.clone();
        snapshot.tables[0].declared_offset = 1;
        assert_eq!(compile(&snapshot, &[], &cancelled).err(), Some(missing()));
        let mut snapshot = original.clone();
        snapshot
            .communication_object_refs
            .retain(|r| r.declaration.id != SELECTED_REF);
        assert_eq!(compile(&snapshot, &[], &cancelled).err(), Some(missing()));
        let mut snapshot = original.clone();
        snapshot.communication_objects[1].declared_number = 0;
        assert_eq!(compile(&snapshot, &[], &cancelled).err(), Some(missing()));
        let mut snapshot = original.clone();
        snapshot
            .communication_object_refs
            .iter_mut()
            .find(|r| r.declaration.id == SELECTED_REF)
            .unwrap()
            .declaration
            .attributes
            .insert("TransmitFlag".into(), "Disabled".into());
        assert_eq!(
            compile(&snapshot, &[binding()], &cancelled).err(),
            Some(missing())
        );
        let mut snapshot = original;
        snapshot
            .segments
            .iter_mut()
            .find(|s| s.declaration.id.ends_with("_AS-4000"))
            .unwrap()
            .mask = None;
        assert_eq!(compile(&snapshot, &[], &cancelled).err(), Some(missing()));
    }
}
