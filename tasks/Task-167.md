# Task-167: Preserve the spent property record through one replacement review

| Field | Value |
|---|---|
| Task ID | Task-167 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Unassigned |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS files and synthetic authenticator |

## Description and dependencies

[Task-022](Task-022.md) used the single [Task-153](Task-153.md)
property reservation. Both are Done, as is [Task-166](Task-166.md).
The [Task-027](Task-027.md) replacement needs a fresh ceremony without
losing that record or reverting the operator's public credential state.
Prove one fixed successor in the temporary broker at editor `7c736ca`.
The original schema is the one in service source `de571a6`.

## Requirements and acceptance

- [x] AC-001. Require the exact previously reviewed schema 1 assertion and
  property plan digests, matching enrollment and credential identity. Carry
  the recorded public credential forward. Retain the prior assertion,
  enrollment and property journal unchanged.
- [x] AC-002. Serialize cooperating callers with the existing exclusive
  enrollment lock across challenge, fresh assertion, reservation and step
  journal ownership. Reject changed inputs, concurrent review, wrong
  proposal, stale response, replay and partial or existing successor files.
- [x] AC-003. Use a fixed separate private directory. Persist the predecessor
  digest and complete schema 2 replacement assertion before returning a
  single-use step journal. Demonstrate exclusive creation and durable
  interruption behaviour in synthetic directories. Never recover an
  execution capability from a file.

## Tests, limits and evidence

Test the exact property-to-replacement sequence with a software authenticator,
the negative cases above, file links, credential substitution, configuration
changes and interrupted reservation. Repeat the [Task-166 checks](Task-166.md#technical-acceptance--2026-12-29),
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal),
formatting, Clippy, scope and whitespace checks. Follow [AGENTS.md](../AGENTS.md)
and the [test strategy](../docs/TEST-STRATEGY.md). No installed configuration
or ledger access, physical I/O, credential collection or service changes.
A qualified service must separately supply trusted pins, check the previous
operation's final state, own the route and verify the live operator.
Passing this test cannot unlock [Task-028](Task-028.md).

## Completion record

### Technical acceptance · 2026-12-29

Editor `6e07d5d2d6b786d0f822311a5bc0b22b02b2a6f3` on macOS 27.2.1 arm64 with Rust 1.99.1.
The editor coordinator ran the [Task-166 commands](Task-166.md#technical-acceptance--2026-12-29)
and the [connected reproduction](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal).
Product, fork, simulator and lock pins are unchanged from the
[Task-027 run](Task-027.md#connected-udp-rehearsal--2026-12-29).
Formatting, Clippy, 29 offline tests, 31 tests in the connected build,
nine standalone verifier tests, one compile-fail doctest,
`python3 -B scripts/check_project_scope.py` and `git diff --check` passed.
The connected count includes the offline cases. Independent static review
passed within this scope.

All five UDP scenarios now start with a spent synthetic property
reservation and use the same software authenticator for a new proposal.
The challenge uses the credential state from the spent record. The
original files remained byte-identical and a concurrent writer could
acquire the enrollment lock only after the journal was dropped.
Pin, credential, input, directory, activation fence, plan, time and
replay negatives passed. Interrupting creation after the empty reservation
left a file that blocked a fresh attempt. The corrected peer matched the
planned image. The original peer retained the step 30 failure.

Private logs under `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `rollover.log` | `a4537b1a0cc55684aad20d83bdd69114b28a6c0280d0b7803ed46bebed151313` |
| `rollover-udp.log` | `7cb81614b03b024f3024bea2c42c1c2113e53cf5442ee6c36395aaf9e7a1a6fa` |

The production constructor was compiled only in the temporary proof.
The tests used temporary files owned by the unprivileged test user.
No protected service, real credential, installed predecessor, live bus
or physical outcome was tested. Task-027 remains blocked.
