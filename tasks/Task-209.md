# Task-209: Check the expired private review and the two failed diagnostic records offline

| Field | Value |
|---|---|
| Task ID | Task-209 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS operator files |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md) are Done.
The installed server and the incorrectly selected operator command in
[Task-027](Task-027.md) both exited 1. The successful-pair requirement
in [Task-199](Task-199.md) must remain intact. The old review cannot
be submitted again. Check only the recorded failure against the prior
[review files](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [two command roles](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read).
Follow [AGENTS.md](../AGENTS.md). This investigation supplies no gate
decision for [Task-028](Task-028.md).

## Acceptance criteria

- [ ] AC-001. In an unprivileged, read-only Rust command require a
  separately retained six-file digest, the full private review, exact
  publication and host check records, and both observed failure
  records. Check the historical preview at the recorded publication
  time. Require the real clock to show expiry at both checks. Expose
  no clock input, device operation, approval or reusable review.
- [ ] AC-002. Bind the operator, directory and file identities, times
  and exact bytes to a reproducible digest. Use only fixed names and
  bounded descriptor-relative reads. Recheck all inputs. Refuse
  ambiguous, one-sided, altered, unsafe or out-of-order evidence.
- [ ] AC-003. Report only failed diagnostic evidence and private
  comparison digests. Keep protected state unknown and authorization
  false. Do not inspect the protected store or socket, change installed
  commands, create files, contact services, or alter the success path.
  A match cannot establish who ran a command or who contacted the server.

## Required tests and limits

Reproduce the missing comparison, exercise an exact synthetic case,
expiry and clock reversal, incorrect roles and statuses, malformed
files, aliases, permissions and replacement races. Run actual CLI
refusals, compare the retained private records and independently
reconstruct the digest. Check the placement and success-only archive
regressions, pinned offline build and workspace. Record source,
commands, hashes and limitations here and document the procedure.

Protected reconciliation, packaging, installation, new diagnostics
and hardware each require separate work and applicable authorization.
Any mismatch leaves the incident unresolved and every original intact.
