# Task-222: Check replacement journals against the Task-216 operation window

| Field | Value |
|---|---|
| Task ID | Task-222 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / independent readback |
| Requirement references | [R-022, R-023, R-030](../docs/REQUIREMENTS.md) |

[Task-216](Task-216.md) is Done. Its 200-second replacement window
supersedes the 120-second session assumption in the separate reader.
Follow the [operating limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment).

- Reproduce the failing simulated writer-to-reader handoff. Accept the
  replacement operation limit while preserving the journal's own earlier
  expiry and the required time for dispatch, restart and closure.
- Reject oversized intervals and impossible schedules. Retain the
  independent evidence checks, authentication and prompt limits.
- Exercise the offline device transcript and loopback handoff including
  negative cases. No device, installed binary or approval changes.
