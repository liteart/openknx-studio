// SPDX-License-Identifier: Apache-2.0
//! Exact historical restart failure. Classification supplements the measured digest.
use super::{BAD, Failure, hash, json, parse};

pub(super) const FILES: &str = "bd1e4449998cebaa3c378bfde027f267b83e4c91bb752e81f2721028e6f06084";
pub(super) const METADATA: &str =
    "afd87bed073968c45707797d36a1e2f8bb20d5765befcfe4f7c9cf252acafbff";
pub(super) const DIAGNOSTIC: &str =
    "85003c10b6bca5cad1b6ed997a9563b291d54a564fc14cf56a5d25d2f6456ca9";
pub(super) const SPENT: &str = "b1ee12d5e6e8cf6f2877903ccc39da72b5af3713dc594300d496e6d34c61f391";
pub(super) const JOURNAL: &str = "a979658dd7c8663a8c05ec0b0a36b9ec254899f1a539c2551fb2e0fd598941d5";

pub(super) fn classify(
    journal: &[u8],
    proposal: &str,
    created: u64,
    until: u64,
) -> Result<(), Failure> {
    classify_result(journal, proposal, created, until, "download_link.restart")
}

pub(super) fn classify_result(
    journal: &[u8],
    proposal: &str,
    created: u64,
    until: u64,
    expected_result: &str,
) -> Result<(), Failure> {
    let suffix = journal.strip_suffix(b"\n").ok_or(BAD)?;
    let mut lines = suffix.split(|c| *c == b'\n');
    let mut next = || parse(lines.next().ok_or(BAD)?);
    next()?; // The shared receipt verifier checks the complete, proposal-bound header.
    let mut last = created;
    let mut advance = |time: &serde_json::Value| {
        let at = time.as_u64().ok_or(BAD)?;
        if at < last || at >= until {
            return Err(BAD);
        }
        last = at;
        Ok(at)
    };
    // Fifty successful steps, one Before record, one grouped failed restart,
    // stop and terminal, plus the header: exactly 106 complete records.
    for index in 0..=50 {
        if index == 10 {
            let before = next()?;
            advance(&before["at_utc_seconds"])?;
            if before["kind"] != "before_confirmed" {
                return Err(BAD);
            }
        }
        let through = if index == 50 { 52 } else { index };
        let intent = next()?;
        let at = advance(&intent["at_utc_seconds"])?;
        let outcome = next()?;
        let ended = advance(&outcome["at_utc_seconds"])?;
        let mut expected_intent =
            json!({"kind":"attempted","index":index,"through_index":through,"at_utc_seconds":at});
        if index == 17 {
            expected_intent["control_confirmation"] =
                json!({"type":"property","length":1,"sha256":hash([5u8])});
        }
        if intent != expected_intent
            || outcome["kind"] != "outcome"
            || outcome["index"] != index
            || outcome["through_index"] != through
            || outcome["matches"] != (index < 50)
            || (index == 50
                && outcome
                    != json!({"kind":"outcome","index":50,"through_index":52,
                "at_utc_seconds":ended,"matches":false,"evidence":{"type":"unknown"}}))
        {
            return Err(BAD);
        }
    }
    let stopped = next()?;
    let at = advance(&stopped["observed_at_utc_seconds"])?;
    let terminal = next()?;
    advance(&terminal["at_utc_seconds"])?;
    let prefix = &journal[..suffix.iter().rposition(|c| *c == b'\n').ok_or(BAD)? + 1];
    if lines.next().is_some()
        || stopped
            != json!({"kind":"stopped","index":50,"reason":"download_journal.invalid_outcome","observed_at_utc_seconds":at})
        || terminal["kind"] != "device_writer_terminal.v1"
        || terminal["index"] != 50
        || terminal["proposal_sha256"] != proposal
        || terminal["journal_prefix_sha256"] != hash(prefix)
        || terminal["result"] != expected_result
        || terminal["physical_success"] != false
        || terminal["quarantine"] != true
        || terminal["functional_effect"] != "not_tested"
        || terminal["sessions"]
            != json!([
                {"device_close":true,"gateway_close":true},
                {"device_close":null,"gateway_close":null}
            ])
    {
        return Err(BAD);
    }
    Ok(())
}
