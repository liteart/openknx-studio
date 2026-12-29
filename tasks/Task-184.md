# Task-184: Collect a single device authorization input on the host terminal

| Field | Value |
|---|---|
| Task ID | Task-184 |
| Status | In progress |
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

- [ ] AC-001. In the connected broker proof only, provide one bounded
  input through the foreground controlling terminal of a dedicated
  host. Require one explicitly entered eight-digit hexadecimal
  unsigned value and a terminator. No default, fallback, retry,
  browser input, argument, environment, file, stdin or MCP path.
  Return a single typed fork request to the host. No protocol encoding.
- [ ] AC-002. Disable and check echo before prompting. Discard pending
  input, stop on an unavailable, interrupted, cancelled, changed or
  expired session and restore and check the original terminal settings
  before returning a request. Keep the earlier deadline. Bound the
  input and erase the owned input buffers. Report coarse errors only.
  Document signal, terminal trust and memory limits.
- [ ] AC-003. Exercise successful and rejected input, foreground,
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

Pending.
