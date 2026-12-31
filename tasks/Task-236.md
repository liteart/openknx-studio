# Task-236: Qualify the reversible restart diagnostic host update

| Field | Value |
|---|---|
| Task ID | Task-236 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 226 and 233 are Done. Follow the
[download contract](../docs/POC-C-DOWNLOAD-PLAN.md) and
[operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
The Task-027 offline candidate was checked at 69a94a0.

- Bind the existing exchange to the exact installed Control host and
  new restart diagnostic host. Require all seven prior review archives
  and confirmed administrative quiescence. Preserve all older images.
- Test both directions, absent archives, wrong names, occupied or
  stale destinations, lock, process and partial exchange refusals.
- Qualify an additive two-file package with new destinations, preflight,
  independent inspection and mutation tests. No installation, privileged
  exchange or device operation. Live use requires completed preservation.
