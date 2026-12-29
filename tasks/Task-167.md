# Task-167: Preserve the spent property record through one replacement review

| Field | Value |
|---|---|
| Task ID | Task-167 |
| Status | In progress |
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

- [ ] AC-001. Require the exact previously reviewed schema 1 assertion and
  property plan digests, matching enrollment and credential identity. Carry
  the recorded public credential forward. Retain the prior assertion,
  enrollment and property journal unchanged.
- [ ] AC-002. Serialize cooperating callers with the existing exclusive
  enrollment lock across challenge, fresh assertion, reservation and step
  journal ownership. Reject changed inputs, concurrent review, wrong
  proposal, stale response, replay and partial or existing successor files.
- [ ] AC-003. Use a fixed separate private directory. Persist the predecessor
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

Pending.
