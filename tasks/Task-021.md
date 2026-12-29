# Task-021: Add only the selected profile memory and load-state primitives

## Subject

Add only the selected profile memory and load-state primitives

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-021 |
| Status | Done |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knust-fork / low-level management |
| Owner | Unassigned |
| Requirement references | [R-004](../docs/REQUIREMENTS.md), [R-010](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Implement the generic low-level services required by the one chosen application download profile.

## Detailed Requirements

- DR-001: Identify the needed memory/property/load-state services from the legal reference evidence and selected product.
- DR-002: Keep addresses, segment layout and ordering in the editor test input, not hard-coded for MDT in the fork.
- DR-003: Implement payload bounds, response/error validation, and documented connection/session requirements.
- DR-004: Mark destructive primitives as unavailable to casual examples; expose them only through the controlled test flow.
- DR-005: No general firmware protocol is implied.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [x] AC-001: Each required primitive has a deterministic simulator test and public typed API.
- [x] AC-002: Product-specific values occur only in private caller fixtures.
- [x] AC-003: Unsupported/ambiguous service behavior blocks the download PoC.

## Dependencies to Other Tasks

- [Task-015](Task-015.md): Audit the pinned knust fork against the PoC operations. Required predecessor behavior/evidence must be accepted.
- [Task-016](Task-016.md): Build a tiny deterministic KNX management peer simulator. Required predecessor behavior/evidence must be accepted.
- [Task-018](Task-018.md): Read and identify the reference device through KNX management. Required predecessor behavior/evidence must be accepted.
- [Task-004](Task-004.md): Register reference artifacts and the isolated test bench. Required predecessor behavior/evidence must be accepted.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Unit: encode/decode boundary vectors from verified evidence.
- TEST-002: Simulator: invalid load state, denied memory operation, partial transfer and timeout.
- TEST-003: Static: confirm no KNXPROD parser or device-profile table was added to the fork.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knust-fork / low-level management**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Offline implementation/review by default. Any stated hardware observation is separately opt-in; this task is not blanket permission for device writes or remote publication.

## Out of Scope

No product load-procedure interpreter, universal memory support, or real destructive write outside Task-027.

## Risks and Blockers

None beyond listed prerequisites. Unsupported or undocumented behavior must be recorded and must not be guessed.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

## Completion Record

### Selected offline service set, 2026-12-29

This result supersedes the earlier open service inventory below. [Task-158](Task-158.md)
established the property-based path for the fixed Glass Lite reference using
two controlled ETS recordings and a separate linked observation. The fork
implements the generic primitives. [Task-026](Task-026.md) owns plan assembly,
target checks, policy and order.

| Field | Result |
|---|---|
| Implementation and report | Done for the offline primitive set. Tasks 004, 015, 016 and 018 were Done. No phase gate applies. |
| Source | Local unpublished knust fork `aa07496bf517ad909a56acfe9fb45c914c28bc53` and `4cc15e1af93f5570fafc57676520f0441895b349` on `task/Task-021-profile-services`, based on `cff2be7d7a80097e51eb9ee498efbab3128b4c7e`. Editor evidence base `d4060d31d0e230f2e4eca907ab0ebe266300476e`. |
| Evidence | Fork `TASK021-PROFILE-SERVICES.md` at that revision, the private checks below and the earlier simulator reports |
| Technical outcome | AC-001 through AC-003 and TEST-001 through TEST-003 PASS for this scope |
| Review | Independent loopback verification and critical source review PASS. No maintainer or gate approval implied. |
| Limits | Windows, live gateway, hardware programming, real checksum verification and end-to-end download NOT RUN. No runtime editor dependency change or fork publication. |

#### Required service coverage

| Observation | Typed API and simulator evidence |
|---|---|
| Connected descriptor 0 and property queries | `ManagementSession` connect, read descriptor, read property and close. `PropertyValueRead` selects exact widths for PIDs 56, 11, 12, 78 and 14. A zero-count PID11 response fails as a remote error. It supplies no usable identity. |
| Authorization | Feature-gated `AuthorizeRequest`, `ConnectedAuthorize` and `authorize` make one caller-selected request. Invalid replies, NAK, disconnect, cancellation, timeout and replay are covered. The numeric level alone grants no operation permission. |
| Property-based load states | `LoadStateRead`, `LoadControlWrite` and `AdditionalLoadControlWrite` cover unload, start, absolute data, stack, task and complete. `ConnectedLoadControlWrite` returns the observed state. Defined intermediate and error states require explicit caller handling. |
| Checksum control | Supplement G §2.3.1 and both recordings resolve the wire choice left open by the earlier investigation. Only absolute EEPROM data accepts `with_eeprom_checksum`. All four such allocations use it. RAM data and stack have clear attributes and absent payload. Completion supplies no client checksum. |
| Verify Mode | Read Device Control, explicitly set bit 2 from the observed clear byte via `ConnectedPropertyWrite`, and require the exact echo. A mismatch stops the session. The caller must qualify the mode for the current connection. |
| Memory | `MemoryRead` and `ConnectedMemoryWrite` cover standard blocks including denial, partial effect and lost reply. `ClassicMemoryWrite` and the in-memory extended cEMI peer exercise long classic requests with matching and mismatched verification data. The 52-byte case uses cEMI length 55. |
| Basic restart and disconnect | `ConnectedBasicRestart` covers one attempt, transport acknowledgement, disconnect and retirement. An ACK supplies no proof of completed restart. |

The simulator does not establish checksum validity, RAM initialization or
device identity. The six-byte PID78 response remains distinct from the pinned
ten-byte comparison input. No generic padding, truncation or fallback is
allowed. No product layout, parser or profile table was added to the fork.
Unknown identities, rights, load transitions, ranges or route capabilities
must block execution. The connected memory path still rejects more than
12 bytes. Larger classic blocks are qualified for offline representation and
simulation only. [Task-163](Task-163.md) also excludes long-frame network
dispatch. No splitting or alternate write is inferred.

#### Reproduction and independent checks

macOS 27.2.1 arm64, Rust 1.99.1 and Python 3.14.6. Use the fork report's
exact locked offline commands. The selected runs passed 44 library tests,
25 cEMI, memory and path tests, three feature-off compile-fail checks,
16 management peer tests and 45 session tests. Formatting, focused Clippy
with warnings denied in both configurations, DPT all-target compilation
and whitespace checks passed. The sandbox denied the initial loopback bind.
The permitted rerun used only owned IPv4 loopback peers. Secure remained off.

For each Task-158 A/B recording the private caller used the checked XML
fields and memory ranges to reproduce all 18 PID5 requests and state replies,
19 memory requests and verification replies, descriptor, six property reads,
the Verify Mode write and basic restart. Each run matched 45 exchanges plus
restart, including the expected PID11 failure. Authorization was checked
separately with synthetic data. No captured key was passed to the Rust checker.
Replaying a failed identity observation offline conveys no permission to
continue a real session.

From the fork worktree with its private Cargo environment, set `E` to the
absolute private evidence directory `task021-profile-services-20261229`
and `CARGO_TARGET_DIR` to its `target-check` subdirectory.

```sh
cargo build --lib --locked --offline --no-default-features --features dpt
rustc --edition 2024 "$E/compare.rs" --extern knust="$CARGO_TARGET_DIR/debug/libknust.rlib" -L dependency="$CARGO_TARGET_DIR/debug/deps" -o "$CARGO_TARGET_DIR/compare"
python3 -I -B "$E/compare.py" "$CARGO_TARGET_DIR/compare"
git diff --check
```

The comparison initially failed to compile at the base revision with E0599
for the missing checksum selector. Both comparisons now pass. For TEST-003
review the changed Rust files and run the following from the fork root.
The search returned no matches. The editor's `python3 -B scripts/check_project_scope.py`
and `git diff --check` passed.

```sh
git diff --name-only cff2be7 HEAD
git grep -inE 'knxprod|mdt|glass[ _-]?lite|be-gtl|LdCtrl|ApplicationProgram|9bdb|d12f' -- src/protocol/{authorize,additional_load_control,cemi,mod}.rs src/transport/management_session{.rs,/authorize.rs} tests/test_management_session{.rs,/authorize.rs,/experimental_writes.rs} tests/test_classic_long_memory.rs
```

| Private input or checker | SHA-256 |
|---|---|
| Task-158 A capture | `203936870945afea3c0fa6beb1daf4225d579da64df8ef2091e7ee1d7004000a` |
| Task-158 B capture | `142bf1e5e3ce5686185b92e7fc94566bdd5d1d080b6bf87ba18fc6e993559b1d` |
| Task-158 `captured.py` | `c499a79f9c22750df12b57c9711fb75120871e759f0fa18ab83ebbcff237dc10` |
| `compare.py` | `a1f14591a2c058f98c92bc0913003ad4e8ffb94c2752224771b932911c3e0816` |
| `compare.rs` | `f547c14a228eaeb332b8e9d7e01768f638a53e54e623c8c294d9e06f52cfd3c9` |
| Application Layer v02.01.01 text | `f2467f793bfb07f470bc823911099ce2ac841a986ff6cb3bb4eac0afee763517` |
| Management Procedures v02.01.02 text | `9f7c205ad2e598aa0a2a0f3d3f06ec627353d784eb266500a6eae3e14b05715e` |
| Resources v01.10.01 text | `d4edb0c46242843cd0e4e39d1767f0d420b86a34bc3b2a00d22e07c06a81ea1a` |

Task-158 records the remaining archive, trace and Supplement G pins.

### Historical evidence before Task-158

The following observations and open questions describe the earlier revisions.

#### ETS reference observation — 2026-11-13

Simon authorized passive observation and reported that ETS completed a full
download to the selected bench device successfully. A private NIC-level
capture contains traffic involving the selected device, but the Windows
capture recorded only gateway-to-ETS IP packets. Its original ETL metadata
shows receive observations and no transmitted packets at the chosen NIC
capture point. This is incomplete reference evidence: it does not qualify
the complete load sequence or resolve the profile ambiguities below. The
observed cEMI frames include positive link-layer confirmations addressed
to the selected device, including six PropertyValue reads and 19 writes;
these confirmations are not independent application-level readbacks. Two
KNXnet/IP `0x0423` messages are tunnelling feature responses, not routing
loss indications. The original ETS requests were not captured. The private
PCAPNG SHA-256 is
`83b2d26fba26e1f37138721043eb7b74c46be9bc59f7fbe987b85293c7e124e6`;
the corresponding private metadata text SHA-256 is
`a6539ba2164e9f89203df484320ecfb7bf4f259e8060ae93545ee869480188ff`.
The capture was stopped and its temporary filter removed. No independent
download or write by OpenKNX Studio was performed in this observation.
Subsequent independently reviewed analysis identified classic MemoryWrite
confirmations with up to 52 data bytes and matching service-internal responses.
That exceeds the current standard-frame 12-byte codec limit. Task-163 covers
the generic codec; path qualification and long-frame dispatch remain separate.
An independent count also found a discrepancy in the fork's extended-frame
layout. Its correction is independently reviewed in local unpublished fork
`3ebe3d979f61c699283c1f7ac07c7de920eb2c3e`; Task-157 records its scope and
tests. This codec fix does not itself resolve the complete download profile.
The Task021 management branch and corrected codec have since been combined
and tested in local unpublished fork integration `8d827644a93d5cf548885449879742290c5d2271`;
Task-159 records the evidence and remaining limits.
The connected session's required short extended EFF=0 receive tolerance is
implemented and reviewed in local fork `1275bacee12c087dc2a6d0335aedd862c023d58e`;
Task-160 records its bounded tests. Long APDUs and download-specific
capability negotiation remain unqualified.

The subsequent coordinated Task155 live read observed mask `0705` and a
five-byte application identifier matching the selected Task154 candidate's
manufacturer, application number and version. This narrows the profile
identity uncertainty; it does not establish the exact archive, configuration,
hardware variant or fingerprint, nor resolve the load semantics below.

| Field | Initial value |
|---|---|
| Implementation / report status | In progress; generic reads, writes, allocation controls and basic restart reviewed; exact profile completeness remains unqualified |
| Source commit(s) | Local unpublished fork `776ac0545780c578801ff48221aa877014b3d5ab`, based on `fcf3af5e669eca9fc4661106c17308e1bd983499` and prior Task021 increments |
| Tests executed | Basic restart codec and 33 connected-session loopback tests, both focused Clippy configurations, feature-off doctest, formatting and diff checks PASS. Independent review repeated the restart codec and five focused loopback tests; earlier allocation and partial-effect results remain recorded below. Hardware and Windows NOT RUN |
| Evidence location | Fork `TASK021-BASIC-RESTART.md`, `TASK021-ABSOLUTE-ALLOCATION.md`, `TASK021-SIMULATOR-COMPLETENESS.md` and preceding Task021 reports at the source commits above |
| Acceptance criteria met | AC-001 supported for implemented generic reads and writes, but the complete profile-required primitive set remains unqualified; AC-002 and the local fail-closed portion of AC-003 supported by independent audit |
| Technical outcome | Typed reads and opt-in one-attempt writes reject invalid replies and retain uncertainty. Verify-mode responses are distinguished from independent readback; target ACK without Verify Mode is explicitly unverified. Feature opt-in is not operation authorization |
| Gate outcome, when applicable | Not evaluated |
| Reviewer | Independent protocol and simulator reviews PASS for the bounded increments and partial-effect test; full task acceptance remains open |

The Glass Lite candidate's declared load sequence requires absolute data,
stack and task allocation controls. Their generic codecs and opt-in
one-attempt session operations are now covered by simulator tests; checksum
attributes other than disabled remain unsupported. The caller must supply
qualified PEI/application identity and ranges. The candidate's omitted task
fields and its property-comparison representation remain unqualified. Basic
restart now implements one attempt, own disconnect and six-second retirement;
its acknowledgement is transport evidence, not proof of device restart. A
dropped session still needs caller-owned durable quarantine and wait tracking.
No System B or IP example is assumed to define
the candidate's mask `0705` procedure; physical application matching and
missing RAM payload semantics remain open.

The selected candidate uses allocation flag `0x80`. Independent source review
found that the property-based allocation specification explicitly documents
only disabled checksum control, while an enabled bit is described for a
different memory-mapped procedure restricted to another mask family. The
candidate's master data also needs qualification to resolve property versus
memory mapping. No enabled-bit behavior is inferred. The source investigation
is recorded in local unpublished fork `9d479c8d160830c84e9b54a0e8563f5a0ea5d4d5`,
`TASK021-CHECKSUM-CONTROL-INVESTIGATION.md`; it changes no protocol code.
The candidate's property 78 comparison data is ten bytes although both the
resource specification and candidate master describe a six-byte value. Its
comparison representation remains unqualified; no truncation is assumed.
