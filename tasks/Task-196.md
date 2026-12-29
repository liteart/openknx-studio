# Task-196: Connect a dedicated foreground command to one reviewed device session

| Field | Value |
|---|---|
| Task ID | Task-196 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-027, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Temporary macOS connected executable and local simulated writer |

## Purpose and dependencies

[Task-172](Task-172.md), [Task-181](Task-181.md), [Task-184](Task-184.md), [Task-187](Task-187.md), [Task-190](Task-190.md), [Task-192](Task-192.md), [Task-194](Task-194.md) are Done.
[Task-027](Task-027.md) has a protected review, a device dispatcher and a
one-use journal channel. The diagnostic executable deliberately cannot
enter that path. The installed image must be able to check its own inputs
and offer a separate, explicit foreground session. Read
[installed admission](../docs/POC-C-DOWNLOAD-PLAN.md#installed-operator-admission),
[the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[foreground input](../docs/POC-C-DOWNLOAD-PLAN.md#one-foreground-authorization-input),
[journal delivery](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Include a distinct executable only in the connected build.
  Keep the previous checkers diagnostic. Require exact modes for the
  existing protected input check, existing server diagnostic and one
  device review with journal delivery. Reject empty, ambiguous and
  invalid arguments. Accept no arguments for paths, credentials, peers,
  approval or plan content.
- [ ] AC-002. Require a foreground controlling terminal, effective root and
  wheel, existing installed pins and original deadline before admission.
  Route only the typed capture through the existing device handler.
  Preserve the review, one-use journal, terminal input, time budgets and
  cleanup. Latch common process termination requests as cancellation
  through the same session. Do not retry, silently delete stale sockets
  or resume from disk.
- [ ] AC-003. Distinguish a delivered journal digest from proof of a
  successful operator filing or a verified physical effect. Bound output,
  handle output failures and disclose uncertainty after admission.
  Expose no credentials, addresses or raw journal in the command report.

## Required checks

Build and exercise the real command's invalid arguments and unprivileged
refusals without opening an installed session. Test signal cancellation
in a disposable process, controlled shutdown and output errors. Check
the same dispatch and delivery contract against loopback, including a
lost peer, a denial and a private operator copy. Retain the earlier
connection, terminal, browser and offline regressions. Document the
separate installation, cross-account, timing and device prerequisites.
No service installation, system changes, live passkey, physical read,
authorization attempt or download belongs to these tests.

## Completion record

Pending.
