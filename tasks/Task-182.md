# Task-182: Measure the selected continuous preflight without authorization or writes

| Field | Value |
|---|---|
| Task ID | Task-182 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download readback |
| Requirement references | [R-010, R-022, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and owned UDP followed by a separate Task-027 observation |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-171](Task-171.md), [Task-180](Task-180.md) are Done.
[Task-027](Task-027.md) recorded a [failed longer read](Task-027.md#first-authorized-hardware-preflight--incomplete).
The shorter observations and [independent After command](../docs/POC-C-DOWNLOAD-PLAN.md#independent-image-readback)
cannot characterize the full Before comparison in one device session.
Provide the missing read-only measurement in the existing proof.

## Requirements and acceptance

- [x] AC-001. Require an explicit separate command, strict prior image
  reference, exact registered plan, target, direct route, exclusive
  commissioning declaration, bounded expiry and durable fresh intent.
  Deny cross-use of the After input, mode, output or receipt.
- [x] AC-002. Use the Task-165 read-only feature set. Check the selected
  path capacity, identities, accessible profile properties, Device
  Control and Loaded states, then read all five spans in one session.
  Accept no key, authorization service, write, restart, arbitrary read
  selection or automatic retry. Retain cancellation, partial lengths,
  timing and cleanup independently on failure.
- [x] AC-003. Compare only complete closed observations through the
  existing Before comparator and require the prior observed image,
  different from the plan. Keep measurement evidence distinguishable
  from postconditions, timing guarantees, permissions and deployment.

## Tests and limits

Exercise the command on owned loopback with different, matching and
changed images, interruption or incomplete contact, and mode confusion.
Run offline policy tests, the existing After regressions, formatting,
lint and scope checks. A physical measurement belongs separately to
Task-027. Its outcome may block the long session and never establishes
write timing, device access or a human approval.

## Completion record

### Technical acceptance · 2026-12-29

Editor `c2ca15955d55c5c5ffaae03d80f5c9bcb0b363c8`, macOS 27.2.1 arm64, Rust 1.99.1 and Python 3.14.6.
Use the [continuous read procedure](../docs/POC-C-DOWNLOAD-PLAN.md#continuous-before-measurement)
and [Task-180 pins](Task-180.md#technical-acceptance--2026-12-29).
The combined lock and fixture hashes are unchanged. The Task-165
fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` enables only
`dpt`. The initial command build failed on the missing
`measure_before` function. The implemented service uses the same
typed reads and closure code as the After command. The authorization
step is checked as a boundary in the plan and never issued.

| Command from editor root | Result |
|---|---|
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --build-readback` | Nine offline tests passed, uninstalled binary exported |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | Nine offline and nine command tests passed |
| `python3 -IB private/evidence/task027-download-20261229/check_readback.py <binary> <binary-sha256>` | Previous offline After selection reproduced, 13 invalid inputs rejected |
| Locked offline Clippy with warnings denied, rustfmt, Ruff, project scope and whitespace checks | PASS |

The synthetic comparison used one session with 76 typed memory calls
for each complete observation. The pinned different image was accepted.
Another different image and an already matching image were rejected.
Swapping Before and After inputs caused no contact or report. A wrong
serial prevented memory reads. SIGINT during missing gateway setup
retained the original failure, cancellation and unconfirmed closure.
The previous 13-section After and replay tests also passed.

Private exported binary SHA-256
`47eaa31cd61f801a9541ccd2c214501a63cee47b7abe316c74cebdbe51ac02f7`.
Private logs in `private/evidence/task173-passive-group-20261229/`.

| Log | SHA-256 |
|---|---|
| `t182-build.log` | `a6c82efc976099a2225749ab7ad29547e097a2d9dda3fe196be1294943b31d43` |
| `t182-final.log` | `5c10aa64658b33c9f4e3c3b8d77520d2643525e8519d0200d3a43d9204422268` |
| `t182-private.log` | `a332206c87e88588d5555a1658537d61d072d32a143862f03e7bb18b5fc18705` |

Independent static review found no material issue with the tool or
its private one-use wrapper. This result covers the read-only tool. Actual hardware observations
belong to Task-027. No test supplies device authorization, a write
duration or evidence of a successful deployment.
