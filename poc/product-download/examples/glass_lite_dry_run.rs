//! Private, offline review of one synthetic target. No network or device access.
#![forbid(unsafe_code)]
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GlassLiteBinding, InspectionProfile,
    glass_lite_plan::{Target, build},
};
use std::{
    fs::File,
    io::{Read, Write},
    sync::atomic::AtomicBool,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let Some(path) = std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE") else {
        return Err("download_plan.fixture_missing: Set KNXPROD_GLASS_LITE_FIXTURE for private offline review.".into());
    };
    let mut archive = Vec::new();
    let limit = InspectionProfile::GlassLiteV13.limits().archive_bytes;
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut archive)?;
    let target = Target {
        address: 0x1101,
        mask: 0x0705,
        serial: [0, 0x83, 1, 2, 3, 4],
        application: [0, 0x83, 0, 0x90, 0x13],
        secure_required: false,
    };
    let binding = GlassLiteBinding {
        object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
        object_number: 0,
        group_address: GroupAddress::try_new(1, 2, 3)?,
        dpt: DptType::Switch,
        secure_required: false,
    };
    let plan = build(&archive, target, 3, &binding, &AtomicBool::new(false))?;
    let mut out = std::io::stdout().lock();
    out.write_all(plan.preview().as_bytes())?;
    writeln!(out, "sha256={}", plan.digest())?;
    Ok(())
}
