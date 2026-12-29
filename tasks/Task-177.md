# Task-177: Build and verify a private check-only replacement candidate

| Field | Value |
|---|---|
| Task ID | Task-177 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Isolated offline macOS build and local code identity |

## Purpose and dependencies

[Task-172](Task-172.md), [Task-176](Task-176.md) are Done.
[Task-027](Task-027.md) DR-002 needs an independently identifiable
checker for the [local selection](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files).
The offline verifier builds a temporary binary. A shared target can
also contain a later connected rehearsal build. Neither an arbitrary
path to an executable nor a synthetic code hash is sufficient evidence
for the checker expected by Task-172.

## Requirements and acceptance

- [x] AC-001. Build only from a recorded committed editor snapshot,
  using the pinned offline proof, isolated target and toolchain.
  Retain the existing dependency lock and exclude connected rehearsal
  features. Require the offline tests and lint before exporting.
- [x] AC-002. Stage only the check-only helper and an inventory in a
  fresh private directory. Reuse the reviewed local ad-hoc signing and
  strict verification procedure. Record source revision, build inputs,
  architecture, executable digest and CDHash after signing. Reject
  unqualified binaries, extra files, unsafe metadata and altered bytes.
- [x] AC-003. Check the staged inventory independently against the
  expected inventory digest and artifact. Rehearse Task-176 preparation
  using the genuine code pins and synthetic route, with no installation,
  listener, enrollment, external contact or authorization.

## Tests and limits

Run packaging unit tests, the actual isolated macOS build and strict
code verification, rejection of tampering and repeat use, the disposable
offline preparation trial, formatting, scope and whitespace checks.
Preserve the original installed service. Never include the product,
operator, household details or credentials in the exported directory.
The ad-hoc signature supplies local code identity only. This is neither
distribution signing nor an installed startup check.

## Completion record

### Technical acceptance · 2026-12-29

Staging code `abe8be06452b67f23ceebf93fd63df0b463e1a32`, checker source `53e184baea86a1017fe5f72b431752e27d544dd5`,
macOS 27.2.1 arm64, Rust 1.99.1 and Node v25.6.1. The combined
offline lock and product pins match [Task-170](Task-170.md).
The checker is the sole exported executable. All connected peer and
installed startup paths remained inactive.

The initial test lacked the stager. The first file checks used an
unavailable Python xattr API. Switched to the same native tool used by
Task-153. The initial isolated proof failed without retaining its log.
The next run recorded 52 passes and one failure because the operator
page subprocess could not find Node. The isolated test path now includes
only the pinned launcher in addition to the toolchain and system paths.
No test was skipped. Independent static review passed.

Follow [the commands](../docs/POC-C-DOWNLOAD-PLAN.md#check-only-candidate-on-macos)
with a fresh name. The retained run used `review`. The stager invoked
the pinned offline verifier with a fresh target. Its locked build,
Clippy and 53 plus one tests passed. Five staging unit tests passed.
Strict signature validation, architecture and direct library checks
passed. The ten negative checks used a disposable copy. Repeating the
stage name failed without changing the original. Ruff 0.15.0 format (100 columns) and lint,
scope and whitespace checks passed.

The private trial used `python3 -IB private/evidence/task027-download-20261229/try_checker.py review <inventory-digest>`
after a separate `python3 -B experiments/task166-download-review/verify.py`.
Both output files matched the independent rendering with the actual
checker pins and a synthetic route. All 33 negative cases passed. No
operator or installed service participated.

| Private evidence | SHA-256 |
|---|---|
| `task177-checker-review.log` | `45d59cf43d1e16905782da3f22705b35c7b8de359776b7b22e2ec7203cf4e83e` |
| `task177-checker-review/checker-inventory.json` | `81aee0eb328083698b9950c00dfabef43e7502e65da09d2059b212e321d71e13` |
| `task027-download-20261229/try_checker.py` | `4505ea958d6ee343839b3bf77ead3195e6426b98ad9e7a27c3cf6232746726ec` |
| `task166-download-approval-20261229/t177-review-trial.log` | `10e1599be9812958b3e0fc85fa89773d900ed9cb548302463c2bc9fe7ef7913f` |

The inventory identifies this build only. A new build may differ.
Code identity does not establish provenance of operator records or
authority to install, connect or program. Hardware and installed
checks NOT RUN.
