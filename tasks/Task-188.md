# Task-188: Exercise the recorded device plan through typed dispatch on a local peer

| Field | Value |
|---|---|
| Task ID | Task-188 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Disposable operator, software passkey and isolated loopback simulator |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-166](Task-166.md), [Task-175](Task-175.md), [Task-183](Task-183.md), [Task-184](Task-184.md), [Task-185](Task-185.md), [Task-186](Task-186.md), [Task-187](Task-187.md) are Done.
[Task-027](Task-027.md) needs to carry the verified review to the
typed executor without exchanging its approved steps for a rehearsal
proposal. Exercise this boundary on the fixed local simulator. Read
[the connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal),
[the operator ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Consume exactly the in-memory recorded handoff. Retain
  the lock, original clocks, cancellation, exact target and journal.
  Bind the test-only destination to the same local peer as the first
  observation. Keep ordinary rehearsal and device journals separate.
  Decline a lost binding or inadequate time before requesting the
  synthetic input. Request it at most once. Recheck before contact.
- [ ] AC-002. Prepare the fork's typed operations from the immutable
  selected steps. Recheck capacity and identity before authorization,
  require the pinned level and match the whole starting image before
  unloading. Respect the existing timing, intent, outcome, cancellation
  and cleanup rules. Leave all protocol implementation in the fork.
- [ ] AC-003. Retire the writer before a separate session checks
  identity, status and the entire resulting image. Require confirmed
  cleanup. Preserve uncertainty, including cancellation or expiry during
  filing. Distinguish synthetic evidence from a physical writer receipt
  and from observed functional success. No replay from files.

## Required checks

Run the real protected service logic in a temporary test store with
a software credential, supplied fixture authorization and the owned
loopback peer. Check the successful comparison and failures before
input, before contact, before unload and after possible mutation.
Check the journal and both closures. Exercise the existing connected
and offline regressions and formatting, lint and project checks.

No live transport, installed service, terminal secret, hardware timing
qualification or device authorization is in scope. Fixture time limits
can only reject a simulated attempt.

## Completion record

Pending.
