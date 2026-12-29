# Task-199: Preserve the closed diagnostic endpoint after an operator comparison

| Field | Value |
|---|---|
| Task ID | Task-199 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS filesystem and Unix socket proof |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md) are Done.
[Task-027](Task-027.md) needs a two-sided connection check before
using the installed foreground host. The diagnostic retains its socket
after closing. An existing name blocks the next start. Read
[AGENTS.md](../AGENTS.md), [the operator comparison](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read),
[the endpoint](../docs/POC-C-DOWNLOAD-PLAN.md#dedicated-replacement-endpoint),
[the locked review](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [the installation procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [x] AC-001. Check the two separately retained successful diagnostic
  outputs, exact correlation and proposal against the original private
  review. Bind the accounts, file set and observed socket identity to
  a separately checked digest. Reject ambiguous, one-sided, stale,
  malformed or substituted evidence. These are operator records.
  Explicitly require human observation of both command exits.
- [x] AC-002. Use an explicit offline administrator command separate
  from device service, placement and connection checks. Require a fixed
  installed image, independent code pins and the protected route lease.
  Recheck the selected account, installed services, store, proposal,
  empty execution directory, expiry, socket metadata, exact ACL and
  inactivity. No automatic cleanup or service invocation.
- [x] AC-003. Preserve the exact socket under one fixed unused name in
  the same protected directory with a no-replace rename. Do not delete
  anything, change the prior property socket or replace retained state.
  Sync the parent, recheck and report uncertainty after an unconfirmed
  rename. Do not represent preservation as authentication, diagnostic
  success or permission to perform a device action.

## Required checks

Exercise exact paired outputs and negative cases, a live listener, an
inactive socket, conflicting or changed identities, ACL and ownership
errors, a held lease and a non-empty journal. Verify the renamed inode
and a subsequent fresh bind in a disposable directory. Inject failures
before and after rename. Run real CLI refusals and relevant broker,
connected, placement and project checks. Keep packaging, installed
actions, cross-account qualification and hardware separate.

## Completion record

### Technical acceptance · 2026-12-29

Source `40297edbe338e6837f75ead30c9681aa008153ad` on macOS 27.2.1 arm64 with Rust and Cargo 1.99.1
and Python 3.14.6. Independent static review reported no material finding.
See [the operator procedure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).
The initial source check found no offline command for preservation.

- AC-001 passed. Exact paired outputs and two explicit zero statuses
  were required. Failures covered disagreement, wrong proposal, extra
  bytes, unknown encoding, links, missing or oversized files, stale
  modification time, a changed file set and substitution with identical
  bytes. The record binds both file identities and the selected socket.
  Only a human comparison can establish how the records were obtained.
- AC-002 passed in temporary stores. The actual CLI refused fourteen
  invocations including a complete command under an ordinary account.
  Tests used synthetic image and process observations, a real exclusive
  file lock, native account ACLs, disposable property history and
  local Unix sockets. The lease and empty journal were required
  throughout. A live listener received a connection and zero request
  bytes. The code refuses any result other than a bounded local
  connection refusal.
- AC-003 passed. A fresh bind succeeded while the preserved socket
  kept its original inode. Identity changes, permissions, ACL, an
  occupied destination, staging and activation fences prevented the
  rename. Injected failures after rename, at parent sync and on
  final revalidation returned uncertainty. The existing property
  socket and predecessor history remained intact.

The first integrated socket run passed three tests and failed five
before preservation. The temporary directory inherited a different
group. Setting the first socket's group left one failure on a fresh
bind. Setting the owner-controlled test directory to the effective
test group covered both sockets. No production policy changed.
All eleven focused cases passed in three runs. The second included stale
record and file identity checks. The last added an independent reconstruction
of the digest from filesystem metadata and both exact outputs.

Use `PROOF=experiments/task166-download-review` and
`M=experiments/task153-broker/Cargo.toml`. Reuse the [Task-198
property writer, lock and simulator inputs](Task-198.md#technical-acceptance--2026-12-29),
including product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`
and local fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`.

| Command | Result |
|---|---|
| `RUST_TEST_THREADS=3 python3 -B "$PROOF/verify.py" --archive-only` | PASS 11 focused cases, 12 placement and 14 preservation command refusals |
| `RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"` | PASS 93 and one browser argument case, 12 placement and 14 preservation refusals |
| `RUST_TEST_THREADS=5 python3 -B "$PROOF/verify_connected.py"` | PASS 134, 3, 7 and 9 cases, signal harness and 9 plus 2 CLI refusals |
| `cargo fmt --manifest-path "$M" --all -- --check`, `cargo clippy --locked --offline --manifest-path "$M" --all-targets -- -D warnings`, `RUST_TEST_THREADS=4 cargo test --locked --offline --manifest-path "$M"`, `node --test experiments/task153-broker/browser_test.mjs` | PASS 126 Rust and 9 browser cases |
| `node --test "$PROOF/review_test.mjs"`, `python3 -B "$PROOF/test_checker_candidate.py"` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58 and one archived test run separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and repository checks |
| `rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs`, same for `experiments/task153-broker/src/service_upgrade.rs`, `ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py` | PASS |

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `199-red.log` | `7e32932b5d9cc5e6c596d0b8c32b2ae083ad79a8e17913bc3c9c1b56052b609a` |
| `199-first.log` | `3a5d0fe6642773b13211ca6909140cf90c744aa9aef4f4b2ad603da791a45cc1` |
| `199-second.log` | `d531b363669d292326fbd1c8ca6d9dca4b527514531451857819c07dd670cf93` |
| `199-third.log` | `f42797a98719d429cad1e6a7c482b5d8a5811a394d1811bef2d2196ccbd4cf53` |
| `199-binding.log` | `678c842699c2151b9c0efde3d5662166364ea6e0ae813cfa2fa5bc4c5f6f2f0c` |
| `199-offline.log` | `a590ff22e5edb9e6a8cc768e8ce189a0e0d83e2eae9d953c9045e15166d8e8a8` |
| `199-connected.log` | `526b2033a19ea0f911a05cae22396a0b68e280601e1c23c95b17c27148205eb8` |
| `199-broker.log` | `1cbe0172e2880ba196e71fa53c78047ff9ead0cb61029e1569fdb9f066b1ec65` |
| `199-base.log` | `551af49682711d385fd620056e81eec4f1d1d8aa66c95cbcfe097f955275b850` |
| `199-web.log` | `81ad71ab1b905b35e77559cf26e6deee1addf6a8638fae2bdfd4e0670b9c026b` |
| `199-proof.log` | `1ea90cbea15ec57c5a00eeba886a89827effa4b91d64234abcc8097aef486eea` |

NOT RUN for installation, root commands, actual cross-account
diagnostics, installed process observation, protected state changes,
operator approval and hardware. The test environment cannot attest
the absence of another privileged writer. The phase gate remains closed.
