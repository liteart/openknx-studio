# Task-235: Qualify the uncertain restart preservation package

| Field | Value |
|---|---|
| Task ID | Task-235 |
| Status | Done |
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

## Offline acceptance · 2026-12-31

The first actual build rejected the missing staged target. After the
nested staging guard was corrected, the real build passed. Independent
static review confirmed the correction. On macOS 27.2.1 arm64 with
the Task-234 toolchain, 26 profile, 18 preflight, four contents and
five package tests passed. The isolated source export had tree
`8dbb1e5fd69512cb305f2c913983dbc8f05e2bd1`. The private adapter and
logs are under `restart-235` in the Task-166 evidence directory.

```sh
D=experiments/task166-download-review
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-restart-uncertain
python3 -IB "$R235/test_restart_uncertain_contents.py"
python3 -IB "$R235/test_restart_uncertain_package.py"
python3 -IB "$R235/restart_uncertain_package.py" --stage-restart_uncertain review
J235=edc18e09fc9a7d07e90fd9b1e9d77d714241306c52bb25260dadceeb0a744ac5
K235=b168502373144c8e6a7d0c3739b5c8eeeb9d347daf2c9b043424288ae8029fec
python3 -IB "$R235/restart_uncertain_package.py" --check-restart_uncertain review "$J235"
python3 -IB "$R235/independent.py" "$J235" "$K235"
python3 -IB "$R235/mutations.py" "$J235"
```

The independent expansion confirmed one payload, the fixed preflight,
both ad-hoc signatures and the unused destination. All three changed
copies were refused. The local installer is unsigned. Installation,
preservation and hardware were NOT RUN during qualification.

Source `adf4a90c15fdc4a19f14355a970ba8598dcb80f3`. Offline package qualification PASS.
