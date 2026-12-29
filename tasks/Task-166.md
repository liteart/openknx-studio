# Task-166: Bind a passkey ceremony to a reviewed application replacement

| Field | Value |
|---|---|
| Task ID | Task-166 |
| Status | Ready |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / operator verification |
| Priority | P0 |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline, synthetic authenticator |

## Description and dependencies

The fixed [Task-153](Task-153.md) operation accepts only its specific
property plan. [Task-027](Task-027.md) requires a distinct operator review
of the application replacement. Extend the verifier for an offline proof
using only the immutable [replacement proposal](../docs/POC-C-DOWNLOAD-PLAN.md#review-of-a-temporary-replacement).
Task-153, [Task-152](Task-152.md), [Task-026](Task-026.md) and
[Task-165](Task-165.md) are Done. Proposal source is `d311e35`.

## Requirements and acceptance

- [ ] AC-001. Bind the exact operator-visible record and proposal expiry
  to a fresh WebAuthn ceremony through the existing verifier. Keep the
  operation types distinct. Accept no generic digest from an IPC caller.
- [ ] AC-002. Consume submissions on success and failure. Reject cross-use
  with property assertions, replay, mutation, expiry and missing user
  verification. Verify using the existing WebAuthn library.
- [ ] AC-003. Test the actual proposal type and synthetic authenticator
  together. Keep the fixed property allowlist, protected service and
  execution ledger unchanged. Return only an observation without grants.

## Tests, boundaries and evidence

Test a valid proposal and each denial above. Regress the existing passkey
verifier and check formatting, Clippy, private fixture handling and diff.
Follow [AGENTS.md](../AGENTS.md). Record exact revisions, commands, results
and limitations. No installed service, real enrollment, device operation,
network, private credential or reusable grant. Protected provisioning,
durable consumption, dispatcher integration and physical qualification
remain separate requirements of Task-027. No phase decision is made.

## Completion record

Pending implementation and review.
