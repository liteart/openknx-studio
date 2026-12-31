# Task-227: Make the terminal handoff visible during device review

| Field | Value |
|---|---|
| Task ID | Task-227 |
| Status | In progress |
| Stage / required gate | PoC / none |
| Component | knx-editor / operator review page |
| Requirement references | [R-022, R-023, R-030](../docs/REQUIREMENTS.md) |

[Task-194](Task-194.md) and [Task-216](Task-216.md) are Done.
[Task-027](Task-027.md) stopped before dispatch after the owner missed
the terminal prompt. Follow the [browser contract](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-replacement-browser).

- Explain the terminal step near the physical confirmation before the
  passkey. Show the next action prominently after a matching receipt.
  Cover hidden input, the upper time limit, no second browser submit,
  and stopping when the prompt is absent. Never request a value online.
- Preserve simulation separation, exact proposal verification, deadlines,
  one-shot semantics and uncertainty. Test altered instructions, rejected
  passkeys, delayed and mismatched receipts with simulated DOM and WebAuthn.
- Qualify a private unprivileged candidate offline. No installation,
  protected operation or new physical attempt is part of this change.
