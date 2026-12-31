// SPDX-License-Identifier: Apache-2.0
//! Classification is additional to the required, independently measured file digest.
use super::{BAD, Failure, hash, json, parse};

pub(super) const FILES: &str = "8276b4fadccb997c25d78d958e13ce6619c915d5ce5ce9ad197d5e4b773247e1";
pub(super) const METADATA: &str =
    "3efd57ac16ed8e2a1f191abced62a1ab358465cacb4e2b3caf63f635987c73bf";
pub(super) const DIAGNOSTIC: &str =
    "d4488b0ba01afab76f0288035978cefb65413cbebce16cf5183201d091ad8bb1";
pub(super) const SPENT: &str = "81ef0ff1accf4da932708e58df002e056fd8b08488c7beb69df3893d24ff5556";
pub(super) const JOURNAL: &str = "d23c7484db88c7d5bfefbd7cf2fb25b5ad895a7e407d03d63d495f73aacf9988";

pub(super) fn classify(
    journal: &[u8],
    proposal: &str,
    created: u64,
    until: u64,
) -> Result<(), Failure> {
    let mut lines = journal
        .strip_suffix(b"\n")
        .ok_or(BAD)?
        .split(|c| *c == b'\n');
    let mut next = || parse(lines.next().ok_or(BAD)?);
    next()?; // The shared receipt verifier checks the complete header.
    let mut last = created;
    let mut advance = |time: &serde_json::Value| {
        let at = time.as_u64().ok_or(BAD)?;
        if at < last || at >= until {
            return Err(BAD);
        }
        last = at;
        Ok(at)
    };
    for index in 0..=15 {
        if index == 10 {
            let before = next()?;
            advance(&before["at_utc_seconds"])?;
            if before["kind"] != "before_confirmed" {
                return Err(BAD);
            }
        }
        let intent = next()?;
        let at = advance(&intent["at_utc_seconds"])?;
        let result = next()?;
        advance(&result["at_utc_seconds"])?;
        if intent
            != json!({"kind":"attempted","index":index,"through_index":index,"at_utc_seconds":at})
            || result["kind"] != "outcome"
            || result["index"] != index
            || result["through_index"] != index
            || result["matches"] != (index < 15)
            || (index == 15
                && result["evidence"] != json!({"type":"property","length":1,"sha256":hash([1u8])}))
        {
            return Err(BAD);
        }
    }
    let stop = next()?;
    let at = advance(&stop["observed_at_utc_seconds"])?;
    let end = next()?;
    advance(&end["at_utc_seconds"])?;
    let suffix = journal.strip_suffix(b"\n").ok_or(BAD)?;
    let prefix = &journal[..suffix.iter().rposition(|c| *c == b'\n').ok_or(BAD)? + 1];
    if lines.next().is_some()
        || stop
            != json!({"kind":"stopped","index":15,"reason":"download_journal.invalid_outcome","observed_at_utc_seconds":at})
        || end["kind"] != "device_writer_terminal.v1"
        || end["index"] != 15
        || end["journal_prefix_sha256"] != hash(prefix)
        || end["proposal_sha256"] != proposal
        || end["result"] != "download_journal.invalid_outcome"
        || end["physical_success"] != false
        || end["quarantine"] != true
        || end["functional_effect"] != "not_tested"
        || end["sessions"]
            != json!([{"device_close":true,"gateway_close":true},{"device_close":null,"gateway_close":null}])
    {
        return Err(BAD);
    }
    Ok(())
}
