# Task-172: Qualify a one-shot replacement host and exercise its local handler

| Field | Value |
|---|---|
| Task ID | Task-172 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS startup checks and loopback handler |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-153](Task-153.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-171](Task-171.md) are Done.
The installed property service requires an unexpired property plan.
Reusing that entry would give stale evidence the wrong role. Build the
[replacement review](../docs/POC-C-DOWNLOAD-PLAN.md#protected-replacement-material)
as a separate temporary host with a check-only installed entry and test
the single-use handler with a synthetic installation.

## Requirements and acceptance

- [ ] AC-001. Qualify fixed, protected host inputs, executable SHA-256,
  running code identity, operator identity and the preceding property
  manifest. Check the selection and predecessor under the existing lock.
  Preserve the original property service and all historical records.
- [ ] AC-002. Build an explicit check-only command which rejects alternate
  paths, unprivileged invocation, inconsistent identities, stale selection
  and changed records. No listener, approval, enrollment, product payload
  output or network activity from this command.
- [ ] AC-003. Exercise one admitted operator connection in a temporary
  test harness. Compose the protected material, sectioned sampling,
  exact bounded review and one-use journal through the loopback driver.
  Refuse expiry and interruption without renewal. Never allow a second
  invocation to recover authority from a reservation.

## Tests and limits

Run locked offline and connected proofs, CLI denials, page checks,
formatting, Clippy, scope and whitespace checks. Require a separate live
qualification for protected installation, service activation, access
conditions, sufficient execution time and human approval. No real
listener, device key or route is enabled by the host.

## Completion record

Pending.
