# Task-191: Preview the exact replacement and recovery text before the timed review

| Field | Value |
|---|---|
| Task ID | Task-191 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / offline replacement preparation |
| Requirement references | [R-010, R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline private files, exact proposal comparison and refusal checks |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-168](Task-168.md), [Task-176](Task-176.md), [Task-183](Task-183.md), [Task-190](Task-190.md) are Done.
[Task-027](Task-027.md) involves a 54-step proposal and two private
operator records. The locked Before and execution allowance consume
much of the live review session. The operator needs to inspect the exact
proposal, affected functions and recovery instructions ahead of time,
without consuming a challenge or starting any service. Read
[the preparation contract](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files),
[the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[the dispatch limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Add an explicit unprivileged offline preview for the
  device purpose only. Rebuild the same review as the preparer,
  including the original proposal digest, expected baseline, all steps,
  effects and manual recovery. Require the exact previously prepared
  selection and host bytes and recheck their source inputs.
- [x] AC-002. Provide a private, bounded and readable local document
  with literal fields, no executable content, credentials, network
  references or approval controls. Mark the preview and expiry clearly.
  Never overwrite a file. Verify the rendered bytes before reporting a
  digest. Do not disclose household details in diagnostic output.
- [x] AC-003. Refuse stale, unsafe, changed, mismatched, rehearsal
  or incomplete material. Keep the original preparation command and
  files unchanged. Previewing cannot submit a review, start the operator
  clock, authorize a device or renew a deadline.

## Required checks

Test the full reconstruction and exact byte comparison with the
operator view, including hostile text, host and material substitution,
expired times, file controls and repeated requests. Run the offline
preparation, browser and protected integration checks. Include a
private CLI trial with the registered product where available.
Record commands and hashes. Keep all private inputs and the document
outside Git. No installation or live operation is in scope.

## Completion record

### Technical acceptance · 2026-12-29

Source `e68a5a21a9f85da30f0bd9926015b32f87727a48` on macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6,
Node v25.6.1. Independent static review reported no material finding. The proofs used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.

The original binary refused the new option with `Arguments`. The
new offline preparer reconstructs the device review from all five
private files. It checks the exact selection and host bytes and
retains the original file safety policy. The synced output is an
exclusive 0600 HTML file capped at 128 KiB. The success message
contains the SHA-256 of the verified document. Literal placeholders
and line breaks in operator text survive rendering. The proposal
digest is separate from the document digest.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | PASS 69 offline cases and 1 argument case |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 114 connected, 7 browser and 9 terminal cases using temporary peers |
| `python3 -IB "$PLAN_BUILD/preview_trial.py"` | PASS original preparation and device preview in a temporary private directory |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify.py experiments/task166-download-review/verify_connected.py` | PASS |

The private wrapper (SHA-256
`a2763172180126b5f4ba436c90b11840d658b3dfa606b8a7ecadb4ac0a5ba5e8`)
used the registered product and historical private observations
with a synthetic route and executable pins. It reran the original
5 argument, 16 data and 10 file-policy refusals and checked the
two predicted preparation outputs. It then verified all 54 proposal
steps, effects, manual recovery text, UTC display, stylesheet hash,
unchanged inputs, diagnostic redaction and 7 preview refusals.
The tested binary had SHA-256
`2b8df99b69de8cf1163499f9390e4ccd6e87081bae161edc3364bbc1a1938f94`.
The ephemeral document had SHA-256
`86d38816641ede73cce7db53a44b12d2ddc05e344033ba3c0e600086458077f0`.
Rebuilding with another expiry or host changes the output.

Safari desktop displayed a separate six-step synthetic template sample
with the warning, wrapped digest, time limits and both text sections.
No household document was opened in the browser. Printing, a live
review, cross-account installation, hardware, physical recovery and
maintainer acceptance were NOT RUN.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `191-red.log` | `b492688cfc61c5e10c183892617c4b8297034a7ecb595a69dc2b62b1510820f3` |
| `191-offline.log` | `2bd831a2ec43ce620431e2b303d6e04681f3674297a5a51659e603abe78583bd` |
| `191-connected.log` | `307084e4e027ab115b047aba59dc4be8647c0c01ea00c605f46c97f213eceeb6` |
| `191-private-cli.log` | `657336f3c8394712a1e94c5556ace9a09e919b9974cf3eb16bca9bd43f96f62c` |
| `191-root.log` | `55961c0d0f4a9f75dc7ea13419204469519c3562694bac8b2b950a13793d03f6` |
| `191-archived.log` | `4fb1c4d8cdef02b26fe3176c7139d206818132f26378409bae667a2fdc143d64` |
| `191-browser.log` | `9856b31967c3490cf467654908c5249f024cec461fc6624cb3b6f9b3007d01f0` |
