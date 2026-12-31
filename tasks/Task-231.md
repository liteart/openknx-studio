# Task-231: Preserve an unused review that expired before diagnostic archival

| Field | Value |
|---|---|
| Task ID | Task-231 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-214](Task-214.md) and [Task-229](Task-229.md) are Done.
Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

The Task-027 diagnostic succeeded and its selection expired before the
socket rename. The archived-pair profile requires the renamed socket and
its destination is occupied. Keep both earlier profiles unchanged.

- Validate the exact expired selection, successful receipt pair, original
  socket time and metadata, empty execution directory and five prior archives.
  Require the diagnostic archive name to be absent.
- Preserve this single unused review under replacement-unused with the
  existing lock, refusal probes, durable moves and no replacement.
- Test positive and negative cases including active review, changed evidence,
  busy socket, prior archive substitution, collision and partial failure.
  Run offline regressions. Packaging and real operations are separate.
