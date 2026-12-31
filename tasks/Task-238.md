# Task-238: Qualify the refused restart review package

| Field | Value |
|---|---|
| Task ID | Task-238 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 235 and 237 are Done. Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-refused-restart-host-review)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the committed Task-237 command and its preflight. Refuse
  mixed selections, changed sources, feature changes and name collisions.
- Qualify one local package, inspect the exact contents independently
  and reject modified copies. Keep installation, archival and any device
  operation outside this offline task.

## Offline evidence · 2026-12-31

PASS at `8fdb54424fc8adbb333464cdfa942f36a68b0729`, tree
`7ecb15837b8c38d44b323671738e19c694ca3648` on macOS arm64 using
the Task-237 toolchain. The new profile test failed before selection
was implemented. All 28 build tests and 20 preflight tests then passed.
Independent static review found no blocker. The private adapter and
logs are under `refused-restart-238` in Task-166 evidence.

```sh
D=experiments/task166-download-review
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
rustfmt --edition 2024 --check experiments/task153-broker/src/install_preflight.rs
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-refused-restart
python3 -IB "$R238/test_refused_restart_contents.py"
python3 -IB "$R238/test_refused_restart_package.py"
python3 -IB "$R238/refused_restart_package.py" --stage-refused_restart review
J238=a086c353b4ba5e61c96f26d298782cdea8e596a0f394524335d13db7035ad677
K238=af8ef9f6d799025e9cb797f766e299ef15858c233392ba59990a0b8671400ebe
python3 -IB "$R238/refused_restart_package.py" --check-refused_restart review "$J238"
python3 -IB "$R238/independent.py" "$J238" "$K238"
python3 -IB "$R238/mutations.py" "$J238"
```

Four contents and five package cases passed. The reopened inventory
matched. Independent expansion verified one payload, its preflight,
unused destination, ownership, modes, system libraries and both ad-hoc
signatures. All three altered copies were rejected. The installer itself
is unsigned. Installation, archival and hardware were NOT RUN during
qualification.
