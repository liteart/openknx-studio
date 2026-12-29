# Task-203: Rehearse delayed operator input against the foreground deadline

| Field | Value |
|---|---|
| Task ID | Task-203 |
| Status | Done |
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

- [x] AC-001. Use the existing local peer, temporary admission,
  synthetic authenticator, journal capture and foreground input hook.
  Charge the observed Before interval and identify every added
  synthetic cost. Include the transfer reserve and strict submission
  rounding. Do not renew any deadline or change a production path.
- [x] AC-002. Measure the time to reach the synthetic challenge,
  submission, confirmation and input. Supply a structurally valid
  synthetic input after the actual terminal cutoff. Assert refusal,
  no dispatch intent and no successful operator journal.
- [x] AC-003. Retain the passing transfer path and previous rejection
  cases. Record reproducible commands, observations, evidence digests,
  source identities and limitations. Distinguish the controlled delay
  from any estimate of human or physical device timing.

## Required checks

Run the focused transfer suite, broader connected loopback regression,
formatting and repository checks. Permit no real key, enrolled account,
administrator start, physical traffic or device state change. A synthetic
timing failure does not qualify or disqualify human operation by itself.

## Completion record

PASS, 2026-12-29. Reviewed source `c9ad645a2e470fbfc8288777d4784d01bab1fc98`,
macOS 27.2.1 (26B131), arm64, Rust 1.99.1. The transfer-only
build on base `2ed4f58` and the full run on main used the same
`journal_delivery_tests.rs` with SHA-256
`813ae115a192f7baee86e33ae709200f78ab427f4b5b12e70cef9c233cc57930`.
Independent source review found no blocker. These time observations
include scheduling variation. Avoid other CPU-intensive tests during
reproduction.

- AC-001 PASS. Debit 12,533 ms up front on the 120 s deadline.
  The local peer still incurs its actual short Before, admission and
  page costs. Delivery and dispatch reserve 2 s and 96 s. Check the
  resulting 9,467 ms maximum and the rounded exclusive submission
  time against independent wall-clock samples.
- AC-002 PASS. From the pre-debited start the focused run reached
  admission, challenge, submission and receipt at 35, 137, 465 and
  536 ms. It displayed a cutoff at +9,147 ms and left 8,911 ms for
  input. The synthetic response arrived at +9,618 ms, 151 ms late.
  The second run reached the same points at 58, 289, 536 and 629 ms,
  with a displayed cutoff at +8,755 ms and 8,812 ms of input time.
  At +9,617 ms it was 150 ms late. In both cases one callback produced
  a session refusal, a header and `stopped`, zero attempted steps and
  an empty operator copy. The store lock was released.
- AC-003 PASS. The first sandbox attempt could not bind the local
  socket. With loopback access the focused run passed 3 and 13 tests,
  and the full run passed 3, 135, 7 and 9. Both also passed nine
  foreground and two diagnostic refusals. Normal successful transfers
  remain covered. Workspace tests passed 58 with one archived check
  separately passed, plus 34 script tests and the checks below.

Using the pinned toolchain and `PROOF=$PWD/experiments/task166-download-review`:

```sh
RUST_TEST_THREADS=4 python3 -B experiments/task166-download-review/verify_connected.py --transfer-only
RUST_TEST_THREADS=4 python3 -B experiments/task166-download-review/verify_connected.py
export CARGO_TARGET_DIR="$PWD/target"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs
ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/service_upgrade.rs
git diff --check
```

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `203-focus-build.log` | `554371d6f0c3133c70989b58537bcc43baeb8304971b9716d0c53f3f792e0d57` |
| `203-focus1.log` | `2696d65230db8c47b9eb3f823c7d3755266a7c2a11ffedd1594c89f0580ebb32` |
| `203-project.log` | `c11fa205736e21c36e31c6ff546cb4214218ded844faa84fe23659f505363b87` |
| `203-connected-main.log` | `7a01def79ef46e4be7558e06ed847d24722a49856abc20d7fa3a5eed94dbac67` |

Simulation only. No production changes, enrolled credential, interactive
browser, real terminal entry, administrator start or physical traffic.
The measured delay is a deliberate negative case. Human feasibility,
the actual foreground run and post-write evidence remain open in
[Task-027](Task-027.md).
