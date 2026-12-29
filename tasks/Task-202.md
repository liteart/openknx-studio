# Task-202: Trace the SDK address condition for the DCA fixture

| Field | Value |
|---|---|
| Task ID | Task-202 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-024, R-028, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md) are Done.
The [original availability query](../docs/DCA-GROUP-AVAILABILITY.md)
can skip the SDK when the device lacks an individual address. The
[existing fixture](../experiments/dca-constructor/ProjectConstructorProbe.cs)
supplies an empty nullable address. Determine what the two pinned SDK
assemblies establish before proposing an isolated UI trial for
[Task-013](Task-013.md). Follow [the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md) and
[the static SDK procedure](../docs/DCA-SDK-STATIC-FACTORIES.md).

## Acceptance criteria

- [x] AC-001. Add a fixed, bounded read of the SDK and ObjectModel
  metadata under the existing restrictions. Check both original input
  identities before analysis. Keep the original files and raw evidence
  private. No SDK loading, reflection invocation or device operation.
- [x] AC-002. Identify the actual SDK device property, its address
  dependencies and the address parameter in the selected factory.
  Distinguish static facts, unresolved branches and required runtime
  observations. Document what this means for the current fixture.
- [x] AC-003. Check owned positive and negative cases, input and report
  integrity, reproducibility on both pinned inputs and absence of changes
  to the launcher and host. Record source, checks and evidence identities.

## Required checks

Exercise missing, altered, ambiguous or incomplete evidence and refusal
on a failed restriction, repeat the pinned read under the guarded wrapper,
and run the related regression and repository checks. Keep the original
runtime guard. An addressed fixture, Windows execution, denial evidence
and any interaction with hardware are outside this static investigation.

## Completion record

2026-12-29 UTC. PASS for the restricted static investigation at
`55b69f0221e974a9bcf97897e5ef66ed8b1c90c2`. The coordinator ran
the checks on macOS 27.2.1 arm64 (26B131), PowerShell 7.6.7,
.NET 10.0.13, Python 3.14.6, Ruff 0.15.0 and Rust 1.99.1.
An independent agent reviewed the scope, restrictions, pin order,
bounded metadata reader, diagnostics and tests before commit. It
reported no material finding. It did not run the private experiment.

- AC-001 passed. Both original files were pinned together. The
  independent corruption trials replaced each input in turn with
  equal-length zeros. Both exited 1 with
  `DCAPROBE_SDK_ADDRESS_INPUT_HASH`, no standard output and no
  report. No original assembly was loaded.
- AC-002 passed. The [address evidence](../docs/DCA-SDK-ADDRESS.md)
  lists the two image identities, factory and getter relationships
  and independent product check. The first restricted discovery
  identified the hardware dependency. The second added the selected
  hardware getter. The final mode pins both the shape and canonical
  digest. A nullable factory address and a hardware capability are
  distinct. The runtime value remains unknown.
- AC-003 passed. Two final runs in fresh stages returned identical
  6,816-byte reports (`cmp`), SHA-256
  `eb12be346f5e792357b974708e4cb0e0a642f622a1171987cb86331b4f16518a`.
  Both reported `write_denied=true`, `network_denied=true` and
  `runtime_execution=NOT_RUN`. The compact ASCII JSON digest of the
  sorted metadata object is
  `12268cabbb438bc64038a1cb261e61e49f86e8a105807e1b4dcbec7d5b5ff750`.
  The launcher, host and runtime refusal remain unchanged.

### Reproduction

Use the [guarded command](../docs/DCA-SDK-ADDRESS.md#private-inputs-and-reproduction)
for each run. For the separate XML check, use
`python3 -IB product_value.py "$REFERENCE_DIRECTORY"` in the private
Task-202 evidence directory, with the reference archive directory as
the sole argument. The private script SHA-256 is
`737169c09c4e647b7c4bd62edf1e995b17554261e02f43671dfa423dc0bb826a`.
For the following checks `DCA202` and `META202` are the absolute
checkout paths to `experiments/dca-integration` and
`experiments/dca-metadata`. `PROOF` identifies
`experiments/task166-download-review`. Use the pinned v1 tools and
existing offline fixture environment.

```sh
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA202/Test-SdkAddressMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA202/Test-GroupAvailabilityMetadata.ps1"
ruff check "$META202/run_probe.py" "$META202/test_sdk_address.py"
ruff format --check "$META202/test_sdk_address.py"
python3 -B -m unittest discover -s "$META202"
git diff --exit-code -- experiments/dca-constructor
git diff --check
python3 -B scripts/check_project_scope.py
export CARGO_TARGET_DIR="$PWD/target"; cargo fmt --all -- --check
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

PASS for 23 owned SDK cases, 31 menu cases, 44 Python metadata tests,
58 ordinary workspace tests plus the archived transcript separately,
34 project tests, formatting, lint, scope and diff checks.
Original SDK invocation, WPF operation, denial, guest isolation and
hardware were NOT RUN. Task-013 and the phase decision remain open.

Private logs under the Task-202 evidence directory

| File | SHA-256 |
|---|---|
| `discovery01.log` | `2ce3040d7d3c6584a9f8c22349250dfbee88d8b6845e67a1abb405cc0f8b4518` |
| `discovery02.log` | `fccdea12f9457360f363f146246a5fce9bda0ca1868ec670118ef7b704f80e3c` |
| `owned-v1.log` | `3029c6defaf517d845a60f438d4d5bc987a6b297d06b6185bc6542861dc59f34` |
| `reject-sdk.log` | `824339e5add63bb8047e9933d7183cdf86b1b2dca760df3fe45eeb1bf13aa0d0` |
| `reject-om.log` | `5fe2f9d02987c16b7f1aa5f3f94ab0d4952f24000761e6297c54ef6b832ea76f` |
| `final-first.log` | `9509d3f72fea0112a38ec9e211248926eee4e75b06b621a549f6d5c513493f6b` |
| `final-repeat.log` | `9509d3f72fea0112a38ec9e211248926eee4e75b06b621a549f6d5c513493f6b` |
| `product-final.log` | `4dc50f0cd05b300ee41045f228b71e43bc4971716899a21acfeaf2b8e5f18407` |
| `project-v1.log` | `7d4c949a4857444a2204a87a5c84dd1ab686b497f4317bf0a82c7620133c5a01` |
