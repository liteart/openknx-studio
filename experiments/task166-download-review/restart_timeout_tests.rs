// SPDX-License-Identifier: Apache-2.0
// Synthetic grouped restart records; no device operation or private input.
fn restart_timeout_fixture(header: serde_json::Value, now: u64, change: &str) -> String {
    let journal = restart_fixture(header, now, change);
    let result = match change {
        "generic-result" => "download_link.restart",
        "deadline-result" => "download_link.restart_deadline",
        "gateway-result" => "download_link.restart_gateway_rejected",
        "transport-result" => "download_link.restart_transport",
        _ => "download_link.restart_target_ack_timeout",
    };
    journal.replace(
        "\"result\":\"download_link.restart\"",
        &format!("\"result\":\"{result}\""),
    )
}

#[test]
fn restart_timeout_review_preserves_the_grouped_failure_separately() {
    let sample = ExpiredPairFixture::for_preservation();
    sample
        .incident_trial("none", stopped::Incident::RestartTimeout)
        .unwrap();
    for name in [
        "replacement.sock",
        "replacement-diagnostic.sock",
        "replacement-assertion.json",
        "download-steps.jsonl",
    ] {
        assert!(
            sample
                .path("replacement-restart-timeout")
                .join(name)
                .exists(),
            "{name}"
        );
    }
    sample.check_retained();
}

#[test]
fn restart_timeout_review_requires_all_pins_closure_quarantine_and_exact_order() {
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
        "generic-result",
        "deadline-result",
        "gateway-result",
        "transport-result",
        "restart",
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
                .incident_trial(change, stopped::Incident::RestartTimeout)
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
                .path("replacement-restart-timeout")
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
            "replacement-restart-uncertain",
            "replacement-refused-restart",
        ] {
            assert!(sample.path(name).is_dir(), "{change}/{name}");
        }
    }
}

#[test]
fn restart_timeout_review_keeps_earlier_incident_classifiers_closed() {
    for incident in [
        stopped::Incident::Refused,
        stopped::Incident::Interrupted,
        stopped::Incident::RefusedControl,
        stopped::Incident::RestartUncertain,
        stopped::Incident::RefusedRestart,
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(sample.incident_trial("restart-timeout", incident).is_err());
        assert!(sample.path("replacement-execution").is_dir());
    }
}
