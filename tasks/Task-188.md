# Task-188: Exercise the recorded device plan through typed dispatch on a local peer

| Field | Value |
|---|---|
| Task ID | Task-188 |
| Status | Done |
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

- [x] AC-001. Consume exactly the in-memory recorded handoff. Retain
  the lock, original clocks, cancellation, exact target and journal.
  Bind the test-only destination to the same local peer as the first
  observation. Keep ordinary rehearsal and device journals separate.
  Decline a lost binding or inadequate time before requesting the
  synthetic input. Request it at most once. Recheck before contact.
- [x] AC-002. Prepare the fork's typed operations from the immutable
  selected steps. Recheck capacity and identity before authorization,
  require the pinned level and match the whole starting image before
  unloading. Respect the existing timing, intent, outcome, cancellation
  and cleanup rules. Leave all protocol implementation in the fork.
- [x] AC-003. Retire the writer before a separate session checks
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

### Technical acceptance · 2026-12-29

Editor `7c63404540980c7bf61957bcff5826cbfa20f12e`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6
and Node v25.6.1. See [the device rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#rehearsing-the-recorded-device-proposal).
Only the test build can hand the recorded device proposal to the
loopback executor. The earlier entry continues to refuse a device
journal. The operator cannot replace the plan, route or clock.

- The original lock was held during synthetic input and dispatch.
  The successful rehearsal had 51 durable attempts, one authorization
  at the required level, 20 confirmed memory blocks totaling 868 bytes,
  an acknowledged restart with retirement and a separate matching
  readback. Both device sessions and both gateway sessions closed
  with confirmation. The journal retained quarantine. The serial
  fixture observed 7,816 ms including observation and review.
- The simulator budget reserves 96 seconds plus time for input.
  Exact equality refused. The short window, cancellation and changed
  selection denied the callback. Declined input, cancellation and
  changed selection during input left no session or dispatch attempt.
- A shortened deadline immediately after the first unload intent left
  eleven attempts without an unload outcome. With the stock peer,
  memory confirmation failed at index 30. The gateway closed, device
  closure remained uncertain and no readback began. A separate expiry
  after terminal sync retained both the matching comparison and the
  subsequent overriding refusal.
- Rebinding the same endpoint after review to a changed PID 78
  profile stopped at the fourth intent. The simulator emitted no
  authorization event. A changed first memory byte produced exactly
  one event and stopped at ten attempts. Both cases closed the device
  and gateway and issued no unload.
- The first two connected runs passed 99 and 100 broker tests as
  coverage increased. A later run while rebuilding the independent
  reader passed 95 of 101. All six failures were timeouts at the
  same two-second simulator process startup wait. Running all
  18 device cases serially passed with the original startup wait. The
  fixture now bounds startup at twelve seconds. No operating deadline
  changed.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 101 broker, 7 browser and 9 terminal |
| `python3 -B experiments/task166-download-review/verify_connected.py --device-only` | PASS 18 |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 64 offline and 1 browser |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | PASS 9 offline and 9 loopback |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check`, `cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings`, `cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features -- --include-ignored`, `sh poc/product-download/plan-proof/verify.sh` | PASS 90 product and 4 plan cases |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, Ruff on both verification scripts | PASS |

The final connected and offline runs used `CARGO_BUILD_JOBS=3`,
with `RUST_TEST_THREADS=3` for the offline repeat. Both builds used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
Private logs under `private/evidence/task166-download-approval-20261229/`
include the following SHA-256 values.

| Log | SHA-256 |
|---|---|
| `188-selection.log` | `3f356685fcae474a03e7fb63f70695c48ec694dc7ea27253d179d703da8294f6` |
| `188-offline-final.log` | `5a691449f61bc7b0cdeb397f13c049f9b2ccc24b7cd30c5172c1fb4cdd4c9b9d` |
| `188-postcheck.log` | `e39207fc635201e1e6f92a6fe273725b4c58e3bdfe60c874c43a881ffee78dcf` |
| `188-focused-rebind.log` | `3e1423ff0ec0b6fe90cf7fa241ccd72ffcf0a848f37dd96c292113006ca02755` |
| `188-connected-final.log` | `c815ad8b4df9627a660143fab65b24c66430e99e180003e5d41bc6c779aad1d3` |

The real key, hardware timing qualification, physical transfer,
independent live evidence and the actual switch were NOT RUN.
The observed durations describe a local simulation only.
