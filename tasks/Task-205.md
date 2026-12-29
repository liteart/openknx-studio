# Task-205: Check the original WPF availability query for side effects and suppressed failures

| Field | Value |
|---|---|
| Task ID | Task-205 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md), [Task-202](Task-202.md), [Task-204](Task-204.md) are Done.
[Task-013](Task-013.md) requires a benign original UI trigger. The
[group menu map](../docs/DCA-GROUP-AVAILABILITY.md) identifies a
candidate. The map checks selected guards but does not inventory
all direct calls, stores or exception handlers in its availability
getter. The [owned test](Task-204.md) establishes no original behavior.
Examine the candidate before integrating any original request.
Follow the [DCA contract](../docs/DCA-CONTRACT.md),
[private input decision](../docs/ADR-005-owner-authorized-private-dependencies.md)
and [guarded metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [x] AC-001. Extend the restricted metadata experiment with a separate
  fixed query profile for the pinned DCA. Keep the old profile and both
  original execution guards intact. Check the selected command, view,
  target, busy check, availability cache and handler identities. Do
  not load original assemblies or instantiate WPF resources.
- [x] AC-002. Inventory direct calls, relevant field access and exception
  handling along the selected original handler and its two manager
  getters. Identify any covering handlers for the SDK query. Reconcile
  the result with the existing pinned SDK callback evidence and flag
  possible side effects or denial masking. Distinguish static references
  from observed behavior. Stop on a conflict.
- [x] AC-003. Prove bounded reads and report validation with owned
  negative tests and repeated restricted readings. Document the evidence,
  limitations and the consequence for a possible isolated observation.

## Required checks

Run the metadata worker and wrapper tests, project checks and the
existing bus denial guard tests. Require write and network denial in
the restricted reader before opening a private input. Verify the wrong
image and a changed report fail. No original execution, SDK runtime,
command dispatch, live traffic or change of any access control.

## Completion record

PASS for the static investigation on 2026-12-29, editor
`66077f9c89fdb546fcd0a2235f57f73bd93d19c5`. The [query map](../docs/DCA-GROUP-AVAILABILITY.md#direct-effects-of-the-selected-query)
records both input pins, the previous menu, all nine direct calls,
seven field references and the command declaration. Neither the three
MDT bodies nor the previously inspected SDK wrapper contains a local
exception region. The availability cache has one store. The handler
can alter two event properties. There is no direct invocation of
Execute in these bodies. Effects of called functions, inherited
dispatch, runtime values and propagation remain unresolved.

The two new wrapper tests first failed against the previous interface.
An independent source review found no material conflict and suggested
testing exception coverage through a complete owned PE. The three
additional checks use the first instruction of the protected range,
the first instruction of its handler and the instruction immediately
after that handler. All passed. The reader SHA-256 was
`bd2079642073542b6d9a7d08abd2886f48c922b3c36733e246c2a6f85f1c719e`.

With PowerShell 7.6.7 on macOS 27.2.1 (26B131, arm64), use the
[stage and commands](../docs/DCA-GROUP-AVAILABILITY.md#pinned-input-and-method)
for one old and two new readings. Each used a fresh private directory.
Both child restrictions had to succeed before the metadata worker ran.
A fourth run used a zero-filled file of the same size and leaf name.
It failed with `DCAPROBE_METADATA_FAILED` and produced no observation.
The previous profile reproduced all 1,849 bytes of its earlier result
(`66b235ce982ca3e94b9ba7e36d4de69185bc3ba948d031265ba39b9549c7f517`).
Both new reports were identical at 7,550 bytes and SHA-256
`77f7551caae47074cbd139085100ee91a1b2c60555f3e8f65b21d2a10e987b45`.
The emitted original map matched after excluding the new section and
operation name. All 247 independent in-memory changes to scalar
values or empty containers were rejected. The old profile also
rejected the complete new report.

All eight private static reports matched the [Task-013 manifest](Task-013.md#remaining-work--2026-12-29).
The original getter matched all four call and six field offsets,
tokens and names. The two SDK reports agreed on the wrapper and
host member signature and the inspected host getter. No original
assembly was loaded. Windows UI, original denial, isolation and
hardware were NOT RUN. Both original entry guards are unchanged.
Task-013 remains Blocked.

Run at the repository root with Python 3.14.6, pinned Rust 1.99.1
and the selected PowerShell executable in `PWSH`. Use absolute paths
for `DCA201` (experiments/dca-integration), `META201`
(experiments/dca-metadata), `PROOF` (experiments/task166-download-review)
and `D201` (private Task-205 evidence directory). The last four
commands compare the retained private reports with local checkers.

```sh
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-GroupAvailabilityMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-SdkAddressMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-HostBusDenial.ps1 -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-OwnedAvailabilityRoute.ps1 -SelfTest
python3 -IB -m unittest discover -s "$META201" -v
ruff check "$META201/run_probe.py" "$META201/test_group_availability.py" "$META201/test_sdk_address.py"
ruff format --check "$META201/test_group_availability.py" "$META201/test_sdk_address.py"
git diff --exit-code -- experiments/dca-constructor
git diff --check
python3 -B scripts/check_project_scope.py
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
cmp "$D201/peold.json" "$PWD/private/evidence/task201-group-menu-20261229/reference-stable.json"
python3 -B "$D201/check_final.py" pe1 pe2
python3 -IB "$D201/mutations.py" pe1
shasum -a 256 < "$DCA201/GroupAvailabilityMetadata.cs"
```

PASS for 31 prior and 28 query cases, 23 SDK cases, the denial and
route policy tests, 46 Python metadata tests, the 9 reference, 31
member and 638 entrypoint checks, 58 ordinary workspace tests, the
separately selected archived transcript and 34 project script tests.
Formatting, lint, scope and whitespace checks passed.

Private logs under the Task-205 evidence directory

| File | SHA-256 |
|---|---|
| `red.log` | `d0c895a3ec7512eb56ac53e28646c4378c72145742ca891ea2636a98757c4dd0` |
| `pe1.log` | `3de474eaec9338eeadffe59bdf0c46f76ae308b2562cccaa20291724f18bad98` |
| `pe2.log` | `3de474eaec9338eeadffe59bdf0c46f76ae308b2562cccaa20291724f18bad98` |
| `peold.log` | `4139eef95bbe508c0caf64462ab7d326c4edcb8e4ccd1f8d26305039192efcae` |
| `pebad.log` | `9fd5e5591c37c24638b1cc3d856da4bc14014cefe5998b8b54c4a37251b00922` |
| `pechecked.log` | `7d34953361c0a1315ee2616c32add186b5e4aaa9f861c63ad92b142f458043e1` |
| `localpe.log` | `e485d0c56f99fb86d629492ace97c92449e8e3de3f5448b614879920a1b5cc42` |
| `extra.log` | `e00202c7a5b15afd401bc6cd75d1dc7b8e4ef13364751bea30008b6e13b6dabe` |
| `projectpe.log` | `fa08b4ea66d9d189067d1c4eb090e6284db83268f1c4d2b0af0f73436de0eedb` |
