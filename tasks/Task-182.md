# Task-182: Measure the selected continuous preflight without authorization or writes

| Field | Value |
|---|---|
| Task ID | Task-182 |
| Status | In progress |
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

- [ ] AC-001. Require an explicit separate command, strict prior image
  reference, exact registered plan, target, direct route, exclusive
  commissioning declaration, bounded expiry and durable fresh intent.
  Deny cross-use of the After input, mode, output or receipt.
- [ ] AC-002. Use the Task-165 read-only feature set. Check the selected
  path capacity, identities, accessible profile properties, Device
  Control and Loaded states, then read all five spans in one session.
  Accept no key, authorization service, write, restart, arbitrary read
  selection or automatic retry. Retain cancellation, partial lengths,
  timing and cleanup independently on failure.
- [ ] AC-003. Compare only complete closed observations through the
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

Pending.
