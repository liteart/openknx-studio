# Task-170: Rebuild the selected plan from protected replacement inputs

| Field | Value |
|---|---|
| Task ID | Task-170 |
| Status | Done |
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

- [x] AC-001. Under the predecessor lock bind one bounded, strict operation
  record and the registered product archive. Reject alternate paths, extra
  fields, duplicate keys, positional arrays, unexpected file metadata,
  unsupported profiles and Secure. Keep credentials out of this format.
- [x] AC-002. Use only the selected profile, fixed change and binding type.
  Check the target against the predecessor. Compile and match the
  independent plan digest. Derive the scope and review texts on the
  service side. Require a complete separate starting sample and match the
  proposal against the selection before issuing a challenge.
- [x] AC-003. Recheck the protected inputs through reservation. Exercise a
  valid synthetic review with the actual registered archive. Reject
  cancellation, changed inputs, route or sample, corrupt archive and stale
  selection before any affected continuation.

## Tests and limits

Run the temporary offline and connected rehearsals, selected plan
regressions, formatting, Clippy, scope and whitespace checks. Keep the
existing property service unchanged. No installer, live operator, hardware
or origin claim for firmware evidence. Task-027 retains qualification.

## Completion record

### Technical acceptance · 2026-12-29

PASS for [the temporary protected reader](../docs/POC-C-DOWNLOAD-PLAN.md#protected-replacement-material)
at editor `2ae10debaf7bc025760e1921dfd7a239a79a3668` on macOS 27.2.1 arm64.
Used Rust 1.99.1 and the [same product, fork and simulator pins](Task-169.md#technical-acceptance--2026-12-29).
The coordinator ran the checks. Independent static review passed.

The first test build failed on the missing prepared fixture and a test
comparison requiring Debug for a private target. The final test uses
equality without printing the identity. The reader checks the 601,604
registered bytes under the lease. The offline copy now uses the
product's pinned knust dependency for typed addresses and DPTs in the
library, with the same lock and disabled default features.

| Reproduction | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 45 common tests and one client test passed |
| [Connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal) with [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer) | 51 including common tests and six client tests passed |
| [Plan regressions](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) | 87 product and four peer tests passed. Identical preview |
| Rust formatting, Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The prepared fixture reproduced the plan and proposal from a separate
synthetic sample and reached a durable journal with a software assertion.
A changed target, group, sample, firmware, review text or product failed.
Tests also rejected stale selections, Secure, cancellation, unknown,
duplicate and positional fields, links and altered permissions. Changing
the material or product before sampling or during a pending challenge left
the execution directory empty.

Private logs under `private/evidence/task166-download-approval-20261229/`

| File | SHA-256 |
|---|---|
| `t170-final-proof.log` | `e1061262618ae9003f7a0e3d2310f3f53cd85ed403750b3360ad3d8731bc91d8` |
| `t170-final-local.log` | `57cf75ae78b475186a42c99329c387fa4218a89a2191a20f00186b20900266da` |

No privileged storage, operator, connected physical route or installation
was exercised. The new selection schema belongs to the temporary proof.
