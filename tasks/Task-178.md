# Task-178: Separate the replacement review endpoint and rehearse one admission

| Field | Value |
|---|---|
| Task ID | Task-178 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | macOS temporary Unix sockets and synthetic loopback |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-175](Task-175.md), [Task-176](Task-176.md), [Task-177](Task-177.md) are Done.
[Task-027](Task-027.md) DR-002 needs a distinct one-use operator review.
The current client connects to the property service socket, which has
no replacement operation. The connected rehearsal already uses actual
temporary streams and peer credentials. It connects them manually and
supplies an admitted socket to the handler. It does not test routing or
exclusive listener ownership by the replacement session.

## Requirements and acceptance

- [ ] AC-001. Give the replacement client a separate fixed socket beside
  the existing operator socket. Retain bounded connection, root service
  verification and the fixed replacement command. No endpoint option,
  fallback to the property service or alteration of its files.
- [ ] AC-002. Rehearse admission once under the same qualified lease
  and account as the selected operation. Bind only in a private test
  directory. Restrict access to the selected peer using the existing
  socket policy. Stop on expiry, cancellation, stale name, unexpected
  peer or malformed initial command. Never unlink an existing endpoint.
- [ ] AC-003. Exercise the actual client connection and frame exchange
  through the dedicated endpoint and existing connected handler. Test
  separate property and replacement listeners, no fallback, single use
  and failure before device contact. Preserve all existing receipt and
  interruption checks.

## Tests and limits

Follow the [operator connection contract](../docs/POC-C-DOWNLOAD-PLAN.md#operator-connection-in-the-connected-rehearsal).
Run locked offline and loopback proofs, command denials, page tests,
formatting, lint and repository checks. Test-only same-account peers
cannot establish installed root identity. Service activation, changes
to the protected store, human approval and hardware remain outside
this task.

## Completion record

Pending.
