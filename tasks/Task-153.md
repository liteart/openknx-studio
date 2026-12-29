# Task-153: Prototype a protected local operator broker for KNX writes

On 2026-11-08 the owner successfully ran the reviewed service upgrade and
completed protected passkey enrollment. The owner subsequently reported the
Task020 browser's successful restoration and cleanup result. The protected
execution journal has not been independently inspected; this report alone does
not close this task or establish all acceptance criteria. See Task020 for the
private report hash. Earlier NOT RUN statements below describe their respective
historical checkpoints.

The owner later provided read-only output of the protected Task020 journal:
the matching plan records desired readback, verified restoration, and device
and gateway cleanup. See Task020 for the exact digest, timestamp and private
transcript hash. The agent did not directly inspect the protected files.

## Evidence reconciliation — 2026-11-08

The reviewed exact-source macOS export at editor revision `de571a6a582c87a0af8386c7431968037e8d1ba5`
and fork revision `4d296afb0906d17b6724b56c912f2e9e3f6680a5` reports 148
tests, focused Clippy and actor validation PASS. Evidence is in
`private/evidence/task153-service-build-20261108T064526827601Z/`; its tests
use synthetic credentials and loopback peers. The following is an evidence
map, not final task acceptance:

- TEST-001: peer, ownership and permission negative tests exist; subsequent
  read-only installed-host inspection found a root-owned executable and
  protected configuration and execution directory not writable by the shared
  ordinary principal. Same-account browser interference remains possible.
- TEST-002 and TEST-003: verifier and IPC tests cover plan mutation, origin,
  RP, user verification, challenge and peer restrictions. Owner-driven
  enrollment and assertion succeeded on the installed macOS service.
- TEST-004 and TEST-005: guard, recovery and actor tests cover interruption,
  uncertain execution and the synthetic-peer sequence; see the exact-export
  result and logs. These are not physical bus evidence.
- TEST-006: the owner installed and manually started the reviewed service;
  automatic launch-daemon registration was not exercised. Windows and Linux
  remain NOT RUN. The separately authorized physical operation and
  owner-transcribed journal are recorded under Task020, not as a Task153 test.

Earlier statements below that installation, enrollment or hardware were NOT
RUN are historical checkpoint results. The installed fixed one-shot broker is
not a qualified reusable production service, and its identity check is not a
unique device serial or application identity.

## Subject

Build a protected operator approval and execution path for one exact KNX write plan.

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-153 |
| Status | Done |
| Stage / required gate | PoC; no phase gate unlocked |
| Priority | P0 |
| Component / Git project | knx-editor / operator approval and guarded KNX executor |
| Owner | Unassigned |
| Requirement references | [R-006](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-025](../docs/REQUIREMENTS.md), [R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and simulator; privileged installation and hardware are separate follow-up actions |

## Description

Owner direction on 2026-11-07: use the same macOS account for Simon and
Codex; do not require a second account. This supersedes the separate-principal
assumption below. Keep protected initial enrollment, exact-plan WebAuthn user
verification, backend-enforced one-use execution and no MCP grant-minting tool.
Unrestricted code under the same principal can interfere with the local browser
or operator display; this mode does not claim isolation against that principal.
The existing target-scoped hardware consent is unchanged.

Connect the user-tested WebAuthn passkey verifier to the existing Task020
offline guard and connected-session adapter through a locally protected
operator service. The service executable, trust anchor and execution ledger
must be outside the shared principal's writable boundary. The shared principal
may invoke the assertion endpoint, but cannot authorize dispatch without a
verified exact-plan passkey assertion. The service consumes the approval and
executes the single immutable approved plan itself; it must not return a bearer
grant that the agent can reuse or redirect.

The first implementation targets the current macOS test host using an
OS-protected service boundary. Define a portable Rust protocol and explicit
platform-provider boundary for Windows and Linux; platform support is not
claimed until it has been run and reviewed on those systems. A same-user
localhost process, file ACL claim without a test, `sudo` command assembled by
the agent, UI text, or successful passkey ceremony alone does not establish
the required boundary.

The target-scoped hardware grant already recorded for Simon remains limited to
KNX device `1.1.231`. It does not grant authority to write another device,
install a privileged service, or claim a hardware test passed. This task is
offline/simulator-only; privileged installation and the separately coordinated
hardware test remain later explicit operator actions.

## Detailed Requirements

- DR-001: Keep the service executable, enrollment store, credential public key,
  one-use ledger and configuration protected from ordinary writes and process
  impersonation by the agent/MCP principal. Fail closed if the host cannot
  demonstrate the required ownership, peer identity and access policy. State
  the remaining risk if the approving human and agent share an unrestricted
  principal or administrative authority.
- DR-002: Persist an operator-enrolled passkey credential in the protected
  store. Require WebAuthn signature validation, user verification, exact RP and
  origin, fresh challenge, expiry and one-use consumption. No PIN is collected
  by the service or written to logs or files.
- DR-003: Display the canonical immutable plan in the protected operator
  surface before requesting the passkey. Bind the challenge and assertion to
  the plan digest, exact device identity, route, property, before/desired/
  restore bytes, purpose, issuer and expiry. Explain that the authenticator
  dialog does not display or attest to the KNX transaction details.
- DR-004: The service owns the complete narrowly allowlisted execution path.
  For this PoC, use only the already prepared `1.1.231`, Device Object 0,
  PID_DEVICE_CONTROL 14, element 1, one byte `00 -> 04 -> 00` candidate with
  fresh reads before change and after restore, using the tested connected KNX
  session adapter. Do not contact the device in this task. Do not permit an MCP
  caller to select another target/property/value or invoke a generic write.
- DR-005: Persist operation intent and one-use consumption before dispatch;
  keep unknown or interrupted effects quarantined across process restart.
  Never replay an uncertain write or automatically restore after an uncertain
  write response. Preserve the existing requirement for independent desired
  and restore readback and confirmed channel cleanup.
- DR-006: Provide a platform-neutral, bounded IPC contract. Authenticate local
  peers using OS peer credentials and narrow file/service permissions. Reject
  forged clients, changed plans, stale/replayed challenges, expired approvals,
  malformed and oversized requests, missing user verification, modified
  protected files, cancellation and restart recovery uncertainty.
- DR-007: Separate source/package preparation and offline tests from privileged
  registration or installation. Provide an auditable human-driven installation
  and enrollment procedure; do not invoke it from an agent-built generic shell
  command. The owner must explicitly perform OS authentication for this action.
- DR-008: Use English-owned source, documentation and diagnostics; keep
  technical values locale-independent. The passkey provider boundary must
  support platform/browser authenticators without a macOS-only WebAuthn API.

## Non-functional Requirements

- NFR-001: Follow repository component boundaries in [AGENTS.md](../AGENTS.md).
  Do not move KNX protocol work into the editor broker or duplicate the
  protocol adapter in the service.
- NFR-002: Keep the privileged interface small, local-only, bounded, typed,
  cancellable and fail-closed. Do not add remote access, general shell
  execution, a general-purpose write API or automatic network access.
- NFR-003: Preserve the exact pinned WebAuthn dependency review and upstream
  license notices. Review new dependencies, versions, licenses and security
  properties before adding them.
- NFR-004: Record macOS, Windows, Linux, privileged installation, hardware and
  gate outcomes separately. A simulated operation is never hardware evidence.

## Acceptance Criteria

- [x] AC-001: An unprivileged agent/MCP process cannot enroll a credential,
  change the trusted key, mint a grant, cause dispatch without a verified
  exact-plan passkey assertion, or alter the service/ledger; tests prove each
  denied path on the supported host. The shared account can invoke the
  assertion endpoint and interfere with its local browser display.
- [x] AC-002: The operator surface displays the same canonical plan that the
  protected service validates and binds to one passkey assertion; mutation,
  replay, wrong target, wrong effect, wrong origin/RP, missing UV and expiry
  are rejected before any adapter call.
- [x] AC-003: The service owns the only approved dispatch path and calls the
  existing typed connected-session adapter at most once per approved phase.
  The offline exact write/readback/restore/readback sequence remains guarded
  across cancellation, crash/restart and uncertain outcomes.
- [x] AC-004: Local integration tests exercise the service boundary and mock
  adapter without network or physical device access; no test or development
  credential can issue a physical capability.
- [x] AC-005: A reviewed macOS installation/enrollment procedure is ready for
  explicit operator action. Windows/Linux implementation and validation are
  reported independently and are not inferred from portable source code.

## Dependencies to Other Tasks

- [Task-152](Task-152.md): Standard WebAuthn assertion verifier and successful
  user-driven macOS browser ceremony for a synthetic plan. This dependency is
  limited to observed verifier behavior; Task-152 remains In progress until
  its protected-enrollment and guard-integration criteria are accepted.
- [Task-020](Task-020.md): Existing offline exact-plan guard and typed adapter
  are the execution contract. This task must not mark Task-020 or its hardware
  acceptance criteria Done.
- [Task-151](Task-151.md): Connected device session and confirmed teardown
  behavior used by the offline adapter contract; does not authorize hardware
  access under this task.
- [Task-070](Task-070.md): This PoC does not satisfy or bypass its required
  G-POC phase gate or production DCA authorization criteria.

Privileged service registration/enrollment and a physical write require a
separate operator action after implementation and independent review. The
existing device-scoped user consent does not extend to another target.

## Required Tests

- TEST-001: Host boundary: verify service files/store are protected and
  unprivileged agent UID cannot modify or impersonate the protected service.
- TEST-002: WebAuthn: successful enrolled assertion; changed plan/target/effect,
  unknown credential, invalid RP/origin, absent UV, replay and expiry fail.
- TEST-003: IPC/authority: forged or unauthenticated peer cannot enroll,
  mint, invoke execution or alter persisted state; authorized UI cannot widen
  the exact approved plan.
- TEST-004: Fault injection: cancellation, crash between durable intent and
  dispatch, uncertain response, failed readback and failed cleanup remain
  unknown/quarantined after restart and never trigger retry.
- TEST-005: End-to-end simulator: passkey-verifier flow drives only the
  synthetic KNX peer through exact desired/readback/restore/readback; record
  simulator evidence separately from hardware.
- TEST-006: macOS system registration, owner enrollment, Windows, Linux and
  physical KNX write are NOT RUN until their distinct prerequisites/actions
  have been satisfied and separately recorded.

Use pinned repository toolchains and exact reproducible commands. Preserve
reviewable evidence and fixture hashes without storing the PIN, private key,
household data or proprietary files in Git.

## Deliverables

- Minimal broker, OS service boundary, portable IPC contract, focused tests and
  operator installation/enrollment instructions in the editor repository.
- Updated Task-020/Task-152 integration records and evidence identifying
  platform, commands, revisions, test results and remaining limits.

## Out of Scope

- Installing/registering a privileged service or enrolling a production
  credential without the owner performing the OS-authenticated action.
- Any physical KNX access or write; Task-020 remains the hardware test task.
- General KNX programming, arbitrary properties/targets, DCA grants, remote
  approval, cloud services, account/key enumeration, production release,
  Windows/Linux qualification, or claiming resistance to an agent that has the
  same unrestricted administrative authority as the operator.
- Unlocking Task-028 or satisfying Task-070's broader production gate.

## Risks and Blockers

- The actual privilege relationship of the operator and agent on this Mac is
  unverified. Do not inspect credentials or assume a separate principal.
- A privileged macOS helper requires an explicit operator-authenticated
  registration/install and enrollment. Source code or a launch configuration
  alone is not a trust boundary.
- Browser passkey authentication does not provide a trusted display of KNX
  transaction details; the operator surface must display the canonical plan.
- The selected device/property's actual write permission and full reversible
  behavior remain unproven until the separately authorized Task-020 test.
- If OS ownership/IPC controls, protected display or persistence cannot be
  proven, stop with the physical dispatcher disabled.

## Completion Record

### Technical acceptance — 2026-12-29

AC-001 through AC-005 pass for the one-shot macOS service under the
documented shared-account policy. The checks below were repeated at editor
`9216f610bfd4576d631ba9d9079b84170b31a123` on macOS arm64, including
`cargo fmt --all -- --check` and
`cargo clippy --locked --offline --lib --tests -- -D warnings` in
`experiments/task153-broker`. All 113 library, two compile-fail and nine
browser tests passed. See `private/evidence/open-tasks-20261229/153.log`.
The installed-service evidence above applies to the recorded export only.
Automatic registration, other platforms and broader production use remain
unqualified. No new installation, enrollment or device operation took place.

### Earlier evidence

Independent final review of the bounded macOS prototype found evidence for
AC-001 through AC-005 under the owner's same-account policy. On macOS arm64,
`cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --lib`
passed 113 tests, the corresponding `--doc` run passed two compile-fail
tests, and `node --test experiments/task153-broker/browser_test.mjs` passed
nine tests. The library suite required a local-OS sandbox exception for
owned sockets and native UUID resolution; the initial sandbox-only attempt
failed those environment-dependent cases. The exact-source integrated build
and synthetic adapter evidence remain separately recorded above. The owner
installed, enrolled and manually started the service; automatic launchd,
Windows and Linux were not tested. No additional hardware write was performed.

This review supports the fixed macOS prototype only, without claiming
resistance to unrestricted shared-account UI interference or a reusable
production service. No maintainer approval or phase gate is implied.
Subsequent incremental statements in this completion
record are historical checkpoints.

The first source-only increment defines bounded request parsing and a configured
plan policy; its unprovisioned facade always refuses execution. Five offline
tests, formatting and Clippy passed on macOS arm64. An independent review
passed for this bounded increment. See
[the experiment](../experiments/task153-broker/README.md) and Git history for
the source and commands. A subsequent macOS increment uses kernel-reported
Unix-socket peer credentials and rejects an agent UID or unexpected principal;
eight tests and one compile-fail test passed, including real local sockets.
Distinct-principal authorization and protected provisioning remain NOT RUN.
A macOS descriptor-bound configuration inspection increment checks root
ownership, mode and native ACLs through no-follow descriptor-relative traversal;
unknown ACL types fail closed. Its focused tests include real ACLs, symlinks,
rename binding and bounded reads. Independent review passed for the bounded
source increment, not for privileged launch or installed-service integrity.
A read-only verifier now loads a public passkey record only through the fixed
descriptor-validated configuration and checks plan-bound WebAuthn assertions.
Synthetic cryptographic tests and independent review passed. Its observation
cannot authorize hardware; actual protected enrollment, durable credential
updates and the execution ledger remain unimplemented or NOT RUN.
Private enrollment staging now writes a non-active pending record using
create-new and file/directory synchronization; it neither activates a key nor
provides an operator endpoint. Seven temporary-filesystem tests passed and the
bounded increment was independently reviewed. Failure before directory sync
does not guarantee a pending file survives power loss. Protected serialization
remains required. A private activation increment now serializes readers and
writers, uses an activation fence and no-replace rename, and tests interruption
and uncertain cleanup with temporary files. It is not connected to an operator
service or actual enrollment; power-loss hardware behavior remains unverified.
A root-peer-checked connection handler now connects a verified registration to
staging and activation, and checks assertions against the fixed root record;
its unprivileged/synthetic tests and independent review passed. No listener,
protected operator client or real privileged integration was available then.
A macOS listener source now verifies a protected manifest, running-code
identity and the fixed target plan before accepting root peers. Its test suite
and independent review passed for source-only use. It is not installed, has no
trusted operator UI or KNX executor, and has not run with elevated privileges.
The listener now supports a separately provisioned non-root operator principal:
socket ACL identity is pinned and kernel peer UID/GID is checked independently.
Synthetic socket tests and independent review passed. Actual separate-account
access, installation and browser bridge remain NOT RUN.
An experimental separate-operator Safari bridge and its synthetic tests are
now available. Protected enrollment must not run until an isolated browser
profile and origin state, including absence of service workers and untrusted
extensions, are independently qualified. Actual separate-user access and
Safari enrollment remain NOT RUN; the bridge does not authorize KNX writes.
For the owner's same-account direction, assertions may use the configured
account while first enrollment requires a kernel-authenticated root peer. A
fixed-purpose enrollment relay and user-operated OS authentication path are
implemented and independently reviewed with synthetic tests; actual sudo/TTY,
root provisioning, Safari enrollment and hardware remain NOT RUN. The helper
must be included and pinned in a subsequently reviewed package before use.
A one-shot assertion record now stores the exact plan and updated public
credential before reporting a verified observation; existing records prevent
reuse. Synthetic cryptographic/filesystem tests and independent review passed.
Protected-root restart behavior and actual execution integration remain NOT RUN.
A gated offline integration now connects the persisted synthetic assertion to
the existing guard and exact exported knust adapter. The loopback peer completed
write/readback/restore/readback and teardown; altered or expired plans emitted
no UDP packets. The exact-export runner passed 108 tests, Clippy and artifact
validation; an independent reviewer reproduced the focused scenarios. Evidence
is under `private/evidence/task153-execution-integration-20261106/` (result
SHA-256 `1761dbce935f6489b78d5d59b90aaa256e21c8d3575444bde81edddc2e84bd51`).
The production qualification is deliberately unconstructible; installed host,
browser isolation, protected journal and physical write remain NOT RUN.
The execution path now also checks that its protected one-shot journal is empty
before opening the adapter. Eleven focused tests and independent review passed;
the exact-source integration passed 111 tests. Private evidence is under
`private/evidence/task153-journal-check-20261106/` (result SHA-256
`45e57ee8b7568a5d544a5c7f301a2b1a5d741a4ab01e87856c08969eae13e953`). A
positive root-owned journal and installed execution remain NOT RUN.
The exact-export runner now also builds the actual service entry point and
records its artifact hash. The 111-test run and build passed; independent review
verified the source and artifact hashes. Private evidence is in
`private/evidence/task153-service-build-20261106/` (result SHA-256
`d87c2a8a503a7b764e8352dacf62f1e722cb04bd6c1be6ff212b641e87811217`).
The normal service still discards the witness; building the binary does not
enable an execution path or prove that unreachable adapter code is retained.
The service handler now has a private, qualification-gated callback from a
durably verified assertion to the guarded adapter. Normal startup supplies no
callback and the current browser rejects guarded mode. The exact-source run
passed 114 tests and independent review reproduced focused scenarios; evidence
is in `private/evidence/task153-callback-20261106/` (result SHA-256
`1d27517b35d98bbcd99ee8c4de57853a8f54f2682a0a46d5f4e31e909e6e7c69`).
Actual host qualification, installed operation and hardware remain NOT RUN.
Following the owner's same-account direction, the exact-export service now
registers guarded execution after actual protected startup checks, a fresh
passkey assertion and durable one-use evidence. The ordinary build remains
observation-only. The exact-export run passed 125 tests; independent reviewers
checked the target restriction, UI failure reporting and source export. A fresh
Safari profile/origin remains an operator prerequisite and is not proven by
startup checks. The guarded review package SHA-256 is
`46866f0b5e3fb38c7dbb3eed7e5c4a90bd632225b911daafbc8f92aae93c79e5`;
its private inventory is under `private/evidence/task153-guarded-package-20261107/`.
At that review, installation, root provisioning, passkey enrollment and hardware
write were NOT RUN. Installation or enrollment alone cannot start a write.

On 2026-11-07 the owner installed the reviewed guarded package. Installer logs
record a successful installation at 09:06:22 UTC; all three installed helper
hashes and the disabled job hash match the reviewed package inventory. A later
repeat attempt was refused at the preinstall no-overwrite check because those
files already existed; no new partial installation was observed. Reinstallation
is not required. Protected provisioning, service startup, passkey enrollment
and the physical write remain NOT RUN.
Subsequently, the owner provisioned the protected store and attempted service
startup on 2026-11-07. Startup failed with `EndpointUnavailable` before the
listener began accepting connections: the manifest's synthetic ACL UUID did
not match macOS's native UUID for the configured account. A root-owned socket
remained; no passkey ceremony or device operation was started. Protected
journal state has not been independently inspected. The original test plan
expired on 2026-11-07; repair must preserve any existing evidence and prepare a
fresh exact plan. Do not retry startup or overwrite the store blindly.
The provisioning source now verifies the configured account's native ACL UUID
using the same descriptor-based mapping as the service and rejects synthetic
fallbacks or mismatches. Seven focused tests and independent review passed;
the root-owned store was not modified. Existing state still requires a separate
reviewed recovery and a new unexpired plan.
On 2026-11-08 the owner recovered the unused store, provisioned corrected
inputs and started the installed service. The owner confirmed the macOS passkey
dialog during enrollment, but the relay returned `Io`; protected directory
inspection showed no credential, pending registration or enrollment lock. The
exact failure stage remains INCONCLUSIVE because the installed service discards
its handler error. No assertion or physical device operation was started. The
service later stopped at its bounded lifetime and its socket remains present.
The owner's subsequent enrollment attempt returned `ServiceUnavailable`
because the bounded service had already stopped; no enrollment request reached
the service. Read-only checks found no listener and the expected stale socket.
After operator cleanup and restart, a second actual enrollment again returned
`Io` immediately after the owner's fingerprint confirmation; the protected
store still contained no enrollment files. A nonprivileged Safari diagnostic
using the same WebAuthn verifier succeeded with the owner's confirmation.
On macOS, a separate real-socket reproduction showed that accepted connections
inherit nonblocking mode and the synchronous service read returns immediately
instead of waiting for the passkey response. The source now resets accepted
streams to blocking; delayed-input and deadline regressions passed and were
independently reviewed. This strongly supports the cause, but the corrected
installed service and real enrollment remain NOT RUN.
A fixed-purpose service-upgrade helper now verifies the old and replacement
code pins, unchanged unused protected state and a non-listening socket before
preserving the old service/manifest/socket and publishing the replacement.
Seven temporary-filesystem tests and independent source review passed. Actual
root upgrade, process coordination and hardware execution remain NOT RUN; the
service must remain stopped throughout the operator-driven upgrade.
New source-only, non-secret enrollment-stage diagnostics were independently
reviewed and tested; they are not yet installed, and timeout or pre-ready errors
can still remain generic. Do not blindly retry or remove the socket.
A fixed-purpose recovery helper now checks the exact unused protected state,
an expired plan, pinned old files and a non-listening socket before atomically
moving the entire store to a no-overwrite quarantine. It deletes nothing.
Seven temporary-filesystem/socket tests and independent source review passed;
actual root recovery remains NOT RUN. The fresh plan must still be reviewed.
A fixed-purpose provisioning helper has been implemented and independently
reviewed. It creates a new protected store from validated, hash-pinned private
inputs without overwriting existing files; its temporary-filesystem tests and
additive-package policy tests passed. It is not yet installed or run, and the
actual private receipt, target, gateway and expiry must be reviewed before use.
The local development installer was rebuilt as two narrow components after
review found parent-permission and AppleDouble problems. Static inspection of
the actual package, its BOM, contents, signatures and architecture passed
independent review; five packaging tests passed. Inventory is in private
`evidence/task153-installer-repair-20261106/`. Installer execution and actual
parent-metadata preservation remain NOT RUN; this does not authorize or enable
the device write.
The package preparer also accepts the exact-export service artifact and verifies
its source snapshot, pinned dependency trees and copied binary before signing.
Ten packaging regressions and independent static package review passed. The
private inventory is in `private/evidence/task153-exact-package-20261106/`;
the reviewed package SHA-256 is
`87fc6441964d58f5e03534b88beed356e092c7d6ab8eed37b794bf7037e536f2`.
This evidence is snapshot consistency, not independent build attestation.
An uninstalled, root-gated diagnostic helper source can later exercise the
peer checks without a passkey or device operation. Its unprivileged tests and
read-only macOS ancestor preflight passed; privileged launch remains gated on
ownership, ACL, executable integrity and cleanup review.
The service, OS privilege/IPC boundary, protected
enrollment, actual adapter integration and hardware tests remain NOT RUN.
All acceptance criteria remain open; no gate is advanced.
