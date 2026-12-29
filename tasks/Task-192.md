# Task-192: Check the protected operator connection without starting a device review

| Field | Value |
|---|---|
| Task ID | Task-192 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Connected macOS build, temporary socket, framing and refusal tests |

## Purpose and dependencies

[Task-172](Task-172.md), [Task-178](Task-178.md), [Task-181](Task-181.md), [Task-183](Task-183.md), [Task-190](Task-190.md), [Task-191](Task-191.md) are Done.
[Task-027](Task-027.md) requires proof that the selected operator can
actually use the protected endpoint. The original checker cannot
listen. A normal review request would start the continuous device
read. Provide a foreground diagnostic for this specific gap. Read
[installed admission](../docs/POC-C-DOWNLOAD-PLAN.md#installed-operator-admission),
[the protected host](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check),
[the device ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Build a separate foreground executable for the connected
  macOS proof with explicit host and operator diagnostic modes. With
  no arguments or extras do nothing. Preserve the original checker.
  Use the installed host, locked device material, fixed replacement
  socket, peer identity and ACL rules. Accept one connection within
  the original limits. Never use the property endpoint.
- [ ] AC-002. Keep the check separate from a real review in both
  directions. Exchange one strict bounded request and reply, including
  a fresh correlation value and the pinned proposal digest. Recheck
  the selection, identity, clock and socket. Fail on cancellation,
  incomplete or additional data, replayed response, stale name or
  changed policy. Never overwrite a name or clean up abandoned state.
- [ ] AC-003. No review handler, assertion, credential, first read,
  journal, dispatch, browser or device access is available in this
  check. Release only a matching diagnostic reference and proposal
  digest. Document the operator procedure and its limits.

## Required checks

Build the non-test command. Test the modes and refusals offline.
Use temporary same-account sockets to exercise success, cancellation,
deadline and substitution failures, mismatched peer or message type
and separation from the existing operation. Run the connected,
original checker and browser regressions. Record actual platform,
commands, source and hashes. Installation and actual cross-account
qualification remain separate operational steps.

## Completion record

Pending.
