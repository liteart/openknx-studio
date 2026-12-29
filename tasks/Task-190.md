# Task-190: Connect the sealed device review to the foreground dispatcher

| Field | Value |
|---|---|
| Task ID | Task-190 |
| Status | Done |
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

- [x] AC-001. The connected library consumes exactly one admitted
  handler. Carry the actual route, target, original deadlines, continuous
  Before, approval, cancellation and held lease to dispatch. Obtain a
  single authorization request from the foreground terminal only after
  the assertion and journal are durable and delivery succeeded. Permit
  no alternate key, caller-selected destination or replayable entry.
- [x] AC-002. Use explicit, bounded operating limits for the selected
  experiment. Account for the duration of the actual locked Before,
  reject insufficient time before review, input and possible change
  and keep the original expiry. Preserve all identity, authorization,
  in-session comparison, retirement and fresh comparison checks. Keep
  the simulator restricted to the original loopback address.
- [x] AC-003. File a distinct device terminal with the evidence needed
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

### Technical acceptance · 2026-12-29

Editor `d6f61c14dcb304392638931dbef241cca003cd5e`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6
and Node v25.6.1. See the [dispatcher and operating limits](../docs/POC-C-DOWNLOAD-PLAN.md#foreground-dispatch-from-one-admitted-handler).
The non-test library compiled with the foreground terminal path. The
integration cases used synthetic input and disposable local endpoints.

- The new call accepts only an admitted handler in the non-test build.
  The route retains the observed peer, target and elapsed Before. The
  positive integration case held the original lock, checked the stored
  assertion and sole journal header in the input callback and confirmed
  the client received the recording reply. It required a separate
  comparison, four positive closures and the returned pin of the full
  108-line file including the last LF. Quarantine remained set.
- The wrong route stopped before sampling. An 80-second operator
  window allowed the fresh Before and refused before challenge. In a
  separate 102-second case the client sent a valid submission but
  withheld EOF. The broker refused at the displayed submission cutoff
  with over 80 seconds left on the original clock. No assertion or
  execution record was created. The ordinary 120-second fixture showed
  at most 24 seconds for the submission.
- A declined input and a selection changed during input left no
  device dispatch intent. Missing memory confirmation on the stock
  peer retained uncertainty and released no pin. The inherited tests
  still cover cancellation, a changed identity or starting image,
  expiry after the first unload intent and failure after terminal sync.
- The first focused build reproduced missing schedule support
  (`E0433`). The first 23 cases then passed. After adding the
  submission cutoff and a pure device terminal format test, 25 focused
  cases passed. The complete run includes the later withheld-EOF test.
  The schedule tests preserve the 12.533-second floor and increase all
  three work intervals for a 13.001-second Before. A 16-second Before
  leaves insufficient time even without review delays.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 109 broker, 7 browser and 9 terminal |
| `python3 -B experiments/task166-download-review/verify_connected.py --device-only` | PASS 23 then 25 targeted cases during development |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 64 offline and 1 browser |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff` | PASS 2 protected transfers and 9 reader tests |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify.py experiments/task166-download-review/verify_connected.py` | PASS |

Both broker builds used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
The independent reader retained the [Task-189 lock and feature selection](Task-189.md#technical-acceptance--2026-12-29).
The full runs used three Cargo build jobs and five connected or four
offline test threads.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `190-policy-red.log` | `49d84700c2941aebcb41b6c83ff91175d08498b56d009aea90730edda95fd40f` |
| `190-first-run.log` | `ca22fcae7d67adf25b295505b24e3a6b19ad0c38ccb4ea1a7de75962dc3f872f` |
| `190-foreground.log` | `9c886a2e179f060c94608edd9b3712de8b1a946fa5abc0d6d8bb2317910fc27a` |
| `190-connected.log` | `3894605e56dfeea0b68fb4167266937e00d75f91119105a3e55328df5c3127a0` |
| `190-offline.log` | `6a6755574311e81f8e1ed56453065392cb01d47a6176eb4ec6a61b22fee103c6` |
| `190-root.log` | `a358af90256b4be2ef8f3966c31fe8c581c6bf0c395bb1e83199b9ce58054ec2` |
| `190-archived.log` | `437bede7eb1d7f426b647d8a59af00764922e640a1c772579f631de2e8c80b1d` |
| `190-final-static.log` | `ab3b044b5171a16d22c90bb116f1f4b35b1a213511b7978e6e68fb97d11952b6` |
| `190-reader-transfer.log` | `cfac68a40460896074d616da07d1b3a64ce3d6cd19882e7d604da392f604f71e` |

Independent static review reported no material finding.
Installation, cross-account qualification, real terminal input, device
timing, hardware authorization and dispatch were NOT RUN. The foreground
terminal format was exercised in memory only. The simulated reader
handoff continues to use the loopback format. Task-027 remains Blocked.
