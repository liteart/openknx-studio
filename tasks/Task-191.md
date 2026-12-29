# Task-191: Preview the exact replacement and recovery text before the timed review

| Field | Value |
|---|---|
| Task ID | Task-191 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / offline replacement preparation |
| Requirement references | [R-010, R-022, R-023, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline private files, exact proposal comparison and refusal checks |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-168](Task-168.md), [Task-176](Task-176.md), [Task-183](Task-183.md), [Task-190](Task-190.md) are Done.
[Task-027](Task-027.md) involves a 54-step proposal and two private
operator records. The locked Before and execution allowance consume
much of the live review session. The operator needs to inspect the exact
proposal, affected functions and recovery instructions ahead of time,
without consuming a challenge or starting any service. Read
[the preparation contract](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files),
[the protected ceremony](../docs/POC-C-DOWNLOAD-PLAN.md#one-protected-device-ceremony),
[the dispatch limits](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment)
and [AGENTS.md](../AGENTS.md).

## Acceptance criteria

- [ ] AC-001. Add an explicit unprivileged offline preview for the
  device purpose only. Rebuild the same review as the preparer,
  including the original proposal digest, expected baseline, all steps,
  effects and manual recovery. Require the exact previously prepared
  selection and host bytes and recheck their source inputs.
- [ ] AC-002. Provide a private, bounded and readable local document
  with literal fields, no executable content, credentials, network
  references or approval controls. Mark the preview and expiry clearly.
  Never overwrite a file. Verify the rendered bytes before reporting a
  digest. Do not disclose household details in diagnostic output.
- [ ] AC-003. Refuse stale, unsafe, changed, mismatched, rehearsal
  or incomplete material. Keep the original preparation command and
  files unchanged. Previewing cannot submit a review, start the operator
  clock, authorize a device or renew a deadline.

## Required checks

Test the full reconstruction and exact byte comparison with the
operator view, including hostile text, host and material substitution,
expired times, file controls and repeated requests. Run the offline
preparation, browser and protected integration checks. Include a
private CLI trial with the registered product where available.
Record commands and hashes. Keep all private inputs and the document
outside Git. No installation or live operation is in scope.

## Completion record

Pending.
