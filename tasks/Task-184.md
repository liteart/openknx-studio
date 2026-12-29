# Task-184: Collect a single device authorization input on the host terminal

| Field | Value |
|---|---|
| Task ID | Task-184 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Synthetic input and local macOS pseudo-terminal tests |

## Purpose and dependencies

[Task-165](Task-165.md), [Task-166](Task-166.md), [Task-181](Task-181.md), [Task-183](Task-183.md) are Done.
The physical review in [Task-027](Task-027.md) requires one explicit
operator-supplied input for the generic authorization request. The
replacement browser and assertion carry no key. Use the foreground
controlling terminal of the dedicated macOS host so the secret never
needs an additional IPC frame. A terminal is an input source only.
The exact, verified passkey and the protected host remain necessary.

Read [the download contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and the pinned fork's public
`AuthorizeRequest` contract. This is an offline prerequisite for
a later installed dispatcher. Keep the existing checker, browser,
property writer and fork unchanged. No installation, real operator
input, key selection, authorization attempt or hardware action.

## Acceptance criteria

- [x] AC-001. In the connected broker proof only, provide one bounded
  input through the foreground controlling terminal of a dedicated
  host. Require one explicitly entered eight-digit hexadecimal
  unsigned value and a terminator. No default, fallback, retry,
  browser input, argument, environment, file, stdin or MCP path.
  Return a single typed fork request to the host. No protocol encoding.
- [x] AC-002. Disable and check echo before prompting. Discard pending
  input, stop on an unavailable, interrupted, cancelled, changed or
  expired session and restore and check the original terminal settings
  before returning a request. Keep the earlier deadline. Bound the
  input and erase the owned input buffers. Report coarse errors only.
  Document signal, terminal trust and memory limits.
- [x] AC-003. Exercise successful and rejected input, foreground,
  deadlines, cancellation, terminal setup and restoration failures.
  Use a real local pseudo-terminal with synthetic input to test echo,
  queued input and restoration. Demonstrate that the module adds no
  startup or device action. Verify the staged dependency pins and
  existing offline and connected rehearsal checks.

## Required checks

Run formatting, the locked offline broker checks and the pinned
loopback and private-fixture suites. Inspect the source and outputs
for secret-bearing diagnostics. Record the exact fork, dependencies,
test inputs, platform and results. Actual installed operation and
cross-account verification remain separate.

## Completion record

### Technical acceptance · 2026-12-29

Editor `d2e7840fdb2cd4b8fe50b8eb1e8437beadc923ef` on macOS 27.2.1 arm64, Rust 1.99.1,
Python 3.14.6 and Node v25.6.1. [Input and trust limits](../docs/POC-C-DOWNLOAD-PLAN.md#one-foreground-authorization-input)
cover the fixed `/dev/tty` path, nonblocking checks, cancellation and
managed restoration. The input is a host convention for the public
unsigned argument to `AuthorizeRequest::new` at local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`.
No new protocol code or real input was used.

Only the staged connected proof enables the additional `term`,
`process` and `signal` features of nix 0.31.3 (MIT) and declares
zeroize 1.9.1 (Apache-2.0 or MIT) directly with defaults off.
The cached crate manifests and resolved macOS features were checked.
The combined temporary lock SHA-256 is
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
Removing only the direct zeroize entry from the broker in this lock
reproduced the previous digest. No new package version was introduced.

Initial PTY results were 3/9. Restoring canonical mode set a pending
input flag. A final input flush now permits an exact comparison and the
host refuses an initially pending state. The focused build initially
included unused endpoint fixtures and failed Clippy. It now stages the
input without the network driver or peers. The first separate foreground
experiment stopped before the prompt because the sandbox denied the
child opening its own controlling terminal. The authorized rerun used
only a new foreground PTY for each child and fixed synthetic inputs.
The valid, malformed, interrupt and timeout cases returned the expected
statuses. No key bytes echoed. Terminal settings and thread signal masks
matched after all four. No process inspected the operator's terminal.

| Checks from the editor root unless indicated | Outcome |
|---|---|
| `python3 -B experiments/task166-download-review/verify_connected.py --terminal-only` without private fixture or peers | PASS 9 owned tests and Clippy |
| `python3 -B experiments/task166-download-review/verify.py` | PASS 56 broker and 1 argument test |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 77 broker and loopback, 7 browser, 9 terminal tests |
| `node --test experiments/task166-download-review/review_test.mjs` | PASS 73 |
| In `experiments/task153-broker`, `cargo fmt --all -- --check`, `cargo clippy --locked --offline --lib --tests -- -D warnings`, `cargo test --locked --offline --lib root_passkey::tests` and `cargo test --locked --offline --doc root_passkey` | PASS 9 and 1 doctest |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, Ruff on both staging scripts, `python3 -B scripts/check_project_scope.py` and `git diff --check` | PASS |

Full rehearsals used the registered archive
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`
and the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer).
Private logs under `E=private/evidence/task166-download-approval-20261229`
include `184-connected.log` (SHA-256
`0a70319f5156efe2ca4165e9071fbb8df058f4ec64e5ff1ed7c6c6eb09b4b1d4`)
and the independent `python3 -IB "$E/184-native-pty2.py"` run
in `184-native-controlled.log` (SHA-256
`2ef97390de2ee85937e44cc953c6ad29abbca1b1260fa8ff30e8329e8e6794ae`).
Independent static review passed for this input module.
No selected synthetic mixed-case input or prompt was present in the
four inspected passing logs. The host still needs a qualified driver and an installed cross-account
test. No host installation, real credential, authorization exchange,
device access or physical effect occurred.
