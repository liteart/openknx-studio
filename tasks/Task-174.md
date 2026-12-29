# Task-174: Correlate two switch commands with independent feedback

| Field | Value |
|---|---|
| Task ID | Task-174 |
| Status | In progress |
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

- [ ] AC-001. Require distinct selected command and feedback groups,
  two distinct expected sources, explicit non-Secure DPT 1.001 inputs
  and a known starting state. Match only a completed observation with
  confirmed gateway closure. Preserve uncertainty for incomplete evidence.
- [ ] AC-002. Require exactly two ordered command and feedback pairs.
  The two transitions must be opposite, change the starting state, and
  return to it. Check each indicated source and group. A mismatched
  state, extra event, medium repetition or ambiguous order cannot pass.
- [ ] AC-003. Exercise the complete typed receiver and evaluator through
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

Pending.
