# Task-206: Identify how the original MDT window selects its commissioning view

| Field | Value |
|---|---|
| Task ID | Task-206 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md) and [Task-205](Task-205.md) are Done.
The [visible window records](Task-010.md#visible-original-ui-checkpoint--2026-11-02)
name a main dialog. The [group query](../docs/DCA-GROUP-AVAILABILITY.md)
targets a different control. The old toolbar handler report identifies
a getter and a setter but leaves the control type and effects of both
accessors open. [Task-013](Task-013.md) needs to distinguish displaying
a view from starting a commissioning operation.

Follow the [DCA contract](../docs/DCA-CONTRACT.md), [private input decision](../docs/ADR-005-owner-authorized-private-dependencies.md)
and [restricted reader procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [ ] AC-001. Extend the fixed restricted metadata experiment for the
  pinned original, retaining existing profiles and both execution guards.
  Check the actual toolbar handler and the exact target identities and
  signatures of the selected getter and setter.
- [ ] AC-002. Inventory the direct construction, calls, fields and
  exception regions of the selected methods. Identify the relationship
  to the group view where supported. Distinguish view selection from the
  separate action inside the view. Record uncertainty, other effects and
  remaining conditions for an isolated observation.
- [ ] AC-003. Reconcile the result with the archived UI and handler
  observations. Demonstrate bounded reading, repeated restricted results,
  input identity and rejection of malformed or altered evidence.

## Required checks

Run the metadata worker and wrapper tests, project checks and existing
denial guard tests. Require the existing child write and network
restrictions before each private read. Check the wrong image, altered
report, ambiguity and unsupported body shapes. Keep manufacturer bytes
and raw observations private. No original assembly loading, class
construction, navigation, command, vendor execution or bus access.

## Completion record

Pending the restricted observation and review.
