# Task-171: Collect the five readback spans in short confirmed sessions

| Field | Value |
|---|---|
| Task ID | Task-171 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Loopback UDP with the pinned independent peer |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-167](Task-167.md), [Task-170](Task-170.md) are Done.
The [controlled starting sample](Task-027.md#complete-read-only-starting-sample--2026-12-29)
completed in short sections after a longer read failed. The current
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
still uses a single large session before the operator review.

## Requirements and acceptance

- [ ] AC-001. Read the five exact spans as 13 ordered sections up to 96
  bytes, with existing typed reads of up to 12 bytes. Open a new session
  per section, check the target, path, clear Device Control and loaded
  states, and confirm device and gateway cleanup before continuing.
- [ ] AC-002. Keep one exclusive lock, sampling fence and overall deadline.
  Never return partial data. Stop on cancellation, expiration, malformed
  response, identity or state change, or uncertain cleanup. Preserve a
  blocking fence if closure is uncertain. No section can be resumed.
- [ ] AC-003. Verify the range schedule and negative cases, then reproduce
  the exact sample and challenge on loopback using the protected inputs.
  Preserve the single connected programming procedure and the independent
  post-restart check.

## Tests and limits

Run the connected and offline broker rehearsals, formatting, Clippy,
scope and whitespace checks. No installation or physical traffic. A
sequential sample does not establish atomicity, hardware reliability
or a sufficient dispatch deadline. Keep the existing final read and the
last in-session comparison before unload unchanged.

## Completion record

Pending.
