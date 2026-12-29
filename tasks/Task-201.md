# Task-201: Trace the original MDT group menu availability query

| Field | Value |
|---|---|
| Task ID | Task-201 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-024, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Restricted static compatibility analysis on the pinned private reference |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md) are Done.
The current [Task-013](Task-013.md) diagnostic calls an SDK entry
before constructing the original UI. Its status alternative can
reach an authorization change. Identify the narrower original
command availability query without executing any menu item.
Read [AGENTS.md](../AGENTS.md), [the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md),
[the private reference](../docs/REFERENCE-DCA.md) and
[the guarded metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [ ] AC-001. A fixed, bounded metadata experiment reads only the
  pinned original DCA in the restricted child after the existing
  negative probes. Refuse a different identity or incomplete report.
  Keep original inputs, raw metadata and results private. Never load
  the target assembly, instantiate its resources or invoke its code.
- [ ] AC-002. Relate the group control, its menu resource and command
  references to the original registration, availability handlers,
  device-address guard and SDK availability request. Report only the
  observed relationships and preconditions. Preserve unresolved
  routing, timing and other effects as runtime questions.
- [ ] AC-003. Verify synthetic negative cases, repeated deterministic
  results on the unchanged reference, input and output restrictions,
  source and evidence identities. Record how the result constrains
  a possible later isolated UI test. Keep the existing runtime guard.

## Required checks

Exercise malformed or ambiguous binding evidence, call or identity
mismatch, missing or altered input, unsupported records, report drift
and the existing metadata wrapper and project checks. Retain both
restriction results for each real run. This investigation provides
no runtime denial receipt. A menu action, addressed project fixture,
new original UI execution and any bus operation remain outside it.

## Completion record

Pending.
