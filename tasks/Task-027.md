# Task-027: Execute and verify the minimum independent application download

## Subject

Execute and verify the minimum independent application download

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-027 |
| Status | Blocked |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knx-editor / poc/product-download hardware test |
| Owner | Unassigned |
| Requirement references | [R-001](../docs/REQUIREMENTS.md), [R-008](../docs/REQUIREMENTS.md), [R-010](../docs/REQUIREMENTS.md), [R-020](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-023](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Prove the end-to-end KNXPROD-to-device chain on the approved reference device, without ETS performing the download.

## Detailed Requirements

- DR-001: Start from a recorded different or unconfigured state, not an already matching configuration.
- DR-002: Verify the exact target/application and operator-approved plan on the selected installation, including the household line, before writing.
- DR-003: Execute solely through the knust fork; record raw outcome and postconditions without fabricated success.
- DR-004: Verify available application/load status and at least one functional effect of the changed parameter/group association.
- DR-005: Record a recovery procedure and final device state; keep ETS absent from the execution path.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [ ] AC-001: The selected device runs the compiled application/configuration and responds to the intended group binding.
- [x] AC-002: Evidence links the original KNXPROD hash, editor/fork commits and plan/image hashes.
- [x] AC-003: Failed/uncertain steps are reflected in the result and do not count as a verified download.

## Dependencies to Other Tasks

- [Task-022](Task-022.md): Record PoC B hardware read-write evidence. Required predecessor behavior/evidence must be accepted.
- [Task-026](Task-026.md): Assemble the minimum complete reference download plan. Required predecessor behavior/evidence must be accepted.
- [Task-004](Task-004.md): Register reference artifacts and the test environment. Required predecessor behavior/evidence must be accepted.
- [Task-165](Task-165.md) is required for the hardware path. The separate offline failure proof uses the accepted Task-026 simulator.
- [Task-166](Task-166.md) qualifies separate passkey verification for the replacement.
- [Task-167](Task-167.md) is required to preserve the spent property record when reviewing the replacement.
- [Task-168](Task-168.md) is required for the operator display of the replacement.
- [Task-169](Task-169.md) provides the one-use browser executable for the replacement.
- [Task-170](Task-170.md) binds the protected operation inputs to the compiled plan before review.
- [Task-171](Task-171.md) bounds each independent preflight read section and checks its closure.
- [Task-172](Task-172.md) requires a separately qualified host for the replacement.
- [Task-173](Task-173.md) provides typed passive observation for the functional test.
- [Task-174](Task-174.md) checks command and feedback evidence for the functional test.
- [Task-175](Task-175.md) checks remaining execution time before the first simulated unload.
- [Task-176](Task-176.md) derives the two local records consumed by the replacement checker.
- [Task-177](Task-177.md) builds a separately identified check-only candidate for local comparison.
- [Task-178](Task-178.md) separates the review connection from the property endpoint.
- [Task-179](Task-179.md) provides the passive command and private observation record.
- [Task-180](Task-180.md) acquires a separate read-only image after confirmed writer retirement.
- [Task-181](Task-181.md) binds the protected host checks to one operator connection.
- [Task-182](Task-182.md) measures the continuous read path independently of write approval.
- [Task-183](Task-183.md) distinguishes physical replacement proposals from rehearsals before submission.
- [Task-184](Task-184.md) provides one bounded foreground input for the device authorization request.
- [Task-185](Task-185.md) binds the continuous pre-review read to the locked device selection.
- [Task-186](Task-186.md) preserves the selected route and durable records after device review.
- [Task-187](Task-187.md) binds the continuous observation to a single live operator review and recorded device journal.
- [Task-188](Task-188.md) exercises the recorded device plan through a single protected simulated dispatch and fresh comparison.
- [Task-189](Task-189.md) requires a complete pinned writer journal for the independent After check.
- [Task-190](Task-190.md) connects one admitted device review to a foreground dispatcher with independent completion evidence.
- [Task-191](Task-191.md) supports an offline preview of the exact prepared device review.
- [Task-192](Task-192.md) provides a separate connection check for the intended operator before any live review.
- [Task-193](Task-193.md) requires separate verification of the complete device transcript before independent readback.
- [Task-194](Task-194.md) carries the checked journal to the reviewing account without sharing the protected store.
- [Task-196](Task-196.md) provides a single foreground command for the reviewed session and closed journal delivery.
- [Task-197](Task-197.md) identifies one matching host and operator tool set before any installation.
- [Task-198](Task-198.md) provides a dedicated offline helper for the protected review inputs.
- [Task-199](Task-199.md) requires the operator to reconcile the retained diagnostic socket before the next start.
- [Task-200](Task-200.md) provides a separate local installation candidate with no automatic service start.
- [Task-209](Task-209.md) checks the expired failure evidence under the operator account.
- [Task-210](Task-210.md) preserves this exact failed attempt after independent admission.
- [Task-211](Task-211.md) provides the local package for that separate recovery command.
- [Task-212](Task-212.md) measures the shared operator deadline over local HTTP in simulation.
- [Task-213](Task-213.md) compares the expired second review with its retained successful diagnostic.
- [Task-214](Task-214.md) qualifies separate preservation of that exact expired set before another placement.
- [Task-215](Task-215.md) prepares the additive local package for that single preservation helper.
- [Task-216](Task-216.md) checks the longer review budget before another device attempt.
- [Task-217](Task-217.md) prepares the separate local update for that budget.
- [Task-218](Task-218.md) qualifies offline preservation after a refused handoff.
- [Task-219](Task-219.md) supplies the separate preservation package.
- [Task-220](Task-220.md) is required before qualifying the corrected Device Control plan.
- [Task-221](Task-221.md) covers preservation after the allocation interruption.
- [Task-222](Task-222.md) checks the replacement timing in the independent reader.
- [Task-223](Task-223.md) packages the separate interruption helper.
- [Task-224](Task-224.md) prepares the host update for the stopped plan.
- [Task-225](Task-225.md) supplies compatible placement and diagnostic helpers.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Hardware authorized: full selected-profile download and observable function.
- TEST-002: Independent check: compare observed identity/configuration behavior to the planned result.
- TEST-003: Simulator negative: interruption/error produces controlled failure and no false completion.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knx-editor / poc/product-download hardware test**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Contains explicit real-device qualification or execution-path tests. Physical writes require a separately recorded human lab grant, exact target identity and recovery plan; defaults remain offline/read-only.

## Out of Scope

The household test is limited to the approved device and affected group bindings. No installation-wide rollout, firmware update, DALI integration, or broad device compatibility claim.

## Risks and Blockers

Requires actual hardware, exact product input, protocol evidence and explicit write approval. No simulated-only substitute satisfies acceptance.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

### Current decision · 2026-12-31

**Blocked pending a successful independent download and verification.**
The earlier [step 15 interruption](#interrupted-hardware-download--2026-12-31)
was followed by [manual recovery and six checks](#independent-recovery-check--2026-12-31).
The corrected plan was qualified offline. Its [approved attempt](#corrected-plan-stopped-before-dispatch--2026-12-31)
stopped before dispatch at index zero. No write or restart resulted from
that attempt. Preserve the spent records under the [new profile](Task-229.md).
Never replay an earlier operation. [Package qualification](Task-230.md)
does not authorize installation or preservation.

[AC-002 and AC-003](#corrected-review-evidence-chain--2026-12-31)
hold for the recorded attempts. AC-001 remains open. TEST-001 has
no successful hardware download, TEST-002 has no deployed test image
to verify and TEST-003 passed in simulation.

A fresh starting image, recovery check, locked
identity and separate human approval are required. After a successful
download and confirmed writer retirement, require [independent image
readback](../docs/POC-C-DOWNLOAD-PLAN.md#independent-image-readback),
current route evidence and both physical transitions with the
[passive observer](Task-179.md). ETS recovery cannot satisfy these tests.

## Completion Record

### 2026-12-29 · TEST-003 PASS in simulation

Tasks 004, 022 and 026 are Done. On macOS arm64, the original simulation
panicked on a missing first reply. Editor
`3b269674af08a9429685fe7436cb9b743a73f299` now drops all responses to one
request at a time after the peer processes it. Each of the 49 exchanges
and the restart ACK was interrupted separately. The exact failing step was
returned, further work stopped and one disconnect was issued. From the first
unload, the result requires quarantine. At step 30 the simulated device was
still Loading with the first long block present despite no observed reply.
The lost restart ACK retained the modeled retirement obligation. A wrong
expected binding failed even after all three objects loaded and restart was
acknowledged. No elapsed time, physical status or real group effect is implied.

Reproduce with the [Task-026 pins](Task-026.md#reproduction-pins) and
[commands](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) through
`sh poc/product-download/plan-proof/verify.sh`. Rust 1.99.1, local fork
`4cc15e1af93f5570fafc57676520f0441895b349`. Formatting, Clippy, 82 parser
tests including private fixtures, three peer tests, scope and whitespace
checks passed. Private logs in `private/evidence/task027-download-20261229/`
include `red2.log`, `regression.log` and `peer-final.log`. Independent review
supported this simulated result after removing raw payloads from a failure
diagnostic. All checks passed again after the fix.

TEST-001 and TEST-002 are NOT RUN. No physical acceptance criterion or gate
is claimed. The owner confirmed a direct line, the intended office light
toggle and availability of ETS restoration. The plan's example identity and
group are synthetic. Before hardware execution, qualify the long-write path,
bind the actual device and group, check the different starting state and
restore source, and implement durable execution with a fresh exact approval.
The consumed property grant cannot authorize this download.

### Transport and private preflight review

[Task-165](Task-165.md) passed its synthetic transport checks. The current
[offline proof](../docs/POC-C-DOWNLOAD-PLAN.md#connected-transport-prerequisite)
uses the new pin. Reproducing the original TEST-003 above requires editor
`3b26967` and the original Task-021 fork.

Historical evidence and the complete list of affected bindings belong in
the private operation record. Verify the actual device, intended recipients,
other affected functions and the recovery source before a physical run.

This review supplied no live identity, new operation grant or executor.
The hardware tests remain blocked. Task-028 remains closed.

### Readback comparison and selected offline rehearsal · 2026-12-29

Editor `c462bf79875cf8aa39743251e3caa7aa1ae097db`, local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, macOS 27.2.1 arm64,
Rust 1.99.1. The [current reproduction commands](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction)
passed including formatting, Clippy, 85 tests with private fixtures,
three in-memory peer tests, scope and whitespace checks. Independent
static review passed for this offline increment.

`Reviewed::compare_readback` checks identity and three load states. It
requires all five ordered spans (868 bytes). Unknown states and incomplete
or shifted spans are errors. The test separately changes every selected
byte. A matching starting state stops the peer before unload. The final
comparison uses the peer's storage, including the two table counts and
the association itself. The simulator reads unwritten cells as zeros.
Its supplied identity and memory are synthetic, with no claim about the
physical device. The plan and sparse image have separate digests. The
image uses the ASCII domain `glass_lite_sparse_image.v1`, NUL and the five
address/length/data records. Each address and length is unsigned 16-bit
big-endian. Identity and states remain separate evidence.

An additional rehearsal passed the same three tests with private inputs
and a fresh plan digest. The private input inventory, comparison results,
plan and image digests remain outside the source repository. No external
evidence parser was added as a product dependency.

The read-only fork examples were built with `--locked --offline --no-default-features --features dpt`.
All three default invocations stayed offline. The same flags with
`cargo test`, `--example readonly_connected_property --example readonly_memory_snapshot --example readonly_tunnel_capacity -- --test-threads=1`
passed 30 synthetic tests on loopback.

Physical TEST-001 and TEST-002 remain NOT RUN. An authenticated download
executor, fresh before-state, operation-specific approval, controlled
recovery and actual functional observations are still required.

### Bound replacement proposal

Editor `d311e357c051b509b365fb5ce806d93d4dfc3cfc` adds
[offline operator review](../docs/POC-C-DOWNLOAD-PLAN.md#review-of-a-temporary-replacement).
On the same macOS/Rust environment the reproduction commands passed
87 product tests and three peer tests, formatting, Clippy, scope and
whitespace checks. A redundant assignment initially failed Clippy and
was removed before the passing rerun. Logs use the `proposal-` prefix
in the private Task-027 directory. Independent static review passed.

A changed route, operation ID, binding, expiry, before-image or recovery
or effects record invalidates the comparison. A loaded matching image and
an unstable start are both rejected. The review material conveys no authority.
The Task-153 property verifier must remain unable to authorize a replacement.

### Verification boundary

[Task-166](Task-166.md) passed with a synthetic authenticator and a real
immutable proposal in a temporary test build. The installed property-only
service has no replacement capability. A live run still needs a coordinated
fresh read, an operator-verified recovery source, a protected download
dispatcher with durable one-use consumption, the actual human ceremony,
independent postconditions and an observed group effect. Neither hardware
test has passed. Task-028 remains closed.

### One-use replacement handoff · 2026-12-29

Editor `a7f6793380b859b023998213edd0c2327c5461aa`, macOS 27.2.1 arm64,
Rust 1.99.1. The [Task-166 commands](Task-166.md#technical-acceptance--2026-12-29)
now also build a non-test library in the temporary tree with the product
dependency enabled. The combined lock digest is unchanged. Only the temporary
build includes the replacement adapter. It reuses the single assertion
reservation and rejects a changed proposal, changed observations, UTC
rollback or expiration under either clock. The original property path
still emits schema 1. No public IPC was added.

The initial test command placed two filters before the harness separator.
Cargo rejected the invocation. With the corrected command, 19 combined
verifier and store tests, nine standalone verifier tests, one compile-fail
doctest and the [plan checks](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction)
(87 product tests and three simulated peer tests) passed. The preview digest
is unchanged. Formatting, Clippy, scope and diff checks passed. Independent
review identified possible private payload disclosure on a failing test.
Fixed diagnostics and reran all checks. Private logs have the `durable-`
prefix under the Task-166 and Task-027 evidence directories.

Synthetic user verification and real file operations in a private temporary
directory demonstrated that reopening after a successful write or interruption
at the durable empty reservation blocks another submission. Root storage,
installed service, live credential and physical tests were NOT RUN. The
existing property service and its consumed record remain untouched.
A fresh qualified host, durable step evidence, actual route checks, live
approval and independent verification remain necessary.

### Step evidence · 2026-12-29

Editor `f69921437f5f90ecac8f02f491ff8324d70e81c8` replaces the temporary
continuation with the [step journal](../docs/POC-C-DOWNLOAD-PLAN.md#step-journal).
Same macOS, Rust, source locks, product and fork pins as above. Repeated the
previous commands including `python3 -B experiments/task166-download-review/verify.py`
and `rustfmt --edition 2024 --check experiments/task166-download-review/*.rs`.
The temporary build, Clippy, 25 focused tests, nine standalone tests, one
compile-fail doctest, 87 product tests, three simulated peer tests, exact
preview comparison, scope and whitespace checks passed. Private logs use
the `journal-` prefix. Initial compilation issues and test directory
permissions were corrected. The test fixture now explicitly requires 0700.
Independent static review passed for this bounded proof.

The tests cover interrupted creation, links, persistence failures, invalid
ordering, cancellation during a response, clock changes, wrong memory
addresses or bytes and incomplete restart cleanup. Successful synthetic
progression through 51 attempts leaves independent checks pending. No
installed dispatcher, live assertion, route lock, raw device outcome or
physical acceptance follows from these results.

### First authorized hardware preflight · INCOMPLETE

At the revision above the owner confirmed the commissioning path was free
and the current ETS project was available for manual restoration. A single
read-only run used the three pinned Task-165 examples, without write
features. The private command was
`python3 -IB private/evidence/task027-download-20261229/read_once.py --read-once`.
Do not replay it. The private record `read-once/incomplete.json` preserves
hashes of the individual observations. No installed approval store was used.

The gateway capacity, serial, descriptor, application object and version,
target capacity, manufacturer, selected PID78 value, clear Device Control
and all three Loaded states matched. The first three spans were complete.
The fourth timed out after 17 verified blocks (204 of 364 bytes). Device
cleanup was UNKNOWN with a target disconnect, and the gateway confirmed
closure. The run stopped before the fifth span. All 210 observed bytes
matched their historical counterparts. This incomplete sample cannot be
submitted to the full comparator. No write, authorization exchange, restart
or automatic retry occurred. Physical TEST-001 and TEST-002 remain NOT RUN.

### Preflight of typed write requests · 2026-12-29

Editor `849184fb106100a2e6cfb62a55aab3e3323b853d`, same macOS, pinned
Rust, local Task-165 fork and [reproduction commands](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction).
Formatting, Clippy, 87 product tests, four in-memory peer tests, the example
preview comparison, scope and whitespace checks passed. A second private
run with the selected inputs also passed four synthetic tests. See the
`selections-` logs in the private Task-027 directory. Static review passed.

All 39 write requests are constructed before simulated unload. The same
selections are exercised against the independent peer and separately
converted to typed connected attempts. Every attempt remained
`NotDispatched`. A wrong target serial, insufficient or unknown path and
out-of-order selection were rejected. No live credentials, application
write, physical restart, installed service or second hardware sample were
used. A connected dispatcher must still bind these selections to durable
intent and actual route, time, session, authorization and mode evidence.

The [MDT hardware history](https://www.mdt.de/download/MDT_CL_BE_01_Glas_Push_Button_II_Lite.pdf)
dated 2020-12-03 identifies the housing label as a hardware revision source.
Neither that label nor the five-byte application identifier establishes a
current firmware version. The [technical manual v1.4](https://www.mdt.de/fileadmin/user_upload/user_upload/download/BE-GTLxxx-x1_MDT_TM_V14_DE.pdf)
did not establish a separate firmware read for this proof. Avoid speculative
property reads. The [KNX Association's BCU Key guidance](https://support.knx.org/hc/en-us/articles/360018474340-BCU-Key)
describes device protection during programming. An archive password only
opened an export. No current device access credential was established.

### Connected UDP rehearsal · 2026-12-29

Editor `7c736cae7750c907a802f0e0e896fd315151353e`, local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, macOS 27.2.1 arm64,
Rust 1.99.1. Used the [connected reproduction](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
and the same product and synthetic preview as above. The combined lock
SHA-256 is `87418e0fdd733df28ae19df3a870a7fa50c01f0a8a2dc5258c1cb0d15449fd22`.
The original simulator aggregate is
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`.
The separate long-frame fixture aggregate is
`c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf`.
Only `dpt` and `experimental-management-writes` were active in knust.

The sandbox denied the UDP bind. The unprivileged loopback rerun exposed
an invalid long reply from the original simulator. The earlier in-memory
test operated on decoded replies and missed that frame flag. Kept this
case as a required failure and tested a separate corrected peer.

| Synthetic case | Observed result |
|---|---|
| External gateway or existing terminal file | No connection. Existing bytes preserved. |
| Cancellation | Zero intents. No connection. |
| Wrong serial | Stopped before the synthetic key exchange. |
| Changed starting image | Stopped after ten intents, before unload. |
| Original peer | Deadline at step 30. Device close unconfirmed, gateway closed, quarantine required. |
| Corrected peer | 51 intents including 39 writes and restart. Fresh read matched five spans and three Loaded states. Both sessions closed. Quarantine retained. |

PASS for these scoped checks. The connected build and Clippy passed with
27 tests. Repeated the [Task-166 checks](Task-166.md#technical-acceptance--2026-12-29)
and [plan checks](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) with
25 offline broker tests, nine standalone tests, one compile-fail doctest,
87 product tests and four in-memory peer tests. Preview comparison,
formatting, scope and whitespace passed. Independent static review passed
after adding the separate terminal record. Private evidence in
`private/evidence/task166-download-approval-20261229/udp3.log` has SHA-256
`67d5090727a0264fa9d2e7d33463527868afe069858fb56dd9f0d3b6c4e33b97`.
The Task-166 and Task-027 regression logs use the `link-` prefix.

The simulated long-frame failure does not explain the earlier short-read
disconnect on the installation. No installed dispatcher, live operator
assertion, physical download or observed group effect was exercised.
TEST-001 and TEST-002 remain NOT RUN. Task-028 remains closed.

### Successor review · 2026-12-29

[Task-167](Task-167.md) passed for one spent property operation followed
by a fresh synthetic replacement review. The five connected cases now
exercise this path. The installed property service remains unchanged.
Before a live review, verify the protected predecessor evidence, current
target and route, recovery source and operator-visible effects. A new
qualified service and the real exact-plan ceremony are still required.

### Bound review material · 2026-12-29

Editor `758924d06e3cccc74f8fc37e1b65ef8b0f32087f`. On the same macOS arm64 host with Rust
1.99.1 and the same input and dependency pins, repeated the
[plan reproduction](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction),
[Task-166 checks](Task-166.md#technical-acceptance--2026-12-29) and
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal).
PASS for formatting, Clippy, 87 product tests, four in-memory peer tests,
29 offline verification tests, 31 in the connected build including the
offline cases, nine standalone tests and one compile-fail doctest.
Independent static review, preview comparison, scope and whitespace checks passed. The private
Task-027 and Task-166 logs use the `material-` prefix.
The SHA-256 of `material-udp.log` is
`b1328ed486d1e3a2a40045f853e81ab551f19511593935510ca2d5bf0521c8f7`.

The successor requires a typed view of both exact records. Tests reject
swapped, changed, blank, oversized or control-bearing inputs. A separate
private offline rehearsal with `./draft_check` used the selected preview,
draft review text, a synthetic starting image and a deliberately expired
example scope. It accepted the text pair and rejected swapping and expiry.
This confirms byte correspondence only. No new sample, protected display,
human assertion, installed service or device execution was tested.

### Prior property completion · 2026-12-29

Editor `6b54428e28a3c1228b0900d0448d3c8bb669c24b`. The new negative test reproduced an accepted challenge
with a missing property intent. The corrected successor checks the
[previous operation](../docs/POC-C-DOWNLOAD-PLAN.md#prior-property-journal)
before the challenge and again under the lock before recording the result.
The original property ledger stays intact.

On the same macOS arm64 host with Rust 1.99.1, repeated the
[plan checks](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) and
[broker checks](Task-166.md#technical-acceptance--2026-12-29).
The default writer passed 33 tests. The archived property writer passed
35 in the connected build, including all five synthetic UDP cases.
The test fixture supplied synthetic observations to the actual guard.
It exercised all six required files, missing, altered and extra evidence,
a changed gateway, links, permissions, size, times, activation and changes
during confirmation. A late cleanup after an on-time dispatch was accepted.
Formatting, Clippy, nine standalone tests, one compile-fail doctest, 87
product tests, four in-memory peer tests, exact preview comparison,
scope, whitespace and independent static review passed.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `history-proof.log` | `d7fe8b0c46f0b18806ec0ee97bb8f16367ff3672009d40a27cc95101ffed3a2d` |
| `history-old-udp.log` | `49c2eae8e37efb83002e0c759aca068366dbf0b75d780bcb9f579b5537864426` |

The previous hardware transcript is still owner-reported. The protected
files on the installation were not inspected. This test grants no current
device authority and does not replace the fresh before-image, service
qualification, operator review or functional test.

### Locked read before review · 2026-12-29

Editor `08f80580c2768347ce20f996c4e464d24a711704`, same local Task-165 fork, peer and product
pins, macOS arm64 and Rust 1.99.1. Repeated the Task-166 default
`python3 -B experiments/task166-download-review/verify.py` check and
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
using the [historical writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
for the latter. Formatting, Clippy, scope, whitespace and independent
static review passed after fixing an initially missing reservation for
uncertain cleanup. PASS for 35 tests with the default writer and 39 in
the connected build including the common tests.

The peer supplies only an endpoint. A separate read under the store lock
checks all 868 bytes before the synthetic challenge. A wrong serial
stopped review with confirmed closure. A silent UDP endpoint and an
abandoned reservation each prevented a new lease after unlock. Invalid
route, address, cancellation and expiry were rejected before contact.
The separate dispatch tests stopped on stale serial or changed final
byte before unload. The original peer still failed at step 30 and the
corrected peer matched after 51 intents. Both remained quarantined.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `route-fence.log` | `d8eedd21d17c4489c7905fc6f2336b4c0a48377061c70852edd7ee139c101b2e` |
| `route-fence-udp.log` | `e2fb83c01d94cb02bd14bb5306b66870f662439aa2f6e943941d41faa01a9655` |

The owner provided the digest of the spent assertion. It is stored
privately alongside the previous plan references. Local checks covered
the archived plan, installed binary signature and digest, and visible
file metadata. The protected assertion and six journal files still
require independent verification inside the trusted service. No new
device access, installation, physical approval or hardware test occurred
in this increment. TEST-001 and TEST-002 remain NOT RUN.

### Protected selection · 2026-12-29

Editor `76216678c48271023d751c23b0737e265e4255ae` adds a
[fixed selection reader](../docs/POC-C-DOWNLOAD-PLAN.md#protected-selection-for-review)
to the temporary broker. Same macOS arm64 environment, Rust 1.99.1,
Task-165 fork, product and peer pins as above. The first build of the
new tests failed on the missing selection reader. After implementation,
`python3 -B experiments/task166-download-review/verify.py` passed 37
tests. With the [historical writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer),
`python3 -B experiments/task166-download-review/verify_connected.py`
passed 41 including the common tests. Formatting, Clippy, scope, whitespace
and independent static review passed.

Synthetic files and a software credential exercised the selected proposal
through persistence. Tests rejected a changed binding, missing or changed
selection, altered prior digests, extra and duplicate keys, positional
arrays, invalid file permissions, a symlink and expired or extended
sampling windows. Removing the selection during confirmation left the
new journal directory empty. The UDP peer tests still use synthetic pins.
No installed settings, protected files or hardware were changed.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `selection-final.log` | `04eb6624e96a683487c7b026f67ef3f29b26e03def1fead8dc24198ed2ab09e8` |
| `selection-final-udp.log` | `dc591ad8117d234776dd20016febb10079e55bbdb78c66bf131150b02fbe3752` |

The [MDT Firmware Update App manual v1.0, sections 4.2 and 4.3](https://www.mdt.de/fileadmin/user_upload/APP-Firmware_Update_APP_MDT_TM_V10_DE.pdf#page=8)
describes a firmware query separate from starting an update.
The documented filters cover line, product and status. They do not
establish a single address when the line has multiple matching switches.
Check the exact scope and product support before using any such query.
No scan, firmware change or confirmation of installed firmware took place.
TEST-001 and TEST-002 remain NOT RUN.

### Operator display · 2026-12-29

[Task-168](Task-168.md) passed at editor
`2a849ee8efe6ae9203142b3f32102cbc92f6244e`. The synthetic connected path
now exercises the dedicated replacement page before dispatch. The
property browser and installed helper were unchanged. A real operator
session must still use a qualified protected channel, an exact selected
proposal and fresh device observations. Neither hardware test has run.

### One local operator connection · 2026-12-29

Editor `1c81f08ac34ff0b1343ac1e9054ea1cf2be1c9e5` adds the
[private connection](../docs/POC-C-DOWNLOAD-PLAN.md#operator-connection-in-the-connected-rehearsal)
to the temporary connected build. The [Task-168](Task-168.md) environment,
product, fork and peer pins are unchanged. The new test initially failed
to compile with missing channel modules. A full socket close during the
first fault test stopped processing before persistence. A separate trailing
byte case reported an I/O error before reaching the intended check. Kept
the read half open in that case and moved the test-only receipt interruption
to immediately after persistence.

PASS for `python3 -B experiments/task166-download-review/verify_connected.py`
with the [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and [connected environment](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal).
All 45 tests passed, including five simulated ceremonies over macOS Unix
sockets. The two channel tests also passed ten consecutive runs of the
same generated test executable with
`root_passkey::tests::replacement_channel_ --test-threads=1`.
Formatting, Clippy, scope, whitespace and independent static review passed.

Unexpected peers, a property command, a target override, duplicate or
invalid requests and trailing data were rejected. Injected failure sending
the receipt left the assertion and initial journal intact, blocked a new
lease and returned no executable journal. The two peers ran unprivileged.
The tests checked rejection by the normal privilege checks separately.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `channel-half.log` | `b6da99a4e63961fb72c58d1a6a470f731749a2ec50b512cb5dca93bd9bfe575c` |
| `channel-repeat.log` | `1995c9c37c0b64a5515bc85d59d6c17a13264cad6853a0f55920ace63b51f26c` |

The installed property service was neither contacted nor changed. No
privileged replacement host, real operator session, physical application
download or functional test was run. The hardware criteria remain open.

### Installed firmware in the operator proposal · 2026-12-29

DR-002, editor `b769a3eb480a92d724fa6ab2f0163b41eb44f9a2`, same platform, product,
toolchain, connected fork and peer inputs as [Task-168](Task-168.md).
The [private proposal](../docs/POC-C-DOWNLOAD-PLAN.md#review-of-a-temporary-replacement)
now includes the installed version and digest of a separate source record.
The browser rejects a legacy proposal, duplicate or malformed version line
and zero digest. The Rust verifier rejected a changed version or evidence
digest and consumed the pending challenge in either case. No test fixture
establishes what is installed on the physical device.

Initially the proposal test failed to compile on the absent fields and
four simulated browser negatives failed. With `CARGO_INCREMENTAL=0` the
[product checks](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) passed
87 tests and four in-memory peer cases. The preview matched the previous
one byte for byte. PASS for
`node --test experiments/task166-download-review/review_test.mjs`
(52 simulated page tests) and
`python3 -B experiments/task166-download-review/verify.py` (40 tests).
The sandbox denied socket access in three cases and the peer did not
report readiness in a fourth. Repeating
`python3 -B experiments/task166-download-review/verify_connected.py`
with [the archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and local socket access passed all 46 tests, including the common cases.
Formatting, Clippy, scope, whitespace and independent static review passed.

Private logs under `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `firmware-dom.log` | `828f958c8149874dcb66062f2b66a930384d6d4877de8d6f8cf4e76b737870e7` |
| `firmware-product.log` | `6ae9801251f76b5b39a2aff3136afb99ba62ca9d9dc9b7c5b6175b7b6700e9f5` |
| `firmware-proof.log` | `1c58ead304d2c7fd423ced090b0cdc81649c3294b6d486cf18c6ef9ebfbd867f` |
| `firmware-local.log` | `85a50458561969261c2dced3333cf70862d77339d384869ed572eccbaf557ac1` |

The [MDT Update Tool guide, November 2020, pp. 2 and 7](https://www.mdt.de/download/MDT_LSG_Update_MDT_Produkte_mittels_DCA_App.pdf#page=7)
(SHA-256 `739026b1fb906a0d2888ea576cb60b9f957917c573057f8a70a1fb80e7321891`)
lists the Glass Push Button Light family from R1.1. Its example DCA
version 3.9 shows the firmware in the device separately from the latest
available version. Treat opening that view as possible device contact.
The update action is outside this task.

PASS for `python3 -B scripts/check_reference_inputs.py --require firmware-dca firmware-image`.
Static ZIP inspection of the [registered package](../docs/REFERENCE-INPUTS.md#firmware-input-registration-follow-up)
found `M-0083_A-0090-13-0000` in `AddInManifest.xml` (SHA-256
`1d82d3c55d5bc39a8f1583f75d43cb34a879927af05437f9e7eb2ff606327b40`).
The suffix differs from D12F and 9BDB. No wildcard semantics or runtime
compatibility were assumed. The two R19 archive names for BE-GTL4T.01
cannot identify installed firmware. The registered standalone image
belongs to another product.

No original vendor code, real credential, installed service or hardware
was exercised in this increment. The complete starting sample, verified
firmware and device access settings, protected service and human approval
are outstanding. TEST-001 and TEST-002 remain NOT RUN.

### Complete read-only starting sample · 2026-12-29

DR-001 observation PASS. The owner confirmed line availability for the
selected target. Editor `1d75e3f610791eff862ec31f908fa8207f7dca23`,
fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, macOS 27.2.1 arm64,
Rust 1.99.1 and the [same product input](Task-168.md#technical-acceptance--2026-12-29).
Verified the three read-only fork binaries, wrapper, ranges and comparator
against the private pins. From `private/evidence/task027-download-20261229/`
the one-time command was `python3 -IB read_short.py --one-short-sample`.
Do not replay that command. The new run started at
`2026-12-29T12:08:39.829568+00:00` and finished at
`2026-12-29T12:09:13.943530+00:00`. It reused no earlier sample bytes.

The gateway capacity, target descriptor, serial, manufacturer, application,
target capacity and PID78 matched. Device Control was clear. All three
objects were Loaded. The five selected spans were read in 13 independent
sections of up to 96 bytes each. All 23 gateway sessions reported remote
closure and all 22 device sessions reported local network confirmation.
No device authorization, configuration write or restart was attempted.

`python3 -IB review_short.py` verified order, identities, ranges and closure
evidence and produced a private receipt. The Rust comparison returned
`DifferentBefore` for all 868 bytes considered together. For an independent
offline comparison, rebuilt the comparator from `compare_start.rs` against
the current product library built with
`cargo build --manifest-path poc/product-download/Cargo.toml --lib --locked --offline --no-default-features --message-format=json`
from the editor root. `python3 -IB compare_short_history.py` reproduced
the plan and both image digests. All 868 sampled bytes matched their
positions in the pinned Task-158 historical trace.

| Private evidence | SHA-256 |
|---|---|
| `short-pins.json` | `2944bbe5d0af1c1f396cbaeb4652ad802a0e79287d6c892e0731659e974b2242` |
| `read-short/sequential-before.json` | `ce4f42c717789248f7137707e36301e9307fd91eb7b267609752489a0b20f48f` |
| `compare_short_history.py` | `c14c4a3b78df5861ccfe55053913dd0a9cc202c28c2e109f4f4c4792aa527cbc` |

These sequential observations cannot prove atomicity, long-session
reliability, firmware, write access or restoration. Fresh route and
identity checks, starting image comparison, firmware and access evidence,
the qualified service and a new human approval remain necessary before
dispatch. The first incomplete run remains separate. Physical download
and independent functional verification (TEST-001 and TEST-002) remain
NOT RUN.

### Operator-provided ETS session · 2026-12-29

DR-002 partial evidence at editor `22f842bb296bfb41d31480043e5bc7cf3c21ce7e`.
In the household project, ETS6 Home 6.4.1 build 8718 showed a completed
MDT Firmware Update 1.3.0.5 table. The selected address and product
matched. The connection was OK and the installed version was current
with no update selected for that device. Transcribed the exact version
string from the installed version column. The row did not include a
serial or exact query time. Keep the observation separate from the
earlier independent read and recheck identity before any dispatch.

The project details showed a blank BCU field and the action to set a
key. This indicates [no key assigned in the current project](https://support.knx.org/hc/en-us/articles/360022130119-BCU-Key-Detailed).
It does not prove device access level. No password or key was entered.
No scan, firmware update or programming operation was initiated.

PASS for an offline rehearsal against the preceding 868-byte sample.
Used the same toolchain and library build as above, with Cargo's JSON
output saved as `read-short/fw-build.jsonl` in the private evidence
directory. There, `python3 -IB check_ets_observation.py` rebuilt
`firmware_draft.rs` and checked the exact version and evidence digest
in the proposal. A shortened version, changed digest, swapped review
texts and expired scope were rejected. The first build failed because
the digest array did not implement hexadecimal formatting. The final
test compares against an independently recorded literal digest.

Private reproduction sources, SHA-256

| File | Digest |
|---|---|
| `firmware_draft.rs` | `a415a569429ffdb3aef0f192e0c5c77d9637523ae6dfec71fef3df7b26b23389` |
| `check_ets_observation.py` | `7e37ee6b2e1dc9eaef15e4d44ba091fe99ade15e79faf0a8e32c77fae13546d8` |

The two observations remain private. The rehearsal used a synthetic
gateway and an expired operation. It conferred no authority. The
protected execution service, fresh checks, one-use operator approval,
physical download and functional verification remain outstanding.

### Local operator client · 2026-12-29

[Task-169](Task-169.md#technical-acceptance--2026-12-29) passed at
`61db9ab9e21177b953525b9b252c2e6d702a05ba` for the standalone client and
temporary peers. The installed property service was unchanged. The
qualified replacement service, actual operator session and physical
tests remain outstanding.

### Plan reconstruction · 2026-12-29

[Task-170](Task-170.md#technical-acceptance--2026-12-29) passed for the
temporary reader at `2ae10debaf7bc025760e1921dfd7a239a79a3668`. The next
review needs a schema 2 selection, matching protected product and
material, and a fresh independent read. No new live selection, service
or approval was created.

### Private reconstruction with the selected observations · 2026-12-29

PASS for offline correspondence at editor
`2ae10debaf7bc025760e1921dfd7a239a79a3668`. On the Task-170 platform
with its registered archive and cache, ran
`python3 -IB verify_material_fixture.py` in the private Task-027 evidence
directory. The harness exported that exact source and changed only the
temporary test target, test inputs and test selection. It used a
documentation-only gateway, a software predecessor on that synthetic
route and an expired replacement scope. The real predecessor was
neither read nor verified.

The 13 recorded sections matched the historical observation. The
protected reader reproduced the independently formatted private
proposal, preview, both image digests, firmware observation digest and
literal effects and recovery drafts. Expiry was enforced and the
replacement directory remained empty. No replacement challenge, live
device access, service activation or recovery action occurred. This
does not establish a current sample or an approved recovery revision.

| Private reproduction file | SHA-256 |
|---|---|
| `material_fixture.rs` | `aca42f38cc28704fff01f0293ef1f6782690790d3994ccded9510bb64fb5fd58` |
| `verify_material_fixture.py` | `58e9aed3e9cd6f2a607a5a4bebefcaaea9f13e819e80056b63cdecc670bc8134` |

### Short sessions in the protected rehearsal · 2026-12-29

[Task-171](Task-171.md#technical-acceptance--2026-12-29) passed at
`a963c38449b06dbca75f9466b1312f3eb2f6e9fb` on loopback. One lock and
sampling fence cover all 13 sections. The longer comparison in the
programming session and the independent postcheck still require
physical timing evidence. No physical session was opened.

### Replacement checker and operator connection · 2026-12-29

[Task-172](Task-172.md#technical-acceptance--2026-12-29) passed the
check-only and loopback tests at `e19ced7c6d33a809c41d7e3bcefaa408fac0b02b`. The existing service remains
unchanged. Neither the installed checks nor a physical download ran.

### Functional test inputs · 2026-12-29

Historical routing only, reviewed at editor `8a9a773eec4b287cce3d5584c7f472272a08f4b7` on macOS arm64.
A read-only check of the pinned August export matched the selected
device serial. Both selected groups and their linked objects used the
one-bit switch type without Data Secure. One recipient of the command
was also the sole configured transmitter on the separate feedback group.
An additional sender could issue the command. Destination and value
alone therefore cannot attribute a test to the selected button.

Retain the expected source for each group privately. Verify the current
routing before the physical test. A toggle without feedback can repeat
the initial state. Observe a transition in each direction, correlated
with separate presses and the physical load. Reject unrelated senders,
ambiguous ordering or incomplete observation. Indicated source addresses
remain unauthenticated. This evidence does not establish current routing,
an actual press, a download or a physical effect.

Private reproduction in `private/evidence/task027-download-20261229/`
used `ets-reader/bin/python -IB inspect_function_route.py` with
xknxproject 3.12.1 and terminal input. The source digest matched before
and after parsing. The collector creates a new private receipt exclusively.
Use `python3 -IB verify_function_route.py` to replay the recorded case
without the archive. The receipt passed and ten changed cases failed.

| Private file | SHA-256 |
|---|---|
| `inspect_function_route.py` | `52e5227e612943777be4818d5567474a09e6f18b70e031424279719a32deb574` |
| `historical_function_route.json` | `1e061f677ef07ecac40ae395c61b7bc4e08af32990021b29d7056239ceed6bd3` |
| `verify_function_route.py` | `4b3a833d595c0451d71a728870f66ff2ed95a0c7a74ff98cdfec67cd18bd8096` |

### Passive receiver pin · 2026-12-29

[Task-173](Task-173.md#technical-acceptance--2026-12-29) supplies
local fork `7c444cb48a1960e967adb744180db5b35d0ea2ee` for passive
observation only. No physical observation ran. The execution fork and
plan digest are unchanged.

### Functional observation policy · 2026-12-29

[Task-174](Task-174.md#technical-acceptance--2026-12-29) passed
offline and with a local peer at `4c2ace151572429bf589d0f1d4abef3728af6972`. Use the
[functional procedure](../docs/POC-C-DOWNLOAD-PLAN.md#functional-switch-observation)
for the comparison. No physical function was tested.

### Time before a possible unload · 2026-12-29

[Task-175](Task-175.md) passed simulated admission, loss of time during
persistence, independent verification and expiry at terminal filing.
The more-than-76-second minimum applies only to the local peer. Physical
timing, access level and a current operator-approved operation remain
unverified. The earlier sectional sample cannot establish these bounds.

### Previous service manifest prediction · 2026-12-29

An unprivileged offline replay used the original upgrade encoder from
editor `f4a9f13cc9f6b98e82bb8510cbb6d353e41adf51`. The archived
pre-upgrade manifest and plan matched the
[upgrade receipt](../docs/POC-B-DEVICE-MANAGEMENT.md) and predecessor
pins. The current installed file still matched the receipt's executable
digest. The original Rust transformation and an independent rendering
predicted the same replacement manifest bytes. Passing the upgraded
bytes as the predecessor or changing the expected operator was rejected.

Run `python3 -IB private/evidence/task027-download-20261229/replay_manifest.py`
with the provisioned offline environment. The script runs only
`cargo test --locked --offline --lib -- --exact service_upgrade::task027_manifest_replay`
in a temporary source copy. macOS arm64 and Rust 1.99.1. Private script
SHA-256 `c5460693c4f3a00dd57a266219e208b194db3ee9489f75164268a0fc2f1ababf`.
Private log `replay-manifest-1.log` SHA-256
`744a028779d7c6165cf434c77ff2c9f77c3fcb67d69d0d41a174eb51375bdcfb`.
The predicted digest is only a candidate for comparison. The protected
file and running process were not inspected. No helper or device ran.

### Candidate preparation · 2026-12-29

[Task-176](Task-176.md) confirmed the two candidate files with the
full historical baseline, firmware evidence and private operator texts
on a documentation route. Both matched independently rendered bytes.
The comparison supplied a synthetic code identity. A previously observed
baseline still needs fresh confirmation. No candidate was installed or
authorized.

### Check-only helper candidate · 2026-12-29

[Task-177](Task-177.md) repeated the disposable preparation trial with
the actual code identity of a staged checker. Strict signature checks
and exact file comparisons passed. The local build is uninstalled.
Actual protected inputs, running code identity and the physical
operation remain unverified.

### Independent review endpoint · 2026-12-29

[Task-178](Task-178.md) separates the browser's fixed replacement socket
from the property service. The same-account temporary listener admitted
one operator under the selected lease. A separate decoy property listener
remained untouched. The fixed installed replacement endpoint is still
unavailable. No client connected to an installed service.

### Passive observation recorder · 2026-12-29

[Task-179](Task-179.md) adds the standalone opt-in recorder and
demonstrates interruption, missing feedback and uncertain closure
through the command. Evidence from the household still requires the
approved download, fresh readback and verified route, actual button
presses and independent physical load observations.

### Independent image readback · 2026-12-29

[Task-180](Task-180.md) at `ba9bfd2e5dbda83283a1acf3fcaa0aee0983db72` compared a matching synthetic
image and a one-byte difference. The selected historical plan also
passed offline reconstruction. Neither exercise is an observation
after a physical operation. TEST-001 and TEST-002 remain NOT RUN.

### Protected operator admission · 2026-12-29

[Task-181](Task-181.md) at `7386bfc76aa7124743fd68e59aa1b7bb5d58770d` connects the installed input
checks to the one-use operator endpoint in the non-test library.
The command that checks the inputs cannot activate it. Owned socket
tests passed. There is no installed replacement listener or evidence
of a cross-account connection yet.

### Continuous measurement command · 2026-12-29

[Task-182](Task-182.md) at `c2ca15955d55c5c5ffaae03d80f5c9bcb0b363c8` provides an independent,
read-only measurement of the continuous session with the expected
historical Before digest. Simulated images and interruptions passed
on loopback. This does not qualify device access or write timing.

### Continuous Before on hardware · 2026-12-29

PASS for one read-only measurement. The operator confirmed the direct
line, exclusive commissioning and selected device. On macOS 27.2.1
arm64 with Rust 1.99.1 and Python 3.14.6, the private wrapper checked
the route, device profile, firmware observation, earlier sectional
receipt and its 23 files, plan and [Task-182 reader](Task-182.md).
Editor `c2ca15955d55c5c5ffaae03d80f5c9bcb0b363c8`, fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` with only `dpt`.
The product archive SHA-256 was
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.

From `private/evidence/task027-download-20261229/`, the historical
invocations were `python3 -IB measure_window.py --offline` and once
`python3 -IB measure_window.py --one-continuous-read a1dedb310dd842f2b974366e002877023cc7ed85ecd5137299e01df106b2f63f`.
The selection has expired. Use only `python3 -IB check_one_continuous.py`
to recheck this evidence offline. It passed the digest, chronology,
scope, process outcome, comparison and terminal flag checks.

The process ran from 14:53:35.478380 to 14:53:48.458128 UTC. In a
single session the device returned all 76 memory reads across five
spans of 1, 2, 3, 364 and 498 bytes. Memory reads started 2,600 ms
after the reader started and finished at 12,491 ms. The slowest
successful request was a property read at 186 ms. Device and gateway
closure were confirmed at the end of the 12,533 ms measurement.
The 868-byte sparse image matched the sectional Before digest and
differed from the planned image. The reader made no authorization
attempt and issued no write or restart. This observation cannot
predict the duration of a future session or qualify the write budget.
A fresh comparison under the execution lease remains mandatory.

| Private evidence | SHA-256 |
|---|---|
| Wrapper | `e0985d2f4040016a55a051d04e2cf731c9b076ae0dc6ce964e964c4cc66bae54` |
| Offline check | `8c87d28440029bd969941845596b5258a9ed0033e2f57e3deadfc406afb943ad` |
| Reader | `47eaa31cd61f801a9541ccd2c214501a63cee47b7abe316c74cebdbe51ac02f7` |
| `continuous-before-1/attempt.json` | `899153d1cba22e3e4710e1bfdde3a05c0d3df6797ee36dce6ebaf647334f4052` |
| `continuous-before-1/switch-readback.jsonl` | `8e0025beb537d82eeb3ef3c094c9352c3b2ae56c7836af7497480779ad681601` |
| `continuous-before-1/outcome.json` | `b177ce1aa49498db623ee99a24c36b32a5c0c52bc1dde4e73eefa1cb4c091183` |

### Separate device review · 2026-12-29

[Task-183](Task-183.md) at `54115a892e2386d4e36c3cea179af934fdc6113e` binds the device purpose and
the 54 rendered steps to a distinct proposal, credential challenge,
stored assertion and journal. A rehearsal cannot substitute. The
software-authenticator tests provide no live operator approval.
A protected input for one device authorization, a qualified driver
and a real installed test remain outstanding.

### One-shot foreground input · 2026-12-29

[Task-184](Task-184.md) at `d2e7840fdb2cd4b8fe50b8eb1e8437beadc923ef` provides a bounded
terminal input for one typed request. Nine input tests and four
independent foreground cases passed on synthetic local PTYs.
The input is separate from the exact-plan passkey. No service used it
to contact a device. The device key and access level remain unknown.

### Locked continuous observation · 2026-12-29

[Task-185](Task-185.md) at `51176045dd862781bc4fe3ee04ff7f2d66311758` binds one continuous
read-only observation to the admitted operator and protected selection.
The private local peer confirmed rejection of identity, profile and
image changes, a matching starting image and ambiguous closure.
The uninstalled library retained the original lock. These tests made
no new hardware observation and yielded no credential or approval.

### Protected device journal · 2026-12-29

[Task-186](Task-186.md) at `c52b81ae9e769fe48bf9f0b0042cb7dbdcdcbc8b` keeps the locked route,
selected inputs and durable evidence bound through the device journal.
The supplied outcomes reached independent postconditions pending.
A changed host, lock, selection or evidence stopped the synthetic
operation. The software credential and generated journal convey
no authority for the selected installation.

### Single protected review · 2026-12-29

[Task-187](Task-187.md) at `89bdfb411af6a90ef84924003525d81b7ccac27d` now carries the observed
device proposal through one local passkey exchange and recording
receipt. The retained journal has the original lease and deadlines.
The test used a software credential. Delivery failure, expiry and
cancellation blocked the handoff. A recorded review alone supplies
neither a device key nor permission to reuse an earlier review.

### Recorded device rehearsal · 2026-12-29

[Task-188](Task-188.md) at `7c63404540980c7bf61957bcff5826cbfa20f12e` exercised the recorded device
plan through confirmed retirement and complete readback on a local
peer. The simulator used the exact retained steps, a software passkey
and one synthetic authorization. Profile and image changes at the same
endpoint were refused before the first unload. A missing memory echo
left the operation uncertain. Both the test route and timing limits
are specific to the simulation. No household change was made.

### Independent reader handoff · 2026-12-29

[Task-189](Task-189.md) at `0025a625cf3ba4448f27d6aea48bb68cf1220af4` linked a complete protected
loopback journal to 13 new independent sections on the same peer.
The two negative transfers rejected an expired filing and an uncertain
close. A rehearsal cannot be used as a receipt on the household route.
A real run still needs a dedicated producer, a separately verified
reference for its closed journal and the physical observations above.

### Protected foreground dispatcher · 2026-12-29

[Task-190](Task-190.md) at `d6f61c14dcb304392638931dbef241cca003cd5e` compiled the admission-to-dispatch
path as a library and exercised it on local peers. A slow current
Before raises the operating reserves. At the earlier 12.533-second
duration at most 11.467 seconds would remain for all other pre-dispatch
work, including review and input. The earlier submission deadline is
enforced on the client and service. These are refusal limits only.
An installed host, cross-account checks, current access and physical
timing remain unqualified. No device credentials were supplied.

### Offline preview of the exact review · 2026-12-29

[Task-191](Task-191.md) at `e68a5a21a9f85da30f0bd9926015b32f87727a48` allows the operator to inspect
the full prepared proposal, effects and recovery before opening the
limited live session. The private trial matched all 54 steps and the
original five files. Its route and executable pins were synthetic.
The preview provides no assertion or extra time. Installation, live
access, device checks and recovery remain unverified.

### Foreground connection check · 2026-12-29

[Task-192](Task-192.md) at `52d2ea82d5fa1c757e2ab80bf58ee29e6d99c249` added a dedicated diagnostic
that can test the operator connection without a review or device
read. Disposable same-account sockets passed. The installed host
and actual root-to-operator connection remain unqualified. A
diagnostic and any later review each require a new socket under the
protected lease. Never reuse or automatically remove a retained name.

### Device writer record check · 2026-12-29

[Task-193](Task-193.md) at `9cbbec45e4e8108b27ccea539f82627d07e7075c` verifies the full writer
record, its timing and the different Before image against separate
references. The offline device-format test used synthetic data.
Only a local rehearsal produced the handoff tested with a live peer
process. No physical After, owner interaction, functional transition
or recovery is established. Use only a reference released independently
after an actual qualified writer run.

### Operator copy of the closed journal · 2026-12-29

[Task-194](Task-194.md) at `6d4093d9822d65ade89f5b0751391fb9b8ac3790` transfers one verified
journal on the same authenticated stream to a fresh private file.
The independent reader consumed that copy in a local rehearsal.
Reconcile any one-sided failure before continuing. A foreground
activation command, installation, cross-account qualification and a
physical run are still outstanding.

### One-use foreground command · 2026-12-29

[Task-196](Task-196.md) at `243fe273eda47db9c99ef9e977242cbbb6e04564` connects one
foreground host to the protected review and journal transfer. The
simulated comparison passed. An identified installed host, correlated
diagnostic and reconciled endpoint, protected inputs, timing, operator
review, real device result and functional evidence remain outstanding.
At the 12.533 s observation, subtracting the 2 s transfer allowance
and 96 s minimum dispatch reserve from 120 s leaves at most 9.467 s
for all other work including admission, review and terminal input.
That upper bound does not qualify real operator timing.

### Identified local tools · 2026-12-29

[Task-197](Task-197.md) verified four local tools from
`0c4f4b13fd46f06e66ca767ee6a8e393886f0312` using stager
`0586739ac496a37253267fd3e1ff48f64019f2fd`. The actual signed preparation command
matched the 54-step preview against private historical inputs with a
synthetic route. The identified host still needs an additive reviewed
installation, protected input placement and a cross-account check
followed by explicit reconciliation of the retained socket. No
physical action or approval was attempted.

### Protected review placement · 2026-12-29

[Task-198](Task-198.md) at `fcb56139275b33250d981e8308994d2fa9cb484a` verified the offline
six-file check and publication into a disposable store. A separate
historical trial reproduced the 54-step preview with the Task-197
tools and a synthetic route. The protected installation has not
changed. An additive installation, authorized placement, two-sided
connection observation and explicit preservation of its closed socket
are still required. No assertion, device access or functional result
was obtained.

### Explicit preservation of a closed diagnostic socket · 2026-12-29

[Task-199](Task-199.md) at `40297edbe338e6837f75ead30c9681aa008153ad` verified pairing, lease
rechecks and a no-replace rename of the closed diagnostic socket
in temporary macOS stores. The original socket inode remained
available and the listener name accepted a fresh local bind. This
does not establish a successful installed diagnostic. A person must
compare both successful command results with the same reviewed
proposal. Packaging, authorized installation and placement,
cross-account evidence and the physical experiment remain open.

### Local installation candidate · 2026-12-29

[Task-200](Task-200.md) at `1f96bc958347f616c1edae6dade64cd5c0373863` checked an additive,
unsigned review package with the unchanged foreground host and
two offline maintenance commands. The observed file destinations
were absent before installation. This does not prove an installed
host or access to the protected operator store. Follow the
[review procedure](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-and-reopen-the-local-installation-package).
Owner installation, installed checks, fresh data selection, placement,
cross-account and timing evidence, the physical approval and both
hardware tests remain open.

### Owner installation and static checks · 2026-12-29

The owner explicitly approved the Task-200 product with SHA-256
`ac72c4f6a365b0d0fcb7adf8ec412dc21a753603715f26b719f0a0e0a1e9f8b1`
and reported completing the installation personally. Before handoff
the ordinary account ran the [exact inventory check](Task-200.md#technical-acceptance--2026-12-29)
again, verified the parent metadata and absence of all three targets,
and rehashed the product. The operator installation is separate from
the preparer's completed offline acceptance.

At 21:29:04 UTC a non-root observer checked
`org.openknxstudio.operator.development.replacement` using
`pkgutil --pkg-info` and `pkgutil --files`. Its version 0.0.0 receipt
recorded 21:28:29 UTC and only the three expected helper leaves.
`/bin/ls -ldne`, Python `lstat` and SHA-256, `codesign --verify --strict`,
`codesign --display --verbose=4 --entitlements -`, `lipo -archs` and
`otool -L` confirmed each fixed arm64 image. All had one link,
root/wheel ownership and mode 0755. All three SHA-256 values and
CDHashes matched the retained Task-200 inventory. File identities and
SHA-256 values were checked before and after code inspection.
No entitlements were returned. Each linked only
four system libraries. The helper directory retained mode 01755.
The other two checked parent modes remained 0755. All three directories
were root/wheel with no listed ACL entries.

The private Task-166 logs are `200-ready.log`
(`bf77de9b20403f4d109a5ea0a10f75ad3ed6dba677f630f203a1ada108c07eeb`)
and `200-installed.log`
(`b3d97b69eb845c7ccd5c86f7f24a503f7eec302061f740784f00c3b5d6584ae9`).
The checks ran no installed program and accessed no protected material
or device. Placement, installed execution, operator admission, timing,
fresh physical evidence and authorization remain open.

### Installed operator check on disposable review files · 2026-12-29

PASS for a local, non-root inspection at editor
`2b1fb771b3d6cddea481c16e76966d0263bc4a6f`.
The owner-installed placement command from Task-200 accepted two
new disposable sets with `--check-review-files`. The other
installed programs were never launched. Both receipts reported
`published=false`. No protected store access, session, assertion,
device authorization or KNX traffic occurred.

Each run verified the retained Task-197 inventory and installed code
identities. The 13 prior reads reproduced 868 bytes and their comparison
digests. The retained Task-182 continuous receipt independently matched
the same observed and planned digests. Each run used the selected
device, route, installed firmware observation, effects and recovery
texts with a fresh random 16-byte operation ID and a three-minute local
document expiry. The Task-197 preparer generated the selection and host
records and the static preview. The independent comparison checked all
54 steps and six files, their order, UID binding and metadata, preview
fields, content policy and HTML digest. The installed command took
1.358 and 1.133 seconds respectively in these checks. These are offline
inspection times outside the timed review. Neither run established the
current physical state, a bound on preparation time or live admission.

On the second disposable set, changing one hex digit in the HTML
proposal digest, host code identity or material plan digest separately
caused exit 1 with `Source`, no receipt and unchanged input files. Both
sets were discarded. Neither is a candidate for placement. A real
candidate needs a fresh preparation and independent comparison.

From the private Task-027 evidence directory, with the same pinned
toolchain and private product input as Task-197, run
`python3 -IB installed_review.py --inspect-offline` and
`python3 -IB installed_review_denial.py --inspect-offline`. The scripts
also call `check_one_continuous.py` and `trial197b_prepare.py`. This
is a private reproduction record. No local input or actual address is
part of the source tree.

| File | SHA-256 |
|---|---|
| `installed_review.py` | `395689f8ae89bb931a6401404b3193dbf8d1bbcb912d402bbd09cc00f0420684` |
| `installed_review_run1.log` | `33489f4d4942e8338d539d9a5aaf8ec693ec33ac119cb892f3fdbd8481ba42b9` |
| `installed_review_denial.py` | `6081b6811724e08152a7fb340c3010115fd58b5b19ccc514cf9cfde49ece5f91` |
| `installed_review_denial.log` | `991e3ea7bd3f55e2fc119299efa884573f3c157a9e645da65222f70c29ded101` |
| `check_one_continuous.py` | `8c87d28440029bd969941845596b5258a9ed0033e2f57e3deadfc406afb943ad` |
| `trial197b_prepare.py` | `49f9be344a46f79e41a1284cea18f6e537c9264e4fb6bc6f96276c47c6b4ce04` |

### Operator delay rehearsal — 2026-12-29

[Task-203](Task-203.md) (`c9ad645a2e470fbfc8288777d4784d01bab1fc98`) includes the
two-second delivery reserve in the measured scenario. A 12.533 s
Before leaves at most 9.467 s for the remaining review and input work
before the 96 s dispatch reserve. Two local runs refused late simulated
responses after confirmation without recording a write intent. No live
operator, device or bus participated. Keep the run blocked until the
operator can perform the complete review without rushing and the other
prerequisites are met.

### Stored feedback source comparison · 2026-12-29

Read-only comparison at editor `a29d30553c9cd573286caa54d9792569dd9d1b23`.
The Home Assistant KNX project was last modified in April 2026.
The two selected group definitions, DPT 1.001, Data Secure flags,
object sizes, numbers, link destinations, addresses and communication
flags agreed with the pinned August projection. Neither copy establishes
the current ETS project or the current device configuration.

For the 72-hour UTC interval in the private record, use
`get_project_info`, `describe_group_address` for each selected group,
then `query_telegrams` on both destinations in ascending order.
Repeat the same time filter on each destination separately in descending
order. Use a limit of 512, offset zero, no context and no type or
direction filters. All three responses fit in one page each.
The per-group results, reversed, exactly matched the corresponding
rows of the combined lookup. No bus read, subscription, device
command, programming or configuration change was requested.

The stored incoming writes paired consistently by indicated source,
group, value and order. All selected feedback writes and replies
identified the expected reporting device. The command sender was the
other configured source. None of those commands qualifies as a test
of the selected button. The command and status records were less
than one second apart in this sample. This is neither a timing bound
nor evidence of complete capture, causation, source authentication,
a physical press or a change of the load. A fresh
[functional observation](../docs/POC-C-DOWNLOAD-PLAN.md#functional-switch-observation)
with independent confirmation remains required after any download.

On macOS arm64 with Python 3.14.6, run
`python3 -IB private/evidence/task027-download-20261229/check_ha_office_window.py`.
The comparison passed and rejected twelve changes including a source
substitution, false DPT, changed flag, non-Boolean value, equal
timestamp and truncated pair. Private SHA-256 pins follow.

| File | SHA-256 |
|---|---|
| `ha_office_window.json` | `cb05a86ae26ddc3564677ac9ff508b7ac8d251774d9222fd23e84d791d1f359d` |
| `check_ha_office_window.py` | `c69243f70e0cc71677b743ae5dd8945a704f3d02999548f1a5038ffa005f1b64` |
| `ha-office-window.log` | `4b9c8061cffcc74e6c3b557ac9970d908cc3f30b8037e97aaa4d720cfc8355f5` |

### Rejecting the recorded command sender offline · 2026-12-29

PASS for a negative policy check at editor
`7bb7612517a7226445f52f6a0bb805314258f450` with the clean Task-173 fork
`7c444cb48a1960e967adb744180db5b35d0ea2ee`. On macOS arm64,
Python 3.14.6 and Rust 1.99.1, set `OBS_FORK` to that local checkout
and run `python3 -IB private/evidence/task027-download-20261229/check_ha_negative.py`.
It checked the previous input pins and exported the pinned fork into
a new temporary directory. The dependency graph selected only `dpt`.
A private integration target appended one test to the unchanged
`assessment.rs` policy. It ran the following from that export.

```sh
cargo test --locked --offline --no-default-features --features dpt --test task027_stored_negative -- --exact task027_stored_competing_indications_never_prove_a_button_press --test-threads=1
```

Each sequence used two adjacent command and feedback pairs from the
stored records, with their indicated sources, groups, values and
relative times. Both possible initial states were hypotheses. Completion,
closure and absence of medium repetition were synthetic test inputs.
The policy rejected every sequence for a source or group mismatch.
The test separately confirmed that both groups and the feedback source
matched and both command senders differed from the selected button.
Unconfirmed observation and unconfirmed closure each produced their
own refusal. This test never constructed public transport evidence.
No tunnel, operator approval, live function or physical result was
involved. TEST-001 and TEST-002 remain open.

Private SHA-256 values for `check_ha_negative.py`, the temporary
Rust target and `ha-negative.log` respectively are
`c1054e43333a73c63bac6ca4d6b377bb8dbd87a73284ec4bb54d49c6df913676`,
`06e01777b1df0e2ed74f3e291a2d671a9d2562e0435c17f40464e7e401dea3d0`
and `6211f24dc20d11d0f955314b2147fdb5a556437519cbfbc3f7242f5797a63bd2`.

### Offline qualification of the After reader and observer · 2026-12-30

At editor `5ed651fabe5289aab1633e0537c445e43cc4c6f7`, the two saved
`task180-image-readback` executables matched the [Task-180](Task-180.md)
and [Task-182](Task-182.md) builds. Both precede the [device journal
check](Task-193.md). Their pinned command sources lack the physical
After mode. Keep the historical readers with their original evidence.
The binary name alone cannot identify the required reader.

The current reader source matches `9cbbec4`. On macOS 27.2.1
(26B131) arm64 with Python 3.14.6 and Rust 1.99.1, both private
exports passed formatting, locked offline Clippy, 13 offline tests
each and strict local code signature verification. Git and the
toolchain warned about temporary directory and SDK lookup in the
sandbox. Both builds completed. Neither executable was installed.
Only `dpt` was active in each fork. Verify these identities separately.

| Role | Fork revision | Combined lock SHA-256 | Export SHA-256 |
|---|---|---|---|
| Independent image reader | `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` | `6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297` | `97ea3c8e067e252e4b6fe06df5ad247c298f69f6162c13166affbd26fbe55f49` |
| Passive switch observer | `7c444cb48a1960e967adb744180db5b35d0ea2ee` | `11b89d1b57eace8609456c1ef4fc6ce8156be8ca4e7ed2a649b500c50dfc81e4` | `c5fe7fc1a6bdedf753aa629801028357a8f00768c55f22076aef91e406b50880` |

The private harness used the registered product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`
and a synthetic target, route and journal. Its temporary copy of
`postcheck_peer.rs` selected the exact uninstalled reader, checked
the executable hash before each call, required the offline command
and reported each case. That test copy had SHA-256
`39e6f8f16476647d4a014a16d247634efcbb87da81b97dfcaa0529eb86a49b0c`.
Only `device_format_reader_checks_exact_transcript_and_separate_pin_offline_only`
ran in that target. `--check-device-readback` accepted the complete
simulated transcript and refused all 15 changes, including a lost
close, wrong route and absent or stale release reference. No readback
record was created.

The unchanged [Task-179](Task-179.md) private check used historical
mapping with a synthetic endpoint and readback digest. Both possible
starting states passed and all 14 invalid cases failed. A separate
identity check rejected the two historical readers, two swapped
digests and two swapped build logs. No peer, writer, authorization,
physical readback, observation or switching was involved. This does
not show that an observer selection belongs to a specific completed
physical readback. TEST-001 and TEST-002 remain open.

Use the Task-193 and Task-179 environments with the two clean fork
checkouts. Set `OBS_BINARY` and `OBS_HASH` to the exact path and digest
from the observer build. Paths and digests in the two new private
checks refer to these retained exports. A rebuild requires its own
record and qualification.

```sh
proof=poc/product-download/function-proof
P=private/evidence/task027-download-20261229
A="$P/after-qualification"
python3 -IB "$proof/postcheck_check.py" --build-readback
python3 -IB "$proof/observer_check.py" --build-observer
python3 -IB "$A/check_export.py"
python3 -IB "$P/check_observer.py" "$OBS_BINARY" "$OBS_HASH"
python3 -IB "$A/check_pair.py"
```

| Private file | SHA-256 |
|---|---|
| `check_export.py` | `2a1ae1ebbf698612c2054804fa0ce36586d0ec7a6203205bb47c62cd914729bc` |
| `check_pair.py` | `140d04c4daa0c5445f93d38473ba8b3e8fd8abebff75c182c6166aed7656a79f` |
| `stored.log` | `1aa35154c2c0a80bde18d2b2509122efdc6bac34880ac9b48993f19dbce32cc1` |
| `build-readback.log` | `6ea2547e48895592824f73b0f40a8011a4fa89e504d3ee240d3c88d9dc1f5d85` |
| `build-observer.log` | `441b07a2ec1ef09998c08109e64dcdc8e3852411f863c9b8edf079080a85cc4b` |
| `exact-export.log` | `5a32805257d13ffd11ffdc323d6dd0594fdba90d916441af12309233ccd6ceb4` |
| `exact-observer.log` | `dfc8bc97f45a1f5f05190611423dbfa9ed69dbbca6d9541e3d0ce7098e1f4d73` |
| `pair.log` | `745f79aaacce8eceaef55344b7409b534d754aa11c8426ceac3fc5d08259cd9d` |

### Choosing the observer for a released readback · 2026-12-30

The [offline comparison](Task-208.md) at `167ad5e38d0eb9d28dc86648111afb7635723b63`
detects a change of switch, gateway or group between the device read
and the proposed observation. The earlier qualified reader remains
unchanged (SHA-256
`97ea3c8e067e252e4b6fe06df5ad247c298f69f6162c13166affbd26fbe55f49`).
For the comparison use the newer observer export with SHA-256
`5c460235f764a6a6a3b6913ca91b5eb8cefd1dad36270fc13b22ae3637fa37d8`.
The previous observer shares its file name and lacks that command.
Preserve both historical binaries with their own evidence.

After a confirmed successful read, retain its released digest and
follow [the three-file comparison](../docs/POC-C-DOWNLOAD-PLAN.md#compare-the-switch-selection-with-the-released-after-report).
The synthetic tests cannot establish the release, the feedback
mapping or any physical effect. TEST-001 and TEST-002 remain NOT RUN
on hardware. No account, installed tool, device or grant changed.

### Protected placement and failed local connection · 2026-12-30

On macOS 27.2.1 arm64 the owner installed the
[Task-200](Task-200.md) local package and authorized protected placement
and a diagnostic. The six private review files passed the operator
inspection. The placement helper published the four deployment inputs
and created the execution directory. Both the publication at 06:19:29 UTC
and the installed foreground check at 06:20:36 UTC returned the expected
output, empty stderr and exit 0. The baseline and preview stayed private
to the operator. No device review was requested.

The coordinator invoked the wrong program for the ordinary account.
The two commands used the Task-196 image from
[Task-197](Task-197.md), SHA-256
`d0a1b5eb0352863bbd871fdba5f16cc942633bda8ac5f09f271b254c517923c3`.
The installed `--serve-connection-check` side exited 1 at 06:23:16 UTC
with `replacement_session.diagnostic`. The same image with
`--check-operator-connection` had already refused the argument at
06:22:47 UTC with `replacement_session.arguments` and exit 1.
Neither side emitted a correlation or proposal. Each retained output
contains only the recorded status. The argument refusal occurs before
this client connects. The generic server error cannot establish whether
any other client reached the listener. Diagnostic comparison **FAIL**.

The [corrected procedure](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read)
identifies the separate Task-192 operator image. With the original
inventory, the private check verified both image hashes and code
directory hashes. On the private exports, it reproduced Task-196's
operator-flag refusal and Task-192's refusal of an extra argument.
The first check expected an incorrect name for the Task-192 error.
The corrected one verified the complete recorded message against
`connection_main.rs`. Both negative commands stopped in argument
selection. The correct single-argument operator command was not run.

The two foreground processes ended. The protected socket and execution
directory remain. [Task-199](Task-199.md) requires two matching successes.
No protected archive, removal, retry, extension, passkey, authorization,
device read or write followed. Keep all protected material in place
pending a separately reviewed and authorized recovery. Hardware
TEST-001 and TEST-002 remain NOT RUN. The original files, commands and
raw outputs stay in the private diagnostic evidence directory.

| Retained item | SHA-256 |
|---|---|
| Placement and check wrapper | `f2b2927d63d096d05481dc9b31ae5e031ef92436d488884e255faac7b6d73e1f` |
| Server wrapper | `db408eb2499c36e5b9ba39a2d2b58bb2293e7e37abdb14dd5062770ab49ee17e` |
| Failed operator wrapper, do not rerun | `f293e91a41eb23506b1f480a6b75a2b47afa236284aecaefb6c6f22feeac9baf` |
| Closed process evidence | `e86795b0cf9ea0ce87909f3eddb998dffbb93f6d2a1ea2ef8c021df1b6a6c139` |
| `python3 -IB "$RUN/retain-failed-verified.py"` | `d80027297243aba0e88f73e2afad52be98a87cf98cf2fcac199d09193ecfb8cb` |
| Retained failure inventory for eight private copies | `bd2780c66d3fe182c8c77eb46a6bc13b06f2e38992d241c7c727b98137109da0` |

### Expired connection and independent comparison · 2026-12-30

The review expired at 07:02:38 UTC. On the original Mac the
[offline comparison](Task-209.md#technical-acceptance--2026-12-30)
at `ff66a90539110614692bc39866696cb9b463cfee` matched all eight
copies, ten command records and two directory identities again.
Two positive comparisons passed. The three invalid digest forms
were refused. Four command results and the unchanged metadata for
the directory and socket reproduced all 1,096 bytes of the closure
record. The ordinary account observed no property socket and no entry under
either the staging or final archive name. It could not verify protected
contents, inactivity or the absence of other store entries.

The [archive helper](Task-210.md#technical-acceptance--2026-12-30)
at `34835b01ae5b366270a117f2998e7b667393df09` has a separate
[local package](Task-211.md#technical-acceptance--2026-12-30).
At 07:57:09 UTC the three previous installed helper hashes, code
identities, permissions and system-library checks passed again.
The new helper was absent. A private, non-executable review draft
was checked for the fixed argument order, independent digests and
exact receipt contract. The expected receipt is a comparison input
only. No preservation command was run.

Use the private directories from Tasks 209 through 211 and a fresh
sibling for new results. Leave the incident and its retained child
unchanged, including directory timestamps. Set `ARCH` to the fresh
private sibling, use it as the working directory for the draft and
keep `RUN`, `REV` and `PH` as in the retained check. The commands
below use those directory variables.

```sh
python3 -IB "$D209/compare_originals.py" compare
python3 -IB "$D210/observed_names.py"
python3 -IB "$D210/observed_prior.py"
python3 -IB "$D210/compare_closed.py"
python3 -IB "$D211/verify_prior_three.py"
python3 -IB "$ARCH/prepare_archive.py"
/bin/zsh -n "$ARCH/preserve.review"
```

| Private comparison record | SHA-256 |
|---|---|
| `209-retained-e.log` | `c4e23370ca9ebc6abd889a6f4c998206215bacd40e5cf9c0be3568bd5d76c25d` |
| `initial-metadata.log` | `ab503bee06ac7a0de75f058e6ee877f11264198706ef6594412103e15130fdd0` |
| `211-prior-three.log` | `0ef29313b51af594700f0490bd1af43b28dbc61a87ad74c169d655674d081e0e` |
| `prepare-private.log` | `62836b516e7ef7de8eb399f3c8c54c8f6f742c184dc619d27490fd00205fd41c` |

The [owner installation and preservation steps](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-package-for-a-failed-diagnostic)
remain separate. No service start, socket access, passkey, new
selection or device action followed this comparison. TEST-001
and TEST-002 remain open.

### Rechecking the diagnostic roles offline · 2026-12-30

On the same Mac, two independent reads of the pinned Task-197 inventory,
private Task-192 operator export and installed Task-196 service matched
their separate digests, code directory hashes, owners and permissions.
The private draft uses the operator export only for
`--check-operator-connection` and the installed service for
`--serve-connection-check`. An early draft expected the project group on
temporary files. The original temporary directory instead inherited
the system temporary directory's group. The revised check retains the
owner and mode requirements and distinguishes those two locations.

Review also identified a 215-second waiting limit that could expire
during administrator authentication. The revised draft waits no longer
than the selection's original expiry, with a separate monotonic cap.
The service and client limits are unchanged. The review found no
further issue with this change. A process interruption still requires
independent reconciliation.

The following private commands ran on editor base
`ef5d753fd750256060993c89c8bbb8baad4fd21d` in the private
`diagnostic-draft-027` directory.
The test compared the six expired originals against the inspection
receipt, parsed the proposed commands in memory, rejected 16 invalid
variants and checked nine simulated clock cases. It created no new
review or executable wrapper. Neither endpoint was started. The
cross-account result and both hardware tests remain open.

```sh
python3 -IB check_roles.py --roles-only
python3 -IB draft_pair_c.py --self-test
```

| Private file | SHA-256 |
|---|---|
| `check_roles.py` | `bdccd9c48aa5d9ba64a71eedef47e3e9f8773e4ba6b6f6b01e2f0431b4460db2` |
| `role-check.log` | `246e14e823a859dd0cdb2d614b29ba0d0ed945558f44eee17ff689c14debe5f9` |
| `draft_pair_c.py` | `8540db089d56ba60342103f60bd1401af66a6afeb5975648219cbf4dd8950ddd` |
| `draft-check.log` | `f7debc1e7879b35291f07c0a94db399a3c87b8c3b9dba819910fd5822f7e07f2` |

### Compare the two diagnostic results before archiving · 2026-12-30

A private check of the [Task-199](Task-199.md) result format ran on the
same Mac at editor `413fb5c390072e726d53c53f0e359e271ba4f64e`. The
two digest calculations agreed on synthetic inputs. Three substitutions
changed the digest. The comparison refused 38 invalid combinations and
the actual retained failure. Either participant may finish first.
Both legitimate orders passed, and 21 invalid sequences were refused.
The archive helper image and package inventory matched twice without
starting the helper.

Review identified malformed inputs that stopped the comparison without
the intended inconclusive result. The revised private scripts reject
duplicate keys and bound JSON structure and each 32-byte array before
conversion. The draft check rejected 23 invalid inputs and repeated
the earlier 16 refusals and nine clock tests. Eight malformed cases
returned the expected error through the comparison path. The actual
missing fresh directory returned exit 2, empty stdout and the instruction
to preserve the records. No fresh review, service, socket connection,
protected change, passkey or bus access was involved.

From the private `diagnostic-draft-027` directory, while there is no
fresh result directory, the commands were

```sh
python3 -IB draft_pair_d.py --self-test
python3 -IB reconcile_pair_e.py --self-test
python3 -IB reconcile_pair_e.py --compare-completed-records
```

| Private input or result | SHA-256 |
|---|---|
| `draft_pair_d.py` | `37e9f6eb978d17606222817e5660ba59b333be1e1d3eb8abc8152ccb7cfd6d8d` |
| `draft-check-d.log` | `6af631bcddb5883bb5ba906000eb0a2d400d6399fc4530bee62a04fb251cb009` |
| `reconcile_pair_e.py` | `351159f5c0a5f7d37d57e01ee337524e3c21e8013519225fc8dcaf7400dd4336` |
| `reconcile-e.log` | `1f10416aa009a47e17af13342afd4c9291890bbf37724f558d6e3593141843bc` |
| `not-ready-e.error` | `03af7408eb38c1837c6cf6709ed6523a9ddad2f274976ea921f4076ab4a8f6d5` |

A real comparison still requires a new pair, independent observation of
both command exits and the installed `--check-diagnostic` result.
Test data never create a successful receipt or qualify a socket for
preservation. The recovery package and both hardware tests remain pending.

### Retain the original socket time across preservation · 2026-12-30

The [archive procedure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint)
uses the socket change time **before** the rename in both diagnostic
digests. Reviewed the helper sources from
`40297edbe338e6837f75ead30c9681aa008153ad` and
`34835b01ae5b366270a117f2998e7b667393df09` at editor
`60c702a64c9553badbcd2440c020f3d4cedd40b1`. Both procedures probe
inactivity at the original and archived names. This is distinct from
the unprivileged comparison, which makes no connection.

On macOS 27.2.1 arm64 with Python 3.14.6, the private comparison
matched two synthetic receipts with the same diagnostic and proposal.
Review found that an unrelated later metadata change could fit the
first comparison. The revised check requires ordered results and
places any changed socket time within the preservation interval.
Five controls passed and 65 invalid combinations failed. Without a
real result directory both comparison modes exited 2 without output.

A separate temporary Unix socket test used real file times and inode
numbers with synthetic account and path bindings and fixture receipts.
The sandbox refused the initial bind. The approved local run created
a socket in a private temporary directory and closed it without listening.
The rename kept its device and inode numbers and increased its change
time by 4,825,182 ns. The two observations agreed using the saved time.
Changing the mode after the recorded exit and restoring it to 0600
then failed the comparison despite unchanged reports and inode.

From the private `diagnostic-draft-027` directory, the commands were

```sh
ruff check compare_preserved_b.py
python3 -IB compare_preserved_b.py --self-test
python3 -IB compare_preserved_b.py --compare-before
python3 -IB compare_preserved_b.py --compare-after
python3 -IB verify_temporary_rename.py --local-fixture
```

| Private source or result | SHA-256 |
|---|---|
| `compare_preserved_b.py` | `56991c9bc90c88795ca7566aecc4edce1c4568f7377c67fde3ad5300aae25c59` |
| `preserved-b.log` | `df6fb9f331026dd9768ca332085c253892d469d1bc48d60744138cba931c485c` |
| `verify_temporary_rename.py` | `b3e6535b54e500c45642574ba292df74c1e669c9e1ea8a2782dbe2435b5ede03` |
| `temporary-rename-outside.log` | `48e9979fb3f1f4099e5fc4c5c6f1f5ec7f8d207f0c94165e86b2a59eed4bfc3a` |

The comparison cannot authenticate exits, prove continuous inactivity
or grant authorization. Actual preservation, a fresh connection check
and device tests remain pending. No installed command ran in this test.

### Recovery and corrected connection · 2026-12-30

The following are historical results at editor
`346e1592d71f8005a1696b6b48e08ff5a18919b2` on macOS 27.2.1 arm64.
The operator authorized the installation, the failed-attempt archive,
the new comparison and preservation of the closed socket separately.
None authorized a device session. The [Task-211 package](Task-211.md)
had SHA-256 `38e1ef86a167c58225dd4e89b50c105c4d9a1b4d6b1c2b78fe7d1b1229981bbe`.
The owner installed it. Its receipt records 09:49:38 UTC. The new
helper and three unchanged installed programs passed the file,
permission and identity checks. The retained inventory SHA-256 was
`ba32c60e8abcda2f798cebbda1b121dc340a2d1e50da0eb32bc5b3d03712fd16`.

The [failed-attempt helper](Task-210.md) at
`34835b01ae5b366270a117f2998e7b667393df09` completed at 09:52:04 UTC.
The output reported a failed diagnostic, archive success and no
authorization. The six former names were absent immediately afterwards.
The protected `replacement-failed` directory existed with the expected
ownership. The property metadata checks agreed. This action did not
convert either failed connection into a success.

The new six-file review used the recorded Before, 54 steps and
09:53:21–10:38:21 UTC validity. It passed local verification. The
publication and protected check used two administrator prompts. The
server needed a third prompt, clarified before start. A cancelled
operator tool dispatch left no client start marker. The subsequent
single invocation used the correct ordinary-account image. The two
processes exited, both independent records agreed byte for byte,
and each contained the same correlation, proposal and zero exit.
The results below all had exit 0 and empty stderr.

| UTC | Command and role |
|---|---|
| 09:54:37 | Task-198 administrator `--publish-review-files` |
| 09:54:43 | Task-196 administrator `--check-replacement` |
| 09:55:27 | Task-196 administrator `--serve-connection-check` |
| 09:55:27 | Task-192 operator `--check-operator-connection` |
| 09:56:20 | Task-199 operator `--check-diagnostic` |
| 09:59:16 | Task-199 administrator `--preserve-diagnostic` |

The [preservation helper](Task-199.md) at
`40297edbe338e6837f75ead30c9681aa008153ad` checked refusal at both
names and retained the socket inode as `replacement-diagnostic.sock`.
The private comparison used the original change time to reconstruct
the pair and checked that the later change fell inside the rename
interval. The same private comparison passed again after expiry at
`51394b63db1b95fafcc979d38bece1d716f31d0b`. The comparison itself cannot attest the command exits or
exclude later access.

The exact private administration wrappers were `preserve.command`,
`01-place.command`, `02-server.command` and `archive-pair.command`.
They are spent. See the
[failed attempt](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-failed-connection-attempt),
[operator comparison](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read)
and [preservation](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint)
for the exact parameter order and account boundaries. The following
commands describe the separate operator steps in their original order.
The comparison scripts are private. The client and inspection used the
original operator directory.

```sh
python3 -IB "$NEXT/operator.py" --one-operator-check
python3 -IB "$REDO/reconcile_pair_e.py" --compare-completed-records
"$TOOLS/org.openknxstudio.replacement-archive" --check-diagnostic "$FILES_SHA256"
python3 -IB "$REDO/compare_preserved_b.py" --compare-before
python3 -IB "$REDO/compare_preserved_b.py" --compare-after
```

| Private input, record or identity | SHA-256 |
|---|---|
| `211-installed-a.log` | `ce030fc097ddb2a8a73a14cd744853dec75ef407d05da566df85101d8bc41ef2` |
| `preserve.command` | `f63a20bf06c227adbc7253a30a506177d4b121928e1be0925dfd1f401031a595` |
| `archive.stdout` | `f8a40b41613287c2ff7879b28484a808b0ad4d5c8593c957e9300cfef3f37000` |
| Before and after property metadata | `ab503bee06ac7a0de75f058e6ee877f11264198706ef6594412103e15130fdd0` |
| `prepare.log` for the new review | `f99ae0e10a297a95e2feaf0eb1ec68099aaf2aef889018f8ade361476e6e3d1a` |
| Six review files | `a3b0807db4343555923855f4a5d138995a38211a0587eb5edece7103534d91ba` |
| Expired proposal | `62e2ab4af680e3ddc2c150da95b90a09cf8ad20cd98b279aa0a89af62a8d92dc` |
| `01-place.command` | `a2a9011d6555ee8db47abb9cb92cebcd8b1fb2f42b7af1ed224f867db46d7949` |
| `02-server.command` | `ce67031c7469d0e1e2222c06450b4be3e59bc9131eb8f393e2a7bf5f55c4f646` |
| `publication.stdout` | `9232d32f341fe9e5514fb0dfcc9163fa2d5d273ac28bfa07027a58fc93fea330` |
| `host-check.stdout` | `07a4a052565ff1e345cbbd440758474399e57132dbb237ed35a52aad08ced0ee` |
| Host and operator records separately | `6835145a3e4375e0927e3d8cdf361d292fd3a8f0b2e68987d5f7259aca57094d` |
| `reconciled.log` | `5c9c66ee8f74152ea60db8ef20c513577f4f116a675279635c9758a5e53119b2` |
| `inspect.stdout` | `f7f804bc2a857dbe75b89a78b621d23fc11c5c6a048e908fe1f2668cd9e83c7f` |
| `before.log` | `b1e4c1dea3cc2de6ee4dd89ee1453f225a26971214db6b8722a96e01fc3aedf3` |
| Original diagnostic digest | `0d9ffc4cebfcdaa576b5baefb6a321971c09cf56d1e4cf22c373a75ff0f2ccac` |
| `archive-pair.command` | `e0377d6e7ef14f3f9eb19d2960153dc27dbbf26c5591aadf39a4de2f85fc7d67` |
| `preserve.stdout` | `d42f255dc41e6ab2da21356f64441635fe513ab4e474bc6cd75ffaabaf47d996` |

The local comparison and socket preservation passed. The diagnostic
never issued a live approval or contacted a device. The unused file
set expired with its execution directory and archived socket still
present. It is ineligible for execution or republication. No recovery
of the physical device was required by this check.

### Unconfigured project access and review time · 2026-12-30

The owner reports successful ETS programming without a configured
BCU key. The observed empty project field and the
[KNX Association explanation](https://support.knx.org/hc/en-us/articles/360022130119-BCU-Key-Detailed)
are project evidence. The target's current access level remains
unobserved. The export password has no role in device authorization.

The local KNX Standard 3.0.0 copies below distinguish the designation
for freely available rights from a configured device credential.
The management procedure describes an explicit request for the free
level with the public value `FFFFFFFFh`. This is the first request in
the documented procedure. The procedure can include further exchanges
when a configured credential exists. The selected plan permits one
exchange only. For mask 0705h the device must actually return level
zero for this plan. No fallback, key search or additional attempt is
permitted. This check assigns no rights and changes no input handling.

| Source and location | Private PDF SHA-256 |
|---|---|
| Management Procedures v02.01.02 AS, §3.5.2 pp. 75–76 | `a59e8ad58a4a0a0b0b755d5be255fbf03268afc1dbf684792da035a168ff92fe` |
| Application Layer v02.01.01 AS, §3.5.7 pp. 127–128 | `34047bffc9d1ebc13778da6bf3b0b3f15e71625fa64940f7856d535b50c3fa5d` |
| Profiles v02.01.01, §4.2 p. 37, mask 0705h and note 10 | `39d1258c1d9177178ad6e7f597adef8c9e0696c112ade54ad27d604adf1d8d14` |

On macOS 27.2.1 arm64 a local PDFKit reader compared the full texts
with the earlier extracts and rendered pages 76, 128 and 37. A
private Rust check generated only that public request using the
typed `AuthorizeRequest` API. It read only a response as input.
Both [Task-158](Task-158.md) ETS loopback requests matched the generated
bytes. Both simulated responses reported level zero. Four negative
controls per recording refused empty, truncated, extended and
different-level replies. The initial `dpt`-only build lacked that
experimental API. The corrected offline build used Rust 1.99.1,
Python 3.14.6 and the clean fork at
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`. Secure was disabled.
The comparison was repeated at editor
`2081b90c568b207fbe56caaa11e8322307263b0c` with identical output.

```sh
cd "$PLAN_BUILD/access-027"
export CARGO_TARGET_DIR="$PLAN_BUILD/fork"
cargo build --locked --offline --lib --manifest-path "$PLAN_FORK/Cargo.toml" --no-default-features --features dpt,experimental-management-writes
rustc --edition 2024 free_reference.rs --extern knust="$CARGO_TARGET_DIR/debug/libknust.rlib" -L dependency="$CARGO_TARGET_DIR/debug/deps" -o free_reference
python3 -IB check_free.py --loopback-records-only
```

| Private input or result | SHA-256 |
|---|---|
| PDFKit reader | `c5a1a4df0c594ac4a5088c7bc2d141ec22ddba65731104c4c4c972bae8ced683` |
| `free_reference.rs` | `7787f31372e36fe62d749b6f3ab5ee1369975437997c7b70d254b8412cdb975a` |
| `check_free.py` | `ec33436afd6bcb0ac7a35065fefa2fb06daeedf4c265208e617f62857b33ad53` |
| `loopback.log` | `6608e127e2ccac44c3d83a5063e5a84f220aa2933e05f20be7c8548344068e38` |

[Task-212](Task-212.md#method-and-measurements) used the previous
12.533-second Before, a two-second delivery reserve and a 96-second
dispatch reserve. A 120-second session leaves at most 9.467 seconds
for live inspection, a personal passkey and terminal input combined.
Only 8.241 seconds remained at the simulated input refusal after the
software assertion. No human timing was qualified. The passive
preview was viewed without starting the live review. No device
session, passkey or terminal input was attempted. TEST-001 and
TEST-002 remain NOT RUN.

### Additive checked archive helper installed · 2026-12-30

The owner opened the reviewed Task-215 installer in macOS Installer and
completed the administrative prompt. A first attempt had opened the older
Task-211 package; its preinstall refused the already occupied destination
without changing that helper. The selected second attempt used
`OpenKNX-Studio-Checked-Review.pkg`, SHA-256
`c97810c592663099944801e7ee2de2ca9634ad926ecc3cd28888bf85b95d3510`.
The package receipt identifies
`org.openknxstudio.operator.development.replacement-checked` at
`/Library/PrivilegedHelperTools`, with install time 2026-12-30
12:56:28 UTC. The installed
`org.openknxstudio.replacement-checked` is root/wheel mode 0755,
SHA-256 `d148be5185c980e985f9be745fe66c5326c5166f14ff42f266c46e078d2c5136`
and CDHash `567c5e0be1a22f269d2a001887002186b68c0ec5`, matching the
independently reopened inventory. `codesign --verify --strict` passed.
The filtered local Installer record is private at
`private/evidence/task027-download-20261229/checked-preservation-027/install-events.log`,
SHA-256 `35afc411cb13dd59418cb4c5c45a01431dc7151e051f98fc24f0125a69380cc5`.

The ordinary Task-213 command and an independent metadata reconstruction
were repeated after installation. Both reported recorded pair SHA-256
`79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534`
and no authorization. The protected archive command is prepared but has
not run. No passkey, device operation or KNX contact followed installation.
TEST-001 and TEST-002 remain NOT RUN.

### Independent limits on human review · 2026-12-30

Static inspection at `c6d05611749b6bef0c105c28bccda851aa997278` found
that enlarging the connection window alone would still leave at most
24 seconds for review, passkey and terminal input at the observed
12.533-second read time. The installed policy remains unchanged.

The [delivery path](../experiments/task166-download-review/journal_delivery.rs)
subtracts two seconds from the host deadline before admission.
The [verifier](../experiments/task153-broker/src/root_passkey.rs)
also caps the pending challenge at 120 seconds from issuance.
[Replacement limits](../experiments/task166-download-review/replacement.rs)
retain that cap on both clocks. The
[device review](../experiments/task166-download-review/device_review.rs)
takes the earlier deadline before subtracting the
[dispatch reserve](../experiments/task166-download-review/connected.rs).
The journal inherits this limit. The
[capture client](../experiments/task166-download-review/journal_capture.rs)
also caps browser work at 110 seconds from connection setup, including
the read. The [terminal](../experiments/task166-download-review/device_dispatch.rs)
allows at most 30 seconds within the remaining budget.

The following Python 3 calculation assumes immediate admission and
challenge issuance after the read, sufficient proposal lifetime and
zero overhead. Each result is an upper bound in milliseconds for the
combined work. A nonpositive result precludes submission.

```python
for read in (12533, 13001, 16000):
    reserve = 3000 * ((read + 999) // 1000 + 7) + 36000
    for session, challenge in [(120, 120), (240, 120), (240, 240)]:
        print(read, session, challenge, reserve,
              min(session * 1000 - read - 2000, challenge * 1000) - reserve)
```

| Read (ms) | Dispatch (ms) | Current | 240 s session only | 240 s session and challenge |
|---|---|---|---|---|
| 12533 | 96000 | 9467 | 24000 | 129467 |
| 13001 | 99000 | 5999 | 21000 | 125999 |
| 16000 | 105000 | -3000 | 15000 | 117000 |

The last two columns are hypothetical. Neither changes the browser
or terminal cap. Whole-second rounding, setup, interaction and earlier
expiry can reduce these bounds. No operator timing, deployment or
hardware result follows from the calculation.

### Longer review verified in source · 2026-12-30

[Task-216](Task-216.md#technical-acceptance) passed its local proofs.
With the historical Before, the new session allowed at most 89.467
seconds through input. The focused HTTP test displayed a cutoff
88.227 seconds after the simulated read and declined input with
29.999 seconds left at the terminal. The installed Task-197 generation
still applies its original limit. Qualify the new host and matching
client before considering another review. The expired selection required preservation before reuse of the working names. No operator or device action occurred.

### Foreground build with longer review · 2026-12-30

Repeated the [Task-197 build](Task-197.md#technical-acceptance--2026-12-29)
for source `e86b25d0a8a81d6ec1bfc0e60199cc3e10b35d05`, tree
`7a7b6d7a53f7ae74621c96f93a4b6d247b39ba1e`. See [Task-216](Task-216.md)
for the platform, fork and simulator verification. The private staging
copy changed only SOURCE, TREE and HERE. Set HERE to
`Path(__file__).resolve().parents[4] / "experiments/task166-download-review"`
from the private directory below. The original builder SHA-256 was
`eb4e7f934f995e48477fc9255007911e90185bb0ddff9dbd7e28b5b5fc0c571c`.
Keep the original builder and package pins intact. Use the original
test file beside the private copy. The private Task-197b preparation
driver selected the new inventory checker. The preview driver pinned
that preparation file. No test used a service or physical interface.

```sh
Q=private/evidence/task027-download-20261229/review-time
python3 -IB "$Q/test_foreground_candidate.py"
python3 -IB "$Q/foreground_candidate.py" --stage-foreground review216
h=7b81f54db5a627ba0630e5f60cc0aaf1ee4aa7b6044bbdd93d628afccd51ece7
python3 -IB "$Q/foreground_candidate.py" --check-foreground review216 "$h"
python3 -IB "$Q/test_foreground_candidate.py" --with-candidate review216 "$h"
python3 -IB "$Q/foreground_candidate.py" --check-foreground review216 "$h"
cd "$Q/.."
python3 -IB trial216_preview.py review216 "$h"
```

The fresh private export and inventory passed despite Git warnings
about its temporary directory fallback. All five staging tests and 29
rejections passed. The first preview lacked the registered product
environment variable. After setting `KNXPROD_GLASS_LITE_FIXTURE`, the
historical comparator reproduced all three digests from 868 bytes.
The temporary preview with a synthetic route matched all 54 steps,
effects and recovery text. Both inventory rechecks passed. The new
host has CDHash `dadfa29445bb4bcf4999a0ae96e7ec3ee6e3dc7a`.
The installed host still matches the original Task-197 SHA-256.
No new installation, operator timing or physical result follows.

| Private artifact | SHA-256 |
|---|---|
| Staging copy | `c221e1e6bf37215d4490a92ea455245eec05da19edc77212782c93519400e57a` |
| Build log | `cc8392a21e4f60ab3a70c485160fa38e08ea6a259871ddd65635990ba144ef62` |
| Foreground host | `c9502bac5d320edcfcb98d346c555c74b5a019ddf6107160d044b7af3432dbe4` |
| Journal capture client | `45042dcdd6cf75b117e741be3f47bb55cf912989540785874d78b592553800ad` |
| Preparation driver | `939bd147794e20f2f61903e893b3494768413f62162e52dab4d5a08f6ab35c17` |
| Preview driver | `d3a6729423bcdfb37200695e04d2fdddcc7788769935bf0d4bfb8d43f3db3d2e` |
| Preview result | `d790f9fb5d61feeea792b483807a2dc4eb0f5966df842f4c3824a34bba0a54e9` |

### Expired checked selection preserved · 2026-12-30

The owner authorized one preservation and confirmed the Terminal
prompt. The installed Task-215 helper returned zero with empty stderr.
The complete seven-line receipt matched the four digests from the
ordinary check and reported `archived=true`, `diagnostic=checked` and
`authorization=false`. The independent reconstruction and ordinary
comparison agreed on the previously recorded pair
`79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534`.

The new offline build had changed the Cargo output at the old verifier
path. A private copy of the original Task-213 binary from the retained
build artifacts matched SHA-256
`cb8ec7966988f88ff7f1c2b61086844c5701bcc5e17ad1f138c1cc11b1e0b35f`.
Only the verifier location in the pinned check and invocation changed.
The private `checked-preservation-027/preserve-pinned.command` followed
the [one-use procedure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection).
Do not repeat this operation.

Both archive names were root-owned directories with mode 0700.
The ordinary metadata check found no execution directory, staging
directory, diagnostic socket, service socket or activation marker at
the working names. It did not inspect the protected archive contents.
No programming or real device contact occurred. The retired selection
cannot be used again. A new placement needs separate authorization.

| Private record | SHA-256 |
|---|---|
| Terminal command | `9a038a84b6cd9a3cedd93a0605106398de497f6780c14f6b19c43ec892229a57` |
| Independent reconstruction | `4ad022ef26e9c886024a8efa151f0e122808a382158e8c7e9ff1220c5e206bf4` |
| Ordinary comparison | `638dd180a67b1b8077fe1af6cc70ff7e81821ddd65b9bcb38b59211dbd4b9981` |
| Preservation receipt | `cd6e233f4ce5efaf355760bd43187aa7ef6f983555f0bcf41ee12a379f6256d3` |

### Local host update prepared

[Task-217](Task-217.md#local-candidate-and-decision) passed the
unprivileged preparation checks for the Task-216 candidate. Source
`715ae8cc1c52028333bd0300d7f9f01bf8072657` adds a separate updater.
The installed host remains unchanged. The next operator decision is
whether to install the two additional files. Verify the resulting
identities before requesting activation. Do not reuse the archived
selection. A fresh placement and device operation still require their
own review and authorization. Hardware remains NOT RUN for this step.

### Installed update files verified · 2026-12-30

The macOS receipt for `org.openknxstudio.operator.development.replacement-update`
records 20:55:40 UTC and exactly the two additional files on the startup
volume. The ordinary-account
inspection verified root/wheel ownership, parent modes, single-link
0755 executables, SHA-256, strict signature validity, ad hoc runtime
flags and CDHashes against the [Task-217 inventory](Task-217.md#local-candidate-and-decision).
The original host remained in place. Reopening the Task-216 foreground
inventory also passed. This verifies file placement only. Activation,
protected placement and a device attempt require separate decisions.

```sh
id=org.openknxstudio.operator.development.replacement-update
/usr/sbin/pkgutil --pkg-info "$id"
/usr/sbin/pkgutil --files "$id"
O=private/evidence/task027-download-20261229/host-update-217
python3 -IB "$O/check.py" before
```

| Private evidence | SHA-256 |
|---|---|
| Receipt and file list | `87aff816614562242213ce5d89acd9f3e351c0d548895f7c1e64538cd71de0cb` |
| File comparison | `a3898fcfaecc1cb9adc03ff96bad59f95ff5393fcbf4c07403c6080fb1c4aad5` |
| Installed pair before activation and updater | `012465963f0ba668e7479ed4d3d723ec9fef1295756cad416273e8f9e5d50132` |

### Activate the reviewed host · 2026-12-30

The owner separately authorized one activation and confirmed macOS
authentication in Terminal. The reviewed private command started at
21:00:41 UTC. The installed Task-217 updater ran once with
`--activate-reviewed-host`, its pinned SHA-256 and CDHash. At 21:04:36
UTC the receipt reported a synchronized exchange and retention of the
original. Exit 0, empty stderr. The final preflight matched the earlier
ordinary inspection. The command and a separate `python3 -IB "$O/check.py" after`
run agreed on all three installed identities.

| Installed name | SHA-256 after activation |
|---|---|
| replacement | `c9502bac5d320edcfcb98d346c555c74b5a019ddf6107160d044b7af3432dbe4` |
| replacement-next | `d0a1b5eb0352863bbd871fdba5f16cc942633bda8ac5f09f271b254c517923c3` |
| replacement-update | `f1e26643b4bd674242e86e04f73179ad3e7e98bd5cc8ebdcb1d20fabda734780` |

| Private artifact | SHA-256 |
|---|---|
| Terminal command | `20b84668820cda16280a6d46fd533b0dde6e528be49e50768492edc85067e871` |
| Activation receipt | `fa8645639edf9f41ae44d4e4bd681d2aaf27558f3f6ae16446a476db286758ee` |
| Both after comparisons | `1fc1e8d4650f501017b4463a3a9003ec75c670c6ae3a865e93887863a77eef0d` |

Restoration was NOT RUN and requires its own operator decision. This
step started no service, browser, device session or authorization.

### Fresh placement and local connection after activation · 2026-12-30

**PASS, local only.** The owner separately approved six fresh files,
protected placement, validation and one connection check. The new
operator file driver uses the Task-216 inventory and host pins and
keeps the target, scope and original 45-minute lifetime. A new operation
was selected. The 54-step preview and all six files passed ordinary
inspection. The selection expires at 21:51:14 UTC. The earlier
`replacement-failed` and `replacement-checked` directories remained
in place. The original historical input passed only its offline controls.

The owner completed both admin prompts for publication and verification.
Both installed commands exited zero with empty stderr and exact receipts.
The first invocation of the ordinary client wrapper refused a missing
terminal before creating its waiting marker or starting the client.
The terminal invocation and the third admin confirmation produced one
connection exchange. Both processes exited zero with empty stderr.
The two original records were byte-identical and independently matched
the proposal. Two read-only comparisons and the installed archive
helper agreed. The role check initially rejected a missing mode before
running with the explicit `--roles-only` option.

The owner separately approved preservation of the closed socket and
confirmed the admin prompt. The helper exited zero with empty stderr
and returned `archived=true` with both original digests. The ordinary
account compared the parent and socket device and inode numbers and
recomputed the receipt with the original socket change time. The new
change time fell in the preservation interval. The working socket
name was absent. This check cannot establish continuous inactivity.

In the private Task-027 evidence directory the following checks used
the same platform and fixtures as the longer review preview. The dated
checks require their original phase and cannot be replayed after rename.
The first two command groups are local controls. The remaining commands
describe the observed sequence and grant no authority to repeat it.

```sh
T=diagnostic-draft-027
python3 -IB "$T/check_roles216.py" --roles-only
python3 -IB "$T/draft_pair216.py" --self-test
python3 -IB "$T/reconcile_pair216.py" --self-test
python3 -IB "$T/compare_preserved216.py" --self-test
python3 -IB prepare_operator_review216.py --prepare-operator-files
python3 -IB "$T/draft_pair216.py" --draft-after-preservation
# After approved placement, host check and the single local exchange
python3 -IB "$T/reconcile_pair216.py" --compare-completed-records
# After the installed --check-diagnostic, then separately after preservation
python3 -IB "$T/compare_preserved216.py" --compare-before
python3 -IB "$T/compare_preserved216.py" --compare-after
```

| Private artifact | SHA-256 |
|---|---|
| Preparation driver | `656e77aa3bc60f30a40fb94a463b18c2a7dad7cbb84761fd6255df19f0585bd0` |
| Preparation log | `da8d0614ef57f4d94225adcfaa30a77ff4466ea05bf81904e4578f74d0940799` |
| Placement command | `ad6949155d35c7fc32957abfac7bc11f5d6c1393e4921d88e5656256579d8825` |
| Operator wrapper | `a984c4b1342ea5047ea5aaec70c85fbf164781dd931a3eaac499c88c40f0a10a` |
| Service command | `b45357a268ad8de7efbc7f74d66582e115844e7bd7f3e69b0e6ae4eb98441191` |
| Each connection result | `8497e50f1b86b2e1a2a4b8b61cf266fa171a8b05a0a947bb10aa0b40d2db09b6` |
| Independent comparison | `1354c1aa5297532ab584a8ab8b1f862e907b1acc3bfb3cc4bbda15ebb635cd9f` |
| Archive command | `64bf6f5e23fb9c5d865354c4ea36ca07b4f6bb7bc3954afcfd2f5b320d7c4024` |
| Archive receipt | `45dcb387f2af7d95f37b829ec01f100172a74fe1b88c001d3a50f2a2fa7c9a7e` |

Passkey, device access, programming and physical verification were
NOT RUN in these steps. This is not a physical acceptance result.

### First live device review · 2026-12-30

At editor `f76ef56fd6931023024ddcebbb81434f075ef1f8` on macOS 27.2.1
arm64, the owner confirmed the preview, current ETS recovery source
and one live attempt. A local inert file established Safari profile
routing in a disposable profile. A separate newly created profile had
an empty extensions list and remained on its start page for the first
bridge navigation. The owner controlled Safari and the foreground
terminal throughout authentication. The same-account limitation applies.
The direct local route, both executable identities, six-file digest,
proposal, diagnostic pair, archive receipt and empty private capture
destination passed before launch. Independent static review found no
blocker. The fixture and fork are unchanged from the qualified build.

The fixed host and capture client ran once. The owner saw the hidden
input prompt following the fresh hardware preflight and passkey.
Both processes exited 1 at 21:22:31 UTC. The host reported
`replacement_session.uncertain`. The client reported an I/O error and
left an empty journal. No writer digest was released. This alone cannot
distinguish a failed handoff from a completed device operation.

With separate permission, one bounded read of only the protected step
journal established exactly two LF-terminated records. The schema 2
device header matched the approved proposal and time window. The only
other record was `stopped`, integer index 0, reason
`download_journal.handoff_refused`. The prompt places this refusal in
`device_dispatch.rs` at the input gate before `journal.drive`. No
device authorization exchange, unload, application write or restart
was dispatched. The journal does not establish the underlying input
error. No After read, function test, recovery, replay or cleanup ran.

Private evidence in `live-review216-027` includes both exits, the empty
operator copy and the inspection result. The following commands describe
the single observed sequence. The live commands must not be replayed.

```sh
/bin/zsh -fn live.review
python3 -IB collect.py --offline
/usr/bin/python3 -IB collect.py --once "$PROPOSAL_SHA256"
# Separately in the operator terminal via live.command
/usr/bin/sudo -k -- /Library/PrivilegedHelperTools/org.openknxstudio.replacement --serve-reviewed-replacement
/usr/bin/python3 -IB verify_stop.py --test
# Once in inspect-stop.command with pipefail and a separate success marker
/usr/bin/sudo -k -- /usr/bin/head -c 65537 /private/var/db/org.openknxstudio.operator/replacement-execution/download-steps.jsonl | /usr/bin/python3 -IB verify_stop.py --check > stop.result
```

The offline verifier accepted the synthetic refusal and rejected
eleven malformed, substituted, extended or truncated cases. Only the
digest and classification left the inspection pipeline. The protected
assertion was not inspected. The journal digest below is an inspection
reference and cannot serve as a writer release.

| Private artifact | SHA-256 |
|---|---|
| Capture wrapper | `da5e163a1a107c014b5a3ef999f117479e647804cd56dc10d73b0127b59f9c93` |
| Foreground command | `eb1dd39db6691cdb33a57c4d47601b9d4da1acbe20bded1d086fbabd68b51670` |
| Client error | `2c2d0f7b455d10cc48cc526ca7cccd32b93a4736fe9f5b83e6a19b223af5eaf4` |
| Inspection command | `ac354e9811541bdf6d343717c74718e471191c113fa322659fa0e380f72c127b` |
| Inspection verifier | `539e9bf5e1de1a9551bd10fbcf64ad0c3c9c50afa75f2334c344c3d8fa071848` |
| Stopped journal | `8e0f32257bb1e06295770fd876b99c3bba3626be8999c3554a530fde362e8637` |

### Public credential comparison · 2026-12-30

After the journal inspection, the owner separately authorized one local
comparison of the two protected receipts. The private verifier checked
the earlier receipt digest, predecessor link, issuer, enrollment,
physical proposal and full credential equality. Both file reads and the
ordinary verifier completed successfully. The public credential states
were equal. Only the second digest and Boolean results were filed.
This comparison alone cannot retire an assertion or grant another run.

The private commands in `live-review216-027` were
`/usr/bin/python3 -IB compare_state.py --test` and
`/bin/zsh -fn compare-state.command`. The owner confirmed the latter
script's administrative read in Terminal. The pipeline used an ordinary
`--compare` verifier with a 32 KiB input bound. SHA-256 for the verifier
was `cc6e4af467a63627448f197a6d03c68ba3eab70f49b74eeb047610e6f425fb80`
and for the command
`c54bef8955396e620ae87658e5ddc1dec12f6f7e66de1f918790cc59e1a41049`.
No new device session ran.

### Interrupted hardware download · 2026-12-31

On macOS arm64 at editor checkout
`dc77f4ccd07ef6a6c61ce4e84459929a4f5ca805`, the owner installed the
[Task-219 package](Task-219.md) and separately confirmed preservation
of the previous refusal. The installed file and signature matched the
reviewed package. The helper returned exit zero, archived, stopped before
dispatch and no authorization. The private archive record SHA-256 is
`17513a3f92fbcc5c93eec3228d713e37bafc748f50e8e48960dd865d18bd26da`.

The owner separately approved new placement, local connection, diagnostic
preservation and a single physical attempt with current ETS recovery
available. Both local processes exited zero. Their receipts agreed and
the diagnostic socket was archived. The new Safari profile had an empty
extension list. The reviewed Task-216 host and operator from the
[previous update](Task-217.md) used the selected Task-026 product and
[Task-165 fork](Task-165.md). The live session ran from 06:42:10 to
06:43:06 UTC. Both processes exited 1. The empty operator journal is
inconclusive. No restart or retry was issued by the operator.

Two separately approved local inspections of the protected journal
agreed on SHA-256
`d23c7484db88c7d5bfefbd7cf2fb25b5ad895a7e407d03d63d495f73aacf9988`.
The narrow two-record test returned INCONCLUSIVE. The bounded status
reader confirmed 36 records and matching proposal references at both
ends. Steps 0–14 matched, including the free-level request at index 3
and the separate starting image confirmation before step 10. Objects
1–3 accepted unload, then object 1 accepted start and allocation.
The Device Control read at step 15 did not match the required zero.
The journal records `download_journal.invalid_outcome`, quarantine,
first session device and gateway closure, and no physical success.
There was no attempted step 16, memory block write or restart.

At 06:45:44–06:45:50 UTC the separately approved read-only recovery
check matched the serial and application. PID 5 returned 02, 00, 00
for objects 1–3 respectively. PID 14 returned 01. This later sample
does not establish the exact byte at step 15. All six reads confirmed
local device and remote gateway cleanup. The operator was asked to
restore only the original application and links in ETS.

Private evidence is under `live-review218-027`. The SHA-256 of
`interrupted.sha256` is
`a819c66deba8452045d689cddd9ae5548d86ed5e91b3d22d6280d41ce771d779`.
Offline checks used `python3 -IB collect.py --offline` before launch,
`/usr/bin/python3 -IB verify_stop.py --test`,
`/usr/bin/python3 -IB status.py --test` and
`python3 -IB recovery_read.py --offline`. The operator confirmed
`live.command`, `inspect-stop.command` and `inspect-status.command`.
The private collector ran with `--once` and the reviewed proposal pin.
The independent read used `python3 -IB recovery_read.py --before-restore`.
These are historical invocations only. Do not rerun them.

### Independent recovery check · 2026-12-31

The owner reported successful manual ETS restoration and approved a
separate repeat of the six reads. From 06:47:36 to 06:47:42 UTC,
`python3 -IB after_restore.py --after-restore` matched the original
serial, mask, object types and application. All three load states
returned 01 (loaded) and PID 14 returned 00. Each identity and property
line matched the earlier `read-short` sample. All six device and gateway
closures were confirmed. The private manifest `restored.sha256` has
SHA-256 `73bcd704228daf587dc8c93e608ec9eda8c4a660a574b770ccee506dd36e756f`.
The owner confirmed that the original light and blind controls worked.
Temperature reporting was not checked. The checks cannot establish
byte-for-byte recovery or successful
deployment of the test configuration.

### Device Control evidence · 2026-12-31

The archived KNX Resources v01.10.01 §4.2.14, Table 11 and §4.2.14.5
define bit 0 as the stopped user program indication. Bit 2 controls
Verify Mode. Management Procedures v02.01.02 §3.16.3, pp. 101–102
describes reading Device Control and setting bit 2 in the returned
data on the connected path. Compare the [Task-158 evidence](Task-158.md)
with the fixed zero read and 04 write in
[the compiler](../poc/product-download/src/glass_lite_plan.rs).
The private Task-023 text extracts have SHA-256
`d4edb0c46242843cd0e4e39d1767f0d420b86a34bc3b2a00d22e07c06a81ea1a`
and `9f7c205ad2e598aa0a2a0f3d3f06ec627353d784eb266500a6eae3e14b05715e`
respectively. A stopped program after unload is consistent with the
later observation. Neither this observation nor the standard alone
proves acceptance of a different control write by this device.
Do not weaken the loaded starting-state checks or substitute a new
write under the former proposal.

A separately authorized comparison used `/usr/bin/python3 -IB step15.py
--test` (positive and five negative controls), followed by one
operator-confirmed `step15.command`. The verifier checked the journal
length and SHA-256, then checked just the outcome at index 15 against
the later independent measurement. It reported a one-byte property
and an exact match to 01. Result SHA-256
`5f036ecff87715e97b2330dc238de0873d8dfe9ac5c8caac94c462d07301459e`.
The assumption of zero after allocation is therefore disproven on this
target. There was no attempt to write PID 14 in this run.

### Public credential comparison · 2026-12-31

After the independent ETS recovery check, the owner authorized one
local comparison of the protected predecessor and the interrupted
review receipt. The isolated verifier passed its synthetic controls
with `/usr/bin/python3 -IB compare_state.py --test`. The operator
confirmed `compare-state.command` once. Predecessor and proposal
matched and the full public credential state was identical.
The private result SHA-256 is
`064a8ed7a237a5d7dce3b8c0d04a9f2e89fd1e64e970bcfe0e22877e890a71bc`.
This comparison grants no authority and leaves the partial execution
quarantined. [Task-221](Task-221.md) addresses its preservation.
[Task-222](Task-222.md) addresses the independent reader's timing
check before any new handoff.

### Corrected foreground rehearsal · 2026-12-31

PASS for the offline rehearsal at
`8ffef54d9f3ccfd8201c5ce39a4b845249d1b576`, tree
`1ee2e05a5387ae3f0ab0f5f1625e212f18295d87`. The Task-197
candidate script used this committed export and the earlier pinned
connected dependencies on macOS 27.2.1 arm64. Git emitted temporary
directory fallback warnings. All five staging tests, 29 mutation
refusals and both clean checks passed. The original historical
comparison reproduced the three digests over 868 bytes. The rehearsal
then changed only the two control steps and their digest, checked the
exact new selection and matched all 54 steps, effects, recovery,
stylesheet and UTC display. The preparer rejected five argument,
16 data and ten filesystem cases. The preview rejected seven cases.

```sh
W=private/evidence/task027-download-20261229
Y="$W/control-review"
G=debb3f451f1f23acc16dcecb256daace3a66095addf76376d285a401679d2e8c
python3 -IB "$Y/test_foreground_candidate.py"
python3 -IB "$Y/foreground_candidate.py" --stage-foreground control220
python3 -IB "$Y/foreground_candidate.py" --check-foreground control220 "$G"
python3 -IB "$Y/test_foreground_candidate.py" --with-candidate control220 "$G"
python3 -IB "$Y/foreground_candidate.py" --check-foreground control220 "$G"
python3 -IB "$W/trial220_preview.py" control220 "$G"
```

Keep the original staging name reserved. Use the registered private
product and Task-220 comparison inputs. The synthetic route and old
measurements cannot serve as a new Before. The uninstalled host
has SHA-256 `3976555d5a75541c696ce84fabaefbb6413fceddda1064a927245b67d904cd0a`
and CDHash `d21698bc6e97c9cee1df574b0c764ea0b01295bd`.
No passkey, service operation, programming or recovery was exercised.

### Corrected offline handoff checks · 2026-12-31

The earlier readback export cannot verify the changed control evidence
or the longer operation window. Use the separate reader built from
`b2b5cda65abc3635c280474739edfb99931dc775` on macOS 27.2.1 arm64,
Rust 1.99.1 and the pinned Task-220 product and connected fork.
The observer remains the Task-208 export. Preserve the older reader
and evidence. The following private procedures ran offline.

```sh
W=private/evidence/task027-download-20261229
Y="$W/control-review"
G=debb3f451f1f23acc16dcecb256daace3a66095addf76376d285a401679d2e8c
python3 -IB poc/product-download/function-proof/postcheck_check.py --build-readback
python3 -IB "$Y/check_export.py"
python3 -IB "$Y/trial.py"
python3 -IB "$W/trial225_preview.py" control220 "$G"
```

The first export test stopped on an outdated observer build-script
digest. Reviewed the Task-208 change adding the observation link tests
and pinned the committed file. The exact reader passed all 25 synthetic
device-format cases, including three acceptances and 22 refusals.
The separate observer handoff passed 32 simulated link cases. Four
failed checks left no output and the existing destination survived.
The Task-225 placement binary extracted from the verified installer
matched the independently framed six-file digest, proposal and preview
in unprivileged inspection mode. A temporary preview changing 05 back
to 04 was refused. No files were placed in the protected directory.

| Artifact | SHA-256 |
|---|---|
| Corrected reader | `d7ab9fccf62266326e7949e3c44b031773c2e9ad96081c52307e88b5c638db76` |
| Reader build log | `071a52d5d66ca06528d7ce3744e0a3095e0becc292387a5e105cb3ec5b852be5` |
| Exact reader verification log | `df5f93529654a3d37c0e5cde22c9bcf82985838c1994e5cc989f672b63693023` |
| Handoff trial log | `286bbcfda52a5b07b6956567e84b3d2984fe76fcebcc3ae4ce55c02b48fe5185` |

Task-027 remains Blocked. The interrupted execution is still held.
Tasks 223 through 225 qualify private packages only. Check each
inventory and obtain separate owner approvals for installation,
preservation and activation. A new live proposal requires a current
baseline, matching firmware and identity, recovery readiness and
fresh approval. Never replay the earlier credentials or attempt.
The physical download, independent After and on/off observation
are still outstanding.

## Interrupted review preservation and host refusal · 2026-12-31

The owner installed Task-223. Strict signature, CDHash, SHA-256,
permissions and ownership matched. One separately approved preservation
returned 0 with empty stderr at 08:50:14 UTC. The receipt reported
archival at 15, quarantine true and authorization false. The original
execution directory identity moved to the protected archive. The seven
former names were absent and metadata for the three earlier archives
matched. Retain the original records. No automatic recovery occurred.

The owner installed Task-224. Both payloads and the original host
matched the reviewed pins. The separately approved activation returned
1 with `replacement_update.conflict` before exchange. Independent
SHA-256 checks confirmed the unchanged pair and earlier rollback files.
All four archive directory stamps matched. Inspection of the shared
policy revealed a deterministic refusal of the versioned next image.
The generic error does not identify which inspection failed first.
[Task-226](Task-226.md) covers the correction. No activation, service
start, new device access or retry occurred. Task-027 remains Blocked.

## Corrected host activation · 2026-12-31

The owner installed the [Task-226](Task-226.md) helper and approved
one exchange starting 09:03:45 UTC. The helper returned 0 with empty
stderr and confirmed exchange and sync. Receipt SHA-256
`fa8645639edf9f41ae44d4e4bd681d2aaf27558f3f6ae16446a476db286758ee`.
Independent strict signature, CDHash, SHA-256 and file metadata checks
confirmed the Task-220 host at the active path and the Task-216 host at
the versioned next path. The earlier backup and both prior updaters
retained their hashes. All four archive directory stamps matched.
No service or device operation was started. The exchange does not
qualify the physical download.

The owner also installed the additive Task-225 package after a fresh
inventory check and independent expansion. Both versioned helper files
matched the Task-225 SHA-256 and CDHash values. Strict signature checks
passed. Both were single-link root-owned executables with mode 0755 and
no ACL entries. Neither placement nor diagnostic archival was invoked
by this installation.

## Recovered baseline with the corrected plan · 2026-12-31

The owner confirmed unchanged firmware and approved one read. The
corrected reader identified above ran once at 09:05:30 UTC. Its offline
check accepted the fresh input before contact. The 12,652 ms observation
returned 76 of 76 memory reads across five spans totalling 868 bytes.
The observed digest matched the historical Before and differed from
the planned image. The device and gateway closed successfully.
Independent offline verification checked both events, scope, times,
digests, process result, span lengths and terminal flags. No device
authorization, write or restart took place. This sample cannot replace
the immediate comparison inside an explicitly approved execution.

Historical commands in the private Task-027 evidence directory follow.
Do not replay the consumed selection. Only the last command verifies
existing records without creating a selection or contacting a device.

```sh
python3 -IB measure_control.py --offline
/opt/homebrew/bin/python3 -IB measure_control.py --one-continuous-read 28d7a15f9b26bdb8d3f6ed153450fbe2472111b72162acbaa1daa3ba90ce248c
python3 -IB check_control_before.py
```

Report SHA-256 `58c1ca8f5961aeba1ea594fcde85d98df355c1725e7d9c77acf281844e3e17cf`.
Offline verifier SHA-256 `a26425ede71215ef7f874b033e2b48e5b6d469ec3bb77b3ad1cff27b72eb9846`.
Task-027 remains Blocked pending the separately approved physical
download, independent After comparison and observed switching.

## Local handoff with the corrected host · 2026-12-31

The owner approved fresh preparation, placement, verification and one
local exchange. The six-file inspection matched the generated preview
and all 54 steps. The protected placement and verification returned
zero and matched their expected outputs. The operator and host both
exited zero with empty stderr. Their separate receipts were identical.
The unprivileged diagnostic inspection and independent comparison
agreed on the proposal and the digest of both receipts and socket
metadata. Under separate owner approval the archive helper returned
zero at 12:05:19 UTC. The archived socket retained its device and inode,
owner and mode. The previous name was absent. No device contact occurred
in this exchange. No credentials or timed inputs are published here.

Private evidence under the Task-027 evidence root includes
`diagnostic-control220-027` and `closed-control220-027`.
Archive receipt SHA-256
`c6a37c0f8b9035f765b94b43269a8fb5f0f40873189cef439efc3fc9b52203ee`.
The pre-execution check `python3 -IB collect.py --offline` passed in
`live-control220-027` before any launch. It requires a current window
and an unused destination. This local check confers no live approval.

## Corrected plan stopped before dispatch · 2026-12-31

After preview and owner confirmation of recovery readiness, one approved
foreground attempt used a fresh Safari profile with an empty extensions
list. Host and client both exited 1. The operator copy was empty. The
owner separately approved a bounded local status inspection and a
comparison of public credential state. The predecessor and proposal
matched and the credential state was unchanged. Keep the spent receipt.

The protected journal was 337 bytes. An independent reconstruction of
the canonical header and sole stop record matched the complete journal
SHA-256. The stop was `download_journal.handoff_refused` at index zero.
There was no attempted operation, device authorization command, download
or restart. The earlier identity and Before checks are separate from
dispatch. This attempt supplies no evidence of the corrected PID 14
steps on hardware. Do not reuse this selection or either earlier archive.

The journal opened at 12:10:00 UTC. Both exit files were recorded at
12:10:30 UTC. The owner did not see the terminal prompt. The duration
is consistent with the input limit. The same refusal is used for other
handoff failures. The recorded stop time can reuse the last clock sample.
Neither prompt visibility nor the exact failure cause can be proved.
The browser sends the assertion without a second submit and reports
recording at the top of the page. Its recorded message does not direct
the operator back to the terminal. A visible handoff instruction would help.

Private evidence in `live-control220-027` under the Task-027 evidence
root passed `python3 -IB verify_refusal.py` including four negative
controls. Verifier SHA-256
`6a6b13de500f6528257908fee91d866df502798c68cd66befbfe02f9f2f67aa7`.
The local comparison controls and synthetic status tests passed.
`node --test experiments/task166-download-review/review_test.mjs`
passed 73 simulated page tests. These do not exercise Safari focus.
No further bus operation, new approval, archive move or retry occurred.
Task-027 remains Blocked.

## Corrected review evidence chain · 2026-12-31

AC-002 PASS for the consumed corrected selection. The private verifier
matched the candidate inventory to editor
`8ffef54d9f3ccfd8201c5ce39a4b845249d1b576` and fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`. It checked the foreground
host SHA-256 and CDHash, selection and material hashes, and the same
target parameters in the independent Before input. Both measured
product copies matched SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.

The verifier checked the published preview hash and recomputed the
proposal digest from the unescaped full proposal. It matched the
selection, publication and recorded start. The proposal fields matched
the product, corrected plan, observed Before and distinct planned image
digests. Substituting any one of the four failed. The private report
retains the exact digests. Repeat these checks with fresh evidence for
any future selection.

AC-003 PASS for failure accounting. The [interrupted attempt](#interrupted-hardware-download--2026-12-31)
remains unsuccessful after ETS recovery. The separately verified
[pre-dispatch refusal](#corrected-plan-stopped-before-dispatch--2026-12-31)
contains no attempted step and no physical success. Neither result
satisfies AC-001. No new device contact or privileged read occurred.

Offline commands from the private Task-027 evidence root on macOS 27.2.1
with Python 3.14.6 follow. The chain check needs the retained selection.

```sh
python3 -IB check_control_before.py
python3 -IB verify_control_chain.py --offline
python3 -IB live-control220-027/verify_refusal.py
```

Verifier SHA-256 `20369991e54178e6b4e36554dc9dd6ba8e478062c60eb7f75882b712cf66c465`.
Report SHA-256 `2e2afb841babfd413a666cad8ba5609492704e2d05e1edea479c8d28022945fb`.

## Second refusal preserved and baseline checked · 2026-12-31

The owner installed the [Task-230 package](Task-230.md). The installed
helper matched its pinned SHA-256, CDHash, strict signature, ownership
and permissions. The twelve-entry metadata check still matched.
With separate approval, the fixed helper started at 13:39:03 UTC,
exited zero with empty stderr and reported archival before dispatch
with no authorization. The archive directory retained the execution
directory's device and inode, root ownership and mode 0700. All seven
previous live names were absent and the four earlier archive stamps
were unchanged. Private receipt in `refused-control-preservation-027`,
SHA-256 `d736e73a36cfe882e3de2315a99102f650d1aa7acff8b48c9d97292d61074fb8`.
Do not repeat this action.

The owner confirmed unchanged firmware and separately approved one
read. At 13:40:10 UTC the [corrected reader](#recovered-baseline-with-the-corrected-plan--2026-12-31)
reproduced the historical baseline in 12,617 ms. All 76 memory reads
succeeded across 868 bytes. The observed image differed from the
planned image. Both device and gateway closed. No device authorization,
write or restart occurred. The private report in `continuous-control-2`
has SHA-256 `c1c35c5b64b5878a98566584b0c46e2bc61aca33e16ec43565146724e90d57a9`.
The offline verifier `python3 -IB check_control_before2.py`
passed, SHA-256 `9905adcc885a68d626f21f448387920ff3e1d50516117321bdb6e8e56444eb61`.
The original reader command used `measure_control2.py --one-continuous-read`
with the one-use input digest retained in the attempt record. It is
spent. A new approved execution must still check its own starting state.

## Combined validation and diagnostic · 2026-12-31

PASS for the [two-prompt procedure](Task-228.md). Following owner
approval the private preparer checked the second Before measurement,
a new operation ID, all six files and all 54 steps. The selection
expires at 14:32:45 UTC. The first administrator prompt covered only
publication. Its output matched the expected receipt byte for byte.
The installed foreground host performed protected qualification
during the second prompt's connection test. There was no standalone
privileged inspection.

Both diagnostic programs exited zero with empty stderr. Their receipts
were identical, SHA-256
`dfb60a219ee74835f2eb0c0379fcdf6d663bc7b78e57471f8607d82b89165421`.
The unprivileged `--check-diagnostic` and separate reconstruction
agreed on the closed endpoint, correlation and proposal. Private
evidence is in `diagnostic-control220b-027` and `closed-control220b-027`.
The latter directory records the original endpoint change time.
No browser ceremony, device access or live approval occurred during
this diagnostic. The diagnostic does not count towards AC-001.

### Expiry before the diagnostic rename · 2026-12-31

The archive launcher cutoff passed at 14:27:45 UTC and the selection
expired at 14:32:45 UTC. The archive command did not start. The ordinary
account rechecked the original socket identity and change time, matching
receipts, successful exits, original inspection and all six input files.
The renamed endpoint was absent. Private evidence is in `unused-231`
under the approval evidence root. Protected contents remain unverified
at this point. No live launch or device access occurred.

[Task-231](Task-231.md) covers this distinct state. Do not reuse the
expired review. A new placement requires confirmed preservation and
a fresh review.

### Unused review preserved · 2026-12-31

The owner installed the [Task-232 package](Task-232.md). The installed
helper matched its pinned SHA-256, strict signature, CDHash, owner and
mode. The ordinary account repeated the [Task-231](Task-231.md) comparison
and verified the original metadata digest. After separate owner approval
the single launcher started at 15:54:32 UTC. The helper exited zero with
empty stderr. Its seven-line receipt matched the independently prepared
expectation byte for byte, SHA-256
`5883af66f9146c15b6c3d4276e5cf147393b752306ddeb925e32fbc0a3a4fcf9`.

The ordinary account confirmed the original execution directory identity
at `replacement-unused`, unchanged identities and metadata of all five
earlier archive directories, and absence of both socket names, staging,
the execution directory and the four files at their working paths.
Private evidence is in `unused-preservation-027`. No service, browser,
device operation or new authorization occurred. AC-001 remains open.

### Fresh baseline after unused review preservation · 2026-12-31

The owner confirmed unchanged firmware and authorized one continuous
read. The offline input check and the single read both passed using
the same pinned Task-180 binary and corrected plan. The private
`continuous-control-3` report SHA-256 is
`e5c3dace7a6a106a8831b43cc37108c7a557c17c1f62fe4be7a8ed69736bfc2c`.
The independent `python3 -IB check_control_before3.py` comparison
verified both events, stable inputs, the reference image, the distinct
planned image, the deadline and both connection closures. All 76
memory reads succeeded across 868 bytes. The session took 12,645 ms.
The result was `different_before`, as expected for the original
configuration. No device authorization, write or restart occurred.
This observation does not establish download success.

### Stored feedback coverage before a new review · 2026-12-31

At editor `8a563da`, repeated the stored-only Home Assistant comparison
from 2026-12-30 00:00 UTC to 2026-12-31 16:00 UTC. Used the same three
queries and pagination checks as the [stored source comparison](#stored-feedback-source-comparison--2026-12-29).
The combined ascending projection matched the two reversed per-group
projections. The April project metadata and selected object declarations
agreed with the historical route. No current ETS mapping was established.

The 109 records contained 27 outgoing reads, 27 incoming responses,
28 incoming commands and 27 incoming feedback writes. The first 27
commands paired in order with equal feedback values. The final command
repeated the last paired value. No further feedback write was recorded
in the remaining 2,058 seconds. This does not identify the cause or
prove the physical state. Every command came from the other configured
sender. None qualifies for AC-001. Preserve the requirement for two
observed changes and matching feedback from a verified reporter.

Reproduce from the private Task-027 evidence directory with
`python3 -IB check_stored_office_40h.py`. The minimized projection
`stored-office-40h.json` has SHA-256
`093856215844205bdfb9aa6df1549aecb009148f3c961d281fb4e6d834ffeab0`.
The checker has SHA-256
`a5e59c45f6373c3e3e0053f5fed2b5a3a40ddb889d57fb7d95948f2bf4f3185b`.
No subscription, device read, write or new placement was performed.

### Fresh two-prompt diagnostic after preservation · 2026-12-31

After owner approval the ordinary account ran
`python3 -IB prepare_control220c.py --prepare-operator-files` against the
third continuous baseline. The 54 steps, six files and installed image
identities matched. The new selection expires at 16:54:56 UTC.
`python3 -IB check_handoff3.py --compare-new` independently reproduced
the two launcher files and ordinary client from the Task-228 templates.

The separately confirmed publication matched its expected receipt
(SHA-256 `816a72d9fff8baaa55dbfee708e0860e49d67036677e293c2e3597349bd6f5c3`).
Both diagnostic processes exited zero with empty stderr. Their matching
records have SHA-256
`7b39b260a50291dbc57762c524a2de61fd395dfb7643af64979d713f55896be8`.
The ordinary account's `--check-diagnostic` and independent reconstruction
agreed. Retain `diagnostic-control220c-027` and `closed-control220c-027`
privately. No browser, device access or write approval was involved.

### Diagnostic endpoint preserved · 2026-12-31

The owner separately approved the one-time diagnostic rename. The
installed Task-220-compatible archive helper exited zero with empty
stderr. The receipt matched the inspection with only the archived
flag changed. SHA-256
`bbd3cc5cc97a5b28098a573751ceb89f082d02a1194258926284e97f0d6f7c75`.
The original socket name was absent and the archived socket retained
the same device, inode, owner, group and mode. Evidence remains in
`closed-control220c-027`.

In `live-control220c-027`, `python3 -IB collect.py --offline` verified
the exact files, proposal, archive receipt, empty journal destination
and two independently pinned images. The Task-227 client passed its
separate cross-inventory rejection checks. No live authorization or
device operation resulted from these checks.

### Physical review stopped at restart · 2026-12-31

**INCONCLUSIVE, quarantined.** The owner reviewed the local preview,
confirmed ETS recovery and approved one operation. A fresh Safari
profile was created with an empty extension list and left on its start
page for first use. The foreground run used the reviewed Control host
and Task-227 client. Both processes exited 1. The operator journal was
empty and the client reported an inconclusive capture. Do not retry.

A separately authorized, read-only projection of the protected journal
verified the proposal binding at both ends. SHA-256
`a979658dd7c8663a8c05ec0b0a36b9ec254899f1a539c2551fb2e0fd598941d5`
covered 15,304 bytes and 106 complete records. From 16:20:47 UTC the
journal paired attempts and matching outcomes for indices 0 through 49,
including Device Control, 20 memory outcomes and the final object load.
The Before comparison was recorded between steps 9 and 10. The combined
restart, disconnect and retirement attempt (50 through 52) at 16:21:11
returned unknown at 16:21:20. The stop reason was
`download_journal.invalid_outcome`. The terminal result was
`download_link.restart` with quarantine and no physical success.
Step 53 did not run. The writer reported device and gateway closure.
The separate postcondition session was never started. The adapter
collapses several possible restart errors into that result. Timing
alone cannot identify
which acknowledgement or retirement condition failed.

### Independent incident observations · 2026-12-31

After both processes ended, the owner approved six read-only checks
before ETS recovery. From 16:23:10 to 16:23:16 UTC the serial, mask
and application matched. All three object states were Loaded and PID 14
was clear. A second, separately approved diagnostic repeated the serial
check and read the 13 previously qualified sections. All 20 individual
diagnostic sessions reported local device and remote gateway closure.
The sample completed at 16:24:31 UTC. All 868 address/value pairs
matched the planned memory writes. Exactly 50 bytes differed from the
original ETS baseline. These sequential observations cannot certify the
restart, supply missing journal records or release the After reader.

Private evidence is under `live-control220c-027`. The historical commands
were `python3 -IB recovery_read.py --before-restore` and
`python3 -IB incident_sample.py --one-incident-sample` after their
respective `--offline` checks. Do not repeat them. Recheck offline with
`shasum -a 256 -c observations.sha256` and
`python3 -IB compare_incident.py`. The manifest SHA-256 is
`b4a56f652c0902904270e9cc2b5a14ed78bbef07b6f988d86c89261c5a2d2d89`.
The comparison script SHA-256 is
`445658de6a77c0080b4935d4cdec49b50eb9a72bc412f0c8f6b6d10c4015b2bd`.

## Separate physical observation after restart uncertainty · 2026-12-31

The operator reported Off → On → Off for button one. A delayed update
of the stored Home Assistant history changed the initially empty query.
For 16:21:21–16:33:53 UTC the two selected groups contained a read and
an On response, then five commands from the intended source at
16:33:04–16:33:12 UTC. They alternated On, Off, On, Off, On. The last
four commands each had a matching feedback write from the selected
reporter. No separate feedback write followed the first On before Off.
The final reported state was On. The number of physical presses cannot
be inferred from the packet count.

The reported transitions occur within that sequence. Preserve all nine
writes without selecting a four-event subset. The stored history supports
the observed switching function. The source indications are unauthenticated.
This is outside the Task-174 receiver procedure and does not establish
a completed restart, independent After or AC-001.

The combined ascending query matched separate descending queries for
each destination without pagination. In the private incident directory
run `python3 -IB check_stored_incident.py`. The minimized capture SHA-256
is `ef1bbd2609f3231c03450c5db9dcd9ba1388961dec5f6c5f18e55950cbe70efe`.
The checker SHA-256 is
`10e363e8a594e38e084a863e3fb0ef5e015c43332a087c11ba4202792594d36e`.

## Recovery after restart uncertainty · 2026-12-31

The owner reported a successful manual ETS restore and separately
authorized one read-only comparison. On macOS 27.2.1 arm64 at editor
`4f4fe16` with the previously pinned Task-165 readers, 16:34:43–16:35:14 UTC,
the serial and application matched, all three states were Loaded and
Device Control was clear. All 13 sections matched the original ETS
sample across 868 address/value pairs. Exactly 50 bytes differed from
the test plan. All 19 sessions reported both closures and empty stderr.
The owner confirmed normal light and blind operation. Temperature
reporting was unverified. No additional restart or download was attempted.

In the private incident directory the single authorized command was
`python3 -IB restore_sample.py --one-restored-sample` after the
`--offline` check. Never replay it. Reproduce the offline comparison
with `shasum -a 256 -c restored.sha256` and
`python3 -IB compare_restored.py`. The manifest SHA-256 is
`496294efeb085e9a69539045c6fedbeb1d590e85e9a092ddac4965272fa17a51`.
Recovery PASS within this scope. The earlier download remains quarantined
and AC-001 remains open. ETS recovery is separate from the independent
download experiment.

### Temperature reporting after recovery

At 16:39:21 UTC the Home Assistant store recorded an incoming DPT 9.001
GroupValueWrite from the restored device address. Both the source/type
and destination queries for 16:35:15–16:39:35 UTC returned the same
single event. This passively confirms resumed reporting at that address.
It does not measure accuracy or authenticate the sender. No poll was
sent. The private metadata-only record `restored-temperature.json` has
SHA-256 `e052a5a2369d3566b015ae8739aea79fc0ef8b318c26b65615723fa301c46600`.

### Restart incident reconciliation and candidate · 2026-12-31

The operator approved one local comparison of the protected public
receipts. The predecessor and proposal matched, and the public credential
state was identical. Only the digest and comparison flags were retained.
The private `live-control220c-027/state.result` SHA-256 is
`0dcb27744e7233ecdf78cfed7da3760e793deb4c93452e7b65705ff5c910b178`.
Do not repeat the comparison. No device or archive operation was made.

The independent review found no basis for completing the stopped journal.
The pinned fork passed five restart tests with local peers, including
missing receipt, lost ACK, rejection and cancellation. These results
cannot diagnose the historical timeout. A fresh approved run must still
complete the combined operation and independent checks.

On macOS arm64 the private Task-197 build used editor
`de42816e4e90816fd636a707b071a17a9665d466` and the Task-233 fork pin.
In the Task-220 environment run the following checks with the private
pinned adapters. The staging command is historical and requires a fresh
exclusive destination.

```sh
cargo test --manifest-path "$PLAN_FORK/Cargo.toml" --locked --offline --features experimental-management-writes --test test_management_session basic_restart::
Y233="$W/restart-review"
G233=83cb7875f6595d164c12d7f3cd8cdc2271860d2360360a32242c4bdc13e5bfbe
python3 -IB "$Y233/test_foreground_candidate.py"
python3 -IB "$Y233/foreground_candidate.py" --stage-foreground restart233
python3 -IB "$Y233/foreground_candidate.py" --check-foreground restart233 "$G233"
python3 -IB "$Y233/test_foreground_candidate.py" --with-candidate restart233 "$G233"
python3 -IB "$Y233/foreground_candidate.py" --check-foreground restart233 "$G233"
python3 -IB "$W/trial233_preview.py" restart233 "$G233"
```

PASS for five staging tests, 29 mutation refusals, both clean checks
and the offline 54-step preview on a synthetic route. Git emitted
temporary directory fallback warnings. The signed host SHA-256 is
`33028ed5ca06673bf69d207dede33b0e1702cc75fa799bf230b4db9ecd8b58cc`.
The currently installed host was unchanged during this rehearsal.

The existing independent reader passed the 25 simulated journal cases
again. The observer passed all 32 synthetic handoff cases and the four
publication refusals. Commands were
`python3 -IB "$W/control-review/check_export.py"` and
`python3 -IB "$W/control-review/trial.py"`. No hardware receipt resulted.

### Recovered restart review preserved · 2026-12-31

The owner installed the [Task-235](Task-235.md) package. The installed
helper matched the qualified image and signature. It refused an empty
invocation. All five incident pins and the original diagnostic timestamp
matched. The owner separately approved and authenticated one archival
operation on macOS arm64 at editor `e745ac2`. The helper exited zero
with empty stderr and reported archival of an uncertain restart without
authorization. The former execution directory identity matched the
new archive. All six earlier archive directory stamps matched and the
original review names and staging directory were absent.

Private evidence under `restart-preservation-027` includes the results of
`python3 -IB verify.py before` and `python3 -IB verify.py after`.
The before snapshot SHA-256 is
`6ff5020af7392b1e280cfcf79a5008835988c19252d7165b2ea56113b20f1ef2`.
The helper stdout SHA-256 is
`4c55dea96755d96668d238f79cd1dc2c1e1f4ea4ae6f4a8cd7673ed735614b71`.
The pre-move checks and command are spent. No KNX access occurred.
The historical execution remains quarantined. AC-001 is still open.

### Restart diagnostic host activated · 2026-12-31

The owner installed the [Task-236](Task-236.md) candidate on macOS
arm64. Both host images and the updater matched the expected SHA-256,
CDHash, runtime signature, permissions and ownership. Before use the
operator script was corrected to pin the new local checker. The owner
separately authorized and authenticated one activation at editor
`49279e2`. The updater exited zero with empty stderr. It exchanged
the two expected inodes and retained the previous Control host. Both
older rollback identities and all seven archive directory stamps were
unchanged. No service start, device operation or new grant resulted.

The private `host-update-236` checks used `python3 -IB check.py before`
and `python3 -IB check.py after` from the repository root with the
checker path qualified. The latter matched the activation transcript.
The executed script SHA-256 was
`36fa3cc637d134d73ad20ba119e64487ef6f654e80738fd7c8daceadee37bfb3`.
Never replay this exchange. The new diagnostic cannot change the old
incident or release a physical success claim.

### New baseline and local connection · 2026-12-31

At editor `4e68c42` the owner confirmed unchanged firmware, the existing
switch and feedback associations and availability of the original ETS
configuration. The separately approved read-only run reproduced all 868
baseline bytes in 76 successful reads over 12,537 ms. The intended image
differs. Both sessions closed. Private `continuous-control-4` contains
the report with SHA-256
`bc255ece7c53f806b4f04b25750de32f519c2b93eb44ad33496b2797bb6a3721`.
The private commands were `python3 -IB measure_control4.py --offline`,
the same script once with `--one-continuous-read` and the resulting input
digest, then `python3 -IB check_control_before4.py`. Do not replay.

The owner separately authorized preparation and authenticated placement
and the local check on macOS arm64. The six files and 54 steps passed
inspection. Both local processes exited zero with identical receipts
and empty stderr. The unprivileged inspection preceded reconciliation
in this run. The private comparator checks that order and preserves
the original timestamps. Its self-test rejected 65 invalid combinations.
`python3 -IB compare_preserved233.py --compare-before` independently
recomputed the diagnostic digest. These records establish local readiness
only. AC-001 still requires a successful hardware run and functional test.

The owner authorized and authenticated one diagnostic archival. The
helper exited zero with empty stderr. The post-rename check
`python3 -IB compare_preserved233.py --compare-after` confirmed the same
socket identity and expected chronology. The new collector and host
share the Task-233 inventory. `python3 -IB collect.py --offline` passed
in the empty private run directory before any live start.

### Restart diagnostic review stopped before dispatch · 2026-12-31

At `c9a2aab` the owner confirmed the local preview, recovery availability
and one launch. The newly created Safari profile had an empty extensions
list and remained on the Start Page until the handoff. The owner saw the
device prompt and pressed Return. Both processes exited 1. The operator
journal was empty. The one approved local status check of the protected
journal found 337 bytes and exactly two complete records. The header
matched this proposal. A `download_journal.handoff_refused` stop at
index zero preceded any device step. No programming or restart occurred.
The continuous identity and baseline checks are separate read operations.

The journal SHA-256 is
`81a06a0c0ed43dfa6714a95bdffadc4a803b75671c15e0dfba4a3298dfd3995f`.
The identical second in the header and stop is inconclusive for duration.
In `device_dispatch.rs`, an absent input can return before refreshing
the clock. `device_before.rs` discards the specific input error.
The host exit marker was created ten seconds after the header by wall
clock. There is no evidence for attributing this to a 30-second timeout.

The separately authorized public receipt comparison confirmed predecessor,
proposal and unchanged credential state. Private evidence in
`live-restart233-027` includes both exit markers, `status.result`,
`state.result` and the checked scripts. Local controls used
`python3 -IB status.py --test` and `python3 -IB compare_state.py --test`.
The review is spent. Do not replay it. No functional proof or restore
was attempted. AC-001 remains open.

### Terminal correction reproduction · 2026-12-31

The owner reported using a correction key. The synthetic terminal
test now covers both common erase bytes within an otherwise correctable
line. Both return `Invalid`, restore the original settings and produce
no echo. Interrupts remain distinct. The observation is consistent
with the refusal. The protected record does not identify its cause.
The operator instructions now warn that line editing is unavailable.
No change to the installed input reader, firmware or device was made.

On macOS arm64, `python3 -B experiments/task166-download-review/verify_connected.py --terminal-only`
passed nine tests with synthetic inputs and no product fixture or peers.

### Refused restart host review archived · 2026-12-31

The owner installed the [Task-238](Task-238.md) local package. Its
receipt, image hash, signature, ownership, permissions and argument
refusal passed on macOS arm64. After expiry the five pins, original
socket time, seven archive identities and execution directory still
matched. The owner separately authorized and authenticated the one
[Task-237](Task-237.md) archival. Exit zero, empty stderr and the
expected receipt were confirmed. The prior execution directory is now
`replacement-refused-restart`, all seven earlier archive stamps are
unchanged and the original active names are absent.

Private `refused-restart-preservation-027` contains the checks and
receipts. The verification commands were `python3 -IB verify.py before`
and `python3 -IB verify.py after` with the private script path qualified.
The executed command file digest is
`5dd7af330d24ee9448c7024f7484004de028bdf0ee00780f413ff2520cb39e6f`.
Do not replay the action. This retired the local review only.

### Restart target acknowledgement timeout · 2026-12-31

At `3b0c984` the owner confirmed unchanged firmware, a fresh read,
then local preparation subject to a matching baseline. All 76 reads
matched the 868-byte ETS baseline in 12,560 ms. The private
`continuous-control-5` report SHA-256 is
`888842ed5cfd526f8fa318b00cd06b1d237ebeef221e09c7f2f28bc7dd719435`.
The original local comparison required the terminal record and process
exit in the same integer second. The final file modification preceded
exit by 23 ms across a second boundary. The revised check requires the
recorded second to match the file time, ordered boundaries, a duration
consistent with the observation and less than 500 ms of exit overhead.
It passed on the original evidence without another bus operation.

Six reviewed files, two matching local receipts and the independently
verified diagnostic archival preceded the new owner approval. The fresh
Safari profile had an empty extension list and stayed on its start page
until handoff. The owner approved the exact replacement once and confirmed
input. The installed host and collector used the Task-233 inventory.
Both exited 1. The operator copy was empty. A separately approved local
extraction of the protected journal reported 15,323 bytes, 106 records
and SHA-256
`67e3315967b9da9174d398ba6aa7bdd64b09b862303a5c3aa1d565a076886dc6`.

- PASS for matching outcomes 0 through 49 and the baseline marker.
- FAIL for the restart group. One intent at 50 through 52 was followed
  nine wall-clock seconds later by an unknown outcome, an invalid-outcome
  stop and `download_link.restart_target_ack_timeout`. The writer session
  closed and the terminal remained quarantined. No step 53 was recorded.
- At fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`,
  `src/transport/management_session/basic_restart.rs` waits up to three
  seconds for transport acknowledgement and retires the session before
  returning the saved error. The six-second quiet period is consistent
  with this interval. The error proves neither gateway receipt nor actual
  restart. The earlier generic failure remains unclassified.
- Independent incident reads after owner approval matched serial,
  application, three loaded objects and control zero. All 13 ranges
  matched the intended 868 bytes with 50 differing from ETS. All
  20 diagnostic connections closed. The owner observed off, on, off
  in the manual test. These observations cannot replace the required writer
  terminal, linked independent readback or passive four-event proof.

Private `live-restart233b-027` contains the approved status extract and
read-only observations. The local checks were `python3 -IB check_incident.py`
and `python3 -IB compare_incident.py`. The approved diagnostic scripts
ran once with `recovery_read.py --before-restore` and
`incident_sample.py --one-incident-sample` after their offline checks.
The five fork tests passed with simulated local UDP peers only.

```sh
cargo test --manifest-path "$PLAN_FORK/Cargo.toml" --locked --offline --features experimental-management-writes --test test_management_session basic_restart::
```

The grant is spent. No retry or automatic recovery. AC-001 remains open.

A delayed stored-telegram query for the two selected groups from
21:10:57 through 21:18:32 UTC returned nine incoming group writes.
The selected switch sent on, off, on, off, on. The feedback source
reported off, on, off, on. The final report differs from the owner's
reported final off state. Retain both observations. No subset was
selected to manufacture the required four-event window. The private
`stored-incident.json` digest is
`39c57edf1ae2588ef0e1380508b2a1fe2ab17545dacc81fcee00fd5965bc6990`.
`python3 -IB check_stored_incident.py` verified order, endpoints, DPT
and states. Functional acceptance remains inconclusive.

### Reported ETS recovery did not reproduce the baseline · 2027-01-01

After the owner reported restoration and authorized verification, the
read-only check at editor `55b7c73` ran from 08:33:21 to 08:33:51 UTC
on macOS arm64. Serial, application, three loaded states and control
zero matched. All 19 sessions confirmed cleanup. Recovery comparison
FAILED. All 13 memory ranges matched the post-incident test image.
Fifty of the 868 sampled bytes differed from the original across 12
ranges. A separate local comparison reproduced the same differences
against the earlier successful ETS restoration. That earlier sample
still matches the original baseline in every byte. The ETS operation
type and the reason for the discrepancy are unconfirmed.

In private `live-restart233b-027`, the commands were
`python3 -IB restore_sample.py --offline`, one authorized
`python3 -IB restore_sample.py --one-restored-sample` and
`python3 -IB compare_restored.py`. The final equality assertion failed
as intended on this mismatch. The `restored.sha256` manifest digest is
`efead1aa51b804f32fefe29910590a29aa7b3bc87ede9b93b4d66f32a2c976de`.
The directory name describes the requested check only. No write,
restart or retry was issued. Keep the incident quarantined.

### Corrected ETS target recovery · 2027-01-01

The owner reported that the first ETS operation targeted another switch
and corrected the selection. At 09:06 UTC the authorized read-only check
passed. Identity, application, control and all three loaded states matched.
All 868 bytes across 13 ranges matched both the ETS baseline and the
earlier successful restoration. The test image differs at 50 bytes.
All 19 connections closed with cleanup confirmed. No write or restart
was issued. The other switch was outside the check.

In private `live-restart233b-027`, ran
`python3 -IB restore_followup.py --offline`, once
`python3 -IB restore_followup.py --one-restored-sample`,
`python3 -IB compare_followup.py` and `shasum -a 256 -c followup.sha256`.
The manifest for `restored-followup` has SHA-256
`e601b397a8edd9d282e42adf0d42bf1936bbb5e5aa39e88d3e5552fa835684b3`.
Recovery is verified within the sampled scope. Task-027 remains blocked
on restart confirmation and correlated functional evidence.

### Functional proof rehearsal after recovery · 2027-01-01

At editor `75fba3a` on macOS arm64, the Task-174 observer and Task-165
writer pins passed independently with Rust 1.99.1. Six policy cases,
four loopback feedback cases and five loopback restart cases passed.
The exported reader passed 25 simulated cases. The observer passed 32
synthetic link cases and four publication refusals. Git reported a
temporary directory fallback during the export. Private logs are in
`live-restart233b-027` under the names `function-recheck.log`,
`reader-recheck.log` and `observer-recheck.log`.

```sh
python3 -IB poc/product-download/function-proof/verify.py --loopback
cargo test --manifest-path "$PLAN_FORK/Cargo.toml" --locked --offline --features experimental-management-writes --test test_management_session basic_restart::
python3 -IB "$W/control-review/check_export.py"
python3 -IB "$W/control-review/trial.py"
python3 -IB "$W/live-restart233b-027/check_stored_incident.py"
```

The prior five commands spanned 4.589 seconds. Their cause remains
unknown. For a new trial require a successful writer, linked independent
readback and confirmed retirement. Establish the initial physical state,
then cue two separate brief presses several seconds apart within one
30-second observation. Stop on unexpected behavior. Keep the entire
window, including any extra events. Require both independent reports,
a return to the initial state, confirmed closure and the owner's physical
observations. Hardware NOT RUN in this rehearsal. AC-001 remains open.

### Local receipt comparison and observer rehearsal · 2027-01-01

The owner approved a single local comparison of the original public
receipt and the spent replacement receipt. The pinned comparison ran
once at editor `56ec980` after `/usr/bin/python3 -IB compare_state.py --test`.
The earlier receipt and exact plan matched. The public credential was
unchanged. In private `live-restart233b-027`, `comparison.finished`
records completion. The SHA-256 of `state.result` is
`b01270b3cc04021425f4430ba00b6f3ad458d7477f539732518320f9918efa73`.
The comparison grant is spent. No archive move or device contact.

With the Task-173 observer pin on macOS arm64, the actual command
passed 22 local tests, three simulated UDP peer cases and 32 synthetic
link checks. The historical route check passed ten negative controls.
Private log `observer-loopback-recheck.log` records the rehearsal.
No live function or current wiring is inferred.

```sh
python3 -IB poc/product-download/function-proof/observer_check.py --loopback
python3 -IB "$W/verify_function_route.py"
```

### Timeout helper installation and restart ambiguity · 2027-01-01

The owner installed the Task-240 candidate. At editor `27b3643`,
`python3 -IB "$R239/compare_pins.py"` matched all five measurements
and the original diagnostic timestamp. In the private directory
`restart-timeout-preservation-027`, `python3 -IB verify.py before`
confirmed the installed image and signature, rejected an empty invocation
and recorded the eight earlier directory identities in `before.json`.
This check did not archive anything or authorize a device operation.

The five existing restart tests and five supplementary observations
passed with only owned IPv4 loopback peers on macOS arm64. The experiment
exported the clean Task-165 fork at
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and appended test cases
only to the exported integration test. Production code was unchanged.
Use the Task-239 toolchain, export `PLAN_FORK` and run `/bin/bash run.sh`
in a fresh private copy of `live-restart233b-027/restart-observations`
containing only the two input files.

| Private file | SHA-256 |
|---|---|
| `cases.rs` | `caafdb4f6532a2d84b322cd8eaeead53e005227e34376167af159c4acc784b66` |
| `run.sh` | `2e0dd7fc97c49515d29ac39b669793cbc5bf7ed4f20c736a0b873987d3334242` |
| `run.log` | `e85c181dfab93b40f6f4737b96978f4f921fb25de0cc7e8a57ebdbeead1bffe7` |

| Simulated observation | Returned error | Session |
|---|---|---|
| Neither gateway receipt nor target ACK | TargetAckTimeout | Closed |
| Receipt and positive network confirmation without target ACK | TargetAckTimeout | Closed |
| Target ACK only after the disconnect request | TargetAckTimeout | Closed |
| ACK with the wrong sequence | TargetSequence | Closed |
| Missing target ACK followed by negative disconnect confirmation | NetworkRejected | Uncertain |

All five attempts retained an unknown outcome. The first three cases
produce the same recorded category. The physical timeout alone cannot
distinguish them. A failed retirement can supersede the earlier error.
No new hardware operation occurred and AC-001 remains open.

### 2027-01-01 UTC · Restart timeout preservation PASS

At editor revision `d11a130163a71c0e80f56dce24694ef2a3f7d0c9` on macOS,
`python3 -IB "$R239/compare_pins.py"` matched all five pins. In the private
`restart-timeout-preservation-027` directory, `python3 -IB verify.py before`
passed. The operator separately approved one `archive-timeout.command`
execution. Its exit status was 0 with empty stderr, archived=true,
restart_timeout=true and authorization=false. An early check during staging
refused the transient state. After exit, `python3 -IB verify.py after`
confirmed the execution directory identity under `replacement-restart-timeout`,
absence of staging and former active names, and unchanged stamps for all
eight earlier archives. No operation was repeated. No bus access occurred.
The historical timeout remains unresolved for AC-001.
