# Task-198: Place a verified review in the protected store under the existing lock

| Field | Value |
|---|---|
| Task ID | Task-198 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS placement command and unprivileged filesystem fixtures |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-176](Task-176.md), [Task-183](Task-183.md), [Task-191](Task-191.md), [Task-196](Task-196.md), [Task-197](Task-197.md) are Done.
[Task-027](Task-027.md) has separately identified tools and can
prepare a private review. The installed host must find exact protected
inputs and an empty execution directory under the earlier route lock.
The checked preparation command cannot place these inputs. Read
[AGENTS.md](../AGENTS.md), [the protected selection](../docs/POC-C-DOWNLOAD-PLAN.md#protected-selection-for-review),
[the previous operation](../docs/POC-C-DOWNLOAD-PLAN.md#one-replacement-after-the-property-operation),
[the host check](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check),
[the preparation contract](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files)
and [the local tools](../docs/POC-C-DOWNLOAD-PLAN.md#local-foreground-candidate).

## Acceptance criteria

- [ ] AC-001. For one private operator directory, rebuild the physical
  selection, host record and exact preview from the pinned product,
  material and preparation. Bind all six files and the owner to a
  separately checked digest. Refuse rehearsal, a changed input, an
  untrusted file or directory, stale input and unexpected commands.
- [ ] AC-002. Keep placement in a separate offline command. Require
  root and wheel, fixed installed identities, independent file and
  helper pins, the selected operator, the existing exclusive lock,
  verified property history, route, target and prior manifest.
  Recheck under the same lock. Do not enroll, issue a challenge,
  create a listener, change a predecessor or expose a device command.
- [ ] AC-003. Create only the four fixed protected files and an empty
  private execution directory. Preserve the baseline and preview outside
  the store. Require exclusive creation, trusted permissions and ACLs,
  bounded reads and durable writes. Publish the execution directory last
  without replacement. Retain partial state on any interruption. Report
  uncertainty if the final publication cannot be confirmed. Never delete
  stale sockets or retry an incomplete placement.

## Required checks

Test valid and changed inputs including proposal, precursor and target,
the real offline command refusals, held and replaced locks, file and
directory conflicts, failed writes, sync and final publication. Reopen
a successful temporary placement with the existing host and route readers.
Keep the earlier preparation, preview, broker, connected and repository
checks. The proof may use disposable credentials and unprivileged files.
An installed run, privileged access, operator enrollment or approval,
endpoint retirement, KNX access and any device effect remain separate.

## Completion record

Pending.
