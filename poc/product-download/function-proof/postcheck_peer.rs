// SPDX-License-Identifier: Apache-2.0
//! Actual command against an owned synthetic peer. No installed endpoint,
//! credentials, device operation or physical verification is involved.
use knust::protocol::{GroupAddress, dpt::DptType};
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256, GlassLiteBinding,
    glass_lite_plan::{Event, Step, Target, build},
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, SocketAddrV4},
    os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt},
    process::{Child, Command, ExitStatus, Stdio},
    sync::{atomic::AtomicBool, mpsc},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const WAIT: Duration = Duration::from_secs(60);
const INPUT: &str = "switch-readback.json";
const RECORD: &str = "switch-readback.jsonl";
const WRITER: &str = "download-steps.jsonl";
const LIMIT: usize = 65_536;
const TARGET: Target = Target {
    address: 0x1101,
    serial: [0, 131, 1, 2, 3, 4],
    mask: 0x0705,
    application: [0, 131, 0, 144, 19],
    secure_required: false,
};
const SPANS: [(u16, usize); 5] = [
    (0x4000, 1),
    (0x4003, 2),
    (0x4201, 3),
    (0x4400, 364),
    (0x456c, 498),
];

fn hash(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        write!(encoded, "{byte:02x}").unwrap();
    }
    encoded
}

struct OwnedChild(Child);
impl OwnedChild {
    fn exit(&mut self) -> ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.0.try_wait().unwrap() {
                return status;
            }
            assert!(Instant::now() < deadline, "owned command timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}
impl Drop for OwnedChild {
    fn drop(&mut self) {
        if self.0.try_wait().is_ok_and(|status| status.is_some()) {
            return;
        }
        let _ = self.0.kill();
        let deadline = Instant::now() + Duration::from_secs(1);
        while Instant::now() < deadline {
            if self.0.try_wait().is_ok_and(|status| status.is_some()) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

struct Compiled {
    archive: Vec<u8>,
    digest: String,
    image: Vec<u8>,
    baseline: Vec<u8>,
    before_pin: String,
    after_pin: String,
    outcomes: Vec<Value>,
}
fn compiled() -> Compiled {
    compiled_control(false)
}
fn compiled_control(stopped: bool) -> Compiled {
    let path = std::env::var_os("KNXPROD_GLASS_LITE_FIXTURE").unwrap();
    let mut archive = Vec::new();
    File::open(path)
        .unwrap()
        .take(2_097_153)
        .read_to_end(&mut archive)
        .unwrap();
    assert!(archive.len() <= 2_097_152);
    assert_eq!(hash(&archive), GLASS_LITE_REGISTERED_SHA256);
    let compile = if stopped {
        knx_selected_product_parser::glass_lite_plan::build_stopped
    } else {
        build
    };
    let plan = compile(
        &archive,
        TARGET,
        3,
        &GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
            object_number: 0,
            group_address: GroupAddress::try_new(1, 2, 3).unwrap(),
            dpt: DptType::Switch,
            secure_required: false,
        },
        &AtomicBool::new(false),
    )
    .unwrap();
    let reviewed = plan.review(plan.digest()).unwrap();
    let mut images: [Vec<u8>; 5] = std::array::from_fn(|index| vec![0; SPANS[index].1]);
    let mut covered: [Vec<bool>; 5] = std::array::from_fn(|index| vec![false; SPANS[index].1]);
    for step in reviewed.simulation_steps(TARGET).unwrap() {
        if let Step::Memory { address, data } = step {
            let index = SPANS
                .iter()
                .position(|(base, length)| {
                    *address >= *base && usize::from(*address - *base) < *length
                })
                .unwrap();
            let offset = usize::from(*address - SPANS[index].0);
            assert!(offset + data.len() <= images[index].len());
            assert!(
                covered[index][offset..offset + data.len()]
                    .iter()
                    .all(|byte| !*byte)
            );
            images[index][offset..offset + data.len()].copy_from_slice(data);
            covered[index][offset..offset + data.len()].fill(true);
        }
    }
    // No undocumented gaps or defaults enter the simulator's selected spans.
    assert!(covered.iter().flatten().all(|byte| *byte));
    let image = images.into_iter().flatten().collect::<Vec<_>>();
    assert_eq!(image.len(), 868);
    // Model a starting image different from the plan. Supply the independent
    // comparator's digest, not an unstructured hash of the concatenated bytes.
    use knx_selected_product_parser::glass_lite_plan::{
        Readback, ReadbackLoadState, ReadbackSpan, ReadbackStage,
    };
    let mut baseline = image.clone();
    baseline[867] ^= 1;
    let mut offset = 0;
    let spans = SPANS.map(|(address, length)| {
        let data = &baseline[offset..offset + length];
        offset += length;
        ReadbackSpan { address, data }
    });
    let before_pin = reviewed
        .compare_readback(
            ReadbackStage::Before,
            &Readback {
                target: TARGET,
                load_states: [ReadbackLoadState::Loaded; 3],
                spans: &spans,
            },
        )
        .unwrap()
        .observed_image_sha256;
    let after_pin = reviewed
        .compare_readback(
            ReadbackStage::After,
            &Readback {
                target: TARGET,
                load_states: [ReadbackLoadState::Loaded; 3],
                spans: &spans,
            },
        )
        .unwrap()
        .planned_image_sha256;
    let outcomes = reviewed.simulation_steps(TARGET).unwrap()[..51]
        .iter()
        .map(simulated_outcome)
        .collect();
    Compiled {
        archive,
        digest: plan.digest().into(),
        image,
        baseline,
        before_pin,
        after_pin,
        outcomes,
    }
}

// Explicitly fabricated simulator history for reader validation only. This is
// never protected operator evidence and cannot establish a real writer run.
fn simulated_outcome(step: &Step) -> Value {
    let blob =
        |kind: &str, bytes: &[u8]| json!({"type":kind,"length":bytes.len(),"sha256":hash(bytes)});
    match step {
        Step::Connect => json!({"type":"connected"}),
        Step::Descriptor(value) => json!({"type":"descriptor","value":value}),
        Step::Property { expected, .. } => blob("property", expected),
        Step::AuthorizeOnce => json!({"type":"authorization_level","value":0}),
        Step::Load { event, .. } => json!({"type":"load_state","value":match event {
            Event::Unload => "unloaded", Event::Start => "loading", Event::Complete => "loaded",
        }}),
        Step::Allocate { .. } | Step::Task { .. } => json!({"type":"load_state","value":"loading"}),
        Step::EnableVerifyMode(mode) => blob("verify_mode", &[mode.enabled()]),
        Step::Memory { address, data } => {
            json!({"type":"memory","address":address,"data":blob("bytes", data)})
        }
        Step::Restart => {
            json!({"type":"restart_retired","acknowledged":true,"disconnected":true,"seconds":6})
        }
        _ => panic!("fixture only models the ordered writer prefix"),
    }
}

fn encode_rows(rows: &[Value]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for row in rows {
        bytes.extend_from_slice(&serde_json::to_vec(row).unwrap());
        bytes.push(b'\n');
    }
    bytes
}

fn seal_writer(rows: &mut [Value]) -> Vec<u8> {
    let terminal = rows
        .iter()
        .position(|row| row["kind"] == "device_rehearsal_terminal.v1")
        .unwrap();
    rows[terminal]["journal_prefix_sha256"] = hash(&encode_rows(&rows[..terminal])).into();
    encode_rows(rows)
}

fn simulated_writer(compiled: &Compiled, gateway: SocketAddrV4, now: u64) -> Vec<Value> {
    let proposal = "a".repeat(64);
    let mut rows = vec![json!({"schema":2,"kind":"device_step_journal.v2",
        "proposal_sha256":proposal,"created_at_utc_seconds":now-15,
        "expires_at_utc_seconds":now+90,"physical_success":false})];
    assert_eq!(compiled.outcomes.len(), 51);
    for (index, evidence) in compiled.outcomes.iter().enumerate() {
        if index == 10 {
            rows.push(json!({"kind":"before_confirmed","observed_image_sha256":compiled.before_pin,"at_utc_seconds":now-14}));
        }
        let through = if index == 50 { 52 } else { index };
        let mut intent = json!({"kind":"attempted","index":index,"through_index":through,"at_utc_seconds":now-14});
        if index == 17 {
            let mut confirmation = compiled.outcomes[16].clone();
            confirmation["type"] = "property".into();
            intent["control_confirmation"] = confirmation;
        }
        rows.push(intent);
        rows.push(json!({"kind":"outcome","index":index,"through_index":through,"at_utc_seconds":if index == 50 { now-8 } else { now-14 },"matches":true,"evidence":evidence}));
    }
    rows.push(json!({"kind":"cleanup_accounted","indices":[51,52],"evidence":"included_in_restart_retirement","at_utc_seconds":now-8}));
    rows.push(json!({"kind":"independent_postconditions_pending","index":53,"physical_success":false,"at_utc_seconds":now-8}));
    rows.push(json!({"kind":"independent_readback","matches":true,"observed_image_sha256":compiled.after_pin,"physical_success":false,"at_utc_seconds":now-7}));
    rows.push(json!({"kind":"device_rehearsal_terminal.v1","proposal_sha256":proposal,"at_utc_seconds":now-6,
        "index":53,"result":"matching_after","sessions":[{"device_close":true,"gateway_close":true},{"device_close":true,"gateway_close":true}],
        "quarantine":true,"physical_success":false,"functional_effect":"not_tested",
        "plan_sha256":compiled.digest,"observed_gateway":gateway,"assertion_sha256":"d".repeat(64),"journal_prefix_sha256":""}));
    assert_eq!(rows.len(), 108);
    rows
}

fn start_peer(image: Option<&[u8]>) -> (OwnedChild, SocketAddrV4) {
    let mut command = Command::new(std::env::var_os("TASK180_PEER").unwrap());
    command
        .arg("--synthetic")
        .arg(if image.is_some() {
            "--seed-comparison"
        } else {
            "--wrong-serial"
        })
        .stdin(if image.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = OwnedChild(command.spawn().unwrap());
    if let Some(image) = image {
        assert_eq!(image.len(), 868);
        let mut input = child.0.stdin.take().unwrap();
        input.write_all(image).unwrap();
        input.flush().unwrap();
    }
    let stdout = child.0.stdout.take().unwrap();
    let (send, receive) = mpsc::sync_channel(1);
    let reader = std::thread::spawn(move || {
        let mut line = String::new();
        let result = BufReader::new(stdout.take(97))
            .read_line(&mut line)
            .map(|_| line);
        let _ = send.send(result);
    });
    let line = receive
        .recv_timeout(Duration::from_secs(5))
        .expect("owned peer did not announce readiness")
        .unwrap();
    reader.join().unwrap();
    assert!(line.len() <= 96 && line.ends_with('\n'));
    let mut parts = line.split_whitespace();
    assert_eq!(parts.next(), Some("READY"));
    let gateway: SocketAddrV4 = parts.next().unwrap().parse().unwrap();
    assert_eq!(*gateway.ip(), Ipv4Addr::LOCALHOST);
    assert_ne!(gateway.port(), 0);
    assert!(parts.next().is_none());
    (child, gateway)
}

struct Observation {
    directory: tempfile::TempDir,
    digest: String,
}
impl Observation {
    fn new(compiled: &Compiled, gateway: SocketAddrV4) -> Self {
        Self::prepare(compiled, gateway, false)
    }
    fn prepare(compiled: &Compiled, gateway: SocketAddrV4, before: bool) -> Self {
        let directory = tempfile::Builder::new()
            .prefix("task180-command-")
            .permissions(fs::Permissions::from_mode(0o700))
            .tempdir_in("/private/tmp")
            .unwrap();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut input = json!({"schema":1,"gateway":gateway,"individual":[1,1,1],"group":[1,2,3],
            "serial":TARGET.serial,"mask":TARGET.mask,"application":TARGET.application,"secure_required":false,
            "writer_retired":true,"direct_line_confirmed":true,"plan_sha256":compiled.digest,
            "download_receipt_sha256":"c".repeat(64),"expires_at_utc_seconds":now+240});
        if before {
            let map = input.as_object_mut().unwrap();
            map.remove("download_receipt_sha256");
            map.remove("writer_retired");
            input["schema"] = json!(2);
            input["before_image_sha256"] = json!(compiled.before_pin);
            input["exclusive_commissioning_confirmed"] = json!(true);
        } else {
            let writer = seal_writer(&mut simulated_writer(compiled, gateway, now));
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(directory.path().join(WRITER))
                .unwrap();
            file.write_all(&writer).unwrap();
            file.sync_all().unwrap();
            input["schema"] = json!(3);
            input["proposal_sha256"] = json!("a".repeat(64));
            input["download_receipt_sha256"] = json!(hash(&writer));
        }
        let bytes = serde_json::to_vec(&input).unwrap();
        for (name, data) in [
            (INPUT, bytes.as_slice()),
            ("replacement.knxprod", compiled.archive.as_slice()),
        ] {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(directory.path().join(name))
                .unwrap();
            file.write_all(data).unwrap();
            file.sync_all().unwrap();
            assert_eq!(file.metadata().unwrap().mode() & 0o7777, 0o600);
        }
        assert_eq!(directory.path().metadata().unwrap().mode() & 0o7777, 0o700);
        Self {
            directory,
            digest: hash(&bytes),
        }
    }
    fn run(&self, operation: &str) -> (ExitStatus, String) {
        self.run_with(operation, |_| {})
    }
    fn repin_writer(&mut self, bytes: &[u8]) {
        fs::write(self.directory.path().join(WRITER), bytes).unwrap();
        let path = self.directory.path().join(INPUT);
        let mut input: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        input["download_receipt_sha256"] = hash(bytes).into();
        let bytes = serde_json::to_vec(&input).unwrap();
        self.digest = hash(&bytes);
        fs::write(path, bytes).unwrap();
    }
    fn run_with(
        &self,
        operation: &str,
        action: impl FnOnce(&mut OwnedChild),
    ) -> (ExitStatus, String) {
        self.run_pinned(operation, None, action)
    }
    fn check_device(&self, reference: Option<&str>) -> (ExitStatus, String) {
        self.run_pinned("--check-device-readback", reference, |_| {})
    }
    fn run_pinned(
        &self,
        operation: &str,
        reference: Option<&str>,
        action: impl FnOnce(&mut OwnedChild),
    ) -> (ExitStatus, String) {
        let mut command = Command::new(env!("CARGO_BIN_EXE_task180-image-readback"));
        command.arg(operation).arg(&self.digest);
        if let Some(reference) = reference {
            command.arg(reference);
        }
        let mut child = OwnedChild(
            command
                .current_dir(self.directory.path())
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .unwrap(),
        );
        let stdout = child.0.stdout.take().unwrap();
        let (send, receive) = mpsc::sync_channel(1);
        let reader = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            let result = stdout.take(4097).read_to_end(&mut bytes).map(|_| bytes);
            let _ = send.send(result);
        });
        action(&mut child);
        let status = child.exit();
        let stdout = receive
            .recv_timeout(Duration::from_secs(1))
            .expect("owned command stdout did not close")
            .unwrap();
        reader.join().unwrap();
        assert!(stdout.len() <= 4096, "command output exceeded its bound");
        (status, String::from_utf8(stdout).unwrap())
    }
    fn report(&self) -> (Vec<u8>, Value) {
        let path = self.directory.path().join(RECORD);
        let file = File::open(&path).unwrap();
        let metadata = file.metadata().unwrap();
        assert_eq!(metadata.mode() & 0o7777, 0o600);
        assert_eq!(metadata.nlink(), 1);
        assert_eq!(metadata.uid(), nix::unistd::geteuid().as_raw());
        let mut bytes = Vec::new();
        file.take(LIMIT as u64 + 1).read_to_end(&mut bytes).unwrap();
        assert!(bytes.len() <= LIMIT && bytes.last() == Some(&b'\n'));
        let records = bytes
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice::<Value>(line).unwrap())
            .collect::<Vec<_>>();
        assert_eq!(records.len(), 2);
        assert_eq!(records[0]["event"], "intent");
        assert_eq!(records[1]["event"], "terminal");
        for record in &records {
            assert_eq!(record["scope"]["input_sha256"], self.digest);
        }
        let terminal = records.into_iter().nth(1).unwrap();
        assert_eq!(terminal["physical_success"], false);
        assert_eq!(terminal["download_verified"], false);
        (bytes, terminal)
    }
}

#[test]
fn postcheck_command_matches_compiled_image_and_refuses_rerun() {
    let compiled = compiled();
    let (_peer, gateway) = start_peer(Some(&compiled.image));
    let selected = Observation::new(&compiled, gateway);
    assert_eq!(selected.run("--check-readback").0.code(), Some(0));
    assert!(!selected.directory.path().join(RECORD).exists());
    let (status, stdout) = selected.run("--readback-after");
    assert_eq!(status.code(), Some(0));
    let (bytes, terminal) = selected.report();
    assert_eq!(terminal["outcome"], "matching_after");
    assert_eq!(terminal["verified_match"], true);
    assert_eq!(terminal["plan_sha256"], compiled.digest);
    assert_eq!(
        terminal["observed_image_sha256"],
        terminal["planned_image_sha256"]
    );
    assert_complete_sections(&terminal);
    let receipt = hash(&bytes);
    assert!(stdout.contains(&receipt));
    let path = selected.directory.path().join(RECORD);
    let before = fs::symlink_metadata(&path).unwrap();
    let (status, stdout) = selected.run("--readback-after");
    assert_eq!(status.code(), Some(1));
    assert!(!stdout.contains(&receipt));
    assert_eq!(fs::read(&path).unwrap(), bytes);
    let after = fs::symlink_metadata(&path).unwrap();
    assert_eq!((before.dev(), before.ino()), (after.dev(), after.ino()));
}

fn assert_complete_sections(terminal: &Value) {
    let sections = terminal["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 13);
    let expected = [
        (0x4000, 1),
        (0x4003, 2),
        (0x4201, 3),
        (0x4400, 96),
        (0x4460, 96),
        (0x44c0, 96),
        (0x4520, 76),
        (0x456c, 96),
        (0x45cc, 96),
        (0x462c, 96),
        (0x468c, 96),
        (0x46ec, 96),
        (0x474c, 18),
    ];
    for (section, (base, length)) in sections.iter().zip(expected) {
        assert_eq!(section["base"], base);
        assert_eq!(section["length"], length);
        assert_eq!(section["actual_length"], length);
        assert_eq!(section["device_close"], true);
        assert_eq!(section["gateway_close"], true);
        assert!(section["error"].is_null());
        assert!(section.get("data").is_none());
    }
}

#[test]
fn postcheck_command_one_changed_byte_is_different_with_complete_closure() {
    let compiled = compiled();
    let mut changed = compiled.image.clone();
    *changed.last_mut().unwrap() ^= 1;
    let (_peer, gateway) = start_peer(Some(&changed));
    let selected = Observation::new(&compiled, gateway);
    let (status, stdout) = selected.run("--readback-after");
    assert_eq!(status.code(), Some(1));
    let (bytes, terminal) = selected.report();
    assert_eq!(terminal["outcome"], "different_after");
    assert_eq!(terminal["verified_match"], false);
    assert_eq!(terminal["plan_sha256"], compiled.digest);
    assert_ne!(
        terminal["observed_image_sha256"],
        terminal["planned_image_sha256"]
    );
    assert_complete_sections(&terminal);
    assert!(!stdout.contains(&hash(&bytes)));
}

#[test]
fn postcheck_command_wrong_serial_stops_before_memory_and_records_closure() {
    let compiled = compiled();
    let (_peer, gateway) = start_peer(None);
    let selected = Observation::new(&compiled, gateway);
    let (status, stdout) = selected.run("--readback-after");
    assert_eq!(status.code(), Some(1));
    let (bytes, terminal) = selected.report();
    assert_eq!(terminal["outcome"], "postcheck.identity");
    assert_eq!(terminal["verified_match"], false);
    let sections = terminal["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0]["actual_length"], 0);
    assert_eq!(sections[0]["device_close"], true);
    assert_eq!(sections[0]["gateway_close"], true);
    assert_eq!(sections[0]["error"], "postcheck.identity");
    assert!(!stdout.contains(&hash(&bytes)));
}

#[test]
fn postcheck_cancelled_in_flight_keeps_the_partial_evidence() {
    cancel_during_setup(false);
}

#[test]
fn before_cancelled_in_flight_keeps_the_partial_evidence() {
    cancel_during_setup(true);
}

fn cancel_during_setup(before: bool) {
    let compiled = compiled();
    // Observe dispatch on an owned, deliberately silent gateway socket.
    // A timer alone cannot tell whether a fast local peer already finished.
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    let std::net::SocketAddr::V4(gateway) = socket.local_addr().unwrap() else {
        unreachable!()
    };
    let selected = Observation::prepare(&compiled, gateway, before);
    let mode = if before {
        "--measure-before"
    } else {
        "--readback-after"
    };
    let (status, stdout) = selected.run_with(mode, |child| {
        assert!(socket.recv_from(&mut [0; 128]).unwrap().0 > 0);
        let first = fs::read(selected.directory.path().join(RECORD)).unwrap();
        assert_eq!(
            serde_json::from_slice::<Value>(&first).unwrap()["event"],
            "intent"
        );
        assert!(child.0.try_wait().unwrap().is_none());
        let pid = nix::unistd::Pid::from_raw(i32::try_from(child.0.id()).unwrap());
        nix::sys::signal::kill(pid, nix::sys::signal::Signal::SIGINT).unwrap();
    });
    assert_eq!(status.code(), Some(1));
    let (_, terminal) = selected.report();
    // No reply to setup. The original failure and separate cancellation
    // must both survive, with no claim that the gateway released a slot.
    assert_eq!(terminal["outcome"], "postcheck.gateway");
    assert_eq!(terminal["cancelled"], true);
    assert_eq!(terminal["verified_match"], false);
    if before {
        assert_eq!(terminal["gateway_close"], false);
        assert!(terminal["device_close"].is_null());
        assert_eq!(terminal["memory_reads"], 0);
        assert_eq!(terminal["baseline_reproduced"], false);
    } else {
        let sections = terminal["sections"].as_array().unwrap();
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0]["gateway_close"], false);
        assert_eq!(sections[0]["actual_length"], 0);
        assert!(sections[0]["device_close"].is_null());
    }
    assert!(terminal.get("observed_image_sha256").is_none());
    assert!(stdout.is_empty());
}

#[test]
fn postcheck_wrong_plan_stops_before_intent_and_contact() {
    let mut compiled = compiled();
    compiled.digest = "f".repeat(64);
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = socket.local_addr().unwrap() else {
        unreachable!()
    };
    let selected = Observation::new(&compiled, gateway);
    for mode in ["--check-readback", "--readback-after"] {
        assert_eq!(selected.run(mode).0.code(), Some(1));
        assert!(!selected.directory.path().join(RECORD).exists());
    }
    socket.set_nonblocking(true).unwrap();
    assert_eq!(
        socket.recv_from(&mut [0; 1]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn postcheck_rejects_untrusted_writer_transfer_before_intent_or_contact() {
    let compiled = compiled();
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = socket.local_addr().unwrap() else {
        unreachable!()
    };
    socket.set_nonblocking(true).unwrap();
    for case in [
        "tampered",
        "missing_outcome",
        "wrong_plan",
        "wrong_gateway",
        "uncertain_close",
        "filing_refusal",
        "duplicate_key",
        "missing_lf",
        "permissions",
        "short_restart",
        "wrong_memory",
        "matching_before",
        "missing_comparison",
        "wrong_result",
        "legacy_schema",
    ] {
        let mut selected = Observation::new(&compiled, gateway);
        let path = selected.directory.path().join(WRITER);
        let original = fs::read(&path).unwrap();
        let mut rows: Vec<Value> = original
            .split(|b| *b == b'\n')
            .filter(|row| !row.is_empty())
            .map(|row| serde_json::from_slice(row).unwrap())
            .collect();
        let terminal = rows.len() - 1;
        match case {
            "missing_outcome" => { rows.remove(2); },
            "wrong_plan" => rows[terminal]["plan_sha256"] = "f".repeat(64).into(),
            "wrong_gateway" => rows[terminal]["observed_gateway"] = "127.0.0.1:1".into(),
            "uncertain_close" => rows[terminal]["sessions"][0]["device_close"] = false.into(),
            "filing_refusal" => rows.push(json!({"kind":"device_rehearsal_filing_refusal.v1","proposal_sha256":"a".repeat(64),"at_utc_seconds":rows[terminal]["at_utc_seconds"],"result":"download_link.expired","quarantine":true,"physical_success":false})),
            "short_restart" => {
                let row = rows.iter_mut().find(|r| r["kind"] == "outcome" && r["index"] == 50).unwrap();
                row["evidence"]["seconds"] = 5.into();
            }
            "wrong_memory" => {
                let row = rows.iter_mut().find(|r| r["evidence"]["type"] == "memory").unwrap();
                row["evidence"]["data"]["sha256"] = "e".repeat(64).into();
            }
            "matching_before" => {
                let row = rows.iter_mut().find(|r| r["kind"] == "before_confirmed").unwrap();
                row["observed_image_sha256"] = compiled.after_pin.clone().into();
            }
            "missing_comparison" => rows.retain(|r| r["kind"] != "independent_readback"),
            "wrong_result" => rows[terminal]["result"] = "download_link.readback".into(),
            _ => {},
        }
        // Structural attacks retain both the exact-prefix and whole-file
        // digest, so a reader must inspect the evidence instead of its hash.
        let mut bytes = seal_writer(&mut rows);
        if case == "duplicate_key" {
            let terminal = rows.len() - 1;
            let prefix = String::from_utf8(encode_rows(&rows[..terminal]))
                .unwrap()
                .replacen("\"schema\":2", "\"schema\":2,\"schema\":2", 1)
                .into_bytes();
            rows[terminal]["journal_prefix_sha256"] = hash(&prefix).into();
            bytes = prefix;
            bytes.extend_from_slice(&encode_rows(&rows[terminal..]));
        } else if case == "missing_lf" {
            assert_eq!(bytes.pop(), Some(b'\n'));
        }
        if case == "tampered" {
            bytes[0] ^= 1;
            fs::write(&path, &bytes).unwrap(); // Keep the separately pinned digest unchanged.
        } else {
            selected.repin_writer(&bytes);
        }
        if case == "permissions" {
            fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        } else if case == "legacy_schema" {
            let path = selected.directory.path().join(INPUT);
            let mut input: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            input["schema"] = 1.into();
            input.as_object_mut().unwrap().remove("proposal_sha256");
            let bytes = serde_json::to_vec(&input).unwrap();
            selected.digest = hash(&bytes);
            fs::write(path, bytes).unwrap();
        }
        let retained = fs::read(&path).unwrap();
        for mode in ["--check-readback", "--readback-after"] {
            let (status, stdout) = selected.run(mode);
            assert_eq!(status.code(), Some(1), "{case}");
            assert!(stdout.is_empty(), "{case}");
            assert!(!selected.directory.path().join(RECORD).exists(), "{case}");
            assert_eq!(fs::read(&path).unwrap(), retained, "{case}");
            assert_eq!(
                socket.recv_from(&mut [0; 1]).unwrap_err().kind(),
                std::io::ErrorKind::WouldBlock,
                "{case}"
            );
        }
    }
}

#[test]
fn device_format_reader_checks_exact_transcript_and_separate_pin_offline_only() {
    let running = compiled();
    let stopped = compiled_control(true);
    // Explicitly synthetic private route. No peer is started and the only
    // executable mode below is the offline --check-device-readback command.
    let gateway = "172.31.193.9:3671".parse().unwrap();
    for case in [
        "exact",
        "kind",
        "route",
        "proposal",
        "before",
        "matching_before",
        "closure",
        "time",
        "missing_measurement",
        "stopped_exact",
        "stopped_extended",
        "stopped_over_limit",
        "stopped_missing_confirmation",
        "stopped_crossed_confirmation",
        "stopped_echo_as_confirmation",
        "stopped_wrong_read",
        "stopped_wrong_write",
        "running_wrong_write",
        "reserve",
        "too_late_to_begin",
        "inconsistent_start",
        "refusal",
        "missing_pin",
        "wrong_pin",
        "stale_pin",
    ] {
        let compiled = if case.starts_with("stopped_") {
            &stopped
        } else {
            &running
        };
        let mut selected = Observation::new(compiled, gateway);
        let root = selected.directory.path();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let mut rows = simulated_writer(compiled, gateway, now);
        let terminal = rows.len() - 1;
        rows[terminal]["kind"] = "device_writer_terminal.v1".into();
        rows[terminal]["locked_before_ns"] = json!(12_533_000_000_u64);
        rows[terminal]["dispatch_reserve_seconds"] = 96.into();
        let input_path = root.join(INPUT);
        let mut input: Value = serde_json::from_slice(&fs::read(&input_path).unwrap()).unwrap();
        input["schema"] = 4.into();
        input["exclusive_commissioning_confirmed"] = true.into();
        input["before_image_sha256"] = compiled.before_pin.clone().into();
        assert_eq!(input["writer_retired"], true);
        match case {
            "stopped_extended" => rows[0]["expires_at_utc_seconds"] = json!(now+170),
            "stopped_over_limit" => rows[0]["expires_at_utc_seconds"] = json!(now+186),
            "stopped_missing_confirmation" | "stopped_crossed_confirmation" | "stopped_echo_as_confirmation" => {
                let row=rows.iter_mut().find(|r| r["kind"]=="attempted" && r["index"]==17).unwrap();
                match case {
                    "stopped_missing_confirmation" => {row.as_object_mut().unwrap().remove("control_confirmation");}
                    "stopped_crossed_confirmation" => row["control_confirmation"]["sha256"]=hash(&[4]).into(),
                    _ => row["control_confirmation"]=stopped.outcomes[16].clone(),
                }
            }
            "stopped_wrong_read" | "stopped_wrong_write" | "running_wrong_write" => {
                let index = if case == "stopped_wrong_read" { 15 } else { 16 };
                let other = if case.starts_with("stopped_") { &running } else { &stopped };
                let row = rows.iter_mut().find(|r| r["kind"]=="outcome" && r["index"]==index).unwrap();
                row["evidence"] = other.outcomes[index].clone();
            }
            "kind" => {
                rows[terminal]["kind"] = "device_rehearsal_terminal.v1".into();
                let map = rows[terminal].as_object_mut().unwrap();
                map.remove("locked_before_ns");
                map.remove("dispatch_reserve_seconds");
            }
            "route" => rows[terminal]["observed_gateway"] = "172.31.193.10:3671".into(),
            "proposal" => input["proposal_sha256"] = "b".repeat(64).into(),
            "before" => input["before_image_sha256"] = "e".repeat(64).into(),
            "matching_before" => {
                input["before_image_sha256"] = compiled.after_pin.clone().into();
                let before = rows.iter_mut().find(|row| row["kind"] == "before_confirmed").unwrap();
                before["observed_image_sha256"] = compiled.after_pin.clone().into();
            }
            "closure" => rows[terminal]["sessions"][1]["gateway_close"] = false.into(),
            "time" => rows[terminal]["at_utc_seconds"] = rows[0]["expires_at_utc_seconds"].clone(),
            "missing_measurement" => {
                rows[terminal].as_object_mut().unwrap().remove("locked_before_ns");
            }
            "reserve" => rows[terminal]["dispatch_reserve_seconds"] = 95.into(),
            "too_late_to_begin" => rows[0]["expires_at_utc_seconds"] = json!(now+81),
            "inconsistent_start" => {
                rows[terminal]["locked_before_ns"] = json!(16_000_000_000_u64);
                rows[terminal]["dispatch_reserve_seconds"] = 105.into();
            }
            "refusal" => rows.push(json!({"kind":"device_writer_filing_refusal.v1","proposal_sha256":"a".repeat(64),"at_utc_seconds":now-5,"result":"download_link.expired","quarantine":true,"physical_success":false})),
            _ => {},
        }
        // Recompute both hashes so the reader has to check the evidence
        // relationships inside the candidate journal.
        rows[terminal]["journal_prefix_sha256"] = hash(&encode_rows(&rows[..terminal])).into();
        let mut writer = encode_rows(&rows);
        let original_pin = hash(&writer);
        if case == "stale_pin" {
            // Keep the external reference to the exact prior bytes while
            // substituting an otherwise valid, freshly pinned transcript.
            rows[terminal]["assertion_sha256"] = "c".repeat(64).into();
            writer = encode_rows(&rows);
        }
        input["download_receipt_sha256"] = hash(&writer).into();
        let input_bytes = serde_json::to_vec(&input).unwrap();
        fs::write(&input_path, &input_bytes).unwrap();
        fs::write(root.join(WRITER), &writer).unwrap();
        selected.digest = hash(&input_bytes);
        assert_eq!(
            fs::metadata(root.join(WRITER)).unwrap().mode() & 0o7777,
            0o600
        );
        let reference = if case == "wrong_pin" {
            "f".repeat(64)
        } else {
            original_pin
        };
        let reference = (case != "missing_pin").then_some(reference.as_str());
        let (status, stdout) = selected.check_device(reference);
        assert_eq!(
            status.code(),
            Some(
                if matches!(case, "exact" | "stopped_exact" | "stopped_extended") {
                    0
                } else {
                    1
                }
            ),
            "{case}"
        );
        if matches!(case, "exact" | "stopped_exact" | "stopped_extended") {
            assert_eq!(
                stdout.trim(),
                "postcheck.offline: Local inputs matched. No tunnel opened."
            );
        } else {
            assert!(stdout.is_empty(), "{case}");
        }
        assert!(
            !root.join(RECORD).exists(),
            "offline check must not reserve an observation"
        );
        assert_eq!(fs::read(&input_path).unwrap(), input_bytes, "{case}");
        assert_eq!(fs::read(root.join(WRITER)).unwrap(), writer, "{case}");
        assert_eq!(
            fs::read(root.join("replacement.knxprod")).unwrap(),
            compiled.archive
        );
        assert_eq!(fs::read_dir(root).unwrap().count(), 3);
    }
}

#[test]
fn before_continuous_baseline_requires_exact_different_image_and_clean_closure() {
    let compiled = compiled();
    let mut changed = compiled.baseline.clone();
    changed[4] ^= 1;
    for (image, raw, expected) in [
        (&compiled.baseline, "different_before", true),
        (&compiled.image, "already_matching_before", false),
        (&changed, "different_before", false),
    ] {
        let (_peer, gateway) = start_peer(Some(image));
        let selected = Observation::prepare(&compiled, gateway, true);
        assert_eq!(selected.run("--check-before").0.code(), Some(0));
        assert!(!selected.directory.path().join(RECORD).exists());
        let (status, stdout) = selected.run("--measure-before");
        let (bytes, terminal) = selected.report();
        assert_eq!(terminal["outcome"], raw);
        assert_eq!(status.code(), Some(if expected { 0 } else { 1 }));
        assert_eq!(terminal["scope"]["purpose"], "continuous_before");
        assert_eq!(terminal["baseline_reproduced"], expected);
        assert_eq!(terminal["verified_match"], false);
        assert_eq!(terminal["authorization_attempted"], false);
        assert_eq!(terminal["write_timing_qualified"], false);
        assert_eq!(
            terminal["observed_image_sha256"] == compiled.before_pin,
            expected
        );
        assert_eq!(terminal["device_close"], true);
        assert_eq!(terminal["gateway_close"], true);
        assert_eq!(terminal["memory_reads"], 76);
        assert_eq!(terminal["successful_memory_reads"], 76);
        let rows = terminal["sections"].as_array().unwrap();
        assert_eq!(rows.len(), 5);
        for (row, (base, len)) in rows.iter().zip(SPANS) {
            assert_eq!(row["base"], base);
            assert_eq!(row["actual_length"], len);
            assert_eq!(row["length"], len);
            assert!(row.get("data").is_none());
        }
        let timing = &terminal["timing"];
        assert!(
            timing["first_memory_started_ms"].as_u64().unwrap()
                <= timing["last_memory_finished_ms"].as_u64().unwrap()
        );
        assert!(
            timing["last_memory_finished_ms"].as_u64().unwrap()
                <= terminal["elapsed_ms"].as_u64().unwrap()
        );
        assert!(timing["slowest_successful_request_ms"].is_number());
        if expected {
            assert_eq!(
                stdout.trim(),
                format!("measurement_sha256={}", hash(&bytes))
            );
            assert_eq!(selected.run("--measure-before").0.code(), Some(1));
            assert_eq!(
                fs::read(selected.directory.path().join(RECORD)).unwrap(),
                bytes
            );
        } else {
            assert!(stdout.is_empty());
        }
    }
}

#[test]
fn before_and_after_cannot_share_a_selection_or_start_each_other() {
    let compiled = compiled();
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let std::net::SocketAddr::V4(gateway) = socket.local_addr().unwrap() else {
        unreachable!()
    };
    for (before, modes) in [
        (true, ["--check-readback", "--readback-after"]),
        (false, ["--check-before", "--measure-before"]),
    ] {
        let selected = Observation::prepare(&compiled, gateway, before);
        for mode in modes {
            assert_eq!(selected.run(mode).0.code(), Some(1));
            assert!(!selected.directory.path().join(RECORD).exists());
        }
    }
    socket.set_nonblocking(true).unwrap();
    assert_eq!(
        socket.recv_from(&mut [0; 1]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
}

#[test]
fn before_wrong_identity_leaves_no_comparison_or_measurement_digest() {
    let compiled = compiled();
    let (_peer, gateway) = start_peer(None);
    let selected = Observation::prepare(&compiled, gateway, true);
    let (status, stdout) = selected.run("--measure-before");
    assert_eq!(status.code(), Some(1));
    assert!(stdout.is_empty());
    let (_, terminal) = selected.report();
    assert_eq!(terminal["outcome"], "postcheck.identity");
    assert_eq!(terminal["device_close"], true);
    assert_eq!(terminal["gateway_close"], true);
    assert_eq!(terminal["memory_reads"], 0);
    assert_eq!(terminal["baseline_reproduced"], false);
    assert!(terminal.get("observed_image_sha256").is_none());
}
