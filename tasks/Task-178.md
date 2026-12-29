# Task-178: Separate the replacement review endpoint and rehearse one admission

| Field | Value |
|---|---|
| Task ID | Task-178 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | macOS temporary Unix sockets and synthetic loopback |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-175](Task-175.md), [Task-176](Task-176.md), [Task-177](Task-177.md) are Done.
[Task-027](Task-027.md) DR-002 needs a distinct one-use operator review.
The current client connects to the property service socket, which has
no replacement operation. The connected rehearsal already uses actual
temporary streams and peer credentials. It connects them manually and
supplies an admitted socket to the handler. It does not test routing or
exclusive listener ownership by the replacement session.

## Requirements and acceptance

- [x] AC-001. Give the replacement client a separate fixed socket beside
  the existing operator socket. Retain bounded connection, root service
  verification and the fixed replacement command. No endpoint option,
  fallback to the property service or alteration of its files.
- [x] AC-002. Rehearse admission once under the same qualified lease
  and account as the selected operation. Bind only in a private test
  directory. Restrict access to the selected peer using the existing
  socket policy. Stop on expiry, cancellation, stale name, unexpected
  peer or malformed initial command. Never unlink an existing endpoint.
- [x] AC-003. Exercise the actual client connection and frame exchange
  through the dedicated endpoint and existing connected handler. Test
  separate property and replacement listeners, no fallback, single use
  and failure before device contact. Preserve all existing receipt and
  interruption checks.

## Tests and limits

Follow the [operator connection contract](../docs/POC-C-DOWNLOAD-PLAN.md#operator-connection-in-the-connected-rehearsal).
Run locked offline and loopback proofs, command denials, page tests,
formatting, lint and repository checks. Test-only same-account peers
cannot establish installed root identity. Service activation, changes
to the protected store, human approval and hardware remain outside
this task.

## Completion record

### Technical acceptance · 2026-12-29

Editor `4372bd7675bfccdf366b8c051116c6cd53d42327`, macOS 27.2.1 arm64, Rust 1.99.1 and Node v25.6.1.
Use the [Task-170 pins](Task-170.md#technical-acceptance--2026-12-29)
and [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
The client targets the [replacement endpoint](../docs/POC-C-DOWNLOAD-PLAN.md#dedicated-replacement-endpoint).
The original command, deadline and verified service requirements remain.

The first test build reported two failures while setting a read timeout
on a disconnected socket (macOS EINVAL). The corrected assertion reads
with a per-call nonblocking flag and requires EOF without receiving a
single byte. It cannot block indefinitely on accept or read.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 53 common and one client test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 71 including common cases and six client tests passed with local sockets |
| `node --test experiments/task166-download-review/review_test.mjs` | 52 passed |
| In Task-153, `cargo test --locked --offline --lib -- macos_service::socket_access::tests:: macos_peer::tests:: --test-threads=1` | Six passed |
| In Task-153, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey`, `node --test browser_test.mjs` | 9, 1 and 9 passed |
| Five Task-172 command denials, [Task-176 private CLI replay](Task-176.md#technical-acceptance--2026-12-29), rustfmt, locked offline Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The three endpoint tests also passed five consecutive runs of the
connected test executable with `root_passkey::tests::replacement_endpoint_ --test-threads=1`.
The property listener remained untouched. Partial frames, cancellation,
deadline exhaustion, bad command, stale endpoint, unverified peer and
changed inputs did not reach sampling. Successful, cancelled and
lost-receipt cases used a dedicated test socket with real same-account
kernel credentials. Independent static review passed. Installed root
startup, cross-user access, human approval and hardware NOT RUN.

Private logs in `private/evidence/task166-download-approval-20261229/`

| Log | SHA-256 |
|---|---|
| `t178-final-proof.log` | `f34de3f415cec7ec812c406156ee73d0cc1c6a7f13d16e8e17b60a584c059880` |
| `t178-eof-local.log` | `516d1f5359ea4e025c0025fa636b363a57c2c0217ed7ffa8d70ec71c5497350a` |
| `t178-socket-access.log` | `f424244c296cc54dfe544489cae75381b740f415a3939043122bd72d2e3f4fe6` |
