// SPDX-License-Identifier: Apache-2.0
//! Explicitly synthetic, loopback-only frontend to the pinned independent
//! simulator. No protocol implementation or physical device evidence lives here.
#![forbid(unsafe_code)]

use knx_sim::{
    bus::{
        Bus,
        event::{Event, EventSink},
    },
    device::{Device, LoadState, ProfileOverrides},
    net::KnxnetIpServer,
    prod::read_knxprod_bytes,
    wire::IndividualAddress,
};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::Arc,
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

const APPLICATION: &str = "M-0083_A-0090-13-D12F";
const TARGET: IndividualAddress = IndividualAddress(0x1101);
const MAX_ARCHIVE: usize = 2 * 1024 * 1024;
// Discard observation events instead of retaining an unbounded payload log.
struct QuietSink;
impl EventSink for QuietSink {
    fn emit(&self, _event: Event) {}
}

// One non-secret marker for the same-address replacement tests. Keep
// packet inspection and all protocol behavior inside the simulator.
#[derive(Default)]
struct AuthorizationMarker(AtomicBool);
impl EventSink for AuthorizationMarker {
    fn emit(&self, event: Event) {
        if matches!(event, Event::AuthChanged { .. }) && !self.0.swap(true, Ordering::Relaxed) {
            let _ = std::io::stderr().write_all(b"authorization\n");
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Replacement {
    Profile,
    Image,
}

fn run(
    wrong_serial: bool,
    wrong_profile: bool,
    seed: bool,
    replacement: Option<Replacement>,
) -> Result<(), &'static str> {
    // The runner may terminate us sooner. This limit also bounds an idle
    // simulator or an abandoned runner; no device or cleanup action is implied.
    std::thread::spawn(|| {
        std::thread::sleep(Duration::from_secs(90));
        std::process::exit(124);
    });

    let path = std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").ok_or("fixture_missing")?;
    let mut archive = Vec::new();
    std::fs::File::open(path)
        .map_err(|_| "fixture_unavailable")?
        .take(MAX_ARCHIVE as u64 + 1)
        .read_to_end(&mut archive)
        .map_err(|_| "fixture_unavailable")?;
    if archive.len() > MAX_ARCHIVE {
        return Err("fixture_oversized");
    }
    let mut product =
        read_knxprod_bytes(&archive, Some(APPLICATION)).map_err(|_| "fixture_rejected")?;
    // Optional synthetic After image for Task-180 only. The simulator
    // initializes these five ranges through its public product model.
    if seed {
        if !product.compare_mems.is_empty() {
            return Err("existing_comparison");
        }
        let mut input = std::io::stdin().lock();
        for (address, length) in [
            (0x4000, 1),
            (0x4003, 2),
            (0x4201, 3),
            (0x4400, 364),
            (0x456c, 498),
        ] {
            let mut data = vec![0; length];
            input
                .read_exact(&mut data)
                .map_err(|_| "short_comparison")?;
            product.compare_mems.push((address, data));
        }
    }
    // Only the two fixture replacement modes rebind the previous peer's
    // local dynamic port. No address or host is read from the caller.
    let port = if replacement.is_some() {
        let mut bytes = [0u8; 2];
        std::io::stdin()
            .read_exact(&mut bytes)
            .map_err(|_| "missing_port")?;
        let port = u16::from_be_bytes(bytes);
        if port < 49152 {
            return Err("non_dynamic_port");
        }
        port
    } else {
        0
    };
    if replacement == Some(Replacement::Image) {
        if !product.compare_mems.is_empty() {
            return Err("existing_comparison");
        }
        product.compare_mems.push((0x4000, vec![0x55]));
    }
    let mut serial = vec![0, 0x83, 1, 2, 3, 4];
    if wrong_serial {
        serial[5] ^= 1;
    }
    let mut comparison = vec![0, 0, 0, 0, 1, 0x2c];
    if wrong_profile || replacement == Some(Replacement::Profile) {
        comparison[5] ^= 1;
    }
    let events: Arc<dyn EventSink> = if replacement.is_some() {
        Arc::new(AuthorizationMarker::default())
    } else {
        Arc::new(QuietSink)
    };
    let device = Device::from_product_with_overrides(
        TARGET,
        &product,
        LoadState::Loaded,
        ProfileOverrides {
            mask: Some("0705".into()),
            ..Default::default()
        },
        events,
    )
    .map_err(|_| "profile_rejected")?
    .with_property(0, 11, serial)
    .with_property(0, 56, vec![0, 55])
    .with_property(0, 78, comparison)
    .with_property(3, 1, vec![0, 3])
    .with_property(3, 13, vec![0, 0x83, 0, 0x90, 0x13]);
    if !(1..=3).all(|object| device.load_state(object) == Some(LoadState::Loaded)) {
        return Err("initial_state_rejected");
    }
    let mut bus = Bus::new(Arc::new(QuietSink));
    bus.add_device(device);
    let endpoint = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, port));
    let mut server = KnxnetIpServer::bind(endpoint, bus).map_err(|_| "bind_failed")?;
    server.set_plain_address(0x11fe);
    let selected = server.local_addr().map_err(|_| "endpoint_unavailable")?;
    if !matches!(selected, SocketAddr::V4(address) if *address.ip() == Ipv4Addr::LOCALHOST && address.port() != 0)
    {
        return Err("endpoint_rejected");
    }
    // This single private line is for the runner, never an evidence log. No
    // stdin commands are accepted: the simulator owns its entire receive loop.
    let mut output = std::io::stdout().lock();
    writeln!(output, "READY {selected}").map_err(|_| "ready_failed")?;
    output.flush().map_err(|_| "ready_failed")?;
    drop(output);
    server.serve().map_err(|_| "server_stopped")
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let Some(mode) = args.next() else {
        eprintln!("loopback_peer.offline: No simulator was started.");
        return;
    };
    let option = args.next();
    let wrong_serial = option.as_deref() == Some(std::ffi::OsStr::new("--wrong-serial"));
    let wrong_profile = option.as_deref() == Some(std::ffi::OsStr::new("--wrong-profile"));
    let seed = option.as_deref() == Some(std::ffi::OsStr::new("--seed-comparison"));
    let replacement = match option.as_deref().and_then(std::ffi::OsStr::to_str) {
        Some("--rebind-profile") => Some(Replacement::Profile),
        Some("--rebind-image") => Some(Replacement::Image),
        _ => None,
    };
    if mode != "--synthetic"
        || (option.is_some() && !wrong_serial && !wrong_profile && !seed && replacement.is_none())
        || args.next().is_some()
    {
        eprintln!(
            "loopback_peer.arguments_rejected: Use --synthetic [--wrong-serial|--wrong-profile|--seed-comparison|--rebind-profile|--rebind-image]."
        );
        std::process::exit(2);
    }
    if let Err(key) = run(wrong_serial, wrong_profile, seed, replacement) {
        eprintln!("loopback_peer.{key}: The synthetic peer stopped.");
        std::process::exit(1);
    }
}
