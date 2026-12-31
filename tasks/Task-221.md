# Task-221: Preserve one interrupted allocation after independent recovery

| Field | Value |
|---|---|
| Task ID | Task-221 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-218](Task-218.md) and [Task-219](Task-219.md) are Done. The
[interruption and separate ETS recovery](Task-027.md#independent-recovery-check--2026-12-31)
require a different evidence class. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Pin the expired review, diagnostic pair, metadata, protected assertion
  and exact 36-line quarantined journal. Require unchanged credential
  state, predecessor and proposal binding, the mismatch at index 15,
  closure and no subsequent attempt. Keep Task-218 strict.
- Preserve the eight entries exclusively at a new fixed destination under
  lock, retaining all three prior archives. Exercise omissions, collisions,
  substitution and interruption. Refuse retries and ambiguous state.
- Test the offline command and hostile inputs with synthetic fixtures.
  No installation, privileged execution, connection to a device,
  reauthorization or declaration of deployment success.
