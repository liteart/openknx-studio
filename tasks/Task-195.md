# Task-195: Pin the updated Windows compiler and paired OS facades for the reference host

| Field | Value |
|---|---|
| Task ID | Task-195 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/dca-host (C#/.NET) |
| Requirement references | [R-001, R-007, R-011, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Owned Windows build and containment checks, offline receipt comparisons |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-009](Task-009.md), [Task-011](Task-011.md), [Task-012](Task-012.md) are Done.
[Task-010](Task-010.md) needs a new Windows observation. On the selected
development guest the built-in compiler and both GAC files differ from
the November evidence. The private 42-file reference set is unchanged.
Keep [the clean-host contract](../docs/POC-CLEAN-HOST-CONSTRUCTOR.md),
[the selected DCA](../docs/REFERENCE-DCA.md),
[guest observation](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md)
and [process containment](../experiments/dca-constructor/TASK013-PROCESS-CONTAINMENT.md)
in force. Follow [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Verify and record the exact Windows compiler, OS assembly
  identities, lengths, hashes and signature observations. Admit only a
  complete reviewed profile at build and runtime. Preserve the prior
  build and historical receipts. Keep the staged netstandard input
  independent of the GAC copy. Never substitute a manufacturer DLL.
- [x] AC-002. Distinguish the exact new and historical 45-event profiles
  in the offline observation check. Bind the selected profile to the
  observed Windows environment. Reject mixed pairs and changed inputs.
- [x] AC-003. Build the owned C#5 x64 host with the six pinned reference
  assemblies on the selected guest. Verify source and output hashes.
  Run the owned child-containment cases on that Windows image.

## Checks and limits

Retain an observation of the old guard refusing the new inputs. Run
the scoped policy tests, offline comparator and standard repository
checks. Record each Windows command and result separately. No vendor
execution, firewall change, bus access or phase decision is part of
this increment. Original runtime evidence remains in Tasks 010 and 013.

## Completion record

### Technical acceptance · 2026-12-29

Source `81fdd4da412eacfccf5d773d88a5381d88be6dba`. The Windows development guest reported build
26300.10251, Professional, .NET Framework Release 534296. See
[the new profile](../docs/POC-CLEAN-HOST-CONSTRUCTOR.md#windows-26300-reference-build)
for exact compiler and OS library lengths, versions, identities,
signatures and SHA-256 pins. The inventory used `Get-FileHash -Algorithm SHA256`,
`Get-AuthenticodeSignature` and file version metadata. An attempt to
read an assembly manifest from the native compiler failed. Only the
two managed files were inspected with `AssemblyName.GetAssemblyName`.
The compiler check on the original build script exited 1 with
`CONSTRUCTOR_BUILD_COMPILER_PIN` and created no build directory.

The new paired-observation regression initially failed because the
old checker accepted historical events under a different guest
profile. The fixed version selects one 45-event digest using both
observations. Predicting the updated digest separately from each
historical reference yielded the same result. No predicted event
was filed as a Windows runtime observation.

The stage was assembled from the candidate changes on
`090a680f81b814fee974ae5d09c645682ccb68bc`. The local audit compared
all 24 source files byte-for-byte against the accepted tree, along with
six references and ten source entries in the Windows build report.
Stage manifest SHA-256
`420344c95a7fb3e1d51c3c5b70a492fa3bb423aa2d4cf008361e825135f2b72d`.
The Windows report matched
`18d7a53ddd3cfd5c6c84795ead9151839a2d5d16d8e246505ee2d39aac168643`
after retrieval. All 18 output hashes were checked again on Windows.

On Windows x64, use separate fresh directories for build, containment
and the source guard output. The source tree includes the sibling
`dca-integration` directory. Set `$src` to the staged `dca-constructor`
directory, `$compiler` to the checked Framework64 compiler and
`$refs` to the six pinned references. Each invocation below used
`powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File`
in a fresh process. The parent policy remained Restricted.

```powershell
& "$src\Build-ConstructorProbe.ps1" -Compiler $compiler -ReferenceDirectory $refs -OutputDirectory $build
& "$src\Test-ProcessContainment.ps1" -Compiler $compiler -ReferenceDirectory $refs -OutputDirectory $containment
& "$src\Test-CompilerProfile.ps1"
& "$src\Test-GuestObservation.ps1"
& "$src\Test-ConstructorProbe.ps1" -BuildDirectory $build -OutputDirectory $policy -ExpectedSession Session0 -ExistsFixtureOnly
```

PASS. The net48, C# 5, x64 build completed. The owned native tests
confirmed descendant denial, timeout cleanup, refusal of repeated
setup and host exit on launcher failure. The Windows policy tests
reported 75 and 220 checks. The owned source and selector run
reported 28 individual passes including the Session 0 refusal.
No interactive SDK assignability result follows.

On macOS 27.2.1 arm64 with PowerShell 7.6.7, Python 3.14.6 and
Rust 1.99.1, the following checks passed.

| Command | Result |
|---|---|
| `pwsh -NoLogo -NoProfile -NonInteractive -File` with `Test-CompilerProfile.ps1`, `Test-GuestObservation.ps1` and `Test-HostBusDenial.ps1 -SelfTest` in `experiments/dca-constructor` | 75 profile and 222 guest policy checks, denial and receipt guards |
| `TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01" python3 -IB -m unittest discover -s experiments/dca-constructor -p 'test_*.py' -v` | 9 including the historical references |
| `ruff check` and `ruff format --check --line-length 100` on the two changed Python files | PASS |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `python3 -B experiments/task166-download-review/test_checker_candidate.py` | 5 |

Private logs under `private/evidence/task010-guest-20261229/`

| File | SHA-256 |
|---|---|
| `guest-signature-native.log` | `e6f8ed408ad428ee265494886488fe68d18a96d2b2847b17605f8ec9e9683b34` |
| `prior-refusal.log` | `ad4bfa2eaf8f0bf25ba5e45abd087c2a4a0109001c8dc15f85dbafc0a87f2e54` |
| `195-audit-red.log` | `040da0eb61f59073157ab81d797e7a4a691899e8239453384d8fc4e0ef644981` |
| `195-prediction.log` | `0ec5286a6833f0ead50d261e8e49e69f62a7e2e5fba6ce382df2aa7e25ade397` |
| `195-ps.log` | `8cc3ea7f3243479491b9d19cd75bdba1ca008bcae7ea026ccd368fa63e4a1ded` |
| `195-audit-final.log` | `495867740d4f817bf5c65f11278f4fac81f7000a88066943883e63d16e60d1ff` |
| `195-root.log` | `b35e0b4fc0d904381449eae68648a4bffc98dd937ff2e4558a9a36eac9702e51` |
| `195-archived.log` | `fcd075f01cf12d659f635585d51d3b58900c476d9647d9978e843ec4a581adc7` |
| `owned01-files.log` | `be968f4bfe3890979ab6b64441739f99f0a6e4b6666f190c48bdf6b369949da7` |
| `owned01-build.log` | `e42e49750127fe3994f358f863a7dafa4e3363edec853e1177e53a5ffdc5830c` |
| `owned01-containment.log` | `7e184ec962a462749ca7f115bd68a21028338b4a20a1423df35becc2676ab48b` |
| `owned01-policies.log` | `7ea59efb8774ebec50b2addd95c1094974026c26df1182cb8fe34ad374340d5f` |
| `owned01-source-guards.log` | `4d486865c0f914d055c43df0e8db795cff4e3d502fb4b1a1ccb4c816532cd32b` |
| `195-audit-build.log` | `bc63254f722be10f2912cebd0192d4c2f50e71d1a97d46dc73357ce87a03c23d` |

Independent static review reported no material finding. The updated
Windows build and containment evidence concern owned code only.
Original UI, late dependency denial, bus isolation, device traffic
and hardware tests are NOT RUN in this task.
