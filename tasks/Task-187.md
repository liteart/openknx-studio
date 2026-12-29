# Task-187: Consume the protected device review through one verified operator connection

| Field | Value |
|---|---|
| Task ID | Task-187 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Synthetic passkey, local operator socket and pinned loopback observation |

## Purpose and dependencies

[Task-166](Task-166.md), [Task-168](Task-168.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-181](Task-181.md), [Task-183](Task-183.md), [Task-185](Task-185.md), [Task-186](Task-186.md) are Done.
[Task-027](Task-027.md) must carry the freshly observed device
proposal through the operator ceremony without losing the original
admission, clocks or lock. The separate rehearsal already composes
these pieces on a synthetic route. The physical purpose has no such
handoff. Use [the operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and the temporary broker.

## Acceptance criteria

- [ ] AC-001. Consume only the retained physical review. Before issuing
  a challenge recheck the protected selection, operator, clocks,
  cancellation and exact proposal, effects and recovery against the
  complete starting sample. Reuse the existing physical-purpose display
  and Rust verifier. No replacement of the route or plan by the client.
- [ ] AC-002. Bound the single framed submission and end of input by
  the original connection, selection and challenge deadlines. Carry
  precise wall-clock observations forward. Cancellation, time loss,
  disconnection, invalid or trailing data and changed inputs must not
  yield a usable execution handoff. No recovery by reconnecting.
- [ ] AC-003. Return a one-use, in-memory device handoff only after
  the exact assertion and header have been synced and the receipt
  sent successfully. Keep the checked journal, immutable plan, lock,
  cancellation and original deadlines together. Losing delivery,
  failing a final recheck or cancelling after submission must stop
  the recorded journal without consuming a key or contacting a device.
  Preserve durable refusal evidence when the record destination is
  trustworthy. Do not create a physical result or a replay path.

## Required checks

Use an unprivileged temporary store, the fixed local simulator and
software authenticator. Exercise a complete protected device review
over the disposable endpoint. Check receipt loss and cancellation,
invalid frame or extra bytes, expired and changed selections, liveness
while waiting and lock lifetime. Run the existing offline, connected,
browser and scope checks. Record commands, revisions and actual results.

No executable deployment, live credential, key prompt, device exchange
after review, hardware timing decision or real connection belongs here.

## Completion record

Pending.
