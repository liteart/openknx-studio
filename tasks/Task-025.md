# Task-025: Compile one group and object association for the reference device

## Subject

Compile one group and object association for the reference device

## Metadata

| Field | Value |
|---|---|
| Task ID | Task-025 |
| Status | Done |
| Stage | PoC |
| Priority within stage | P0 |
| Component / Git project | knx-editor / poc/product-download compiler |
| Owner | Coordinator and Rust implementer |
| Requirement references | [R-004](../docs/REQUIREMENTS.md), [R-010](../docs/REQUIREMENTS.md), [R-020](../docs/REQUIREMENTS.md), [R-024](../docs/REQUIREMENTS.md) |

## Description

Generate the minimal product-defined group/address/object table changes needed to prove a functioning connection.

## Detailed Requirements

- DR-001: Select one active compatible communication object and one valid non-secure group binding.
- DR-002: Use the documented reference profile for table contents, object number/flags and transmit association ordering.
- DR-003: Use knust public address/DPT codecs where protocol encoding is required; do not duplicate wire codecs.
- DR-004: Preserve unrelated entries and reject capacity overflow or ambiguous object identity.
- DR-005: Emit deterministic offline tables with a human-readable association summary.

## Non-functional Requirements

- NFR-001: Apply the repository/language ownership rules in [AGENTS.md](../AGENTS.md) and [ARCHITECTURE.md](../docs/ARCHITECTURE.md); do not add a temporary implementation in the wrong component.
- NFR-002: Use English for owned documentation, identifiers, comments, test names and commits. Production human-facing messages use resource keys and the English fallback; serialized technical values remain locale-independent.
- NFR-003: Keep the implementation minimal and reference-specific. Do not add full MCP, Git/cache infrastructure, a general editor UI, Secure, or legacy support merely to complete this experiment.
- NFR-004: Required tests must have reproducible inputs and actual evidence. Unavailable Windows/hardware/rights are recorded as blockers or NOT RUN, never inferred PASS.

## Acceptance Criteria

- [x] AC-001: The selected object maps to the intended group with correct flags/order for the profile.
- [x] AC-002: Capacity and identity errors block output.
- [x] AC-003: The artifact contains no hidden auto-renumbering.

## Dependencies to Other Tasks

- [Task-023](Task-023.md): Parse only the selected KNXPROD application for PoC C. Required predecessor behavior/evidence must be accepted.
- [Task-024](Task-024.md): Encode a minimum parameter change into the reference image. Required predecessor behavior/evidence must be accepted.

**Required phase gate:** None; execute only satisfied prerequisites and approved lab actions.

A completed report with FAIL/INCONCLUSIVE or a gate with NO-GO does not satisfy a required successful proof. Required external inputs and side-effect permissions remain separate prerequisites even if a manifest/documentation task is complete.

## Required Tests

- TEST-001: Unit: zero/one entry, duplicate, capacity boundary and wrong object.
- TEST-002: Golden: expected table bytes from reviewed evidence.
- TEST-003: Determinism: same binding yields identical output.

Use [TEST-STRATEGY.md](../docs/TEST-STRATEGY.md) and record the actual commands, source revisions, fixture hashes and outcomes. Do not replace a required hardware test with a simulator and keep the same claim.

## Deliverables

- The smallest implementation or review artifact for **knx-editor / poc/product-download compiler**, with the specified tests and no unrelated refactor.
- A task result/evidence record identifying actual source commits, inputs, platform, test outcomes and remaining limitations; use the supplied templates.
- Updated public contracts, localization resources or support records only where this task changes them. Any scope change requires an ADR and corresponding task/test updates.

## Side Effects and Authorization

Offline implementation/review by default. Any stated hardware observation is separately opt-in; this task is not blanket permission for device writes or remote publication.

## Out of Scope

No full semantic graph, group-address allocator, multicast router configuration, or live telegram test.

## Risks and Blockers

The verified scope is an unlinked reference plus one transmit association. Existing device configurations and general group allocation remain unsupported.

See [RISKS-AND-INPUTS.md](../docs/RISKS-AND-INPUTS.md). Do not guess missing application IDs, protocol layouts, device properties, credentials, SDK rights or hardware outcomes.

## Completion Record

| Field | Result |
|---|---|
| Implementation / report status | Done on 2026-12-28 for one non-secure Glass Lite transmit association |
| Source commit(s) | Editor `4315ca4749036617e82d725c488b2f45c4847720` on `53ac522b17586edfcf51b1d4fa1227a1fb28a9cf`. Unchanged knust fork baseline `287bd5c94644688ac2eb93bf09f10a37bc509e0c` |
| Tests executed | PASS on macOS 27.2.1 arm64 with Rust 1.99.1. Formatting, Clippy with warnings denied, 25 unit tests, 41 integration tests, eight explicitly enabled private tests, feature inspection, scope and whitespace checks |
| Evidence location | [Profile, vectors, source hashes and reproduction commands](../docs/POC-C-ASSOCIATION.md). Private log `private/evidence/task025-glass-lite-20261228/verification.log`, SHA-256 `223050a340ea6e566f3318a375b2760654f4d067f621522e4396a27ecaa65b90` |
| Acceptance criteria met | AC-001, AC-002 and AC-003 PASS within the selected zero or one binding profile |
| Technical outcome | Offline compilation and independent in-memory System 7 table decoding PASS. No complete device image or executable operation |
| Gate outcome | None required or advanced. Windows, Linux, live telegrams, device programming and a new ETS capture NOT RUN |
| Reviewer | Independent input review, verification and critical source review PASS |

### Acceptance evidence

- **AC-001 / TEST-002.** The golden comparison combines the unlinked
  [Task-158](Task-158.md) table and the complete descriptor of object 0
  from a separate linked recording with a synthetic single group.
  The independent simulator table reader resolves object 0 to `1/2/3`
  as its sole send address, with one-bit size, communication and transmit
  enabled and read and write disabled. Removing communication prevents
  sending. The single-link case is a projection without a direct ETS capture.
- **AC-002 / TEST-001.** Empty, one-entry, duplicate, multiple-entry,
  capacity, arithmetic, identity, type, mask, flag, cancellation and
  Secure-required cases exercise the rejection boundary. The compiler
  omits the two individual-address bytes and unused address and
  association entries. It preserves the entire object table tail.
- **AC-003 / TEST-003.** Repeated calls reproduce all chunks and the
  structured summary. Changing the synthetic address to `15/7/255`
  preserves the object number, association and object bytes. The public
  API has no numbering or reassignment step.

This profile starts from the neutral four-fold reference without group
links. Existing links, other object references and general association
ordering remain outside the proof. [Task-026](Task-026.md) still depends
on completion of [Task-021](Task-021.md).
