# Task-225: Qualify placement and diagnostic preservation for the corrected plan

| Field | Value |
|---|---|
| Task ID | Task-225 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md),
[Task-220](Task-220.md) and [Task-224](Task-224.md) are Done.
Both installed helpers independently reconstruct the plan. The original
ones predate the stopped selection. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Exercise the stopped plan through preparation, placement, reinspection
  and diagnostic preservation in disposable directories. Keep the
  historical selection, exact pins, scope, lock and refusal tests.
- Use new fixed install paths and a dedicated additive preflight.
  Reject occupied paths. Keep the host and previous helpers untouched.
- Verify the exact offline build and private two-helper package with
  independent expansion, code identity and mutation tests. Exclude
  installation, real placement, authorization and device access.
