// SPDX-License-Identifier: Apache-2.0
//! Read-only verification of the exact closed writer transcript.
//! The externally obtained digest is a reference, never an authorization.
use crate::{
    Input,
    evidence::{Check, Refused, digest, hash, read_private},
};
use knx_selected_product_parser::glass_lite_plan::{Event, Reviewed, Step, Target};
use serde_json::{Value, json};
use std::{fs::File, net::Ipv4Addr};

const FILE: &str = "download-steps.jsonl";
const MAX_TOTAL: u64 = 64 * 1024;
const MAX_LINE: usize = 2048;

const REHEARSAL: &str = "device_rehearsal_terminal.v1";
const DEVICE: &str = "device_writer_terminal.v1";

pub(crate) struct Verified {
    bytes: Vec<u8>,
    assertion: String,
    pub(crate) image: String,
    timing: Option<Timing>,
}

impl Verified {
    pub(crate) fn stable(&self, parent: &File) -> bool {
        read_private(parent, FILE, MAX_TOTAL).is_ok_and(|bytes| bytes == self.bytes)
    }

    pub(crate) fn record_scope(&self, scope: &mut Value) {
        scope["assertion_sha256"] = json!(self.assertion);
        scope["writer_image_sha256"] = json!(self.image);
        if let Some(timing) = &self.timing {
            scope["writer_kind"] = json!(DEVICE);
            timing.record(scope);
        } else {
            scope["writer_kind"] = json!(REHEARSAL);
        }
    }
}

// Task-216 bounds the replacement operation separately from authentication.
// This is an evidence ceiling only. Each journal retains its own earlier expiry.
const REPLACEMENT_SECONDS: u64 = 200;

struct Timing {
    observed_ns: u64,
    reserve: u64,
}

// Independently check the Task-190 schedule against the recorded intent
// times. Whole-second timestamps can disprove a claimed reserve, never
// demonstrate a monotonic clock or the duration of an unobserved operation.
impl Timing {
    fn check(
        terminal: &Value,
        expires: u64,
        created: u64,
        unload: u64,
        restart: u64,
    ) -> Check<Self> {
        let observed_ns = terminal["locked_before_ns"].as_u64().ok_or(Refused)?;
        let second = 1_000_000_000;
        if !(1..=90 * second).contains(&observed_ns) {
            return Err(Refused);
        }
        let stage = observed_ns.max(12_533_000_000).div_ceil(second) + 5 + 2;
        let closing = 12 + 5 + 12 + 5 + 2;
        let reserve = 3 * stage + closing;
        // The writer requires strictly more time than the reserve at each
        // boundary. The locked Before also occupies the original session.
        if terminal["dispatch_reserve_seconds"].as_u64() != Some(reserve)
            || observed_ns + reserve * second >= REPLACEMENT_SECONDS * second
            || expires.saturating_sub(created) <= reserve
            || expires.saturating_sub(unload) <= 2 * stage + closing
            || expires.saturating_sub(restart) <= stage + closing
        {
            return Err(Refused);
        }
        Ok(Self {
            observed_ns,
            reserve,
        })
    }
    fn record(&self, row: &mut Value) {
        row["locked_before_ns"] = json!(self.observed_ns);
        row["dispatch_reserve_seconds"] = json!(self.reserve);
    }
}

struct Rows<'a> {
    rest: &'a [u8],
    last: u64,
    expires: u64,
    observed: u64,
}

impl Rows<'_> {
    fn next(&mut self) -> Check<Value> {
        let end = self
            .rest
            .iter()
            .take(MAX_LINE)
            .position(|b| *b == b'\n')
            .ok_or(Refused)?;
        let (line, tail) = self.rest.split_at(end);
        self.rest = &tail[1..];
        let row: Value = serde_json::from_slice(line).map_err(|_| Refused)?;
        // The producer writes exactly one compact Value plus LF. Round trips
        // also reject duplicate keys at every depth, including in evidence.
        if !row.is_object() || serde_json::to_vec(&row).map_err(|_| Refused)? != line {
            return Err(Refused);
        }
        Ok(row)
    }

    fn header(&mut self, proposal: &str) -> Check<()> {
        let header = self.next()?;
        self.last = header["created_at_utc_seconds"].as_u64().ok_or(Refused)?;
        self.expires = header["expires_at_utc_seconds"].as_u64().ok_or(Refused)?;
        let lifetime = self.expires.checked_sub(self.last).ok_or(Refused)?;
        if !(1..=REPLACEMENT_SECONDS).contains(&lifetime)
            || self.last == 0
            || self.last > self.observed
        {
            return Err(Refused);
        }
        equal(
            &header,
            json!({"schema":2,"kind":"device_step_journal.v2",
            "proposal_sha256":proposal,"created_at_utc_seconds":self.last,
            "expires_at_utc_seconds":self.expires,"physical_success":false}),
        )
    }

    fn timed(&mut self) -> Check<Value> {
        let row = self.next()?;
        let at = row["at_utc_seconds"].as_u64().ok_or(Refused)?;
        if at < self.last || at >= self.expires || at > self.observed {
            return Err(Refused);
        }
        self.last = at;
        Ok(row)
    }

    fn step(&mut self, index: usize, step: &Step, previous: Option<&Step>) -> Check<u64> {
        let through = if index == 50 { 52 } else { index };
        let intent = self.timed()?;
        let attempted = self.last;
        let mut expected = json!({"kind":"attempted","index":index,"through_index":through,
            "at_utc_seconds":attempted});
        if let Some(Step::EnableVerifyMode(mode)) = previous {
            expected["control_confirmation"] = blob("property", &[mode.enabled()]);
        }
        equal(&intent, expected)?;
        let outcome = self.timed()?;
        let evidence = evidence(step, &outcome["evidence"], self.last - attempted)?;
        equal(
            &outcome,
            json!({"kind":"outcome","index":index,"through_index":through,
            "at_utc_seconds":self.last,"matches":true,"evidence":evidence}),
        )?;
        Ok(attempted)
    }
}

fn equal(actual: &Value, expected: Value) -> Check<()> {
    (*actual == expected).then_some(()).ok_or(Refused)
}

fn blob(kind: &str, bytes: &[u8]) -> Value {
    json!({"type":kind,"length":bytes.len(),"sha256":hash(bytes)})
}

// Compare recorded observations to this rebuilt plan without executing
// commands or accepting the writer's match flags as sufficient evidence.
fn evidence(step: &Step, recorded: &Value, elapsed: u64) -> Check<Value> {
    Ok(match step {
        Step::Connect => json!({"type":"connected"}),
        Step::Descriptor(mask) => json!({"type":"descriptor","value":mask}),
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
            let seconds = recorded["seconds"].as_u64().ok_or(Refused)?;
            if !(6..=12).contains(&seconds) || elapsed < seconds {
                return Err(Refused);
            }
            json!({"type":"restart_retired","acknowledged":true,"disconnected":true,"seconds":seconds})
        }
        Step::Disconnect | Step::Retire | Step::CheckPostconditions => return Err(Refused),
    })
}

pub(crate) fn verify(
    parent: &File,
    input: &Input,
    reviewed: &Reviewed<'_>,
    target: Target,
    observed: u64,
) -> Check<Verified> {
    let bytes = read_private(parent, FILE, MAX_TOTAL)?;
    let proposal = input.proposal_sha256.as_deref().ok_or(Refused)?;
    let device = match input.schema {
        3 if *input.gateway.ip() == Ipv4Addr::LOCALHOST => false,
        4 if input.gateway.ip().is_private() && input.gateway.port() == 3671 => true,
        _ => return Err(Refused),
    };
    if input.download_receipt_sha256.as_deref() != Some(hash(&bytes).as_str()) {
        return Err(Refused);
    }
    let mut rows = Rows {
        rest: &bytes,
        last: 0,
        expires: 0,
        observed,
    };
    rows.header(proposal)?;
    let created = rows.last;

    let image = reviewed.planned_image_sha256().map_err(|_| Refused)?;
    // Use the recompiled plan as a read-only reference for the evidence
    // in both formats. No execution capability or writer code is linked.
    let steps = reviewed.simulation_steps(target).map_err(|_| Refused)?;
    if steps.len() != 54
        || !matches!(
            steps[50..],
            [
                Step::Restart,
                Step::Disconnect,
                Step::Retire,
                Step::CheckPostconditions
            ]
        )
    {
        return Err(Refused);
    }
    let mut attempts = [0; 51];
    for (index, step) in steps[..51].iter().enumerate() {
        if index == 10 {
            let before = rows.timed()?;
            let pin = before["observed_image_sha256"]
                .as_str()
                .filter(|s| digest(s))
                .ok_or(Refused)?;
            if pin == image || (device && input.before_image_sha256.as_deref() != Some(pin)) {
                return Err(Refused);
            }
            equal(
                &before,
                json!({"kind":"before_confirmed","observed_image_sha256":pin,
                "at_utc_seconds":rows.last}),
            )?;
        }
        attempts[index] = rows.step(index, step, steps[..index].last())?;
    }
    let cleanup = rows.timed()?;
    equal(
        &cleanup,
        json!({"kind":"cleanup_accounted","indices":[51,52],
        "evidence":"included_in_restart_retirement","at_utc_seconds":rows.last}),
    )?;
    let pending = rows.timed()?;
    equal(
        &pending,
        json!({"kind":"independent_postconditions_pending","index":53,
        "physical_success":false,"at_utc_seconds":rows.last}),
    )?;
    let comparison = rows.timed()?;
    equal(
        &comparison,
        json!({"kind":"independent_readback","matches":true,
        "observed_image_sha256":image,"physical_success":false,"at_utc_seconds":rows.last}),
    )?;

    let prefix = hash(&bytes[..bytes.len() - rows.rest.len()]);
    let terminal = rows.timed()?;
    // A filing refusal, a torn line or even a blank line is terminally
    // disqualifying. Never accept a matching prefix of the supplied file.
    if !rows.rest.is_empty() {
        return Err(Refused);
    }
    let assertion = terminal["assertion_sha256"]
        .as_str()
        .filter(|s| digest(s))
        .ok_or(Refused)?;
    let closed = json!({"device_close":true,"gateway_close":true});
    let mut expected = json!({"kind":if device {DEVICE} else {REHEARSAL},
        "plan_sha256":input.plan_sha256,"proposal_sha256":proposal,
        "observed_gateway":input.gateway,"assertion_sha256":assertion,
        "journal_prefix_sha256":prefix,"at_utc_seconds":rows.last,
        "index":53,"result":"matching_after","sessions":[closed,closed],
        "quarantine":true,"physical_success":false,"functional_effect":"not_tested"});
    let timing = if device {
        let time = Timing::check(&terminal, rows.expires, created, attempts[10], attempts[50])?;
        time.record(&mut expected);
        Some(time)
    } else {
        None
    };
    equal(&terminal, expected)?;
    Ok(Verified {
        bytes,
        assertion: assertion.to_owned(),
        image,
        timing,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timing(ns: u64, reserve: u64) -> Value {
        json!({"locked_before_ns":ns,"dispatch_reserve_seconds":reserve})
    }

    #[test]
    fn device_schedule_requires_the_observation_floor_rounding_and_replacement_session_cap() {
        for (ns, reserve) in [
            (1, 96),
            (12_533_000_000, 96),
            (13_000_000_000, 96),
            (13_000_000_001, 99),
            (15_000_000_000, 102),
        ] {
            let row = timing(ns, reserve);
            let time = Timing::check(&row, 220, 100, 117, 136).unwrap();
            let mut verified = json!({});
            time.record(&mut verified);
            assert_eq!(verified, row);
            for wrong in [reserve - 1, reserve + 1] {
                assert!(Timing::check(&timing(ns, wrong), 220, 100, 117, 136).is_err());
            }
        }
        for (ns, reserve) in [(16_000_000_000, 105), (35_000_000_000, 162)] {
            assert!(Timing::check(&timing(ns, reserve), 265, 100, 117, 136).is_ok());
        }
        for row in [
            timing(0, 96),
            timing(35_000_000_001, 165),
            timing(36_000_000_000, 165),
            timing(90_000_000_001, 330),
            timing(u64::MAX, u64::MAX),
            json!({}),
            json!({"locked_before_ns":1.0,"dispatch_reserve_seconds":96}),
        ] {
            assert!(Timing::check(&row, 300, 100, 117, 136).is_err());
        }
    }

    #[test]
    fn whole_seconds_must_leave_strict_room_for_the_required_tail() {
        let row = timing(12_533_000_000, 96);
        assert!(Timing::check(&row, 200, 103, 123, 143).is_ok());
        for (created, unload, restart) in [
            (104, 123, 143),
            (103, 124, 143),
            (103, 123, 144),
            (103, 123, u64::MAX),
        ] {
            assert!(Timing::check(&row, 200, created, unload, restart).is_err());
        }
    }
}
