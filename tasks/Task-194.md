# Task-194: Deliver one closed writer journal over the reviewed operator connection

| Field | Value |
|---|---|
| Task ID | Task-194 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Connected temporary broker, private filing and independent reader handoff |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-181](Task-181.md), [Task-186](Task-186.md), [Task-187](Task-187.md), [Task-188](Task-188.md), [Task-190](Task-190.md), [Task-192](Task-192.md), [Task-193](Task-193.md) are Done.
[Task-027](Task-027.md) needs the verified writer journal in the
operator's independent reader directory. The protected originals and
the assertion must stay private to the service. A digest alone cannot
reconstruct the file. Read [the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[terminal release](../docs/POC-C-DOWNLOAD-PLAN.md#terminal-records-and-release),
[the device reader](../docs/POC-C-DOWNLOAD-PLAN.md#independent-device-after-selection)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Use a distinct capture request on the fixed authenticated
  operator socket for the exact device proposal. Require an explicit
  unprivileged recipient and private file reservation before admission.
  Keep the browser receipt, one submission, original clocks and
  foreground authorization constraints. No additional approval path.
- [ ] AC-002. Deliver only the exact checked, synced journal for a
  successful terminal and confirmed closures. Carry the original
  authenticated connection through the operation. Bound the one-way
  transfer and reserve time without extending any operational limit.
  Do not transfer credentials, assertion bytes, raw device contents or
  arbitrary paths. No relaxation of the protected store permissions.
- [ ] AC-003. The client must check the peer, exact proposal, complete
  frame, digest, EOF and private destination, sync and re-read the file
  before reporting a match. No automatic retry, overwrite or subsequent
  readback. Partial results and one-sided delivery require reconciliation.

## Required checks

Build the connected code and run end-to-end tests with disposable
operator credentials and the same local simulated device. Compare the
exact file with the protected bytes and check the independent reader.
Test errors before admission, missing or incomplete transfer, wrong
peer, proposal or content, extra data, cancellation, timeout and
destination changes. Retain the earlier browser and diagnostic tests.
No installed activation, physical writer command or real hardware
operation is in scope.

## Completion record

Pending.
