# Task-185: Bind the continuous starting observation to the protected device selection

| Field | Value |
|---|---|
| Task ID | Task-185 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline checks and a pinned loopback peer with a synthetic target |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-170](Task-170.md), [Task-171](Task-171.md), [Task-172](Task-172.md), [Task-181](Task-181.md), [Task-182](Task-182.md), [Task-183](Task-183.md) are Done.
[Task-027](Task-027.md) needs a fresh observation on the locked physical
selection before offering an operator review. The registered one-session
measurement established the read shape only. The current connected review
samples only the rehearsal in separate sections.

Use [the download and operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md), and the fork's public typed services. This task
ends with a checked, in-memory starting observation and proposal under
the original lock. No challenge, key request, write, restart, installation
or real connection is part of this change. The test build must route
device observations exclusively to a local synthetic peer.

## Acceptance criteria

- [ ] AC-001. Only an admitted operator bound to the qualified host,
  held predecessor lease and exact protected physical material can
  prepare this read. Select the private IPv4 gateway at the fixed port
  and target only from the locked inputs. Preserve the existing
  rehearsal guards. Reject changes, expiration and cancellation before
  contact. Reserve the durable sampling marker before any connection.
- [ ] AC-002. Use one continuous management session with a bounded
  lifetime under the original clocks. Check path capacity, descriptor,
  operating mode, target and application identities and three loaded
  objects. Read the exact five spans with no authorization or mutation.
  Preserve attempted cleanup outcomes on failure. An uncertain closure
  must keep the route fenced. No partial starting image may escape.
- [ ] AC-003. After confirmed cleanup, check the still-held selection,
  current clocks and cancellation again. Require a differing Before
  and reproduce the exact physical proposal and review. Retain the
  admission and lock with the result for the subsequent one-shot
  ceremony. Never claim device or functional success.

## Required checks

Run the pinned independent peer with a synthetic device profile, an
incorrect identity and changed or already matching starting state.
Use guarded loopback and local socket tests to check no contact on
rejection, uncertain cleanup, lock lifetime and no operator challenge
from this increment. Run the existing offline, connected, compiler
and scope checks. Record actual revisions and fixture hashes.

## Completion record

Pending.
