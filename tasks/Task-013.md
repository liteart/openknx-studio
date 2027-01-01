# Task-013: Demonstrate fail-closed PoC DCA bus isolation

## Subject

Demonstrate fail-closed PoC DCA bus isolation

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-013 |
| Status | Blocked |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knx-editor / poc/dca-host test harness |
| Owner | Unassigned |
| Requirement references | [R-004](../docs/REQUIREMENTS.md), [R-011](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md), [R-030](../docs/REQUIREMENTS.md) |

## Description

Prove the offline DCA experiment cannot accidentally write to a KNX installation and expose any bypass requirement.

## Detailed Requirements

- DR-001: Instrument every discovered bus service to deny live access.
- DR-002: Run with network access to real KNX interfaces unavailable and record attempted host calls.
- DR-003: Trigger a benign UI path that requests a connection and verify an explicit unsupported/offline response.
- DR-004: Detect direct vendor network attempts where observable and classify them as a mediation blocker.
- DR-005: Document that process separation alone is not a sandbox.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [ ] AC-001: No live KNX traffic is sent during the offline experiment.
- [ ] AC-002: A requested bus operation fails explicitly instead of appearing successful.
- [x] AC-003: Any direct-driver requirement is preserved as an unresolved risk for production integration.

## Dependencies to Other Tasks

- [Task-012](Task-012.md): Round-trip one original DCA configuration change. Required predecessor behavior/evidence must be accepted.
- [Task-201](Task-201.md) documents the original menu query candidate and its limits for DR-003.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Integration: controlled attempted connection with denied bridge.
- TEST-002: Observation: verify no permitted path to real hardware exists.
- TEST-003: Negative: an unregistered bus callback is rejected and logged.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knx-editor / poc/dca-host test harness**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Includes Windows/vendor execution where stated. No live device write is authorized unless the Required Tests and a separate human lab grant explicitly allow it.

## Out of Scope

No full OS sandbox, real communication, or safe-write claim.

## Risks and Blockers

Before an original DCA connection test, configure and verify Windows Firewall
blocking on the test host, as directed by Simon. Temporary rules expire after
15 minutes and must be verified again for each test. Firewall
rules alone do not establish protection against a direct USB/driver path, an
allowed management endpoint, or a privileged process changing those rules. The
host isolation guard remains in place until the actual test environment and
recovery are verified. Unsupported or undocumented behavior must be recorded
and must not be guessed.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

## Completion Record

### Remaining work — 2026-12-29

Task-012 is accepted. Independent review at `881314e87bf80c9371f99d03a580dfc99429abcd`
confirmed the following limits.

- AC-003 is met. All eight private static reports match the size and
  SHA-256 pins in `task013-bus-isolation/selected-evidence.json` (manifest
  SHA-256 `d157259be9c02aa87207285094578c96b63d44359ccfc749d969c1634f51f8bc`).
  The inspected SDK path requests a Falcon connection and references its
  bus. Whether runtime access can be mediated remains unresolved. Keep
  this integration disabled. See [the risk register](../docs/RISKS-AND-INPUTS.md).
- TEST-003 passes for the owned fixture. The old receipt check accepted
  six case markers even when the unregistered denial was removed. The
  independently reviewed change in `1079eda25e8c57e8ad200b4bcea6dd9326e0dfed`
  now requires six ordered denial and case pairs, the exact suite
  result and successful final record. It accepted the original Windows
  `b13502` log and rejected a copy without that denial.
- AC-001 and TEST-002 remain unproven. Both native process-containment
  receipts and the historical firewall hashes match. The job limit in
  `8d691a02701441e63efc0cbacae4127b7daaff11` addresses child processes.
  It leaves existing services, management exceptions, passthrough and
  driver access outside the test. The old firewall rules have expired.
- AC-002 and TEST-001 remain NOT RUN for the original UI. The prepared
  SDK availability probe returns before displaying the UI. An unaddressed
  fixture can refuse a status request before the host callback. Another
  branch can reach authorization changes, so that action is unsuitable
  as a benign test without further qualification.

Next, verify isolation from outside the Windows guest, including redirected
devices and any network or service route to KNX. One option is a console with no
guest management exception. Configure and verify the temporary 15-minute firewall
and observation window for the run. Keep the original entry denied until
a verified isolation capability and a genuinely benign UI trigger exist.
Record the callback, explicit denial and independent traffic observation
for the same run. A missing driver or an early refusal cannot substitute.

On macOS arm64 with PowerShell 7.6.7, `pwsh -NoLogo -NoProfile -NonInteractive
-File experiments/dca-constructor/Test-HostBusDenial.ps1 -SelfTest` passed
the policy checks and one positive and six negative synthetic receipt cases.
See `private/evidence/open-tasks-20261229/013{,-receipt,-static}.log`.
No new Windows, vendor, firewall or hardware activity occurred.

### Guest observation boundary · 2026-12-29

The operator authorized network restrictions on the development VM.
The configured development connection failed before a guest session
could be established. The [Task-010 observation tools](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md)
at `2cd233974681e4c91901e0bd7e1cc9ea552d64de` check paired guest
inventories and process records offline. Local tests and the failed
connection are recorded in [Task-010](Task-010.md#guest-observation-and-offline-comparison--2026-12-29).
The absence of active guest adapters alone cannot prove isolation.
No hypervisor or guest change, original bus probe, traffic observation
or device operation occurred. The original probe stays disabled.

### Earlier evidence

On 2026-11-13 Simon confirmed that no external devices are connected to the
dev VM. This is an owner-provided environment statement; it is not an
independent inventory of passthrough configuration, drivers or process
descendants. Simon directs the agent to configure temporary Windows Firewall
rules immediately before each offline test.

On 2026-11-13 a read-only Windows guest inventory found no present device
or installed driver/service matching the selected KNX/Falcon name filters.
It reported QEMU USB controllers, a USB input device and a Remote Desktop USB
hub; the Microsoft USB serial driver was stopped. The private inventory
record SHA-256 is
`cb94dfb5280a9b3a222e0097d6e90701d9d8cbc8695af29d9d5744a088c78c0a`.
This filtered guest inventory does not inspect hypervisor passthrough or
establish absence of every possible driver. At that checkpoint the launcher
reported descendants as `NOT_CONTAINED`. The original offline runtime test remains
NOT RUN after automatic review rejected its start with those paths unverified.

The launcher now establishes a non-breakaway Windows job before starting its
host, with an active limit of two processes and kill-on-close. Four synthetic
Windows tests passed on the dev host, including descendant denial and host
termination after launcher death, both through SSH and in a limited interactive
session; details, exact source and evidence are in
[`TASK013-PROCESS-CONTAINMENT.md`](../experiments/dca-constructor/TASK013-PROCESS-CONTAINMENT.md).
This does not contain work delegated to an existing service, establish device
or network isolation, or constitute the previously rejected vendor test.

| Field | Initial value |
|---|---|
| Implementation / report status | Blocked on isolated Windows execution and a benign original UI connection trigger |
| Source commit(s) | `9bb5eb7dea7c3ec9e0ca77efde60f7cc13fb2065`; source audit below |
| Tests executed | Owned Windows denial/entry tests PASS; TEST-001–002 NOT RUN, TEST-003 owned fixture PASS |
| Evidence location | Private Task013 evidence below |
| Acceptance criteria met | AC-003 only. TEST-003 passed with owned callbacks. |
| Technical outcome | Known and unregistered owned host callbacks deny; original runtime/network isolation not established |
| Gate outcome, when applicable | Not evaluated |
| Reviewer | Independent agent review of the evidence and receipt validator. No maintainer approval. |

Update this record only with observed results. Follow the task-scoped branch/commit policy in [AGENTS.md](../AGENTS.md).

## Temporary Windows firewall observation — 2026-11-06

At Simon's direction, temporary outbound IPv4/IPv6 block rules were installed on
dev host `.60`, with `192.168.1.208` excluded for the existing management
connection and IPv4 loopback excluded. A SYSTEM task was registered to remove
the rules after 15 minutes. ActiveStore reported both rules enabled; a TCP
connect attempt to reserved benchmarking address `198.18.0.1:9` failed with
`AccessDenied`. The private inventory stdout SHA-256 is
`91f5538b6de86ebb25f75bf2c389571268acca1853db77d944f4daafba97752e` and the
benchmark-denial stdout SHA-256 is
`82c232dfb14951beacb20ec371ce94c6c2205ed04a6b1ce4b2ca0d3f06f4f492`; both
are under `private/evidence/task013-firewall-20261106/`. This observation
demonstrates a single blocked outbound TCP attempt, not comprehensive process,
driver or hardware isolation. The management endpoint remains an exception,
and a limited name-based PnP check did not qualify all passthrough devices.
The original-probe guard remains in place; vendor connection and UI tests were
NOT RUN. The rules are temporary and are not evidence for any later test run.

## Bounded denial checkpoint — 2026-11-03

Original metadata shows that the reference DCA connection path can reach an
authorization operation; it is not treated as a harmless live-device action.
The genuine SDK `AddinExecutionContext` exposes an `IHostContext` seam. The
new owned deny-only proxy throws for known connection/download calls and any
unregistered callback, without reading arguments or returning a connection.
It records bounded denial/lifetime evidence. The experimental original SDK
probe is unconditionally refused at the launcher and direct child entry before
vendor effects until a verifiable isolated execution capability exists.

Windows owned run `b13502` passed six typed denials and three synthetic
negative guards, and proved the original probe is blocked before child start
even with a nonexistent input path. Scheduled task exit 0; the test task was
removed. No original vendor code, driver, network or hardware was exercised.
The preceding SSH-session attempt `b13401` exited 4 because an interactive
session was required; the subsequent `b13402` run passed in the interactive
session. Private `b13502` owned log SHA-256:
`1b57a0f0ce7ada9623b6de141193fde46c8764c386cb1c075401939d0e9e5919`;
driver output SHA-256:
`570035f21232af3b3fcbe692f10dd968fdcbdb9ecb82e3487d40d6a16920abfa`;
source audit SHA-256:
`91fc1cbd927db35ea8a48c8878e2907bad71b029d3d98ca09b733fccb09e84a3`.
Focused local policy, compilation and parser checks passed. This establishes
the owned negative behavior only. An actual SDK/UI denial, absence of every
route to real KNX interfaces, and direct-vendor bypass observation remain
NOT RUN; no network-isolation or hardware safety claim is made.

Windows owned regression `dca013b13501` also reported 423 passing cases and
task exit 0. Its collector expected an absent `sdk-project.log`; the driver
output was checked separately, no owned processes remained, and the finished
task was removed. This regression did not execute original vendor code.

### Original menu availability evidence, 2026-12-29

[Task-201](Task-201.md) at `7ae52d0c00972b8c98cc5908a65920e4d8e85712`
identified [a candidate availability query](../docs/DCA-GROUP-AVAILABILITY.md)
through the group menu. The original getter skips the SDK request for
an unaddressed device or a positive cache. The fixture currently supplies
no address. Verify its SDK state before attempting a separately isolated
observation. Do not execute menu commands. AC-001 and AC-002 remain open.
The direct SDK diagnostic alone cannot demonstrate the required UI path.

### Address capability evidence · 2026-12-29

[Task-202](Task-202.md) at `55b69f0221e974a9bcf97897e5ef66ed8b1c90c2`
resolved an ambiguity in the [group command precondition](../docs/DCA-SDK-ADDRESS.md).
The pinned product declares the hardware capability true. The SDK
references the cached hardware flag. A null address at fixture creation
does not establish a false getter result. Keep the uncommissioned
fixture and verify the actual value before attributing any missing
callback to the address condition. Runtime propagation and a denied
original UI request remain unobserved.

### Owned routed availability denial · 2026-12-29

[Task-204](Task-204.md) at `f6e45ccd78c993dca8d27b8cdb75c9de41cb65a9` observed the
real WPF preview and bubbling sequence on an owned, unshown Windows
tree. An explicit typed denial occurred once during the selected
handler. A direct callback, skipped or repeated calls and changed
observations failed evidence checks. Both original entry guards still
refused. This separates routing evidence from the direct diagnostic.
It does not establish original UI behavior or isolation. AC-001 and
AC-002 remain open.

### Availability query effects · 2026-12-29

[Task-205](Task-205.md) at `66077f9c89fdb546fcd0a2235f57f73bd93d19c5` documents
[the direct calls and exception coverage](../docs/DCA-GROUP-AVAILABILITY.md#direct-effects-of-the-selected-query).
The manager can update its cache. The selected handler, busy getter,
availability getter and inspected SDK wrapper have no local exception
regions. An original callback and its denial still require positive
runtime attribution. A direct SDK call or a disabled control cannot
meet AC-002. Neither entry guard changed.

### Rejecting an unrelated or replaced denial · 2026-12-29

At `95c68b63098837d12ed62a25f1372460a0dc70c8` the direct SDK
diagnostic required a single rejection and a particular exception
message. It did not link those facts to the expected member. The
owned WPF observer also checked its descriptor, but an exception
replacement could pass. A private negative control in the owned
handler caught a genuine denial, constructed a second exception with
the same message, verified that they were distinct and threw the
second one. It checked that exactly one substitution occurred before
the first audit. The prior test accepted all twelve cases. This
reproduces a false positive in the owned test. The original diagnostic
was never run. The negative control source had SHA-256
`229bccf494128c9176b889b935ff72eaf9b71062e344d644fcffb7db8e193990`.

The [correlation change](../docs/DCA-GROUP-AVAILABILITY.md#correlating-the-denied-call)
at `973bb5964a24a590ce765c238b5b4cfd09910641` requires the exact
runtime method, exception instance and one settled denial. It retains
both original entry refusals. Independent source review found no
material issue. The real Windows CLR propagated the proxy exception
unchanged through the owned wrapper and unshown WPF route. The three
new negative cases passed along with the former twelve. The direct
diagnostic still returns before the UI. No original assembly, driver,
hardware call or isolated observation was involved. Neither AC-001
nor AC-002 is closed.

On the [pinned Windows profile](Task-195.md) in session 0, the new
test ran from 22:41:20 to 22:41:50 UTC. Use fresh output directories
and the same Windows PowerShell 5.1.26100.10248 processes as in
[Task-204](Task-204.md). Reuse the existing 30-entry manifest
`420344c95a7fb3e1d51c3c5b70a492fa3bb423aa2d4cf008361e825135f2b72d`
as the baseline. Check it before and after, copy twelve unchanged
build and test sources to a fresh directory and include the four files
from the cited revision. Keep the staged original trial unchanged.
The process policy returned to Restricted. No firewall setting changed.

```powershell
.\Test-OwnedAvailabilityRoute.ps1 -SelfTest
.\Test-HostBusDenial.ps1 -SelfTest
.\Test-OwnedAvailabilityRoute.ps1 -Compiler $Compiler -ReferenceDirectory $References -OutputDirectory $NewOutput
& "$NewOutput\bin\ProbeLauncher.exe" --seconds 45 --mode original-sdk-product-store-fixture --input $absent --log $noLog --offline-host-bus-denial probe
& "$NewOutput\bin\ProjectConstructorProbe.exe" --mode original-sdk-product-store-fixture --input $absent --log $noLog --offline-host-bus-denial probe
.\Test-ConstructorProbe.ps1 -BuildDirectory $NewOutput -OutputDirectory $NewEvidence -ExpectedSession Session0
```

Both entry checks exited 2 before vendor startup, with no input
directory or log created. The Windows session report at each revision
had the same 217 cases, 32,978 bytes and SHA-256
`2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467`.
The new private launch script, owned route executable and project probe
had respective SHA-256 values
`b531901a1a5a517b5b5665bf2710486249a01a267c9512ddc3ecaa3346fefac9`,
`0b8b4a8459cba0be50ad3453693461c17ae3def8d18fc539f7b91a75f2e03ef8`
and `4388f92ff5b128ac1196581c5a1deff02247fec19b2de54957557e037ab267fb`.

On macOS 27.2.1 arm64 with PowerShell 7.6.7, Python 3.14.6 and
Rust 1.99.1, the route receipt policy accepted two exact results and
rejected thirteen variants. Host identity, lifetime, seven original
entry checks, 293 guest observer checks, 18 constructor tests with
historical data, 58 ordinary workspace tests, the separately selected
archived transcript, 34 project script tests, lint and formatting
passed. Use the pinned tools and Task-204 `PROOF` path.

```sh
D=experiments/dca-constructor
G=private/evidence/task010-guest-20261229
export TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-HostBusDenial.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-OwnedAvailabilityRoute.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestObservation.ps1"
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
git diff --exit-code -- "$D/ConstructorProbe.cs" "$D/ProbeLauncher.cs"
git diff --check
python3 -B scripts/check_project_scope.py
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
python3 -IB "$G/compare_route.py" caseproof02
cmp "$G/013-caseproof01-session.txt" "$G/013-caseproof02-session.txt"
```

Private logs under the Task-010 guest evidence directory

| File | SHA-256 |
|---|---|
| `013-redroute01.log` | `2b7e305f5f774a6c871c65ddedf32857c5466bb82d43a417c4df8e0be2f0c6bb` |
| `013-caseproof01.log` | `ce14a2ddeff08a83f06029f0d02fb94e3e7489d7cbe8868710c2f596d3f6f2fd` |
| `013-caseproof02.log` | `64dd0bf279d28ff9029218097e8dfed92c0aa6a78dcaae282f9c6334c84fa30a` |
| `013-strictcompare.log` | `326e3869ae1220e66efb90d0bd5060df070ab246e4fc88d0cfd72c960d426181` |
| `013-strictlocal.log` | `e4983561bf99f124a730f755f62c666f6911164e7df8f65fbc91783aaed1449b` |
| `013-strictproject.log` | `a608294ba1c66079cb162d4a69a42539e3a88e09eaaa723cc8afd65c532755a0` |

### Distinguishing the active handler and wrapper · 2026-12-29

At `a29d30553c9cd573286caa54d9792569dd9d1b23` two private
instrumented copies of the owned route checked the expected wrapper,
handler, public WPF method and enclosing query inside the denial.
The first rejected the assumed order. The second observed just the
wrapper, handler and query among these four methods. The assumption
about the public frame **failed**. The modified fixture hashes were
`218b5b1c1ea0605aa2586418cd0f37723bff897ce91e109f4c332273e70e17f0`
and `da1f2138028f60c9c36887c294e32b0b9da85da279a1d37097fb72c2ac92fd4b`.

The [caller check](../docs/DCA-GROUP-AVAILABILITY.md#identifying-the-active-callers)
at `112b231b4f05b7ed41d71075b69b7efa179cbd8d` supplements the separate
event and exception checks. Independent review asked for a distinction
between capture and matching and an actual over-limit case. Both were
verified in the final delta.

Repeat the preceding Windows and macOS command blocks with these four
updated sources, the same baseline manifest and fresh output paths.
Use the following comparisons in place of the final two shell commands.

```sh
python3 -IB "$G/compare_caller_limit.py" caseproof06
for f in OwnedAvailabilityRoute.cs Test-OwnedAvailabilityRoute.ps1 ProjectConstructorProbe.cs Test-HostBusDenial.ps1;do cmp "$G/caseproof06/$f" "$D/$f";done
cmp "$G/013-caseproof02-session.txt" "$G/013-caseproof06-session.txt"
rg "OWNED_ROUTE_WINDOWS|OWNED_BUILD project" "$G/013-caseproof06.log"
```

On Windows build 26300, .NET Framework release 534296, x64 C# 5
and Windows PowerShell 5.1 in session 0, the intermediate 18 cases
passed. The final run from 22:55:41 to 22:56:11 UTC passed 19.
Both intended command types produced the expected routed denial.
A different handler, skipping the wrapper and a stack exceeding
the matcher limit each preserved denial without attribution. Both
original entry checks still exited 2. The 217-case report matched
the previous 32,978 bytes exactly. The launch script, route executable,
project probe and private comparison script had respective SHA-256
values `47c7cb2fc07131d3059eafd6daeac03bdaf8b585d09d58dc4f5f1563f01cb97c`,
`08ebdbe004b6a19328951973897854e184a1b6cc094654ded8414cddf8dbbf98`,
`42b79669585617752f31f83ea88e94a762cab7a0d1e83599e5262722045ae449`
and `06413e780c21468b5d5ada605ed4e01e65a39099b23e7a65204451fd637ff5d0`.

The same macOS profile passed two accepted and sixteen rejected
route receipts, host identity and caller policies, seven entry guards,
293 observer checks, 18 constructor tests, 58 ordinary Rust tests,
the selected historical transcript, 34 script tests, lint, formatting
and scope checks. Original vendor startup, the separate SDK diagnostic,
isolation and hardware tests were **NOT RUN**. AC-001 and AC-002
remain open.

Private logs under the Task-010 guest evidence directory

| File | SHA-256 |
|---|---|
| `013-caseproof03.log` | `cded2c82f172bdbb9bbf34196d16743be408ce32ec1abbc6bc3a564bc09dddd9` |
| `013-caseproof04.log` | `3c9ac34291cc191ac9ccb88a6fccf23cc15906a5e05914b2b012003005fcd409` |
| `013-caseproof05.log` | `3bbe0daa3f85b9f38a1ac43b381c6e1cb09d5ca87ede672f6bae0b259725ab1b` |
| `013-caseproof06.log` | `5146042bb9002adb9f9b1b04825f0a94dd12a6797c0e1f51d00978f5941847d0` |
| `013-callercompare.log` | `50c3b7d43c9e0bf5bba49ec9094b90e0116c00b5a739d479f8c612f2179c825b` |
| `013-callerlocal.log` | `4d1d4163a0f501cdeeb8607f8a04532ba421814f7953111813c932a707a39f0f` |
| `013-callerproject.log` | `67882a1bf1fd7cd97bd4d21ad2afb627ec73b1f17794f00f2445931824f8b6e5` |

### Distinguishing the main toolbar from the inner button · 2026-12-29

The [static selection map](../docs/DCA-GROUP-AVAILABILITY.md#from-the-main-dialog-to-the-group-tree)
at `a58ed0d381d066864e144c1f61ec7f828aa6ef46` connects the returned
dialog to a constructor for the commissioning view. [Task-206](Task-206.md)
compares the earlier window and connector evidence. The inner button
references the commissioning worker. Keep it out of the test. Even
the outer handler can reach view construction and content changes.
Inspect the already rendered tree before considering navigation.
A visible main dialog alone gives no evidence of an active group
tree. Neither AC-001 nor AC-002 was exercised by this analysis.

### Existing view observation · 2026-12-29

The two successful [read-only scans](Task-012.md) in runs
`4913a4b620f9` and `dca012e11201` visited 512 and 234 nodes,
respectively. Both stopped early. Their original logs and source
audits matched the archived pins. Neither recorded the group tree.
They left 1,891 and 1,972 bytes of the log allowance. The distinct
failed run `dca012e11101` had only 23 bytes left and remains a failure.

The [passive observer](../docs/DCA-GROUP-AVAILABILITY.md#existing-visual-candidates-in-the-read-only-inspector)
at `3ca182f6a6784f471543aebedf9f60b75a2f4515` uses the same scan. Review identified
the risk of pairing a visited view with a different view's tree.
The integrated observer checks the nearest qualifying ancestor by
reference. Tests include an unvisited sibling and a nested view.
Independent source review found no remaining issue. Edit, capture
and reload stay outside this observer. The staged Task-010 trial
was left unchanged.

On the [pinned Windows profile](Task-195.md) from 23:22:19 to
23:22:51 UTC, Windows PowerShell 5.1 and the Framework compiler
passed 17 owned structural cases, the same 19 route cases and the
two original entry refusals. Real WPF controls were unshown and
hidden. The synthetic type selection is compiled only in the owned
test executable. The 217-case session 0 report was byte-identical to
the preceding run. Both processes still rejected original activation
before any vendor call. This was a non-interactive structural test.
Visible original tree, callback, independent isolation and physical
effects were **NOT RUN**. AC-001 and AC-002 remain open.

Use the same Windows commands, 30-file baseline and macOS profile
as in [the identity check](#rejecting-an-unrelated-or-replaced-denial--2026-12-29).
The 12 unchanged build and test sources match the manifest and
checkout. Copy the four additional sources from this revision and
build in a new folder. SHA-256 values for the launch script, route
executable and project probe were
`0f5da28e8fac455cc3112af32a599e74110c802351429582d209e0e02cd479d0`,
`e4712d474e716a195fa835b48de06f5e65abccf1c9de4a45e7a0f18913368579`
and `f2c78f05ec10740fc119058d8621ff00acf12bbf6449ffb1f14e93bb4ee1363e`.

The macOS checks also passed nine logging cases, two accepted and
17 refused route receipts, the state, denial and guest policies,
18 constructor tests, 58 ordinary Rust tests, the one selected
transcript, 34 project script tests, formatting, lint and scope.
Use the same command block with the following state check and
private comparisons replacing the old comparison commands.

```sh
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-StateInspection.ps1"
python3 -IB "$G/inspect_history.py"
python3 -IB "$G/compare_present.py" caseproof07
cmp "$G/013-caseproof06-session.txt" "$G/013-caseproof07-session.txt"
for f in OwnedAvailabilityRoute.cs Test-OwnedAvailabilityRoute.ps1 ProjectConstructorProbe.cs Test-HostBusDenial.ps1; do cmp "$G/caseproof07/$f" "$D/$f"; done
```

Private logs under the Task-010 guest evidence directory

| File | SHA-256 |
|---|---|
| `013-histtree.log` | `4b4465cffa2361e32ef5868746ca24957d6e983c8602158789a6684a6a7028c9` |
| `013-presentbase.log` | `7271d5ce2effe17d076dfc9b69a060ac8894bb818fdf849301dc95e74abed719` |
| `013-caseproof07-stage.log` | `2837141ba7fa843705045214fd4a839cd844f1ee31895360d3cbd4466e17f0ce` |
| `013-caseproof07.log` | `1edebad68e076662933c53bab81731f2ed535b0f33b225eee255acc54c798f45` |
| `013-presentlocal.log` | `022f96a17ecf71e458248edf40a1d7bdf0b6fcdbcddefa39882d9bd7029281cd` |
| `013-presentproject.log` | `17bf1ce7d9448a9781c0d43331c46daa912d204ba890862522a88dab5103cbfb` |

### Available Windows event sources before isolation · 2026-12-29

At `5256926e2948612fbebbe1fb2d85fb7fd1dd209f`, the development
guest was reachable and its remote session still relied on the
guest network. The hypervisor console timed out on the original
access path. No firewall or virtual adapter setting was changed.
This leaves the external isolation and cleanup test outstanding.

On Windows 26300.10251 from 23:21:03 to 23:21:04 UTC, a read-only
Windows PowerShell 5.1 query verified these observations.

- The security audit provider declares event 5152 versions 0–2,
  5156 versions 0–2 and 5157 versions 0–4. All eleven templates
  included application, direction, protocol and a process identifier.
  The identifier spelling varies between `ProcessID` and `ProcessId`.
  Both relevant system-wide subcategories returned `No Auditing`.
  The first format checks were inconclusive. This guest returned two
  blank lines and a six-field CSV with an empty final field. The
  repeat checked the header, GUID and report values explicitly.
  No Security event entries were retrieved. See
  [Microsoft's audit categories](https://learn.microsoft.com/en-us/windows/win32/fwp/auditing-and-logging)
  and [blocked connection fields](https://learn.microsoft.com/en-us/windows/security/threat-protection/auditing/event-5157).
- The separate WFP diagnostics option was on, with keywords set
  to none. The [netsh WFP documentation](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/netsh-wfp)
  describes the application selector, time window and exclusion of
  broadcast and multicast events with this setting. The selector
  accepted both inactive program paths and returned an empty XML
  result for each one-second query. No capture was started. No
  positive application or process match was tested.

The baseline used the pre-staged [Task-010](Task-010.md) build report
`18d7a53ddd3cfd5c6c84795ead9151839a2d5d16d8e246505ee2d39aac168643`,
launcher `89a4a536021fb993d0aa12767e7530340b67dcf27200e44f5134379663977b47`
and project child `327841f5a2e6525786cbb7012ebc65c5b69564ec0abc15377aecd85f4311f876`.
The private command body is retained as `wfp_read.ps1` with the
stage root parameterized. Its SHA-256 is
`71e17993389f8eeb1b374e5760268613a2a332c844834730c60722407aa365d4`.
It checked both images, process inactivity and the exact empty
response. The commands below identify the queries. Use the pinned
guest system tools, one verified image path per `$f` and a private
output location. The check on macOS was
`python3 -IB "$G/check_wfp.py"`.

```powershell
Get-WinEvent -ListProvider Microsoft-Windows-Security-Auditing
auditpol.exe /get '/subcategory:{0CCE9225-69AE-11D9-BED3-505054503030}' /r
auditpol.exe /get '/subcategory:{0CCE9226-69AE-11D9-BED3-505054503030}' /r
netsh.exe wfp show options optionsfor=netevents
netsh.exe wfp show options optionsfor=keywords
netsh.exe wfp show netevents file=- ('appid='+$f) timewindow=1
```

The offline comparison accepted the complete repeat. The result
covers only inventory and idle selector behavior. It provides no
demonstration that an attempted connection will reach a particular
event source. During an isolated trial preserve the available events,
time interval and exact image with the guest and external evidence.
An application path alone cannot identify a particular process
instance or a caller inside that process. Investigate a matching
attempt as a potential direct-access blocker. Treat absent coverage
or inconclusive attribution as such. The original DCA, a connection
attempt and external traffic observation were **NOT RUN**.

Private logs under the Task-010 guest evidence directory

| File | SHA-256 |
|---|---|
| `013-wfp-report.log` | `27105e82b0473990ed925f18001677d5016a14971e41cd615f93058602cdd0d7` |
| `013-wfp-options.log` | `a54c4c83db9bed53694be86393678a9a8a4638adefbc0472207cf1afde13a6ed` |
| `013-wfp-selector.log` | `34fe0adb111c091f136298b891e8c7f7918b7e72173bd75c5796191821e4ec90` |
| `013-wfp-strict.log` | `e7abbe8bca2a6095c618b95b2e1077a985f5bf60dd2fdc89b012bf6fb8ee76f4` |
| `013-wfp-compare.log` | `b8cffdff8986b0fead4721efa3966cb1655f50e20ddecd830fe6d214254a35e5` |

### Correlating supplementary application queries with a closed run · 2026-12-29

[Optional offline comparison](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#optional-application-event-check-for-task-013)
at `Warning: truncated output (original token count: 377)`, independently reviewed
against `c80410c`. DR-004 remains open for an actual isolated
session. No change to the original host, launcher or execution guard.

On the same Windows development guest, two direct one-second idle
queries per test image used the command above with redirected binary
output. The system tool version was 10.0.26100.8457, SHA-256
`b4fe2ea236ed6d360614a1502dc024adc9400d8ad2d1507e2b874e95629e73eb`.
The first pair at 23:26:35 UTC checked that both responses contained
only an empty XML element with its declaration and whitespace.
Each response was 73 bytes with SHA-256
`6b73aad5e89faa8083c1b8243864e33dc9e9413dd08e4e8d970d496c5692551c`.
The repeat at 23:29:11 UTC retained only that exact empty response
for the local fixture. Neither query started a capture or changed
an auditing option. These were individual commands before the new
script was built.

- Local PASS on macOS 27.2.1 arm64, PowerShell 7.6.7, Python 3.14.6
  and Rust 1.99.1. Initially all six new cases failed on the missing
  profile. Seven focused Python cases including the final source
  pin, 25 constructor tests in total, 78 PowerShell cases, 293
  guest observation checks and the owned denial and route checks
  passed. The workspace passed 58 tests plus the separate archived
  check and 34 script tests. PSScriptAnalyzer was unavailable.
- The private synthetic comparison reused the eleven serialized
  [Task-010](Task-010.md#correlate-both-guest-control-records--2026-12-29)
  fixture records. The macOS PowerShell serializer and local Python
  consumer agreed on both 12-file examples. Only the changed image
  was flagged. Two maximum-size opaque replies produced a 175,961-byte
  document. The separate storage check exercised the exact output
  lines on temporary Mac files. Two fresh writes succeeded. Existing
  and competing files, a directory and two links were preserved.
  Both valid cases, idle mode and three invalid invocations refused
  on macOS. The first shell wrapper stopped on a reserved variable
  before invoking the collector. The corrected wrapper ran all six.
- **NOT RUN** on Windows for the new scripts. The transfer of the
  three reviewed files was refused before copying. No positive WFP
  event, original UI, isolated trial, attribution, traffic observation
  or hardware operation was tested. Missing or empty evidence cannot
  establish AC-001. A different response blocks interpretation pending
  review. A path filter does not identify a particular process instance.

The passive original view search cannot by itself satisfy AC-002.
The read-only window uses the default two-argument execution context.
Only the guarded direct SDK diagnostic constructs the explicit
deny-only host. That diagnostic returns before the UI call and
requires the direct probe as a caller. A first-chance exception in
the UI or the presence of a tree cannot prove that the UI invoked
the exact denied contract. Keep the direct diagnostic disabled.

Use the [Task-010 test environment](Task-010.md#correlate-both-guest-control-records--2026-12-29)
and the following commands. The private generator expects a fresh
stage. The format check consumes its own synthetic output. The
private `wfp_wire_check.py`, generated `Test-WfpWire.ps1` and
`wfp_storage.py` have SHA-256 values
`6f3ac9c332f80fa37e06001d56ab77e55adaf2fbdcdcdd41822cb961a7408ca4`,
`8ddd142975ea6729ed16a5722d1b5444ee4d33765e6483c51480a7ab63ee8b71`
and `75f87d48bb55479337373ca16791b92e86f6939c8cc4ba9c30467a7691bfa24b`.

```sh
set -euC
umask 077
D=experiments/dca-constructor
G=private/evidence/task010-guest-20261229
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestWfpObservation.ps1"
python3 -IB -m unittest discover -s "$D" -p 'test_guest_wfp.py' -v
ruff check "$D/audit_guest_run.py" "$D/test_guest_wfp.py"
ruff format --check --line-length 100 "$D/audit_guest_run.py" "$D/test_guest_wfp.py"
python3 -IB "$G/wfp_wire_check.py" --prepare
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$G/wfp01/Test-WfpWire.ps1" > "$G/013-wfp-wire-local.log"
python3 -IB "$G/wfp_wire_check.py" local
python3 -IB "$G/wfp_storage.py"
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-HostBusDenial.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-OwnedAvailabilityRoute.ps1" -SelfTest
"$PWSH" -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestObservation.ps1"
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
git diff --exit-code -- "$D/ConstructorProbe.cs" "$D/ProbeLauncher.cs"
git diff --check
python3 -B scripts/check_project_scope.py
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
| `013-wfp-bytes.log` | `e30cbfeaa779c79242ebc07ffe297afa7a07bb6b730b9ce3e8989a2c1473b744` |
| `013-wfp-empty.log` | `6f0d7bfbee97c1122507ec7a114c8a7cc72b4b27a4ab7f7fcc39f7c9ce6ea9d6` |
| `013-wfp-red.log` | `71e542fd3070ec3b1cdd2a7ccf4e7959013feab678e4ea531b5819c46ff9b9da` |
| `013-wfp-local-all.log` | `e1a479c6870fd94afde1eadb549460f2438d00d399aa86c1a6f6a49a8efb71f1` |
| `013-wfp-prepare.log` | `135af3b57334ea04626ddb020ec0062773af7546ee2fe358c7218ca345fce138` |
| `013-wfp-wire-local.log` | `c8fcb92351965695b1c717d0aac3a92b3cfa9a17e72557d04cd573dcdb1b5f9a` |
| `013-wfp-storage.log` | `a6a7dee694440f05b27fc2865d54d007976be3cf41ae42e3b9df11e3cd0877d0` |
| `013-wfp-nonwindows-repeat.log` | `893f729131496e2da42ea0c6df7e84dabccf53e4360afcc82ea1513dfd4c9503` |
| `013-wfp-project.log` | `7c66054db04cbc30c1f2c55319caa5e85ce960a70f49aba3cfe06bcc55beb569` |

### When to observe the original child view · 2026-12-29

[Task-207](Task-207.md) at `a5e05af89f6537f7e6aff0f8841f84d6447cbdd3`
found a second reference to the commissioning getter and content setter
inside a worker completion method. The loaded handler refers to the
project loader. The [static inventory](../docs/DCA-GROUP-AVAILABILITY.md#startup-and-direct-content-references)
cannot place worker completion relative to the initial inspection.
The two archived scans ended within 20 ms of the visible marker.
A later passive observation of the same disabled root could distinguish
a change in displayed content without navigation. It would still leave
the actual completion event, command routing and denied callback open.
No original execution or isolation evidence was added. AC-001 and
AC-002 remain open.

### Windows PowerShell serialization and idle queries · 2026-12-30

The owner approved copying the three reviewed scripts to a separate
private guest directory after the initial transfer refusal. Each of
the three invocations verified all three SHA-256 values. The collector
and synthetic unit test match `68576d36eb79df99d620ff2798c2fa88632272df`.
The private wire generator and generated script match the pins above.
Windows PowerShell 5.1.26100.10248 on the Windows 26300 development
guest ran the three entry points below. To reproduce them from the
private staging directory with a process-local policy, use

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Test-WfpWire.ps1
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Test-GuestWfpObservation.ps1
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Get-GuestWfpObservation.ps1 -Idle
```

The 78 synthetic cases passed. On the Mac,
`python3 -IB "$G/wfp_wire_check.py" windows` accepted the 12 linked
synthetic records, both classifications and the maximum serialized
pair. Independent inspection checked the hashes and compared the
Windows and local serializations. The separate idle query returned
`EMPTY_FINGERPRINT_ONLY` for the two inactive executable paths with a
one-second interval each. This does not show a positive event, a
particular process instance, traffic during an original run or an
original callback. AC-001 and AC-002 remain open.

| Private log | SHA-256 |
|---|---|
| `013-wfp-wire-windows.log` | `a92711d6743e8c065372dd187a5991f9b4d53ae9ac96bef93073a6a7b5f6c41b` |
| `013-wfp-unit-windows.log` | `a0a7317c69bdddc5cae2d618a1b932dcc78e613ccac53646579c0c71baf34ad9` |
| `013-wfp-wire-wincompare.log` | `bc146f95b1bf3b939612c5751c720f14974418b3cef8af5816af061d3e6b2731` |
| `013-wfp-idle-windows.log` | `dcb0eb885fc9450648007e6be413d82894350c13f9dfba3469392483cebde61f` |

### Restore the portable manifest test · 2026-12-30

The manifest test collected every class between two host declarations.
The original script passed at `95c68b63098837d12ed62a25f1372460a0dc70c8`.
With the same script, `973bb5964a24a590ce765c238b5b4cfd09910641`
failed to compile `MethodInfo` and `3ca182f6a6784f471543aebedf9f60b75a2f4515`
failed on `DependencyObject`. Adjacent probe classes introduced both
unresolved type references into the test compilation.

Fix `27bcdf91d8936ae91e4f7c2a64fc64c78403b0cf` selects five named
rule classes using their unique declarations and the source's
column-one brace convention. The rules, host and existing assertions
are unchanged. Review found no remaining defect in this extraction.
Recheck it if the class layout changes. The 33 output lines on
macOS arm64 with PowerShell 7.6.7 match the earlier passing report
byte for byte. Six revised combinations included both failed revisions,
CRLF input and an unpublished later observer. Fifteen copies with a
missing or duplicated declaration or a moved opening brace were
rejected. Windows, the original runtime and hardware were NOT RUN.

With the private evidence paths, fixture variables and tool versions
above, the ten PowerShell checks, 26 constructor tests, 58 Rust
tests, one archived transcript and 34 script tests passed. Formatting,
Clippy, lint, scope and whitespace checks passed. The private
`manifest-013-fix` comparison uses separate copies of the two test
sources and the existing local revisions. Use a fresh output directory
when reproducing that comparison.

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
python3 -IB "$G/manifest-013-fix/check_variants.py" --check
python3 -IB -m unittest discover -s "$D" -p 'test_*.py' -v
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

| Private comparison input or record | SHA-256 |
|---|---|
| `check_variants.py` | `e1b9b6efc5679db213f810a6d4ffc04e40a711e7f047d72b9e9c05e1f6d5cc5e` |
| `selection-recheck.log` | `32926a63d4d3193da61083fd293bed8dc0821d5936ffc2a306d4e4340aa53995` |
| `95c68b6.log` and `fixed-a.log` | `00122f2eb568d8949ee15db85128d528cd24b927436e6f9301e5b8a82de4cfc6` |
| `project-01.log` | `a88f28fa89c3a845e220627dee133b1ab9cec8cc0ba2560cf15b1596b3083b28` |

This check restores offline coverage only. AC-001 and AC-002 remain open.

### Missing application-event receipt · 2026-12-30

The owner approved a single post-run check for the two test programs
in the [closed edit run](Task-010.md#guest-console-after-both-tests--2026-12-30).
The guest showed the expected collector digest. An initial parent
parameter typo failed before launching a child. The corrected
`Start-Process` request used `-Verb RunAs -Wait`, the home directory,
a relative collector path and `-case edit`. After confirmation near
06:52 UTC the console returned without a child status or retained
output. At 06:52:48 UTC the file check returned `PathNotFound`.
The private note `010-console-edit-closed.txt` and its SHA-256 are in
Task-010. It is unknown which checks or queries ran. No second
invocation was made. The missing receipt provides no evidence for
AC-001 or AC-002.

The [collection instructions](../experiments/dca-constructor/TASK010-GUEST-OBSERVATION.md#optional-application-event-check-for-task-013)
now distinguish refusal from an inconclusive report. Both can return
2. The instructions keep the console open and retain the result line
and immediate exit value. The original collector at
`68576d36eb79df99d620ff2798c2fa88632272df` is unchanged.

On editor base `2f9ac4c`, the first private test used the wrong local
parent directory and stopped before opening its fixture. The corrected
test used separate sibling directories, synthetic case files and the
previously recorded Windows serializer examples. On macOS arm64 with
PowerShell 7.6.7 it reproduced the expected document bytes for three
valid examples, including lowercase `-case`. It rejected twelve cases
covering a mismatched value or script name, an occupied output and
missing, empty or oversized bindings. This selected-line test replaced
the local path check and supplied query data. A second test of the
instructions with Mac executable and path spelling preserved all three
synthetic child outcomes and refused three invalid case values.
Neither test reproduces Windows elevation, its filesystem or a native
event query. The existing 78 PowerShell and seven Python checks passed.

```sh
python3 -IB "$G/wfp_case_storage_b.py" --synthetic
python3 -IB "$G/wfp_case_wrapper.py"
private/toolchains/powershell-7.6.7/pwsh -NoLogo -NoProfile -NonInteractive -File "$D/Test-GuestWfpObservation.ps1"
python3 -IB -m unittest discover -s "$D" -p 'test_guest_wfp.py'
```

| Private script or result | SHA-256 |
|---|---|
| `wfp_case_storage_b.py` | `6423bb5006928433b3826f474e4305ae154818d4d2e5dc0a3dacb744ca63475a` |
| `013-wfp-bind-storage-b.log` | `234de45a353e00927150fd5282ca0f7ad71f154d2dec4517588eca21a07aa861` |
| `wfp_case_wrapper.py` | `7063ad7f2e6d0cde51ae34c977560c274b7be5f8de8ec1ad4eb09b6cf78ea8d6` |
| `013-wfp-bind-wrapper.log` | `f404e6b13c440952a001cc53cc74a24721cc2afcb9acdbc657c460b9b48bdb72` |

### One later observation in an owned disabled window · 2026-12-30

Editor `fbef27a47bda9f33539b93f812396db1dee3cf0e` adds one optional
[second visual scan](../docs/DCA-GROUP-AVAILABILITY.md#one-later-observation-of-the-same-window).
The first observation can precede insertion of a child. Only the
600-second editor inspection can schedule the later observation.
Neither a timer tick nor an absent result establishes completion of
original work. Enumeration can re-enter the host through control
overrides. Detachment, hiding or cancellation during enumeration
suppresses the record. An active traversal error fails inspection.

The independent patch was prepared at
`2f9ac4cdd4538443a43b5865b68eb6985634749a`. Applying this patch and
the [Task-010 loader correction](Task-010.md#standalone-converter-denial-policy--2026-12-30)
in either order reproduced all eight reviewed inputs. The earlier
Task-010 draft with the Windows recorder failure was excluded. After
the Windows result, only the separate Task-010 explanation changed
among those inputs. The five compiled or tested sources in the
six-file transfer were byte-identical to the integrated copies on
main after `226bb3014ec0d492ecd075eb16f4aaf30a68cc65`.

The private stage was assembled once in the guest evidence directory.
The transport checked the six new inputs and all 30 prior files.
Eleven existing owned inputs were reused. The harness checked all
16 source identities again at the end. Windows build 26300 with .NET
Framework release 534296 used the Task-195 x64 C# 5 build. The
noninteractive Windows PowerShell 5.1.26100.10248 Session 0 harness
ran at 10:10:36–10:11:08 UTC. RemoteSigned applied to the child
process only. The parent reported Restricted.

```sh
python3 -IB loader-and-later-02/stage.py --local-only
```

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File (Join-Path $d 'Run.ps1')
```

The Mac checked all 47 outer records against the earlier
`caseproof07` run. Differences were limited to the expected transfer
count, ordered times, two build hashes and four record changes. The
217-case report was byte-identical. The framing and comparison were
repeated after integration.

```sh
python3 -IB check_session_framing_b.py 013-caseproof10
python3 -IB compare_later_b.py caseproof10
```

PASS for 37 timing policy cases, 19 owned routes, 17 structural
cases, five delayed observations and six reentrant enumeration
cases. The fixture inserted a child into a previously empty view.
The two original-mode entry guards both refused with exit 2. The
WPF controls were owned, unshown fixtures. No vendor window was
started, no original command was queried and no network event store
was read. These checks do not show whether the original tree changes
after rendering or whether a later candidate can reach the bridge.

The following checks passed at the editor root on macOS 27.2.1
arm64 with Rust 1.99.1, PowerShell 7.6.7, Python 3.14.6, Ruff 0.15.0
and the Task-012 private fixtures selected by `TASK010_UI_EVIDENCE`.
They covered ten local PowerShell suites, 29 constructor cases,
58 Rust workspace cases, the explicit archived transcript and
34 script tests.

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

| Private record or reviewed input | SHA-256 |
|---|---|
| Later observation patch | `77246ac9832eabc79a2a81279911b17146024aabd40478dd66287b35de4e13be` |
| Combined eight-input manifest | `2b8c15cb5f68d7a641af395919738a85eaa0b956c1a82e6711ae5749749c168b` |
| Local regression manifest | `224ddd044fee1ecfe851e3123c94734f00a622475ea979f0b78f364dae88d6bf` |
| Combined project C# | `e56533647ff3a31f9b6b2533fe6c56229cf63b46f5e216a986d7def8bad1d1cb` |
| Owned route C# | `683435745896467cc6c2db4c13287378b0e00ef6c3c8cbc2791f6f2e2731a0bb` |
| Owned route PowerShell | `b745c8b6da5f14615dd49a9d641cd2253f9d815a16450c9d37fdb10f54c8b66b` |
| `loader-and-later-02/stage.py` | `ec2b351ed3af606d0204560b73ad942fd51a77aa465e0b32a7413b29481a34bd` |
| `caseproof10/Run.ps1` | `cc1281d9d46c9a2ec7f16a0a4df8510eb07f5a94e1102e2485582a1111e7f87e` |
| `013-caseproof10-stage.log` | `522d2dc70cd5e612cf7aa5f680a35f21aa92ab4d6343a1f2a2c0b54ed6280636` |
| Owned route executable | `0e5c0b785c80b40927811a9ed4570ae8796aa4d0f77c337107e355f5ea0d6384` |
| Project executable | `57661fd02ddedeb54afea0a3d679d96a115a02a512ffd17a0436fc8465fd6717` |
| `013-caseproof10.log` | `71381cce3e414c7c07983875588be5552f2ea296d1595f4fcbedbc2c6e299ba6` |
| `013-caseproof10-session.txt` | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |
| `check_session_framing_b.py` | `3f7b70022cbfe0bf83e8ae045447e244d05ff24c831f805861d521da1e27e602` |
| `compare_later_b.py` | `f7fb2efa51425d1cb4b1149a71a51c01b3517129d099c3c3d39a2ecff2bc6c88` |
| `013-caseproof10-compared.log` | `987453c5dab4d017a759745a81f2507e494df27571bb5037c1176a44e36afc18` |
| `loader-and-later-02/013-main.log` | `6c0e1ee4d1c38632e7d879a76d1198385b4e56ed81ea5c7e958d470d620f2652` |

The [retrieved edit files](Task-010.md#retrieved-windows-edit-window-evidence--2026-12-30)
validate the local record relationships for another mode. They
contain no supplementary application-event report or original
connection denial. Task-013 remains Blocked on AC-001 and AC-002.

### Denial with a disabled parent · 2026-12-30

**Local checks PASS. Windows execution of this change NOT RUN.**
Source `26b8899b08d80f409e7a7cd0d0829836628c78cc` on
`c789cac5a9551fe1c98db7745ac7c70e67d1f466` adds the
[disabled outer container](../docs/DCA-GROUP-AVAILABILITY.md#disabled-outer-container)
case. The previous 19 Windows cases had no disabled host around the
routed query. The additional fixture requires the exact effective
state during all four events and the proxy rejection. Two preflight
negatives require no query or callback. The Windows driver still
requires the previous cases. No host, original-entry guard or guest
policy was changed.

The earlier draft increased the output limit. Measuring the complete
receipt with CRLF gave 3,297 bytes, so the existing 4,096-byte cap is
retained. The length is checked even when testing the driver on macOS.
Independent review covered the disabled-state assertions, both negative
cases and the owned driver. The coordinator checked the final cap,
repeated the compiler and receipt checks, and matched the staged source
bytes to the integrated copies. No earlier Windows result is reused as
a run of this new fixture.

Here `$G` denotes the private guest evidence root, `$P` the local
PowerShell 7.6.7 directory and `$Refs` the six pinned Task-148 .NET 4.8
reference assemblies' directory. The first two commands ran at the
editor root on macOS 27.2.1 arm64. The remainder ran in `$G`.

```sh
"$P/pwsh" -NoLogo -NoProfile -NonInteractive -File "$G/later-compile-a/typecheck.ps1" -Worktree "$PWD" -ReferenceDirectory "$Refs" -RoslynDirectory "$P"
"$P/pwsh" -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-OwnedAvailabilityRoute.ps1 -SelfTest
cd "$G"
python3 -IB disabled-route-11/finalstage.py --owned-only e291790e788137c4c863f285368d670e948998761f13bb19a614459c0a0732b7 1fb3d0f38ea42963ca7ba2f28f355a21f414f60e7b108b9c7a7d3aa17cb8f2dc
python3 -IB disabled-route-11/compare.py --offline-controls
```

The host, launcher, owned library and owned route compiled in memory
with Roslyn C# 5. The PowerShell check accepted two receipts and
rejected 31, with 37 timing and nine log cases. The private driver
rechecked the 30-file manifest, eleven reusable sources and five
selected sources. Eight malformed frames were refused against the
earlier 47-record baseline. The [integrated checks](Task-010.md#closed-windows-observations--2026-12-30)
also passed with 45 constructor cases, ten PowerShell suites, 58 Rust
tests, one archived transcript, 34 script tests, lint, formatting,
scope and whitespace checks.

| Private record | SHA-256 |
|---|---|
| `later-compile-a/typecheck.ps1` | `42812a082075d63c60e2d4b46831ce56659badaa67381c1189450b151a45ddb0` |
| `disabled-route-11/typecheck-final.log` | `a750bab9ad3a68f8fbd5e8548a18d49b7abf71cec90cf6e8e074ccbfacfe98bc` |
| `disabled-route-11/self-final.log` | `6fa7f60e9edb790af09bec097c0171fb5768b57e7f67951cd4bd416d5fc2bf38` |
| `disabled-route-11/finalstage.py` | `de555d5f9e093b793f9f2079771037a2036fbdb245fbf3a7733c8672b859f96d` |
| `013-caseproof11-finalstage.log` | `7d156e90a5f283b16cf6b3b68f6be8a83f5fc572b5a8a1618f4af6d23f7cb692` |
| `caseproof11/Run.ps1` | `8be9176375778848fd5c67e83cb5712bcbd086c03e7514f6c7b29ca7247054c6` |
| `disabled-route-11/compare.py` | `381464123e9e4b444afc97166e09e46d564c2b7d3d76ae6fe681ebfb25fec7ec` |
| `loader-and-later-02/013-closed-disabled.log` | `f35c480344d364104cf7fa7b9fbf62f4993661acf0e8323b3d576c41b65454b7` |

The separate Task-010 window showed an original offline edit and a
controlled startup failure. Neither selected an availability request.
Task-013 remains Blocked on the actual Windows observation, original
route, isolation and matching traffic evidence. No guest transfer,
hardware call or new event-store access occurred in this increment.

### Exercise the pending Windows report comparison · 2026-12-30

On macOS arm64 at editor `ae56747`, the private Task-013 frame controls
passed but never invoked the build report parser. Passing a synthetic
report to the pinned `disabled-route-11/compare.py` reproduced a
`TypeError` in `unique`. The source and artifact groupings passed a
generator to a duplicate check that requires a length. The private
`compare_v2.py` materializes the already bounded 10 or 18 pairs before
checking uniqueness. Use that version for the pending comparison.
The six staged guest files and the previous evidence are unchanged.

From the private guest evidence root, run
`python3 -IB disabled-route-11/check_report_v2.py`. The test derives a
synthetic 52-line frame from the previous 47 lines and the expected WPF
records. It uses the original build report with current source hashes
and historical output identities to test parsing only. No synthetic
frame or build report is saved as a guest result.

PASS for the positive pair, the eight previous frame controls and 49
additional refusals covering 30 missing WPF lines, five changed frame
fields, ten changed source hashes, a mismatched project hash and three
duplicate keys (source, artifact and JSON). Windows execution of
`caseproof11`, the original connection request and traffic observation
remain NOT RUN for this increment. AC-001 and AC-002 remain open.

| Private file under `disabled-route-11` | SHA-256 |
|---|---|
| `compare_v2.py` | `aee7d0561173921fb72e7e82420d7c19a71b0149610b77b0a7b22390f32cfc63` |
| `check_report_v2.py` | `749acfe6e84726a6941ea620579d2ea9da4d65958c5610e9db2548665cc36022` |

### Disabled parent on Windows · 2026-12-30

PASS for the owned WPF fixture at editor `0413c29` using the six
[`caseproof11` inputs](#denial-with-a-disabled-parent--2026-12-30).
After owner approval the existing SSH connection transferred the six
files to a fresh private directory and verified their SHA-256 values.
Windows PowerShell 5.1.26100.10248 ran the test in noninteractive
Session 0 from 13:14:55 to 13:15:27 UTC with the Windows 26300
Framework 534296 profile. The parent reported Restricted before and
after the child. The outer process returned zero with empty stderr.

With `$d` set to the staged directory, the guest command was

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File (Join-Path $d 'Run.ps1')
foreach ($leaf in @('session.txt','build\build-report.json')) {
    (Get-FileHash -LiteralPath (Join-Path $d $leaf) -Algorithm SHA256).Hash
}
```

The disabled border, parent and target stayed disabled across the four
routed events and one typed proxy denial. The inherited availability
query reached one handler, returned no value and executed zero commands.
Detaching the parent or removing the local disabled setting prevented
the query. All 19 earlier routes passed. Both original entry points
refused with exit 2. All 217 Session 0 cases produced the prior bytes.

In the private guest evidence root on macOS, the first local
`python3 -IB disabled-route-11/compare_v2.py --caseproof11` stopped
at the post-read stat and length assertion for the build report.
The cause was not isolated. Both downloaded files matched independent
guest SHA-256 observations. The same command passed unchanged on the
retained files, checking all 52 records, 10 build sources and 18
outputs. No second guest execution occurred.

| Private result | SHA-256 |
|---|---|
| `013-caseproof11.log` | `06cfe87926ee7f040536293380a3b1d2aaf2da3725fa3858b0966acf872556ec` |
| `013-caseproof11-session.txt` | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |
| `013-caseproof11-build.json` | `865d6077bbed0a4b33be82c0d6a88c6950069fcf3b12a9d2fa9265f2db042ced` |

No original DCA, network observation or hardware operation ran.
AC-001 and AC-002 still require independent isolation and traffic
evidence and an explicit denial originating in the original UI.

### Passive inspection attempt 04 (2026-12-30 UTC)

**INCONCLUSIVE.** The private Windows PowerShell 5.1 launcher used the
caseproof11 build above. Its `-Preview` checked 67 files, both policy stores
and process inactivity. In the non-elevated Windows console, selecting
`inspect` after external link disconnection reached the elevation request.
At 13:34:22 Windows reported cancellation at Start.ps1 line 306
(`Start-Process -Verb RunAs`). The console reported child exit -1,
quiet true and restoration unconfirmed. The helper never started.
The message does not distinguish a timeout from an explicit cancellation.

The hypervisor reported the same interface index and unchanged packet
and byte counters from 13:31:48 through the disconnected check at 13:35:19.
At 13:36:12 the original connected configuration and enabled hypervisor
firewall were confirmed. These observations cover an aborted launch only.
Original UI inspection, connection denial and hardware access were NOT RUN.

| Private evidence | SHA-256 |
|---|---|
| Start.ps1 | `1729dfc8c9bf57ee302474d5a68b9c8296687ea3835546372e4929da23453c8e` |
| Shield.ps1 | `97f80bfae77cd551b911e121689e69edf12c49f73de1d3f33f64041c0d9dbe61` |
| Manual console notes | `546e0ef5f6ca5c8d059e021b316dcf75e2e094ed0e5ce79dc42ce9ccfcd97ef4` |

### Original MDT passive inspection 05 (2026-12-30 UTC)

**PASS for visual discovery only.** The original read-only window
displayed groups 01 through 16. The initial scan at 13:45:24.4877947
visited 234 nodes and returned `1,1,VISIBLE_CANDIDATE_PARTIAL`. At
13:45:29.4937387 the independent second traversal of the same window
visited 1,824 nodes and returned `1,1,VISIBLE_CANDIDATE`. Each found
one matching view and one visible tree. Object identity across scans
and worker readiness remain unknown. The disabled window closed at
its hold deadline at 13:55:24.5624047. No edit or command was attempted.

The private launcher used the unchanged caseproof11 outputs from
`c789cac5a9551fe1c98db7745ac7c70e67d1f466`, rechecked against
`04ed193a479816e689c188f7b8591305009188c1`. Windows PowerShell 5.1
ran `powershell.exe -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File "$STAGE\Start.ps1" -Preview`
in the private stage, checking 67 files and two policy stores. The
non-elevated console used `powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File "$STAGE\Start.ps1"` and
selected `inspect` after disconnection. The operator approved the
separate policy helper. The probe used `--ui-state-editors 600`.
It exited 0 with empty stderr, 595 link checks and 20 helper monitor
records. At 13:55:38 the worker reported quiet processes and confirmed
restoration of the two temporary rules and three logging profiles.

The hypervisor showed one disconnected adapter and no observed
device forwarding. The test SSH connection was closed before isolation.
The host sampled the adapter index, received packets and bytes every
second, stopping on a difference. All 24 displayed samples from
13:44:23 through 13:55:55 were identical. The disconnected check at
13:56:27 agreed. The original connection with firewall enabled was
verified at 13:57:06. This covers the observed path during this passive
run. It cannot rule out blocked attempts inside Windows. No separate
Windows event log query or hardware test ran.

All 11 private files matched guest lengths and SHA-256 values. From
the private evidence directory, `python3 -IB inspect05-prep/test_inspection.py`
passed three synthetic shapes and ten negative cases. From `closed-05`,
`python3 -IB ../inspect05-prep/audit_inspection.py inspect "$RUN_ID" --window`
passed local correspondence with the independently retained run ID.
The comparison grants no runtime permission.

| Private evidence | SHA-256 |
|---|---|
| Start.ps1 | `6b366bb5077ed200579b5ae59ec641582eaa351f8bf536bd393a75567d9e143e` |
| Shield.ps1 | `b62e2a5268a980f8ce5b1b2ee1baf30c8889aa177a8a3181c60c440f1dc66a80` |
| Guest hash list | `a850ac6aab8b6eff452a017c72dee6409e8d8a4a06c455ab7ab96cb23c97bb16` |
| Original log | `9de14342ad18391132e7802d576f089daaa088133d7daff14ca93485884cdf8c` |
| Helper events | `ed97ac3917ace899cb2c1731f4d39c06e5ede9e08306c2d13e3e109012264cb0` |
| Manual console notes | `e3b2e206043291571b6191f1d017e6c56b42b62b96406fb01fea992990b136f5` |
| Private comparison | `3c5f50ad12ec12e2eaf9ac16ff29eae54641ac45be9eca8630f774da382a39ba` |

AC-001 and AC-002 remain open for the controlled request. Next verify
the candidate's actual command binding and route before considering
an availability query. Keep execution disabled. The requested denial
and independent traffic observation must cover the same run.

### Passive command binding candidate • 2026-12-30

Source `105ccb6a56cfdfb0ef60dd11b3421177e67f300c` extends the
[later observation](../docs/DCA-GROUP-AVAILABILITY.md#passive-command-binding-observation)
only. The previous eleven records contain no binding observation.
The new witness recognizes a candidate by type, name and owner. It
does not read the static value or claim handler identity. Static review
found that a final callback could replace a command or enable the host
after a prior check. The revised checks compare command references and
revalidate attachment before recording. The Windows fixture includes
22 cases with simulated visibility on unshown WPF controls.

**PASS on macOS, local only.** Repeated the ten PowerShell suites,
Python discovery, Ruff, Rust, script and scope checks listed above
for the delayed observation. Set `TASK010_UI_EVIDENCE` to the Task-012
iteration01 directory, `TASK010_CONVERSION_EVIDENCE` to
`$G/closed-02-final/cvnext` and `TASK010_DEPENDENCY_LOG` to
`$G/closed-01-b/edit/original.log`. The first Python pass skipped two
private cases before these last two variables were set. All 45 then
passed. The route self-test accepted two synthetic receipts and rejected
36. The expected Windows receipt has 32 lines and 3,639 bytes with CRLF.
An initial offline Cargo invocation lacked serde in the selected cache.
Using the populated private Cargo directory passed formatting, Clippy,
58 workspace tests and the explicit archived test. All 34 script tests
passed. The four C# 5 targets compiled in memory against the six pinned
reference assemblies. No new dependency or launch option was added.

The private preparation used the earlier typecheck command and these
commands from the private guest evidence directory. The stage matched
the existing 30-file manifest, eleven reusable files and five sources.
The comparison checked the previous 52 lines and rejected eight mutations.
The binding parser accepted six synthetic shapes and rejected twenty.

```sh
python3 -IB binding12/stage.py --owned-only 1e196caf1d63d2585810dd08ea7bc4d733f5f5972d0615d6fc2f430e1ef604ee e4b391b052532317fbc37f4de5c8473816af5edd1342cf5a709cae778f94d3e0 9bbb273575c12617dcc5a4f3137725601f33659bea781ebb0aacce2ad47c373c
python3 -IB binding12/compare.py --offline-controls
python3 -IB binding12/binding_receipt.py
```

The private stage manifest `013-caseproof12-finalstage.log` has SHA-256
`db1fc0bb19c27d2a45965cd27391a5b725f07621f69ec7ff74020d4d675c418e`.
**NOT RUN at this checkpoint** on Windows pending SSH authentication.
Both original entry guards remain closed. No original DCA request,
independent traffic observation or physical operation was performed.

### Windows binding fixture • 2026-12-30 UTC

**PASS for the owned fixture** at `105ccb6a56cfdfb0ef60dd11b3421177e67f300c`.
After checking all six staged hashes, Windows PowerShell 5.1.26100.10248
ran `powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Run.ps1`
in the fresh private caseproof12 directory in Session 0. The parent
remained Restricted. From 15:09:02 to 15:09:39 the pinned compiler
profile built the host and ran all 22 new binding cases, the existing
19 routes, three disabled-host cases and the earlier tree checks.
The matching name and owner yielded only a candidate. The original
entry guards both refused with exit 2. The 217 Session 0 cases produced
the same bytes as caseproof11.

In the private evidence root, `python3 -IB binding12/compare.py --caseproof12`
checked 54 output lines, ten source digests and 18 output records.
Both downloaded files matched Windows byte counts and hashes.
`python3 -IB binding12/prepare_audit.py --synthetic` accepted two
synthetic host traces and rejected six, including the historical trace
without a binding observation.

| Private record | SHA-256 |
|---|---|
| 013-caseproof12.log | `c14c263347be3fa7a0850283027285cdeebaf16a03cabde8a8990aa016016a73` |
| 013-caseproof12-build.json | `c575683f4a6417735cbfb1ccfd92e8f34c01ad826bf72ab46d7bd30362a3e033` |
| 013-caseproof12-session.txt | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |

No original activation, network isolation or hardware operation was
part of the owned fixture. AC-001 and AC-002 remain open.

### Original MDT passive inspection 06 (2026-12-30 UTC)

**FAIL for the proposed owner match.** The original view contained
six instance bindings. At least one had the name `CmdSwitchGroup`
and the expected command type. None of those commands reported the
view type as its owner. The observer did not record the actual owner,
read the static field value, query availability or execute a command.
The result rules out using the view type as a selection criterion
for this run. It does not identify the handler.

Using the caseproof12 outputs at `105ccb6a56cfdfb0ef60dd11b3421177e67f300c`,
repeat the inspection 05 Windows commands in a fresh private stage.
The preview confirmed 67 files and both policy stores. After closing
SSH and disconnecting the single adapter, the operator approved the
policy helper. The original disabled window showed groups 01 through
16. At 15:18:37.1736145 the initial scan visited 234 nodes and found
a partial candidate. At 15:18:42.1983234 the second scan visited 1,824
nodes and returned `1,1,VISIBLE_CANDIDATE` and `6,0,OWNER_MISMATCH`.
The window closed at its deadline at 15:28:37.2641873. The process
exited 0 with empty stderr, 594 link checks and 19 helper monitor
records. At 15:28:50 Windows confirmed quiet processes and restoration
of the two temporary rules and three logging profiles.

The hypervisor showed no forwarded device. All 25 displayed samples
of adapter index, received packets and bytes from 15:17:26 through
15:29:28 agreed, using the one-second loop from inspection 05. The
15:29:48 disconnected check agreed too. At 15:30:41 the original
adapter configuration with firewall enabled was back and the counters
had advanced. The host shell was logged out. This observation covers
the passive run only. No additional Windows event log query ran.
Blocked network attempts inside the guest remain unknown.

All eleven private records matched their Windows lengths and SHA-256
values. From the private guest evidence root, the preparation and
verification commands were

```sh
python3 -IB inspect06-prep/prepare.py --verified-report c575683f4a6417735cbfb1ccfd92e8f34c01ad826bf72ab46d7bd30362a3e033
python3 -IB binding12/prepare_audit.py 0fbf61d990152ca4e8285ec229d5d49f435d6006b35c83826511009ae1eae185 77a1c0ae79af7c82ad85d5ddd3e2c149889a2e1af6a6c2a6b85524a286c833ab c575683f4a6417735cbfb1ccfd92e8f34c01ad826bf72ab46d7bd30362a3e033
python3 -IB binding12/prepare_audit.py --synthetic
cd closed-06 && python3 -IB ../binding12/audit_binding.py inspect "$RUN_ID" --window
```

Two synthetic traces passed and six were rejected. The local comparison
confirmed correspondence only. Independent traffic observation during
a denied original request remains outstanding for AC-001 and AC-002.
No KNX hardware operation was performed.

| Private evidence | SHA-256 |
|---|---|
| Start.ps1 | `cc2a7ae01433ba1a5569ccfca4ff355a1f2ac6bfa309c43b8c332f20133cea83` |
| Shield.ps1 | `77a1c0ae79af7c82ad85d5ddd3e2c149889a2e1af6a6c2a6b85524a286c833ab` |
| Guest hash list | `c42107b346bfad712e9635d55484f718a37ec6aecf1b06e872a347c9a0368f7e` |
| Original log | `3ebb420df3fbaa305fe9fe44de2cd843e751d811c6ac812246cf75db47311bb9` |
| Helper events | `e11e9311ac22aba1bfdf1426c9ad57b393b545cf1b3f53d1e7028b6dfc34b158` |
| Manual console notes | `404f62ea96642b483b346b1ad9e517eb65a34378360230e704425c2fcbff946e` |
| Private comparison | `25681646e712ad15e314ca8bfcf7e40f6e16c5409481df4e33064d9aa28dc0c9` |

### Correct the command owner after inspection 06 (2026-12-30 UTC)

Source `9f04d9689de96a1ddfcdc5c6a81463d1b192a97f` checks the exact
[factory owner](../docs/DCA-GROUP-AVAILABILITY.md#passive-command-binding-observation)
separately from the declaring view. The passive scan still requires
the pinned module, token, base type and name. The additional fixture
rejects a command owned by the declaring view. The original entry
guards are unchanged.

**PASS for static metadata.** In the private guest evidence directory
`$G/owner13`, the private reader extends the pinned group query with
a bounded initializer, factory and constructor observation. It checks
the selected field store, branch targets, constructor arguments and
base signature. The original query comparison remains in force.
The first nested sandbox failed before inspection. The separate
guarded run rejected a missing dot in the initializer method identity.
After correction, both final fresh stages returned identical results
and affirmative write and network denials. No vendor code was executed.
From the private reader directory, repeat with a fresh stage for
each run, using the original input from the linked contract.

```sh
python3 -IB dca-metadata/run_probe.py --experiment group-query --stage "$STAGE" --pwsh "$PWSH" --output "$STAGE/observed.json"
cmp proof1.json proof2.json
```

**PASS locally.** The route self-test failed on the old owner comparison
before the fix. Repeated the ten PowerShell suites, Python discovery
with all three private inputs, Ruff, formatting, Clippy, offline Cargo
tests and script checks from the delayed observation. All 45 Python
host tests, 58 Rust tests, the separate archived test and 34 script
tests passed. The route policy accepted two receipts and rejected 36.
The disabled-parent typecheck command compiled all four C# 5 targets
in memory. From the private guest evidence directory, run

```sh
python3 -IB owner13/stage.py --owned-only bac34678ad0ce21c69151e450bf770eeab0ce8a5a36dc213576b132b8e890301 99bc284b30c9b829da02f4e155e6a62b0929d3a4e244a8863abc204eee9b244f f045035dafe427fdeb63ff165bed16a130ed753968500ddbc2df5b05af366b85
python3 -IB owner13/compare.py --offline-controls
```

The stage verified 30 prior files, 11 reused sources and five current
sources. The comparison checked 54 previous lines and rejected eight
mutations.

| Private evidence | SHA-256 |
|---|---|
| Private metadata reader | `0c868440f3ce9e7153b593d91a6fed4601a41ca0cfcc4f3b1201a8f74cb64e81` |
| Private guarded wrapper | `9d56b25e558a08bbfb5a67b6875ac6ec8a2fff4c103cbde5cb3b436fc957929f` |
| Both 9,835-byte reports | `b41ec2406fdcc55c0efcbf8fc48c1d6c7c58139fcc44f8e14bacdf0c45e0b2f7` |
| Local suite log | `a0518473851ad92fb51e8f49aa540cf89b14fb1d5bb332d9d580865d43ec99ca` |
| Stage manifest | `3c72ac02458206cf91e5470d073267e83603052b2690120fa58826c6ba7a996b` |

**PASS on Windows for the owned fixture.** After six file checks,
the caseproof13 stage used the Windows commands from the disabled
parent run. Windows PowerShell 5.1.26100.10248 reported Session 0
from 15:39:14 to 15:39:46 UTC. The 23 binding checks passed, including
the view-owner rejection, along with 19 routing and three disabled
parent cases. Both original entry guards refused with exit 2. The
parent policy remained Restricted. The process exited 0 with empty
stderr. Both downloaded files matched guest sizes and hashes.

The first local comparison stopped at the stable-file assertion on
the build report. The cause was undetermined. After verifying sizes
and hashes, two unchanged runs of
`python3 -IB owner13/compare.py --caseproof13` passed the 54-line
comparison, all 217 Session 0 cases, ten source hashes and 18 output
checks. This fixture used no original runtime, network isolation
or KNX hardware. AC-001 and AC-002 remain open.

| Private record | SHA-256 |
|---|---|
| 013-caseproof13.log | `b6258395f34635371bdb92a3d8a8f161c845eac838641c4a79acf2745b45f8c5` |
| 013-caseproof13-build.json | `02ba6cc1a8946f171f4e9744895d9e12b33744b0a20bd66dbf02642466468f6a` |
| 013-caseproof13-session.txt | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |

### Original MDT passive inspection 07 (2026-12-30 UTC)

**PASS for candidate discovery** at `9f04d9689de96a1ddfcdc5c6a81463d1b192a97f`.
The disabled original UI showed groups 01 through 16. At 19:39:09.7674460
the first traversal visited 234 nodes and reported a partial candidate.
At 19:39:14.8157098 the second visited 1,824 nodes and reported
`1,1,VISIBLE_CANDIDATE` and `6,1,NAME_OWNER_CANDIDATE`. One of six
instance bindings matched the expected name, exact command type and
factory owner. Static field identity, worker readiness and handler
identity remain unknown. No menu selection, availability query, command
execution, edit, Windows event log query or KNX operation was performed.

The second observation followed the first by 5.0482638 seconds.
An attempted early window close via Alt+F4 and interaction with the
host title bar left the window open. The recorded close reason was
`HOLD_DEADLINE` at 19:49:09.8789894. A shorter future observation
could close the host after committing the second receipt and retain
a bounded timeout for missing results. Keep shutdown and cleanup checks.

Repeated the inspection 05 Windows preview and console commands with
the caseproof13 outputs in a fresh stage. The preview checked 67 files
and two policy stores. SSH was closed before link disconnection.
The operator approved the helper. The worker logged 595 link checks,
20 monitor records, exit 0 and empty stderr. At 19:49:23 it confirmed
quiet processes and restoration of both Windows rules and three
logging profiles.

Proxmox showed one disconnected adapter and no observed device
forwarding. The one-second loop from inspection 05 displayed 24
identical samples from 19:38:07 through 19:49:39. The disconnected
check at 19:50:00 agreed. During disconnection the operator separately
authorized a persistent VM firewall change. The host showed the two
gateway-specific IPv4 drops before and after link restoration at
19:50:33. SSH and the RDP TCP port were reachable afterwards.
This run used full link isolation. Gateway-specific filtering alone
does not establish multicast isolation or exclude indirect paths.
The current Windows helper requires a disconnected adapter, an
unelevated worker and explicit blocks in both directions.

In the private guest evidence directory the local policy suites passed
77 fixture, 38 startup, 18 admission and 11 budget checks. The synthetic
comparison accepted two shapes and rejected six. All eleven retrieved
files matched guest byte counts and hashes. The local audit confirmed
correspondence with the retained run identifier.

```sh
python3 -IB owner13/compare.py --caseproof13
python3 -IB inspect07-prep/prepare.py --verified-report 02ba6cc1a8946f171f4e9744895d9e12b33744b0a20bd66dbf02642466468f6a
python3 -IB owner13/prepare_audit.py --synthetic
python3 -IB owner13/prepare_audit.py e5d70cacee362a869c62e1a5bc7c6d62f2e673e95e27a26bae048d39f1821d47 01c8745c38bb894f6e8fe5ceb37a2a90c1494caf6efdcfbb458e9272922f6911 02ba6cc1a8946f171f4e9744895d9e12b33744b0a20bd66dbf02642466468f6a
cd closed-07 && python3 -IB ../owner13/audit_binding.py inspect "$RUN_ID" --window
```

| Private evidence | SHA-256 |
|---|---|
| Start.ps1 | `bb994e1200951aac89bdd4021b80ba072e14fad616970bbea21fe58f897e7494` |
| Shield.ps1 | `01c8745c38bb894f6e8fe5ceb37a2a90c1494caf6efdcfbb458e9272922f6911` |
| Guest hash list | `34ae2fad9bb0dbca7a1b58820819bcaa65c298bce7909216c38dc318ad9692b4` |
| Original log | `d89ae200043b4d81beecc5d9a600ce06afe8c772db58646809701b01c61d9251` |
| Helper events | `1421366965d8f8b8da02a94cfaa16b97672e30c6e8cfa2515313e3ecd2052003` |
| Manual console notes | `0014c656d2e6dd9be9c13c29487924c10c444e28fcb1b075d10ae243db5efe30` |
| Private comparison | `7f738aa1ca8306d7fd66eed9902d62bc5d30782527a7523662e3198c2c3a2cf3` |

AC-001 and AC-002 still require one attributed original availability
request with explicit denial and independent traffic observation
during that same run. Keep command execution disabled.

### Close after the recorded passive observation (2026-12-30)

Source `b1309d5787c0b3f04b578f35b3b67f7e3bbde8df` follows the
ten-minute hold in run 07. In passive editor inspection the host
can now close after the delayed record is flushed. The original
deadline remains a fallback. Only a successful close can produce
`reason=INSPECTION_RECORDED`. A close exception faults the inspection.
The original query guards are unchanged.

**PASS locally on macOS.** The new policy checks failed before the
change. The route self-test passed 43 policy checks, nine log checks
and the receipt controls (two accepted, 36 rejected). Repeated the
four C# 5 in-memory builds and the delayed observation commands for
ten PowerShell suites, Python discovery with private inputs, Ruff,
formatting, Clippy, offline Cargo tests and script checks. All 45
Python host tests, 58 Rust tests, the separate archived test and 34
script tests passed. In the private guest evidence directory run

```sh
python3 -IB close14/stage.py --owned-only 44f6b9465760687a6e22da486a1db0cf7ff0d71f92e4767db7798c52e46af002 b0f8025c7a29848974f77d0c970c51ec1111183ca759f751e3da842db2421941
python3 -IB close14/compare.py --offline-controls
python3 -IB close14/prepare_audit.py --synthetic
```

The stage checked 30 prior files, 11 reused sources and five current
sources. The comparison checked 54 historical lines and rejected
eight mutations. The synthetic close audit accepted one record and
rejected eight. Actual interactive window closure remains untested.

| Private record | SHA-256 |
|---|---|
| Local suite log | `eb80455edbe11898d7e023623f30af03e48f30b0f7058ae4979b04002ecc64f7` |
| Stage manifest | `bc395d1b66b21e4c11c9ddf64c1e0e6ef40a1b4d525689746590b36d13379ae2` |

### Reject a replaced binding with an unchanged command (2026-12-30)

Source `b0f71f773d676ee146df4fb4e5a6a54bc9ae5ad1` checks binding
identity alongside command identity at each index. The earlier
observer could accept a new binding around the same command. Two
owned cases replace it during the final continuation check and
between observation and recording. Changes to delegates on a
retained binding remain unknown.

**PASS locally on macOS.** The new source check initially failed
with `PRESENT_BINDING_REQUIRED`. Repeated the passive close commands
above, including the four C# 5 builds, ten PowerShell suites, 45
Python host tests, Ruff, formatting, Clippy, 58 offline Rust tests,
the archived case, 34 script tests and scope and diff checks.
Private suite log SHA-256
`bb2ce18aa99578848e44996f6b62b5e4ec56769a69f6ef236c2962127e9bb38c`.

**NOT RUN** for the expanded 25-case Windows binding suite, original
runtime and hardware. The earlier caseproof14 inputs contain 23
binding cases. They cannot establish either new Windows result.
AC-001 and AC-002 remain open.

### Owned Windows comparison for both revisions (2026-12-30)

**PASS on VM 104.** The operator approved both private transfers and
owned tests. Used the same Session 0 commands as the disabled parent
run, with process-local RemoteSigned and Windows PowerShell 5.1.26100.10248.
The parent remained Restricted. Both builds exited zero with empty
stderr and both guarded entry points refused with exit 2 in each run.

| Private stage | Source | UTC interval | Binding cases |
|---|---|---|---:|
| caseproof14 | `b1309d5787c0b3f04b578f35b3b67f7e3bbde8df` | 20:44:10–20:44:41 | 23 |
| caseproof15 | `b0f71f773d676ee146df4fb4e5a6a54bc9ae5ad1` | 20:45:07–20:45:40 | 25 |

Checked the six staged files before each run. The two additional
binding cases rejected a different binding around the same command
during final validation and before recording. Both runs passed 19
route and three disabled parent cases. The 54-line comparisons checked
217 unchanged Session 0 cases, ten source digests and 18 output entries.
Each guest report matched the transferred SHA-256 and size (32,978
session bytes and 7,869 build bytes). Compare against the corresponding
frozen sources in the private guest evidence directory.

```sh
python3 -IB close14/frozen.py --caseproof14
python3 -IB binding15/compare.py --caseproof15
```

The first caseproof14 comparison stopped on the file stability check
for the build report. After checking sizes and digests, two unchanged
runs passed. The cause remains unknown. Both offline controls rejected
eight mutations. The second Windows comparison passed on its first run.

| Private record | SHA-256 |
|---|---|
| 013-caseproof14.log | `292f20c02f2bd0af64c224cb25dfb870a4f5917eaac8fdd531b20456e8bb591b` |
| 013-caseproof14-build.json | `9aa1a8dfaf5d96c2f69c9525d3f3dac3493c95969b2495417801ba9775b34e33` |
| 013-caseproof15-finalstage.log | `764adeea6e704538d31b31ed3ece2c598cf7ab87563168d0e6009f473caeda86` |
| 013-caseproof15.log | `dbcbe495143b746037f476fd0371680526a4185ed2b0aac6259cb244cfc141eb` |
| 013-caseproof15-build.json | `2e5f38f0141bb2b40c21c4084d4955ddc7c8686dbbe0592750a8d4b2d826b46e` |
| Both session reports | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |

Interactive host closure, original DCA request, independent traffic
observation and hardware were NOT RUN. No network or UAC settings
changed. AC-001 and AC-002 remain open.

### Retained device capability before an availability experiment · 2026-12-30

Source `9bcee996a2de3d00873f0f38200b34cde6502315` adds a separate
[SDK fixture observation](../docs/DCA-GROUP-AVAILABILITY.md#observe-the-retained-sdk-device-capability).
The visual traversal stays passive. The new step may call an original
public SDK getter once and only after a unique binding observation.
The getter runs outside the log lock. A stale result cannot be
credited even if the candidate later becomes current again.

**PASS locally.** The initial policy test failed with
`FIXTURE_ADDRESS_IMPLEMENTATION_REQUIRED`. After correcting a missing
System.IO import in the isolated test, 18 owned cases passed, including
false and true results, missing or invalid values, stale lifetime,
exceptions and duplicate calls. Independent static review found no
blocking issue. Repeated the four C# 5 in-memory builds from the
disabled-parent proof and the [integrated commands](Task-010.md#closed-windows-observations--2026-12-30)
on macOS arm64 27.2.1 with the same toolchain. All ten PowerShell suites,
45 Python host tests, Rust checks including 58 workspace tests and the
separate archived control, and 34 script tests passed.

In the private guest evidence root, the local stage verified 30 prior
files, 11 reusable sources and five selected sources. The synthetic
Session 0 comparison used 54 historical lines and one new policy line.
Ten mutations failed. The separate simulated close comparison accepted
both Boolean values and rejected fourteen invalid records.

```sh
python3 -IB capability16/stage.py --owned-only 973b58467ade869ff16b6e08ded21ec7104625f8c4db5bb15c909f298c732751 9fac1efbb08c3d80a22a0ba3ffe927c9fba470e898a40bae3244a28bbe4a9efb
python3 -IB capability16/compare.py --offline-controls
python3 -IB capability16/synthetic.py --synthetic
```

| Private artifact | SHA-256 |
|---|---|
| Local suite | `1d76650fdb6ce12326e8f3695a8c2795e8a8d4a634729bb1830669be5e67135c` |
| Stage manifest | `87938f0149f96b94ccddeab8dd4092c796ec45884310360fe9a8c31968d94d48` |
| Session comparison | `98c3f76979d6a2b1c774a672a67050404212f6a59a9fb557d151021b5234d21e` |
| Synthetic close comparison | `4a9681a9da62e3e783f415ab457a280c35a85fdd126a3d3ead1cc8f3bbd878e0` |

Windows caseproof16, original getter, availability query, independent
traffic observation and hardware are NOT RUN. AC-001 and AC-002 remain
open. An isolated original run needs its own review. Neither a positive
nor a negative fixture result establishes a bus request.

### Owned Windows capability controls · 2026-12-31

PASS for the owned fixtures from
`9bcee996a2de3d00873f0f38200b34cde6502315` with the six-file
stage above. All six lengths and digests matched again on Windows.
The run used Windows PowerShell 5.1.26100.10248, noninteractive
Session 0, from 12:24:55 to 12:25:36 UTC. The parent reported
Restricted before and after the child. The 55-line comparison
verified the two entry refusals before child creation and MainCore,
the owned route checks, 217 unchanged Session 0 cases and a build
report covering ten sources and eighteen outputs. Stderr was empty.

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Run.ps1
```

```sh
python3 -IB capability16/compare.py --offline-controls
python3 -IB capability16/synthetic.py --synthetic
python3 -IB capability16/compare.py --caseproof16
```

| Private record | SHA-256 |
|---|---|
| Run | `c63e3d0470c3b2f392be33e9287ebff4e9a27ff25fa2ec9c9b7591a5c139c3bc` |
| Session | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |
| Build | `f7e8b266824142dddaca6cac877cdf0099e8c5567a9920e8adc28f353c5628fb` |

Original DCA, SDK getter, independent traffic observation and hardware
were NOT RUN. AC-001 and AC-002 remain open.

### One retained query in the owned fixture · 2026-12-31

Source `e0a85c1f0077ee4820cb729238a774e4e9699152` prepares 23 cases
under the owned test define. The [observation contract](../docs/DCA-GROUP-AVAILABILITY.md)
requires exact binding, target, event order, caller and exception
identity for an attributed denial. The production host has no call
site for this test. Independent static review found no blocker.

On macOS 27.2.1, the private `later-compile-a/typecheck.ps1` built
four in-memory C# 5 targets with pinned references. The following
checks passed. The route self-test accepted two and rejected 40
receipt cases. The private comparison rejected ten mutations of a
synthetic record. The expected WPF receipt occupies 3,951 of 4,096
bytes including CRLF. The stage manifest SHA-256 is
`55a79268757f2850acc1cadca2e213ca6627602b41009ab730083347f395b6b3`.

```sh
pwsh -NoProfile -NonInteractive -File experiments/dca-constructor/Test-OwnedAvailabilityRoute.ps1 -SelfTest
python3 -IB query17/compare.py --offline-controls
```

Windows execution of the 23 cases, original availability attribution
and network observation were NOT RUN at this checkpoint.

### Retained query on Windows · 2026-12-31

PASS for the owned WPF fixture at
`e0a85c1f0077ee4820cb729238a774e4e9699152`. The six staged file
sizes and hashes matched on Windows. From 13:37:25 to 13:38:05 UTC
Windows PowerShell 5.1.26100.10248 ran in noninteractive Session 0.
The parent policy remained Restricted. The 23 cases passed. The witness
recorded one query, view preview, tree preview and tree bubble on the
retained target, a null parameter, an attributed denial and no execution.
Visibility was simulated. Both original entry guards refused execution.

The independent comparison passed all 57 lines including the 34-line
fixture receipt. The 217 prior Session 0 cases were byte-identical.
The build report covered ten sources and eighteen outputs. Stderr
was empty. Commands from the private stage and guest evidence root follow.

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Run.ps1
```

```sh
python3 -IB query17/compare.py --offline-controls
python3 -IB query17/compare.py --caseproof17
```

| Private record | SHA-256 |
|---|---|
| Run | `fd84b0d55eba6feb6f7eb4049366227c4dc38da873726abc2cd9ac6e3b8f9758` |
| Session | `2d7bb9b7b1c67e49d1bb0f93212c2602c9b3711e84f6510307d2ac1441b70467` |
| Build | `217e123e0cc39b53f8c02131dc9837712b9c6f06af10b673c68726d9fa20038e` |

AC-001 and AC-002 remain open. The original DCA, its availability
handler, independent traffic monitoring and hardware were NOT RUN.

### Report-bound offline inspection rehearsal · 2026-12-31

At editor `6e7f900` on macOS 27.2.1 arm64 with PowerShell 7.6.7,
the private guest evidence checks again matched the caseproof17
report above, including all ten sources and eighteen output entries.
Independent review found the existing fixture generator deliberately
stops after report validation. A separate fixture-only generator pins
that report, uses an exclusive directory and keeps both generated
entry points disabled. Its SHA-256 is
`2468b40dc66bcade2d7ebef181ee32c07fc06e404ebeb0067198394417e82cf8`.

Run the following in the private guest evidence root. Generate only
in a fresh copy without the output directory. Never launch either
generated program.

```sh
python3 -IB query17/compare.py --offline-controls
python3 -IB query17/compare.py --caseproof17
python3 -IB inspect08-prep/pinned_fixture.py --verified-report 217e123e0cc39b53f8c02131dc9837712b9c6f06af10b673c68726d9fa20038e
pwsh -NoProfile -NonInteractive -File inspect08-prep/pinned-fixture/Test-Startup.ps1
pwsh -NoProfile -NonInteractive -File inspect08-prep/pinned-fixture/Test-Admission.ps1
```

PASS for the 38 startup, 18 admission and 11 timing cases on each
of the placeholder and report-bound fixtures. The retained SDK getter
can only describe the supplied fixture. Original execution, availability
attribution, guest changes and independent traffic monitoring were
NOT RUN in this rehearsal. AC-001 and AC-002 remain open.

### 2027-01-01 UTC · Passive inspection 08 INCONCLUSIVE

On VM 104 the separately authorized inspection used the caseproof17
Windows build from `e0a85c1f0077ee4820cb729238a774e4e9699152`.
The private `inspect08-prep/authorized_inspection.py` generator used
`--verified-report` with the caseproof17 digest above. The generated
review scripts passed 38 startup, 18 admission and 11 timing checks
using PowerShell 7.6.7. Windows PowerShell 5.1
`-NoLogo -NoProfile -NonInteractive -ExecutionPolicy RemoteSigned -File .\Start.ps1 -Preview`
verified 67 files, both policy stores and a quiet host.
After SSH shutdown, the console launch used
`powershell.exe -NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File .\Start.ps1`
from the stage (full script path supplied from the user profile).
Selection was `inspect` after independent link and counter checks.

Windows reported cancellation at Start-Process, line 306, after 122.50 s.
Despite reported confirmation, helper_started=false, quiet=true,
confirmed_restored=false and child=-1. No elevated helper or original
DCA started. No guest restoration receipt was produced. The single
disconnected adapter's host counters stayed constant from 12:16:31
through 12:19:51 UTC. Original link settings were verified at 12:20:30
UTC and SSH reconnected. Private evidence in `013-inspect08-console.txt`
and `closed-08` contains only the console notes and two guest receipts.
Selection SHA-256 `b1b845e654228bd9c21f65e4b0cc238528931411b07d5f6bf4cc8c8c3be36f7f`,
status SHA-256 `4361533ff525ead8b995661d84d4a831c932df882affcc6a8d91bf69056ed25a`.
Original SDK getter and connection denial NOT RUN.

### 2027-01-01 UTC · Passive inspection 09 INCONCLUSIVE

The separately approved retry used the same source and commands with
a new stage and run identifier. Only the directory, identifier and
helper digest changed. The 38 + 18 + 11 local cases and Windows
preview passed again. Remote SHA-256 matched the reviewed Start.ps1
`f59d45d9aa2b0c326955e4fc09335cff080e2cc0042163a51cd3ad58dfb8328e`
and Shield.ps1
`61179cdab34fd6fac20da14c0c74703fef9638a117484e2d8bc07ce75a49ac5a`.
Windows again reported cancellation at line 306 at 12:26:33 UTC,
exit=-1, quiet=true, restored=false. No elevated process was admitted.
The console message does not establish why consent failed. No original
DCA launch, getter, connection request or KNX operation occurred.

Proxmox current config and guest egress counters showed a disconnected
link and unchanged packet and byte counts from 12:24:06 to 12:27:13
UTC. The original configuration was verified at 12:27:44 UTC. Console
evidence only for 09, private `013-inspect09-console.txt` SHA-256
`66f6ceb113acd21bff0638008306e3a596a75ce5499df7cd212ac8487cbeaa70`.
The offline parser check `python3 -IB inspect09-prep/check_getter.py`
accepted two synthetic Boolean observations and rejected five invalid
or missing observations. AC-001 and AC-002 remain open.

For a separately approved fresh stage, leave the existing selection
prompt waiting until the operator is at the console. After verifying
link isolation and starting the bounded counter monitor, hand over
Return on the prefilled inspect selection and Windows consent together.
If the monitoring window expires, abandon the launch. Do not reuse
either attempted stage.
