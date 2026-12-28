//! Independent Task-025 vectors. The one-link case combines a synthetic group
//! with a projection of the linked descriptor onto the unlinked Task-158 table.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256, GlassLiteBinding, OfflineTable, compile_glass_lite_association,
    sha256,
};
use std::sync::atomic::AtomicBool;

fn switch() -> GlassLiteBinding {
    GlassLiteBinding {
        object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
        object_number: 0,
        group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
        dpt: DptType::Switch,
        secure_required: false,
    }
}

fn check_chunks(table: &OfflineTable, segment: &str, expected: &[(usize, &[u8])]) {
    assert_eq!(
        table.segment_id,
        format!("M-0083_A-0090-13-D12F_AS-{segment}")
    );
    assert_eq!(table.chunks.len(), expected.len());
    for (chunk, (offset, bytes)) in table.chunks.iter().zip(expected) {
        assert_eq!(chunk.offset, *offset);
        assert!(chunk.bytes.as_slice() == *bytes);
    }
}

#[test]
fn valid_switch_binding_cannot_qualify_an_unregistered_archive() {
    assert!(
        compile_glass_lite_association(b"unregistered", &[switch()], &AtomicBool::new(false))
            .is_err()
    );
}

#[test]
#[ignore = "requires the registered Glass Lite archive via KNXPROD_GLASS_LITE_FIXTURE"]
fn registered_lite_single_switch_matches_projected_tables_without_renumbering() {
    let path = std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").expect("private archive required");
    let archive = std::fs::read(path).unwrap();
    assert_eq!(sha256(&archive), GLASS_LITE_REGISTERED_SHA256);
    let cancelled = AtomicBool::new(false);
    let compile = |bindings: &[GlassLiteBinding]| {
        compile_glass_lite_association(&archive, bindings, &cancelled)
    };
    let empty = compile(&[]).unwrap();
    let binding = switch();
    let input = std::slice::from_ref(&binding);
    let one = compile(input).unwrap();
    // Avoid logging private table buffers on failure.
    assert!(compile(input).unwrap() == one);
    assert!(compile(&[]).unwrap() == empty);
    check_chunks(&empty.address_table, "4000", &[(0, &[1])]);
    check_chunks(&empty.association_table, "4201", &[(0, &[0])]);
    check_chunks(&one.address_table, "4000", &[(0, &[2]), (3, &[0x0a, 0x03])]);
    check_chunks(&one.association_table, "4201", &[(0, &[1, 1, 0])]);
    for (tables, digest) in [
        (
            &empty,
            "ac08fff0d8bbc00c667ae982ad852728dd71d9be54c46a39acbb68cec5f6a920",
        ),
        (
            &one,
            "0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81",
        ),
    ] {
        assert_eq!(
            tables.object_table.segment_id,
            "M-0083_A-0090-13-D12F_AS-4400"
        );
        assert_eq!(tables.object_table.chunks.len(), 1);
        let chunk = &tables.object_table.chunks[0];
        assert_eq!((chunk.offset, chunk.bytes.len()), (0, 364));
        assert_eq!(sha256(&chunk.bytes), digest);
    }
    let before = &empty.object_table.chunks[0].bytes;
    let after = &one.object_table.chunks[0].bytes;
    assert!(before[..5] == after[..5] && before[6..] == after[6..]);
    assert_eq!((before[5], after[5]), (0x43, 0x47));
    assert!(empty.summary.binding.is_none());
    assert_eq!(one.summary.binding.as_ref(), Some(&binding));
    assert_ne!(empty.summary.key(), one.summary.key());
    let description = one.summary.english_fallback();
    assert!(description.contains("1/2/3") && description.contains("1.001"));
    assert!(description.to_lowercase().contains("transmit"));

    // A different synthetic address must change only the caller-selected address and summary.
    let alternative = GlassLiteBinding {
        group_address: GroupAddress::try_new(15, 7, 255).unwrap(),
        ..binding.clone()
    };
    let other = compile(std::slice::from_ref(&alternative)).unwrap();
    check_chunks(
        &other.address_table,
        "4000",
        &[(0, &[2]), (3, &[0x7f, 0xff])],
    );
    assert!(
        other.association_table == one.association_table && other.object_table == one.object_table
    );
    assert_eq!(other.summary.binding, Some(alternative));
    assert!(compile(&[switch(), switch()]).is_err());
    for wrong in [
        GlassLiteBinding {
            object_number: 1,
            ..switch()
        },
        GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-9BDB_O-0_R-51".into(),
            ..switch()
        },
        GlassLiteBinding {
            dpt: DptType::Bool,
            ..switch()
        },
        GlassLiteBinding {
            secure_required: true,
            ..switch()
        },
        GlassLiteBinding {
            group_address: GroupAddress::broadcast(),
            ..switch()
        },
    ] {
        assert!(compile(&[wrong]).is_err());
    }
}
