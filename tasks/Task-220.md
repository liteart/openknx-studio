# Task-220: Bind stopped-program Device Control to the reviewed switch plan

| Field | Value |
|---|---|
| Task ID | Task-220 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / poc/product-download, temporary review broker |
| Requirement references | [R-001, R-010, R-022, R-023](../docs/REQUIREMENTS.md) |

## Scope and prerequisites

[Task-026](Task-026.md), [Task-158](Task-158.md) and [Task-165](Task-165.md)
are Done. The [Task-027 incident](Task-027.md#device-control-evidence--2026-12-31)
establishes a second, exact Device Control state at index 15. Follow
[the download contract](../docs/POC-C-DOWNLOAD-PLAN.md).
Only qualify the corrected plan and its evidence handling offline.
No change to installed binaries, retained state or the device is authorized.

## Acceptance and tests

- Preserve the registered running-program plan and pin. Add a separate
  immutable stopped-program plan. Only steps 15 and 16 differ. Both
  previews must identify the exact read, write and echo before approval.
- Bind compiler, material, typed knust selection, response, confirmatory
  read, journal and independent verifier to the reviewed pair. Keep the
  initial and final clear-control checks. Never choose a plan from a
  device response, retry a write or accept an unrelated control bit.
- Reproduce the incident at index 15 on a synthetic peer. Verify the
  corrected selection and negatives including cross-plan responses,
  substituted evidence and stale review. Retain all earlier peer checks.
- Record commands, revisions, platform, test evidence and limits.
  A simulated response cannot qualify the physical device or grant a retry.
