# Task-226: Inspect the versioned host before exchange

| Field | Value |
|---|---|
| Task ID | Task-226 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-224](Task-224.md) qualified the offline exchange with simulated
process observations. The installed updater refused activation before
exchange. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Exercise the exact production process inspection targets through the
  shared path check. Reject near matches. Keep the legacy selection and
  all process, locking, signature and store checks.
- Preserve installed images and earlier rollback files. Qualify one
  additive updater with a separate unused destination and preflight.
  Test activation and restoration on fixtures, plus package tampering,
  exact contents, signatures and independent expansion.
- Leave installation, privileged exchange and hardware to separate
  owner decisions. Record the original refusal under Task-027.
