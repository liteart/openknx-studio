# Task-219: Package the stopped review preservation helper

| Field | Value |
|---|---|
| Task ID | Task-219 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Owner | Primary coordinator |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

## Scope and acceptance

[Task-215](Task-215.md) and [Task-218](Task-218.md) are Done.
Follow the [offline preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-stopped-physical-review)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- [ ] Build only the stopped helper and its preflight from an exact
  committed local export. Check the offline graph, pinned sources and
  strict exclusion of other selections. Refuse any existing destination.
- [ ] Prepare a single private macOS arm64 additive package. Inspect
  raw and expanded bytes, scripts, ownership and code identities.
  Reopen it by inventory pin and reject altered copies.
- [ ] Run the preflight, profile, package and repository checks, review
  and record evidence. No actual installation, privilege, preservation,
  service, passkey or device action belongs to this task.
