# Task-169: Serve one replacement review through the operator browser

| Field | Value |
|---|---|
| Task ID | Task-169 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS loopback and synthetic service |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-168](Task-168.md) are Done.
The [operator channel](../docs/POC-C-DOWNLOAD-PLAN.md#operator-connection-in-the-connected-rehearsal)
and the page are exercised separately. The property browser has no command
to present this replacement. Build a dedicated client in the temporary
proof using the existing Task-153 local transport and private bootstrap.

## Requirements and acceptance

- [x] AC-001. Build a standalone client with an explicit review command.
  Refuse endpoint, plan and credential arguments. Authenticate the fixed
  service before creating a browser session. Keep the property client
  and installed service unchanged.
- [x] AC-002. Use the fixed loopback origin, private session, one deadline
  and bounded HTTP requests. Remove the bootstrap before releasing a
  challenge. Forward one exact submission and return only the matching
  recording receipt. A missing receipt leaves the outcome uncertain.
- [x] AC-003. Test the real HTTP framing and Unix client together against
  temporary software peers. Cover denial, replay, deadline, cleanup and
  an invalid receipt. The normal entry must reject invalid arguments
  before any connection.

## Tests and limits

Run the temporary locked build, offline and connected rehearsals,
simulated page tests, formatting, Clippy, scope and whitespace checks.
No live service, Safari, credential, service installation, hardware or
phase decision. Task-027 retains the actual operator qualification.

## Completion record

### Technical acceptance · 2026-12-29

PASS for [the temporary client](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-replacement-browser)
at editor `61db9ab9e21177b953525b9b252c2e6d702a05ba`. The coordinator ran the checks
on macOS 27.2.1 arm64 with Rust 1.99.1, Node v25.6.1 and the
[Task-168 product and fork pins](Task-168.md#technical-acceptance--2026-12-29).
Independent static review passed for the local proof.

The offline Clippy check initially identified an unused test constructor.
The connected run subsequently rejected the location of the test accessor.
Both are now confined to the temporary connected test build. Neither
warning is suppressed.

| Reproduction | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 40 common and one argument test passed. Client built, locked Clippy passed |
| [Connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal) with [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer) | 46 including common cases, six client tests including the argument test passed |
| `node --test experiments/task166-download-review/review_test.mjs` | 52 passed |
| [Standalone checks](Task-166.md#technical-acceptance--2026-12-29) and `node --test browser_test.mjs` in the broker | Nine verifier tests, one compile-fail doctest and nine page tests passed |
| [Plan regressions](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction) | 87 product and four peer tests passed. Identical preview |
| Rust formatting, Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

The offline binary exited 1 with an argument error, empty stdout and no
argument echo for no arguments, `--assert`, `--review forbidden-value`,
and `--review` with either `--credential` or `--endpoint` and the same
extra value. The real socket tests confirmed bootstrap removal before
disclosure, exact forwarding, expiry, cleanup, replay denial and no
positive reply on a lost or mismatched receipt.

Private logs under `private/evidence/task166-download-approval-20261229/`

| File | SHA-256 |
|---|---|
| `t169-final-proof.log` | `cb9f0b8d2152fc09c9d75626c489518a2db894dcd06e77054630b1eabb7f8b75` |
| `t169-final-local.log` | `147a3e06fd3fb66d73444930cc9435db09255f684fbc284685af9aaee062609a` |
| `t169-dom.log` | `9521c807393d3cc9ae63fce021f3e1090fbfecd220ece1befccfc6290fa2043b` |

Actual Safari, privileged service, human approval and hardware NOT RUN.
