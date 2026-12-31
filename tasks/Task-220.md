# Task-220: Bind stopped-program Device Control to the reviewed switch plan

| Field | Value |
|---|---|
| Task ID | Task-220 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / poc/product-download, temporary review broker |
| Requirement references | [R-001, R-010, R-022, R-023](../docs/REQUIREMENTS.md) |

## Scope and prerequisites

[Task-026](Task-026.md), [Task-158](Task-158.md) and [Task-165](Task-165.md)
are Done. The [Task-027 incident](Task-027.md#device-control-evidence--2026-12-31)
establishes a second, exact Device Control state at index 15. Follow
[the download contract](../docs/POC-C-DOWNLOAD-PLAN.md).
Only qualify the corrected plan and its evidence handling offline.
No change to installed binaries, retained state or the device is authorized.

## Acceptance and tests

- Preserve the registered running-program plan and pin. Add a separate
  immutable stopped-program plan. Only steps 15 and 16 differ. Both
  previews must identify the exact read, write and echo before approval.
- Bind compiler, material, typed knust selection, response, confirmatory
  read, journal and independent verifier to the reviewed pair. Keep the
  initial and final clear-control checks. Never choose a plan from a
  device response, retry a write or accept an unrelated control bit.
- Reproduce the incident at index 15 on a synthetic peer. Verify the
  corrected selection and negatives including cross-plan responses,
  substituted evidence and stale review. Retain all earlier peer checks.
- Record commands, revisions, platform, test evidence and limits.
  A simulated response cannot qualify the physical device or grant a retry.

## Offline acceptance · 2026-12-31

Source `74956de49b8e292d3e54c93ef1301b3a9b07dd89` on macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6.
Use the [Task-216 proof environment](Task-216.md#verification-record--2026-12-30)
for the pinned product, property source, two local peers and fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`. Four test threads, three
build jobs, incremental builds and dev debug information disabled.
Keep a separate target for the connected suite. Private logs are in
`control-220` under the Task-166 evidence directory.

```sh
B=poc/product-download
D=experiments/task166-download-review
cargo fmt --manifest-path "$B/Cargo.toml" --all -- --check
cargo clippy --manifest-path "$B/Cargo.toml" --workspace --all-targets --locked --offline --no-default-features -- -D warnings
cargo test --manifest-path "$B/Cargo.toml" --workspace --locked --offline --no-default-features
cargo test --manifest-path "$B/Cargo.toml" --locked --offline --test glass_lite_plan -- --include-ignored
sh "$B/plan-proof/verify.sh"
python3 -B "$D/verify.py"
python3 -B "$D/verify_connected.py"
python3 -B "$B/function-proof/postcheck_check.py" --loopback
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -IB scripts/check_project_scope.py
git diff --check
```

PASS for the offline scope. Product workspace 79 passed, 13 ignored.
All five selected product cases and five in-memory simulator cases
passed. The historical plan stopped at the mismatched property. With
the stopped selection, the peer accepted 05 and verified memory.
The property transition is explicitly seeded in the test. No claim
about physical acceptance follows. The private historical comparison
produced preview SHA-256
`4d9355d4ef157bbeea3c35ba79e659e515ae42b9a651689e6a74bc7461cc9704`.
Only indices 15 and 16 and the resulting digest changed. This is
an offline comparison with old inputs, never a live proposal.

Independent review identified missing durable evidence of the second
read. After correction the review passed. The writer now records the
read in the intent at index 17. Missing, crossed and echo-only records
fail before independent readback. The sandbox initially denied test
sockets. The native offline suite passed 156 tests. The connected
suite passed its 146 selected cases plus signal, browser and terminal
checks. The reader passed 13 unit and 11 peer cases. The separate
handoff exposed the earlier timing mismatch tracked in
[Task-222](Task-222.md). Root checks passed with 58 tests and the
separately selected archived case. Hardware and Windows were NOT RUN.
The installed programs remain unchanged.
