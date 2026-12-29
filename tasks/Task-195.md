# Task-195: Pin the updated Windows compiler and paired OS facades for the reference host

| Field | Value |
|---|---|
| Task ID | Task-195 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/dca-host (C#/.NET) |
| Requirement references | [R-001, R-007, R-011, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Owned Windows build and containment checks, offline receipt comparisons |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md) are Done.
[Task-010](Task-010.md) needs a new Windows observation. On the selected
development guest the built-in compiler and both GAC files differ from
the November evidence. The private 42-file reference set is unchanged.
Keep [the clean-host contract](../docs/POC-CLEAN-HOST-CONSTRUCTOR.md),
[the selected DCA](../docs/REFERENCE-DCA.md),
[guest observation](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md)
and [process containment](../experiments/dca-constructor/TASK013-PROCESS-CONTAINMENT.md)
in force. Follow [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Verify and record the exact Windows compiler, OS assembly
  identities, lengths, hashes and signature observations. Admit only a
  complete reviewed profile at build and runtime. Preserve the prior
  build and historical receipts. Keep the staged netstandard input
  independent of the GAC copy. Never substitute a manufacturer DLL.
- [ ] AC-002. Distinguish the exact new and historical 45-event profiles
  in the offline observation check. Bind the selected profile to the
  observed Windows environment. Reject mixed pairs and changed inputs.
- [ ] AC-003. Build the owned C#5 x64 host with the six pinned reference
  assemblies on the selected guest. Verify source and output hashes.
  Run the owned child-containment cases on that Windows image.

## Checks and limits

Retain an observation of the old guard refusing the new inputs. Run
the scoped policy tests, offline comparator and standard repository
checks. Record each Windows command and result separately. No vendor
execution, firewall change, bus access or phase decision is part of
this increment. Original runtime evidence remains in Tasks 010 and 013.

## Completion record

Pending.
