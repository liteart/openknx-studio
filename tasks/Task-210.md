# Task-210: Preserve an expired failed diagnostic and its unused replacement files

| Field | Value |
|---|---|
| Task ID | Task-210 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS filesystem and Unix socket proof |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md) are Done.
The failed attempt in [Task-027](Task-027.md) left a closed socket,
four files and an execution directory under the protected names.
The [private comparison](../docs/POC-C-DOWNLOAD-PLAN.md#check-an-expired-failed-connection-attempt-offline)
cannot inspect or move them. Provide one explicit offline command
to preserve this specific failure if the protected facts agree.
Follow [AGENTS.md](../AGENTS.md),
[the placement rules](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [the success-only comparison](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).
Neither admission nor Task-028 changes.

## Acceptance criteria

- [ ] AC-001. Require independently checked private review and
  failure digests, the fixed closed-process inventory, the selected
  account and matching expired review. Verify the installed command,
  both service identities, enrolled account, previous property inputs,
  restored history and existing exclusive lock. Refuse any mismatch,
  non-empty execution, unknown store entry, active process, live or
  ambiguous socket or change during comparison. Send no request bytes.
- [ ] AC-002. Under that lock, preserve the exact empty execution
  directory, four deployment inputs and the closed socket without
  replacing or deleting anything. Use the staging name already refused
  by placement during the transition. Preserve file identities, bytes,
  permissions and socket ACL. Recheck names and descriptors, sync both
  directories and publish a fixed, unused archive with no replacement
  only after the entire set is accounted for.
- [ ] AC-003. Keep refusals before mutation distinct from partial or
  uncertain outcomes. Never automatically retry, remove evidence,
  issue approval, reopen a service or write a device. A confirmed
  archive retains the failure and permits only a separately authorized
  fresh placement. Neither expiry nor the archive proves historical
  inactivity. Existing property files and the successful diagnostic
  path must remain intact.

## Required tests and limits

Use temporary operator and store directories, local test sockets,
native ACLs and explicitly synthetic process and installed image
observations. Exercise the real command's refusals, a live listener,
wrong evidence, wrong account, held or replaced lock, conflicting
names, non-empty execution, changed files, unsafe aliases and failure
injection across each durable transition. Confirm that the old paths
refuse partial state and require a new review after completion.
Run the relevant offline and project regressions and record commands,
source, outcomes, hashes and independent review.

This proof grants no authority to install or run a privileged command.
Keep the existing installation unchanged. Packaging and real use
require separate review and owner authorization. An inconclusive
result stops the attempt. Preserve all records for human review.
