// SPDX-License-Identifier: Apache-2.0
//! One optional passive observation after independent writer retirement.
//! Default and check-only modes establish no tunnel.
mod assessment;
mod evidence;
mod observation_link;
use evidence::{Check, Refused, digest, directory, hash, record, reserve, snapshot, wall};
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
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    io::Write,
    net::SocketAddrV4,
    time::{Duration, Instant},
};
use tokio::signal::unix::{SignalKind, signal};

const INPUT: &str = "switch-observation.json";
const REPORT: &str = "switch-observation.jsonl";
const MAX_INPUT: u64 = 4096;
const MAX_LINE: usize = 16384;
const SETUP: Duration = Duration::from_secs(2);
const CLOSE: Duration = Duration::from_secs(1);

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

enum Action<'a> {
    Check,
    Link(&'a str),
    Observe,
}
fn arguments(args: &[OsString]) -> Check<(Action<'_>, &str)> {
    let [operation, pin, rest @ ..] = args else {
        return Err(Refused);
    };
    let pin = pin.to_str().filter(|s| digest(s)).ok_or(Refused)?;
    let mode = match (operation.to_str(), rest) {
        (Some("--check-observation"), []) => Action::Check,
        (Some("--observe-switches"), []) => Action::Observe,
        (Some("--check-observation-link"), [released]) => Action::Link(
            released
                .to_str()
                .filter(|s| digest(s) && *s != pin)
                .ok_or(Refused)?,
        ),
        _ => return Err(Refused),
    };
    Ok((mode, pin))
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
    match action {
        Action::Check => {
            let _ = writeln!(
                std::io::stdout(),
                "switch_observation.checked: Selection checked offline. No connection was made."
            );
            return Ok(true);
        }
        Action::Link(released) => {
            observation_link::check(&parent, &input, released, now)?;
            if snapshot(&parent)? != bytes {
                return Err(Refused);
            }
            let finished = wall()?;
            if finished < now
                || deadline.saturating_duration_since(Instant::now())
                    <= SETUP + input.window() + CLOSE
            {
                return Err(Refused);
            }
            input.budget(finished)?;
            writeln!(
                std::io::stdout(),
                "switch_observation.linked: Selection and readback agree offline. Current routing and physical effects remain unverified."
            ).map_err(|_| Refused)?;
            return Ok(true);
        }
        Action::Observe => {}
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
    let args: Vec<_> = std::env::args_os().skip(1).take(4).collect();
    if run(&args) != Ok(true) {
        let _ = writeln!(
            std::io::stderr(),
            "switch_observation.inconclusive: No verified observation. Check the private record before any new attempt."
        );
        std::process::exit(1);
    }
}
