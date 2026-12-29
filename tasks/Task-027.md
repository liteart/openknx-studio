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
- [ ] AC-002: Evidence links the original KNXPROD hash, editor/fork commits and plan/image hashes.
- [ ] AC-003: Failed/uncertain steps are reflected in the result and do not count as a verified download.

## Dependencies to Other Tasks

- [Task-022](Task-022.md): Record PoC B hardware read-write evidence. Required predecessor behavior/evidence must be accepted.
- [Task-026](Task-026.md): Assemble the minimum complete reference download plan. Required predecessor behavior/evidence must be accepted.
- [Task-004](Task-004.md): Register reference artifacts and the test environment. Required predecessor behavior/evidence must be accepted.
- [Task-165](Task-165.md) is required for the hardware path. The separate offline failure proof uses the accepted Task-026 simulator.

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

The private review reused the pinned Task-158 trace checks and the Task-025
sparse address and association checks. The earlier trace gives a six-byte
serial with matching manufacturer prefix. Require the same serial on a
fresh physical read. The former object 0 operated blinds. Never transfer its
old address to the new switch output. The earlier linked switch and the
home automation ceiling light use different addresses. Confirm the intended
recipients before binding. A temporary one-link image removes the other
associations, including blind control and temperature reporting. Record
these effects and verify the restore source with the operator.

This review supplied no live identity, new operation grant or executor.
The hardware tests remain blocked. Task-028 remains closed.
