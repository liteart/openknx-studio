# Task-207: Trace startup references to the original main dialog content

| Field | Value |
|---|---|
| Task ID | Task-207 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / DCA compatibility research |
| Requirement references | [R-004, R-011, R-022, R-024, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-005](Task-005.md), [Task-006](Task-006.md), [Task-008](Task-008.md), [Task-012](Task-012.md), [Task-140](Task-140.md), [Task-142](Task-142.md), [Task-144](Task-144.md), [Task-201](Task-201.md), [Task-205](Task-205.md), [Task-206](Task-206.md) are Done.
The archived original UI entry refers to the main dialog constructor.
[The selection map](../docs/DCA-GROUP-AVAILABILITY.md#from-the-main-dialog-to-the-group-tree)
identifies a toolbar handler but leaves startup selection open. Before any
navigation, [Task-013](Task-013.md) needs to distinguish which content
assignments the main dialog can make directly during construction and
which ones appear in other handlers. Follow [AGENTS.md](../AGENTS.md),
[the DCA contract](../docs/DCA-CONTRACT.md),
[ADR-005](../docs/ADR-005-owner-authorized-private-dependencies.md)
and the [restricted metadata procedure](../docs/DCA-MEMBER-MAP.md).

## Acceptance criteria

- [x] AC-001. Inspect the fixed main dialog declaration and constructor
  on the pinned original in the restricted child. Inventory bounded
  direct references to its commissioning getter, content setter and
  content field. Identify relevant calls or delegate references in the
  constructor and distinguish other callers of the selected accessors.
- [x] AC-002. Compare these observations with the archived UI entry
  and prior toolbar evidence. Identify alternate content references
  where supported. Record gaps in coverage, including indirect effects,
  event delivery, branch reachability and actual active content. Give
  no execution, navigation or isolation credit.
- [x] AC-003. Require a fixed report identity and two deterministic
  private observations, both restriction probes and bounded input and
  output. Test missing or ambiguous targets, malformed or changed
  reports and cross-profile substitution. Preserve prior profiles
  and both original bus guards.

## Required checks

Run owned worker and Python wrapper tests, the guarded reads and
wrong-image rejection, denial tests and repository checks. Keep raw
reports private. Do not load or execute manufacturer code, resolve
literal strings for this inquiry, drive the UI or access hardware.
An absent direct reference cannot establish the absence of a handler.

## Completion record

PASS for the static inquiry on 2026-12-29 UTC. Editor
`a5e05af89f6537f7e6aff0f8841f84d6447cbdd3`, macOS 27.2.1 (26B131)
arm64, PowerShell 7.6.7, .NET 10.0.13, Python 3.14.6, Ruff
0.15.0 and Rust 1.99.1. See [the startup observations](../docs/DCA-GROUP-AVAILABILITY.md#startup-and-direct-content-references)
for the pinned input, procedure, limits and exact sites.

- AC-001 PASS. The old CLI rejected the requested profile. The
  initial five owned tests failed, as did the subsequent extension
  against a worker without the startup list. The restricted inventory
  found 41 bodies in 41 declarations, 38 selected sites and 22
  startup entries. The constructor references the loaded handler
  without directly selecting the content. Five setter calls were
  present. Only the setter itself wrote the selected field directly.
- AC-002 PASS. The archived entry and toolbar references agree.
  The loaded handler references the project loader. The worker
  completion method contains the same getter and setter pair as the
  toolbar. All 13 sites shared with [Task-206](Task-206.md) agree.
  The two historical inspection logs have SHA-256
  `6a26bb02c8e98449b0f819265ab7a842e781d21c6e7041267d3f0b6704da8dcc`
  and `dc3165b5d9f1d0875b73bc769086bf8cd175635d8b2c630340e73f46f657d097`.
  Their inspection end markers follow the visible markers by
  17.974 and 19.906 ms respectively. The actual branches, event
  delivery, content after loading and callback remain unknown.
- AC-003 PASS. Initial measurements refused to publish an
  unqualified report. Independent review found that any adjacent
  constructor could qualify for selection. The revised limitation
  describes that adjacency without inferring a delegate. Both
  earlier reports predicted the revised digest by changing only
  that sentence. Four fresh restricted reads across the test
  worktree and main produced the same 12,540 bytes with SHA-256
  `508ec525102c124b228805e569270aad5656855267bbdc4ffdc95f4d11ba1b97`.
  Both child denials were required. A 452,608-byte zero fixture
  returned `DCAPROBE_METADATA_FAILED` without a report. The three
  earlier profiles reproduced the exact prior digests. The check
  refused six profile substitutions and 1,102 independent changes
  to the accepted report. Both original host entry guards remain
  in place. The integrated wrapper has no measurement override.

Use the linked restricted command from a fresh stage for each read.
The retained final reports are `mainexact1.json` and `mainexact2.json`.
Use `group-availability`, `group-query` and `view-selection` in separate
stages for `mainmenu.json`, `mainquery.json` and `mainselection.json`.
The earlier `exact1.json` contains the pre-review wording.
`rexact1.json` is the first revised worktree report.
Keep the stages, archived inputs and raw reports private.
The retained `compare_revised.py` and `historical_render.py` have
SHA-256 `e6491036bd34ab751544681382561d412637016eac0b79e76c64186f64b5590a`
and `d8f87699686e795a97421bc25813667974d5a388786c0ff1be0da121da2b4a6f`.
Use the same pinned tools, private fixtures and `PROOF` as in Task-206.

```sh
export D201="$PWD/private/evidence/task207-dialog-startup-20261229"
export DCA201="$PWD/experiments/dca-integration" META201="$PWD/experiments/dca-metadata"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-GroupAvailabilityMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$DCA201/Test-SdkAddressMetadata.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-HostBusDenial.ps1 -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-OwnedAvailabilityRoute.ps1 -SelfTest
python3 -IB -m unittest discover -s "$META201" -v
ruff check "$META201/run_probe.py" "$META201/test_group_availability.py" "$META201/test_sdk_address.py" "$META201/test_view_selection.py" "$META201/test_dialog_startup.py"
ruff format --check "$META201/test_group_availability.py" "$META201/test_sdk_address.py" "$META201/test_view_selection.py" "$META201/test_dialog_startup.py"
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
cmp "$D201/mainexact1.json" "$D201/mainexact2.json"
cmp "$D201/mainexact1.json" "$D201/rexact1.json"
OBSERVED_PREFIX=main python3 -IB "$D201/compare_revised.py"
python3 -IB "$D201/historical_render.py"
python3 -IB "$PWD/private/evidence/task206-view-map-20261229/check_archive.py"
```

PASS for 31 group, 28 query, seven view selection, 39 startup,
four mixed profile, 23 SDK address, 59 wrapper, nine reference,
31 member and 638 entry cases. Each of the four mixed selections
also failed in its own worker process before input access. Both
owned denial and route checks, 58 workspace tests, one separately
selected transcript, 34 project script tests, formatting, lint
and scope passed. Original execution, Windows interaction,
navigation, hardware and independent isolation were **NOT RUN** by
this experiment. [Task-013](Task-013.md) remains Blocked.

Private logs under the Task-207 evidence directory

| File | SHA-256 |
|---|---|
| `cli-red.log` | `08d33596f4cbd81204f7f83dbe52a88df29833fa577682953b9e5b25ab6e36d4` |
| `unit-red.log` | `5b80348727b8a76a4b67f4c6dcbcfae0919df08b6281a75c75af045d7ac92a78` |
| `startup-red.log` | `090a63c0bc856c99851551072564007244492c4015f57e56426c6e5f21c3be19` |
| `archive.log` | `02892892f2a6b86d6aef98032f17fe0cda7c59e037b2aacb4af0b19c51b754ca` |
| `historical.log` | `c5e0ea68d0e15e937853e8941ac868b6152f95ac92a82306be55cecf9e58f289` |
| `measure1.log` | `e412816a7e2a15e06dbef8e0211e9d1dc2eb26daec9638dcec81b0d14a73b3f8` |
| `measure2.log` | `b831e5cd44a090cd78ebc9ae374d070eda1998490a2f86888ca32b1ed1e933c6` |
| `inspect-v2.log` | `702c0eb5971c9d59c5cd6032d5b70cb14fb4eee8e35d5817cdb2d9a164c9ec74` |
| `localfinal.log` | `4ff9a30ab73de0285a0249677559586ed79762dbb59ae419a3a32c30c4da86da` |
| `worker-added.log` | `ef6970fc8ea840d77abbd66ae07f7862e59770ed57c1e356285865cf633d0ac3` |
| `crosscheck.log` | `519641809cab22d3a84d16afe00adc3bb0235d0b0fa2fdcb3e5a2201cdc1b847` |
| `predicted.log` | `458214e0978b94ec96ac5db7e8130099fc7ce0274d87ca8f8717efcf3b3b1127` |
| `revised.log` | `726ffbe4a2f6ecb984ef9c30ec0c2ebaa4d436eab5eb2ada17216b7823d6e3a1` |
| `rexact1.log` | `18cdce6eaef1eb3c47c657ca4a25edd04935526244e82cadcfd6eecdeac22d04` |
| `rexact2.log` | `18cdce6eaef1eb3c47c657ca4a25edd04935526244e82cadcfd6eecdeac22d04` |
| `revised-compare.log` | `9b2b52ec0c5b16daf1e8f13d8c5c0e48b2d269900eca48f5215db2e83263579c` |
| `mainlocal.log` | `9f7818d63fb6403ef84858ac9028b24a03ef7bf9ec3e63a2c36a5257a92a99be` |
| `mainexact1.log` | `18cdce6eaef1eb3c47c657ca4a25edd04935526244e82cadcfd6eecdeac22d04` |
| `mainexact2.log` | `18cdce6eaef1eb3c47c657ca4a25edd04935526244e82cadcfd6eecdeac22d04` |
| `mainmenu.log` | `d8469010228f5d9d0525479fbdd426dd23ededcfe5beba06316ab695ec9ba15f` |
| `mainquery.log` | `2eb1342aa834614a35e869de45b98b93c3584bd7e17e5050b038e9a4cef5bb2e` |
| `mainselection.log` | `f87c6ded54f7088494e5641d4798294b7e2b034b4272826cea293e8a857ca983` |
| `maininvalid.log` | `4e87f4112993437244025260413598e357cf9dca318912b4b78336c90a56435d` |
| `maincross.log` | `a26fd04e710c94907c15e769b823f490dc8d994a036009ec4f16594931eac6ad` |
| `project.log` | `a43283ae985149faf01de6739c70d83224e04ba5c8574acfced283a5c0b9a9a2` |
