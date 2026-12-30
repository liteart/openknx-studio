# Task-215: Package the separate preservation helper for the expired successful review

| Field | Value |
|---|---|
| Task ID | Task-215 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged macOS build and package inspection |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-197](Task-197.md),
[Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md),
[Task-209](Task-209.md), [Task-210](Task-210.md), [Task-211](Task-211.md),
[Task-213](Task-213.md) and [Task-214](Task-214.md) are Done.
The [checked review](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection)
needs its own additive helper. The existing installed commands and
both previous package candidates must remain unchanged. Follow
[AGENTS.md](../AGENTS.md), the [package procedure](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-package-for-a-failed-diagnostic)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [ ] AC-001. Add one exact preflight selection for
  `/Library/PrivilegedHelperTools/org.openknxstudio.replacement-checked`.
  Verify the protected parents and refuse any existing destination.
  Select only the offline Task-214 helper and a read-only preflight.
  Require the reviewed source revision, tree, compiler, Cargo lock,
  dependencies and features. Preserve the other build selections.
- [ ] AC-002. Build a new private arm64 macOS candidate with one
  additive component and its fixed preinstall and preflight. Require
  unique output, an exact inventory and an independent package
  digest. Exclude the product, incident files, credentials, other
  helpers, services, network and postinstall actions.
- [ ] AC-003. Reopen against an independently retained inventory pin.
  Check install policy, raw and expanded contents, code identities,
  linked libraries, ownership and permissions. Independently inspect
  the real package, reopen the earlier candidates, test altered
  copies, and record commands, commits, limitations and hashes.

## Tests and limits

Exercise malformed, mixed and extended arguments, output reuse,
wrong profile and graph, path and inventory changes, file aliases
and substitutions. Run the relevant broker, packaging, proof and
repository checks. Require independent review before handoff.

Only prepare, inspect and test a candidate as the ordinary account.
No installation, real store access, administrative operation, service,
credential, endpoint or device action. Human approval and installation
are separate from authorization to archive anything. Task-027 and
its phase gate still require their own evidence.

## Completion record

Pending verification.
