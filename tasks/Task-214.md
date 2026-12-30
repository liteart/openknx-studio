# Task-214: Preserve one expired review after a successful connection check

| Field | Value |
|---|---|
| Task ID | Task-214 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS archive proof |

## Purpose and dependencies

[Task-153](Task-153.md),
[Task-167](Task-167.md),
[Task-172](Task-172.md),
[Task-178](Task-178.md),
[Task-191](Task-191.md),
[Task-192](Task-192.md),
[Task-196](Task-196.md),
[Task-197](Task-197.md),
[Task-198](Task-198.md),
[Task-199](Task-199.md),
[Task-200](Task-200.md),
[Task-209](Task-209.md),
[Task-210](Task-210.md),
[Task-213](Task-213.md) are Done. The
[second diagnostic](Task-027.md#recovery-and-corrected-connection--2026-12-30)
left the closed socket at the Task-199 archive name. Its expired
placement occupies the fixed paths needed for another review. Only
this incident qualifies. Follow [AGENTS.md](../AGENTS.md), the
[operating contract](../docs/POC-C-DOWNLOAD-PLAN.md) and the
[operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [ ] AC-001. Add a distinct installed-only command to recheck the
  exact Task-213 evidence under the existing lock. Require actual
  expiry, the enrolled account, selected host and helper identities,
  trusted history, unchanged private inputs and a quiet installation.
  Keep the ordinary account comparison and earlier commands distinct.
- [ ] AC-002. Retain the earlier failed archive and the property
  evidence. Require an empty execution directory, all four exact files
  and the single archived diagnostic socket. Preserve them together
  at a fixed new name with exclusive moves through the placement
  staging fence and synchronous directory checks. Require connection
  refusal before and after with no application bytes. Preserve
  ambiguity and partial moves without overwrite, repair or retry.
- [ ] AC-003. Exercise the focused cases below and the existing
  offline and repository regressions. Record commands, revisions,
  input and output hashes, independent review and limitations.

## Tests and limits

Use fresh private macOS fixtures with real Unix sockets and ACLs
and synthetic installed identities. Cover substitutions, changes to
the earlier archive or property records, unsafe aliases, missing and
extra names, a live endpoint, clock and lock changes, interrupted
moves and syncs, missing final confirmation and command refusals.
Demonstrate that staging blocks reuse and a completed preservation
cannot serve as a new review.

No privileged execution, installation change, live protected data
access, device access or new approval. Packaging and real use remain
separate decisions. This task cannot close Task-027 or its gate.

## Completion record

Pending verification.
