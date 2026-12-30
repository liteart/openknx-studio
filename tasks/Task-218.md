# Task-218: Preserve one stopped physical review before dispatch

| Field | Value |
|---|---|
| Task ID | Task-218 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-196](Task-196.md), [Task-214](Task-214.md), [Task-216](Task-216.md)
and [Task-217](Task-217.md) are Done. The [stopped review](Task-027.md#first-live-device-review--2026-12-30)
cannot use the earlier empty-directory procedures. Follow the
[operating contract](../docs/POC-C-DOWNLOAD-PLAN.md) and
[operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance and tests

- [ ] Require the exact expired selection, history, diagnostic pair,
  independently pinned protected receipt, unchanged full public credential
  state and a two-line journal proving refusal before dispatch. Refuse
  changed counters, missing or additional records and other outcomes.
- [ ] Under the existing lock recheck installation and both closed sockets.
  Preserve both files in their execution directory, four inputs and both
  sockets at a new fixed name without overwriting any previous archive.
  Exercise substitutions, busy endpoints, interruption and no retry.
- [ ] Verify the offline macOS command, synthetic cases and regressions.
  Record evidence, source and review. Exclude installation, any real
  preservation and any new device authority.
