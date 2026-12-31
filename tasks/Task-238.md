# Task-238: Qualify the refused restart review package

| Field | Value |
|---|---|
| Task ID | Task-238 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 235 and 237 are Done. Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-refused-restart-host-review)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the committed Task-237 command and its preflight. Refuse
  mixed selections, changed sources, feature changes and name collisions.
- Qualify one local package, inspect the exact contents independently
  and reject modified copies. Keep installation, archival and any device
  operation outside this offline task.
