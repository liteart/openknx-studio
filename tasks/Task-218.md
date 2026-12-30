# Task-218: Preserve one stopped physical review before dispatch

| Field | Value |
|---|---|
| Task ID | Task-218 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-196](Task-196.md), [Task-214](Task-214.md), [Task-216](Task-216.md)
and [Task-217](Task-217.md) are Done. The [stopped review](Task-027.md#first-live-device-review--2026-12-30)
cannot use the earlier empty-directory procedures. Follow the
[operating contract](../docs/POC-C-DOWNLOAD-PLAN.md) and
[operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance and tests

- [x] Require the exact expired selection, history, diagnostic pair,
  independently pinned protected receipt, unchanged full public credential
  state and a two-line journal proving refusal before dispatch. Refuse
  changed counters, missing or additional records and other outcomes.
- [x] Under the existing lock recheck installation and both closed sockets.
  Preserve both files in their execution directory, four inputs and both
  sockets at a new fixed name without overwriting any previous archive.
  Exercise substitutions, busy endpoints, interruption and no retry.
- [x] Verify the offline macOS command, synthetic cases and regressions.
  Record evidence, source and review. Exclude installation, any real
  preservation and any new device authority.

## Technical acceptance · 2026-12-30

PASS at `5016eb61d099b5310dda2e4c4d4a8c37b1fe7591` for the
offline command on macOS 27.2.1 arm64 with Rust 1.99.1 and Python
3.14.6. The private comparison of the two receipts is recorded in
[Task-027](Task-027.md#public-credential-comparison--2026-12-30).
The offline build used the Task-214 pins and combined Cargo lock.
Independent static review found no blocking issue.

An initial compile exposed a borrowed socket name. The sandbox
then prevented the native ACL fixtures from resolving the user.
The first native run found two fixture mistakes. The long-path test
now discovers a boundary where only the longer name fails. The
negative cases now require the earlier checked archive to remain.
The complete native run used disposable directories, real local sockets
and controlled identities. All 153 tests passed including every one
of the 140 earlier Task-214 names. The command rejected 17 invalid
or unprivileged invocations. Workspace checks passed with 58 tests
and the separately selected archived case, 16 build tests, 73 browser
tests and 34 script tests.

Use the private Task-214 proof environment with four Rust test threads,
three Cargo build jobs, incremental builds disabled and dev debug
information disabled. Use the repository target for workspace checks.

```sh
D=experiments/task166-download-review
python3 -B "$D/verify.py"
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs
ruff check "$D/verify.py"
python3 -IB "$D/test_foreground_build.py"
node --test "$D/review_test.mjs"
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
git diff --check
```

Private SHA-256 references under `stopped-218` are
`16478cbf7352054b531f1179bfcced66df421f38353cd19c559369887a4eb790`
for `full.log` and
`91da23df5062c78d46b5903e53086f672a5c28d10ed33b030ea1bfcdfd836e8c`
for `regression.log`. Actual installation, protected preservation,
service launch and device access were NOT RUN by this task.
