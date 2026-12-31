// SPDX-License-Identifier: Apache-2.0
// Synthetic records and current-account directories only.
#[test]
fn refused_restart_review_preserves_only_the_new_two_record_refusal() {
    let sample = ExpiredPairFixture::for_preservation();
    sample
        .incident_trial("none", stopped::Incident::RefusedRestart)
        .unwrap();
    for name in [
        "replacement.sock",
        "replacement-diagnostic.sock",
        "replacement-assertion.json",
        "download-steps.jsonl",
    ] {
        assert!(
            sample
                .path("replacement-refused-restart")
                .join(name)
                .exists(),
            "{name}"
        );
    }
    for name in [
        "replacement-failed",
        "replacement-checked",
        "replacement-stopped",
        "replacement-interrupted",
        "replacement-refused-control",
        "replacement-unused",
        "replacement-restart-uncertain",
    ] {
        assert!(sample.path(name).is_dir(), "{name}");
    }
    sample.check_retained();
}
#[test]
fn refused_restart_review_rejects_substitution_changed_credentials_and_other_incidents() {
    for change in [
        "counter",
        "index",
        "extra",
        "metadata",
        "active",
        "busy",
        "lock-missing",
        "files-pin",
        "diagnostic-pin",
        "spent-pin",
        "journal-pin",
        "interrupted",
        "restart",
        "torn-refusal",
        "reason-refusal",
        "duplicate-refusal",
        "early-refusal",
    ] {
        let sample = ExpiredPairFixture::for_preservation();
        assert!(
            sample
                .incident_trial(change, stopped::Incident::RefusedRestart)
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
                .path("replacement-refused-restart")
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
        ] {
            assert!(sample.path(name).is_dir(), "{change}/{name}");
        }
    }
}
