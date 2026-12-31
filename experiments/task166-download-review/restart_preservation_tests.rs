// SPDX-License-Identifier: Apache-2.0
// Full synthetic journal: no private payloads, device or authority.
fn restart_fixture(header: serde_json::Value, now: u64, change: &str) -> String {
    use serde_json::{Value, json};
    let sha = knx_selected_product_parser::sha256;
    let mut records = vec![header.clone()];
    for index in 0..=50 {
        if index == 10 && change != "missing-before" {
            records.push(json!({"kind":"before_confirmed","at_utc_seconds":now}));
        }
        let through = if index == 50 { 52 } else { index };
        let mut intent =
            json!({"kind":"attempted","index":index,"through_index":through,"at_utc_seconds":now});
        if index == 17 && change != "missing-control" {
            intent["control_confirmation"] = json!({"type":"property","length":1,
                "sha256":sha(&[if change == "wrong-control" {1} else {5}])});
        }
        let outcome = json!({"kind":"outcome","index":index,"through_index":through,"at_utc_seconds":now,
            "matches":index<50,"evidence":{"type":if index == 50 {"unknown"} else {"property"}}});
        records.extend([intent, outcome]);
    }
    records.push(json!({"kind":"stopped","index":50,"reason":"download_journal.invalid_outcome","observed_at_utc_seconds":now}));
    match change {
        "early-mismatch" => records[2]["matches"] = false.into(),
        "order" => records[3]["index"] = 2.into(),
        "time" => records[2]["at_utc_seconds"] = (now - 1).into(),
        "until" => records[103]["at_utc_seconds"] = header["expires_at_utc_seconds"].clone(),
        "group" => records[102]["through_index"] = 50.into(),
        "outcome-group" => records[103]["through_index"] = 50.into(),
        "matches" => records[103]["matches"] = true.into(),
        "category" => records[103]["evidence"]["type"] = "restart_retired".into(),
        "stop" => records[104]["reason"] = "download_journal.handoff_refused".into(),
        "postconditions" => records
            .push(json!({"kind":"attempted","index":53,"through_index":53,"at_utc_seconds":now})),
        _ => {}
    }
    let mut journal = String::new();
    for record in records {
        journal.push_str(&format!("{record}\n"));
    }
    let mut terminal = json!({"kind":"device_writer_terminal.v1","index":50,"proposal_sha256":header["proposal_sha256"],
        "journal_prefix_sha256":sha(journal.as_bytes()),"at_utc_seconds":now,"result":"download_link.restart",
        "quarantine":true,"physical_success":false,"functional_effect":"not_tested",
        "sessions":[{"device_close":true,"gateway_close":true},{"device_close":null,"gateway_close":null}]});
    match change {
        "binding" => terminal["proposal_sha256"] = "1".repeat(64).into(),
        "prefix" => terminal["journal_prefix_sha256"] = "1".repeat(64).into(),
        "result" => terminal["result"] = "download_link.timeout".into(),
        "success" => terminal["physical_success"] = true.into(),
        "quarantine" => terminal["quarantine"] = false.into(),
        "functional" => terminal["functional_effect"] = "pass".into(),
        "open-device" => terminal["sessions"][0]["device_close"] = false.into(),
        "open-gateway" => terminal["sessions"][0]["gateway_close"] = false.into(),
        "after" => terminal["sessions"][1]["device_close"] = true.into(),
        "terminal-time" => terminal["at_utc_seconds"] = (now - 1).into(),
        "terminal-kind" => terminal["kind"] = "device_rehearsal_terminal.v1".into(),
        "terminal-index" => terminal["index"] = 53.into(),
        _ => {}
    }
    journal.push_str(&format!("{terminal}\n"));
    if change == "torn" {
        journal.pop();
    }
    if change == "duplicate" {
        journal = journal.replacen("\"matches\":false", "\"matches\":true,\"matches\":false", 1);
    }
    if change == "none" {
        assert_eq!(journal.lines().count(), 106);
        let parsed: Value = unique_json(journal.lines().last().unwrap().as_bytes()).unwrap();
        assert_eq!(parsed["result"], "download_link.restart");
    }
    journal
}

#[test]
fn restart_uncertain_review_preserves_the_grouped_failure_separately() {
    let sample = ExpiredPairFixture::for_preservation();
    sample
        .incident_trial("none", stopped::Incident::RestartUncertain)
        .unwrap();
    for name in [
        "replacement.sock",
        "replacement-diagnostic.sock",
        "replacement-assertion.json",
        "download-steps.jsonl",
    ] {
        assert!(
            sample
                .path("replacement-restart-uncertain")
                .join(name)
                .exists(),
            "{name}"
        );
    }
    sample.check_retained();
}

#[test]
fn restart_uncertain_review_requires_all_pins_closure_quarantine_and_exact_order() {
    for change in [
        "counter",
        "extra",
        "metadata",
        "active",
        "busy",
        "lock-missing",
        "files-pin",
        "diagnostic-pin",
        "spent-pin",
        "journal-pin",
        "refused",
        "interrupted",
        "missing-before",
        "missing-control",
        "wrong-control",
        "early-mismatch",
        "order",
        "time",
        "until",
        "group",
        "outcome-group",
        "matches",
        "category",
        "stop",
        "postconditions",
        "binding",
        "prefix",
        "result",
        "success",
        "quarantine",
        "functional",
        "open-device",
        "open-gateway",
        "after",
        "terminal-time",
        "terminal-kind",
        "terminal-index",
        "torn",
        "duplicate",
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(
            sample
                .incident_trial(change, stopped::Incident::RestartUncertain)
                .is_err(),
            "{change}"
        );
        assert!(
            sample
                .path("replacement-execution")
                .join("download-steps.jsonl")
                .exists(),
            "{change}"
        );
        assert!(
            !sample
                .path("replacement-restart-uncertain")
                .try_exists()
                .unwrap(),
            "{change}"
        );
        assert!(
            !sample
                .path("replacement-execution.staging")
                .try_exists()
                .unwrap(),
            "{change}"
        );
        for name in [
            "replacement-failed",
            "replacement-checked",
            "replacement-stopped",
            "replacement-interrupted",
            "replacement-refused-control",
            "replacement-unused",
        ] {
            assert!(sample.path(name).is_dir(), "{change}/{name}");
        }
    }
}

#[test]
fn restart_uncertain_review_keeps_earlier_incident_classifiers_closed() {
    for incident in [
        stopped::Incident::Refused,
        stopped::Incident::Interrupted,
        stopped::Incident::RefusedControl,
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(sample.incident_trial("restart", incident).is_err());
        assert!(sample.path("replacement-execution").is_dir());
    }
}
