# Task-180: Independently acquire and compare the selected post-download image

| Field | Value |
|---|---|
| Task ID | Task-180 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download readback |
| Requirement references | [R-010, R-022, R-023, R-024](../docs/REQUIREMENTS.md) |
| Evidence level | Offline and owned UDP loopback |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-171](Task-171.md), [Task-179](Task-179.md) are Done.
[Task-027](Task-027.md) DR-003 and TEST-002 require an independent
configuration comparison after a download. [Task-179](Task-179.md)
can record the reference to that evidence. The available connected
postcheck is confined to the synthetic writer. The prior one-time
baseline acquisition cannot be replayed as current evidence.

## Requirements and acceptance

- [x] AC-001. Provide an explicitly selected unprivileged postcheck for
  the one compiled switch profile. Default to offline. Check private
  material, target, plan and operation digests and the declared retired
  writer before contact. Accept no credentials, user-chosen read offsets
  or write requests. Keep Secure and write features disabled.
- [x] AC-002. Independently acquire the five exact spans in bounded
  sessions with repeated identity, status and capacity checks using only
  the pinned public fork API. Preserve cancellation, primary failure,
  both closure outcomes and incomplete evidence with no retries.
  Compare via the existing After comparator only when complete.
- [x] AC-003. Reserve a private durable observation record before
  contact. Bind the completed result to the supplied input, observed
  image, plan and closure records. Require an exact match, stable scope
  and confirmed cleanup to report a match. No inference of physical
  effect, accessibility, program approval or successful download.

## Tests and limits

Use the [readback procedure](../docs/POC-C-DOWNLOAD-PLAN.md) and
the Task-165 fork. Test exact and changed simulated observations, short
or missing reads, cancellation, identity and closure failures and the
actual command against an owned local peer. Verify the locked build,
feature set, lint, formatting, scope and existing observation regressions.
No installation or device contact during implementation. Live observation
requires an actual preceding operation, verified writer retirement and
a separately confirmed route and target.

## Completion record

### Technical acceptance · 2026-12-29

Editor `ba9bfd2e5dbda83283a1acf3fcaa0aee0983db72`, macOS 27.2.1 arm64,
Rust 1.99.1, Python 3.14.6. Follow the
[observation procedure](../docs/POC-C-DOWNLOAD-PLAN.md#independent-image-readback).
Task-165 fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`,
only `dpt` enabled. The observer regression keeps the Task-173 pin.
Both use the Task-179 ACL dependency. The temporary combined readback
lock SHA-256 is `6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297`.
All registry entries matched the existing lock inventories.
The private product SHA-256 is
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The stock knx-sim 0.12.0 source inventory SHA-256 is
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`.

| Command from the editor root | Result |
|---|---|
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --build-readback` | Six offline tests passed, uninstalled binary exported |
| `python3 -IB poc/product-download/function-proof/postcheck_check.py --loopback` | Six offline and five command tests passed |
| `python3 -IB poc/product-download/function-proof/observer_check.py --loopback` | 13 offline and three command tests passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 71 connected and six additional regression tests passed |
| rustfmt, locked offline Clippy with warnings denied, Ruff format and lint, scope and whitespace | PASS |

The initial build required the runtime handle for the flavor query,
an explicit metadata import and byte-wise digest formatting.
An initial cancellation test raced a fast local peer. The final test
waits for the actual first packet on an owned silent UDP socket before
SIGINT. It preserved the primary gateway failure, cancellation and
unconfirmed closure. A wrong plan stopped before intent or contact.
A wrong serial stopped before memory access and recorded both closes.

The synthetic frontend seeded only the five selected spans through
the simulator's public product model. A matching image and a one-byte
change each completed 13 sessions. Only the first produced a digest
over the two private records. Existing output blocked replay. No
device image, credentials or installation details were exported.

The private trial `python3 -IB private/evidence/task027-download-20261229/check_readback.py <binary> <binary-sha256>`
used the historical target and plan, a loopback route and synthetic
retirement and receipt. Offline checking reproduced the plan and
rejected 13 changes without creating a report. Trial script SHA-256
`dabfc68ba27d03dd1354cdc827680fc2d4e7279f94de0b8b97acd7d89945f6b7`.
Private binary SHA-256
`607193a89216718d8c45bd1cf1f5b591826b11a38f6c61a9c9c25c09bffebc70`.

Private logs in `private/evidence/task173-passive-group-20261229/`
except the last in `private/evidence/task166-download-approval-20261229/`.

| Log | SHA-256 |
|---|---|
| `t180-build.log` | `6eb6d52769d8878b07d66e4f8efda86be8b83aac4572e26f1061f2514adecb8d` |
| `t180-cancel2.log` | `f80f50f51192d394879d1bf467540bcee74ef3c46e59c98d9105b90ac3826e39` |
| `t180-private.log` | `a332206c87e88588d5555a1658537d61d072d32a143862f03e7bb18b5fc18705` |
| `t179-shared2.log` | `01b1fa3ba17fac7c3b9109dea4065e1f66277915a4a7ba78b43c10c121ec5439` |
| `t180-regression-local.log` | `9f9e4058523a839ecdd460dbd3612e5fe4169a89ff672e460bca8c7f69f22933` |

Independent static review found no material blocker within this scope.
Physical download, live readback and functional verification are
NOT RUN. The receipt and retirement declarations require independent
verification. This sample cannot prove atomicity or release Task-028.
