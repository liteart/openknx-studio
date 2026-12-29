# Task-204: Witness a routed WPF availability denial in an owned fixture

| Field | Value |
|---|---|
| Task ID | Task-204 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md), [Task-195](Task-195.md), [Task-201](Task-201.md), [Task-202](Task-202.md) are Done.
[Task-013](Task-013.md) needs to distinguish a denied original UI
request from a direct SDK call. Establish that distinction first with
an owned WPF tree, the real deny-only host proxy and an owned callback
interface. Use the [DCA contract](../docs/DCA-CONTRACT.md),
[menu evidence](../docs/DCA-GROUP-AVAILABILITY.md),
[SDK evidence](../docs/DCA-SDK-ADDRESS.md) and
[Windows build profile](../docs/POC-CLEAN-HOST-CONSTRUCTOR.md#windows-26300-reference-build).
This proof is independent of the Windows network isolation test.

## Acceptance criteria

- [x] AC-001. In an owned Windows STA test, issue only a
  `RoutedCommand.CanExecute` query on a real WPF child. Observe the
  original route in the owned tree, the selected command handler and
  one typed denial inside that handler. Require a closed lifetime,
  no returned value and no invocation of an execution handler.
- [x] AC-002. Reject a direct callback as UI evidence, a skipped query,
  unexpected calls and attempts outside the query. Verify the same
  proxy's sticky denial and final counters. Exercise negative cases
  without a bus, external driver, SDK or manufacturer code.
- [x] AC-003. Build and run on the pinned Windows profile. Retain
  reproducible commands, file identities, positive and negative
  results, a non-success case for an altered observation and original
  entry guard regressions. Keep the existing guest build, launcher
  and production sources unchanged.

## Required checks

Use only reviewed project-owned sources and the pinned framework
dependencies. Reject extra command arguments, timeouts and unforeseen
results. Run the owned test on Windows, the existing host denial tests
and applicable project checks. Do not launch the original experiment,
assign an address, execute a device command, change guest isolation,
or claim original UI routing or hardware results.

## Completion record

PASS for the owned WPF route, 2026-12-29. Source
`f6e45ccd78c993dca8d27b8cdb75c9de41cb65a9`. Independent review found no source
blocker before the new Windows build. [Reproduction and scope](../docs/DCA-GROUP-AVAILABILITY.md#owned-wpf-route-check).

- AC-001 PASS. On Windows build 26300 with the
  [Task-195 profile](Task-195.md), Windows PowerShell 5.1.26100.10248,
  session 0, noninteractive x64 .NET Framework STA, the preview passed
  from parent to child. The query bubbled from child to parent.
  Exactly one denial was recorded inside the handler with no returned
  value or execution. After close there was one entry, lifetime 2,
  nothing in flight, a sticky fault and no broken recorder.
- AC-002 PASS. All twelve Windows cases passed, including the direct
  callback, three skipped callbacks, unexpected, repeated and late
  calls, changed target or parameter, altered evidence and missing query.
  The separate argument trial returned exit 2. Both entry guards also
  refused with exit 2 before starting a child or entering MainCore.
  No input directory or log appeared in those two refusal tests.
- AC-003 PASS. Source and references matched the original 30-file
  private stage before and after the run. A fresh subset used 13
  unchanged project files plus the two new files. Neither guest
  observation script from the older stage was used. Execution policy
  was RemoteSigned only in the test processes and the parent still
  reported Restricted. This test was independent of the console.
  No change to the earlier build, launchers, network or firewall.

| Input or output | SHA-256 |
|---|---|
| OwnedAvailabilityRoute.cs | `49a7345148648699bcf73c82cf81a5047e5e62953872b66d48e09d91fe44100c` |
| Test-OwnedAvailabilityRoute.ps1 | `0d94c13355be231208ff89474040279ef809e41761db11435f7d8295e17c7785` |
| Existing stage manifest | `420344c95a7fb3e1d51c3c5b70a492fa3bb423aa2d4cf008361e825135f2b72d` |
| Private run wrapper | `c9956f1e2b9e556e69f7cd4125a9e44d15ae1c389114a71f629cc4cb08bfc69f` |
| OwnedAvailabilityRoute.exe (this build) | `8ff23744bff0db6b690586672b1cf021426b24b40f3d1c8c8d8835c41e11e504` |

The Windows wrapper ran the following in fresh
`powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File`
processes with the pinned Framework64 compiler and six reference DLLs.
The setup supplied a new output location and absent input and log
paths for the refusal probes.

```powershell
.\Test-OwnedAvailabilityRoute.ps1 -SelfTest
.\Test-HostBusDenial.ps1 -SelfTest
.\Test-OwnedAvailabilityRoute.ps1 -Compiler $Compiler -ReferenceDirectory $References -OutputDirectory $NewOutput
& "$NewOutput\bin\ProbeLauncher.exe" --seconds 45 --mode original-sdk-product-store-fixture --input $absent --log $noLog --offline-host-bus-denial probe
& "$NewOutput\bin\ProjectConstructorProbe.exe" --mode original-sdk-product-store-fixture --input $absent --log $noLog --offline-host-bus-denial probe
```

macOS 27.2.1 arm64, PowerShell 7.6.7, Rust 1.99.1. The receipt
policy accepted two exact results and rejected nine changed results
on both platforms. Host denial tests passed, including seven entry
cases. Compiler and guest observation checks passed 75 and 293 cases.
Python passed 12 constructor and 34 repository tests. Workspace tests
passed 58 plus the separately selected archived case. With the pinned
tools, private fixture variables, `PWSH` and `PROOF` set as documented:

```sh
D=experiments/dca-constructor
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-OwnedAvailabilityRoute.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-HostBusDenial.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-CompilerProfile.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestObservation.ps1"
python3 -B -m unittest discover -s "$D"
python3 -B scripts/check_project_scope.py
git diff --check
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
```

Private logs under the Task-010 guest evidence directory

| File | SHA-256 |
|---|---|
| `204-local1.log` | `f6f768141bc1754d2bcb52e0cb4775d0acda6ffba1f54f6006496839fe2ee668` |
| `204-project.log` | `5a72cf1afafc8c04e88851e9e54fdf36014ec9d0469c01aef868d69a47a9b1c1` |
| `204-ready-guest.log` | `34218029d00329c427e7b9f2c66603c772578df05511ba74336f59f2460796ae` |
| `204-route01.log` | `9cb71fb91e66bec69edd16c7a346cbfb4b36b7cdcffba5d034289598382210fe` |

Original DCA, original SDK, actual commands, bus and isolation tests
NOT RUN. The upstream status of [Task-013](Task-013.md) is unchanged.
