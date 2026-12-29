# Task-193: Verify the closed device writer transcript before independent image readback

| Field | Value |
|---|---|
| Task ID | Task-193 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / independent image reader |
| Requirement references | [R-010, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Read-only macOS proof, synthetic device records and local reader regression |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-180](Task-180.md), [Task-182](Task-182.md), [Task-183](Task-183.md), [Task-189](Task-189.md), [Task-190](Task-190.md), [Task-192](Task-192.md) are Done.
[Task-027](Task-027.md) needs an independent image comparison after
confirmed writer retirement. The existing independent reader accepts
only the rehearsal terminal and loopback. Read [the writer limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment),
[terminal records and release](../docs/POC-C-DOWNLOAD-PLAN.md#terminal-records-and-release),
[the reader contract](../docs/POC-C-DOWNLOAD-PLAN.md#reader-acceptance-of-a-closed-writer-journal)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Require an explicit independent device After selection
  with the exact route, direct line, identity, different Before, original
  proposal, compiled plan and full journal digest. Require a separate
  trusted post-retirement reference, the private selected port, an
  exclusive read window and explicit offline versus read commands.
  Preserve the existing Before and local rehearsal interfaces.
- [x] AC-002. Recompile the selected product and verify every ordered
  journal entry, the exact terminal type, four confirmed closures,
  pre-write image and final image, measured duration, dispatch reserve
  and time limits. Reject later refusals or mismatched evidence before
  intent or contact. The read-only command must preserve the distinction
  between an image comparison, functional evidence and recovery.
- [x] AC-003. Retain the independent read-only build, existing private
  file limits, ownership, rechecks and closure requirements. No automatic
  contact, credentials, write features, direct access to the protected
  store or fallback from one proof purpose to another.

## Required checks

Use an explicitly synthetic device-format record for offline checks
only. Cover exact acceptance, journal or selection substitution, time
boundaries, purpose confusion, missing or stale reference, later refusal
and wrong starting image. Run the independent reader with the local
simulator and the protected rehearsal handoff. Record actual hashes
and commands. Transfer from a real qualified host and physical readback
remain hardware evidence for Task-027.

## Completion record

### Technical acceptance · 2026-12-29

Source `9cbbec45e4e8108b27ccea539f82627d07e7075c` on macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6,
Node v25.6.1. Independent static review reported no material finding.
See [the device selection](../docs/POC-C-DOWNLOAD-PLAN.md#independent-device-after-selection).

The new command test failed against the prior implementation (9 passed,
1 failed). An intermediate build exposed a private comparison field.
The final implementation retains access to that image digest for the
independent comparison. It separates the two schema 4 commands from
Before and rehearsal and requires the journal digest both in the pinned
selection and as a separate reference. An operator must obtain the
second value after confirmed writer retirement. Equality alone cannot
authenticate its source.

The offline device-format test accepted the exact synthetic 108-line
record and rejected 15 variants. The variants included the wrong terminal,
route, proposal, Before or closing result, an impossible schedule, a
later refusal and a changed journal paired with a stale reference.
The structural tests recomputed the prefix, journal and input hashes.
All three private input files remained unchanged, with no new file
or connection from the device-format command. The separate timing
tests cover the observation floor and rounding, the original session
limit and strict remaining reserves at creation, unload and restart.

| Command | Result |
|---|---|
| `python3 -IB poc/product-download/function-proof/postcheck_check.py` | PASS 13 offline tests, format, Clippy and build |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | PASS 13 offline and 11 command tests, including the synthetic offline device format |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff` | PASS 13 offline reader and 2 protected rehearsal transfer cases |
| `cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check`, `cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings`, `cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features -- --include-ignored`, `sh poc/product-download/plan-proof/verify.sh` | PASS 90 product and 4 plan cases |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify.py experiments/task166-download-review/verify_connected.py poc/product-download/function-proof/{observer_check.py,postcheck_check.py}` | PASS |

The handoff test used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
The independent reader lock SHA-256 was
`6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297`.
Only `dpt` was enabled in the reader. Only the protected rehearsal
build enabled experimental management writes. The handoff contacted
a temporary loopback peer. Actual operator transfer, hardware After,
physical transitions, recovery and maintainer acceptance were NOT RUN.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `193-red.log` | `49583cb6967a27a26f395b596ec6b3502dc631d4bd855d842cfa5a693be33f94` |
| `193-first.log` | `4503f699ecd573c666cb8ab73303a602b9da930c2cc32cc132789e593c0e8f11` |
| `193-offline.log` | `310c25ec7e82445e7a74c526a311f4559d2fd5d3c4f9d86567261b13a4b1f32e` |
| `193-loopback.log` | `f57719b8bce7a851593f70e3a759cdf37b50b9898695e822c9983e71e4b1e071` |
| `193-handoff.log` | `e434a495f0b2e4a7c76fdbcb0e6163b1b650a8ce4b78e4d2777b074e8bf31825` |
| `193-product.log` | `736e31a49da1467996ca1e4a9498a86c82db5496c3f4c4344d16bd023ffc5b48` |
| `193-root.log` | `1fcde4b9dc9a0b72cf7a1b94381edb1e9da2312c4a42ae018d4d1c39354b0463` |
| `193-archived.log` | `6cd1319ed48efc4e6b42b6fc4245a11ce263449c6bdc7d7c6ff8a97e6636ff77` |
| `193-browser.log` | `72720afb7ae1240743e899935dd398ab597dbc40f475090a93de9d49602ec5f0` |
