# Task-183: Bind the operator review to a physical replacement

| Field | Value |
|---|---|
| Task ID | Task-183 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / poc/product-download and temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline private compiler and software-authenticator tests |

## Purpose and dependencies

[Task-026](Task-026.md), [Task-165](Task-165.md), [Task-166](Task-166.md), [Task-168](Task-168.md), [Task-169](Task-169.md), [Task-170](Task-170.md), [Task-176](Task-176.md), [Task-181](Task-181.md) are Done.
The current replacement page embeds a preview marked offline only.
The connected rehearsal requires a simulator response. Neither can
describe a real operation. Keep historical preview and proposal digests
reproducible. Make the purpose and consequence of an operator action
explicit in a separate digest before adding a physical dispatcher.

Read [the compiler and protected selection contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and [Task-027](Task-027.md). This is a
PoC review change. No gate, real key, installation, device contact,
new protocol implementation or permission to write is included.

## Acceptance criteria

- [ ] AC-001. Use one typed step list and renderer for both purposes.
  Cover the exact offline plan digest, intended writes and expected
  outcomes, a single externally supplied authorization with a strict
  level-zero policy, restart, uncertainty and manual recovery in an
  explicit device proposal. Recheck the same purpose against all
  original inputs and a complete fresh Before. Deny a device proposal
  for loopback, unsupported routes and changed or matching input.
- [ ] AC-002. Require explicit protected material for the device
  purpose. Preparation and the service reproduce the same proposal.
  A rehearsal pin cannot authorize the device purpose. Keep the
  existing loopback checks and prevent using a device journal there.
- [ ] AC-003. Show the distinct purpose, consequence and full
  proposal on the one-use page. Require a matching response.
  Reject purpose substitution, ambiguous display and altered
  evidence before accepting a credential. Preserve historical
  rehearsal and property checks. No UI or receipt claims a result.

## Verification and evidence

Test both proposals with the registered archive, changed purpose and
input, and all step payloads. Test preparation, the Rust verifier
and the page with a synthetic authenticator and negative cases.
Run locked offline Clippy, formatting, private compiler regressions,
broker and connected loopback regressions, scope and whitespace checks.
Record source, command, fixture hashes, limitations and independent
review. Keep private material outside source control. Installed
cross-account and hardware tests remain with Task-027.

## Completion record

Pending.
