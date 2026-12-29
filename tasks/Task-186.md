# Task-186: Carry the protected route binding into the device execution journal

| Field | Value |
|---|---|
| Task ID | Task-186 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline local files and synthetic passkey verification |

## Purpose and dependencies

[Task-166](Task-166.md), [Task-167](Task-167.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-183](Task-183.md), [Task-185](Task-185.md) are Done.
[Task-027](Task-027.md) needs its original host and selection checks
after the one-use review. The previous handoff kept the store lock and
the open journal but dropped the route lease. The earlier check for
an empty directory cannot apply once the review receipt has been filed.

Use the [download and operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and the existing temporary broker. Retain
the original protected binding and validate the exact staged files.
Stored records cannot restore an execution capability. Keep this work
independent of device access, terminal input, timing qualification,
service installation and hardware approval.

## Acceptance criteria

- [ ] AC-001. Move the original locked selection, validated predecessor,
  host binding and receipt identity into the device journal. Preserve
  the existing rehearsal and property behavior. Never recreate an
  authorization from filenames or from records on disk.
- [ ] AC-002. Check the held directory and exact allowed entries as
  the receipt and journal are created. Check the pinned receipt bytes,
  held file identities, owner, type, mode, ACL, link count, bounded
  lengths and expected journal bytes. Detect changes between durable
  boundaries. A new or replaced record cannot be silently accepted.
- [ ] AC-003. Before a device intent can escape, check the current
  predecessor, host, lock, selection, product and journal under the
  original lease, including after intent persistence. Fail closed on
  any loss of binding. Never append to an untrusted record or revive
  a stopped journal. Require an authenticated, matching host for a
  device handoff. An offline review alone cannot dispatch.

## Required checks

Use a private temporary store and software authenticator. Test a valid
protected handoff, lock lifetime, missing host, replaced files and
directories, extra names, link and permission changes, same-size
tampering, interrupted persistence, changed material and predecessor.
Check both before and after at least one durable step. Preserve the
predecessor evidence. Run the offline, connected and browser regressions
and repository scope checks. Record exact versions, commands and results.

## Completion record

Pending.
