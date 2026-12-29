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
