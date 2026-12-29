# Task-168: Present the exact replacement review before the passkey prompt

| Field | Value |
|---|---|
| Task ID | Task-168 |
| Status | Done |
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

- [x] AC-001. Bind the exact proposal, effects, recovery, digest and deadline
  to the same pending challenge in Rust. Keep the existing property flow
  unchanged. Accept only a bounded credential response from the page.
- [x] AC-002. Display the exact records as separate literal text. Require
  acknowledgement and a fresh user action before requesting a passkey.
  Reject a changed display, wrong operation and expired challenge. Treat a
  missing reply after submission as uncertain. Never report physical success.
- [x] AC-003. Exercise the Rust and page contract together with synthetic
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

### Technical acceptance · 2026-12-29

PASS for the [temporary operator page](../docs/POC-C-DOWNLOAD-PLAN.md#separate-operator-page).
Editor `2a849ee8efe6ae9203142b3f32102cbc92f6244e`, local connected fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, macOS 27.2.1 arm64,
Rust 1.99.1 and Node v25.6.1. The private product SHA-256 was
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
Used the same combined locks and simulator pins as Task-166 and Task-027.
The coordinator ran the checks. Independent static review passed for
the temporary proof.

The new test initially failed to compile without the presentation method.
With only the Rust side, it failed at the missing page. The integrated
test now drives a software assertion through the simulated page, verifies
its POST in Rust and returns the recorded digest to the waiting script
after creation of the step journal. Missing acknowledgement, scripted
events, changes before or during the prompt, swapped scope, expiry,
cross-origin requests, replay and extra fields are rejected. A lost
finish reply leaves the outcome uncertain.

| Reproduction | Result |
|---|---|
| `node --test experiments/task166-download-review/review_test.mjs` | 48 passed |
| [Task-166 commands](Task-166.md#technical-acceptance--2026-12-29) | 39 combined tests, nine standalone and one compile-fail doctest passed |
| [Connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal) with [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer) | 43 passed including common tests. Five simulated ceremonies and one rejection before challenge |
| `node --test browser_test.mjs` in the original broker | Nine passed |
| [Plan regressions](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) | 87 product and four in-memory peer tests passed. Preview matched |
| Rust formatting, Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

Private logs under `private/evidence/task166-download-approval-20261229/`

| File | SHA-256 |
|---|---|
| `page-dom.log` | `8ae93b78e0c2167d405f82055fd74de9823124133e1ee68fabecd920c97026b9` |
| `page-rust.log` | `6363733792616a2e84e634404aed9e1837f35c16da3d5ff0ac19d65ac84f840d` |
| `page-udp.log` | `6e8a04a2709bd06bdda5d0207874562977089f5ea1e2f269a34c1b3d4f2cbf01` |

NOT RUN for the installed service, real browser, human verification and
hardware. Request routing used in-memory HTTP request objects. The DOM
and credential API were simulated. The proof cannot establish whether
an operator saw the page. No physical authorization was obtained.
