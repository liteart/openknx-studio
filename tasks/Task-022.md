# Task-022: Record PoC B hardware read-write evidence

## Subject

Record PoC B hardware read-write evidence

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-022 |
| Status | Done |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knust-fork / examples and PoC report |
| Owner | Unassigned |
| Requirement references | [R-004](../docs/REQUIREMENTS.md), [R-010](../docs/REQUIREMENTS.md), [R-022](../docs/REQUIREMENTS.md), [R-023](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Execute the minimal device-management experiment and publish its exact supported service evidence.

## Detailed Requirements

- DR-001: Use a registered installation, including the household installation, and an explicit operator-approved run under [ADR-022](../docs/ADR-022-household-testing.md).
- DR-002: Record fork commit, features, gateway/device identity, original/new/restored values, and redacted protocol traces.
- DR-003: Verify cleanup and report any uncertain device state.
- DR-004: Distinguish simulator coverage from actual hardware coverage of each primitive.
- DR-005: Do not label this a complete application download.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [x] AC-001: Read, write, verification and restoration are evidenced on the reference hardware.
- [x] AC-002: The report names all untested low-level services.
- [x] AC-003: The PoC outcome is reproducible and tied to the tested revision.

## Dependencies to Other Tasks

- [Task-018](Task-018.md): Read and identify the reference device through KNX management. Required predecessor behavior/evidence must be accepted.
- [Task-019](Task-019.md): Implement minimum generic KNX property reads. Required predecessor behavior/evidence must be accepted.
- [Task-020](Task-020.md): Implement an explicitly authorized reversible property write. Required predecessor behavior/evidence must be accepted.
- [Task-021](Task-021.md): Add only the selected profile memory and load-state primitives. Required predecessor behavior/evidence must be accepted.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Hardware: perform the approved reversible sequence.
- TEST-002: Failure review: inspect at least one simulated timeout/denial path.
- TEST-003: Evidence review: missing read-back or restoration prevents the intended PASS.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knust-fork / examples and PoC report**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Contains explicit real-device qualification or execution-path tests. Physical writes require a separately recorded human lab grant, exact target identity and recovery plan; defaults remain offline/read-only.

## Out of Scope

No product compiler, MCP server, or application programming claim.

## Risks and Blockers

Unavailable hardware or approval means the hardware result is NOT RUN/INCONCLUSIVE, never inferred from simulator tests.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

## Completion Record

### Evidence review — 2026-12-29

Tasks 018 through 021 are Done. The [PoC B report](../docs/POC-B-DEVICE-MANAGEMENT.md)
records the tested revisions, redacted observations, private pins, failure
review, cleanup limits and reproduction commands. Task-020's approved
property sequence remains valid as owner-reported evidence for that
operation. The four read plans share its recorded endpoint and address.
ADR-022 makes that household run eligible for acceptance. The reviewed
upgrade receipt matches the installed service file. All 14 file-backed
sections match the archived export. See `e49af54` for the comparison and
its limits. It does not identify the running process retrospectively.

| Field | Current result |
|---|---|
| Implementation / report status | Done for the approved reference property operation. No new device contact. |
| Source commit(s) | Editor evidence tests `67d2b42c85b6251c1d89a71056943ba78a9a822f`. Archived service source `de571a6a582c87a0af8386c7431968037e8d1ba5` and fork `4d296afb0906d17b6724b56c912f2e9e3f6680a5` with only `dpt`. |
| Tests executed | TEST-001 PASS by review of the Task-020 owner-reported physical run. TEST-002 PASS with 23 loopback tests. TEST-003 PASS with two synthetic cases and the private transcript check. Root workspace 58 passed, one private test skipped by default and run separately. Formatting and Clippy passed. |
| Evidence location | PoC B report above and `private/evidence/task022-poc-b-20261229/` |
| Acceptance criteria met | AC-001 through AC-003 within the scope of the redacted service evidence. |
| Technical outcome | PASS for the reported sequence, restoration and cleanup. Current device state is unknown. |
| Gate outcome, when applicable | Task-022 prerequisite met. No phase approval. |
| Reviewer | Independent agent review of inventory, transcript tests and bounded acceptance under ADR-022. |

The consumed one-shot plan cannot be replayed. Task-027 requires its own
device checks, recovery record and exact operator-approved download plan.
