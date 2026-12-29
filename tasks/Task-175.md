# Task-175: Refuse a late first unload and preserve time for independent verification

| Field | Value |
|---|---|
| Task ID | Task-175 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary download dispatcher |
| Requirement references | [R-010, R-022, R-023, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Deterministic clocks and owned loopback |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-166](Task-166.md), [Task-171](Task-171.md), [Task-172](Task-172.md) are Done.
[Task-027](Task-027.md) DR-002 and DR-003 require stopping before
destructive work if the available time is already inadequate. The
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
checks expiry at each step, but could begin unloading just before expiry.
Some dispatch calls still receive a full timeout regardless of remaining
authority. Keep the scope to this one procedure.

## Requirements and acceptance

- [ ] AC-001. Apply both the monotonic deadline and exclusive wall expiry
  to new work. Never renew a challenge or selection. Preserve independent
  bounded cleanup and observation of already dispatched operations.
- [ ] AC-002. Reserve time for all remaining configuration exchanges,
  durable record boundaries, restart and retirement, closure and the
  independent postcheck before the first unload. Check again after
  persisting its intent. Reject inadequate time without unloading.
- [ ] AC-003. Preserve a durable reason for refusal. Retain uncertainty
  after a possible write, clock rollback, overrun or incomplete cleanup.
  Do not return a successful comparison after expiry. Exercise both
  successful and insufficient windows with the synthetic peer.

## Tests and limits

Test clock edges, cancellation, time lost to persistence, confirmed
cleanup and interrupted operations. Run both existing locked broker
proofs, formatting, lint and repository checks. Document the chosen
simulation limits and their difference from measured hardware evidence.
No physical timing guarantee, extension of authority, key, live route,
installation or approval is in scope.

## Completion record

Pending.
