# Task-176: Prepare a non-authorizing replacement selection from independent evidence

| Field | Value |
|---|---|
| Task ID | Task-176 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS file preparation and reader round trip |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-170](Task-170.md), [Task-172](Task-172.md) are Done.
[Task-027](Task-027.md) DR-002 requires an exact selected proposal.
The [replacement host](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check)
reads protected selection and host records. The only existing producers
are synthetic tests and a private manually assembled draft. Build a
separate unprivileged Rust preparation command for this one operation.

## Requirements and acceptance

- [ ] AC-001. Accept only explicit local preparation. Validate fixed,
  bounded, private inputs for the registered product, selected material,
  preceding operation digests, independently supplied baseline and host
  identity pins. Reject unexpected fields, changed input, unsafe files,
  incomplete evidence, inconsistent targets or unstable start.
- [ ] AC-002. Reuse the existing plan compiler, comparison and operator
  review. Derive the exact selection and host bytes for the check-only
  host. Use exclusive output creation, avoid exposing sensitive inputs
  in messages and never replace or activate an existing selection.
- [ ] AC-003. Show that the actual reader accepts the generated files
  with a synthetic predecessor and independently supplied sample.
  Verify rejection of changed files, pins, state, times and repeated use.
  Keep human review, installation and observation strictly separate.

## Tests and limits

Exercise the standalone command, locked offline proofs, synthetic
connected regression, lint, formatting and repository checks. The
command must not require or accept credentials, a live route connection
or a protected store. No installation, programming, service startup or
approval. Caller-provided digests cannot establish provenance or current
device state. A separate protected host must still validate the installed
inputs, fresh observations and actual operation.

## Completion record

Pending.
