# Task-237: Preserve the refused restart host review

| Field | Value |
|---|---|
| Task ID | Task-237 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 229, 234 and 236 are Done. Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-refused-restart-host-review)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
The [Task-027 refusal](Task-027.md#restart-diagnostic-review-stopped-before-dispatch--2026-12-31)
left a spent assertion and a two-record journal. Earlier commands cannot
accept this review.

- Bind a separate command to the exact files, metadata, original diagnostic,
  spent assertion and journal. Require the expired index-zero refusal and
  an unchanged public credential. Preserve all seven earlier archives.
- Retain exclusive locking, refusal of both endpoints, durable no-replace
  moves, rejection of interrupted state and no replay.
- Verify substitution, collision and interruption cases and prior profiles
  offline. Packaging, installation and actual preservation are separate.

## Offline verification · 2026-12-31

On macOS arm64 with the Task-234 toolchain and environment, the private
`refused-restart-237` directory contains the comparison scripts and
logs. The comparison checks the five fixed digests and original socket
timestamp using the authorized status and public receipt extracts.
It is valid before the move only. Independent static review found no
blocking issue. The initial sandbox run denied temporary Unix socket
creation and fixture setup. With the required local test permissions
the 60 selected tests passed. The CLI rejected 31 invalid variants
and the six earlier commands rejected the new invocation. The selected
suite includes interruptions at move and synchronization boundaries.

```sh
D=experiments/task166-download-review
python3 -IB "$R237/metadata.py"
python3 -IB "$R237/compare_pins.py"
python3 -B "$D/verify.py" --refused-restart-archive-only
python3 -B "$D/verify.py"
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs
ruff check "$D/verify.py"
python3 -IB "$D/test_foreground_build.py"
node --test "$D/review_test.mjs"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
```

PASS for 26 build profile tests, 81 browser tests, 58 workspace
tests, the separate archived control and 34 script tests. Installation,
actual preservation, Windows and hardware were NOT RUN for this task.

The full offline run passed 197 cases in four groups (160, 7, 29 and 1).

Source `3c10cdbe915d762a225a3777e5d146a6ae53daa4`. Offline preservation qualification PASS.
