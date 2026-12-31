# Task-232: Qualify the unused review preservation package

| Field | Value |
|---|---|
| Task ID | Task-232 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-231](Task-231.md) and [Task-230](Task-230.md).
Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-unused-review-before-diagnostic-archival)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the fixed unused review helper and read-only installer
  preflight. Refuse mixed build modes, graph changes and other destinations.
- Build from a pinned committed export. Check inventory, package, single
  destination, scripts and payload, including mutations and independent
  expansion. Keep the development package private.
- Exclude installation and all protected operations.

## Offline acceptance · 2026-12-31

PASS at `175a38c40bb4cd60c52943ec55b3e76c6e6d9c84`, tree
`a73ae0d5b6e3a603030ef593b98249f02d2cb56e`. macOS 27.2.1 arm64,
Rust 1.99.1 and Python 3.14.6 in the Task-231 environment.
The private `unused-232` evidence directory (R232) contains the pinned
adapter, independent inspector, mutation tests and execution logs.
The build graph matched
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.
Independent source review found no blocker.

```sh
D=experiments/task166-download-review
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/install_preflight.rs
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-unused
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$R232/test_unused_contents.py"
python3 -IB "$R232/test_unused_package.py"
python3 -IB "$R232/unused_package.py" --stage-unused review
J232=e531290c817f6b7bdb34a37c434737cf7e385b69ba4089656bf49830ae89681f
K232=3ddf7d8f0cdbb4158a9c9f928e1ade15362ee420766f12c5805bbd638deb0dfc
python3 -IB "$R232/unused_package.py" --check-unused review "$J232"
python3 -IB "$R232/independent.py" "$J232" "$K232"
python3 -IB "$R232/mutations.py" "$J232"
```

All 24 build profile, 17 preflight, 34 script, four contents and five
package tests passed. The workspace passed 58 tests and the ignored
transcript passed separately. Git used a temporary directory fallback.
The reopened inventory matched staging. Independent expansion verified
the single destination, ownership, modes, preinstall and both arm64
ad-hoc signatures and system dependencies. Modified package, inventory
and build log copies were rejected. The installer itself is unsigned.
No installation, protected operation, Windows or hardware test ran.
