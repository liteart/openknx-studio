// SPDX-License-Identifier: Apache-2.0
//! One optional passive observation after independent writer retirement.
//! Default and check-only modes establish no tunnel.
mod assessment;
#[cfg(test)]
mod observer_tests;

use assessment::{Expected, Selection, SwitchDeclaration, SwitchState};
use knust::{
    protocol::{GroupAddress, IndividualAddress, dpt::DptType},
    transport::{
        Tunnel,
        gateway_disconnect::GatewayDisconnectError,
        passive_group::{
            PassiveGroupError, PassiveGroupLimits, PassiveGroupReport, observe_switch_writes,
        },
    },
};
use nix::{
    fcntl::{OFlag, open, openat},
    sys::stat::Mode,
    unistd::geteuid,
};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    ffi::OsString,
    fs::File,
    io::{Read, Write},
    net::SocketAddrV4,
    os::unix::fs::MetadataExt,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio::signal::unix::{SignalKind, signal};

const INPUT: &str = "switch-observation.json";
const REPORT: &str = "switch-observation.jsonl";
const MAX_INPUT: u64 = 4096;
const MAX_LINE: usize = 16384;
const SETUP: Duration = Duration::from_secs(2);
const CLOSE: Duration = Duration::from_secs(1);

#[derive(Debug, PartialEq, Eq)]
struct Refused;
type Check<T> = Result<T, Refused>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema: u8,
    gateway: SocketAddrV4,
    command_group: [u8; 3],
    feedback_group: [u8; 3],
    command_source: [u8; 3],
    feedback_source: [u8; 3],
    command_dpt: String,
    feedback_dpt: String,
    command_secure_required: bool,
    feedback_secure_required: bool,
    starting_state: bool,
    route_sha256: String,
    readback_sha256: String,
    expires_at_utc_seconds: u64,
    window_ms: u64,
}

fn digest(value: &str) -> bool {
    value.len() == 64
        && value.bytes().any(|b| b != b'0')
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

fn hash(data: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::with_capacity(64);
    for byte in Sha256::digest(data) {
        let _ = write!(encoded, "{byte:02x}");
    }
    encoded
}

enum Action {
    Check,
    Observe,
}
fn arguments(args: &[OsString]) -> Check<(Action, &str)> {
    let [operation, pin] = args else {
        return Err(Refused);
    };
    let pin = pin.to_str().filter(|s| digest(s)).ok_or(Refused)?;
    let mode = match operation.to_str() {
        Some("--check-observation") => Action::Check,
        Some("--observe-switches") => Action::Observe,
        _ => return Err(Refused),
    };
    Ok((mode, pin))
}

fn wall() -> Check<Duration> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| Refused)
}

impl Input {
    fn parse(bytes: &[u8], pin: &str) -> Check<Self> {
        if bytes.len() > MAX_INPUT as usize
            || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
            || hash(bytes) != pin
        {
            return Err(Refused);
        }
        // Direct struct decoding rejects duplicate and unknown fields.
        let input: Self = serde_json::from_slice(bytes).map_err(|_| Refused)?;
        let address = input.gateway.ip();
        if input.schema != 1
            || input.gateway.port() == 0
            || !(address.is_private() || address.is_loopback())
            || input.command_dpt != "1.001"
            || input.feedback_dpt != "1.001"
            || !digest(&input.route_sha256)
            || !digest(&input.readback_sha256)
            || input.route_sha256 == input.readback_sha256
            || !(100..=30000).contains(&input.window_ms)
        {
            return Err(Refused);
        }
        Ok(input)
    }

    fn expectation(&self) -> Check<Expected> {
        let group = |[a, b, c]: [u8; 3]| GroupAddress::try_new(a, b, c).map_err(|_| Refused);
        let source = |[a, b, c]: [u8; 3]| IndividualAddress::try_new(a, b, c).map_err(|_| Refused);
        Expected::new(Selection {
            command_group: group(self.command_group)?,
            feedback_group: group(self.feedback_group)?,
            command_source: source(self.command_source)?,
            feedback_source: source(self.feedback_source)?,
            command: SwitchDeclaration {
                dpt: DptType::Switch,
                secure_required: self.command_secure_required,
            },
            feedback: SwitchDeclaration {
                dpt: DptType::Switch,
                secure_required: self.feedback_secure_required,
            },
            starting_state: if self.starting_state {
                SwitchState::On
            } else {
                SwitchState::Off
            },
        })
        .map_err(|error| {
            let _ = writeln!(
                std::io::stderr(),
                "{}: {}",
                error.key(),
                error.english_fallback()
            );
            Refused
        })
    }

    fn window(&self) -> Duration {
        Duration::from_millis(self.window_ms)
    }
    fn budget(&self, now: Duration) -> Check<Duration> {
        let left = Duration::from_secs(self.expires_at_utc_seconds)
            .checked_sub(now)
            .ok_or(Refused)?;
        if left <= SETUP + self.window() + CLOSE || left > Duration::from_secs(300) {
            return Err(Refused);
        }
        Ok(left)
    }
}

// Inspect the open descriptor, including inherited macOS grants. Follow
// Task-153's native-ID policy without resolving names or reopening paths.
fn private_acl(file: &File) -> Check<()> {
    use exacl::{AclEntryKind, AclOption, getfacl};
    use std::os::fd::AsFd;
    let entries = getfacl(file.as_fd(), Some(AclOption::NATIVE_ID)).map_err(|_| Refused)?;
    if entries.len() > 32
        || entries.iter().any(|entry| {
            entry.allow || !matches!(entry.kind, AclEntryKind::User | AclEntryKind::Group)
        })
    {
        return Err(Refused);
    }
    Ok(())
}

fn directory() -> Check<File> {
    let file = File::from(
        open(
            ".",
            OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC | OFlag::O_DIRECTORY,
            Mode::empty(),
        )
        .map_err(|_| Refused)?,
    );
    check_parent(&file)?;
    Ok(file)
}

fn check_parent(file: &File) -> Check<()> {
    let m = file.metadata().map_err(|_| Refused)?;
    if geteuid().as_raw() == 0
        || !m.is_dir()
        || m.uid() != geteuid().as_raw()
        || m.mode() & 0o7777 != 0o700
    {
        return Err(Refused);
    }
    private_acl(file)
}

fn stamp(file: &File) -> Check<(u64, u64, u64, i64, i64, i64, i64)> {
    let m = file.metadata().map_err(|_| Refused)?;
    if !m.is_file() || m.nlink() != 1 || m.mode() & 0o7777 != 0o600 || m.uid() != geteuid().as_raw()
    {
        return Err(Refused);
    }
    private_acl(file)?;
    Ok((
        m.dev(),
        m.ino(),
        m.len(),
        m.mtime(),
        m.mtime_nsec(),
        m.ctime(),
        m.ctime_nsec(),
    ))
}

fn snapshot(parent: &File) -> Check<Vec<u8>> {
    check_parent(parent)?;
    let file = File::from(
        openat(
            parent,
            INPUT,
            OFlag::O_RDONLY | OFlag::O_NONBLOCK | OFlag::O_NOFOLLOW | OFlag::O_CLOEXEC,
            Mode::empty(),
        )
        .map_err(|_| Refused)?,
    );
    let before = stamp(&file)?;
    if before.2 > MAX_INPUT {
        return Err(Refused);
    }
    let mut bytes = Vec::new();
    (&file)
        .take(MAX_INPUT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| Refused)?;
    if stamp(&file)? != before || bytes.len() as u64 != before.2 {
        return Err(Refused);
    }
    Ok(bytes)
}

fn reserve(parent: &File) -> Check<File> {
    check_parent(parent)?;
    let file = File::from(
        openat(
            parent,
            REPORT,
            OFlag::O_WRONLY
                | OFlag::O_APPEND
                | OFlag::O_CREAT
                | OFlag::O_EXCL
                | OFlag::O_NOFOLLOW
                | OFlag::O_CLOEXEC,
            Mode::S_IRUSR | Mode::S_IWUSR,
        )
        .map_err(|_| Refused)?,
    );
    stamp(&file)?;
    Ok(file)
}

fn record(parent: &File, file: &mut File, prefix: &[u8], record: Value) -> Check<Vec<u8>> {
    let mut line = serde_json::to_vec(&record).map_err(|_| Refused)?;
    line.push(b'\n');
    if line.len() > MAX_LINE || prefix.len() > MAX_LINE {
        return Err(Refused);
    }
    let initial = stamp(file)?;
    let current = |expected: &[u8]| {
        check_parent(parent)?;
        let leaf = File::from(
            openat(
                parent,
                REPORT,
                OFlag::O_RDONLY | OFlag::O_NOFOLLOW | OFlag::O_NONBLOCK | OFlag::O_CLOEXEC,
                Mode::empty(),
            )
            .map_err(|_| Refused)?,
        );
        let before = stamp(&leaf)?;
        let mut bytes = Vec::new();
        (&leaf)
            .take(expected.len() as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|_| Refused)?;
        if bytes != expected || before != stamp(&leaf)? {
            return Err(Refused);
        }
        Ok(before)
    };
    if current(prefix)? != initial {
        return Err(Refused);
    }
    file.write_all(&line)
        .and_then(|_| file.sync_all())
        .and_then(|_| parent.sync_all())
        .map_err(|_| Refused)?;
    let written = stamp(file)?;
    let full = [prefix, line.as_slice()].concat();
    if written.2 != full.len() as u64 || current(&full)? != written {
        return Err(Refused);
    }
    Ok(full)
}

fn status(result: Result<(), &PassiveGroupError>) -> &'static str {
    use PassiveGroupError::*;
    match result {
        Ok(()) => "complete",
        Err(Cancelled) => "cancelled",
        Err(DatagramBudget) => "datagram_budget",
        Err(EventBudget) => "event_budget",
        Err(UnsupportedTunnel) => "unsupported_tunnel",
        Err(Framing) => "framing",
        Err(UnexpectedService) => "unexpected_service",
        Err(SequenceDiscontinuity) => "sequence",
        Err(ConflictingDuplicate) => "conflicting_duplicate",
        Err(Decode(_)) => "decode",
        Err(AckDeadline) => "ack_deadline",
        Err(Transport(_)) => "transport",
    }
}

fn evidence(report: PassiveGroupReport, expected: Expected) -> Value {
    let events:Vec<_>=report.events().iter().map(|event|{
        let value=event.write();
        json!({"source":value.source().to_string(),"group":value.group().to_string(),"value":value.value(),
        "at_ns":event.relative_time().as_nanos(),"repeated":value.repeated_on_medium()})
    }).collect();
    let close = match report.gateway_close() {
        Ok(_) => "confirmed",
        Err(GatewayDisconnectError::NotDispatched(_)) => "not_dispatched",
        Err(GatewayDisconnectError::OutcomeUnknown { .. }) => "unknown",
    };
    let mut output = json!({"observation":status(report.observation()), "gateway_close":close,
        "events":events, "received_datagrams":report.received_datagrams(), "retransmissions":report.retransmissions(),
        "correlated":false});
    match expected.assess(report) {
        Ok(matched) => {
            output["correlated"] = json!(true);
            output["transitions"]=json!(matched.transitions().map(|t|json!({
                "value":t.state()==SwitchState::On,"command_ns":t.command_at().as_nanos(),"feedback_ns":t.feedback_at().as_nanos()
            })));
        }
        Err(error) => {
            output["reason"] = json!(error.key());
            output["fallback"] = json!(error.english_fallback());
        }
    }
    output
}

async fn listen(
    input: &Input,
    expected: Expected,
    limits: PassiveGroupLimits,
    deadline: Instant,
) -> Check<Value> {
    let mut interrupt = signal(SignalKind::interrupt()).map_err(|_| Refused)?;
    let mut terminate = signal(SignalKind::terminate()).map_err(|_| Refused)?;
    let mut tunnel = Tunnel::new_udp_with_timeout(input.gateway.into(), SETUP);
    input.budget(wall()?)?;
    if deadline.saturating_duration_since(Instant::now()) <= SETUP + input.window() + CLOSE {
        return Err(Refused);
    }
    // Never race cancellation against setup or the strict close. A missing
    // setup reply may itself leave a gateway reservation in doubt.
    if tunnel.connect().await.is_err() {
        return Ok(
            json!({"observation":"setup_failed","gateway_close":"unknown","events":[],
             "correlated":false,"received_datagrams":null,"retransmissions":null}),
        );
    }
    // No console or file I/O until the independent close completes.
    let cancelled = async {
        tokio::select! {
            _=interrupt.recv()=>(),
            _=terminate.recv()=>(),
            _=tokio::time::sleep_until((deadline-CLOSE).into())=>(),
        }
    };
    let report = observe_switch_writes(tunnel, expected.groups(), limits, cancelled).await;
    Ok(evidence(report, expected))
}

fn run(args: &[OsString]) -> Check<bool> {
    let (action, pin) = arguments(args)?;
    let parent = directory()?;
    let bytes = snapshot(&parent)?;
    let input = Input::parse(&bytes, pin)?;
    let expected = input.expectation()?;
    let limits = PassiveGroupLimits::new(input.window(), 256, 16, CLOSE).map_err(|_| Refused)?;
    let started = Instant::now();
    let now = wall()?;
    let deadline = started.checked_add(input.budget(now)?).ok_or(Refused)?;
    if matches!(action, Action::Check) {
        let _ = writeln!(
            std::io::stdout(),
            "switch_observation.checked: Selection checked offline. No connection was made."
        );
        return Ok(true);
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Refused)?;
    if std::io::IsTerminal::is_terminal(&std::io::stderr()) {
        let _ = writeln!(
            std::io::stderr(),
            "switch_observation.starting: Connecting for a {} ms observation. No group requests will be sent.",
            input.window_ms
        );
    }
    let mut file = reserve(&parent)?;
    let attempt = record(
        &parent,
        &mut file,
        &[],
        json!({"schema":1,"kind":"attempt","input_sha256":pin,
        "route_sha256":input.route_sha256,"readback_sha256":input.readback_sha256,
        "at_utc_seconds":now.as_secs(),"window_ms": input.window_ms,"physical_success":false}),
    )?;
    let mut result = if snapshot(&parent)? == bytes && wall()? >= now {
        rt.block_on(listen(&input, expected, limits, deadline))
    } else {
        Err(Refused)
    }
    .unwrap_or_else(|_| {
        json!({"observation":"not_started","gateway_close":"not_dispatched",
        "events":[],"correlated":false,"received_datagrams":null,"retransmissions":null})
    });
    let end = wall()?;
    if end < now
        || end.as_secs() >= input.expires_at_utc_seconds
        || Instant::now() >= deadline
        || snapshot(&parent).ok().as_ref() != Some(&bytes)
    {
        result["correlated"] = json!(false);
        result["reason"] = json!("switch_observation.invalidated");
    }
    result["kind"] = json!("terminal");
    result["schema"] = json!(1);
    result["input_sha256"] = json!(pin);
    result["at_utc_seconds"] = json!(end.as_secs());
    result["physical_success"] = json!(false);
    let success = result["correlated"] == true;
    record(&parent, &mut file, &attempt, result)?;
    if success {
        let _ = writeln!(
            std::io::stdout(),
            "switch_observation.correlated: Two indicated transitions matched. Physical effects are unverified."
        );
    }
    Ok(success)
}

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).take(3).collect();
    if run(&args) != Ok(true) {
        let _ = writeln!(
            std::io::stderr(),
            "switch_observation.inconclusive: No verified observation. Check the private record before any new attempt."
        );
        std::process::exit(1);
    }
}
