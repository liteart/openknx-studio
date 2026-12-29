// SPDX-License-Identifier: Apache-2.0
// Included only at the end of the guard in an isolated cfg(test) broker copy.
// All observations and cleanup below are synthetic; no adapter is contacted.
#[cfg(test)]
pub(crate) fn synthetic_restored_property(
    directory: &std::path::Path,
    summary: &str,
    grant_id: [u8; 16],
) {
    let input: PlanInput = serde_json::from_str(summary).expect("synthetic property summary");
    assert!(input.original == [0] && input.desired == [4]);
    let operation_id = input.operation_id.clone();
    let plan = Plan::new(input).expect("synthetic property plan");
    let digest = plan.digest();
    let route = plan.input.route.clone();
    let selector = plan.input.selector.clone();
    let observe = |value, at, receipt| Observation {
        route: route.clone(),
        selector: selector.clone(),
        value: vec![value],
        observed_at_utc_seconds: at,
        receipt,
    };
    let journal = Journal::open(directory).expect("synthetic property journal");
    let approval = synthetic_approval_for_test(grant_id, digest, 150);
    let original = observe(0, 92, 1);
    let mut attempt = journal
        .begin(plan, Some(approval), &original, 92)
        .expect("synthetic property begin");
    let change = attempt
        .dispatch_desired(&original, 92)
        .expect("synthetic change selection")
        .bind_for_execution(&attempt.plan)
        .expect("synthetic change binding");
    assert!(change.bytes() == [4]);
    attempt
        .record_write_response(
            WriteObservation::ResponseConfirmed,
            Some(ObservationWatermark {
                plan_digest: digest,
                receipt: 2,
                confirmed_at_utc_seconds: 92,
            }),
            92,
        )
        .expect("synthetic change response");
    attempt
        .record_desired_readback(&observe(4, 93, 3), 93)
        .expect("synthetic changed readback");
    let restoration = attempt
        .dispatch_restore(94)
        .expect("synthetic restoration selection")
        .bind_for_execution(&attempt.plan)
        .expect("synthetic restoration binding");
    assert!(restoration.bytes() == [0]);
    attempt
        .record_write_response(
            WriteObservation::ResponseConfirmed,
            Some(ObservationWatermark {
                plan_digest: digest,
                receipt: 4,
                confirmed_at_utc_seconds: 94,
            }),
            94,
        )
        .expect("synthetic restoration response");
    attempt
        .record_restored_readback(&observe(0, 95, 5), 95)
        .expect("synthetic restored readback");
    assert_eq!(attempt.status(), Status::RestoredVerified);
    attempt
        .release_after_cleanup(
            CleanupReceipt {
                plan_digest: digest,
            },
            96,
        )
        .expect("synthetic device and gateway cleanup");
    assert_eq!(
        journal.recovered_status(&operation_id),
        Status::RestoredVerified
    );
}
