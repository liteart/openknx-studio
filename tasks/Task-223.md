# Task-223: Package the interrupted allocation archive helper

| Field | Value |
|---|---|
| Task ID | Task-223 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-219](Task-219.md) and [Task-221](Task-221.md).
Follow the [interruption contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-interrupted-allocation-after-recovery)
and [operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select the Task-221 binary and read-only preflight from an exact
  committed export with pinned tools and offline dependency graph.
  Verify profile isolation and reject an occupied destination.
- Prepare and independently inspect one additive macOS arm64 package,
  its preinstall script, payload ownership and executable identities.
  Reopen by inventory digest and test altered copies.
- Record checks, pins and limitations. Exclude installation, privileged
  execution, changes to the protected store and device contact.
