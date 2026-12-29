# Task-175: Refuse a late first unload and preserve time for independent verification

| Field | Value |
|---|---|
| Task ID | Task-175 |
| Status | Done |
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

- [x] AC-001. Apply both the monotonic deadline and exclusive wall expiry
  to new work. Never renew a challenge or selection. Preserve independent
  bounded cleanup and observation of already dispatched operations.
- [x] AC-002. Reserve time for all remaining configuration exchanges,
  durable record boundaries, restart and retirement, closure and the
  independent postcheck before the first unload. Check again after
  persisting its intent. Reject inadequate time without unloading.
- [x] AC-003. Preserve a durable reason for refusal. Retain uncertainty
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

### Technical acceptance · 2026-12-29

Editor `aa77812df4338a54a8e04c00959f5bcf5c1f95b1`, macOS 27.2.1 arm64, Rust 1.99.1 and Node v25.6.1.
Use the [Task-170 pins](Task-170.md#technical-acceptance--2026-12-29)
and [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
The [timing policy](../docs/POC-C-DOWNLOAD-PLAN.md#timing-before-the-first-unload)
sets a simulator minimum and preserves the independent cleanup bounds.

Independent review found that expiry during the first unload intent could
leave the durable attempt without quarantine. The new case reproduced
the failure. A second finding concerned clock rollback and expiry around
terminal filing. The dispatcher now carries precise wall observations
through filing and records an overriding refusal on late completion.
Repeat static review passed.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 48 common and one client test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 63 including common cases and six client tests passed with local sockets |
| `node --test experiments/task166-download-review/review_test.mjs` | 52 passed |
| In Task-153, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey`, `node --test browser_test.mjs` | 9, 1 and 9 passed |
| Five Task-172 command denials, rustfmt, locked offline Clippy with warnings denied, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The short window stopped at ten attempts. Lost time during intent
persistence stopped at eleven with quarantine. The Verify Mode response
survived a late follow-up. Expiry at terminal filing after 51 attempts
and both closes returned refusal. No hardware qualification, service
change, human assertion or functional test occurred.

Private logs in `private/evidence/task166-download-approval-20261229/`:
`t175-final-proof.log` SHA-256
`117dbbe3bdd65193d76b64b84cee1d86b9361aa84242d8d73307f209ded9ebf9`,
`t175-final-local.log` SHA-256
`b7e6e65ff2e137d68b724d5536aeceb539fbb8770620ba874d18812e5bc218aa`.
