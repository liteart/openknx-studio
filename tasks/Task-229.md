# Task-229: Preserve the refused Device Control review

| Field | Value |
|---|---|
| Task ID | Task-229 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-218](Task-218.md), [Task-220](Task-220.md), [Task-221](Task-221.md)
and [Task-225](Task-225.md) are Done. Follow the [preservation
contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-stopped-physical-review)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Bind a separate offline command to the second [index-zero refusal](Task-027.md#corrected-plan-stopped-before-dispatch--2026-12-31).
  Validate the expired review, exact files, diagnostic, metadata, spent
  assertion and two-record journal. Preserve all four prior archives
  and their identities. Publish only to `replacement-refused-control`
  with the same lock, endpoint refusal, durability and no-replace rules.
- Test substitution, different incident types, busy endpoints, collision,
  interruption and no retry with synthetic fixtures. Verify existing
  commands keep their fixed profiles and run the offline regression tests.
- Packaging and installation are separate. No real preservation,
  new admission, host exchange or device operation in this task.
