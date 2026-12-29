# Task-199: Preserve the closed diagnostic endpoint after an operator comparison

| Field | Value |
|---|---|
| Task ID | Task-199 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS filesystem and Unix socket proof |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md) are Done.
[Task-027](Task-027.md) needs a two-sided connection check before
using the installed foreground host. The diagnostic retains its socket
after closing. An existing name blocks the next start. Read
[AGENTS.md](../AGENTS.md), [the operator comparison](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read),
[the endpoint](../docs/POC-C-DOWNLOAD-PLAN.md#dedicated-replacement-endpoint),
[the locked review](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [the installation procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [ ] AC-001. Check the two separately retained successful diagnostic
  outputs, exact correlation and proposal against the original private
  review. Bind the accounts, file set and observed socket identity to
  a separately checked digest. Reject ambiguous, one-sided, stale,
  malformed or substituted evidence. These are operator records.
  Explicitly require human observation of both command exits.
- [ ] AC-002. Use an explicit offline administrator command separate
  from device service, placement and connection checks. Require a fixed
  installed image, independent code pins and the protected route lease.
  Recheck the selected account, installed services, store, proposal,
  empty execution directory, expiry, socket metadata, exact ACL and
  inactivity. No automatic cleanup or service invocation.
- [ ] AC-003. Preserve the exact socket under one fixed unused name in
  the same protected directory with a no-replace rename. Do not delete
  anything, change the prior property socket or replace retained state.
  Sync the parent, recheck and report uncertainty after an unconfirmed
  rename. Do not represent preservation as authentication, diagnostic
  success or permission to perform a device action.

## Required checks

Exercise exact paired outputs and negative cases, a live listener, an
inactive socket, conflicting or changed identities, ACL and ownership
errors, a held lease and a non-empty journal. Verify the renamed inode
and a subsequent fresh bind in a disposable directory. Inject failures
before and after rename. Run real CLI refusals and relevant broker,
connected, placement and project checks. Keep packaging, installed
actions, cross-account qualification and hardware separate.

## Completion record

Pending.
