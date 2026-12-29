# Task-170: Rebuild the selected plan from protected replacement inputs

| Field | Value |
|---|---|
| Task ID | Task-170 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-021, R-022, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS protected-store fixtures and pinned product |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-166](Task-166.md), [Task-167](Task-167.md), [Task-168](Task-168.md) are Done.
The [protected selection](../docs/POC-C-DOWNLOAD-PLAN.md#protected-selection-for-review)
pins a proposal but cannot reproduce the selected plan. Until now the
temporary broker tests have constructed the target and review material in
Rust. Make the broker reconstruct the plan from fixed local inputs.

## Requirements and acceptance

- [ ] AC-001. Under the predecessor lock bind one bounded, strict operation
  record and the registered product archive. Reject alternate paths, extra
  fields, duplicate keys, positional arrays, unexpected file metadata,
  unsupported profiles and Secure. Keep credentials out of this format.
- [ ] AC-002. Use only the selected profile, fixed change and binding type.
  Check the target against the predecessor. Compile and match the
  independent plan digest. Derive the scope and review texts on the
  service side. Require a complete separate starting sample and match the
  proposal against the selection before issuing a challenge.
- [ ] AC-003. Recheck the protected inputs through reservation. Exercise a
  valid synthetic review with the actual registered archive. Reject
  cancellation, changed inputs, route or sample, corrupt archive and stale
  selection before any affected continuation.

## Tests and limits

Run the temporary offline and connected rehearsals, selected plan
regressions, formatting, Clippy, scope and whitespace checks. Keep the
existing property service unchanged. No installer, live operator, hardware
or origin claim for firmware evidence. Task-027 retains qualification.

## Completion record

Pending.
