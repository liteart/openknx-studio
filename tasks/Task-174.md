# Task-174: Correlate two switch commands with independent feedback

| Field | Value |
|---|---|
| Task ID | Task-174 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download functional test |
| Requirement references | [R-010, R-022, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and owned loopback |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-173](Task-173.md) are Done.
[Task-027](Task-027.md) DR-004 requires an observed functional change.
A successful download or an indicated command alone cannot prove this.
Use only the public API of the separately pinned Task-173 fork for this
[experiment](../docs/POC-C-DOWNLOAD-PLAN.md). Keep the already selected
compiler and writer unchanged.

## Requirements and acceptance

- [x] AC-001. Require distinct selected command and feedback groups,
  two distinct expected sources, explicit non-Secure DPT 1.001 inputs
  and a known starting state. Match only a completed observation with
  confirmed gateway closure. Preserve uncertainty for incomplete evidence.
- [x] AC-002. Require exactly two ordered command and feedback pairs.
  The two transitions must be opposite, change the starting state, and
  return to it. Check each indicated source and group. A mismatched
  state, extra event, medium repetition or ambiguous order cannot pass.
- [x] AC-003. Exercise the complete typed receiver and evaluator through
  an owned local peer. Send no group or management requests. Keep
  unrelated traffic, installation details and credentials out of reports.
  Never represent the result as proof of physical presses or light output.

## Tests and limits

Cover both initial states, repeats at both layers, unrelated traffic,
competing sources, unchanged and missing state reports, order,
cancellation and missing close. Run formatting, locked offline build
and lint, scoped tests and repository checks. No live endpoint or
automatic press simulation on the installation. Actual observation,
press attribution and human confirmation remain with Task-027.

## Completion record

### Technical acceptance · 2026-12-29

Editor `4c2ace151572429bf589d0f1d4abef3728af6972`, passive fork
`7c444cb48a1960e967adb744180db5b35d0ea2ee`, macOS 27.2.1 arm64, Rust 1.99.1.
The [reproduction instructions](../docs/POC-C-DOWNLOAD-PLAN.md#reproducing-the-feedback-experiment)
use an exact temporary export, the original fork peer and no private
product or installation data. Independent static review passed.

Unfiltered metadata initially required an uncached Android dependency.
The verifier now asks Cargo for the current compiler host and keeps
offline mode. The wrong fork and unsupported arguments were rejected.
Only the `dpt` root feature was active.

| Command | Result |
|---|---|
| `python3 -IB poc/product-download/function-proof/verify.py` | Six policy tests passed without sockets |
| `python3 -IB poc/product-download/function-proof/verify.py --loopback` | Six policy and four UDP integration tests passed |
| Rust formatting, locked offline Clippy with warnings denied, `git diff --check`, `python3 -B scripts/check_project_scope.py` | PASS |

Both starting states passed with unrelated group traffic and a tunnel
retry. Competing sources in each position, a marked media repetition,
a missing or extra event, reordered or unchanged state, interruption
and lost close confirmation all prevented a positive result.

Private logs in `private/evidence/task174-switch-feedback-20261229/`

| File | SHA-256 |
|---|---|
| `host-offline.log` | `4498fe2ac1c40009cceaa0322df102cc23758cd6a88d143155f8f877322a26b5` |
| `first-loopback.log` | `ed974e26f792a5359b06720c44770e72b429983e106862d02d2e9e07312c9486` |

NOT RUN for real devices, physical press attribution, light output and
Windows. The policy consumes supplied source, type and initial-state
facts. It cannot verify them independently.
