# Task-173: Observe selected switch writes through a bounded UDP tunnel

| Field | Value |
|---|---|
| Task ID | Task-173 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knust-fork / passive group observation |
| Requirement references | [R-004, R-010, R-022, R-023](../docs/REQUIREMENTS.md) |
| Evidence level | Offline protocol and owned loopback |

## Purpose and dependencies

[Task-015](Task-015.md), [Task-016](Task-016.md), [Task-017](Task-017.md), [Task-165](Task-165.md) are Done.
[Task-027](Task-027.md) DR-004 needs a way to distinguish an indicated
group write from a local confirmation, unsupported service or retry.
The inherited high-level callback can classify failed APCI decodes as
writes and its disconnect does not require a gateway reply. Add a
narrow typed operation to local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` following the
[component boundary](../docs/ARCHITECTURE.md) and fork instructions.

## Requirements and acceptance

- [x] AC-001. On an exclusively held plain UDP tunnel observe only the
  selected group destinations. Return the indicated source, group,
  relative observation time and validated compact DPT 1.001 write.
  Reject ambiguous decoding. No raw unrelated traffic in results.
- [x] AC-002. Enforce framing, endpoint, channel and sequence handling.
  Acknowledge transport requests as required, count a retransmission
  once and send no application request. Bound elapsed time, packets and
  retained events. Support cancellation and preserve uncertainty.
- [x] AC-003. Retain a strict close path even on failure. A missing or
  invalid disconnect response cannot support a successful observation.
  Keep management writes and Secure disabled. No product or installation
  logic belongs in this service.

## Tests and limits

Use typed codec cases and an owned local UDP peer. Exercise both values,
non-writes, malformed and wrong-route traffic, duplicates and gaps,
limits, cancellation, incomplete exchange and failed close. Check sent
frames, formatting, locked offline Clippy, compile checks and regressions.
Record primary sources, exact revision and limits. Source attribution is
unauthenticated. This task neither verifies a physical effect nor opens
a real gateway. Pin the local fork revision before editor use.

## Completion record

### Technical acceptance · 2026-12-29

Local fork `7c444cb48a1960e967adb744180db5b35d0ea2ee`
on `task/Task-173-passive-group`. See `TASK173-PASSIVE-GROUP.md`
there for primary source pins, API, exact commands and limitations.
No publication of the fork. This revision is for observation only.
Preserve the Task-165 pin for plan compilation and dispatch.

The initial compile test failed on the absent API. Final independent
static review passed. On macOS 27.2.1 arm64, Rust 1.99.1, locked
offline metadata resolved only `dpt` on the root. Formatting, all-target
compile, focused Clippy with warnings denied and whitespace checks passed.

- The new suite passed seven pure and seven loopback tests. Of all 65,536
  compact byte pairs, only the two expected switch writes produced events.
  An IP retransmission repeated the acknowledgment without adding a second
  event. Media repetitions remained marked. The peer observed no group
  requests or management traffic.
- Eight strict disconnect regressions passed. Interruptions and incomplete
  cleanup cannot produce a successful observation.
- On both the baseline and final code, the audited Task-015 APCI, TPCI,
  cEMI, switch and sequence filters passed 36 tests. The final combined
  run included the seven pure tests only once.

Private logs in `private/evidence/task173-passive-group-20261229/`

| File | SHA-256 |
|---|---|
| `checks-final.log` | `69850d321d4a5a47b2eee3e750ac235dac34c1b64a1d8b92d249ace048e62cf7` |
| `regression-final.log` | `e5707580c635c570dc219239c32aa9ef76c332ad6f4ae0215e1af7081cfa7f39` |
| `gateway-final.log` | `2e2aee42abd51b44ffa047451ff629159b9ad6b68b9a603c604935638ee8b511` |

NOT RUN on hardware or Windows. A received indication cannot establish
the sender's authenticity, actual press or physical load state.
Dropping the entire future can interrupt cleanup. Use explicit cancellation
and await completion.
