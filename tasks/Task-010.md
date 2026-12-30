# Task-010: Initialize and display the unchanged original MDT DCA

## Subject

Initialize and display the unchanged original MDT DCA

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-010 |
| Status | Done |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knx-editor / poc/dca-host (C#/.NET) |
| Owner | Primary coordinator and DCA compatibility agent |
| Requirement references | [R-001](../docs/REQUIREMENTS.md), [R-007](../docs/REQUIREMENTS.md), [R-011](../docs/REQUIREMENTS.md), [R-023](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Demonstrate that the actual original DCA UI can run inside the minimum independent host.

The current SDK context/device probe boundaries are recorded in
[DCA-SDK-PROJECT-WRAPPER.md](../docs/DCA-SDK-PROJECT-WRAPPER.md).

## Detailed Requirements

- DR-001: Load the exact hash-qualified assembly through the approved dependency route.
- DR-002: Invoke the real discovered DCA entry point; do not substitute a recreated UI or screenshot.
- DR-003: Record lifecycle callbacks and complete startup errors.
- DR-004: Run on Windows with no installed/running ETS and no active network access to an ETS service.
- DR-005: Leave all bus operations denied.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [x] AC-001: The original vendor window/control renders and remains responsive to a benign UI action.
- [x] AC-002: A recording/log identifies the original package hash and clean-machine environment.
- [x] AC-003: Assembly loading alone is not reported as UI success.

## Dependencies to Other Tasks

- [Task-009](Task-009.md): Implement only the required offline SDK compatibility surface. Required predecessor behavior/evidence must be accepted.
- [Task-011](Task-011.md): Supply the coherent device/product context required by the real GetDcaUi path before the visible UI test. Initialization-only work remains covered by accepted Task009. See [ADR-011](../docs/ADR-011-dca-context-before-ui.md) for the corrected order.
- [Task-195](Task-195.md) pins the updated Windows build tools and paired operating system files. Its result is required for a fresh observation on this image.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Windows manual/integration: start, interact with a non-writing control, close.
- TEST-002: Clean-machine audit: verify absence of ETS executables/services/dependencies.
- TEST-003: Negative: unsupported/missing runtime dependency yields a named failure, not a replacement UI.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knx-editor / poc/dca-host (C#/.NET)**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Includes Windows/vendor execution where stated. No live device write is authorized unless the Required Tests and a separate human lab grant explicitly allow it.

## Out of Scope

No configuration persistence, DALI commissioning, firmware update, or general DCA compatibility claim.

## Risks and Blockers

The [closed Windows observations](#closed-windows-observations--2026-12-30)
qualify the unchanged UI and a named startup failure for one offline
application context on the selected guest. The owner and bounded
inventories identify an environment without an ETS installation or
running ETS service. The standalone SDK files are inventoried separately.
This record does not qualify another host, a physical device, direct
driver mediation or an ETS selector. The failed partial-import cleanup
is retained. Task-013 and the PoC decision remain separate.

## Completion Record

### Interactive inventory with one measured historical artifact · 2026-12-29

Revision `5eb216ce9043fe27d89e70258ede76403236269b` implements
[paired v2 observations](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#historical-cleanup-artifact).
The original collector found a positive installation root on the restarted
development guest. A read-only inspection identified one 282-byte cleanup
script for an earlier firewall experiment. Its SHA-256 was
`5afb2a11ede0bbded19fa1687888af193eec5d853c2260e1ac38a04f2b1fe37a`.
We reviewed its text and syntax tree and left it untouched. The administrative
query found zero matching tasks in 251 and zero corresponding active rules.
No directory name alone accounts for an indicator.

The non-elevated Windows PowerShell 5.1 session on build 26300.10251,
Framework release 534296, completed the second inventory from 19:42:23
to 19:42:27 UTC. It recorded 125 registry checks, 70 root checks,
142 processes and 739 service or driver entries. Both raw counts still
include the one measured file. The file had one data stream and the
cleanup task was absent from the 187 tasks visible to this account.
The single non-loopback interface was **up**. This record is ineligible
as an isolated run. It cannot be paired with a later test.

An additional administrative survey at 19:44 UTC covered 27,651 entries
under the two Program Files directories, both Windows assembly roots and
ProgramData. It found no matching ETS, KNX, EIBA or Falcon component
names. Six links were skipped and no traversed directory returned an
access error. The optional per-user Programs directory was not observed.
The name and available path checks on 144 processes, 271 services,
398 drivers, 251 tasks and 112 devices also found zero matches. Windows
omitted 18 process paths. Renamed software, unexamined locations, loaded
modules and inaccessible objects remain outside this survey.

Staging verified 42 standalone DLLs, the product archive and the DCA
package against the private manifest (SHA-256
`acb27092ff23deaed14a7d8fb2c2328ea0c410008f9f77c1f6c69a8172543cfd`).
The two GAC libraries are checked separately under [Task-195](Task-195.md).
The build and input checks have no authority to start the DCA.

The new positive pair originally failed with `selection`. All 12 Python
tests including the historical evidence now pass. PowerShell 7.6.7 on
macOS arm64 passed 293 owned checks. PowerShell 5.1 on Windows passed
291, excluding the two non-Windows checks. The root Rust suite passed
58 tests, plus the separately selected archived consistency check. The
two script suites passed 34 and 5 tests. Formatting, Clippy, Ruff, scope
and whitespace checks passed. Windows used process-local RemoteSigned.

```sh
D=experiments/dca-constructor
pwsh -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestObservation.ps1"
export TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01"
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
ruff check "$D"/{audit_guest_run,test_guest_run}.py
ruff format --line-length 100 --check "$D"/{audit_guest_run,test_guest_run}.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B experiments/task166-download-review/test_checker_candidate.py
python3 -B scripts/check_project_scope.py
git diff --check
```

On the private Windows stage, the two `readiness02` observer scripts
matched the source revision. The private wrappers have SHA-256
`921ba1a125a91c2dbd8117187dda268489123a39e64568ec840054b04a837256`
and `3fed90b8a97060b518ed273dbe2cd9c6eb8e59a504b6b3ccf639565c9eb1ec8f`
for `Check.ps1` and `Inventory.ps1`, respectively.

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$root\readiness02\Test-GuestObservation.ps1"
powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File "$root\readiness02\Check.ps1"
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$root\inspection01\Inventory.ps1"
```

Private logs under `private/evidence/task010-guest-20261229/`

| File | SHA-256 |
|---|---|
| `010-interactive-before.log` | `469e86515c0177718c2131f974d796d2b25059d3e8f4c38e60998a373932610d` |
| `010-old-ast.log` | `0f6bbfe4c92fd563e915f2aaa6ed2dcc566e67b9ee79e996255a43faf6a91108` |
| `010-old-isolation.log` | `febd904e9a29d137ee027b92d4fb19314a2f80393e1945af4c29e0aec4b66ee2` |
| `010-old-text.log` | `54bced552a3735527fde875b363335961722f1e4fedf8b29fd6a8a897eedb836` |
| `010-historical-task-and-rules.log` | `bc44a133058f59b5e880b74a5a95191ab5a96745670aea94373ae8e4719b64f8` |
| `010-disposition-red.log` | `3c96613334a0e4ff0b52b89b00e64e62f2e06704b0988908c860d66c891f922d` |
| `010-disposition-mac.log` | `0fde979c6cdf174806d4d5dbd365dc72dd9a888ba05eed47f64ed157cd3b89ca` |
| `010-disposition-win.log` | `bb968cb678d7f3385271cb4506718bf07a57c7e34d0a14d1c15598ebf743affa` |
| `010-disposition-green.log` | `8289aeb939f38f155b7e27c0a822d632593284de86c74a8a1132717deac183e0` |
| `010-disposition-root.log` | `7b1367e3a1da6d72796f514592e4807b488c854e23dd3530dfd0c146a93cf36f` |
| `010-disposition-archived.log` | `b16f64daea5fea8b69a59495f4612aab189f2a06f4639f819aa50d575af9ba53` |
| `010-interactive-v2.log` | `04870ebd1842db9cc3c605ec77623b4b931eb594b2a7102702eb4af18d529225` |
| `010-interactive-v2-access.log` | `dc81bdf79c3445cf257588b16d219e16aea2c69ad58127e5f2359a6f9680c915` |
| `010-installed-extended.log` | `5a99b80698e026fc4a6f0abd3c895a853608479845ce0fe7c6743e06023d2482` |
| `010-reference-match.log` | `c3d2eaa4ac605b9d6e9ba77f9eee89200b6c87f2ae53d6c7dec3f90a59d5fe2c` |

The original runtime, independent traffic window, guest network changes
and hardware were NOT RUN in this increment. AC-002 remains open.

### Guest observation and offline comparison · 2026-12-29

Revision `2cd233974681e4c91901e0bd7e1cc9ea552d64de` adds a
[bounded Windows observation and paired log comparison](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md).
The operator identified the development VM and authorized necessary
network restrictions. Windows App returned 0x204 for the configured
development entry. A read-only connection to the previously recorded
development guest timed out. These results establish neither current
VM identity nor network isolation. No guest, firewall, hypervisor or
redirection settings were changed. Windows inventory, the new WPF run
and the actual CvNext denial remain NOT RUN.

On macOS 27.2.1 arm64 with PowerShell 7.6.7, Python 3.14.6 and Rust
1.99.1, the owned collector suite passed 222 checks. Seven Python tests
passed without private evidence. The eighth passed with both pinned
historical log pairs. Only the original edit matched the interaction.
Neither earlier launcher supplied the later job containment evidence.
The 15 and 17 source files respectively still matched the revisions
listed below. The denial profile uses the first named conversion error
and the sticky SDK wrapper fault. Its sequence is a test expectation.
Review reproduced twelve false acceptances with incomplete or
contradictory terminal audits. The corrected comparator checks each
complete ordered set, including fault flags, lifetime and counts.

```sh
pwsh -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-GuestObservation.ps1
pwsh -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-HostBusDenial.ps1 -SelfTest
python3 -IB -m unittest discover -s experiments/dca-constructor -p 'test_*.py' -v
export TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01"
python3 -IB -m unittest discover -s experiments/dca-constructor -p 'test_*.py' -v
python3 -B private/evidence/open-tasks-20261229/verify_ui_sources.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --workspace --locked --offline archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B scripts/check_project_scope.py
git diff --check
```

All commands passed. The root suite passed 58 tests. Its one ignored
archived consistency check passed separately. The combined private
log `open-tasks-20261229/010-guest-verified.log` has SHA-256
`b42840348925b432b3e5de4ebeaf73044d9ba6e7290bb3c689e17f1a34835d21`.
AC-002 and the Windows parts of TEST-002 and TEST-003 remain open.

### Remaining work — 2026-12-29

Task-009 and Task-011 are accepted. AC-001 and AC-003 are supported for
the original reference control. AC-002 and DR-004 still lack a qualified
Windows environment. The earlier automatic approval review rejected the
original runtime start while its isolation was unverified. No new vendor,
Windows, firewall or device operation was attempted.

**TEST-001 — PASS for the automated interaction.** The [Task-012](Task-012.md)
run `dca012e12701` records genuine UI creation and rendering, an in-memory
fixture edit through the original WPF text box, Enter and Tab, validated
cell and row commits, matching SDK readback without a direct setter, a normal
window close and exit zero. No device write was selected. This meets the
integration alternative for a benign UI action. The owner's separate report
of responsive dialogs remains historical. Assembly load and automated
restore alone do not establish responsiveness.

The SHA-256 pins for the log and source audit match Task-012. For each
audited source path, the SHA-256 of `git show <commit>:experiments/<path>`
matches the corresponding private audit entry for these two runs.

| Windows run | Matching later editor revision | Files |
|---|---|---|
| `dca012e12701` | `2f56e6a99af404b4b379d9e04db5593e81d0c1e0` | 15/15 |
| `dca012a13301` | `61a5314c588f496c42d1c6ac33d36f46edbf932f` | 17/17 |

The separate intermediate capture `dca012c12801` has a different audited
source set. Neither `433ae95` nor `26bdef1` matches every file in that
capture. It is excluded from this commit attribution and acceptance proof.

**TEST-002 — INCONCLUSIVE.** The November inventory (SHA-256
`1d9fa1934594554b12fa747568844f10803f0eb39e118d1b5ccf78a2dbf32dca`)
checks selected roots, services and registry entries. The later
[process tests](../experiments/dca-constructor/TASK013-PROCESS-CONTAINMENT.md)
prove a bounded job limit for the owned host. They cannot establish that
the original session lacked ETS or access to its services.

**TEST-003 — partial.** Two profile admission negatives and the local
policy tests pass. The [late CvNext denial](../experiments/dca-constructor/TASK010-RUNTIME-DEPENDENCY-NEGATIVE.md)
has not run on the original Windows import path. The latest build report
hash matches and records no vendor execution.

Next, establish a clean Windows guest with no ETS service access and
verify the isolation controls described in [Task-013](Task-013.md).
Bind the package and dependency pins, installation and service inventory,
network observations and UI lifecycle to that session. Collect a separate
named dependency denial before any UI creation. No live bus test is needed.

Checks passed on macOS arm64 at `efa414fd664868acab5f8bd473cffc695e5dda98`
with PowerShell 7.6.7 and Rust 1.99.1. Two owned policy tests and 56 root
workspace tests passed. Private logs are in `private/evidence/open-tasks-20261229/`
under `010.log` and `010-confirmed.log`.

```sh
python3 -B private/evidence/open-tasks-20261229/verify_ui_sources.py
python3 -B -m unittest discover -s experiments/dca-constructor -p test_runtime_dependency_negative.py -v
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
```

### Earlier evidence

### Windows negative build attempt — 2026-11-13

The prepared run `010deb202611` reached dev host `DESKTOP-3UKTEIP` but
stopped at `INPUT_COUNT` before the Windows build or original runtime: the
previously staged 42-file input directory contained only three files. The
private build-result record has SHA-256
`7691ddb550577414d24780eef91b5705a8d198f54e24a1eb77433971f3b603ab`.
No firewall modification, vendor execution, UI or KNX operation occurred.
The original runtime test remains NOT RUN; restoring hash-qualified inputs
and verifying isolation remain prerequisites, not evidence of a passed test.

The exact 42 pinned files, product archive and build references were then
restaged in a fresh private directory. The owned Windows net48/C#5 build
passed, with input checks before and after compilation. The private build
result SHA-256 is
`086081f77129cc402a44ec233385cdaa388b5c4400b44a8d1dc96d781cd6c66b`.
The first staging verification was refused by Windows script policy; the
successful verification and build used process-scoped execution policy. No
vendor runtime, UI or hardware operation was run. Runtime isolation and the
late dependency negative remain unverified.

The owned Windows host was rebuilt from committed editor revision
`8120070cbc4305aa30a84a852935d28a8269eae7`, including the tested process
limit. The fresh build checked the 42 input pins and build references before
and after compilation and completed without starting vendor code. Its private
`build-report.json` SHA-256 is
`c76c350f3cb6edc40ff13fab9719e2a0b53441146e3dc87e853e1f56bb270a05`.
The original DCA with this new build and the late dependency negative remain
NOT RUN; the earlier automatic review rejection still applies.

### Late dependency negative preparation — 2026-11-08

Reviewed source `842551aee724a31a880d56cd783047ae54726ac7`, integrated as
`0b2b358`, adds a finite diagnostic option that rejects the exact pinned
CvNext dependency in the explicit product-import loader and fails before UI
startup if the expected loader is not reached. Two owned policy/wiring tests,
full C#5 host/launcher/fixture compilation against pinned .NET 4.8 references,
PowerShell parsing and diff checks passed; an independent reviewer repeated
them. Commands and limits are in
`experiments/dca-constructor/TASK010-RUNTIME-DEPENDENCY-NEGATIVE.md`.
This is not a CLR callback test: the original Windows/vendor path and observed
absence of UI remain NOT RUN. TEST-003 and task acceptance remain open.

| Field | Historical checkpoint before the December observations |
|---|---|
| Implementation / report status | Blocked on clean Windows isolation and the late dependency test |
| Source commit(s) | Source89 baseline `09cd05bf19636bb872f0c11ae24798a32d3f7c68`; latest Task012 restore host based on `26bdef14b3518746f51caf3efdc416dae6156a14` with audited uncommitted source (`source-audit.json` SHA-256 `a2bf71cfde34741b44d63540ceab6614a532c37d6b0f78d3bdb48e4f503c0d61`) |
| Tests executed | Source89 original UI/clean close PASS; owned Windows suite 423 cases PASS; two missing-profile negatives PASS; `dca012a13301` original UI restore/display/close and child exit 0 PASS for synthetic fixture; limited ETS inventory found no selected install roots, registry entries, named services or processes; comprehensive clean-host audit and network isolation NOT ESTABLISHED |
| Evidence location | `private/evidence/task010-sdk-wrapper/iteration01/run-56aa362ec007`; `run-60e2151ed943`; `missing-original89-a15c9e8376d2`; latest `run-dca012a13301` (private Windows log SHA-256 `f00fb9605f0ebef5ec04626a5dd47c73f3f176b5319714d17ea316eef572ac03`); inventory `private/evidence/task010-readiness/windows-clean-readiness02-stdout.txt` |
| Acceptance criteria met | AC-001 and AC-003 for the bounded UI observation. AC-002 remains open. |
| Technical outcome | Original DCA rendered and closed cleanly in `dca012a13301`; it displayed a synthetic restored value. Task011 qualified the bounded offline application context; physical device identity and runtime/network isolation are not established. |
| Gate outcome, when applicable | Not evaluated |
| Reviewer | Independent agent review of Source88 and Source89 fixes completed; maintainer acceptance pending |

Update this record only with observed results. Follow the task-scoped branch/commit policy in [AGENTS.md](../AGENTS.md).


## SDK wrapper experiment checkpoint — 2026-10-26

The first generic SDK-root implementation uses the verified original optional
defaults, distinct controlled IdMappingCache reference, and same preexisting
deny-only Kim provider reference. Windows net48/CSharp5/x64 build PASS. Initial
owned smoke exposed an incorrect negative-test exception catch (IOException vs
InvalidDataException); it was corrected and retained as a failed checkpoint.
The new fresh owned smoke PASS after that correction.

Original SDK run `7ce94a6f3182` on the independent dev host created the genuine
SDK Root successfully; IdMapping reference and Kim reference resolution each
completed once. Project enumeration then refused with SDK_COLLECTION_EMPTY: the
separately constructed ObjectModel Project is not yet a collection member. The
run is FAIL2 for the full wrapper route, not a working initialization/UI claim.
All managed cleanup completed;32 private plus2 OS pins remained unchanged
(28,770,936 input bytes), task removed, owned processes0, scratch0. Runtime host
preflight observed Session2 RDP Active and no selected ETS process. Network and
descendant containment remain NOT_CONTAINED.

Private raw evidence: `private/evidence/task010-sdk-wrapper/iteration01/` with
source-audit01/02 and run-b904e7ac1263 (owned failure, original NOT_RUN),
run-7ce94a6f3182 (owned PASS, original wrapper FAIL_EMPTY_COLLECTION). The next
step is the genuine typed collection-attachment operation for this explicit
offline fixture. No fabricated SDKProject, device or collection entry is supplied.
At this checkpoint initialization, UI and hardware were NOT RUN.


### SDK context and root follow-up checkpoints

Source03 attached the exact synthetic ObjectModel project using public
DomCollection.Add060000B5 and verified reference membership/count1. Source04/05
added bounded exception-chain/TargetSite diagnostics before cleanup could replace
the original failure. The exact null failure was the SDK project filter
IsValidBirdyObject06001448 -> Root.IsValidContextProject0600027D dereferencing the
declared-default null execution context. No name field was involved.

Source06 supplied genuine AddinExecutionContext06000015, the actual existing
project, and an explicitly owned nonempty offline fixture scope (not a DCA/device
application identity). Its first actual run identified HawkNET as the required
assembly for the internal IHostContext.StartDownload LoadDeviceOptions signature.
No download was requested or implemented. Static inspection found a public Int32
enum without methods/initializer and a module initializer calling a one-byte ret
helper; no driver activation in that inspected initialization chain.

Source07 therefore admits exactly the privately provisioned HawkNET file only for
the new SDK mode, retaining the accepted Guid profile unchanged at32 inputs.
No Falcon or other declared transitive dependency is admitted. New SDK profile:
33 files/33,857,608 bytes, exact hashes and identity checks before load and after
execution. Proprietary bytes remain private, excluded from GitHub publication.

Actual run946cb03e7d21: build PASS, focused owned smoke PASS0; genuine execution
context/reference filter, SDK Root and UndoManager succeeded. SDK Project
construction then reached the parent deny reference's GetType and failed named.
The original ObjectModel root lookup compares exact Root type; this proves that
the earlier interface parent is insufficient for this step. Full wrapper result
FAIL2, with normal cleanup and unchanged33+2 input pins/processes0/scratch0.

The next Source08 work supplies genuine ObjectModel.Root0600053E and its canonical
Projects collection, a controlled initially empty IDataStore, and an owned adapter
implementing the original IDispatcher contract using actual WPF Dispatcher work.
This host adapter is not an invented SDK implementation class or a replacement
manufacturer UI. Unsupported methods remain explicit failures. It is not a claim
that the original DCA Initialize/UI, full bus mediation or configuration state
round trips have already succeeded.

## SDK wrapper success and iteration policy — 2026-10-26

Source08-10 supplied the genuine ObjectModel Root and real WPF dispatcher adapter,
corrected the exact Common assembly identity, and scoped neutral Autofac resource
fallback to the original Root constructor. The next actual failure identified an
unregistered importer delegate. Source11 registers the same existing deny-only
delegate reference; it does not implement or invoke an importer.

Run `79b142e06c8a` on the independent dev host: Windows build PASS, focused owned
smoke PASS0, original SDK wrapper PASS0. The original ObjectModel Root, canonical
collection, project membership, execution context, SDK Root and exact SDK Project
wrapper all returned successfully. Managed cleanup completed, all33 private plus
2 OS pins remained unchanged, owned processes0 and scratch files0. Evidence:
`private/evidence/task010-sdk-wrapper/iteration01/run-79b142e06c8a/`.
The source is still uncommitted; this is an intermediate result, not task acceptance.
Original DCA Initialize/UI and hardware remain NOT RUN.

The owner explicitly requested faster direct dev-host iteration. Subsequent small
changes use compilation and a focused original Windows observation; comprehensive
internal regressions and independent review are deferred until the DCA flow runs,
before final acceptance. Integrity, cleanup and denial of bus operations remain
active. The next increment supplies the genuine SDK Project to a separate positive
initialization profile while preserving the existing denial baseline.

Source12 direct original run `92c5438abd17`: Windows build PASS; unchanged MDT
constructor0600000E returned, Initialize0600001A began and the positive context
committed two genuine SDK Project replies. No later request, refusal or Initialize
return was recorded before the supervised15-second timeout124. The timeout is
not a passing initialization or proof of its cause. All33+2 pins remained unchanged,
test processes0 and scratch files0 after termination. Evidence is in the sibling
`run-92c5438abd17/` directory. A bounded primary inquiry found an original modal
MessageBox error-reporting path; the next diagnostic must identify the actual
exception before changing service semantics or increasing any timeout.

Source13 run `18ca76bd405f` added bounded, owner-thread first-chance diagnostics
only around Initialize. Actual first exception after the two Project replies:
System.ArgumentNullException, parameter `key`, System.ThrowHelper0600033C.
Private primary metadata `mdt-initialize-03.json` identifies the immediate
DcaContext.Add sequence as Project.Name followed by Dictionary.TryGetValue;
`sdk-project-name-01.json` identifies the genuine ObjectModel-backed getter.
The original modal catch remained unchanged, followed by timeout124. Pins33+2
and cleanup PASS. This supports adding an explicit transient test-project name
through its genuine public setter, not bypassing the dictionary or vendor catch.

Source14 run `a324d7e96b10`: Windows build PASS; the genuine public name setter
reached IObjectContext.get_WriteContext06000266, which the current adapter refused
explicitly. Original initialization was not reached in this run; exit2, pins33+2
and cleanup PASS. The next change must provide a verified genuine write-context
or supported original initialization scope; it must not bypass the setter or
manufacture a successful lock response. Session2 was disconnected at this run's
preflight, so visible UI interaction will need a newly confirmed active session.

Sources15-17 implement an initialize-only controlled in-memory IWriteContext:
Wait uses a real owned synchronization event; SetDirty tracks only the retained
genuine project. No persistent configuration or general write service is claimed.
Run `04b25a97c3de` found eligibility evaluated after callback suspension; Source16
captures it before suspension. Run `4fbd9c372ae0` then returned successfully from
Wait and reached ObjectModel satellite resource lookup. Source17 permits only the
exact en-GB/en neutral fallback during the direct original Name setter, retaining
the shared8-probe bound and explicit NULL_UNKNOWN provenance where applicable.
Run `c7d920af56e3` passed that fallback and two Wait calls, then refused
IObjectContext.get_IdCreator06000259. Each run exited2 with genuine failure logs,
unchanged33+2 pins and processes0/scratch0. Initialization has not advanced beyond
the prior Source13 observation yet. The next increment evaluates the verified
original public UndoManager.OnDisabled(Action) scope for initial fixture setup,
preserving the genuine name validation/setter and dirty-state behavior.

Source18 run `85e0a62bd794` failed its pre-invocation API guard because the
IsEnabled getter had been assumed public. Primary metadata establishes its exact
assembly-internal visibility; Source19 corrects only that lookup/validation.
Run `9a50cd47b6ef` then passed genuine Name setter/readback, real Wait/SetDirty,
and the original OnDisabled scope with restored state. The wrapper and MDT
constructor returned, and Initialize made three genuine Project requests before
requesting UserConfiguration06000032. That unsupported getter was logged and the
unchanged original modal catch led to timeout124. Pins33+2 and cleanup PASS.
Existing primary `mdt-initialize-02.json` shows DcaAppMain getter06000012 checks
the forwarded document for null and calls original CreateDoc06000013 when absent.
The next increment supplies explicitly controlled absent initial user state, so
the unchanged vendor default executes; no arbitrary XML or persistence is claimed.

Source20 run `b8e24d65a0f9`: Windows build PASS. Original MDT Initialize returned
normally after three genuine Project replies and one controlled absent-state
UserConfiguration reply. Context audits reported zero denials and no fault through
POST_DISPOSE and AFTER_ALL_MANAGED_CLEANUP. The final diagnostic log then reached
PROJECT_LOG_LIMIT, so the complete run is FAIL2, not PASS. Input33+2 integrity,
processes0 and scratch0 PASS. The next change reduces repeated healthy diagnostic
lines without removing validation or increasing the log cap. The owner reports
RDP reconnected for the upcoming visible UI test; verify actual session state at
the next preflight. UI entrypoints and hardware remain NOT RUN.

Source21 run `7c91d52e4fa0`: Windows build PASS, complete original Initialize
PASS0, all managed/process-final audits healthy,33+2 pins unchanged, processes0
and scratch0. Only repeated healthy initialize-mode diagnostic lines were reduced;
all phase validation and the log cap remain. Preflight confirmed Session2 Active.
Evidence: `private/evidence/task010-sdk-wrapper/iteration01/run-7c91d52e4fa0/`;
source audit `source-audit21.json` SHA256
`77e90422a7c139cd3fbad28013b71c8d25b1c089e0d08c03175853712af03641`.
This proves finite offline original initialization, not UI or state persistence.

Private exact primary UI report `task010-sdk-route/mdt-ui-01.json`, SHA256
`36e96d7545f3d58b2faccc136ecd9d16c2bc5499b338e2d2bc3cc174c777fbd7`,
shows GetAddInUI06000017 returns null. GetDcaUi0600001E returns null for an empty
device collection and accepts only exactly one genuine SDK Device on the actual
MainDialog/DaliDcaVM path. No UI entrypoint has been invoked. The next investigation
must establish legitimate device/application data and the genuine construction
route; a fabricated Device or replacement settings window cannot satisfy AC-001.

The hash-verified private V40a KNXPROD contains actual SCN-DA641.04 product
`M-0083_H-193-1-O00EF_P-SCN.2DDA641.2E04`, Hardware2Program
`M-0083_H-193-1-O00EF_HP-0155-40-4D9F-O00EF` with MediumTypes MT-0, and application
`M-0083_A-0155-40-4D9F-O00EF` (number341, version64, mask MV-07B0). This is the
selected offline candidate, not a physical bench identity. The DCA manifest's
0155/40 declaration has a different full ID suffix; compatibility is unverified
and the full actual product IDs must be preserved. MinEtsVersion5.0 is a declared
application attribute. Missing secure-named fields do not prove non-Secure
qualification. No bus operation is enabled by this metadata inquiry.

Reproduced bounded static inquiry command:
`python3 -B private/evidence/task010-configuration-inputs/inspect_product.py`.
Archive hash/size, paths, entry count, expanded size, compression ratio and XML
DTD/entity rejection were checked before in-memory parsing; no extraction/SDK
execution. Script SHA256
`804c29388603c10ffd8728e8cd05bb3998ab743b08a92dc56c87b16f529e0938`;
private `product-static.json` SHA256
`ec8de0617faa31323bea7b8a7367d3c8f681c5753b9dae66103180039441228c`.
The first script invocation used an incorrect fixture-root path and failed before
reading the archive; the corrected command above completed successfully.

Source22 adds a separate `original-sdk-device-fixture` mode, preserving the
successful initialization mode. Exact original ID constructors parse and roundtrip
the actual product/Hardware2Program IDs without remapping; a required typed device
plugin delegate is registered as deny-only. No Product/application/parameter model
is fabricated and GetDcaUi is not called.
Run `e6a784bd12c9`: Windows build PASS and original DCA Initialize PASS; subsequent
installation/device setup failed with NullReferenceException at Object.GetType
after the installation begin marker. Whole run FAIL2,33+2 pins unchanged and
processes0/scratch0. The next narrow inquiry checks canonical project collection
initialization and adds named null guards before attachment; no field injection
or fake collection is permitted. RDP Session2 was Active at this preflight.

Source23 identifies the original protected AfterBindAction0600283B, whose bound
typed delegate targets the genuine project's private collection initializer28EA.
Run `31de8ab54c70`: build and original Initialize PASS, but the new precondition
rejected an already initialized Manufacturers collection before invoking that
delegate. Whole run FAIL2,33+2 pins and cleanup PASS. The next correction must
respect the actual original collection lifecycle rather than assume every child
collection is null. No original UI entrypoint has been invoked.

Source24 run `20cd67fa9b83`: build PASS; normal original after-bind setup now runs
before SDK consumers and verifies seven direct canonical collections. Existing
genuine empty constructor-prime collections are accepted, while the original
IsOpen guards on unrelated getters remain untouched. Name setup and MDT Initialize
PASS; original Installation factory returns an exact genuine object. Attachment
then fails with ArgumentNullException (`key`). Cleanup separately requests the
currently unsupported IWriteContext.IamDirty0600037A. Whole run FAIL2,33+2 pins
and processes0/scratch0 PASS. The next increment diagnoses the actual attachment
key without guessing Name and supplies only a verified tracked dirty-state query.

The bounded primary follow-up establishes that DomCollection.Add060000B5 keys
objects by IDomObject.get_Id060001D4, not Name. The verified original public
ProjectDomObject.Bind060029DD(targetCollection, context, optional true) creates
the real ID, binds the context and invokes the normal after-bind action. This is
the selected next correction for both new Installation and Device; a genuine
UniqueIdCreator and exact original consistency checkers must supply required
services. No fabricated ID, raw field write or IsOpen bypass is permitted.

Source25 run `62adf4b9c580`: build PASS; public Bind generated the Installation
ID through the genuine UniqueIdCreator, ran the original binding hook and attached
the exact instance with count1. Device creation then failed on an Autofac en-GB
satellite lookup outside the existing fallback scope. Cleanup answered tracked
IamDirty but refused get_IsLockedForWriting0600037E. The whole process exited
3221225477 (0xC0000005); its cause is unexplained, so managed cleanup is not PASS.
Post-run33+2 input integrity, processes0 and scratch0 PASS. A read-only Application
event-log query for IDs1000/1001/1026 in the exact minute returned no events.
The next increment limits neutral fallback to the actual device factory call and
supplies only the lock query derived from the controlled synchronization state.

Source26 corrects the existing plugin delegate registration to the exact generic
type resolved by Factory MethodSpec2B000019: Func<Device,PluginWrapper>, still
deny-only and without constructing a wrapper/plugin. Run `94ea2c8b5d71`: build,
original Initialize, Installation binding/attachment and the genuine Device
constructor succeed. Device.Bind then requests IObjectContext.get_AllDevices
0600025A, which remains explicitly unsupported. Whole run FAIL2 with normal
process termination this time; the prior crash cause remains unexplained.
Input33+2 integrity and processes0/scratch0 PASS. The next increment supplies only
a bounded typed view derived from actual canonical device collections.

Source27 run `f5b06a79d2c4`: build PASS and the real canonical AllDevices reference
allows binding to advance. The next exact request is get_Installation06000262,
still unsupported. Whole run FAIL2,33+2 pins and processes0/scratch0 PASS. The
next increment supplies the already retained genuine bound Installation with
explicit project/collection ownership checks and batches adjacent verified
reference getters required by this same binding/checker path.

Source28 batches ten exact readonly context mappings to the real default
Installation and its canonical collections. Run `5c34ab8de907` advances past these
requests; Device.Bind next calls inherited ICacheProvider0200002D.HardwareCache
060001B6, explicitly refused as an unverified contract member. Whole run FAIL2,
33+2 pins and processes0/scratch0 PASS. The next bounded inquiry must establish
the actual cache signature/provider and real product-data route. Returning an
invented Hardware, null success, or implementing a product compiler in this host
cannot satisfy that requirement. Original UI remains NOT RUN.


## Visible original UI checkpoint — 2026-11-02

Source75, uncommitted worktree based on `37fcb089b0d851210413af1122d2bf9773fd16a9`,
was built on Windows x64/.NET Framework 4.8 and executed on the dev host without
an installed ETS. The private run records are
`private/evidence/task010-sdk-wrapper/iteration01/run-07c0bbcf827f` and
`private/evidence/task010-sdk-wrapper/iteration01/run-d837f91b763a`; source audit
SHA-256 `7d3e181fbe760bd36b8912351302c04ba3db393798a7a8c585db0782b3b8fc42`.
Both runs logged `DCA_UI_RETURNED genuine-original-view=True` and
`DCA_UI_VISIBLE original-control=True rendered=True`. Simon reported that the
application ran, interacted smoothly, and opened dialogs in the second run. This
is a manual observation, not an automated interaction test or a device qualification.

Both complete processes returned exit 2. On the first run the window closed at
the 600-second deadline; disposal subsequently requested the unsupported
`IProductStore.get_FilePath` and the lifetime audit failed. On the second run,
a DCA device connection attempt raised `Device connection failed` and terminated
the run; this is not evidence of a successful connection or of network isolation.
The collected postchecks report 42 private input pins and two OS pins intact,
zero owned processes, removed scheduled tasks, and three scratch files each.

The visible rendering and the user's manual interaction are positive evidence for
AC-001. Task acceptance remains open: resolve and verify normal cleanup, inspect
the exact environment and package-hash evidence for AC-002, execute the required
missing-dependency negative test, review the source and commit the tested result.
The selected product/application match remains unqualified under Task011; hardware
testing and a complete network-isolation proof have not been performed.


### Source76 normal-close follow-up

Source76 local C# compilation (three configurations), PowerShell parsing (two
scripts), diff check, and Windows build passed. Its audited uncommitted source
is identified by `source-audit76.json` SHA-256
`14433cf9bd0f31b56fdb18c8193fe1d42b2dc40682fa36d661d7f313b450f109`.
Attempt `2bc6b15f3ca8` never launched the DCA: the launcher refused an unsupported
five-second UI argument (exit 127). Run `a975f23d8e11` used valid arguments,
rendered the original UI and closed it through its normal window request. The
original product-store path was then supplied during disposal, advancing beyond
the previous failure. Cleanup next refused unverified
`ICacheProvider.get_AllowCachesToGoWeak` (060001C4); the whole process exited 2.
Postchecks: 42 input and two OS pins intact, scheduled task removed, zero owned
processes, three scratch files. Detailed private evidence is in the run directory.
This is progress in diagnosis, not a clean lifecycle or task acceptance.


### Source77 normal-close follow-up

Run `b1b2709dc83f` built on Windows, rendered the original UI and closed it
through a normal window request. During disposal, the original product-store
path and genuine imported-cache weak-policy getter/setter were reached. The next
request, `IProjectStore.get_Project` (060002F9), was refused by the fixture's
content eligibility guard; lifetime audit failed and process exit was 2. Input
integrity (42+2 pins), task removal and zero owned processes passed; three scratch
files remained. Private evidence is under the run directory; source-audit77 SHA-256
`e1fc137dbbbd2acdf0cd2ff4ad4c6d3a5b093f1dd6c316c742995ca1173d6a60`.
The next step is to establish the original project-store contract before changing
the disposal behavior. Clean teardown and task acceptance remain unproven.


### Source78–79 transient-writer follow-up

Source78 `495c6318f2d0` exited 2 before the UI because its preparation incorrectly
required the original abstract `FileStore` base to be concrete. Source79 corrected
the type-shape guard; its Windows build passed and `0be7db829f47` rendered and
closed the original UI. Disposal reached the genuine project-store request but
its `AsWriter` call was refused; process exit remained 2. Input checks passed
(42+2 pins), owned processes were zero and scheduled run tasks were removed;
three scratch files remained after Source79. No project-write success is claimed.
Private run evidence and source-audit79 SHA-256
`c36bba412722b99db1e000b0227e32800f8e4711c04618f2e6d038ee2ce7aa18`
identify the attempted uncommitted code. Investigate the precise writer refusal
before another run.


### Source80 writer diagnostic

Run `71df208af413` built, rendered and closed the original UI, and exited 2.
Additional bounded diagnostic logging exposed the first writer error as
`System.InvalidOperationException` inside original `TransactionalFileStreamManager`
while opening the writer. No successful serialization is asserted. Input pins
(42+2) passed, the scheduled run task was removed, zero owned processes remained
and there were three scratch files. Private run evidence and source audit SHA-256
`8d0eef4f07125d22bf7410c4bfe8b90b49fed1774ba365e1623f4559debad311`
identify this uncommitted experiment. Determine the original transaction lifecycle
before modifying writer behavior.


### Source81 transaction-root follow-up

Run `901ee69ad4fc` built, rendered and closed the original UI. The original
transactional XML writer was prepared after placing the temporary content file
inside the genuine SDK save transaction root. Serialization then requested
`IProjectStore.get_HistoryEntries` (060002FB), which the fixture refused; process
exit remained 2. No completed save is asserted. Postchecks: 42+2 input pins intact,
zero owned processes, scheduled run task removed, three scratch files. Evidence
is under the private run directory; source-audit81 SHA-256
`86f36c252c7a9085a2dd4799b8223a1134b92eafde9d50875d40e7ee49d0697a`.


### Source82 project-store follow-up

Run `906b2ae6c3dd` built on Windows, rendered and closed the original UI. The
original `FileProjectStore` supplied HistoryEntries, ProjectTraces,
DeviceCertificates, AddinDatas, UserFiles and Installation store references
during the temporary save. The write-context `IamDirty` request was then denied
while the fixture reported an active scope; process exit was 2. A completed save
is not asserted. Postchecks show 42+2 input pins intact, zero owned processes,
the scheduled run task removed and three scratch files. The private source audit
SHA-256 is `056186b0bafb26daa07bf6ee29104c232d264d2c04a5d6ea81deb355fbeb1f90`;
full evidence is in the private run directory.


### Source83 dirty-state follow-up

Run `39527dce834f` built, rendered and closed the original UI. The scoped
same-project dirty-state query and `SetClean` advanced serialization; the owned
write scope was released. A later `IObjectContext.get_Project` request was denied
because the fixture did not admit that method in the disposal phase. Process exit
was 2; successful save or lifecycle is not claimed. Postchecks: 42+2 input pins
intact, scheduled run task removed, zero owned processes and three scratch files.
Private source-audit83 SHA-256
`4e38c722685e60814085c33581bcf5f374d06eef06827000b6f344904e3a0f0c`; detailed
evidence is in the private run directory.


### Source84 project-context follow-up

Run `0c148e6e70f7` built, rendered and closed the original UI. The retained
project reference was accepted during disposal; the next original serialization
request, `IProjectStore.get_AllAreas` (06000303), was refused. Exit remained 2;
no completed save is claimed. Postchecks: 42+2 input pins intact, scheduled run
task removed, zero owned processes, three scratch files. Private audit SHA-256
`a9325efd4004a49829c6b3b596f046b299117839e5f73e6999bd8ef1cd855af0`; run
evidence remains in the private run directory.


### Source85 store enumeration follow-up

Run `821ad039c25f` built, rendered and normally closed the original UI. The
original project store supplied its AllAreas enumeration and the write scope was
released. The next `ICacheProvider.DisposeCachedInformation` (060001C0) request
was refused; process exit was 2. This does not establish successful final cleanup
or a durable configuration round-trip. Postchecks: 42+2 pins intact, scheduled
run task removed, zero owned processes and three scratch files. Private source
audit SHA-256 `477e21db0489f739c8ea589ee3038d0782bd22576262ec9dcea0077b25327607`;
full evidence is in the private run directory.


### Source86 cache-release follow-up

Run `ad103e76f2a9` built, rendered and normally closed the original UI. Original
cache weak-reference eviction completed and the SDK project disposal returned.
The process then hit `PROJECT_LOG_LIMIT` before complete final audit evidence and
exited 2; successful overall cleanup is not claimed. Postchecks: 42+2 input pins
intact, zero owned processes, run task removed, three scratch files. Private audit
SHA-256 `77edccc6b8c22b05bf338d98ffc982bbd629f8ffca4b703703844d3b369bafe3`;
full evidence is in the private run directory.


### Source87 terminal-audit follow-up

Run `9d16336d40fb` built, rendered and closed the original UI. Original project
and import disposal completed; the first PROCESS_FINAL audit set recorded no
fixture faults and emitted PROJECT_RESULT exit=0. A duplicate terminal-audit pass
then exhausted the 65536-byte log cap: the launcher observed child exit 2. The
inner marker is therefore not a successful whole-process result. Postchecks: 42+2
input pins intact, zero owned processes, run task removed, three scratch files.
Private source audit SHA-256
`354acc6e44e1b17d0829e0ca98e5c00618a6e97386ef69865a2647026ba77a2e`.
Deduplicate terminal reporting while preserving every actual validation and rerun.


### Source88 successful offline lifecycle — 2026-11-02

Run `02d5ec78d2cb` built on Windows and rendered the original DCA control. A
separate interactive-session helper requested a normal window close; the SDK
project and imported product stores completed their managed cleanup. The final
revalidation marker recorded exit 0 and the launcher independently confirmed
child exit 0; the scheduled task result was 0. Postchecks reported 42 private
input and two OS pins intact, zero owned processes, removed run task, and three
scratch files. The launcher's conversion temporary directory was removed after
confirmed child exit. Private evidence is under
`private/evidence/task010-sdk-wrapper/iteration01/run-02d5ec78d2cb`; audit SHA-256
`e9c78cc59c8d85df9aed8d27e2ec97c9a1991a371a3ca938d48be0f232a94606`.

This is an original offline UI/lifecycle observation, not product/application
qualification, durable configuration round-trip, hardware validation, or network
isolation proof. The general PROJECT_RESULT diagnostic still says ui=NOT_RUN;
the separate DCA_UI_VISIBLE and DCA_UI_CLOSED markers are the actual UI evidence.
The required negative dependency/environment checks, independent review and source
commit are still pending.


### Current dev-host readiness recheck

A read-only PowerShell inventory on 2026-11-02T19:47:34.9737669Z reported host
`DESKTOP-3UKTEIP`; the selected ETS5/ETS6 Program Files and Program Files (x86)
roots were absent; matching uninstall-registry entries, named services and named
processes were empty. Output is stored in
`private/evidence/task010-readiness/windows-clean-readiness02-stdout.txt`. This
limited name/root search does not establish the absence of every ETS component or
network service path; the exact original DCA inputs in the test remain private.


### Source89 reviewed-finding follow-up

Run `56aa362ec007` used the repaired static harness and truthful UI lifecycle
reporting. On Windows the focused owned SDK project fixture test exited 0, then
the original DCA rendered and normally closed with child exit 0 and
`PROJECT_RESULT ui=RENDERED_CLOSED`. Both scheduled run tasks were removed;
original postchecks reported 42+2 pins intact, zero owned processes and three
scratch files. Private audit SHA-256
`817f1f25359f457e09baa29c1a40ef4f4a68336a23e0a6e250a16663e76fa5f5`; evidence
is in the private run directory. The focused fixture test does not replace the
full regression suite, original missing-dependency negative, identity qualification,
or an independent final review. Source remains uncommitted.


### Full owned Windows regression — 2026-11-02

The complete owned constructor suite ran in interactive Windows session2 as run
`60e2151ed943` using source-audit89 and returned `OWNED_SUITE PASS`, with 423
`OWNED_CASE PASS` records and scheduled result 0. It exercised owned fixtures;
original vendor execution and hardware were NOT RUN by that suite. Its complete
stdout, stderr, scheduled status, intent and source audit were downloaded to
`private/evidence/task010-sdk-wrapper/iteration01/run-60e2151ed943`. The generic
collector subsequently failed trying to fetch the SDK-smoke-only file
`sdk-project.log`, which the full suite does not create; the successful suite
result and captured driver output precede that collector error. This does not
replace Task010's separate original-runtime missing-dependency test or Task011's
identity negatives.


### Rust workspace check availability

On 2026-11-02, `cargo fmt --all -- --check`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, and
`cargo test --workspace --locked` could not start locally: `cargo` was not in
the environment (shell exit 127). A read-only `Get-Command cargo.exe` on the
Windows dev host also reported unavailable. The repository-private pinned toolchain was subsequently found at
`private/toolchains/rustup/toolchains/1.99.1-aarch64-apple-darwin/bin`. With this
directory prepended to PATH and `CARGO_NET_OFFLINE=true`, all three commands
passed on 2026-11-02. The Rust workspace currently contains only a toolchain smoke
binary; its test command ran zero tests. Windows DCA-specific results are
separate evidence.


### Original-profile missing-dependency negatives

On Windows, isolated run `missing-original89-a15c9e8376d2` exercised the unchanged
original product profile against fresh private copies without `DotNetZip.dll`.
The 41-entry set failed with `PROJECT_EXACT_INPUTS`; a 42-entry set containing a
non-DLL omission marker failed with `MISSING_PATH`. Both children exited 2, no
vendor load, initialization or replacement UI was observed, and all 42 canonical
inputs remained unchanged before and after. The scheduled test finished with
result 0 and was removed. This proves fail-closed original-profile admission,
not a late CLR resolver failure after vendor startup (NOT RUN). Private handoff
SHA-256 `5de5eca6f78480265ec3316261399eef6ff997257a518179bf46ddab37167221`;
the source audit is the Source89 audit above.

### Latest original UI state-restore observation — 2026-11-03

Task012's fresh Windows run `dca012a13301` is also relevant to Task010's original
UI evidence. The development host ran the test. The separate ETS host was
used as source/provisioning only. Its source audit records base commit
`26bdef14b3518746f51caf3efdc416dae6156a14` plus audited uncommitted source; the
audit file is `private/evidence/task010-sdk-wrapper/iteration01/run-dca012a13301/source-audit.json`.
The private log records the genuine original view rendered, a synthetic offline
state value displayed in it, normal close, and `PROJECT_RESULT exit=0` with
`qualification=NOT_ESTABLISHED`, `hardware=NOT_RUN`, and no bus capability. The
log SHA-256 is `f00fb9605f0ebef5ec04626a5dd47c73f3f176b5319714d17ea316eef572ac03`.
The restore projection SHA-256 is
`e26dc4bb95cdfd9403fcb6b61c272d91cd357363cae9121adb2046be88dc92bd`; its
synthetic fixture envelope SHA-256 is
`9cbc3ac0ca04d252724f118edac0f5caea8462530a103fd8d823746eca42ad05`. This run
used automated restore, not human UI input, and does not prove accepted project
configuration or a product/device match.

The 2026-11-02 inventory in `private/evidence/task010-readiness/windows-clean-readiness02-stdout.txt`
was a bounded name/root check only. The earlier record classified SDK internals,
network paths and descendants as `NOT_CONTAINED`. The newer job evidence covers
processes only. DR-004 remains NOT ESTABLISHED and
the earlier run left open direct vendor network behavior, a comprehensive ETS
absence audit and the late missing-runtime-dependency negative. The
automated interaction is evaluated in the December record above.

### Updated Windows build ready · 2026-12-29

The development guest became reachable again. Its compiler and two GAC
files had changed and the previous build directory became unavailable.
[Task-195](Task-195.md) at `81fdd4da412eacfccf5d773d88a5381d88be6dba` verified a fresh, pinned
Windows build, input and output hashes, and the four owned
containment cases. The updated guest profile requires a new original
runtime observation. No original code or bus test ran in that task.

### Correlate both guest control records · 2026-12-29

PASS for the [offline window comparison](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#compare-the-two-guest-control-records)
at `cf2db6b9a92c4bec16e179930b0c7468ffdcdbfe`. The existing four
files can now be checked together with six control records and an
empty stderr file. The original test still requires the independent
external observations and the actual window.

The initial synthetic suite failed because the option was absent.
Two later reproductions showed that a repeated monitor event and an
impossible link check count could pass the first comparison. The
reviewed version rejects both. Six focused tests passed, including
a short denial and a long UI interval with 20 samples. Independent
source review and a focused rerun found no remaining blocker for the
offline check.

Windows PowerShell 5.1.26100.10248 on the development guest serialized
11 **synthetic** rows for the five worker files and a six-event helper
log. The private `Serialize-WindowFixture.ps1` records the corresponding
`ConvertTo-Json -InputObject ... -Depth 7 -Compress` commands with a
fixture-only header. The Mac comparator accepted those rows with the
synthetic host pins and matched the private report, reference manifest,
observer and policy helper hashes independently. One read-only aggregate
of `Get-NetFirewallRule -PolicyStore ActiveStore` found the expected
`Enforced` status on existing rules, including combinations with
`ProfileInactive`, and no rules bearing the proposed test prefix.
That inventory says nothing about the enforcement of future rules.

The private worker and helper SHA-256 values were respectively
`8d1fb9bf58338ff9fb0eeeab58603887e009f6b9d0699c2d6d2e9aa993cc0b14` and
`5633ef4da78a7f7a0951e6575d92d36e3757c836d13656a4e28ec7172fef2f33`.
They remain local. This check ran neither worker nor helper against
Windows policy. Firewall changes, external traffic observation, original
CvNext denial and UI execution remain NOT RUN for this window.

On macOS 27.2.1 arm64 with Python 3.14.6, PowerShell 7.6.7 and Rust
1.99.1, all 18 constructor tests with the private historical inputs,
293 observer checks, host denial checks, 58 workspace tests, one
separately selected archived test and 34 script tests passed. From the
root with the pinned tools and private fixture variables:

```sh
D=experiments/dca-constructor
G=private/evidence/task010-guest-20261229
export TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01"
python3 -IB -m unittest discover -s "$D" -p test_guest_window.py -v
python3 -IB "$G/compare_window_fixture.py"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestObservation.ps1"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-HostBusDenial.ps1" -SelfTest
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
ruff check "$D/audit_guest_run.py" "$D/test_guest_window.py"
ruff format --check --line-length 100 "$D/audit_guest_run.py" "$D/test_guest_window.py"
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
| `010-window-red.log` | `c4242721e3a2feefcd0098247d6b5aafee65aea39ce2ed7f74853fe46a96fedd` |
| `010-window-duplicate-red.log` | `96f860fd467f0f77076b8136a9d4cdc961d284dc8fcdb9a94a123ca772168e38` |
| `010-window-matrix.log` | `4283dde5ef338e5599b7a31ee245215d7984d4b6ba2dc0f9561c5b574fe61ed5` |
| `010-window-wire.log` | `0399035ce3ac2b96ca74db62f23e82f9ef1dfb49e1e05fd479a1f2676a7b7bd8` |
| `010-window-wire-audit.log` | `ccc3429649df9a9e5982a96640509675e3df3f5a8a7161f22ed5a706af9f0782` |
| `010-window-all.log` | `0d05dacf70f676f8c9d7493079c43615a005681d6a078787fe924c8ba4a1667d` |
| `010-firewall-active.log` | `3458026540d7ea3f7cca30ec7ffebc2abbc379e661ca80a16d09a1447b9be55f` |

### Console observation and a separate denial profile · 2026-12-30

The owner authorized an isolated Windows test with the original
[Task-195](Task-195.md) build at
`81fdd4da412eacfccf5d773d88a5381d88be6dba`. The initial worker and
policy helper retained their previous hashes. From the private
`isolation01` directory, the equivalent Windows PowerShell 5.1 commands
were

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Start.ps1 -Preview
powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File .\Start.ps1
```

At 06:24:17 UTC the preview checked the two scripts, private build
and reference inputs, both policy stores and quiet host. The direct
console session was active. No RDP processes were reported. The test
SSH connection closed before the hypervisor disconnected the sole
virtual Ethernet adapter. The inspected device list and filtered
current configuration showed no other NIC, USB or PCI forwarding.
The guest reported disconnected media. The elevated helper reported
blocking both directions.

* `cvnext` returned `GUARD_NOT_READY` at 06:34:45 UTC after delayed
  elevation. The 68-second deadline includes that delay. The worker
  stopped before launcher admission, reported exit -1, quiet processes
  and restoration. TEST-003 remains **INCONCLUSIVE** for this attempt.
* `edit` used its own identifier. At 06:38:33 UTC the original MDT
  DALI window displayed the offline fixture text in the first
  Description row. The guarded window remained visible after a
  title-bar action and a close shortcut. It closed at the configured
  timeout. At 06:48:39 UTC the worker reported
  `COLLECTED_REQUIRES_OFFLINE_AUDIT`, exit 0, quiet processes and
  restoration. TEST-001 has a visible observation. The observation
  alone cannot establish the SDK readback, clean machine or saved state.
* Bounded hypervisor sampling of the guest-facing tap interface
  index, received packets and bytes showed no change during the two
  windows. The observer compared samples once per second and printed
  every fifteenth sample or the first discrepancy. This cannot identify
  process activity or attempted traffic. The optional event report
  was missing after one authorized post-run invocation. The child exit
  and query coverage are unknown. There was no retry. The original NIC
  settings were visible again at 06:55 UTC and the trusted SSH endpoint
  responded. The guest records and cleanup still require independent
  comparison. TEST-002 and AC-002 remain open.

The first denial attempt retains its own directory. Comparator source
`7ed054ebc09e7218307a954bd21ccba755c2ac94` allows a separate denial-only
helper for a single independently supplied run hash. The previous
comparison refused this synthetic profile with `control`. The updated
test checks wrong helper, wrong run, UI and cross-stage event records.
The new private worker SHA-256 is
`aebc54034d267cb70c34fb8d877a87ad64806f6beda0cda9dc707d35208c3da4`
and the helper SHA-256 is
`1dbf06be6655e0c833a79a93a944426748cd0853ad7aced83fb3ffcf39f1e7f5`.
An independent static review checked both. Preparation grants no
execution authority. The new Windows run was NOT RUN at this checkpoint.

On the same Mac with the tools and private variables above, seven
focused tests, 26 constructor tests, 12 synthetic Windows records,
77 local policy checks, 58 workspace tests, one archived test and 34
script tests passed. The preceding Cargo, script, Rust formatting and
Ruff checks passed again. The additional commands were

```sh
python3 -IB "$G/wfp_wire_check.py" windows
private/toolchains/powershell-7.6.7/pwsh -NoLogo -NoProfile -NonInteractive -File "$G/Test-Local-isolation01a.ps1" -Stage isolation02
```

The console transcripts are private notes made during observation.
They are separate from the guest-generated records.

| Private record | SHA-256 |
|---|---|
| `010-before-console-dec30.log` | `c323c9c790741ad5f2bb9d6bda83265b2ea4f7bfcec59dd3a000837493db00e6` |
| `010-console-dev-dec30.log` | `84cfea4e14e380060c939c9fd768541d901038d03c0a1c1117b80f560e3f6b6e` |
| `010-console-before-cvnext.txt` | `93aac5f900f884a12ea5920f610ce15f9452ceded998528bbfe13587d2333ccf` |
| `010-console-cvnext-denied-first.txt` | `49a1fd8f9d2c8e434a333df8ec022c13326bcd8ba1ba30fe5ad266463a126de0` |
| `010-console-edit-open.txt` | `337072ae9e4be79e32bc6bf61a99e34360674237ec282e4bacdfc3e4bf121994` |
| `010-console-edit-mid.txt` | `6520a74c2f017cf468dd4f78f777dd7f2cfd875e8939845e61f33e96dffd57d7` |
| `010-console-edit-closed.txt` | `abb32d8e63d08c520a6ac85a099c4fddc2cbd613297def25d2daf5a810ab7c8f` |
| `010-negative-second-mismatch.log` | `830402a084e9ab4807532ee34d4eefd359586688b7951d061f9a2a5b14937bb0` |
| `010-negative-second-check.log` | `529329e16bbde622cdf749361151fcd5e5e2459874137b74abddc9fcfb23099f` |
| `010-negative-second-project.log` | `76806e8312ee861cca3f8860c569ee7d1f8337b9878670681a0ea4d2c403814b` |
| `010-controller-isolation02.log` | `ce995bd64047ef2ea540e4f1694675780a907a53b4bd6af1812f64747765caf0` |

### Guest console after both tests · 2026-12-30

At 07:59 to 08:06 UTC the authenticated direct console still showed
the same Windows PowerShell session. The read-only check used the
[Task-195](Task-195.md) guest from the preceding record. No network
setting changed. Neither test program was running. The effective
Domain, Private and Public profiles were on. Each displayed the
original firewall log path and size 4096, with logging disabled for
allowed and dropped connections.

The `cvnext` directory showed only selection and status files. The
status confirmed `GUARD_NOT_READY`, line 286, child -1. It cannot
satisfy TEST-003. The `edit` status showed child 0. The 59,876-byte
host log reported a rendered original control at 06:38:26 UTC. It
reported successful cell and row commits with SDK read `060013CC`
returning the expected fixture text. The window closed at the hold
deadline at 06:48:26 UTC. The final SDK check returned 0 at 06:48:28
UTC. The launcher recorded a confirmed exit, no remaining child and
cleanup of its temporary directory.

Both inventory documents displayed one installation-root indicator
for the previously studied 282-byte cleanup file. Neither displayed
an active adapter, a matching process or a service indicator. See
[the bounded observation scope](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md).
These readings support TEST-001. The full original bytes, monitoring
records and both policy stores still require comparison for TEST-002.
No event query or original execution was repeated. A non-interactive
SSH check lacked authentication. No new file transfer is claimed.

The commands below use `$caseDirectory` for each selected path.
The console used the same paths directly. These extracts serve as
observations only. Retain every original file intact for the full
`--window` comparison.

```powershell
Get-Process ProbeLauncher,ProjectConstructorProbe
netsh.exe advfirewall show allprofiles logging
netsh.exe advfirewall show allprofiles state
Get-ChildItem -LiteralPath $caseDirectory
Get-Content -LiteralPath (Join-Path $caseDirectory 'status.json')
# For the edit case only
Get-Content -LiteralPath (Join-Path $caseDirectory 'after.json')
Get-Content -LiteralPath (Join-Path $caseDirectory 'before.json')
Get-Content -LiteralPath (Join-Path $caseDirectory 'launcher.log')
Select-String -Pattern dca.state.ui.edit.end,dca.ui.closed,sdk.ui.final.revalidation,dca.ui.visible -LiteralPath (Join-Path $caseDirectory 'original.log')
```

| Private console note | SHA-256 |
|---|---|
| `010-console-restoration-30.log` | `8455c65e26689331ae0a69a0a6d767e1821422e6902892407e4b7a2c145bf7db` |
| `010-console-verification-30.log` | `4f247b4f8a81923c1e1ca884937bda2e68a41c10f95c7830b5a21a956b67f8ba` |

### Active and persistent rule checks · 2026-12-30

Between 08:24 and 08:27 UTC the same console showed all three profiles
enabled in both Windows policy stores. The log path, 4,096 KiB limit and
both disabled logging switches matched the original settings in each
store. Neither rule query displayed a matching rule or an error. These
are observations after restoration. They do not establish what happened
during either test window.

```powershell
Get-NetFirewallProfile -PolicyStore PersistentStore
Get-NetFirewallProfile -PolicyStore PersistentStore -Name Domain
Get-NetFirewallProfile -PolicyStore PersistentStore -Name Private
Get-NetFirewallRule -PolicyStore PersistentStore -Name DcaObservation-*,OpenKNX-Temporary-Isolation-20261103-*
Get-NetFirewallRule -PolicyStore ActiveStore -Name DcaObservation-*,OpenKNX-Temporary-Isolation-20261103-*
Get-NetFirewallProfile -PolicyStore ActiveStore -Name Public
Get-NetFirewallProfile -PolicyStore ActiveStore -Name Domain
Get-NetFirewallProfile -PolicyStore ActiveStore -Name Private
```

Private note `010-console-policy-confirmed.txt`, SHA-256
`2a46692108abb1167fe52ea5f5fe0d3a7a5204e32027e9c955db5fa723a5834e`,
also records the row counts and partial hash readings from the case
directories. The display truncated paths. Only complete original files
can support the pending comparison. The check made no changes to the
firewall and did not repeat the event query or run the DCA.

### Distinguishing the CvNext load routes · 2026-12-30

Source `025df5a1aa3d929ba627e970931a4f2db748bcdd` corrects the
[offline comparison](../experiments/dca-constructor/TASK010-RUNTIME-DEPENDENCY-NEGATIVE.md#distinguish-the-explicit-call-from-a-resolution-callback).
In the frozen Windows source `81fdd4da412eacfccf5d773d88a5381d88be6dba`,
the explicit loader and the resolution callback share the denial site.
The previous comparator on `e189cd73e24c4c5ccf69a06c4fe157dbb50a572e`
accepted competing converter requests. The focused regression failed
26 of 28 conflict cases before the change. All 28 now reject, and all
four unrelated requests remain admissible.

On macOS 27.2.1 arm64 with Python 3.14.6, PowerShell 7.6.7 and Ruff 0.15.0,
the following commands passed with `TASK010_UI_EVIDENCE` selecting the
retained local iteration01 records and `route` selecting the private
`cvnext-route` directory.

```sh
D=experiments/dca-constructor
python3 -IB -m unittest discover -s "$D" -p 'test_guest_run.py' -k test_converter_evidence_excludes_second_loading_routes
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
python3 -IB "$route/replay.py"
ruff check "$D/audit_guest_run.py" "$D/test_guest_run.py"
ruff format --check --line-length 100 "$D/audit_guest_run.py" "$D/test_guest_run.py"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
```

The replay used the two request bodies from lines 237 and 238 of
Source39, first separately and then together. Its import failed in
`IMPORT`. The controlled negative requires `CONVERSION`. In memory only,
the replay inserted these requests immediately before the first runtime
converter event, inheriting its timestamp. Both the archived edit host
(three variations) and rehashed synthetic edit and denial captures (six
variations) passed the old comparison and failed the new one. Both
versions accepted the unchanged historical edit host and rejected its
uncontained launcher. No archived input changed.

| Record | SHA-256 |
|---|---|
| Source39 original | `9bf863ec2cd1527a8a72b328882323b1978f125c30cdd4c695e33d362bacf2dd` |
| Source39 launcher | `79e0795a370a6010c68313e394c3a7ad8c142d74e80ae15e515ff0daad53ee5c` |
| Task-012 edit host | `ea1cdf8b1d0624c7348c48c40edb17d604c26c3a611c5218cf2cf5075350e71c` |
| Task-012 edit launcher | `b446083b516709c55ce66be44b2adbfc4f263126b5842ac9f95098a988d5753e` |
| Initial failure log | `eda5239fbcc16c70ec250cce7a82ca4dda93fa44902db810e7265a52e1fae767` |
| Private replay | `ea7b90764ee4f48f38f3464de760b6d87f63b7136f0aae831bf95fa3fc7b1780` |
| Replay result | `262ca38ae80e11c18922c265941b6813d42586784725e88859fcab9fa731d7ef` |
| Project checks | `2c71c950c43f8d6f107ce43e74f60ff6290c3e8d94dc34baeac7cdf37336ec74` |

PASS for 27 constructor tests, ten local PowerShell test scripts, 58
workspace tests, the separately selected archived transcript and 34
script tests. The Windows host and staged binaries are unchanged. Fresh
Windows execution and hardware were NOT RUN for this correction.
AC-002 and TEST-003 still need the actual guest evidence.

### Partial verification of the displayed edit records · 2026-12-30

Between 09:11 and 09:18 UTC the non-elevated console displayed the
complete SHA-256 values of ten edit files. In the edit directory the
additional checks were

```powershell
Get-FileHash -LiteralPath before.json,original.log,launcher.log,after.json
Get-FileHash -LiteralPath launcher.stderr
Get-FileHash -LiteralPath active.json,process.json,end.json,selection.json,status.json
Get-Content -LiteralPath active.json,process.json,end.json,selection.json,status.json
Select-String -LiteralPath original.log -Pattern cvnext,8714bd0ce0bb698c2e99de9b6b78b70b05a2ee8affdbad0f5ae01c8a4f8fac3f
Select-String -LiteralPath original.log -Pattern project.start,product.import.temp.root,dca.ui.begin,project.result,sdk.ui.final.revalidation
```

The search showed the pin on line 46, the positive after-load audit
on line 166 and the converter resolution on line 167. The
selected lines alone cannot exclude another request. The host digest
on screen matched the one in the closing inventory. The standard user
could not list the restricted helper records. No permissions changed.

I kept the visual transcriptions under separate names. Two initial
transcription mismatches were checked against the displayed values
and frozen helper. All nine retained transcriptions, including empty
standard error, match the file sizes and displayed hashes. On macOS
arm64 with Python 3.14.6, from the private `console-104-readback`
directory, the checks were

```sh
python3 -IB verify.py
shasum -a 256 -c SHA256SUMS
```

With comparator `025df5a1aa3d929ba627e970931a4f2db748bcdd`, both
inventories passed their local checks. They counted 135 and 136
processes, one previously identified cleanup artifact each and no
active adapter. The launcher's confirmed exit and process record
agreed. The latter reported 597 link checks. The selected records
were in time order. The base, window and optional event comparisons
each refused the incomplete set with `missing`. Independent review
repeated the comparison and verified the private manifest.

| Private record | SHA-256 |
|---|---|
| `READBACK.md` | `cb60ed80a2b196b2ef2bc83db0a0bb9517471720288ee5324908a6b4850a4e9d` |
| `verify.py` | `da0afecc51157cff6af9c344776b2d91abbf07c77ea469034ea2de1b4c48914b` |
| `checked.txt` | `5e5dec08fe71edcaad2e47da03efa5173d486b183504d4e2e608b3c97378f165` |
| `SHA256SUMS` | `5efd6257a23f26b36f5ea9f57c3bfe61bcb00f6ba8bb2639be5495cea1eca730` |

The full comparison still needs original guest files, including the
59,876-byte host log and the policy helper's `events.jsonl`. Nothing
here establishes external isolation or traffic. No guest application
or network event query was repeated. TEST-002, TEST-003 and AC-002
remain open.

### Retrieved Windows edit-window evidence · 2026-12-30

The closed original run used the frozen build at
`81fdd4da412eacfccf5d773d88a5381d88be6dba`. The authenticated guest
inventory agreed before and after transfer. Its two records both have
SHA-256 `d95e555d6270445b805a42300e3e3d101e86767b7fe1e18f9f0ae2775cc7d526`.
The first relative SFTP path retrieved no files. A reviewed batch with
absolute guest paths (SHA-256
`2f897d11c8854e66e1724a8d44eadaf44bc9e4d685ee9c10ca6cff798e95b49e`)
retrieved eleven edit files and three files for the first, timed-out
negative attempt. The local sizes and hashes matched each inventory.
Nine separate retained console transcriptions agreed with the originals.

In the private `closed-01-b/edit` directory the following comparison
checked the eleven files including both guest observations. The
independently selected ASCII identifier `$edit_id` has SHA-256
`948ad8f367cb9ad3870409145cebce50d620f2444d86276a10982218424f69fa`.
The audit path named `experiments/dca-constructor/audit_guest_run.py`
at `025df5a1aa3d929ba627e970931a4f2db748bcdd` with SHA-256
`e9c19a0d13f209164b62e45effae0b87f2f3503c2709d86f9bb6e6b0a9933ace`.

```sh
python3 -IB "$audit" edit "$edit_id" --window
```

Both comparisons returned identical `LOCAL_CORRESPONDENCE_ONLY` reports.
The helper's policy ledger is separate from the optional Windows
Filtering Platform event receipt. The latter was missing after a
previously authorized query with unknown outcome. No additional event
query was made. The records establish neither traffic nor its absence.

| Private transfer record | SHA-256 |
|---|---|
| `comparisons/guest.json` and `guest-second.json` | `0ddc4f2f5b6d0d96c31ea265c3108adc097c1d386db9bd4f2a5915e57d308b71` |
| `comparisons/console.log` | `fae0edb1dea179c6eb706873e9e92f6bd2f0c6e388864b80324f1864b420194c` |
| `edit/before.json` | `4fb4e5e284f38c4763dd5b03decd637f93d446ed6d7fc95b16f0f732c8d3dac0` |
| `edit/after.json` | `abe26824c7d8a1279be7bcd5466e313368d0cdcb8da78a0b9d83aae2b2938d46` |
| `edit/launcher.log` | `adb57c31bcdc9d561d7449db1c4f02f89dc200348c5ba313471d9c3d39e88b2d` |
| `edit/original.log` | `a00adec2a5036acc45e682b3845ab493ce23ecccbe49eefced484fe6406bb24a` |
| `edit/events.jsonl` | `59473429fb4d46baab618c4833450d954baaf3c0059464352d1964d47b442f61` |

**TEST-001 PASS for the offline edit.** The original control rendered the
test text in the first Description row. The host recorded the automated
WPF edit, successful cell and row commit, validation and changed SDK
readback without a direct SDK setter. The window remained visible after
ordinary close requests, then closed at the configured deadline. Exit was
0 with `UI_EDIT_OBSERVED_NOT_CAPTURED`. That status refers to capture
after the edit. Persistence, restart and hardware were NOT RUN. The
worker reported restoration. No device operation was selected.

The before and after guest receipts report the same package SHA-256
`cd5bbe33e8b13ba92d7575d33b3ca8f895589f5ec5d87706f847f997cddc3ec9`
and assembly SHA-256
`4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d`.
The bounded inventory examined 70 immediate entries across seven roots,
739 service and driver registry entries, 125 registry entries, 135
processes before and 136 after, and two adapters. The sole non-loopback
adapter was down. The inventory identified one known cleanup artifact.

**TEST-002 INCONCLUSIVE.** The inventory and disconnected adapter
observations cannot independently establish a clean machine or exclude
other service access paths. AC-002 remains unchecked.

**TEST-003 INCONCLUSIVE.** The first attempt timed out before host
launch. In the second attempt the worker started. The automated review
declined a keyboard response because focus could be on the rejection
option. An explicit click did not dismiss the prompt. The operator
dialog was cancelled after admission expired. Neither the elevated
helper nor the original host started. The console reported child
`-1`, a quiet worker and no named dependency result. The hypervisor
link was restored and the guest again reported its assigned address.
No hypervisor firewall setting was changed.

| Private second attempt | SHA-256 |
|---|---|
| `010-cvnext02-before.log` | `5a97b450d9898fb80b665fc481917cecdac37b02206a2ec5c567521c087bd9ef` |
| `010-console-cvnext-02.txt` | `753d25830a899523436449a9bfd35449b1afc3b8aa3bcbb1826a0bd2c50db189` |

Task-010 remains Blocked. This evidence grants no authority for
Task-013 or any additional guest run.

### Standalone converter denial policy · 2026-12-30

PASS for the owned proof only. Source
`1d32cdbd9cf1ea90e9379464401e4306e330852b` preserves the named dependency error after ordinary
recorder failures and distinguishes the explicit loader from the
resolution callback at the two call sites. See the
[original standalone failure and correction](../experiments/dca-constructor/TASK010-RUNTIME-DEPENDENCY-NEGATIVE.md#standalone-recorder-failure-correction).
The first standalone proof reported an unhandled exception. Its
diagnostic record SHA-256 was
`13886ccab1d8c39d56b5ccb43d5c51e82e18acae325de8176722a44ed39cf1ae`.
Both the failing and passing proofs ran outside the original SDK UI.

The reviewed patch applied to main after
`e0827e5838db5dbde7aebb5b933627fea70e666f`. I compared both C# files with the four-input stage.
On Windows build 26300 with .NET Framework release 534296, the
noninteractive session used Windows PowerShell 5.1.26100.10248 and
the [Task-195 compiler](Task-195.md). Its control record started at
10:09:32 UTC and finished at 10:09:59. The console source was
regenerated from the corrected shared helper, loader enum, attribution
wrapper and the Python test's C# entry point. The harness checked 30
prior files, reused 11 owned files, verified the four inputs and
later rechecked all 14 files used in the build and proof. Only the
child used process-local RemoteSigned. The parent still reported
Restricted. The wrapper ran in a new private `origin02` directory.

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File (Join-Path $d 'Run.ps1')
```

The explicit call preserved its old marker, the callback path received
its distinct marker and unknown origins refused. Real callback delivery
and the original package were NOT RUN. Both original-mode entry guards
returned 2 before starting the vendor path. The 217-case Session 0
output was identical to the previous report. On the Mac the comparison
also checked the complete outer record, separate executable identities
and ordered time boundaries.

```sh
python3 -IB "$G/prepare_origin_b.py"
cd "$G"
python3 -IB check_session_framing_b.py 010-origin02
python3 -IB compare_origin_b.py --compare-closed
```

Here `$G` names the private guest evidence directory. Preparation used
the reviewed worktree at the editor root. The preparation script has
SHA-256 `2e9e084d323bcf935e60457134c5a02c0cb306e2ac6ab38c351df40d9a2b647c`.
Return to the editor root for the following commands. On macOS 27.2.1 arm64 with local PowerShell
7.6.7, Python 3.14.6, Ruff 0.15.0 and Rust 1.99.1, the following checks
passed with the Task-012 observations selected by `TASK010_UI_EVIDENCE`.

```sh
D=experiments/dca-constructor
for t in GuestObservation GuestWfpObservation StateCandidate StateInspection StateRestore CompilerProfile ManifestSelection
do
    "$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-$t.ps1"
done
for t in StableFixtureIdentity OwnedAvailabilityRoute HostBusDenial
do
    "$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-$t.ps1" -SelfTest
done
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
ruff check "$D"/{test_runtime_dependency_negative,audit_guest_run,test_guest_window,test_guest_run}.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
```

The 29 constructor cases, ten PowerShell suites, 58 workspace cases,
one archived transcript and 34 script cases passed. The independent
review covered ordinary and critical exceptions and both loader
origins. The existing frozen vendor build is unchanged.

| Private record | SHA-256 |
|---|---|
| Corrected shared C# file | `c7a247f231a4ec92f25527bbe594f88b8637e16ec848216c64423ca869dcc951` |
| Corrected project C# file | `4d57379e36c5d8ae33e4148b0edcdf64d8d83e49a7d0223eb9c7f74e76736b54` |
| OriginProof.cs | `bb66bc94a531854c43d3a4ee0b84486abf5a5557dfae7a40cd5631ce79553a7f` |
| Run.ps1 | `9fe5a3f689e12b15ebefa81e33710b91bf83a06bb5ba3d2f9ada37e752190c45` |
| OriginProof.exe | `8b93f3a320fa20ad77b995046a58acb512822086a97004edb92e3332965c3e72` |
| Project executable | `417cafce580c8cb20289138d78cb5996d0359fb3fc3fdfd6af5c7debd70617c7` |
| 010-origin02.log | `911cd4b55a99ff788ef15135cd3e1e890416488386f3652d30bd955b1ccac9c0` |
| 010-origin02-session.txt | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |
| 010-origin02-compared.log | `3a128b20f2da50ad4b56ea2530c5eea58fd94b130b3ad0fedc614b1cdf6516ad` |
| loader-and-later-02/010-main.log | `2a591cd2d3523dc945b08e3f48972402322e89a6e76913c6c09b81d081b44deb` |

### Local admission checks for a possible third attempt · 2026-12-30

The second worker's 68-second startup interval included the Windows
consent prompt. The first draft of a longer interval could let a helper
change policy after a late response. The final private draft 03c uses
a one-use event. The worker accepts a response strictly before 180
seconds. The helper requires admission and a matching live worker
before creating its receipt directory or changing policy. A prompt can
outlive the interval. It is never answered automatically. A late helper
must refuse before mutation. Post-admission limits of 68 and 100 seconds
and the overall 820-second guard remain. The helper is restricted to
the missing-converter case.

Source `51394b63db1b95fafcc979d38bece1d716f31d0b` on
`f23562f47016b2d37ff977f4813c496b3fe8d9b2` checks that draft's
[exclusive helper and independent run digest](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#compare-the-two-guest-control-records).
The old comparator refused the new helper. The three-profile tests
cover cross-swaps, an unknown helper, edit and WFP rejection for the
two derived profiles, altered results, and the unchanged limits of the
legacy four-file comparison. The existing eleven-file edit report was
byte-identical after integration. Independent reviews examined the
worker/helper order and then the comparator change.

The first command created the stage in the private guest evidence
directory. The next command used that directory. The scripts were
then checked locally using PowerShell 7.6.7 on macOS arm64.

```sh
python3 -IB review-cvnext-03c/prepare.py --offline
"$PWSH" -NoLogo -NoProfile -NonInteractive -File Test-Local-isolation01a.ps1 -Stage review-cvnext-03c/isolation03
cd review-cvnext-03c
"$PWSH" -NoLogo -NoProfile -NonInteractive -File Test-Startup.ps1
"$PWSH" -NoLogo -NoProfile -NonInteractive -File Test-Admission.ps1
```

The policy fixture passed 77 cases, the startup model 38 and the
one-use event model 18. From the editor root the
[standalone correction checks](#standalone-converter-denial-policy--2026-12-30)
were repeated with the same private environment. All 31 constructor
cases, ten PowerShell suites, 58 workspace cases, one archived
transcript and 34 script tests passed. Both Python files passed
`ruff format --check --line-length 100`. Repeating
`python3 -IB "$audit" edit "$edit_id" --window` in the original edit
directory reproduced the retained guest report exactly.

| Private draft or local record | SHA-256 |
|---|---|
| `prepare.py` | `d0c91216e018c0b61390cbd6d90ade97ab1f8b55198fea9a291f2a7b0347d2d6` |
| `Test-Startup.ps1` | `8a22b0c45aa20ac6966d8aff09d59a70a9a7325b99d581559ce39cdb0ee23f3f` |
| `Test-Admission.ps1` | `c77072735c6fcf5f355888f71b23f1819c37c1be5ba915a7d356211b4972ede0` |
| `controller.log` | `ce995bd64047ef2ea540e4f1694675780a907a53b4bd6af1812f64747765caf0` |
| `startup.log` | `a7218a4fe70c63ea8f93233d898ecbc95342e3bb8cf1d61ce90fa696c6b8aa45` |
| `admission.log` | `1be0e109931d64d26c26380eb1075e8b77df241f88a8d49e3c5857b319fb1766` |
| `loader-and-later-02/010-profile-main.log` | `69ac7644bc98e51a7a464b5eada9f5dff6aa65216bf57926f39db077baf1b114` |

Windows scheduling, cross-integrity event access, original execution
and actual cleanup of this draft are NOT RUN. The local checks provide
no transfer or runtime authority. TEST-002 and TEST-003 remain open.

### Observed product dependencies · 2026-12-30

PASS for [retained product records](../experiments/dca-constructor/TASK010-DEPENDENCY-RECORDS.md)
in `b821593e240e97b60af5aeac3b506361eea00e10` on
`fc2ab6ea4325796731be2b18c74ec3e6c67ff30e`. A changed non-converter
held hash passed the earlier general check. The additional test rejects
it and checks the eight observed identity and hash pairs, converter
resolution, logging alias and return, and final summary. The approved
59,876-byte original log matched SHA-256
`a00adec2a5036acc45e682b3845ab493ce23ecccbe49eefced484fe6406bb24a`.

On macOS 27.2.1 arm64 the focused unittest command in the linked
procedure passed six synthetic tests and skipped the historical case
without private input. With `TASK010_DEPENDENCY_LOG` set independently
to that file, all seven passed. Ruff and its format check passed.
The [local integration checks](#standalone-converter-denial-policy--2026-12-30)
with the same environment and both historical inputs passed all
38 constructor cases, ten PowerShell suites, 58 Rust cases, the
archived transcript and 34 script tests. The private integrated log
`loader-and-later-02/010-loads-main.log` has SHA-256
`d6f2a06db25c8746e0740fa01505bac2fad9fc8b7802f44da9bcb4a2755dc0ec`.
Independent review checked the frozen producer and the bounded reader.

The 59 checked loads include 42 compacted healthy records. The summary
does not recover their individual paths or identities. The retained
checks run after loading. The comparison provides no evidence about
unrecorded modules or external service access. No fresh Windows
launch, event query or hardware operation took place. TEST-002 remains
INCONCLUSIVE.

### Closed Windows observations · 2026-12-30

**PASS for this Task-010 reference.** This entry supersedes the earlier
open checkpoints. The separate Task-013 controls, contact with a device,
redistribution and the PoC gate receive no approval here.

| Item | Evidence |
|---|---|
| Original execution | Windows build 26300.10251, .NET Framework release 534296, Windows PowerShell 5.1, frozen editor source `81fdd4da412eacfccf5d773d88a5381d88be6dba` |
| Offline review | `d8381f7f75ffda9dde0e8278ab1da7fa4e6c67ae` on `78baf113ff2515a333262a2c653313a857684448`, macOS 27.2.1 arm64 |
| Original package | `cd5bbe33e8b13ba92d7575d33b3ca8f895589f5ec5d87706f847f997cddc3ec9` |
| Original assembly | `4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d` |
| Private staged reference | `acb27092ff23deaed14a7d8fb2c2328ea0c410008f9f77c1f6c69a8172543cfd` |
| 45 ordered input events, both runs on the same guest | `e5329a5c0aec1c4f9686a2d7d7772999bfb59270201f03ce31efcf225104fbbb` |
| Negative ID, SHA-256 of ASCII | `e12fc759591b6b83da738657afe4af4c5162d4f06c4d9d3596cd59939ea3be29` |

**TEST-001 PASS.** The [retrieved edit](#retrieved-windows-edit-window-evidence--2026-12-30)
ran from 06:38:09.0567109 to 06:48:28.9229852 UTC. The unchanged control
displayed the offline text. The automated WPF edit, cell and row commits,
validation and changed SDK readback demonstrated responsiveness. The
guard closed the UI at the configured deadline and the child exited 0.
Rechecking the complete window reproduced the earlier report byte for
byte. No persistence or live configuration is inferred.

**TEST-002 PASS for this recorded environment.** The owner confirmed
both Windows intervals on December 30. To the owner's knowledge there
was no installed, portable or running ETS application or running ETS
service, and the owner added no connections, devices or services.
The provisioning computer was separate. The inventoried standalone
SDK and manufacturer dependencies were explicitly distinguished from
an ETS installation or service. The earlier administrative survey
covered 27,651 entries and the named process, service, driver, task and
device checks [above](#interactive-inventory-with-one-measured-historical-artifact--2026-12-29).
All four contemporaneous inventories agree on the selected guest
profile, observer, reference, package and assembly. Each checked 125
registry entries, 70 immediate filesystem entries, 739 service or driver
entries and two adapters. The edit examined 135 then 136 processes,
the denial 136 then 137. The only hit in each was the reviewed
282-byte cleanup file. Both tests used the same allowlisted inputs.
The [retained dependency checks](#observed-product-dependencies--2026-12-30)
and the two complete original logs were assessed together.

Direct console access, independent hypervisor configuration and link
observations, the disconnected sole non-loopback interface, guest
controls and guest link polls (597 and one respectively) covered the
two launches. No ETS service or active network path to such a service
was identified. There was no bus capability. This conclusion is
limited to the selected reference, owner statement and measured
windows. Six skipped links, 18 missing process paths in the prior survey,
non-enumerated locations, renamed binaries and compacted load events
limit the audit. It cannot exclude a privileged change or reconstruct
every module. The missing optional application-event receipt remains
unresolved. No additional event query ran. Task-013 still needs a
controlled connection request and independent observation.

**TEST-003 PASS for the named failure.** The first two attempts remain
inconclusive. For the cancelled second attempt only `selection.json`
and `status.json` were present. The helper had not started and the
child status was -1. The inspected third attempt used the separately
approved one-use admission and [03c script hashes](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#compare-the-two-guest-control-records).
The preview at 10:58 UTC checked the staged files, guest and policy.
The following are the equivalent commands with the private script
directory as the working directory. The second required the direct
console and the owner's own Windows consent.

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Start.ps1 -Preview
powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File .\Start.ps1
```

The guest SSH session ended before disconnection. The host showed
the only network link down at 11:07:14 UTC. The observed tap index
and receive counters stayed constant during the 11:07:15–11:11:16 UTC
sampling window and matched again at 11:11:30. These were host-side
observations, without packet or process attribution. The user confirmed
the Windows prompt. Guest policy blocked both directions. The launcher
interval was 11:09:22.0954923–11:09:24.3646396 UTC. The worker reported
quiet and restored at 11:09:36.7252658. The host showed its original
link configuration at 11:12:59. No hypervisor firewall setting changed.
The later independent guest check confirmed both policy stores, all
three profiles, previous logging, absent temporary rules and quiet
processes. The five helper events are distinct from Windows traffic logs.

The explicit converter request was denied before loading. The file
remained on disk. The recorded frames and lack of an earlier matching
resolution request distinguish the origin on this frozen binary.
`PRODUCT_RUNTIME_DEPENDENCY_DENIED` and the first `FileNotFoundException`
precede the failed wrapper. There is no UI or successful project result.
The [five-exception sequence](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#observed-converter-denial-in-03c)
includes a separate disposal refusal. The cache fault, failed trace
postcondition and unbound master remain explicit. The terminal
`CONTENT_EXISTS_FINAL_DENIAL` alone would misidentify the cause.
The launcher captured 85 bytes, confirmed child exit 2 and an empty
job, and removed its temporary tree. A successful host cleanup is
not claimed.

The earlier comparator stopped at `host_fault`. The first amendment
could still accept the earlier predicted sequence under the same
ID if the entire record set was replaced. A failing
regression demonstrated this fallback. Now the external ID selects
the frozen comparison independently of the submitted log hash. Tests also
alter the returned disposal, lifetime, cache and stream fields with
recomputed synthetic hashes. All eleven real receipt digests are
retained in `OBSERVED_CONVERSION_PINS`. The original unsuccessful
comparison and all three attempts remain separate.

**Reproduction.** Use the independently retained IDs and the absolute
path to the reviewed comparator. Under the private evidence root
`$G`, the first and second inventory of the final eleven files agreed.
A local check also compared both cases with both authenticated listings,
the retained owner statement and survey, console observations, policy
checks and recorded times. No Windows operation is needed to repeat it.

```sh
(cd "$G/final-010" && python3 -IB compare.py --two-closed-windows)
(cd "$G/closed-01-b/edit" && python3 -IB "$audit" edit "$edit_id" --window)
(cd "$G/closed-02-final/cvnext" && python3 -IB "$audit" cvnext "$denial_id" --window)
(cd "$G/closed-02-final/cvnext" && python3 -IB "$audit" cvnext "$denial_id")
(cd "$G/closed-02-final/cvnext" && python3 -IB "$audit" cvnext "$denial_id" --window --wfp)
```

The two full comparisons returned 0 for local correspondence only.
Repeated complete negative reports were byte-identical. The four-file and WFP
invocations both returned 2 without a report. No event store
is queried by this program. The ten PowerShell suites and
[local integration commands](#standalone-converter-denial-policy--2026-12-30)
ran again with the same toolchain, the two historical UI cases and
the additional inputs and checks below.

```sh
export TASK010_CONVERSION_EVIDENCE="$G/closed-02-final/cvnext"
export TASK010_DEPENDENCY_LOG="$G/closed-01-b/edit/original.log"
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
ruff check "$D"/{audit_guest_run,test_guest_window,test_guest_conversion}.py
ruff format --check --line-length 100 "$D"/{audit_guest_run,test_guest_window,test_guest_conversion}.py
```

PASS for all 45 constructor tests with the private cases enabled,
all ten PowerShell suites, formatting, lint, 58 workspace tests,
the separately selected archived transcript, 34 script tests and
scope and whitespace checks. Independent verification reproduced
the prior refusal and the initial amendment. A separate static review
covered the frozen producer, final comparator and bounded environment
evidence. AC-001 through AC-003 are met for this task. The gate is
unevaluated. Hardware was NOT RUN.

| Private evidence under the guest evidence root | SHA-256 |
|---|---|
| Previous provisioning and guest roles, sibling `task010-readiness/host-roles.json` | `1f09e274af03785f414ef4e7a019177ed03990912ae1f5e92bf10ccd1eeaaef3` |
| `final-010/environment-owner.txt` | `d126dc7b92830e91289fa808c0de9da29e5fa090b09945c0914be2c7a7acffcc` |
| `final-010/compare.py` | `2945ee108641d36fde705bad5e4ea138262c1f89222b3e2a9868526e43a05dbf` |
| `final-010/environment.log` | `8e92885310a02ec40e0843f228a298ffd0e77e533774f0cd44ef79e9492f5ab3` |
| Cancelled second attempt, both listings | `28e9ea6e85fc66be9c2fa04191c91d451c58c109069e7e4882e4944ec3713c96` |
| `closed-02-cancelled/reviewed.batch` | `dbd7373f1ea11c171d57aa75fefb1d8284ae0d7ba7560d482a84d97aa4ba11be` |
| Cancelled selection | `dc600ddbfe10dd27f88940bec937ce580e99a34b1cd09c2b99a16194bb12a576` |
| Cancelled status | `0f69b10cc551cdf943dcae2882153772265435f91ac8110ac0f425cebe529606` |
| `010-cv2-ready-for03.log` | `3156b997cefd4b823a2eefd0fa3196892cf2d05c82ec46b024feec37cda7b9d3` |
| `010-cvnext03-before.log` | `9d5e4203539b1a8b9524725e08ce1c57a605fedf2bf32d146d082e129126ccc0` |
| `010-console-cvnext-03.txt` | `b7c80286f3c9db96a6dced1f91632428ed8c78222f9614280bd7b9cde9569041` |
| `010-cv3-after.log` | `92a7852c3d9483ab82ba0e6ab8e40c279db69e3a87aa5528a5e2a66ac6b52c51` |
| Both third-attempt listings | `8fe1dfb888a91f03a8ffa1fe4d1af384c271ccbde219b47fdccb6495eaa35837` |
| `closed-02-final/reviewed.batch` | `e52f3516616d20330c3fbe2b790aed8b23156cd6a96cf67073787f9c3e72d5a4` |
| `final-010/finalguest-a.json` and `finalguest-b.json` | `dc061922d92365f3a3d6f2cc723d40f03cfab337e257ed7a732f3a70e7f0e833` |
| `final-010/finaledit.json` | `0ddc4f2f5b6d0d96c31ea265c3108adc097c1d386db9bd4f2a5915e57d308b71` |
| `loader-and-later-02/010-closure-audits.log` | `6a6fca110c40c378ce758c25fe7e4ff5b95f32806a2b1afd4394f60b6e0e9d72` |
