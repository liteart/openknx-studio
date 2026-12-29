# Task-181: Admit one replacement operator under the installed host lease

| Field | Value |
|---|---|
| Task ID | Task-181 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Non-test build and unprivileged macOS socket tests |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-178](Task-178.md) are Done.
[Task-027](Task-027.md) needs the installed checks and the one-shot
listener to operate under a single lock. The current checker drops
the lease, and the [dedicated endpoint](../docs/POC-C-DOWNLOAD-PLAN.md#dedicated-replacement-endpoint)
is compiled only for tests. Join these two parts in the connected
broker without adding an activation mode to the diagnostic checker.

## Requirements and acceptance

- [ ] AC-001. Compile a non-test, fixed-path, root-only entry which
  obtains the verified lease, prepared material, pinned operator and
  ACL identity from the installed checks. Preserve the original
  monotonic deadline, cancellation and the selection expiry.
- [ ] AC-002. Bind exclusively inside the same protected store with
  the exact socket ACL. Recheck directory, socket, peer, lock and
  selected material through the first complete command. Reject any
  change, stale endpoint or second connection. Hand off only the
  original verified operator and locked selection.
- [ ] AC-003. Keep arbitrary endpoints, simulated identity and receipt
  interruption confined to tests. Preserve the property service,
  check-only command and historical evidence. Admission by itself
  cannot issue an assertion or execute a device operation.

## Tests and limits

Build the connected library without test support and run formatting,
Clippy, scope, offline and owned local socket regressions. Exercise
wrong peer policy, cancellation, timeout, stale and changed socket
or ACL, and loss of host or selection integrity during admission.
Do not install, bind the protected path, contact hardware or request
a passkey in this increment. Cross-UID access, deployment, live
dispatch and real approval remain separate Task-027 evidence.

## Completion record

Pending.
