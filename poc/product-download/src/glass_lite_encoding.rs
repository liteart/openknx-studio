//! Fixed Task-158 projection for the two Glass Lite startup times.
use crate::{
    ByteChange, Error, GLASS_LITE_APPLICATION_ID, InspectionProfile, MemoryOwner,
    OfflinePartialSegment, ParameterEncodingError, Snapshot, checkpoint,
    inspect_archive_with_profile, sha256,
};
use std::collections::BTreeMap;
use std::sync::atomic::AtomicBool;

const SEGMENT_BYTES: usize = 498;
const STATIC_SHA256: &str = "3f582b662f226574b85d284ac6d629386468bcdc94e7b03bf90787864bde84be";
const DEFAULT_SHA256: &str = "846c1197f1bb1ba719f0287ad1d4e97f11c3f0e8ca08dc402e27bc9e5b5f0105";
const CHANGED_SHA256: &str = "9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719";

// Numeric R suffixes uniquely identify the reviewed reached memory references
// in the pinned D12F archive, with selector P-2_R-2=4 and no group links.
// Task-158 records the branch checks for this fixed selection.
const REACHED: [u32; 102] = [
    3, 4, 5, 6, 7, 21, 22, 28, 35, 50, 64, 65, 66, 68, 466, 480, 481, 482, 484, 1314, 1328, 1329,
    1330, 1332, 1730, 1744, 1745, 1746, 1748, 2720, 2721, 2722, 2724, 2725, 2731, 2737, 2738, 2739,
    2740, 2743, 2744, 2745, 2747, 2749, 2750, 2752, 2754, 2755, 2764, 2770, 2771, 2772, 2773, 2776,
    2777, 2778, 2780, 2782, 2783, 2785, 2787, 2788, 2797, 2803, 2804, 2805, 2806, 2809, 2810, 2811,
    2813, 2815, 2816, 2818, 2820, 2821, 2830, 2836, 2837, 2838, 2839, 2842, 2843, 2844, 2846, 2848,
    2849, 2851, 2853, 2854, 2880, 2882, 2909, 2936, 2963, 3072, 3073, 3074, 3075, 3076, 3077, 3078,
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Field {
    offset: usize,
    bit: u8,
    width: u8,
    value: u32,
}

const STARTUP: Field = Field {
    offset: 0,
    bit: 0,
    width: 16,
    value: 2,
};

/// Compile the 2 s or 3 s startup time for the unlinked, neutral four-fold profile.
/// The returned baseline hash and byte changes are relative to the compiled 2 s
/// default. Only AS-456C is returned.
/// Values 4..=240 are within the declared domain but lack reference evidence.
/// The result has no load controls, transfer semantics or device authority.
pub fn encode_glass_lite_startup_timeout(
    archive: &[u8],
    seconds: u32,
    cancelled: &AtomicBool,
) -> Result<OfflinePartialSegment, ParameterEncodingError> {
    check_cancelled(cancelled)?;
    validate_seconds(seconds)?;
    let snapshot = inspect_archive_with_profile(
        archive,
        GLASS_LITE_APPLICATION_ID,
        InspectionProfile::GlassLiteV13,
        cancelled,
    )
    .map_err(|error| match error {
        Error::Cancelled => ParameterEncodingError::Cancelled,
        Error::Limit => ParameterEncodingError::Limit,
        _ => ParameterEncodingError::UnsupportedReference,
    })?;
    compile(&snapshot, seconds, cancelled)
}

fn validate_seconds(seconds: u32) -> Result<(), ParameterEncodingError> {
    if !(2..=240).contains(&seconds) {
        return Err(ParameterEncodingError::StartupTimeoutOutOfRange);
    }
    if seconds > 3 {
        return Err(ParameterEncodingError::UnverifiedStartupTimeout);
    }
    Ok(())
}

fn check_cancelled(cancelled: &AtomicBool) -> Result<(), ParameterEncodingError> {
    checkpoint(cancelled).map_err(|_| ParameterEncodingError::Cancelled)
}

fn missing() -> ParameterEncodingError {
    ParameterEncodingError::LayoutEvidenceMissing
}

fn unique<T>(mut matches: impl Iterator<Item = T>) -> Result<T, ParameterEncodingError> {
    let found = matches.next().ok_or_else(missing)?;
    if matches.next().is_some() {
        return Err(missing());
    }
    Ok(found)
}

fn number(
    attributes: &BTreeMap<String, String>,
    name: &str,
) -> Result<u32, ParameterEncodingError> {
    decimal(attributes.get(name).ok_or_else(missing)?)
}

fn decimal(value: &str) -> Result<u32, ParameterEncodingError> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(missing());
    }
    value.parse().map_err(|_| missing())
}

fn field(snapshot: &Snapshot, suffix: u32) -> Result<Field, ParameterEncodingError> {
    let ending = format!("_R-{suffix}");
    let reference =
        unique(snapshot.parameter_refs.iter().filter(|r| {
            r.declaration.id.ends_with(&ending) && r.declaration.module_scope.is_none()
        }))?;
    let parameter =
        unique(snapshot.parameters.iter().filter(|p| {
            p.declaration.id == reference.target && p.declaration.module_scope.is_none()
        }))?;
    let value = decimal(
        reference
            .declaration
            .attributes
            .get("Value")
            .or(parameter.default_value.as_ref())
            .ok_or_else(missing)?,
    )?;
    let typ = unique(
        snapshot
            .parameter_types
            .iter()
            .filter(|t| t.declaration.id == parameter.parameter_type),
    )?;
    let width = u8::try_from(number(&typ.representation_attributes, "SizeInBit")?)
        .map_err(|_| missing())?;
    let signedness = typ
        .representation_attributes
        .get("Type")
        .map(String::as_str);
    let supported_type = match (typ.representation.as_str(), signedness) {
        ("TypeRestriction", None) | ("TypeNumber", Some("unsignedInt")) => true,
        ("TypeNumber", Some("signedInt")) => value == 0,
        _ => false,
    };
    if !supported_type || !matches!(width, 1 | 3 | 4 | 5 | 8 | 16) || value >= (1u32 << width) {
        return Err(missing());
    }
    let owner = match &parameter.union_source {
        Some(source) => MemoryOwner::Union(source.clone()),
        None => MemoryOwner::Parameter(parameter.declaration.id.clone()),
    };
    let memory = unique(
        snapshot
            .memory_declarations
            .iter()
            .filter(|m| m.owner == owner),
    )?;
    if memory.module_scope.is_some()
        || memory.base_offset_argument.is_some()
        || memory.code_segment.as_deref() != Some(&format!("{GLASS_LITE_APPLICATION_ID}_AS-456C"))
    {
        return Err(missing());
    }
    let bit = if let Some(source) = &parameter.union_source {
        let union = unique(snapshot.unions.iter().filter(|u| &u.source == source))?;
        if union.module_scope.is_some()
            || number(&union.attributes, "SizeInBit")? != 8
            || number(&parameter.declaration.attributes, "Offset")? != 0
            || memory.bit_offset != 0
            || width > 8
        {
            return Err(missing());
        }
        u8::try_from(number(&parameter.declaration.attributes, "BitOffset")?)
            .map_err(|_| missing())?
    } else {
        memory.bit_offset
    };
    let field = Field {
        offset: memory.byte_offset as usize,
        bit,
        width,
        value,
    };
    if suffix == 3
        && (parameter.declaration.id != format!("{GLASS_LITE_APPLICATION_ID}_P-3")
            || reference.declaration.id != format!("{GLASS_LITE_APPLICATION_ID}_P-3_R-3")
            || typ.representation != "TypeNumber"
            || signedness != Some("unsignedInt")
            || number(&typ.representation_attributes, "minInclusive")? != 2
            || number(&typ.representation_attributes, "maxInclusive")? != 240
            || field != STARTUP)
    {
        return Err(missing());
    }
    Ok(field)
}

pub(super) fn compile(
    snapshot: &Snapshot,
    seconds: u32,
    cancelled: &AtomicBool,
) -> Result<OfflinePartialSegment, ParameterEncodingError> {
    check_cancelled(cancelled)?;
    validate_seconds(seconds)?;
    let segment_id = format!("{GLASS_LITE_APPLICATION_ID}_AS-456C");
    let segment = unique(
        snapshot
            .segments
            .iter()
            .filter(|s| s.declaration.id == segment_id),
    )?;
    let data = segment.data.as_ref().ok_or_else(missing)?;
    if segment.address != 0x456c
        || segment.declared_size as usize != SEGMENT_BYTES
        || data.bytes.len() != SEGMENT_BYTES
        || sha256(&data.bytes) != STATIC_SHA256
    {
        return Err(missing());
    }
    let mut baseline = data.bytes.to_vec();
    let mut occupied = vec![false; SEGMENT_BYTES * 8];
    for suffix in REACHED {
        check_cancelled(cancelled)?;
        write_field(&mut baseline, field(snapshot, suffix)?, &mut occupied)?;
    }
    if sha256(&baseline) != DEFAULT_SHA256 {
        return Err(missing());
    }
    let mut bytes = baseline.clone();
    // Only the validated startup field at bit zero may be replaced.
    occupied[..usize::from(STARTUP.width)].fill(false);
    write_field(
        &mut bytes,
        Field {
            value: seconds,
            ..STARTUP
        },
        &mut occupied,
    )?;
    let encoded_sha256 = sha256(&bytes);
    let expected = if seconds == STARTUP.value {
        DEFAULT_SHA256
    } else {
        CHANGED_SHA256
    };
    if encoded_sha256 != expected {
        return Err(missing());
    }
    let changes = baseline
        .iter()
        .zip(&bytes)
        .enumerate()
        .filter(|(_, (before, after))| before != after)
        .map(|(offset, (&before, &after))| ByteChange {
            offset,
            before,
            after,
        })
        .collect();
    check_cancelled(cancelled)?;
    Ok(OfflinePartialSegment {
        baseline_sha256: DEFAULT_SHA256.into(),
        encoded_sha256,
        bytes: bytes.into(),
        changes,
    })
}

// Offsets are MSB0 and multibyte values are big endian. Only the observed
// widths and single-octet spans (or aligned 16-bit fields) are supported.
fn write_field(
    bytes: &mut [u8],
    field: Field,
    occupied: &mut [bool],
) -> Result<(), ParameterEncodingError> {
    if !matches!(field.width, 1 | 3 | 4 | 5 | 8 | 16)
        || field.bit > 7
        || (field.width == 16 && field.bit != 0)
        || (field.width != 16 && u16::from(field.bit) + u16::from(field.width) > 8)
        || field.value >= (1u32 << field.width)
    {
        return Err(missing());
    }
    let start = field
        .offset
        .checked_mul(8)
        .and_then(|n| n.checked_add(field.bit as usize))
        .ok_or(ParameterEncodingError::ArithmeticOverflow)?;
    let end = start
        .checked_add(field.width as usize)
        .ok_or(ParameterEncodingError::ArithmeticOverflow)?;
    let bits = bytes
        .len()
        .checked_mul(8)
        .ok_or(ParameterEncodingError::ArithmeticOverflow)?;
    if occupied.len() != bits {
        return Err(missing());
    }
    if end > bits {
        return Err(ParameterEncodingError::OutOfBounds);
    }
    if occupied[start..end].iter().any(|&used| used) {
        return Err(ParameterEncodingError::Overlap);
    }
    for (shift, position) in (start..end).enumerate() {
        let mask = 0x80 >> (position % 8);
        let set = field.value & (1 << (field.width as usize - 1 - shift)) != 0;
        bytes[position / 8] = (bytes[position / 8] & !mask) | if set { mask } else { 0 };
        occupied[position] = true;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    // Owned bytes only. No manufacturer segment or parameter values are embedded.
    fn owned_field(width: u8, bit: u8, value: u32) -> Field {
        Field {
            offset: 1,
            bit,
            width,
            value,
        }
    }

    #[test]
    fn unsigned_min_max_are_big_endian_and_preserve_unrelated_bytes() {
        for value in [2, 3, 240] {
            let mut bytes = [0xa5; 4];
            write_field(&mut bytes, owned_field(16, 0, value), &mut [false; 32]).unwrap();
            assert_eq!(bytes, [0xa5, 0, value as u8, 0xa5]);
        }
        // Full-width bit boundary, independently specified, without a byte cast.
        let mut bytes = [0xa5; 4];
        write_field(&mut bytes, owned_field(16, 0, 0x1234), &mut [false; 32]).unwrap();
        assert_eq!(bytes, [0xa5, 0x12, 0x34, 0xa5]);
    }

    #[test]
    fn subbyte_msb0_boundaries_preserve_reserved_bits() {
        for (width, bit, value, expected) in [
            (1, 0, 0, 0x7f),
            (1, 7, 0, 0xfe),
            (3, 5, 0, 0xf8),
            (4, 0, 0, 0x0f),
            (5, 3, 0, 0xe0),
            (8, 0, 0, 0),
        ] {
            let mut bytes = [0xff; 3];
            write_field(&mut bytes, owned_field(width, bit, value), &mut [false; 24]).unwrap();
            assert_eq!(bytes, [0xff, expected, 0xff]);
        }
        let mut bytes = [0; 3];
        write_field(&mut bytes, owned_field(3, 2, 5), &mut [false; 24]).unwrap();
        assert_eq!(bytes, [0, 0x28, 0]);
    }

    #[test]
    fn public_range_is_distinct_from_unqualified_values() {
        for value in [0, 1, 241, u32::MAX] {
            assert_eq!(
                encode_glass_lite_startup_timeout(&[], value, &AtomicBool::new(false)),
                Err(ParameterEncodingError::StartupTimeoutOutOfRange)
            );
        }
        for value in [4, 239, 240] {
            assert_eq!(
                encode_glass_lite_startup_timeout(&[], value, &AtomicBool::new(false)),
                Err(ParameterEncodingError::UnverifiedStartupTimeout)
            );
        }
        for value in [2, 3] {
            assert_eq!(
                encode_glass_lite_startup_timeout(&[], value, &AtomicBool::new(false)),
                Err(ParameterEncodingError::UnsupportedReference)
            );
        }
    }

    #[test]
    fn unsupported_widths_values_and_spans_fail_without_mutation() {
        for field in [
            owned_field(0, 0, 0),
            owned_field(2, 0, 0),
            owned_field(32, 0, 0),
            owned_field(16, 1, 0),
            owned_field(5, 4, 0),
            owned_field(1, 8, 0),
            owned_field(3, 0, 8),
            owned_field(16, 0, 65536),
        ] {
            let mut bytes = [0xa5; 4];
            let mut occupied = [false; 32];
            assert_eq!(
                write_field(&mut bytes, field, &mut occupied),
                Err(missing())
            );
            assert_eq!(bytes, [0xa5; 4]);
            assert_eq!(occupied, [false; 32]);
        }
    }

    #[test]
    fn bounds_overflow_missing_occupancy_and_overlap_fail() {
        let mut bytes = [0xa5; 3];
        let mut occupied = [false; 24];
        for (offset, error) in [
            (3, ParameterEncodingError::OutOfBounds),
            (usize::MAX, ParameterEncodingError::ArithmeticOverflow),
        ] {
            let field = Field {
                offset,
                ..owned_field(1, 0, 0)
            };
            assert_eq!(write_field(&mut bytes, field, &mut occupied), Err(error));
        }
        let field = owned_field(16, 0, 2);
        assert_eq!(write_field(&mut bytes, field, &mut []), Err(missing()));
        occupied[23] = true;
        assert_eq!(
            write_field(&mut bytes, field, &mut occupied),
            Err(ParameterEncodingError::Overlap)
        );
        assert_eq!(bytes, [0xa5; 3]);
        occupied[23] = false;
        write_field(&mut bytes, field, &mut occupied).unwrap();
        assert_eq!(
            write_field(&mut bytes, field, &mut occupied),
            Err(ParameterEncodingError::Overlap)
        );
        assert_eq!(bytes, [0xa5, 0, 2]);
    }

    #[test]
    fn missing_or_ambiguous_metadata_and_non_decimal_values_fail() {
        assert_eq!(unique(std::iter::empty::<u32>()), Err(missing()));
        assert_eq!(unique([1, 2].into_iter()), Err(missing()));
        assert_eq!(unique([1].into_iter()), Ok(1));
        assert_eq!(number(&BTreeMap::new(), "Offset"), Err(missing()));
        for value in ["", "-1", "+1", "1.0", " 1", "4294967296"] {
            assert_eq!(decimal(value), Err(missing()));
        }
    }

    #[test]
    fn cancellation_precedes_validation_and_archive_work() {
        for value in [0, 2, 3, 240] {
            assert_eq!(
                encode_glass_lite_startup_timeout(&[], value, &AtomicBool::new(true)),
                Err(ParameterEncodingError::Cancelled)
            );
        }
    }

    #[test]
    #[ignore = "requires private registered archive via KNXPROD_GLASS_LITE_FIXTURE"]
    fn registered_lite_compile_requires_complete_nonoverlapping_evidence() {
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
        assert!(compile(&original, 2, &cancelled).is_ok());

        let mut snapshot = original.clone();
        snapshot
            .segments
            .iter_mut()
            .find(|s| s.declaration.id.ends_with("_AS-456C"))
            .unwrap()
            .data = None;
        assert_eq!(compile(&snapshot, 2, &cancelled).err(), Some(missing()));
        let mut snapshot = original.clone();
        snapshot
            .parameter_refs
            .retain(|r| !r.declaration.id.ends_with("_R-4"));
        assert_eq!(compile(&snapshot, 2, &cancelled).err(), Some(missing()));

        let target = &original
            .parameter_refs
            .iter()
            .find(|r| r.declaration.id.ends_with("_R-4"))
            .unwrap()
            .target;
        for (offset, error) in [
            (0, ParameterEncodingError::Overlap),
            (SEGMENT_BYTES as u32, ParameterEncodingError::OutOfBounds),
        ] {
            let mut snapshot = original.clone();
            snapshot
                .memory_declarations
                .iter_mut()
                .find(|m| m.owner == MemoryOwner::Parameter(target.clone()))
                .unwrap()
                .byte_offset = offset;
            assert_eq!(compile(&snapshot, 2, &cancelled).err(), Some(error));
        }

        // Only zero has signed encoding evidence; union storage is one octet.
        let mut snapshot = original.clone();
        let startup_type = snapshot
            .parameters
            .iter()
            .find(|p| p.declaration.id.ends_with("_P-3"))
            .unwrap()
            .parameter_type
            .clone();
        snapshot
            .parameter_types
            .iter_mut()
            .find(|t| t.declaration.id == startup_type)
            .unwrap()
            .representation_attributes
            .insert("Type".into(), "signedInt".into());
        assert_eq!(field(&snapshot, 3), Err(missing()));
        // R-68 selects a member of an eight-bit union in this profile.
        let typ = original
            .parameters
            .iter()
            .find(|p| p.declaration.id.ends_with("_UP-109") && p.union_source.is_some())
            .unwrap()
            .parameter_type
            .clone();
        let mut snapshot = original;
        snapshot
            .parameter_types
            .iter_mut()
            .find(|t| t.declaration.id == typ)
            .unwrap()
            .representation_attributes
            .insert("SizeInBit".into(), "16".into());
        assert_eq!(field(&snapshot, 68), Err(missing()));
    }
}
