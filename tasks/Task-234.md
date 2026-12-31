# Task-234: Preserve the uncertain restart review

| Field | Value |
|---|---|
| Task ID | Task-234 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 229, 231 and 233 are Done. Follow the
[download contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-stopped-physical-review)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
The [Task-027 incident](Task-027.md#physical-review-stopped-at-restart--2026-12-31)
is quarantined after independent recovery.

- Add a separate preservation command for the exact expired review and
  106-record journal stopped at the grouped restart. Pin all five
  measured digests and preserve all six previous archive identities.
- Require verified closure, quarantine, unchanged public credential
  state, refusal of both sockets, existing exclusive lock and durable
  no-replace moves to `replacement-restart-uncertain`. No resumption.
- Test invalid evidence, substitution, collisions, interruptions and
  older profiles offline. Keep packaging, installation, live operation
  and hardware outside this change.

## Offline evidence · 2026-12-31

The prior incident profiles did not admit this grouped failure. The new
command checks all 106 records, including the control confirmation at
index 17, unknown outcome covering 50 through 52, stopped reason, prefix
digest, closed writer and unused second session. The exact file digest
also binds the unreported fields. Older commands remain distinct.

On macOS 27.2.1 arm64, Rust 1.99.1, use the Task-231 environment and
the private `restart-234` directory under Task-166 evidence. The
independent comparison used the stored status and public-state results
without reopening protected content. Metadata matched on repeated checks
before preservation. The comparison is a pre-move check only.

```sh
D=experiments/task166-download-review
python3 -IB "$R234/metadata.py"
python3 -IB "$R234/compare_pins.py"
python3 -B "$D/verify.py" --restart-archive-only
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

PASS for 51 selected tests, 28 new CLI refusals, 24 profile tests,
81 browser tests, 58 workspace tests, one archived control and 34
script tests. All five measured pins and the original diagnostic
timestamp matched. Independent static review found no blocking issue.
Installation, actual preservation, Windows and hardware were NOT RUN.

Source `2c678ca49174a61389cf452596948eaa38bcca14`. All 188 cases in the full offline verification passed.
