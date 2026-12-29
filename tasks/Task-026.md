# Task-026: Assemble the minimum complete reference download plan

## Subject

Assemble the minimum complete reference download plan

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-026 |
| Status | Done |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knx-editor / poc/product-download load plan |
| Owner | Unassigned |
| Requirement references | [R-004](../docs/REQUIREMENTS.md), [R-010](../docs/REQUIREMENTS.md), [R-021](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Build an explicit ordered plan for the chosen product without conflating it with protocol transmission.

## Detailed Requirements

- DR-001: Include required preconditions, application segments, parameter/group tables, load-state transitions and postconditions for the one verified profile.
- DR-002: Express operations through the fork public services and record the pinned API revision.
- DR-003: Reject unknown mandatory operations and incompatible target descriptors.
- DR-004: Separate pure plan construction from execution and require an explicit dry-run review.
- DR-005: Define safe cancellation/recovery limits; do not promise arbitrary rollback.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [x] AC-001: The offline plan accounts for every required selected-profile operation.
- [x] AC-002: Unknown steps or wrong target identity prevent execution eligibility.
- [x] AC-003: A reviewer can see the exact intended writes before hardware is contacted.

## Dependencies to Other Tasks

- [Task-021](Task-021.md): Add only the selected profile memory and load-state primitives. Required predecessor behavior/evidence must be accepted.
- [Task-024](Task-024.md): Encode a minimum parameter change into the reference image. Required predecessor behavior/evidence must be accepted.
- [Task-025](Task-025.md): Compile one group and object association for the reference device. Required predecessor behavior/evidence must be accepted.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Unit: ordering, missing segment/transition and unsupported operation.
- TEST-002: Simulator: execute the plan against the selected peer and verify expected sequence.
- TEST-003: Negative: wrong mask/application causes zero writes.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knx-editor / poc/product-download load plan**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Offline implementation/review by default. Any stated hardware observation is separately opt-in; this task is not blanket permission for device writes or remote publication.

## Out of Scope

No universal load interpreter, Git persistence, or production approval system.

## Risks and Blockers

None beyond listed prerequisites. Unsupported or undocumented behavior must be recorded and must not be guessed.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

## Completion Record

| Field | Result |
|---|---|
| Implementation and report | Done on 2026-12-29 for the offline Glass Lite D12F profile. Tasks 021, 024 and 025 were Done. No phase gate applies. |
| Source | Editor `c61d05f5395ac2b27b7b9099f35372c48452eb4c`, based on `6e4c4d580f516c1659f8a4b52ab6086f9b8d161c`. The proof links local knust `4cc15e1af93f5570fafc57676520f0441895b349` and the independent Task-158 knx-sim 0.12.0 from `849c79b9da224f4e36e08e3b62dbd928a254b6f1`. |
| Tests | PASS on macOS 27.2.1 arm64, Rust 1.99.1. Formatting, locked offline Clippy with warnings denied, 72 ordinary and 10 private tests, one separate in-memory peer test, scope and whitespace checks. |
| Evidence | [Plan, checks, exact commands and recovery limits](../docs/POC-C-DOWNLOAD-PLAN.md). Private directory `private/evidence/task026-plan-20261229` contains `verified.log`, `peer.log`, `tested-files.sha256` and `preview.txt`. |
| Acceptance | AC-001 through AC-003 and TEST-001 through TEST-003 PASS for this profile. |
| Review | Independent verification and critical source review PASS. No human operation approval or gate decision. |
| Limits | Physical download, live route qualification, Windows, independent device checksum and functional checks NOT RUN. |

### Observations

- **AC-001 and TEST-001.** One strict 22-control procedure produces 54
  ordered steps with the additional preconditions, transfer operations
  and postconditions. Tests reject missing segments, changed attributes,
  absent or reordered transitions and unknown operations. The first
  private qualification test exposed an incorrect assumption about the
  inspection format. The validator now requires the actual IR version 3.
- **TEST-002.** The selected in-memory System 7 peer completed 49 numbered
  exchanges followed by basic restart and disconnect. The 39 writes cover
  18 load controls, one Device Control write and 20 memory blocks. The
  peer reported all three objects Loaded, matching object and parameter
  hashes and one transmit association for object 0 to synthetic group
  `1/2/3`. The first experiment called the device directly and saw only
  one response. The simulator's virtual bus supplies the preceding ACK.
  The final proof requires both ACK and reply for each numbered exchange.
- **AC-002 and TEST-003.** A mismatched mask, mismatched application
  version or unknown route each produced zero configuration writes.
  Unqualified source changes and Secure-required inputs cannot yield a
  reviewed plan. The peer uses synthetic identity and authorization data.
- **AC-003.** The private preview lists every intended write, including
  all 868 memory bytes, without filling the reserved gaps. Changing the
  target address, serial, startup time or binding invalidates the reviewed
  digest. A digest match allows offline inspection only.

### Reproduction pins

| Item | SHA-256 |
|---|---|
| Registered Glass Lite product archive | `c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9` |
| Application XML | `8b4142ac7d695e0d8536525a23781ecd45ddb52650d88d90627f2782eeb272a8` |
| Editor PoC lock | `5f969cd076dd29e04fc4b821dbcfd708d31c62e1be1f14796c59c2b1e3389392` |
| Fork lock | `b616b2a878eda527d603d8cc33f183b52ce47fa1eb10d8285d43952d0038b993` |
| Simulator source and manifest inventory from `verify.sh` | `2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138` |
| Three-second one-link plan | `4aa5efcbc7d3faaa9ad30b04b0c3d6d9855a3b44f8ec90678edcb442a17a61a2` |
| Private example output including the digest line | `1e1821ffd7ae8a82146b00f28f0194e502d36bc40fd6e1258d75a647c33e1d6b` |

Editor checks also ran `python3 -B scripts/check_project_scope.py` and
`git diff --check`. The public type baseline and the local fork have
identical address and DPT sources, checked with
`git -C "$PLAN_FORK" diff --exit-code 287bd5c 4cc15e1 -- src/protocol/address.rs src/protocol/dpt`.
The separate proof keeps local paths out of the Cargo manifest and lock.
Hardware work in [Task-027](Task-027.md) still depends on
[Task-022](Task-022.md) and independent authorization.
