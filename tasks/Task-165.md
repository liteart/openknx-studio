# Task-165: Dispatch qualified connected classic memory writes

| Field | Value |
|---|---|
| Task ID | Task-165 |
| Status | Ready |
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

- [ ] AC-001. Dispatch one caller-selected classic long block only on a
  matching open session and within an explicit qualified path bound.
  Use the existing capacity policy and codec. Require EFF 0, valid lengths
  and exact response bytes. Retain standard-only limits on existing APIs.
- [ ] AC-002. Unknown, insufficient or conservative paths and invalid
  requests fail before sending. Missing or mismatched responses after
  possible dispatch retain uncertainty and close-only behavior. No retry,
  splitting, fallback, product logic or implicit approval.
- [ ] AC-003. Preserve feature gating, bounded timeout, cancellation,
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

Pending implementation and review. No hardware access.
