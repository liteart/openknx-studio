# Task-235: Qualify the uncertain restart preservation package

| Field | Value |
|---|---|
| Task ID | Task-235 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 232 and 234 are Done. Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-uncertain-restart-review)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Build the exact Task-234 helper and preflight from committed sources.
  Verify the exclusive build, correct installed name, unoccupied destination
  and rejection of earlier or combined commands.
- Check one additive local package with independent inspection and
  mutation cases. No installation, service, preservation or device access.
