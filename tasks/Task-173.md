# Task-173: Observe selected switch writes through a bounded UDP tunnel

| Field | Value |
|---|---|
| Task ID | Task-173 |
| Status | In progress |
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

- [ ] AC-001. On an exclusively held plain UDP tunnel observe only the
  selected group destinations. Return the indicated source, group,
  relative observation time and validated compact DPT 1.001 write.
  Reject ambiguous decoding. No raw unrelated traffic in results.
- [ ] AC-002. Enforce framing, endpoint, channel and sequence handling.
  Acknowledge transport requests as required, count a retransmission
  once and send no application request. Bound elapsed time, packets and
  retained events. Support cancellation and preserve uncertainty.
- [ ] AC-003. Retain a strict close path even on failure. A missing or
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

Pending.
