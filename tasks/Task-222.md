# Task-222: Check replacement journals against the Task-216 operation window

| Field | Value |
|---|---|
| Task ID | Task-222 |
| Status | Done |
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

## Offline acceptance · 2026-12-31

PASS at `44b9ed900d8ac3426f14feacfdb133a9372ccd24` on macOS 27.2.1 arm64 in the
[Task-220 environment](Task-220.md#offline-acceptance--2026-12-31).
Before the correction the two successful writer fixtures failed at
the independent check. The filing-loss and uncertain-closure negative
passed. The reader still applied the 120-second authentication limit
to the replacement operation.

```sh
B=poc/product-download
python3 -B "$B/function-proof/postcheck_check.py" --handoff
python3 -B "$B/function-proof/postcheck_check.py" --loopback
git diff --check
```

All three writer handoffs, 13 reader unit tests and 11 peer tests
passed. The synthetic device transcript includes a 185-second
interval and rejection of 201 seconds. The reader retains the earlier
journal expiry and exact reserve checks. Independent review passed.
See the private `control-220` logs `handoff.log`, `handoff222.log`
and `reader222.log`. No installed binary, live session, hardware or
Windows test was involved.
