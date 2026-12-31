# Task-227: Make the terminal handoff visible during device review

| Field | Value |
|---|---|
| Task ID | Task-227 |
| Status | Done |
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

## Offline acceptance · 2026-12-31

PASS on macOS 27.2.1 arm64, Node v25.6.1. Source
`ae43a5297c0cf81f2a9b0824720c07c0fc8158bc`. Six new assertions failed
against the previous page. All 81 simulated cases passed after the
change, including a deferred receipt beyond expiry added after review.
The connected suite used the same page with simulated peers. Its six
groups passed, as did the terminal tests. Logs are private in
`handoff-227` under the Task-027 evidence root.

```sh
node --test experiments/task166-download-review/review_test.mjs
python3 -B experiments/task166-download-review/verify_connected.py
python3 -IB scripts/check_project_scope.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
```

The private Task-197 adapter changed only the source and tree pins
from the control build. Adapter SHA-256
`e1f96b55a1838abb6a4a9a2d9133d9ba5957ac9fae5d2569b52a9c602f40b483`.
Its `--stage-foreground handoff227` and `--check-foreground handoff227`
with inventory SHA-256
`19bab3a23aa20575203c175388a09b0c355456d606846409b476edba47b0400f`
passed. All four images passed `codesign --verify --strict`.
The client `task194-collect-review` SHA-256
`a2674848248f8f959602b80a00e26df74f48e282ba87aafc00d65203616814ab`
contains both complete page files byte for byte. All four image
hashes differ from control220. Keep the inventories separate.
Pairing with an installed host, installation, Safari focus, a real
passkey, Windows and hardware were NOT RUN for this task.
