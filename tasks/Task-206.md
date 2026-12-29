# Task-206: Identify how the original MDT window selects its commissioning view

| Field | Value |
|---|---|
| Task ID | Task-206 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md) and [Task-205](Task-205.md) are Done.
The [visible window records](Task-010.md#visible-original-ui-checkpoint--2026-11-02)
name a main dialog. The [group query](../docs/DCA-GROUP-AVAILABILITY.md)
targets a different control. The old toolbar handler report identifies
a getter and a setter but leaves the control type and effects of both
accessors open. [Task-013](Task-013.md) needs to distinguish displaying
a view from starting a commissioning operation.

Follow the [DCA contract](../docs/DCA-CONTRACT.md), [private input decision](../docs/ADR-005-owner-authorized-private-dependencies.md)
and [restricted reader procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [x] AC-001. Extend the fixed restricted metadata experiment for the
  pinned original, retaining existing profiles and both execution guards.
  Check the actual toolbar handler and the exact target identities and
  signatures of the selected getter and setter.
- [x] AC-002. Inventory the direct construction, calls, fields and
  exception regions of the selected methods. Identify the relationship
  to the group view where supported. Distinguish view selection from the
  separate action inside the view. Record uncertainty, other effects and
  remaining conditions for an isolated observation.
- [x] AC-003. Reconcile the result with the archived UI and handler
  observations. Demonstrate bounded reading, repeated restricted results,
  input identity and rejection of malformed or altered evidence.

## Required checks

Run the metadata worker and wrapper tests, project checks and existing
denial guard tests. Require the existing child write and network
restrictions before each private read. Check the wrong image, altered
report, ambiguity and unsupported body shapes. Keep manufacturer bytes
and raw observations private. No original assembly loading, class
construction, navigation, command, vendor execution or bus access.

## Completion record

PASS for the static experiment on 2026-12-29 UTC. Editor
`a58ed0d381d066864e144c1f61ec7f828aa6ef46`, macOS 27.2.1 (26B131)
arm64, PowerShell 7.6.7, .NET 10.0.13, Python 3.14.6, Ruff
0.15.0 and Rust 1.99.1. See the [selection map](../docs/DCA-GROUP-AVAILABILITY.md#from-the-main-dialog-to-the-group-tree)
for the input, method identities and interpretation.

- AC-001 PASS. The old CLI rejected the missing profile. The first
  restricted measurement on the pinned image refused to issue a
  qualified report. Independent review clarified that literal values
  in these three bodies stay unresolved. The separate registration
  check still reads the two required suffixes. The final worker and
  validator agree on this scope. The measuring code is absent from
  the integrated source. The original entry guards are unchanged.
- AC-002 PASS. The toolbar handler, getter and setter have 18 direct
  call sites including the constructor, 19 field references and no
  local exception regions. The getter references the commissioning
  view constructor. The setter includes the active-device getter,
  data context setter, content assignments, layout changes, a scenes
  tree rebuild and four notifications. Reachability, event effects
  and the actual active control remain undetermined.
- AC-003 PASS. The final reports matched at 9,872 bytes, SHA-256
  `7c765278a72f678eb5b952751b4a60dd961b37981deed49d5ad655dab1882140`.
  Both earlier profiles reproduced the exact [Task-205](Task-205.md)
  results. All four cross-profile substitutions and 716 independent
  changes in fields, types, membership or order were refused. The
  mixed worker switches failed before reading the absent fixture.
  Nested sandboxing stopped the first zero-filled input at the
  restriction probe. Under the required independent child policy the
  same-size wrong image failed metadata validation. Neither attempt
  created a report. The real reads each confirmed both denials.

The archive comparison checked the following private SHA-256 values
and both original source audits from [Task-010](Task-010.md#visible-original-ui-checkpoint--2026-11-02).

| Input | SHA-256 |
|---|---|
| Original UI entry inventory | `36e96d7545f3d58b2faccc136ecd9d16c2bc5499b338e2d2bc3cc174c777fbd7` |
| Component connector inventory | `c2092a83a2a12c6e927721d634df2be37c37506dad694d79f5575ae184b316f6` |
| Click handler inventory | `4a5fc5529e5757e204f026ae958f6016d390999d3d6972fdc562d043f9dce69f` |
| Earlier rendered window logs, in cited order | `230fc138d80ed10ed18627e7f439035b5269ada6339811f8caa11072aff6dec5` and `4fb2669c8b1f96bf06946c6dea41aab02165109ed401b54d8632ecfca1f861d7` |

Use the [guarded command](../docs/DCA-GROUP-AVAILABILITY.md#from-the-main-dialog-to-the-group-tree)
with a new stage for each read. Repeat with the two previous profiles
and a stage holding a 452,608-byte zero fixture for the rejection.
For the shell checks use the pinned tools, private project fixtures
and `PROOF` from Task-205. The separately retained comparison scripts
require the private reports at the names below. The owned tests
require no original assembly.

```sh
export D201="$PWD/private/evidence/task206-view-map-20261229"
export DCA201="$PWD/experiments/dca-integration" META201="$PWD/experiments/dca-metadata"
python3 -IB "$D201/check_archive.py"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-GroupAvailabilityMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-SdkAddressMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-HostBusDenial.ps1 -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-OwnedAvailabilityRoute.ps1 -SelfTest
python3 -IB -m unittest discover -s "$META201" -v
ruff check "$META201/run_probe.py" "$META201/test_group_availability.py" "$META201/test_sdk_address.py" "$META201/test_view_selection.py"
ruff format --check "$META201/test_group_availability.py" "$META201/test_sdk_address.py" "$META201/test_view_selection.py"
git diff --exit-code -- experiments/dca-constructor
git diff --check
python3 -B scripts/check_project_scope.py
"$PWSH" -NoLogo -NoProfile -NonInteractive -Command '
$ErrorActionPreference = "Stop"
$bad = Join-Path $env:D201 "absent-owned-noninput.dll"
if (Test-Path -LiteralPath $bad) { throw "unexpected path" }
try {
  & (Join-Path $env:DCA201 "Read-GroupAvailabilityMetadata.ps1") -InputPath $bad -InputSha256 ("0" * 64) -ViewSelection -Query
  throw "conflict accepted"
} catch {
  if ($_.Exception.Message -cnotmatch "^DCAGROUP_PROFILE:") { throw }
}
if (Test-Path -LiteralPath $bad) { throw "unexpected output" }
Write-Output "PASS mixed profiles refused on absent owned input before worker read"
'
for script in "$META201/Test-ReferenceMetadata.ps1" "$PWD/experiments/dca-member-map/Test-MemberMetadata.ps1" "$DCA201/Test-EntrypointMetadata.ps1"; do
    "$PWSH" -NoLogo -NoProfile -NonInteractive -File "$script"
done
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
cmp "$D201/exact1.json" "$D201/exact2.json"
cmp "$D201/oldmenu.json" "$PWD/private/evidence/task201-group-menu-20261229/reference-stable.json"
cmp "$D201/oldquery.json" "$PWD/private/evidence/task205-group-query-20261229/pe1.json"
python3 -IB "$D201/verify_final.py"
python3 -IB "$D201/alter_final.py"
```

Owned groups 31, query 28, view selection 7, SDK address 23,
Python wrapper 53, reference 9, member 31, entry 638, both host
policies, 58 regular Rust tests, one separately selected transcript,
34 project script tests, scope, lint and formatting passed. An initial
format check identified the new Python test and passed after formatting.
Windows UI, navigation, vendor runtime, bus isolation and hardware
were NOT RUN in this investigation. Task-013 remains Blocked.

Private logs under the Task-206 evidence directory

| File | SHA-256 |
|---|---|
| `red.log` | `8181d876d4ca971398e7aaa73d7027a3c8dc273763aaffb8aa3cf557a2dd5019` |
| `archive.log` | `02892892f2a6b86d6aef98032f17fe0cda7c59e037b2aacb4af0b19c51b754ca` |
| `measure1.log` | `cce4ae6fbc4af7e61900b028a746ba1a4d733dc80227ba57157d264563e488ff` |
| `verifiedw.log` | `504577ba9ad9b4f8a0ee9f9f3358d28cae88d2e1e5fa723bfc1e63ed98edc651` |
| `wronglocal.log` | `501268652a922a754bd0440e7e7133bc5f73a00ded148e71dff87fb9a33fffdc` |
| `wrongfinal.log` | `a31b517f834efd631dba5ee90948da53d3beb61050e37995ecdae48906ee163b` |
| `exact1.log` | `656f86cc7fad67b9ae3c5f8b9fc947f0e99c1f811da7a0c6121b7da122892e90` |
| `exact2.log` | `656f86cc7fad67b9ae3c5f8b9fc947f0e99c1f811da7a0c6121b7da122892e90` |
| `oldmenu.log` | `36cda68371b8e900ef897a947efe68725439ba6938a9a61fdb4bb24bf156329f` |
| `oldquery.log` | `0f600725525791577bd8ee7edc62641e10b384feb54e15964787dc3d514dd968` |
| `crosscheck.log` | `1527ff9825de81554c1d611a78e8fd1bf490c4e45744ce8968a48a4b99e4f66e` |
| `localfinal.log` | `38e84412ad167c53c97c7b5a00dc6b70c13e037c130c2a3ecf4851df70c2ad5f` |
| `otherworkers.log` | `e00202c7a5b15afd401bc6cd75d1dc7b8e4ef13364751bea30008b6e13b6dabe` |
| `project.log` | `ef7e1377e6551a12cf40888d68f97525d5db31e9bc7d3c6be9f2b647923faa79` |
