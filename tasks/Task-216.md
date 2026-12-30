# Task-216: Allow more review time for a new device replacement

| Field | Value |
|---|---|
| Task ID | Task-216 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Owner | Primary coordinator and Rust implementation agent |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-187](Task-187.md), [Task-190](Task-190.md),
[Task-194](Task-194.md), [Task-196](Task-196.md), [Task-203](Task-203.md)
and [Task-212](Task-212.md) are Done. The owner requested more time
before [Task-027](Task-027.md) proceeds. The previous rehearsal left at
most 9.467 seconds for review, authentication and input combined.
Follow the [operating limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment)
and retain every dispatch and delivery reserve.

## Acceptance criteria and checks

- [ ] AC-001. Bound a new device replacement session to 200 seconds
  from startup. Bound the device operation from issuance on both clocks
  and respect earlier proposal, connection and cancellation limits.
  Never renew an existing window. Retain the 120-second authentication
  limit, 110-second browser cap and 30-second terminal cap. Keep property,
  diagnostic and proposal-only operations at their previous limits.
- [ ] AC-002. Exercise the real local HTTP and journal capture path with
  synthetic approval and declined terminal input. Debit 12.533 seconds
  before review, 96 seconds for dispatch and two seconds for delivery.
  Check the exclusive cutoff and absence of dispatch. Retain the short
  session and expiry controls. Test the separate time limits.
- [ ] AC-003. Run the focused transfer, connected, offline and repository
  checks from Task-212. Review the changes independently and record exact
  revisions, commands, evidence and remaining limitations.

This task changes source and uses local fixtures only. No installation,
credential enrollment, privileged service, real hardware, operator
qualification or phase decision is part of the test. A new executable
must be qualified separately before use. Historical evidence retains
the limits in effect at the time.
