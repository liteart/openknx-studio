# Task-166: Bind a passkey ceremony to a reviewed application replacement

| Field | Value |
|---|---|
| Task ID | Task-166 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / operator verification |
| Priority | P0 |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline, synthetic authenticator |

## Description and dependencies

The fixed [Task-153](Task-153.md) operation accepts only its specific
property plan. [Task-027](Task-027.md) requires a distinct operator review
of the application replacement. Extend the verifier for an offline proof
using only the immutable [replacement proposal](../docs/POC-C-DOWNLOAD-PLAN.md#review-of-a-temporary-replacement).
Task-153, [Task-152](Task-152.md), [Task-026](Task-026.md) and
[Task-165](Task-165.md) are Done. Proposal source is `d311e35`.

## Requirements and acceptance

- [x] AC-001. Bind the exact operator-visible record and proposal expiry
  to a fresh WebAuthn ceremony through the existing verifier. Keep the
  operation types distinct. Accept no generic digest from an IPC caller.
- [x] AC-002. Consume submissions on success and failure. Reject cross-use
  with property assertions, replay, mutation, expiry and missing user
  verification. Verify using the existing WebAuthn library.
- [x] AC-003. Test the actual proposal type and synthetic authenticator
  together. Keep the fixed property allowlist, protected service and
  execution ledger unchanged. Return only an observation without grants.

## Tests, boundaries and evidence

Test a valid proposal and each denial above. Regress the existing passkey
verifier and check formatting, Clippy, private fixture handling and diff.
Follow [AGENTS.md](../AGENTS.md). Record exact revisions, commands, results
and limitations. No installed service, real enrollment, device operation,
network, private credential or reusable grant. Protected provisioning,
durable consumption, dispatcher integration and physical qualification
remain separate requirements of Task-027. No phase decision is made.

## Completion record

### Technical acceptance · 2026-12-29

Editor `522993623ad3676c27c7ea7be1fc1270ea7477c8`, macOS 27.2.1 arm64, Rust 1.99.1.
The private verifier records operation type, digest and expiry together
with the WebAuthn challenge state. Only the temporary proof registers the
typed replacement adapter. It takes the full immutable proposal and hashes
the exact UTF-8 review record. The existing property interface and its
allowlist have no new public entry point.

The harness uses a temporary source copy and adds two test-only dependencies.
The resolved lock must have SHA-256
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.
Every package must occur in the source locks. During development, the
unconfigured pin rejected this combined lock before compilation. The
reviewed value is now pinned. Reproduce as an unprivileged macOS user with
the offline cache and registered fixture from [Task-026](Task-026.md#reproduction-pins).

```sh
python3 -B experiments/task166-download-review/verify.py
rustfmt --edition 2024 --check experiments/task166-download-review/replacement.rs experiments/task166-download-review/replacement_tests.rs
cd experiments/task153-broker
cargo fmt --all -- --check
cargo clippy --locked --offline --lib --tests -- -D warnings
cargo test --locked --offline --lib root_passkey::tests
cargo test --locked --offline --doc root_passkey
```

All 11 verifier tests passed in the combined proof. These include eight
existing tests that also passed separately. One compile-fail doctest passed.
Formatting, Clippy, scope and diff checks passed after correcting formatting.
The [plan regressions](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction)
passed again with 87 product tests and three peer tests. See the private
logs in `private/evidence/task166-download-approval-20261229/`.

A synthetic user-verified signature produced an observation for the exact
proposal. Property-to-replacement and reverse use, an equal digest under a
different operation type, changed group, clock rollback, expiry, absent user
verification and replay were rejected. Failed submissions consumed the
server-side challenge. This is a binding in the verifier. The authenticator
does not attest to the text visible to the operator.

Independent static review passed for this experiment. Real passkey,
operator display, installation, durable download ledger, network and hardware
were NOT RUN. No assertion or operation was granted to Task-027.
