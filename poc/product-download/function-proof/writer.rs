// SPDX-License-Identifier: Apache-2.0
//! Read-only verification of the exact sealed rehearsal transcript.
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

pub(crate) struct Verified {
    bytes: Vec<u8>,
    pub(crate) assertion: String,
    pub(crate) image: String,
}

impl Verified {
    pub(crate) fn stable(&self, parent: &File) -> bool {
        read_private(parent, FILE, MAX_TOTAL).is_ok_and(|bytes| bytes == self.bytes)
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
        if !(1..=120).contains(&lifetime) || self.last == 0 || self.last > self.observed {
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

    fn step(&mut self, index: usize, step: &Step) -> Check<()> {
        let through = if index == 50 { 52 } else { index };
        let intent = self.timed()?;
        let attempted = self.last;
        equal(
            &intent,
            json!({"kind":"attempted","index":index,"through_index":through,
            "at_utc_seconds":attempted}),
        )?;
        let outcome = self.timed()?;
        let evidence = evidence(step, &outcome["evidence"], self.last - attempted)?;
        equal(
            &outcome,
            json!({"kind":"outcome","index":index,"through_index":through,
            "at_utc_seconds":self.last,"matches":true,"evidence":evidence}),
        )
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
        Step::EnableVerifyMode => blob("verify_mode", &[4]),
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
    if *input.gateway.ip() != Ipv4Addr::LOCALHOST
        || input.download_receipt_sha256.as_deref() != Some(hash(&bytes).as_str())
    {
        return Err(Refused);
    }
    let mut rows = Rows {
        rest: &bytes,
        last: 0,
        expires: 0,
        observed,
    };
    rows.header(proposal)?;

    let image = reviewed.planned_image_sha256().map_err(|_| Refused)?;
    // This schema accepts only loopback rehearsals. This borrowed list
    // is used solely to check a transcript against the recompiled plan.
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
    for (index, step) in steps[..51].iter().enumerate() {
        if index == 10 {
            let before = rows.timed()?;
            let pin = before["observed_image_sha256"]
                .as_str()
                .filter(|s| digest(s))
                .ok_or(Refused)?;
            if pin == image {
                return Err(Refused);
            }
            equal(
                &before,
                json!({"kind":"before_confirmed","observed_image_sha256":pin,
                "at_utc_seconds":rows.last}),
            )?;
        }
        rows.step(index, step)?;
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
    equal(
        &terminal,
        json!({"kind":"device_rehearsal_terminal.v1",
        "plan_sha256":input.plan_sha256,"proposal_sha256":proposal,
        "observed_gateway":input.gateway,"assertion_sha256":assertion,
        "journal_prefix_sha256":prefix,"at_utc_seconds":rows.last,
        "index":53,"result":"matching_after","sessions":[closed,closed],
        "quarantine":true,"physical_success":false,"functional_effect":"not_tested"}),
    )?;
    Ok(Verified {
        bytes,
        assertion: assertion.to_owned(),
        image,
    })
}
