# Task-202: Trace the SDK address condition for the DCA fixture

| Field | Value |
|---|---|
| Task ID | Task-202 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-024, R-028, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md) are Done.
The [original availability query](../docs/DCA-GROUP-AVAILABILITY.md)
can skip the SDK when the device lacks an individual address. The
[existing fixture](../experiments/dca-constructor/ProjectConstructorProbe.cs)
supplies an empty nullable address. Determine what the two pinned SDK
assemblies establish before proposing an isolated UI trial for
[Task-013](Task-013.md). Follow [the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md) and
[the static SDK procedure](../docs/DCA-SDK-STATIC-FACTORIES.md).

## Acceptance criteria

- [ ] AC-001. Add a fixed, bounded read of the SDK and ObjectModel
  metadata under the existing restrictions. Check both original input
  identities before analysis. Keep the original files and raw evidence
  private. No SDK loading, reflection invocation or device operation.
- [ ] AC-002. Identify the actual SDK device property, its address
  dependencies and the address parameter in the selected factory.
  Distinguish static facts, unresolved branches and required runtime
  observations. Document what this means for the current fixture.
- [ ] AC-003. Check owned positive and negative cases, input and report
  integrity, reproducibility on both pinned inputs and absence of changes
  to the launcher and host. Record source, checks and evidence identities.

## Required checks

Exercise missing, altered, ambiguous or incomplete evidence and refusal
on a failed restriction, repeat the pinned read under the guarded wrapper,
and run the related regression and repository checks. Keep the original
runtime guard. An addressed fixture, Windows execution, denial evidence
and any interaction with hardware are outside this static investigation.

## Completion record

Pending.
