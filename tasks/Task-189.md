# Task-189: Bind the independent After comparison to the completed writer journal

| Field | Value |
|---|---|
| Task ID | Task-189 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary writer and independent readback |
| Requirement references | [R-010, R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline journal validation, disposable operator and loopback readback |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-180](Task-180.md), [Task-183](Task-183.md), [Task-186](Task-186.md), [Task-187](Task-187.md), [Task-188](Task-188.md) are Done.
[Task-027](Task-027.md) needs an evidence link from the reviewed
writer session to the separate After command. The previous reader
accepted a declaration of retirement and a syntactically valid digest.
Read [the independent reader contract](../docs/POC-C-DOWNLOAD-PLAN.md#independent-image-readback),
[the recorded rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#rehearsing-the-recorded-device-proposal)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Bind the completed rehearsal record to the same
  reviewed proposal, plan, original assertion, observed route, complete
  Before and matched image. Pin the exact closed journal from outside
  that journal. A later refusal, torn record, uncertainty, failed
  cleanup or missing postcondition must prevent use.
- [x] AC-002. Require the new After input and exact private writer
  evidence before contact. Reject stale declarations, mismatched or
  malformed evidence and replay of a rehearsal on a household route.
  Recheck the evidence around the observation. Preserve the independent
  continuous Before mode and the read-only fork feature set.
- [x] AC-003. Test the transfer from the actual protected rehearsal to
  the separate After reader using a disposable local peer. The new
  reader digest must cover the writer link. Keep functional evidence,
  real device success, approval and recovery distinct.

## Required checks

Include both a positive transfer and rejection of tampering, alternate
plans or routes, partial outcomes, unconfirmed retirement and later
refusal. Run the protected broker, separate reader and project checks.
Document the producer and consumer revisions, exact commands and product
and fork pins. A hash only proves equality to a separately trusted
reference. No receipt grants authority or establishes physical success.

The scope excludes live connections, an installed writer, new device
permissions and an operator secret.

## Completion record

### Technical acceptance · 2026-12-29

Producer and consumer in editor `0025a625cf3ba4448f27d6aea48bb68cf1220af4` on macOS 27.2.1 arm64,
Rust 1.99.1, Python 3.14.6 and Node v25.6.1.
See [the handoff contract](../docs/POC-C-DOWNLOAD-PLAN.md#reader-acceptance-of-a-closed-writer-journal).

The producer records the plan, observed peer, original assertion digest
and digest of the preceding journal in the terminal record. The reader
requires an external reference for the complete immutable file. It
compares the 51 intent and result pairs, different Before, restart,
retirement, internal postcondition, two device and two gateway closures
and exact terminal against the selected inputs and compiled plan. A
second terminal or later refusal invalidates the transfer. The parser
limits the file to 64 KiB and each record including LF to 2,048 bytes.
The assertion and any device credential stay with the producer.

The protected test retired the writer, released the lease and passed
its original bytes to a separately built executable on the same
loopback peer. The offline check and all 13 new sections passed. Both
closures per section and the digest of the exact reader record were
checked. The same test refused the original producer's expired filing
and uncertain device closure. The additional 15 malformed handoffs
were refused without a reader intent or a datagram. The first
integration build failed on unsupported lower-hex formatting for the
pinned digest array. Byte-wise formatting fixed the build. The final
repeat also exercised a bounded copy of the test binary and a signal
poll after the last synchronous file checks.

| Command | Result |
|---|---|
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff` | PASS 2 protected transfers and 9 offline reader tests |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | PASS 9 offline and 10 loopback reader tests |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py` | PASS 9 offline reader tests |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 101 protected tests, 7 browser and 9 terminal |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 64 offline and 1 browser |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check`, `cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings`, `cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features -- --include-ignored`, `sh poc/product-download/plan-proof/verify.sh` | PASS 90 product and 4 plan cases |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify*.py poc/product-download/function-proof/{observer_check.py,postcheck_check.py}` | PASS |

Both writer builds used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
The reader lock SHA-256 is
`6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297`.
Only the writer proof enables the fork's experimental management writes.
The reader enables only its `dpt` feature.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `189-connected.log` | `8a9142bc6328f4cef3bcc1d4aca188d48973c3150ca1ce03d9b3bcf6c622d587` |
| `189-offline.log` | `f2e017c692304ae2d59d0d3008e1fb25f69217bcc7dc2db5d7603af86c4c71f3` |
| `189-final-handoff.log` | `833a1a8ad40bf3bf5eb91389e97a256458421fdc01ffa0239da5600d12f596b1` |
| `189-final-loopback.log` | `a2ec134d01db54be256d50f40c8398286e64955101af71a0589fdcdaab66a95f` |
| `189-final-offline.log` | `1763b97b3045211e3eaf33dfcf916352ad12bd4408bfec93cbc72137878069b7` |
| `189-compiled-image.log` | `fcf18d19fe0efd0eeeda2b2cf0f1b287b62da81b8f9ef17f42c8626e11a2aaff` |
| `189-static-final.log` | `cd4b1d778e6f30ec737a80407ed2282ce2fc905d947084eb5000d1b5c51c5de1` |
| `189-root.log` | `2ed3609ac0e9516303eaed7b9ec09a32440ab6b38e327536bdaf142ea56e58ee` |
| `189-archived.log` | `3130a92ee66bdc3f33f9b7e614e0ccdef5b8c9a778c3f3be309802b6238befbf` |

Independent static review reported no material finding. The separately
trusted pin establishes byte equality. It cannot grant approval or
prove provenance by itself. This After format requires 127.0.0.1.
Continuous Before remains separate. Hardware, installed service,
functional effect and recovery were NOT RUN. Task-027 remains Blocked.
