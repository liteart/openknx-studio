# Task-185: Bind the continuous starting observation to the protected device selection

| Field | Value |
|---|---|
| Task ID | Task-185 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline checks and a pinned loopback peer with a synthetic target |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-170](Task-170.md), [Task-171](Task-171.md), [Task-172](Task-172.md), [Task-181](Task-181.md), [Task-182](Task-182.md), [Task-183](Task-183.md) are Done.
[Task-027](Task-027.md) needs a fresh observation on the locked physical
selection before offering an operator review. The registered one-session
measurement established the read shape only. The current connected review
samples only the rehearsal in separate sections.

Use [the download and operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md), and the fork's public typed services. This task
ends with a checked, in-memory starting observation and proposal under
the original lock. No challenge, key request, write, restart, installation
or real connection is part of this change. The test build must route
device observations exclusively to a local synthetic peer.

## Acceptance criteria

- [x] AC-001. Only an admitted operator bound to the qualified host,
  held predecessor lease and exact protected physical material can
  prepare this read. Select the private IPv4 gateway at the fixed port
  and target only from the locked inputs. Preserve the existing
  rehearsal guards. Reject changes, expiration and cancellation before
  contact. Reserve the durable sampling marker before any connection.
- [x] AC-002. Use one continuous management session with a bounded
  lifetime under the original clocks. Check path capacity, descriptor,
  operating mode, target and application identities and three loaded
  objects. Read the exact five spans with no authorization or mutation.
  Preserve attempted cleanup outcomes on failure. An uncertain closure
  must keep the route fenced. No partial starting image may escape.
- [x] AC-003. After confirmed cleanup, check the still-held selection,
  current clocks and cancellation again. Require a differing Before
  and reproduce the exact physical proposal and review. Retain the
  admission and lock with the result for the subsequent one-shot
  ceremony. Never claim device or functional success.

## Required checks

Run the pinned independent peer with a synthetic device profile, an
incorrect identity and changed or already matching starting state.
Use guarded loopback and local socket tests to check no contact on
rejection, uncertain cleanup, lock lifetime and no operator challenge
from this increment. Run the existing offline, connected, compiler
and scope checks. Record actual revisions and fixture hashes.

## Completion record

### Technical acceptance · 2026-12-29

Editor `51176045dd862781bc4fe3ee04ff7f2d66311758`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6
and Node v25.6.1. The [protected observation](../docs/POC-C-DOWNLOAD-PLAN.md#continuous-observation-under-the-operator-lock)
uses the original admission and the registered plan's exact profile.
The pinned compiler observations and the repeated checks match the
[Task-182 measurement](Task-182.md). The fork bounds gateway setup
directly. Failed closure retains the prior fence.

The connected temporary build used local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`,
the [historical writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The stock and extended knx-sim 0.12.0 source inventories had SHA-256
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`
and `c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf`.

| Command or check | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 82 broker and transport, 7 browser, 9 terminal |
| Same command with `--terminal-only` without product and peer variables | PASS 9 |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 57 offline and 1 browser |
| `node --test experiments/task166-download-review/review_test.mjs` | PASS 73 |
| In `experiments/task153-broker`, `cargo fmt --all -- --check`, `cargo clippy --locked --offline --lib --tests -- -D warnings`, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey` | PASS 9 and 1 doctest |
| `cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check`, `cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings`, `cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features -- --include-ignored` | PASS 90 with private inputs |
| `sh poc/product-download/plan-proof/verify.sh` | PASS 4 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58 at the root, 1 private test selected separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts` and `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 34 and 5 |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, Ruff on both staging scripts, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The positive case used a disposable filesystem endpoint and the real
admission checks with a synthetic peer identity. No challenge, assertion
or step appeared. The store remained locked until the review was dropped.
Wrong serial, incorrect PID78, an already matching image and changed
pinned Before all failed with both closes confirmed. Static review
identified missing input validation after the reservation sync. The
fixed handler now checks that phase and holds the original marker
file through cleanup. Independent follow-up review confirmed the fix.
Changed material, a substituted marker, an extra entry, a hard link
and a nonempty marker were all rejected. A silent gateway left the
sampling marker and blocked reacquisition. Rehearsal purpose, unbound or changed material,
expiry, cancellation, non-loopback test transport, a closed client and
pipelined data failed before sending any packet to the local sink.

Private logs under `private/evidence/task166-download-approval-20261229/`
include `185-connected-bound.log` (SHA-256
`2f03ca157368e67c337c254516ee28819638b66ca73f3845444d010e72fc282f`)
and `185-compiler-profile.log` (SHA-256
`6f988989254a45e5adf77476fe9772feb82ddbbf30c34d1a1f258bed18512e14`).
No hardware, installed service, real key, approval or programming was
involved in this increment.
