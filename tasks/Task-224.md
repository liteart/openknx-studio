# Task-224: Qualify the reversible Device Control host update

| Field | Value |
|---|---|
| Task ID | Task-224 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-217](Task-217.md), [Task-220](Task-220.md), [Task-221](Task-221.md),
[Task-222](Task-222.md) and [Task-223](Task-223.md) are Done.
Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md) and
[operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Pin the Task-216 and corrected Task-220 foreground images in opposite
  orders for activation and explicit restoration. Preserve the earlier
  rollback image and updater. Require all four prior review archives
  and the same lock, quiescence, exclusive exchange and durability checks.
- Build from the exact committed source. Test both directions, missing
  archives, interference and stale state. Reject any mixed installation.
- Verify the two unused package destinations, preflight, original signed
  host bytes, updater, ownership and scripts with independent expansion
  and alteration tests. Installation, privileged activation, placement
  and all hardware operations remain separate.
