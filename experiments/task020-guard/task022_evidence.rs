// SPDX-License-Identifier: Apache-2.0
//! Review only the Task020 owner's transcript. No live execution or bench verdict.

use super::guard::{Plan, PlanInput};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transcript {
    source: String,
    operation_id: String,
    plan_digest_hex: String,
    records: Vec<Record>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Record {
    schema: u8,
    state: String,
    at_utc_seconds: u64,
}

const STATES: [&str; 3] = [
    "DESIRED_READBACK_VERIFIED",
    "RESTORED_VERIFIED",
    "DEVICE_AND_GATEWAY_CLEANUP_CONFIRMED",
];

fn matches_transcript(raw: &[u8], operation: &str, digest: &str, expiry: u64) -> bool {
    let Ok(t) = serde_json::from_slice::<Transcript>(raw) else {
        return false;
    };
    !t.source.trim().is_empty()
        && t.operation_id == operation
        && t.plan_digest_hex == digest
        && t.records.len() == STATES.len()
        && t.records.iter().zip(STATES).all(|(record, expected)| {
            record.schema == 1
                && record.state == expected
                && (1..expiry).contains(&record.at_utc_seconds)
        })
        // The journal has second resolution. Order comes from the recorded sequence.
        && t.records.windows(2).all(|w| w[0].at_utc_seconds <= w[1].at_utc_seconds)
}

fn synthetic(states: &[&str]) -> serde_json::Value {
    let records: Vec<_> = states
        .iter()
        .map(|state| serde_json::json!({"schema": 1, "state": state, "at_utc_seconds": 10}))
        .collect();
    serde_json::json!({
        "source": "synthetic", "operation_id": "sample", "plan_digest_hex": "abc",
        "records": records
    })
}

fn accepts_sample(sample: &serde_json::Value) -> bool {
    matches_transcript(sample.to_string().as_bytes(), "sample", "abc", 12)
}

#[test]
fn requires_both_readbacks_and_cleanup_exactly_once_in_order() {
    assert!(accepts_sample(&synthetic(&STATES)));
    for index in 0..STATES.len() {
        let mut states = STATES.to_vec();
        states.remove(index);
        assert!(!accepts_sample(&synthetic(&states)));
    }
    let [desired, restored, cleanup] = STATES;
    for states in [
        vec![restored, desired, cleanup],
        vec![desired, desired, cleanup],
        vec![desired, "OUTCOME_UNKNOWN", cleanup],
        vec![desired, restored, cleanup, cleanup],
    ] {
        assert!(!accepts_sample(&synthetic(&states)));
    }
}

#[test]
fn rejects_unrelated_malformed_or_stale_receipts() {
    let sample = synthetic(&STATES);
    let raw = sample.to_string();
    assert!(!matches_transcript(raw.as_bytes(), "other", "abc", 12));
    assert!(!matches_transcript(raw.as_bytes(), "sample", "def", 12));
    assert!(!matches_transcript(raw.as_bytes(), "sample", "abc", 10));
    assert!(!matches_transcript(b"{", "sample", "abc", 12));
    let mut earlier = sample;
    earlier["records"][1]["at_utc_seconds"] = 9.into();
    assert!(!accepts_sample(&earlier));
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// Hash before parsing. Keep private input bytes and parsed values out of diagnostics.
fn pinned(relative: &str, expected: &str) -> Result<Vec<u8>, &'static str> {
    let mut path = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    for component in relative.split('/') {
        path.push(component);
        if path.is_symlink() {
            return Err("unexpected evidence link");
        }
    }
    if !path.is_file() {
        return Err("missing private evidence");
    }
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|f| f.take(16385).read_to_end(&mut bytes))
        .map_err(|_| "unreadable evidence")?;
    if bytes.len() > 16384 || hex(&Sha256::digest(&bytes)) != expected {
        return Err("private evidence pin mismatch");
    }
    Ok(bytes)
}

#[test]
#[ignore = "requires private Task020 and Task153 records, checks consistency only"]
fn archived_owner_transcript_matches_the_validated_plan() -> Result<(), &'static str> {
    let plan = pinned(
        "private/evidence/task153-provision-20261108T060019Z/write-plan.json",
        "c6b06a123a038917940e7fdacf0bc615216f73dbe1288aa0b8d81a6c2ca1b5b8",
    )?;
    let transcript = pinned(
        "private/evidence/task020-owner-report-20261108/journal-owner-transcript.json",
        "9cf5cbc188279398ef6abcbec03fc086cece2cf3c6fff2c9b7dee956dbdcdbb2",
    )?;
    let input: PlanInput = serde_json::from_slice(&plan).map_err(|_| "invalid plan input")?;
    let operation = input.operation_id.clone();
    let expiry = input.expires_at_utc_seconds;
    let digest = Plan::new(input).map_err(|_| "invalid plan")?.digest();
    assert!(matches_transcript(
        &transcript,
        &operation,
        &hex(&digest),
        expiry
    ));
    Ok(())
}
