# Task-168: Present the exact replacement review before the passkey prompt

| Field | Value |
|---|---|
| Task ID | Task-168 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline ceremony and simulated browser |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-166](Task-166.md) and [Task-167](Task-167.md)
are Done. [Task-027](Task-027.md) now has a protected selection reader at
`7621667`. The property browser describes automatic restoration of a single
property. The application replacement removes the previous links and
requires manual recovery. Provide a separate operator view for the
[replacement proposal](../docs/POC-C-DOWNLOAD-PLAN.md#review-of-a-temporary-replacement).

## Requirements and acceptance

- [ ] AC-001. Bind the exact proposal, effects, recovery, digest and deadline
  to the same pending challenge in Rust. Keep the existing property flow
  unchanged. Accept only a bounded credential response from the page.
- [ ] AC-002. Display the exact records as separate literal text. Require
  acknowledgement and a fresh user action before requesting a passkey.
  Reject a changed display, wrong operation and expired challenge. Treat a
  missing reply after submission as uncertain. Never report physical success.
- [ ] AC-003. Exercise the Rust and page contract together with synthetic
  enrollment, the real selected profile and a simulated DOM. Verify the
  resulting assertion through one durable journal creation. Cover errors,
  replay and denial without showing secrets in test output.

## Tests and limits

Repeat Task-166 checks, the connected rehearsal, simulated browser tests,
formatting, Clippy, project scope and whitespace checks. Preserve the fixed
local origin and one-use bootstrap protections. No installed helper, new
listener, real credential, real browser interaction or device access in
this proof. A qualified operator session, live display, physical execution
and [Task-028](Task-028.md) remain separate.

## Completion record

Pending.
