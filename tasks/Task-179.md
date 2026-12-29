# Task-179: Record a bounded passive observation of the selected switch and feedback

| Field | Value |
|---|---|
| Task ID | Task-179 |
| Status | Done |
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

- [x] AC-001. Add a small unprivileged Rust observer with a separate
  offline check. Require an explicit observation command and a matching
  digest of a private bounded input selecting the gateway, switch,
  feedback, sources, DPT declarations, initial state, evidence references
  and a short exclusive time window. Reject ambiguous, stale or Secure
  inputs before any connection. Accept no credential or send operations.
- [x] AC-002. Use only the pinned Task-173 public passive API for a
  single plain UDP tunnel, bounded observation, explicit cancellation
  and independent closure. Reserve the evidence destination durably
  before contact. No discovery, management request, group request, retry
  or resume. Record uncertain contact and failed cleanup honestly.
- [x] AC-003. Preserve only selected typed events, relative times,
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

### Technical acceptance · 2026-12-29

Editor `2bbe556b71b333ab3a32ff3db379b9d1588d83c9`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6.
Use the [command and input format](../docs/POC-C-DOWNLOAD-PLAN.md#passive-observation-command)
and [Task-173 revision](Task-173.md#technical-acceptance--2026-12-29).
The temporary observer uses only the dpt feature. The original fork
lock remains unchanged. The combined observer lock SHA-256 is
`11b89d1b57eace8609456c1ef4fc6ce8156be8ca4e7ed2a649b500c50dfc81e4`.
The offline export reuses exacl 0.13.0 (MIT) at the Task-153 dependency revision
`18275aa1a82aae9a786b108b0db0992a4d06e6e2`.
All registry entries were matched against existing project locks.

The first build needed an explicit byte-wise digest rendering and
three-component address types. Independent review found a possible
console stall before tunnel closure and additional macOS access grants
missed by Unix mode checks. The new native ACL test failed before the
correction. Directory, input and output checks now inspect open
descriptors. No console writes occur while the tunnel is held.
Repeat static review passed.

| Command in `poc/product-download/function-proof` | Result |
|---|---|
| `python3 -IB observer_check.py --build-observer` | 13 offline tests passed, private binary exported |
| `python3 -IB observer_check.py --loopback` | 13 offline and three command tests passed |
| `python3 -IB verify.py --loopback` | Six policy tests and four peer tests passed |
| rustfmt, locked offline Clippy with warnings denied, Ruff format and lint, scope and whitespace | PASS |

The peer required the expected acknowledgments and close, including
after interrupt. Competing indications, a missing response and missing
close were inconclusive. Existing output blocked a second attempt
before contact. A conflicting first record also prevented completion.
The hardware command was never invoked against the household.

The private `python3 -IB private/evidence/task027-download-20261229/check_observer.py <binary> <binary-sha256>`
trial supplied only the historical routing, loopback and a synthetic
readback reference. Both initial states passed offline checking. Fourteen
invalid cases were refused. No receipt was created. Trial script SHA-256
`685cba1b2492f1d9a7ad87cc01d56bd1a074f91950c5f565beb111117ec3eb41`.
Private binary SHA-256
`e69d56bb74cc2723d56a9297586646f8c49176d6e074250fa8bbaf73a74ae0fb`.

Private logs in `private/evidence/task173-passive-group-20261229/`

| Log | SHA-256 |
|---|---|
| `t179-acl1.log` | `fea8dc2f120a1064a34ee16faf170f9d7260f9b95fa0ec1509a7b7d5a499e935` |
| `t179-local-acl1.log` | `0fb785e956dc0120b9a1bc9cfb54e37babedd8934f6901a791ebae6f334b7256` |
| `t179-acl1-private.log` | `dfc8bc97f45a1f5f05190611423dbfa9ed69dbbca6d9541e3d0ce7098e1f4d73` |
| `t179-linked.log` | `6ef971070881878dd501d6356a3ad56dee2d5bac81ec6d78cacabc74652d3460` |
