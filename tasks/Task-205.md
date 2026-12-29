# Task-205: Check the original WPF availability query for side effects and suppressed failures

| Field | Value |
|---|---|
| Task ID | Task-205 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md), [Task-202](Task-202.md), [Task-204](Task-204.md) are Done.
[Task-013](Task-013.md) requires a benign original UI trigger. The
[group menu map](../docs/DCA-GROUP-AVAILABILITY.md) identifies a
candidate. The map checks selected guards but does not inventory
all direct calls, stores or exception handlers in its availability
getter. The [owned test](Task-204.md) establishes no original behavior.
Examine the candidate before integrating any original request.
Follow the [DCA contract](../docs/DCA-CONTRACT.md),
[private input decision](../docs/ADR-005-owner-authorized-private-dependencies.md)
and [guarded metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [ ] AC-001. Extend the restricted metadata experiment with a separate
  fixed query profile for the pinned DCA. Keep the old profile and both
  original execution guards intact. Check the selected command, view,
  target, busy check, availability cache and handler identities. Do
  not load original assemblies or instantiate WPF resources.
- [ ] AC-002. Inventory direct calls, relevant field access and exception
  handling along the selected original handler and its two manager
  getters. Identify any covering handlers for the SDK query. Reconcile
  the result with the existing pinned SDK callback evidence and flag
  possible side effects or denial masking. Distinguish static references
  from observed behavior. Stop on a conflict.
- [ ] AC-003. Prove bounded reads and report validation with owned
  negative tests and repeated restricted readings. Document the evidence,
  limitations and the consequence for a possible isolated observation.

## Required checks

Run the metadata worker and wrapper tests, project checks and the
existing bus denial guard tests. Require write and network denial in
the restricted reader before opening a private input. Verify the wrong
image and a changed report fail. No original execution, SDK runtime,
command dispatch, live traffic or change of any access control.

## Completion record

Pending.
