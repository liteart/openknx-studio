// SPDX-License-Identifier: Apache-2.0
//! Offline consistency with a separately released schema-4 reader result.
//! This checks the reader's records, not their provenance or current routing.
use super::{
    Input,
    evidence::{Check, Refused, digest, hash, read_private},
};
use knust::protocol::{GroupAddress, IndividualAddress};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{fs::File, net::SocketAddrV4, time::Duration};

const SELECTION: &str = "switch-readback.json";
const REPORT: &str = "switch-readback.jsonl";
const MAX_SELECTION: u64 = 4096;
const MAX_LINE: usize = 16384;

// Required schema-4 fields only. Direct deserialization rejects duplicate,
// unknown, null and incorrectly typed fields, including identity components.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReadbackSelection {
    schema: u8,
    gateway: SocketAddrV4,
    individual: [u8; 3],
    group: [u8; 3],
    serial: [u8; 6],
    mask: u16,
    application: [u8; 5],
    secure_required: bool,
    writer_retired: bool,
    exclusive_commissioning_confirmed: bool,
    direct_line_confirmed: bool,
    plan_sha256: String,
    proposal_sha256: String,
    download_receipt_sha256: String,
    before_image_sha256: String,
    expires_at_utc_seconds: u64,
}

impl ReadbackSelection {
    fn parse(bytes: &[u8], observation: &Input) -> Check<Self> {
        if bytes.len() > MAX_SELECTION as usize
            || bytes.iter().find(|b| !b.is_ascii_whitespace()) != Some(&b'{')
        {
            return Err(Refused);
        }
        let selected: Self = serde_json::from_slice(bytes).map_err(|_| Refused)?;
        let [area, line, device] = selected.individual;
        IndividualAddress::try_new(area, line, device).map_err(|_| Refused)?;
        let [main, middle, sub] = selected.group;
        GroupAddress::try_new(main, middle, sub).map_err(|_| Refused)?;
        let pins = [
            selected.plan_sha256.as_str(),
            selected.proposal_sha256.as_str(),
            selected.download_receipt_sha256.as_str(),
            selected.before_image_sha256.as_str(),
        ];
        if selected.schema != 4
            || !selected.gateway.ip().is_private()
            || selected.gateway.port() != 3671
            || matches!(selected.gateway.ip().octets()[3], 0 | 255)
            || selected.gateway != observation.gateway
            || selected.individual != observation.command_source
            || selected.group != observation.command_group
            || device == 0
            || selected.group == [0; 3]
            || selected.secure_required
            || !selected.writer_retired
            || !selected.exclusive_commissioning_confirmed
            || !selected.direct_line_confirmed
            // Target::validate in the original Glass Lite plan accepts this
            // exact identity profile. No archive or compiler is linked here.
            || selected.mask != 0x0705
            || selected.application != [0, 0x83, 0, 0x90, 0x13]
            || selected.serial == [0; 6]
            || selected.serial == [0xff; 6]
            || pins.iter().any(|pin| !digest(pin))
            || pins
                .iter()
                .enumerate()
                .any(|(index, pin)| pins[..index].contains(pin))
            || hash(bytes) == selected.download_receipt_sha256
        {
            return Err(Refused);
        }
        Ok(selected)
    }
}

fn equal(actual: &Value, expected: Value) -> Check<()> {
    (*actual == expected).then_some(()).ok_or(Refused)
}

fn pin<'a>(row: &'a Value, field: &str) -> Check<&'a str> {
    row[field].as_str().filter(|pin| digest(pin)).ok_or(Refused)
}

fn lines(bytes: &[u8]) -> Check<[Value; 2]> {
    if bytes.len() > 2 * MAX_LINE {
        return Err(Refused);
    }
    let mut remaining = bytes;
    let mut rows = [Value::Null, Value::Null];
    for row in &mut rows {
        let end = remaining
            .iter()
            .take(MAX_LINE)
            .position(|byte| *byte == b'\n')
            .ok_or(Refused)?;
        let (line, tail) = remaining.split_at(end);
        remaining = &tail[1..];
        *row = serde_json::from_slice(line).map_err(|_| Refused)?;
        // evidence::record serializes a compact Value then exactly one LF.
        // Round trips refuse duplicate keys at any depth and alternate data.
        if !row.is_object() || serde_json::to_vec(row).map_err(|_| Refused)? != line {
            return Err(Refused);
        }
    }
    if !remaining.is_empty() {
        return Err(Refused);
    }
    Ok(rows)
}

fn validate(
    selection: &[u8],
    report: &[u8],
    observation: &Input,
    released: &str,
    now: Duration,
) -> Check<()> {
    if !digest(released) || released != observation.readback_sha256 || hash(report) != released {
        return Err(Refused);
    }
    let selected = ReadbackSelection::parse(selection, observation)?;
    let [intent, terminal] = lines(report)?;
    let started = intent["started_utc_seconds"].as_u64().ok_or(Refused)?;
    let finished = terminal["finished_utc_seconds"].as_u64().ok_or(Refused)?;
    let original_left = selected
        .expires_at_utc_seconds
        .checked_sub(started)
        .ok_or(Refused)?;
    // The producer floors its wall-clock record to seconds. An original
    // budget >90s and <=300s requires a recorded difference in 91..=300.
    // Its completed window need not still be open at this offline check.
    if started == 0
        || !(91..=300).contains(&original_left)
        || finished < started
        || finished >= selected.expires_at_utc_seconds
        || finished > now.as_secs()
    {
        return Err(Refused);
    }
    let recorded = &intent["scope"];
    let assertion = pin(recorded, "assertion_sha256")?;
    let image = pin(recorded, "writer_image_sha256")?;
    if image == selected.before_image_sha256 {
        return Err(Refused);
    }
    let observed_ns = recorded["locked_before_ns"].as_u64().ok_or(Refused)?;
    const SECOND: u64 = 1_000_000_000;
    if !(1..=90 * SECOND).contains(&observed_ns) {
        return Err(Refused);
    }
    // writer::Timing records this exact measurement floor and ceiling.
    // This is only a consistency check of the copied timing fields; the
    // consumer does not read or independently validate the writer journal.
    let stage = observed_ns.max(12_533_000_000).div_ceil(SECOND) + 5 + 2;
    let reserve = 3 * stage + 12 + 5 + 12 + 5 + 2;
    if observed_ns + reserve * SECOND >= 120 * SECOND {
        return Err(Refused);
    }
    let scope = json!({"schema":4,"input_sha256":hash(selection),
        "plan_sha256":selected.plan_sha256,"expires_at_utc_seconds":selected.expires_at_utc_seconds,
        "purpose":"sectional_after","download_receipt_sha256":selected.download_receipt_sha256,
        "proposal_sha256":selected.proposal_sha256,"assertion_sha256":assertion,
        "writer_image_sha256":image,"writer_kind":"device_writer_terminal.v1",
        "locked_before_ns":observed_ns,"dispatch_reserve_seconds":reserve,
        "before_image_sha256":selected.before_image_sha256});
    equal(
        &intent,
        json!({"event":"intent","scope":scope,"started_utc_seconds":started}),
    )?;
    // Exact schedule from acquire::schedule at this source revision. These
    // are reader result shapes, not KNX encodings or a new memory service.
    let sections: Vec<_> = [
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
    ]
    .map(|(base, length)| {
        json!({"base":base,"length":length,"actual_length":length,
            "device_close":true,"gateway_close":true,"error":null})
    })
    .into();
    equal(
        &terminal,
        json!({"event":"terminal","scope":scope,"finished_utc_seconds":finished,
        "outcome":"matching_after","sections":sections,"plan_sha256":selected.plan_sha256,
        "observed_image_sha256":image,"planned_image_sha256":image,
        "stable_inputs":true,"cancelled":false,"within_deadline":true,"verified_match":true,
        "physical_success":false,"download_verified":false}),
    )
}

pub(crate) fn check(parent: &File, selection: &Input, released: &str, now: Duration) -> Check<()> {
    let input = read_private(parent, SELECTION, MAX_SELECTION)?;
    let report = read_private(parent, REPORT, (2 * MAX_LINE) as u64)?;
    validate(&input, &report, selection, released, now)?;
    if read_private(parent, SELECTION, MAX_SELECTION)? != input
        || read_private(parent, REPORT, (2 * MAX_LINE) as u64)? != report
    {
        return Err(Refused);
    }
    Ok(())
}

#[cfg(test)]
#[path = "observation_link_tests.rs"]
mod tests;
