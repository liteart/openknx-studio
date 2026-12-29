# Task-176: Prepare a non-authorizing replacement selection from independent evidence

| Field | Value |
|---|---|
| Task ID | Task-176 |
| Status | Done |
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

- [x] AC-001. Accept only explicit local preparation. Validate fixed,
  bounded, private inputs for the registered product, selected material,
  preceding operation digests, independently supplied baseline and host
  identity pins. Reject unexpected fields, changed input, unsafe files,
  incomplete evidence, inconsistent targets or unstable start.
- [x] AC-002. Reuse the existing plan compiler, comparison and operator
  review. Derive the exact selection and host bytes for the check-only
  host. Use exclusive output creation, avoid exposing sensitive inputs
  in messages and never replace or activate an existing selection.
- [x] AC-003. Show that the actual reader accepts the generated files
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

### Technical acceptance · 2026-12-29

Editor `53e184baea86a1017fe5f72b431752e27d544dd5`, macOS 27.2.1 arm64, Rust 1.99.1 and Node v25.6.1.
See the [preparation format](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files),
[Task-170 pins](Task-170.md#technical-acceptance--2026-12-29) and
[archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
The first test build lacked a test-only lease import. The corrected
tests pass generated records through the historical reader, material
compiler and code identity comparison using synthetic evidence. Independent static review passed.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 53 common and one client test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 68 including common cases and six client tests passed with local sockets |
| `node --test experiments/task166-download-review/review_test.mjs` | 52 passed |
| In Task-153, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey`, `node --test browser_test.mjs` | 9, 1 and 9 passed |
| Five Task-172 command denials, rustfmt, locked offline Clippy with warnings denied, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The private CLI trial `python3 -IB private/evidence/task027-download-20261229/try_preparation.py`
compared both outputs byte for byte against an independent rendering
using historical observations, a documentation gateway and a synthetic
checker. Five invalid invocations, sixteen data variants, ten file
permission and link cases, a conflicting host file and a rerun failed
without overwriting the inputs or disclosing their content. Trial source
SHA-256 `791513031897744f8cd9c0ee79050082a9ff74cee4a38bb4282dfa9f1e85f39e`.
No installation, actual enrollment, current observation, approval or
hardware operation occurred.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `t176-compile-proof.log` | `92a4f44f5a6cdc6955cf13da62ead9230202962f9ec8619ca26019dd1e40fced` |
| `t176-compile-cli.log` | `3f0a5be3a88f601185bde4fd7800d00459d851605bc17d31ced6df4c89fa9d77` |
| `t176-qualified-local.log` | `4ce90aed22ee92fff39fa51c20d7ad17bd3292bf00044cb7f567afeed6f86850` |
