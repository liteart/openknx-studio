# Task-180: Independently acquire and compare the selected post-download image

| Field | Value |
|---|---|
| Task ID | Task-180 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download readback |
| Requirement references | [R-010, R-022, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and owned UDP loopback |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-171](Task-171.md), [Task-179](Task-179.md) are Done.
[Task-027](Task-027.md) DR-003 and TEST-002 require an independent
configuration comparison after a download. [Task-179](Task-179.md)
can record the reference to that evidence. The available connected
postcheck is confined to the synthetic writer. The prior one-time
baseline acquisition cannot be replayed as current evidence.

## Requirements and acceptance

- [ ] AC-001. Provide an explicitly selected unprivileged postcheck for
  the one compiled switch profile. Default to offline. Check private
  material, target, plan and operation digests and the declared retired
  writer before contact. Accept no credentials, user-chosen read offsets
  or write requests. Keep Secure and write features disabled.
- [ ] AC-002. Independently acquire the five exact spans in bounded
  sessions with repeated identity, status and capacity checks using only
  the pinned public fork API. Preserve cancellation, primary failure,
  both closure outcomes and incomplete evidence with no retries.
  Compare via the existing After comparator only when complete.
- [ ] AC-003. Reserve a private durable observation record before
  contact. Bind the completed result to the supplied input, observed
  image, plan and closure records. Require an exact match, stable scope
  and confirmed cleanup to report a match. No inference of physical
  effect, accessibility, program approval or successful download.

## Tests and limits

Use the [readback procedure](../docs/POC-C-DOWNLOAD-PLAN.md) and
the Task-165 fork. Test exact and changed simulated observations, short
or missing reads, cancellation, identity and closure failures and the
actual command against an owned local peer. Verify the locked build,
feature set, lint, formatting, scope and existing observation regressions.
No installation or device contact during implementation. Live observation
requires an actual preceding operation, verified writer retirement and
a separately confirmed route and target.

## Completion record

Pending.
