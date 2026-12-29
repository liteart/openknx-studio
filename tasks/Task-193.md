# Task-193: Verify the closed device writer transcript before independent image readback

| Field | Value |
|---|---|
| Task ID | Task-193 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / independent image reader |
| Requirement references | [R-010, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Read-only macOS proof, synthetic device records and local reader regression |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-180](Task-180.md), [Task-182](Task-182.md), [Task-183](Task-183.md), [Task-189](Task-189.md), [Task-190](Task-190.md), [Task-192](Task-192.md) are Done.
[Task-027](Task-027.md) needs an independent image comparison after
confirmed writer retirement. The existing independent reader accepts
only the rehearsal terminal and loopback. Read [the writer limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment),
[terminal records and release](../docs/POC-C-DOWNLOAD-PLAN.md#terminal-records-and-release),
[the reader contract](../docs/POC-C-DOWNLOAD-PLAN.md#reader-acceptance-of-a-closed-writer-journal)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Require an explicit independent device After selection
  with the exact route, direct line, identity, different Before, original
  proposal, compiled plan and full journal digest. Require a separate
  trusted post-retirement reference, the private selected port, an
  exclusive read window and explicit offline versus read commands.
  Preserve the existing Before and local rehearsal interfaces.
- [ ] AC-002. Recompile the selected product and verify every ordered
  journal entry, the exact terminal type, four confirmed closures,
  pre-write image and final image, measured duration, dispatch reserve
  and time limits. Reject later refusals or mismatched evidence before
  intent or contact. The read-only command must preserve the distinction
  between an image comparison, functional evidence and recovery.
- [ ] AC-003. Retain the independent read-only build, existing private
  file limits, ownership, rechecks and closure requirements. No automatic
  contact, credentials, write features, direct access to the protected
  store or fallback from one proof purpose to another.

## Required checks

Use an explicitly synthetic device-format record for offline checks
only. Cover exact acceptance, journal or selection substitution, time
boundaries, purpose confusion, missing or stale reference, later refusal
and wrong starting image. Run the independent reader with the local
simulator and the protected rehearsal handoff. Record actual hashes
and commands. Transfer from a real qualified host and physical readback
remain hardware evidence for Task-027.

## Completion record

Pending.
