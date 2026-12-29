# Task-190: Connect the sealed device review to the foreground dispatcher

| Field | Value |
|---|---|
| Task ID | Task-190 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / protected replacement host library |
| Requirement references | [R-010, R-020, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Compiled host library, offline policy and loopback negative and positive tests |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-175](Task-175.md), [Task-181](Task-181.md), [Task-182](Task-182.md), [Task-183](Task-183.md), [Task-184](Task-184.md), [Task-185](Task-185.md), [Task-186](Task-186.md), [Task-187](Task-187.md), [Task-188](Task-188.md), [Task-189](Task-189.md) are Done.
[Task-027](Task-027.md) still lacks the dedicated host call from
one qualified operator connection through the stored approval to the
typed writer. The only earlier device dispatcher was a simulator test.
Read [the device review contract](../docs/POC-C-DOWNLOAD-PLAN.md#physical-replacement-review),
[the protected admission](../docs/POC-C-DOWNLOAD-PLAN.md#installed-operator-admission),
[the time limits](../docs/POC-C-DOWNLOAD-PLAN.md#timing-before-the-first-unload)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. The connected library consumes exactly one admitted
  handler. Carry the actual route, target, original deadlines, continuous
  Before, approval, cancellation and held lease to dispatch. Obtain a
  single authorization request from the foreground terminal only after
  the assertion and journal are durable and delivery succeeded. Permit
  no alternate key, caller-selected destination or replayable entry.
- [ ] AC-002. Use explicit, bounded operating limits for the selected
  experiment. Account for the duration of the actual locked Before,
  reject insufficient time before review, input and possible change
  and keep the original expiry. Preserve all identity, authorization,
  in-session comparison, retirement and fresh comparison checks. Keep
  the simulator restricted to the original loopback address.
- [ ] AC-003. File a distinct device terminal with the evidence needed
  for a later independent check. Release its digest only after positive
  closure, comparison and durable filing. Reject expiry, cancellation,
  uncertain cleanup, loss of binding or later refusal. Preserve
  quarantine and avoid any physical or functional success claim.

## Required checks

Compile the non-test implementation and exercise the shared flow with
a disposable authorized operator, test-only input and original loopback
peer. Test wrong routes, time exhaustion, cancellation, input refusal,
changed observations, filing failure and ambiguous cleanup. Run
the existing writer, independent handoff, terminal, browser and project
checks. Record exact commands, revisions and inputs.

This is a library integration proof. No binary installation, live
transport or hardware credentials. An operating limit is a refusal
condition. Acceptance here does not qualify physical timing, determine
a device key or authorize the household operation. The separate host
qualification and physical tests remain with [Task-027](Task-027.md).

## Completion record

Pending.
