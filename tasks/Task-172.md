# Task-172: Qualify a one-shot replacement host and exercise its local handler

| Field | Value |
|---|---|
| Task ID | Task-172 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS startup checks and loopback handler |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-153](Task-153.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-171](Task-171.md) are Done.
The installed property service requires an unexpired property plan.
Reusing that entry would give stale evidence the wrong role. Build the
[replacement review](../docs/POC-C-DOWNLOAD-PLAN.md#protected-replacement-material)
as a separate temporary host with a check-only installed entry and test
the single-use handler with a synthetic installation.

## Requirements and acceptance

- [x] AC-001. Qualify fixed, protected host inputs, executable SHA-256,
  running code identity, operator identity and the preceding property
  manifest. Check the selection and predecessor under the existing lock.
  Preserve the original property service and all historical records.
- [x] AC-002. Build an explicit check-only command which rejects alternate
  paths, unprivileged invocation, inconsistent identities, stale selection
  and changed records. No listener, approval, enrollment, product payload
  output or network activity from this command.
- [x] AC-003. Exercise one admitted operator connection in a temporary
  test harness. Compose the protected material, sectioned sampling,
  exact bounded review and one-use journal through the loopback driver.
  Refuse expiry and interruption without renewal. Never allow a second
  invocation to recover authority from a reservation.

## Tests and limits

Run locked offline and connected proofs, CLI denials, page checks,
formatting, Clippy, scope and whitespace checks. Require a separate live
qualification for protected installation, service activation, access
conditions, sufficient execution time and human approval. No real
listener, device key or route is enabled by the host.

## Completion record

### Technical acceptance · 2026-12-29

Editor `e19ced7c6d33a809c41d7e3bcefaa408fac0b02b`, macOS 27.2.1 arm64, Rust 1.99.1 and Node v25.6.1.
Use the [Task-170 pins](Task-170.md#technical-acceptance--2026-12-29)
and [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
The independent review identified a partial binding on failed comparisons.
The new regression reproduced it. The corrected handoff requires a token
created after successful comparison. Repeat static review passed.

The operator socket and prepared inputs must agree with this binding.
Swapped material, expiry, changed records and cancellation stopped before
sampling. Loss of receipt or cancellation after signing preserved the
reservation and terminal record without a programming session.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 48 common and one client test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 61 including common cases and six client tests passed with local sockets |
| `node --test experiments/task166-download-review/review_test.mjs` | 52 passed |
| In Task-153, `cargo test --locked --offline --lib root_passkey::tests`, `cargo test --locked --offline --doc root_passkey`, `node --test browser_test.mjs` | 9, 1 and 9 passed |
| Formatting, locked offline Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

Direct unprivileged invocations rejected no arguments, a service flag,
an extra endpoint option, an extra positional argument and the sole
check argument. No supplied value appeared in the output. Private logs
in `private/evidence/task166-download-approval-20261229/` follow.

| File | SHA-256 |
|---|---|
| `t172-qualified-proof.log` | `17fec147259252989739d915c7f9db9f6ffdfd1a1e2c784d2c9bd5e4c6b9bcd3` |
| `t172-qualified-local.log` | `a6cd6d3c6544183f4306dc3bb756ce7e532271d299976b4c9e8dbceec422724b` |

NOT RUN for privileged installation, actual service activation, browser
approval, physical timing, device access and the functional effect.
