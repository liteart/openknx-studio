# Task-212: Rehearse the review deadline through the capture client and local HTTP server

| Field | Value |
|---|---|
| Task ID | Task-212 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Owner | Primary coordinator and Rust implementation agent |
| Evidence level | Local macOS simulation with synthetic approval |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-187](Task-187.md), [Task-190](Task-190.md),
[Task-194](Task-194.md), [Task-196](Task-196.md) and [Task-203](Task-203.md)
are Done. [Task-027](Task-027.md) needs an assessment of the time
available for the review. The earlier delay test passes the simulated
submission directly to the client. The browser transport tests have
their own software peer. Neither test measures
waiting for the capture client and the browser under the same
[foreground deadline](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment).

## Acceptance criteria

- [ ] AC-001. Exercise the connected fixture, journal capture, real
  HTTP serving loop and temporary bootstrap together on ephemeral
  loopback. Use the normal page request order, one simulated review and
  the existing software authenticator. Check bootstrap removal, proposal
  binding and the receipt observed through HTTP. No Safari or enrollment.
- [ ] AC-002. Debit the measured 12.533 s Before as in Task-203. Add
  bounded, separately measured waits before client connection and page
  access. Verify that admission, HTTP delivery and input share the
  original timing limits. Account for the two-second delivery and
  96-second dispatch reserves and the exclusive rounded submission cutoff.
  Refuse a deliberately declined terminal input and check no dispatch or
  successful transfer. Include an expired browser case with no submission,
  input callback or recorded approval.
- [ ] AC-003. Retain the earlier timing, transfer and browser cases.
  Run focused, full connected and repository checks. Record actual
  results, revisions, known limitations and private evidence digests.
  Keep the production build, limits and permissions unchanged.

## Required checks

1. Reproduce the two separate paths in the prior source. Verify the
   original timing records and the pinned local peer and fork revisions.
2. Run both new cases and the earlier transfer cases with
   `verify_connected.py --transfer-only`. Require a released store lock
   and an empty operator file after both refusals.
3. Run the complete connected suite with the original browser and terminal
   tests, the standard repository checks and independent source review.
   A failed test or missing evidence leaves the corresponding claim open.
4. Follow up the first parallel run's failed store check. In the host
   dispatch and new HTTP cases require the busy result while the store
   is held and expose any error on immediate reacquisition. Keep the
   single attempt. Repeat the serial device cases and full invocation
   under `RUST_TEST_THREADS=4`. If the runner isolates process creation,
   compare the complete inventory with the earlier run to exclude lost
   coverage and keep every existing timeout.

## Constraints

Follow [AGENTS.md](../AGENTS.md) and the
[local transfer contract](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account).
Test-only changes. Use the disposable same-account fixture, private
temporary files, loopback simulator and bounded waits. No installed
endpoint, privileged command, live credential, device key or physical
traffic. This test cannot qualify human timing, prove the presence of
a user or authorize hardware. It creates no new prerequisite for a
product phase.
