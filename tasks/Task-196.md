# Task-196: Connect a dedicated foreground command to one reviewed device session

| Field | Value |
|---|---|
| Task ID | Task-196 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-027, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Temporary macOS connected executable and local simulated writer |

## Purpose and dependencies

[Task-172](Task-172.md), [Task-181](Task-181.md), [Task-184](Task-184.md), [Task-187](Task-187.md), [Task-190](Task-190.md), [Task-192](Task-192.md), [Task-194](Task-194.md) are Done.
[Task-027](Task-027.md) has a protected review, a device dispatcher and a
one-use journal channel. The diagnostic executable deliberately cannot
enter that path. The installed image must be able to check its own inputs
and offer a separate, explicit foreground session. Read
[installed admission](../docs/POC-C-DOWNLOAD-PLAN.md#installed-operator-admission),
[the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[foreground input](../docs/POC-C-DOWNLOAD-PLAN.md#one-foreground-authorization-input),
[journal delivery](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Include a distinct executable only in the connected build.
  Keep the previous checkers diagnostic. Require exact modes for the
  existing protected input check, existing server diagnostic and one
  device review with journal delivery. Reject empty, ambiguous and
  invalid arguments. Accept no arguments for paths, credentials, peers,
  approval or plan content.
- [x] AC-002. Require a foreground controlling terminal, effective root and
  wheel, existing installed pins and original deadline before admission.
  Route only the typed capture through the existing device handler.
  Preserve the review, one-use journal, terminal input, time budgets and
  cleanup. Latch common process termination requests as cancellation
  through the same session. Do not retry, silently delete stale sockets
  or resume from disk.
- [x] AC-003. Distinguish a delivered journal digest from proof of a
  successful operator filing or a verified physical effect. Bound output,
  handle output failures and disclose uncertainty after admission.
  Expose no credentials, addresses or raw journal in the command report.

## Required checks

Build and exercise the real command's invalid arguments and unprivileged
refusals without opening an installed session. Test signal cancellation
in a disposable process, controlled shutdown and output errors. Check
the same dispatch and delivery contract against loopback, including a
lost peer, a denial and a private operator copy. Retain the earlier
connection, terminal, browser and offline regressions. Document the
separate installation, cross-account, timing and device prerequisites.
No service installation, system changes, live passkey, physical read,
authorization attempt or download belongs to these tests.

## Completion record

### Technical acceptance · 2026-12-29

Source `243fe273eda47db9c99ef9e977242cbbb6e04564` on macOS 27.2.1 arm64, Rust 1.99.1,
Python 3.14.6 and Node v25.6.1. Independent static review reported no material finding.
See [the foreground contract](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-foreground-host).
The earlier diagnostic rejected the active mode and the pre-change
assembly lacked this command. The new connected command rejects
unprivileged activation and bad arguments. The privileged terminal
predicate was reviewed statically.
The isolated process harness covers INT, TERM, HUP, QUIT and TSTP,
an inherited block and duplicate installation. Repeated signals left
cleanup running with a single cancellation.

The first restricted transfer run failed four of eleven cases with
local socket access unavailable. The same command outside that
restriction passed all eleven. After review the full run also tested
cancellation and expiry immediately after admission. The local peer
received no first packet and the input callback was unreachable.
In the success case both copies matched the protected bytes and hash.
Lost peer, denied input, cancellation and substituted output withheld
a usable pair. Counts below overlap.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py --transfer-only` | PASS 11 transfers before the extra case, 3 report and selection tests, 7 signal processes, 9 foreground and 2 diagnostic refusals |
| `RUST_TEST_THREADS=4 python3 -B experiments/task166-download-review/verify_connected.py` | PASS 134 connected plus 3, 7 and 9 supporting tests, signal harness and CLI refusals |
| `RUST_TEST_THREADS=4 python3 -B experiments/task166-download-review/verify.py` | PASS 69 and 1 |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff` | PASS 13 reader and 3 protected transfer cases |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58 with one archived case run separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and both repository checks |
| `rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs`, `ruff check "$PROOF"/verify{,_connected}.py` | PASS with `PROOF=experiments/task166-download-review` |

The [historical writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer),
product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`,
local fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, stock and
extended [simulator inventories](Task-185.md#technical-acceptance--2026-12-29)
and connected lock
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`
were unchanged. The independent reader used the separate read-only
lock `6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297`.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `196-red.log` | `0ec1bbab984ffd637afd505789bee871f5965001cf3576aa0a5d338a75df79db` |
| `196-first.log` | `c6670d424991d8f6eb2fc9eb55701aa2f84cf6a190d413ebf2e78b28bd3cbc90` |
| `196-transfer.log` | `eb937cb4795732a8e303f5f5c93d70052f5c9dadc79d2a0f319a55e7d9c2a51c` |
| `196-connected.log` | `1ebb96000f91cd4480c013c61775709ea6fcc783b0c075f2e66c96b759d32fb3` |
| `196-root.log` | `2632023491e006febdc95cb089d7135a24988f2d28352fd20255f0e7eb60a4c9` |
| `196-browser.log` | `87c21a9ebc45834050b0b8ed04a23b9d7f7d00403b312716e7f0eba1d097280d` |
| `196-offline.log` | `c37a233c9bcb38424603c41e48d523cc325fb88094742d6ec95fb5c54888ae9b` |
| `196-handoff.log` | `127b0de06d7aea6e1accc61fb887524f32e42404b171ffc40b732e02945f8a74` |

Only the temporary connected assembly contains the new host. The
successful path used a test endpoint, software credential and
simulated device. The harness cannot establish behavior after an
uncatchable signal or an inherited ignored disposition. Installation,
two-account qualification, live review, authorization, programming,
physical readback and functional testing were NOT RUN.
