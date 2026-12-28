//! Offline comparison with the two independently observed Task-158 segments.
use knx_selected_product_parser::{
    ByteChange, GLASS_LITE_REGISTERED_SHA256, InspectionProfile, ParameterEncodingError,
    encode_glass_lite_startup_timeout, sha256,
};
use std::sync::atomic::AtomicBool;

#[test]
fn startup_timeout_rejects_unregistered_and_oversized_archives() {
    let archive = b"unregistered";
    assert_eq!(
        encode_glass_lite_startup_timeout(archive, 2, &AtomicBool::new(false)).unwrap_err(),
        ParameterEncodingError::UnsupportedReference
    );
    let limit = InspectionProfile::GlassLiteV13.limits().archive_bytes;
    assert_eq!(
        encode_glass_lite_startup_timeout(&vec![0; limit + 1], 3, &AtomicBool::new(false))
            .unwrap_err(),
        ParameterEncodingError::Limit
    );
}

#[test]
#[ignore = "requires KNXPROD_GLASS_LITE_FIXTURE and the Task-158 segments in GLASS_LITE_REFERENCE_DIR"]
fn registered_lite_startup_timeout_matches_both_observed_segments() {
    let path = std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").expect("private archive required");
    let archive = std::fs::read(path).unwrap();
    assert_eq!(sha256(&archive), GLASS_LITE_REGISTERED_SHA256);
    let dir = std::path::PathBuf::from(
        std::env::var_os("GLASS_LITE_REFERENCE_DIR").expect("private vectors required"),
    );
    let reference = |file: &str, digest: &str| {
        let bytes = std::fs::read(dir.join(file)).unwrap();
        assert_eq!(bytes.len(), 498);
        assert_eq!(sha256(&bytes), digest);
        bytes
    };
    let a = reference(
        "a-2s.bin",
        "846c1197f1bb1ba719f0287ad1d4e97f11c3f0e8ca08dc402e27bc9e5b5f0105",
    );
    let b = reference(
        "b-3s.bin",
        "9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719",
    );
    let cancelled = AtomicBool::new(false);
    let compile = |seconds| encode_glass_lite_startup_timeout(&archive, seconds, &cancelled);
    let default = compile(2).unwrap();
    let changed = compile(3).unwrap();
    for (seconds, result, observed) in [(2, &default, &a), (3, &changed, &b)] {
        assert_eq!(result.baseline_sha256, sha256(&a));
        assert_eq!(result.encoded_sha256, sha256(observed));
        // Keep proprietary bytes out of failure messages.
        assert!(result.bytes.as_ref() == observed.as_slice());
        assert!(&compile(seconds).unwrap() == result);
    }
    assert!(default.changes.is_empty());
    assert_eq!(
        changed.changes,
        [ByteChange {
            offset: 1,
            before: 2,
            after: 3
        }]
    );
    assert_eq!(&changed.bytes[..2], &[0, 3]);
    assert!(default.bytes[2..] == changed.bytes[2..]);

    for seconds in [0, 1, 241, u32::MAX] {
        assert!(matches!(
            compile(seconds),
            Err(ParameterEncodingError::StartupTimeoutOutOfRange)
        ));
    }
    for seconds in [4, 240] {
        assert!(matches!(
            compile(seconds),
            Err(ParameterEncodingError::UnverifiedStartupTimeout)
        ));
    }
    let mut altered = archive;
    altered[0] ^= 1;
    assert!(matches!(
        encode_glass_lite_startup_timeout(&altered, 2, &cancelled),
        Err(ParameterEncodingError::UnsupportedReference)
    ));
}
