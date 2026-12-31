# Task-230: Qualify the refused Control review package

| Field | Value |
|---|---|
| Task ID | Task-230 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-229](Task-229.md) and [Task-223](Task-223.md).
Follow the [archive contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-refused-device-control-review)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the pinned refusal helper and read-only installer preflight
  in an exclusive offline build. Test graph and destination refusals.
- Build a private macOS package from the committed export. Validate the
  exact candidate, single new destination, inventory, scripts and contents.
  Exercise altered copies and independently inspect the expanded result.
- Installation and executing a protected operation are out of scope.
