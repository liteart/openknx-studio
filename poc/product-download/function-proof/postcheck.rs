// SPDX-License-Identifier: Apache-2.0
//! One independent After observation. No operation, grant or credential input.
#![forbid(unsafe_code)]
mod acquire;
mod evidence;

use evidence::{
    Check, Refused, digest, directory, hash, read_private, record, reserve, snapshot, wall,
};
use knust::protocol::{GroupAddress, IndividualAddress, dpt::DptType};
use knx_selected_product_parser::{
    GLASS_LITE_REGISTERED_SHA256, GlassLiteBinding,
    glass_lite_plan::{Plan, Target, build},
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

fn arguments(args: &[OsString]) -> Check<(bool, &str)> {
    let [mode, pin] = args else {
        return Err(Refused);
    };
    let contact = match mode.to_str() {
        Some("--check-readback") => false,
        Some("--readback-after") => true,
        _ => return Err(Refused),
    };
    Ok((
        contact,
        pin.to_str().filter(|value| digest(value)).ok_or(Refused)?,
    ))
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
    writer_retired: bool,
    direct_line_confirmed: bool,
    plan_sha256: String,
    download_receipt_sha256: String,
    expires_at_utc_seconds: u64,
}
impl Input {
    fn parse(bytes: &[u8], pin: &str) -> Check<Self> {
        if bytes.len() > MAX_INPUT as usize
            || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
            || hash(bytes) != pin
        {
            return Err(Refused);
        }
        let value: Self = serde_json::from_slice(bytes).map_err(|_| Refused)?;
        let ip = value.gateway.ip();
        if value.schema != 1
            || value.secure_required
            || !value.writer_retired
            || !value.direct_line_confirmed
            || !(ip.is_private() || ip.is_loopback())
            || value.gateway.port() == 0
            || matches!(ip.octets()[3], 0 | 255)
            || value.individual[2] == 0
            || value.group == [0; 3]
            || !digest(&value.plan_sha256)
            || !digest(&value.download_receipt_sha256)
            || value.plan_sha256 == value.download_receipt_sha256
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
        let plan = build(archive, target, 3, &binding, cancel).map_err(|_| Refused)?;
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

fn run(args: &[OsString]) -> Check<Option<String>> {
    let (contact, pin) = arguments(args)?;
    let parent = directory()?;
    let bytes = snapshot(&parent)?;
    let input = Input::parse(&bytes, pin)?;
    let start = Instant::now();
    let first = wall()?;
    let deadline = start.checked_add(input.budget(first)?).ok_or(Refused)?;
    let cancel = Arc::new(AtomicBool::new(false));
    let product = archive(&parent)?;
    let (plan, target) = input.compile(&product, &cancel)?;
    let reviewed = plan.review(&input.plan_sha256).map_err(|_| Refused)?;
    let stable = || {
        snapshot(&parent).is_ok_and(|data| data == bytes)
            && archive(&parent).is_ok_and(|data| data == product)
    };
    if !contact {
        if !stable() || wall()? < first || Instant::now() >= deadline {
            return Err(Refused);
        }
        return Ok(None);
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
    let scope = json!({"schema":1,"input_sha256":pin,"plan_sha256":input.plan_sha256,
        "download_receipt_sha256":input.download_receipt_sha256,"expires_at_utc_seconds":input.expires_at_utc_seconds});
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
        acquire::acquire(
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
    let verified =
        ready && unchanged && !cancelled && timely && matches_plan(&result, &input.plan_sha256);
    result["event"] = json!("terminal");
    result["scope"] = scope;
    result["finished_utc_seconds"] = json!(finished.map(|time| time.as_secs()));
    result["stable_inputs"] = json!(unchanged);
    result["cancelled"] = json!(cancelled);
    result["within_deadline"] = json!(timely);
    result["verified_match"] = json!(verified);
    result["physical_success"] = json!(false);
    result["download_verified"] = json!(false);
    let complete = record(&parent, &mut report, &intent, result)?;
    if !verified {
        return Err(Refused);
    }
    Ok(Some(hash(&complete)))
}

fn main() {
    let args = std::env::args_os().skip(1).take(3).collect::<Vec<_>>();
    match run(&args) {
        Ok(Some(pin)) => {
            let _ = writeln!(std::io::stdout(), "readback_sha256={pin}");
        }
        Ok(None) => {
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
        json!({"schema":1,"gateway":"127.0.0.1:3671","individual":[1,1,1],"group":[1,2,3],
        "serial":[0,131,1,2,3,4],"mask":1797,"application":[0,131,0,144,19],
        "secure_required":false,"writer_retired":true,"direct_line_confirmed":true,
        "plan_sha256":"a".repeat(64),"download_receipt_sha256":"b".repeat(64),"expires_at_utc_seconds":500})
    }
    fn parse(value: Value) -> Check<Input> {
        let bytes = serde_json::to_vec(&value).unwrap();
        Input::parse(&bytes, &hash(&bytes))
    }
    #[test]
    fn requires_exact_mode_and_private_pinned_input() {
        assert!(arguments(&[]).is_err());
        let pin = hash(b"test");
        assert!(
            !arguments(&["--check-readback".into(), pin.clone().into()])
                .unwrap()
                .0
        );
        assert!(arguments(&["--readback-after".into(), "0".repeat(64).into()]).is_err());
        assert!(arguments(&["--write".into(), pin.into()]).is_err());
        let bytes = serde_json::to_vec(&valid()).unwrap();
        assert!(Input::parse(&bytes, &hash(b"other")).is_err());
        let dup = valid().to_string().replacen('{', "{\"schema\":1,", 1);
        assert!(Input::parse(dup.as_bytes(), &hash(dup.as_bytes())).is_err());
        for (key, v) in [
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
}
