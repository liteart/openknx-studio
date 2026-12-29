# Task-179: Record a bounded passive observation of the selected switch and feedback

| Field | Value |
|---|---|
| Task ID | Task-179 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download functional test |
| Requirement references | [R-010, R-022, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and owned UDP loopback |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-173](Task-173.md), [Task-174](Task-174.md) are Done.
[Task-027](Task-027.md) DR-004 needs an independent observation of the
temporary binding after the writer has closed. [Task-174](Task-174.md)
implements the [assessment](../docs/POC-C-DOWNLOAD-PLAN.md#functional-switch-observation)
in tests only. There is no observation command or durable result. Keep
the active writer and the installed property service independent.

## Requirements and acceptance

- [ ] AC-001. Add a small unprivileged Rust observer with a separate
  offline check. Require an explicit observation command and a matching
  digest of a private bounded input selecting the gateway, switch,
  feedback, sources, DPT declarations, initial state, evidence references
  and a short exclusive time window. Reject ambiguous, stale or Secure
  inputs before any connection. Accept no credential or send operations.
- [ ] AC-002. Use only the pinned Task-173 public passive API for a
  single plain UDP tunnel, bounded observation, explicit cancellation
  and independent closure. Reserve the evidence destination durably
  before contact. No discovery, management request, group request, retry
  or resume. Record uncertain contact and failed cleanup honestly.
- [ ] AC-003. Preserve only selected typed events, relative times,
  counts, status and closure in a bounded private record bound to the
  input. Use the Task-174 assessment for the two indicated transitions.
  Never infer a physical effect, download success or authenticated source.
  Prove refusal, orderly end, missing feedback, cancellation and uncertain
  closure using the existing owned loopback peer and the actual command.

## Tests and limits

Run formatting, locked offline lint and tests, synthetic UDP command
tests, scope and whitespace checks. Verify the fork, features and
combined lock. Keep the build isolated from the writer. Live observation
requires the selected route, a completed download, confirmed session
retirement, current source mapping, a known initial state and an operator
ready to press the button. No physical observation or programming is
authorized by this task.

## Completion record

Pending.
