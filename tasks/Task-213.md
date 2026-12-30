# Task-213: Check one expired review after successful diagnostic preservation

| Field | Value |
|---|---|
| Task ID | Task-213 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS operator comparison |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md),
[Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md),
[Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md),
[Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md)
and [Task-210](Task-210.md) are Done. The
[second review in Task-027](Task-027.md#recovery-and-corrected-connection--2026-12-30)
expired after Task-199 preserved the closed socket. Its protected
files still occupy the placement names. The earlier failed-attempt
comparison expects two failures and the original socket name.

Compare the original six operator files, both successful records and
the fixed protected metadata against the independent observations
for this single incident. Preserve the distinction between the
pre-rename change time used in the pair digest and the current
post-rename time. Follow [AGENTS.md](../AGENTS.md) and the
[Task-199 procedure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).

## Acceptance criteria

- [ ] AC-001. Add a separate ordinary-account command for this
  comparison. Require the exact reviewed file digest, canonical
  original socket change time and an independently recorded digest
  fixed in the non-test build. Recreate the Task-199 pair and the
  original inspection, before and archive receipt hashes. Recheck
  the reviewed sources and all fixed observations. Require actual
  expiry and a nondecreasing clock. A historical time can only
  reproduce past contents.
- [ ] AC-002. Cover altered files, records, identity, metadata and
  timing, missing results, conflicting endpoint and staging names,
  changed protected observations and unsupported arguments. Inspect
  only named metadata through the searchable protected directory.
  Refuse root invocation. Never open the protected directory or any
  protected file, connect, modify, start a service or authorize a
  device session. Retain the existing diagnostic and failed archive.
- [ ] AC-003. Compare the observed result twice with an independent
  private reconstruction and the reviewed earlier records. Document
  limitations, exact revisions, command, input and result digests and
  run the focused, full offline and standard repository checks.

## Required tests and exclusions

Use unprivileged temporary stores, staged operator input and local
Unix socket fixtures. Reject mutated identities, receipt substitutions
and all other generations. Compare real retained metadata only with
the ordinary read-only command after source review. Keep deployment
builds unchanged. No protected contents, permission changes on the
installation, live probes, product redistribution, credentials,
installation or hardware. This check cannot establish execution
directory emptiness, continuous inactivity, an authentic human
decision or eligibility for a move. A protected transition requires
a separately reviewed command and specific owner authorization.

## Completion record

At editor `f13520eccf0cc1c139b03408b0bc8109113643d3`,
`python3 -B "$PROOF/verify.py" --expired-pair-only` refused the
unrecognized option. The private log SHA-256 was
`782ab639332cc94fddf0c93d012b091e033172731f00621e4bff6bc2f13892fe`.
Two independent readings of the existing operator files, historical
receipts and fixed metadata produced the same value
`79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534`.
No protected contents were opened. This is a comparison input only.
