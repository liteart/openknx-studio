# Task-208: Compare a switch observation selection with a released device readback

| Field | Value |
|---|---|
| Task ID | Task-208 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / poc/product-download functional test |
| Requirement references | [R-010, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-173](Task-173.md),
[Task-174](Task-174.md), [Task-179](Task-179.md), [Task-180](Task-180.md),
[Task-182](Task-182.md), [Task-189](Task-189.md) and [Task-193](Task-193.md)
are Done. [Task-027](Task-027.md) DR-004 and AC-002 need evidence
from the same selected switch. The [passive observer](../docs/POC-C-DOWNLOAD-PLAN.md#passive-observation-command)
checks one selection in isolation. It can accept a different but valid
group, source or gateway without the [independent device After](../docs/POC-C-DOWNLOAD-PLAN.md#independent-device-after-selection).
Offer a separate offline consistency check for that handoff. Follow
[AGENTS.md](../AGENTS.md) and the [functional observation contract](../docs/POC-C-DOWNLOAD-PLAN.md#functional-switch-observation).

## Acceptance criteria

- [ ] AC-001. Add one explicit offline observer command
  `--check-observation-link` with the observation input SHA-256 and
  the independently released readback SHA-256. Check all three fixed
  private files, their bounds, both references, the two complete
  readback lines and their common selection digest. Require a schema 4
  device After, successful image comparison and all 13 confirmed
  sections. Reject incomplete, inconsistent or ambiguous evidence.
- [ ] AC-002. Match the gateway, target individual address and selected
  group to the proposed command source and group. Preserve the existing
  observation policy, its fresh window and the historical reader's
  separate clock. Give no credit for current routing, source
  authentication, provenance, device function or physical effect.
  Keep the existing two commands and their argument limits unchanged.
  The new check must never open a tunnel or create a receipt.
- [ ] AC-003. Test the exported command with synthetic linked evidence
  and repinned substitutions, including source, group, gateway, report,
  image, closure and clock mismatches. Cover prior modes, wrong pins,
  duplicate keys, incomplete or extra records and unsafe files. Repeat
  the existing owned loopback tests and repository checks.

## Constraints

Use the Task-173 fork and existing observer dependencies. Keep the
independent reader, writer, protocol fork and protected installation
unchanged. The consumer checks consistency using a trusted release
reference. It cannot issue the reference or replace a successful
reader run. No live device access, approval, key or real writer
evidence is involved in this experiment.

## Completion record

The standalone input check accepted five well-formed synthetic
selections without any readback file. The previous executable did
not offer the additional comparison. Implementation pending.
