# Task-207: Trace startup references to the original main dialog content

| Field | Value |
|---|---|
| Task ID | Task-207 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md), [Task-205](Task-205.md), [Task-206](Task-206.md) are Done.
The archived original UI entry refers to the main dialog constructor.
[The selection map](../docs/DCA-GROUP-AVAILABILITY.md#from-the-main-dialog-to-the-group-tree)
identifies a toolbar handler but leaves startup selection open. Before any
navigation, [Task-013](Task-013.md) needs to distinguish which content
assignments the main dialog can make directly during construction and
which ones appear in other handlers. Follow [AGENTS.md](../AGENTS.md),
[the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md)
and the [restricted metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [ ] AC-001. Inspect the fixed main dialog declaration and constructor
  on the pinned original in the restricted child. Inventory bounded
  direct references to its commissioning getter, content setter and
  content field. Identify relevant calls or delegate references in the
  constructor and distinguish other callers of the selected accessors.
- [ ] AC-002. Compare these observations with the archived UI entry
  and prior toolbar evidence. Identify alternate content references
  where supported. Record gaps in coverage, including indirect effects,
  event delivery, branch reachability and actual active content. Give
  no execution, navigation or isolation credit.
- [ ] AC-003. Require a fixed report identity and two deterministic
  private observations, both restriction probes and bounded input and
  output. Test missing or ambiguous targets, malformed or changed
  reports and cross-profile substitution. Preserve prior profiles
  and both original bus guards.

## Required checks

Run owned worker and Python wrapper tests, the guarded reads and
wrong-image rejection, denial tests and repository checks. Keep raw
reports private. Do not load or execute manufacturer code, resolve
literal strings for this inquiry, drive the UI or access hardware.
An absent direct reference cannot establish the absence of a handler.

## Completion record

Static experiment pending. No change to the runtime or the PoC gate.
