# Task-192: Check the protected operator connection without starting a device review

| Field | Value |
|---|---|
| Task ID | Task-192 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Connected macOS build, temporary socket, framing and refusal tests |

## Purpose and dependencies

[Task-172](Task-172.md), [Task-178](Task-178.md), [Task-181](Task-181.md), [Task-183](Task-183.md), [Task-190](Task-190.md), [Task-191](Task-191.md) are Done.
[Task-027](Task-027.md) requires proof that the selected operator can
actually use the protected endpoint. The original checker cannot
listen. A normal review request would start the continuous device
read. Provide a foreground diagnostic for this specific gap. Read
[installed admission](../docs/POC-C-DOWNLOAD-PLAN.md#installed-operator-admission),
[the protected host](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check),
[the device ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [x] AC-001. Build a separate foreground executable for the connected
  macOS proof with explicit host and operator diagnostic modes. With
  no arguments or extras do nothing. Preserve the original checker.
  Use the installed host, locked device material, fixed replacement
  socket, peer identity and ACL rules. Accept one connection within
  the original limits. Never use the property endpoint.
- [x] AC-002. Keep the check separate from a real review in both
  directions. Exchange one strict bounded request and reply, including
  a fresh correlation value and the pinned proposal digest. Recheck
  the selection, identity, clock and socket. Fail on cancellation,
  incomplete or additional data, replayed response, stale name or
  changed policy. Never overwrite a name or clean up abandoned state.
- [x] AC-003. No review handler, assertion, credential, first read,
  journal, dispatch, browser or device access is available in this
  check. Release only a matching diagnostic reference and proposal
  digest. Document the operator procedure and its limits.

## Required checks

Build the non-test command. Test the modes and refusals offline.
Use temporary same-account sockets to exercise success, cancellation,
deadline and substitution failures, mismatched peer or message type
and separation from the existing operation. Run the connected,
original checker and browser regressions. Record actual platform,
commands, source and hashes. Installation and actual cross-account
qualification remain separate operational steps.

## Completion record

### Technical acceptance · 2026-12-29

Source `52d2ea82d5fa1c757e2ab80bf58ee29e6d99c249` on macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6,
Node v25.6.1. Independent static review reported no material finding. The proofs used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.

The existing checker returned `Arguments` for both diagnostic flags.
The new foreground process permits the original input check and two
separate one-use connection modes. Host mode requires the installed
root and wheel image, pinned account, policy, lease, device selection
and fixed socket. It cannot call a review handler. The same-account
test obtained two different correlation values for the same protected
operation shape and matched each full reply to its own selection.
Both sockets retained their original inode. The checks left enrollment,
prior records, input bytes and the empty execution directory intact.

The test suite rejected rehearsal material, non-root service peers,
an absent or stale socket, crossed review and diagnostic commands,
malformed or duplicate fields, oversize frames, extra data, missing
EOF, cancellation, timeout, changed host, selection, ACL or peer and a
reply for a different request. The test double can use a disposable
path only in a test build.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py --connection-only` | PASS 13 serial checks, non-test build and Clippy |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 122 connected cases, 7 browser and 9 terminal cases |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 69 offline and 1 argument case |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline`, `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 58 workspace and 1 archived consistency case |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and scope checks |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, `ruff check experiments/task166-download-review/verify.py experiments/task166-download-review/verify_connected.py` | PASS |

The unprivileged CLI trial invoked `task192-replacement-host` with no
arguments, both host modes, unknown flags, mixed modes and extra values.
All nine invocations exited 1 without stdout or echoing the extra
values. The former `task172-replacement-check` refused both new flags
and unprivileged checking. No operator connection to the actual store
was attempted. Debug executable SHA-256 values in that trial were
`76551f9d3b247850787727dabf09545f2af2e2124c0bbaff0af309d536d3f5be`
and `f6e845d904538eb66bd4ce53c2d1c0b83fea7e2d51ff44278dd03fb629031157`
respectively. Temporary build identities are unsuitable for installation.

Actual installation, cross-account qualification, live assertion,
device contact and maintainer acceptance were NOT RUN. The retained
socket requires explicit reconciliation after the test. A prior
diagnostic cannot authorize a later action.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `192-red.log` | `3bbdd9c116e8838863bdb98da65c09a076c093a91613d698f98d12e917ab7dce` |
| `192-connection.log` | `edaf153092a122681deb306036994a695aa5ebdc99a677f00b4ccb2095785205` |
| `192-cli.log` | `18726d419bdd266144d2772b6f375adcb278aee190808dac613fce68820fd60a` |
| `192-offline.log` | `12b39f06bd261d24f76548977e13663de3a8291a1af6b891fd1f3d8e39a1a757` |
| `192-connected.log` | `65fe94e36b98d8e4d0569ededd0fcb90484813e80db7b1eee80a6e2612976bd5` |
| `192-root.log` | `7c1ad1f88b840e0beceff5faea4edb7506cb0838e93368f6de95fe1861cf926d` |
| `192-archived.log` | `6934b4c4564c77400ddbcd888b99fb23898aea885c770f03de7929d7efcce265` |
| `192-browser.log` | `c9a390561c473a6b0b92c6f7151fc0b1580beb8ef0d7a3053818438ffc867728` |
