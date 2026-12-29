# Task-194: Deliver one closed writer journal over the reviewed operator connection

| Field | Value |
|---|---|
| Task ID | Task-194 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Connected temporary broker, private filing and independent reader handoff |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-181](Task-181.md), [Task-186](Task-186.md), [Task-187](Task-187.md), [Task-188](Task-188.md), [Task-190](Task-190.md), [Task-192](Task-192.md), [Task-193](Task-193.md) are Done.
[Task-027](Task-027.md) needs the verified writer journal in the
operator's independent reader directory. The protected originals and
the assertion must stay private to the service. A digest alone cannot
reconstruct the file. Read [the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[terminal release](../docs/POC-C-DOWNLOAD-PLAN.md#terminal-records-and-release),
[the device reader](../docs/POC-C-DOWNLOAD-PLAN.md#independent-device-after-selection)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Use a distinct capture request on the fixed authenticated
  operator socket for the exact device proposal. Require an explicit
  unprivileged recipient and private file reservation before admission.
  Keep the browser receipt, one submission, original clocks and
  foreground authorization constraints. No additional approval path.
- [x] AC-002. Deliver only the exact checked, synced journal for a
  successful terminal and confirmed closures. Carry the original
  authenticated connection through the operation. Bound the one-way
  transfer and reserve time without extending any operational limit.
  Do not transfer credentials, assertion bytes, raw device contents or
  arbitrary paths. No relaxation of the protected store permissions.
- [x] AC-003. The client must check the peer, exact proposal, complete
  frame, digest, EOF and private destination, sync and re-read the file
  before reporting a match. No automatic retry, overwrite or subsequent
  readback. Partial results and one-sided delivery require reconciliation.

## Required checks

Build the connected code and run end-to-end tests with disposable
operator credentials and the same local simulated device. Compare the
exact file with the protected bytes and check the independent reader.
Test errors before admission, missing or incomplete transfer, wrong
peer, proposal or content, extra data, cancellation, timeout and
destination changes. Retain the earlier browser and diagnostic tests.
No installed activation, physical writer command or real hardware
operation is in scope.

## Completion record

### Technical acceptance · 2026-12-29

Source `6d4093d9822d65ade89f5b0751391fb9b8ac3790` on macOS 27.2.1 arm64 with Rust 1.99.1,
Python 3.14.6 and Node v25.6.1. Independent static review reported no material finding.
See [the delivery contract](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account).

The old `task169-replacement-review` refused `--review-and-collect`
with 64 ASCII ones as an unknown command. Seven invalid argument
cases against the new connected binary returned exit 1 with
`Arguments`, empty stdout and no files in a fresh private directory.
These covered missing arguments, a zero, uppercase or short pin, an
extra argument and a different flag. No installed operation was tried.

The successful disposable endpoint trial matched the received bytes
and hash with the retained protected journal. The separately built
reader used the operator's copy with the same simulated peer.
Negative tests covered crossed operations, peer or pin mismatch,
invalid framing, short or trailing data, failure to file, cancellation
and loss of the peer. The earlier combined selector ran 24 tests
before separating the eleven transfer cases from the thirteen
connection diagnostics. Test counts below overlap.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py --device-only` | PASS 26 during snapshot integration |
| `python3 -B experiments/task166-download-review/verify_connected.py --transfer-only` | PASS 11 |
| `RUST_TEST_THREADS=5 python3 -B experiments/task166-download-review/verify_connected.py` | PASS 133 connected, 7 and 9 supporting cases |
| `RUST_TEST_THREADS=4 python3 -B experiments/task166-download-review/verify.py` | PASS 69 and 1 offline |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff` | PASS 13 reader tests and 3 protected rehearsal transfers |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify.py experiments/task166-download-review/verify_connected.py` | PASS |

The proof used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
The independent reader used the read-only lock
`6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297`.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `194-red.log` | `597a53d33cd527fc898def110eeefbd0ed321cfe0fbc5ce93537f7ca237b53ee` |
| `194-snapshot.log` | `6bd8fcd222b46d5b6907d66d7b89318dbdbbc9e8aa831f5976d3ffcdeb1660f8` |
| `194-connection-first.log` | `50210aadb9d7d5cadf55124706136ca453317b94378cb9d40957b1fcbcae6376` |
| `194-transfer.log` | `5100c341c01cd001fea31d17f051ab01904b1115e6d46594dd8876f5c0503cfc` |
| `194-handoff-first.log` | `09fcc348a0cc6ef0c9e264bb82b79689f60f3d2fb1a282f3771f3720f93b6fa7` |
| `194-connected.log` | `e7be4d02921a05e6573aa3101336cd1adcae36d4933baeaa1d891a955ce23dde` |
| `194-offline.log` | `cbcca839e3b69a39b792acd33dfe177afe24466429874c952e682555a66f144d` |
| `194-cli.log` | `f1ba639018c06aaf06550711fd1ebd1112967a4c9c447e1b2900968e0fb28a85` |
| `194-browser.log` | `b086a4ed9df52bb163aeb5de5f30c41623be595444b3300aad99fcea5cdf239e` |
| `194-root.log` | `98d55be34aaa5f2d1b47f8038f867ead216a97d6576eee5ac7ce377495316258` |
| `194-archived.log` | `057a0239ce370718165217fe92416d36eb99b8af859b48534a76679702988828` |

This is a local rehearsal with temporary credentials. Real installation,
cross-account delivery, operator interaction and hardware are NOT RUN.
A recording receipt alone cannot confirm a filed journal. Require matching
results from both sides before any independent After selection.
