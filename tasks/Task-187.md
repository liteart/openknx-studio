# Task-187: Consume the protected device review through one verified operator connection

| Field | Value |
|---|---|
| Task ID | Task-187 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Synthetic passkey, local operator socket and pinned loopback observation |

## Purpose and dependencies

[Task-166](Task-166.md), [Task-168](Task-168.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-181](Task-181.md), [Task-183](Task-183.md), [Task-185](Task-185.md), [Task-186](Task-186.md) are Done.
[Task-027](Task-027.md) must carry the freshly observed device
proposal through the operator ceremony without losing the original
admission, clocks or lock. The separate rehearsal already composes
these pieces on a synthetic route. The physical purpose has no such
handoff. Use [the operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and the temporary broker.

## Acceptance criteria

- [x] AC-001. Consume only the retained physical review. Before issuing
  a challenge recheck the protected selection, operator, clocks,
  cancellation and exact proposal, effects and recovery against the
  complete starting sample. Reuse the existing physical-purpose display
  and Rust verifier. No replacement of the route or plan by the client.
- [x] AC-002. Bound the single framed submission and end of input by
  the original connection, selection and challenge deadlines. Carry
  precise wall-clock observations forward. Cancellation, time loss,
  disconnection, invalid or trailing data and changed inputs must not
  yield a usable execution handoff. No recovery by reconnecting.
- [x] AC-003. Return a one-use, in-memory device handoff only after
  the exact assertion and header have been synced and the receipt
  sent successfully. Keep the checked journal, immutable plan, lock,
  cancellation and original deadlines together. Losing delivery,
  failing a final recheck or cancelling after submission must stop
  the recorded journal without consuming a key or contacting a device.
  Preserve durable refusal evidence when the record destination is
  trustworthy. Do not create a physical result or a replay path.

## Required checks

Use an unprivileged temporary store, the fixed local simulator and
software authenticator. Exercise a complete protected device review
over the disposable endpoint. Check receipt loss and cancellation,
invalid frame or extra bytes, expired and changed selections, liveness
while waiting and lock lifetime. Run the existing offline, connected,
browser and scope checks. Record commands, revisions and actual results.

No executable deployment, live credential, key prompt, device exchange
after review, hardware timing decision or real connection belongs here.

## Completion record

### Technical acceptance · 2026-12-29

Editor `89bdfb411af6a90ef84924003525d81b7ccac27d`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6
and Node v25.6.1. The [single ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony)
consumes the operator on entry, retains the route lock and carries the
earliest original deadline through the receipt. The software credential
and local simulator exercised the exact physical-purpose review format.

- One verified submission produced a durable device assertion and one
  header. The lock was still held until the handoff was dropped. A
  repeated call failed. Neither a second connection nor an additional
  frame could produce another handoff.
- Expiry, a changed selection before or during the dialogue and
  cancellation denied progression. Receipt loss and cancellation just
  after send left a stopped record. A completed send only establishes
  acceptance by the local socket.
- Review found that a last check after syncing the header could
  discard the journal before recording refusal. After the fix, expiry
  and a changed selection at that boundary retained a stopped reason.
  A changed assertion prevented further appends.
- The first connected run failed one of 94 broker tests. A malformed
  pipeline fixture inherited nonblocking mode and returned `WouldBlock`.
  The fixture now uses a bounded blocking socket to check that no
  receipt bytes arrive. The next run passed all 94. The final suite
  below also includes the post-header check.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | PASS 64 offline and 1 browser |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 95 broker, 7 browser and 9 terminal |
| `python3 -B experiments/task166-download-review/verify_connected.py --terminal-only` | PASS 9 |
| `node --test experiments/task166-download-review/review_test.mjs`, `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 73 and 5 |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | PASS 9 offline and 9 local comparison cases |
| `cargo fmt --all -- --check`, `cargo clippy --locked --offline --lib --tests -- -D warnings`, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey` in `experiments/task153-broker` | PASS 9 and 1 |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, Ruff on both verification scripts, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

Both full builds used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.

Private evidence under `private/evidence/task166-download-approval-20261229/`
includes the following SHA-256 values.

| Log | SHA-256 |
|---|---|
| `187-offline-disposition.log` | `4c280835fc564bb72190d1fecd098d51f5609a7b95e1d27acf2d4e689a4516d2` |
| `187-connected-disposition.log` | `41c97e7f1ba416975abd7784b6a92bbab14c1080f47b3686785d02da23459b55` |
| `187-postcheck.log` | `44b3cfcc4a40d8dfd4bf0db5caa2e7008f2cc717cd3f27bf33e19d85557b9087` |

Installed service, live passkey, real terminal key, device dispatch and
household observation were NOT RUN. No physical result follows.
