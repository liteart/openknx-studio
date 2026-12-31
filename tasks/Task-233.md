# Task-233: Preserve typed basic restart failures

| Field | Value |
|---|---|
| Task ID | Task-233 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-023](../docs/REQUIREMENTS.md) |

## Scope and prerequisites

Task-165 and Task-220 are Done. The [Task-027 incident](Task-027.md)
lost the public knust error at restart. Follow the
[download contract](../docs/POC-C-DOWNLOAD-PLAN.md).
Limit changes to offline diagnosis in the connected editor adapter and
focused tests. No installed files, protected records or device operations.

## Acceptance and tests

- Retain bounded, stable terminal error categories from the pinned public
  knust API. Never disclose raw errors or infer a missing acknowledgement
  or a specific phase from timing. Preserve the generic fallback.
- Test representative errors and propagation through the failure path.
  Preserve uncertain status, cleanup, no retry and blocked postconditions.
- Run the connected verification suite. Document compatibility and limits.
  This cannot reclassify historical results or release any gate.

## Offline verification · 2026-12-31

The earlier adapter mapped every error to `download_link.restart`.
The new adapter maps twelve public variants to fixed keys. Unknown
variants retain the previous key. It discards gateway status values
and transport details. The typed reason is retained when the journal
rejects an unknown outcome. Existing cancellation, expiry and storage
failure precedence still applies. The physical and rehearsal terminal
writers share the key mapping.

Platform was macOS 27.2.1 arm64 with Rust 1.99.1. The clean knust pin
was `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`. Use the private
[Task-220](Task-220.md) connected test environment and local peers.

```sh
D=experiments/task166-download-review
rustfmt --edition 2024 --config skip_children=true --check "$D/connected.rs" "$D/connected_tests.rs"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
python3 -B "$D/verify_connected.py"
git diff --check
```

The three focused tests passed, including a synthetic failure at
index 50 with one intent, unknown outcome, blocked advancement and
a separate loopback terminal. Cleanup flags in this fixture are supplied
inputs. Independent source review found no blocking issues. The workspace
passed 58 tests and the separately selected archived case. All 34 script
tests passed. The new host was neither installed nor run on hardware.
Windows was NOT RUN. Historical evidence remains unchanged.

PASS for the offline scope at editor `21cbd1c387d063054be295683de19b96ffc85cd2`.
The connected suite passed 149 selected tests across six groups
plus the signal, browser and terminal checks. Private evidence in
`diagnosis233/connected1.log` has SHA-256
`2cd963444486dda5fd996c8a76448f7080718989666569edf5532befaa45d8bd`.
Task-027 remains blocked.
