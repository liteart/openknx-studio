// SPDX-License-Identifier: Apache-2.0
//! Separate continuous Before and sectional After observations. No credentials.
#![forbid(unsafe_code)]
mod acquire;
mod evidence;
mod writer;

use evidence::{
    Check, Refused, digest, directory, hash, read_private, record, reserve, snapshot, wall,
};
use knust::protocol::{GroupAddress, IndividualAddress, dpt::DptType};
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256, GlassLiteBinding,
    glass_lite_plan::{Plan, ReadbackStage, Target, build_pinned},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    ffi::OsString,
    fs::File,
    io::Write,
    net::SocketAddrV4,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use tokio::signal::unix::{SignalKind, signal};

const INPUT: &str = "switch-readback.json";
const REPORT: &str = "switch-readback.jsonl";
const MAX_INPUT: u64 = 4096;
const MAX_LINE: usize = 16384;

#[derive(Clone, Copy)]
enum Purpose<'a> {
    Before,
    Rehearsal,
    // The operator supplies the released digest separately, after retirement.
    // A self-consistent file pair cannot establish that provenance.
    Device { released: &'a str },
}
impl Purpose<'_> {
    fn stage(self) -> ReadbackStage {
        match self {
            Self::Before => ReadbackStage::Before,
            Self::Rehearsal | Self::Device { .. } => ReadbackStage::After,
        }
    }
}

struct Command<'a> {
    contact: bool,
    purpose: Purpose<'a>,
    pin: &'a str,
}

fn arguments(args: &[OsString]) -> Check<Command<'_>> {
    let [mode, pin, rest @ ..] = args else {
        return Err(Refused);
    };
    let pin = pin.to_str().filter(|value| digest(value)).ok_or(Refused)?;
    let (contact, purpose) = match (mode.to_str(), rest) {
        (Some("--check-readback"), []) => (false, Purpose::Rehearsal),
        (Some("--readback-after"), []) => (true, Purpose::Rehearsal),
        (Some("--check-before"), []) => (false, Purpose::Before),
        (Some("--measure-before"), []) => (true, Purpose::Before),
        (Some(command @ ("--check-device-readback" | "--readback-device-after")), [reference]) => {
            let released = reference
                .to_str()
                .filter(|value| digest(value) && *value != pin)
                .ok_or(Refused)?;
            (
                command == "--readback-device-after",
                Purpose::Device { released },
            )
        }
        _ => return Err(Refused),
    };
    Ok(Command {
        contact,
        purpose,
        pin,
    })
}

// An absent field and an explicit null are distinct. A supplied
// phase-specific field must have its exact type, even in the other mode.
fn present<'de, T: Deserialize<'de>, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<T>, D::Error> {
    T::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    schema: u8,
    gateway: SocketAddrV4,
    individual: [u8; 3],
    group: [u8; 3],
    serial: [u8; 6],
    mask: u16,
    application: [u8; 5],
    secure_required: bool,
    #[serde(default, deserialize_with = "present")]
    writer_retired: Option<bool>,
    #[serde(default, deserialize_with = "present")]
    exclusive_commissioning_confirmed: Option<bool>,
    direct_line_confirmed: bool,
    plan_sha256: String,
    #[serde(default, deserialize_with = "present")]
    proposal_sha256: Option<String>,
    #[serde(default, deserialize_with = "present")]
    download_receipt_sha256: Option<String>,
    #[serde(default, deserialize_with = "present")]
    before_image_sha256: Option<String>,
    expires_at_utc_seconds: u64,
}
impl Input {
    fn parse(bytes: &[u8], pin: &str, purpose: Purpose<'_>) -> Check<Self> {
        if bytes.len() > MAX_INPUT as usize
            || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
            || hash(bytes) != pin
        {
            return Err(Refused);
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|_| Refused)?;
        let ip = value.gateway.ip();
        let reference = match (
            purpose,
            value.schema,
            value.writer_retired,
            value.exclusive_commissioning_confirmed,
            value.download_receipt_sha256.as_deref(),
            value.before_image_sha256.as_deref(),
            value.proposal_sha256.as_deref(),
        ) {
            (Purpose::Rehearsal, 3, Some(true), None, Some(receipt), None, Some(proposal))
                if *ip == std::net::Ipv4Addr::LOCALHOST
                    && digest(proposal)
                    && proposal != value.plan_sha256
                    && proposal != receipt =>
            {
                receipt
            }
            (
                Purpose::Device { released },
                4,
                Some(true),
                Some(true),
                Some(receipt),
                Some(image),
                Some(proposal),
            ) if ip.is_private()
                && value.gateway.port() == 3671
                && released == receipt
                && digest(proposal)
                && digest(image)
                && proposal != value.plan_sha256
                && proposal != receipt
                && image != value.plan_sha256
                && image != proposal
                && image != receipt =>
            {
                receipt
            }
            (Purpose::Before, 2, None, Some(true), None, Some(image), None) => image,
            _ => return Err(Refused),
        };
        if value.secure_required
            || !value.direct_line_confirmed
            || !(ip.is_private() || ip.is_loopback())
            || value.gateway.port() == 0
            || matches!(ip.octets()[3], 0 | 255)
            || value.individual[2] == 0
            || value.group == [0; 3]
            || !digest(&value.plan_sha256)
            || !digest(reference)
            || value.plan_sha256 == reference
        {
            return Err(Refused);
        }
        Ok(value)
    }
    fn budget(&self, now: Duration) -> Check<Duration> {
        Duration::from_secs(self.expires_at_utc_seconds)
            .checked_sub(now)
            .filter(|left| *left > Duration::from_secs(90) && *left <= Duration::from_secs(300))
            .ok_or(Refused)
    }
    fn compile(&self, archive: &[u8], cancel: &AtomicBool) -> Check<(Plan, Target)> {
        let [area, line, device] = self.individual;
        let target = Target {
            address: IndividualAddress::try_new(area, line, device)
                .map_err(|_| Refused)?
                .raw(),
            serial: self.serial,
            mask: self.mask,
            application: self.application,
            secure_required: self.secure_required,
        };
        let [main, middle, sub] = self.group;
        let binding = GlassLiteBinding {
            object_ref_id: "M-0083_A-0090-13-D12F_O-0_R-51".into(),
            object_number: 0,
            group_address: GroupAddress::try_new(main, middle, sub).map_err(|_| Refused)?,
            dpt: DptType::Switch,
            secure_required: self.secure_required,
        };
        let plan = build_pinned(archive, target, 3, &binding, cancel, &self.plan_sha256)
            .map_err(|_| Refused)?;
        plan.review(&self.plan_sha256).map_err(|_| Refused)?;
        Ok((plan, target))
    }
}

fn archive(parent: &File) -> Check<Vec<u8>> {
    let bytes = read_private(parent, "replacement.knxprod", 601604)?;
    if hash(&bytes) != GLASS_LITE_REGISTERED_SHA256 {
        return Err(Refused);
    }
    Ok(bytes)
}

fn matches_plan(result: &Value, plan: &str) -> bool {
    result["outcome"] == "matching_after"
        && result["plan_sha256"] == plan
        && result["observed_image_sha256"].as_str().is_some_and(digest)
        && result["planned_image_sha256"] == result["observed_image_sha256"]
        && result["sections"].as_array().is_some_and(|rows| {
            rows.len() == 13
                && rows.iter().all(|row| {
                    row["device_close"] == true
                        && row["gateway_close"] == true
                        && row["error"].is_null()
                        && row["length"]
                            .as_u64()
                            .is_some_and(|len| (1..=96).contains(&len))
                        && row["length"] == row["actual_length"]
                })
        })
}

fn reproduced_before(result: &Value, input: &Input) -> bool {
    result["outcome"] == "different_before"
        && result["plan_sha256"] == input.plan_sha256
        && result["planned_image_sha256"].as_str().is_some_and(digest)
        && result["observed_image_sha256"] != result["planned_image_sha256"]
        && input
            .before_image_sha256
            .as_deref()
            .is_some_and(|pin| result["observed_image_sha256"] == pin)
        && result["device_close"] == true
        && result["gateway_close"] == true
        && result["memory_reads"] == 76
        && result["successful_memory_reads"] == 76
        && result["sections"].as_array().is_some_and(|rows| {
            rows.len() == 5
                && rows
                    .iter()
                    .zip([1, 2, 3, 364, 498])
                    .all(|(row, length)| row["length"] == length && row["actual_length"] == length)
        })
}

enum Outcome {
    Offline,
    Measurement(String),
    Readback(String),
}

fn run(args: &[OsString]) -> Check<Outcome> {
    let Command {
        contact,
        purpose,
        pin,
    } = arguments(args)?;
    let stage = purpose.stage();
    let parent = directory()?;
    let bytes = snapshot(&parent)?;
    let input = Input::parse(&bytes, pin, purpose)?;
    let start = Instant::now();
    let first = wall()?;
    let deadline = start.checked_add(input.budget(first)?).ok_or(Refused)?;
    let cancel = Arc::new(AtomicBool::new(false));
    let product = archive(&parent)?;
    let (plan, target) = input.compile(&product, &cancel)?;
    let reviewed = plan.review(&input.plan_sha256).map_err(|_| Refused)?;
    let writer = match stage {
        ReadbackStage::Before => None,
        ReadbackStage::After => Some(writer::verify(
            &parent,
            &input,
            &reviewed,
            target,
            first.as_secs(),
        )?),
    };
    let stable = || {
        snapshot(&parent).is_ok_and(|data| data == bytes)
            && archive(&parent).is_ok_and(|data| data == product)
            && writer
                .as_ref()
                .is_none_or(|verified| verified.stable(&parent))
    };
    if !contact {
        let now = wall()?;
        if !stable() || now < first || input.budget(now).is_err() || Instant::now() >= deadline {
            return Err(Refused);
        }
        return Ok(Outcome::Offline);
    }
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| Refused)?;
    let (mut interrupt, mut terminate) = rt
        .block_on(async {
            Ok::<_, std::io::Error>((
                signal(SignalKind::interrupt())?,
                signal(SignalKind::terminate())?,
            ))
        })
        .map_err(|_| Refused)?;
    let requested = cancel.clone();
    rt.spawn(async move {
        tokio::select! {_ = interrupt.recv()=>{},_ = terminate.recv()=>{}}
        requested.store(true, Ordering::Release);
    });
    let mut report = reserve(&parent)?;
    let mut scope = json!({"schema":input.schema,"input_sha256":pin,"plan_sha256":input.plan_sha256,
        "expires_at_utc_seconds":input.expires_at_utc_seconds});
    match stage {
        ReadbackStage::Before => {
            scope["purpose"] = json!("continuous_before");
            scope["before_image_sha256"] = json!(input.before_image_sha256);
        }
        ReadbackStage::After => {
            scope["purpose"] = json!("sectional_after");
            let verified = writer.as_ref().ok_or(Refused)?;
            scope["download_receipt_sha256"] = json!(input.download_receipt_sha256);
            scope["proposal_sha256"] = json!(input.proposal_sha256);
            verified.record_scope(&mut scope);
            if input.schema == 4 {
                scope["before_image_sha256"] = json!(input.before_image_sha256);
            }
        }
    }
    let intent = record(
        &parent,
        &mut report,
        &[],
        json!({"event":"intent","scope":scope,"started_utc_seconds":first.as_secs()}),
    )?;
    rt.block_on(tokio::task::yield_now());
    let ready = stable()
        && wall().is_ok_and(|now| now >= first && input.budget(now).is_ok())
        && deadline.saturating_duration_since(Instant::now()) > Duration::from_secs(90);
    let mut result = if ready {
        let observe = match stage {
            ReadbackStage::Before => acquire::measure_before,
            ReadbackStage::After => acquire::acquire,
        };
        observe(
            &rt,
            input.gateway,
            target,
            &reviewed,
            deadline,
            input.expires_at_utc_seconds,
            &cancel,
        )
    } else {
        json!({"outcome":"postcheck.preflight","sections":[]})
    };
    let unchanged = stable();
    rt.block_on(tokio::task::yield_now());
    let cancelled = cancel.load(Ordering::Acquire);
    let finished = wall().ok();
    let timely = Instant::now() < deadline
        && finished.is_some_and(|now| now >= first && now.as_secs() < input.expires_at_utc_seconds);
    let verified = ready
        && unchanged
        && !cancelled
        && timely
        && match stage {
            ReadbackStage::After => {
                matches_plan(&result, &input.plan_sha256)
                    && writer
                        .as_ref()
                        .is_some_and(|prior| result["observed_image_sha256"] == prior.image)
            }
            ReadbackStage::Before => reproduced_before(&result, &input),
        };
    result["event"] = json!("terminal");
    result["scope"] = scope;
    result["finished_utc_seconds"] = json!(finished.map(|time| time.as_secs()));
    result["stable_inputs"] = json!(unchanged);
    result["cancelled"] = json!(cancelled);
    result["within_deadline"] = json!(timely);
    result["verified_match"] = json!(stage == ReadbackStage::After && verified);
    if stage == ReadbackStage::Before {
        result["baseline_reproduced"] = json!(verified);
        result["write_timing_qualified"] = json!(false);
        result["authorization_attempted"] = json!(false);
    }
    result["physical_success"] = json!(false);
    result["download_verified"] = json!(false);
    let complete = record(&parent, &mut report, &intent, result)?;
    let filed_unchanged = stable();
    // Signal handlers use this current-thread runtime. Poll them again
    // after synchronous filing and descriptor checks, before release.
    rt.block_on(tokio::task::yield_now());
    if !verified
        || !filed_unchanged
        || Instant::now() >= deadline
        || !wall().is_ok_and(|now| {
            finished.is_some_and(|end| now >= end) && now.as_secs() < input.expires_at_utc_seconds
        })
        || cancel.load(Ordering::Acquire)
    {
        return Err(Refused);
    }
    Ok(match stage {
        ReadbackStage::Before => Outcome::Measurement(hash(&complete)),
        ReadbackStage::After => Outcome::Readback(hash(&complete)),
    })
}

fn main() {
    let args = std::env::args_os().skip(1).take(4).collect::<Vec<_>>();
    match run(&args) {
        Ok(Outcome::Measurement(pin)) => {
            let _ = writeln!(std::io::stdout(), "measurement_sha256={pin}");
        }
        Ok(Outcome::Readback(pin)) => {
            let _ = writeln!(std::io::stdout(), "readback_sha256={pin}");
        }
        Ok(Outcome::Offline) => {
            let _ = writeln!(
                std::io::stdout(),
                "postcheck.offline: Local inputs matched. No tunnel opened."
            );
        }
        Err(_) => {
            let _ = writeln!(
                std::io::stderr(),
                "postcheck.inconclusive: No verified match. Check private evidence."
            );
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn valid() -> Value {
        json!({"schema":3,"gateway":"127.0.0.1:3671","individual":[1,1,1],"group":[1,2,3],
        "serial":[0,131,1,2,3,4],"mask":1797,"application":[0,131,0,144,19],
        "secure_required":false,"writer_retired":true,"direct_line_confirmed":true,
        "plan_sha256":"a".repeat(64),"download_receipt_sha256":"b".repeat(64),"proposal_sha256":"d".repeat(64),"expires_at_utc_seconds":500})
    }
    fn parse(value: Value) -> Check<Input> {
        let bytes = serde_json::to_vec(&value).unwrap();
        Input::parse(&bytes, &hash(&bytes), Purpose::Rehearsal)
    }
    #[test]
    fn device_after_requires_a_distinct_command_and_two_separate_digests() {
        let selection = hash(b"selection");
        let journal = hash(b"closed writer");
        for mode in ["--check-device-readback", "--readback-device-after"] {
            let values = [
                mode.into(),
                selection.clone().into(),
                journal.clone().into(),
            ];
            assert_eq!(
                arguments(&values).unwrap().contact,
                mode == "--readback-device-after"
            );
            assert!(arguments(&values[..2]).is_err());
            assert!(
                arguments(&[
                    mode.into(),
                    selection.clone().into(),
                    selection.clone().into()
                ])
                .is_err()
            );
            assert!(
                arguments(&[mode.into(), selection.clone().into(), "0".repeat(64).into()]).is_err()
            );
            let mut extra = values.to_vec();
            extra.push("other".into());
            assert!(arguments(&extra).is_err());
        }
        for mode in [
            "--check-before",
            "--measure-before",
            "--check-readback",
            "--readback-after",
        ] {
            assert!(
                arguments(&[
                    mode.into(),
                    selection.clone().into(),
                    journal.clone().into()
                ])
                .is_err()
            );
        }
    }
    #[test]
    fn independent_device_reader_requires_the_matching_closed_writer_and_before() {
        let mut selected = valid();
        selected["schema"] = json!(4);
        selected["gateway"] = json!("10.40.7.21:3671");
        selected["before_image_sha256"] = json!("c".repeat(64));
        selected["exclusive_commissioning_confirmed"] = json!(true);
        let received = "b".repeat(64);
        let check = |input: &Value, released: &str| {
            let bytes = serde_json::to_vec(input).unwrap();
            Input::parse(&bytes, &hash(&bytes), Purpose::Device { released })
        };
        assert!(check(&selected, &received).is_ok());
        assert!(check(&selected, &"4".repeat(64)).is_err());
        assert!(check(&valid(), &received).is_err());
        assert!(parse(selected.clone()).is_err());
        let bytes = serde_json::to_vec(&selected).unwrap();
        assert!(Input::parse(&bytes, &hash(&bytes), Purpose::Before).is_err());
        for (field, value) in [
            ("gateway", json!("127.0.0.1:3671")),
            ("gateway", json!("10.40.7.21:3672")),
            ("gateway", json!("192.0.2.5:3671")),
            ("gateway", json!("10.40.7.255:3671")),
            ("secure_required", json!(true)),
            ("direct_line_confirmed", json!(false)),
            ("exclusive_commissioning_confirmed", json!(false)),
            ("writer_retired", json!(false)),
            ("schema", json!(3)),
            ("before_image_sha256", json!("a".repeat(64))),
            ("before_image_sha256", json!("b".repeat(64))),
            ("before_image_sha256", json!("d".repeat(64))),
            ("download_receipt_sha256", json!("c".repeat(64))),
            ("proposal_sha256", json!("a".repeat(64))),
            ("proposal_sha256", json!("b".repeat(64))),
            ("proposal_sha256", json!("C".repeat(64))),
            ("before_image_sha256", json!("0".repeat(64))),
            ("secret", Value::Null),
        ] {
            let mut changed = selected.clone();
            changed[field] = value;
            assert!(check(&changed, &received).is_err(), "{field}");
        }
        for name in selected.as_object().unwrap().keys() {
            let mut changed = selected.clone();
            changed.as_object_mut().unwrap().remove(name);
            assert!(check(&changed, &received).is_err(), "missing {name}");
            changed[name] = Value::Null;
            assert!(check(&changed, &received).is_err(), "null {name}");
        }
    }

    #[test]
    fn requires_exact_mode_and_private_pinned_input() {
        assert!(arguments(&[]).is_err());
        let pin = hash(b"test");
        assert!(
            !arguments(&["--check-readback".into(), pin.clone().into()])
                .unwrap()
                .contact
        );
        assert!(arguments(&["--readback-after".into(), "0".repeat(64).into()]).is_err());
        assert!(arguments(&["--write".into(), pin.into()]).is_err());
        let bytes = serde_json::to_vec(&valid()).unwrap();
        assert!(Input::parse(&bytes, &hash(b"other"), Purpose::Rehearsal).is_err());
        let dup = valid().to_string().replacen('{', "{\"schema\":1,", 1);
        assert!(Input::parse(dup.as_bytes(), &hash(dup.as_bytes()), Purpose::Rehearsal).is_err());
        for (key, v) in [
            ("schema", json!(1)),
            ("proposal_sha256", Value::Null),
            ("proposal_sha256", json!("b".repeat(64))),
            ("proposal_sha256", json!("a".repeat(64))),
            ("proposal_sha256", json!("0".repeat(64))),
            ("gateway", json!("127.0.0.2:3671")),
            ("gateway", json!("10.18.0.2:3671")),
            ("gateway", json!("8.8.8.8:3671")),
            ("gateway", json!("127.0.0.1:0")),
            ("secure_required", json!(true)),
            ("direct_line_confirmed", json!(false)),
            ("writer_retired", json!(false)),
            ("credential", json!("rejected")),
            ("offset", json!(1)),
            ("download_receipt_sha256", json!("0".repeat(64))),
            ("plan_sha256", json!("b".repeat(64))),
            ("individual", json!([1, 1, 0])),
            ("group", json!([0, 0, 0])),
        ] {
            let mut value = valid();
            value[key] = v;
            assert!(parse(value).is_err(), "{key}");
        }
    }
    #[test]
    fn no_extension_or_short_lifetime() {
        let input = parse(valid()).unwrap();
        for seconds in [199, 410, 500, 501] {
            assert!(input.budget(Duration::from_secs(seconds)).is_err());
        }
        for seconds in [200, 409] {
            assert!(input.budget(Duration::from_secs(seconds)).is_ok());
        }
    }

    #[test]
    fn strict_before_references_are_not_after_receipts() {
        let parse_before = |value: &Value| {
            let bytes = serde_json::to_vec(value).unwrap();
            Input::parse(&bytes, &hash(&bytes), Purpose::Before)
        };
        let mut input = valid();
        assert!(parse_before(&input).is_err());
        let map = input.as_object_mut().unwrap();
        map.remove("download_receipt_sha256");
        map.remove("proposal_sha256");
        map.remove("writer_retired");
        input["schema"] = json!(2);
        input["exclusive_commissioning_confirmed"] = json!(true);
        input["before_image_sha256"] = json!("c".repeat(64));
        assert!(parse_before(&input).is_ok());
        assert!(parse(input.clone()).is_err());
        for (key, value) in [
            ("schema", json!(1)),
            ("download_receipt_sha256", Value::Null),
            ("proposal_sha256", json!("d".repeat(64))),
            ("writer_retired", json!(true)),
            ("exclusive_commissioning_confirmed", json!(false)),
            ("secure_required", json!(true)),
            ("before_image_sha256", json!("0".repeat(64))),
            ("before_image_sha256", json!("a".repeat(64))),
            ("before_image_sha256", Value::Null),
            ("offset", json!(1)),
            ("credential", json!(1)),
        ] {
            let mut changed = input.clone();
            changed[key] = value;
            assert!(parse_before(&changed).is_err(), "{key}");
        }
        let mut after = valid();
        after["before_image_sha256"] = Value::Null;
        assert!(parse(after).is_err());
    }
}
