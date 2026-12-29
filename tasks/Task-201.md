# Task-201: Trace the original MDT group menu availability query

| Field | Value |
|---|---|
| Task ID | Task-201 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-024, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Restricted static compatibility analysis on the pinned private reference |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md) are Done.
The current [Task-013](Task-013.md) diagnostic calls an SDK entry
before constructing the original UI. Its status alternative can
reach an authorization change. Identify the narrower original
command availability query without executing any menu item.
Read [AGENTS.md](../AGENTS.md), [the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md),
[the private reference](../docs/REFERENCE-DCA.md) and
[the guarded metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [x] AC-001. A fixed, bounded metadata experiment reads only the
  pinned original DCA in the restricted child after the existing
  negative probes. Refuse a different identity or incomplete report.
  Keep original inputs, raw metadata and results private. Never load
  the target assembly, instantiate its resources or invoke its code.
- [x] AC-002. Relate the group control, its menu resource and command
  references to the original registration, availability handlers,
  device-address guard and SDK availability request. Report only the
  observed relationships and preconditions. Preserve unresolved
  routing, timing and other effects as runtime questions.
- [x] AC-003. Verify synthetic negative cases, repeated deterministic
  results on the unchanged reference, input and output restrictions,
  source and evidence identities. Record how the result constrains
  a possible later isolated UI test. Keep the existing runtime guard.

## Required checks

Exercise malformed or ambiguous binding evidence, call or identity
mismatch, missing or altered input, unsupported records, report drift
and the existing metadata wrapper and project checks. Retain both
restriction results for each real run. This investigation provides
no runtime denial receipt. A menu action, addressed project fixture,
new original UI execution and any bus operation remain outside it.

## Completion record

2026-12-29 UTC. PASS for the pinned static investigation at
`7ae52d0c00972b8c98cc5908a65920e4d8e85712`. The coordinator ran the
checks on macOS 27.2.1 (26B131, arm64), Python 3.14.6, Ruff 0.15.0,
PowerShell 7.6.7 and .NET 10.0.13. An independent agent reviewed
the reader, routing, bounds, guards and synthetic tests before the
source commit and reported no material finding. This supplied no
independent runtime or manufacturer review.

- AC-001 passed. The initial CLI rejected the missing mode. An added
  negative test then exposed four cases where integer or float one
  was accepted in place of a denial boolean. Both denials must now
  be JSON true. An equal-length zero image failed with
  `DCAPROBE_METADATA_FAILED` and produced no report. An initial nested
  macOS restriction prevented the probe from running. Each successful
  run used the restricted child and checked both negative probes.
- AC-002 passed. The [static map](../docs/DCA-GROUP-AVAILABILITY.md)
  records the input, resource identities, exact tokens, three handler
  relationships and the address, cache and context guards. The probe
  leaves the original bus guard unchanged.
- AC-003 passed. The first observation and both repetitions after
  formatting were byte-identical (`cmp`), 1,849 bytes each with SHA-256
  `66b235ce982ca3e94b9ba7e36d4de69185bc3ba948d031265ba39b9549c7f517`.
  Each recorded `write_denied=true`, `network_denied=true` and
  `runtime_execution=NOT_RUN`. The inputs and reports stayed private.

### Reproduction

Use the private stage and guarded command in the static map for each
fresh observation. Use the same command with a 452,608-byte zero file
under the pinned leaf name for the denial trial. The variable
`DCA201` denotes `experiments/dca-integration`, `META201` denotes
`experiments/dca-metadata` and `PROOF` denotes
`experiments/task166-download-review`, all rooted at the checkout.
The workspace used the pinned v1 toolchain and the pre-existing private
offline fixtures. No optional Secure feature was requested.

```sh
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-GroupAvailabilityMetadata.ps1"
ruff check "$META201/run_probe.py" "$META201/test_group_availability.py"
ruff format --check "$META201/test_group_availability.py"
python3 -B "$META201/test_run_probe.py"
python3 -B "$META201/test_group_availability.py"
git diff --check
for script in "$META201/Test-ReferenceMetadata.ps1" "$PWD/experiments/dca-member-map/Test-MemberMetadata.ps1" "$DCA201/Test-EntrypointMetadata.ps1"; do
printf "Owned test %s\n" "${script##*/}"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$script"
done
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

PASS for the 31 new owned reader cases, 29 existing and 7 new wrapper
tests, 9 reference, 31 member and 638 entrypoint checks, 58 ordinary
workspace tests plus the separately selected archived transcript and
34 project script tests. Formatting, lint, scope and whitespace checks
passed. Original WPF execution, SDK queries, denial callbacks, Windows
isolation and hardware were NOT RUN. [Task-013](Task-013.md) remains
Blocked. No phase gate decision was made.

Private logs under the Task-201 evidence directory

| File | SHA-256 |
|---|---|
| `red.log` | `29306a046303a029574c1b7ff502aa0288413dc65323ea4218029fdd87f0b7a5` |
| `red-booleans.log` | `94f5b109b8611312f65df03b6577527fecc05a1b925964c898fb0fe7c015bf16` |
| `owned-suite-final.log` | `2cb71b60a96a8644634e83f816861963a6c7a1272a6c4d460559ecc3a6d9c695` |
| `existing-workers.log` | `0fffe65680fdeb0b4414c03e61a12998948d956f700c15a4abdcea5d745e5dcc` |
| `denial-final.log` | `ed5d2a5585eb3064c9d69088bce6537d9b9bf623971d5734011d172675a057eb` |
| `reference-first.log` | `8cd28472af76b4fc2b904d26671fda4db34324b0eaa0a8d2cfa3ad5a7e78f076` |
| `reference-stable.log` | `8cd28472af76b4fc2b904d26671fda4db34324b0eaa0a8d2cfa3ad5a7e78f076` |
| `reference-repeat.log` | `8cd28472af76b4fc2b904d26671fda4db34324b0eaa0a8d2cfa3ad5a7e78f076` |
| `project.log` | `1526476bc833180b8dde5c46bcf8f8e779e57dc4e137b23b73e00eb1bea41ad3` |
