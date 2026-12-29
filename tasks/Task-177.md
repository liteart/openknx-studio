# Task-177: Build and verify a private check-only replacement candidate

| Field | Value |
|---|---|
| Task ID | Task-177 |
| Status | In progress |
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

- [ ] AC-001. Build only from a recorded committed editor snapshot,
  using the pinned offline proof, isolated target and toolchain.
  Retain the existing dependency lock and exclude connected rehearsal
  features. Require the offline tests and lint before exporting.
- [ ] AC-002. Stage only the check-only helper and an inventory in a
  fresh private directory. Reuse the reviewed local ad-hoc signing and
  strict verification procedure. Record source revision, build inputs,
  architecture, executable digest and CDHash after signing. Reject
  unqualified binaries, extra files, unsafe metadata and altered bytes.
- [ ] AC-003. Check the staged inventory independently against the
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

Pending.
