# Task-239: Preserve the restart target acknowledgement timeout

| Field | Value |
|---|---|
| Task ID | Task-239 |
| Status | Blocked |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 234, 236 and 237 are Done. Follow the
[download contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-restart-target-acknowledgement-timeout)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Bind a separate preservation command to the five verified digests of
  the expired Task-027 timeout, including all eight prior archive identities.
- Require the 106-record grouped restart failure with the exact target ACK
  timeout, quarantine, closed writer, unused second session and unchanged
  public credential. Reject the older generic result and every other reason.
- Require the established lock, closed sockets and durable no-replace
  moves to replacement-restart-timeout. Test rejection of substitution,
  collisions and partial moves and regression test the older profiles.
- Verify offline with the Task-237 suite. Packaging, installation, actual
  preservation and a new hardware attempt are separate actions.

## Offline rehearsal · 2027-01-01

On macOS arm64 with the Task-237 environment, the draft based on
`75fba3a` failed six of 70 synthetic archive cases. The initial set
requires 21 names. The previous limit allowed 20. Bounding directory
reads by the fixed expected list plus both dot entries and EOF retained
exact-set checking. Static review of the amended bound passed. All 70
cases passed on rerun, including the previously failing preservation
and interruption checks. The command rejected 32 invalid variants.
Private Task-166 evidence is under `restart-timeout-239` in `trial.log`
and `limit.log`. Build profile tests passed (30). Commands included

```sh
D=experiments/task166-download-review
python3 -B "$D/verify.py" --restart-timeout-archive-only
python3 -IB "$D/test_foreground_build.py"
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
git diff --check
```

The draft is isolated on `task/Task-239-restart-timeout`. The public
credential comparison and spent receipt digest need operator approval.
No qualified binary exists. Repeat the pin checks and qualification
with the verified digest before integration. Installed preservation
and hardware NOT RUN.
