# Task-217: Prepare a reversible local update for the longer review window

| Field | Value |
|---|---|
| Task ID | Task-217 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged macOS tests and package inspection |

## Scope and prerequisites

[Task-197](Task-197.md), [Task-200](Task-200.md), [Task-214](Task-214.md),
[Task-215](Task-215.md) and [Task-216](Task-216.md) are Done.
[Task-027](Task-027.md) recorded retirement of the successful diagnostic.
The operator requested preparation only. Follow the
[update contract](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-host-update)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
Installation, privileged exchange, restoration and subsequent commissioning
each remain outside this task.

## Acceptance criteria

- [ ] AC-001. Build an offline updater and preflight from pinned source.
  Allow exactly two unused destinations and no launch or overwrite.
- [ ] AC-002. Bind activation and explicit restoration to opposite orders
  of the previously reviewed pair. Require the installed updater identity,
  retired inventory, existing exclusive lock and inactive service images.
  Preserve both files on exchange and fail closed on uncertain outcomes.
- [ ] AC-003. Exercise actual filesystem exchange and restoration in
  temporary directories, including refusal and post-exchange failures.
- [ ] AC-004. Inspect the local installer, exact signed host bytes,
  preflight, scripts and file metadata. Reject modified copies, retain
  private hashes and leave the installed host alone.
