# Task-216: Allow more review time for a new device replacement

| Field | Value |
|---|---|
| Task ID | Task-216 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Owner | Primary coordinator and Rust implementation agent |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-187](Task-187.md), [Task-190](Task-190.md),
[Task-194](Task-194.md), [Task-196](Task-196.md), [Task-203](Task-203.md)
and [Task-212](Task-212.md) are Done. The owner requested more time
before [Task-027](Task-027.md) proceeds. The previous rehearsal left at
most 9.467 seconds for review, authentication and input combined.
Follow the [operating limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment)
and retain every dispatch and delivery reserve.

## Acceptance criteria and checks

- [x] AC-001. Bound a new device replacement session to 200 seconds
  from startup. Bound the device operation from issuance on both clocks
  and respect earlier proposal, connection and cancellation limits.
  Never renew an existing window. Retain the 120-second authentication
  limit, 110-second browser cap and 30-second terminal cap. Keep property,
  diagnostic and proposal-only operations at their previous limits.
- [x] AC-002. Exercise the real local HTTP and journal capture path with
  synthetic approval and declined terminal input. Debit 12.533 seconds
  before review, 96 seconds for dispatch and two seconds for delivery.
  Check the exclusive cutoff and absence of dispatch. Retain the short
  session and expiry controls. Test the separate time limits.
- [x] AC-003. Run the focused transfer, connected, offline and repository
  checks from Task-212. Review the changes independently and record exact
  revisions, commands, evidence and remaining limitations.

This task changes source and uses local fixtures only. No installation,
credential enrollment, privileged service, real hardware, operator
qualification or phase decision is part of the test. A new executable
must be qualified separately before use. Historical evidence retains
the limits in effect at the time.

## Verification record · 2026-12-30

Base `9331eaa1f551b42ad90af916629c09b68e63cd6f`. macOS 27.2.1
(26B131) arm64, Rust and Cargo 1.99.1, Python 3.14.6, Node 25.6.1
and Ruff 0.15.0. Use the local [Task-212 inputs](Task-212.md#method-and-measurements)
with the clean fork at `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`,
property sources from `de571a6a582c87a0af8386c7431968037e8d1ba5`
and product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The two local simulator input digests were
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`
and `c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf`.
The earlier foreground candidate passed its original inventory check.

### Timing observations

The original transfer run in the sandbox failed on local socket
permissions. Outside the sandbox the unchanged source at
`ec33797314657fc7f734c91ee57b2c6f116e62ea` passed 15 transfer tests.
Its simulated refusal left 8,199 ms at the terminal. The first offline
run of the new code rejected two fixture proposals with Scope. They
inherited a documentation address. Both now use the existing synthetic
private route in proposal data. No network request goes to that address.

Independent review found that a forward wall correction could consume
the two seconds for delivery when the wall limit preceded the monotonic
one. Capture now reserves time on both clocks. Only delivery of a
checked, closed journal uses the original outer limits. The regression
checks helper arithmetic, including the case with 97 seconds left and
96 seconds needed for dispatch. The review confirmed the fix. No system
clock was changed.

The final focused run passed 17 transfer and destination tests. Offsets
below are milliseconds after charging the historical Before. The HTTP
client used a synthetic assertion and a private loopback listener.

| Case | Combined upper bound | Displayed cutoff | Receipt | Remaining at terminal |
|---|---:|---:|---:|---:|
| Short session, declined | 9,467 | 8,518 | 1,253 | 8,196 |
| Short session, unanswered | 9,467 | 8,671 | None | No prompt |
| New device session, declined | 89,467 | 88,227 | 1,279 | 29,999 |

The short expiry case sent no assertion. Both declined inputs stopped
before dispatch. No successful journal transfer followed either refusal.
These measurements establish neither human readiness nor transfer
duration on real devices.

### Commands

Set the same pinned local fixture, peer, property and fork paths as
Task-212. The updated proof disabled incremental compilation and debug
symbols to limit disk usage. The earlier comparison used default dev
settings. The original inventory check did not rebuild any executable.

```sh
D=experiments/task166-download-review
export RUST_TEST_THREADS=4
python3 -IB "$D/foreground_candidate.py" --check-foreground first e6a1a6879470d980fa55c4104674823f0b4cd87a6c6e684a5f9628549cb02801
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
python3 -B "$D/verify_connected.py" --transfer-only
python3 -B "$D/verify.py"
python3 -B "$D/verify_connected.py"
python3 -B "$D/verify_connected.py" --device-only
python3 -B "$D/test_connected_groups.py"
python3 -B "$D/test_foreground_build.py"
python3 -B "$D/test_foreground_candidate.py"
node --test "$D/review_test.mjs"
ruff check "$D"/{verify,verify_connected,foreground_build,test_foreground_build,foreground_candidate,test_foreground_candidate,test_connected_groups}.py
export CARGO_TARGET_DIR="$PWD/target"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs experiments/task153-broker/src/root_passkey.rs
```

The offline groups passed 119, seven and 15 cases plus one browser
case. The six administration tools rejected 12, 14, 15, 15, 21 and 26
invalid invocations respectively. The three Python runner and build
suites passed six, 15 and five tests. Node passed 73, the Rust workspace
passed 58 plus the separately selected archived case, and the project
scripts passed 34. Formatting, Clippy, Ruff, scope and diff checks passed.


### Technical acceptance

PASS for source `e86b25d0a8a81d6ec1bfc0e60199cc3e10b35d05`.
The focused device run passed 28 cases. The full connected run passed
143 cases in six groups plus three foreground, seven browser and nine
terminal tests. The source manifests in all four final proof logs match
the committed files. All six added cases ran in the full suite. Review
covered the source and the correction for forward clock adjustments.
Task-027 remains blocked on fresh executable qualification, operator
actions and physical evidence. No previous executable, selection or
permission changed. Original DCA, live credential and hardware NOT RUN.

Private evidence under `review-time-216` in the Task-166 evidence directory

| Log | SHA-256 |
|---|---|
| baseline.log | `7eae5cd5c5dd474aaef2cf8a075cedc57087a4c9a6ba2ed3944da2bf70403806` |
| baseline-local.log | `0a17bd68b09d659dbb66a3ffeb6a5c1ac415482800a6c82091b9bb52be8f8869` |
| candidate.log | `c80f01792aa60a62f28e76ffe09ca435ef606afc7708d0fc646857128f89f03d` |
| offline-a.log | `0515264887d35671eb79ab5a909fa36c462d6dd04fb15c74fb6be3006544c708` |
| offline-b.log | `8f90e3730cfd809b5edeace09a4ab724e5c8f17eaeab79f75988e26a425b8e45` |
| transfer-b.log | `a90aecb6e1307d2fc0c4e194101f818eecc9228aab3e357c74ec98e0303b7355` |
| device-b.log | `7cd0aabd109f3d77149192fbdfbf56de7b5f0fb554678449aac4d65976f3ba32` |
| connected-b.log | `63d65f9cd1bdcc059d17a0bffb0c27be150d38d9a1ae595b31d2c3f37e43b690` |
| project-b.log | `f93df499c420e22e0f5743dfa3fcc14f5a42861cb4ea8a0b99a7d71537b4fb74` |
