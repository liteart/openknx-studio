# Task-203: Rehearse delayed operator input against the foreground deadline

| Field | Value |
|---|---|
| Task ID | Task-203 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-001, R-008, R-020, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-175](Task-175.md), [Task-182](Task-182.md), [Task-187](Task-187.md), [Task-190](Task-190.md), [Task-191](Task-191.md), [Task-194](Task-194.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-200](Task-200.md) are Done.
[Task-027](Task-027.md) measured a 12.533-second Before. Within
the 120-second foreground session, a 96-second dispatch reserve
and a two-second transfer reserve leave at most 9.467 seconds
for everything else. The real operator moves between a browser and a
controlling terminal. Verify what actually happens when the review
succeeds but input outlasts its smaller window. Follow the
[operating limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment)
and [foreground contract](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-foreground-host).

## Acceptance criteria

- [ ] AC-001. Use the existing local peer, temporary admission,
  synthetic authenticator, journal capture and foreground input hook.
  Charge the observed Before interval and identify every added
  synthetic cost. Include the transfer reserve and strict submission
  rounding. Do not renew any deadline or change a production path.
- [ ] AC-002. Measure the time to reach the synthetic challenge,
  submission, confirmation and input. Supply a structurally valid
  synthetic input after the actual terminal cutoff. Assert refusal,
  no dispatch intent and no successful operator journal.
- [ ] AC-003. Retain the passing transfer path and previous rejection
  cases. Record reproducible commands, observations, evidence digests,
  source identities and limitations. Distinguish the controlled delay
  from any estimate of human or physical device timing.

## Required checks

Run the focused transfer suite, broader connected loopback regression,
formatting and repository checks. Permit no real key, enrolled account,
administrator start, physical traffic or device state change. A synthetic
timing failure does not qualify or disqualify human operation by itself.

## Completion record

Pending.
