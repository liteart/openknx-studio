# Task-165: Dispatch qualified connected classic memory writes

| Field | Value |
|---|---|
| Task ID | Task-165 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knust-fork / connected management session |
| Requirement references | [R-004, R-010, R-022, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and synthetic loopback |

## Scope and dependencies

[Task-027](Task-027.md) needs the 52-byte classic Verify Mode blocks in the
[reviewed plan](../docs/POC-C-DOWNLOAD-PLAN.md). The original connected
writer accepts at most 12 bytes. Add a separate typed path for classic
writes with exact verification. [Task-021](Task-021.md), [Task-160](Task-160.md),
[Task-162](Task-162.md) and [Task-163](Task-163.md) are Done. Start from
fork `4cc15e1af93f5570fafc57676520f0441895b349`.

## Requirements and acceptance

- [x] AC-001. Dispatch one caller-selected classic long block only on a
  matching open session and within an explicit qualified path bound.
  Use the existing capacity policy and codec. Require EFF 0, valid lengths
  and exact response bytes. Retain standard-only limits on existing APIs.
- [x] AC-002. Unknown, insufficient or conservative paths and invalid
  requests fail before sending. Missing or mismatched responses after
  possible dispatch retain uncertainty and close-only behavior. No retry,
  splitting, fallback, product logic or implicit approval.
- [x] AC-003. Preserve feature gating, bounded timeout, cancellation,
  cleanup and transport sequencing. Review typed API and evidence under
  [AGENTS.md](../AGENTS.md) and the fork contract. Only synthetic traffic
  on loopback. No physical tests, Secure activation or fork publication.

## Required tests and evidence

1. Check the standard boundary, first long block, 52-byte block with
   cEMI information length 55 and upper bound. Verify transmitted framing,
   reply correlation and exact data under synthetic transport.
2. Reject incomplete paths, one-byte short capacity, target mismatch,
   malformed framing, wrong data and interrupted responses. Check dispatch
   status, no retry and safe cleanup.
3. Regress legacy sessions and feature-off behavior, run formatting,
   focused offline Clippy and diff checks. Record source, commands, outcomes,
   platform, independent review and untested limits. The editor must pin
   the reviewed commit before integration. Task-028 remains closed.

## Completion record

### 2026-12-29 · PASS for the connected service

- Local fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` on
  `task/Task-165-qualified-memory`. No fork publication. See
  `TASK165-QUALIFIED-MEMORY.md` in that revision for primary source pins,
  test commands and typed API. Editor pin
  `384c03c88d1dcb3e42d0359c653cc748665fb7de`.
- macOS 27.2.1 arm64, Rust 1.99.1. Formatting, both Clippy configurations,
  compile checks, 44 protocol tests, 25 cEMI/codec/path tests and four
  feature-off compile-fail checks passed. The sandbox initially denied UDP
  bind. On loopback, 49 session and 16 peer tests passed with the opt-in,
  then 23 session tests passed with it disabled.
- The 12, 13, 52 and 63 byte cases passed. Unknown or insufficient capacity
  and wrong targets were rejected before dispatch. Negative confirmations,
  wrong payloads and missing replies preserved uncertainty. The larger
  receive limit was confined to one exchange.
- Editor [reproduction](../docs/POC-C-DOWNLOAD-PLAN.md#reproduction)
  passed with 82 parser and three peer tests, formatting, Clippy, scope and
  whitespace checks. Comparing the preview with the Task-026 fixture
  confirmed only the fork ID and trailing digest changed. The previous
  digest failed review as required.
- Logs in `private/evidence/task165-transport-20261229/` include
  `session-final.log` and `checks-coordinator.log`. The private Task-027
  directory contains the editor `pin-*` outputs. Independent static review
  found no material issues. No maintainer decision implied.
- A delayed response after cancellation can prevent standard-frame cleanup.
  Retire the tunnel on uncertainty. Actual route qualification, Windows,
  live hardware and the full application download were NOT RUN.
  Task-027 may now use the service under its own controls.
