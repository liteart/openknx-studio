# Task-232: Qualify the unused review preservation package

| Field | Value |
|---|---|
| Task ID | Task-232 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-231](Task-231.md) and [Task-230](Task-230.md).
Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-unused-review-before-diagnostic-archival)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the fixed unused review helper and read-only installer
  preflight. Refuse mixed build modes, graph changes and other destinations.
- Build from a pinned committed export. Check inventory, package, single
  destination, scripts and payload, including mutations and independent
  expansion. Keep the development package private.
- Exclude installation and all protected operations.
