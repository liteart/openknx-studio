# Task-240: Qualify the restart timeout review package

| Field | Value |
|---|---|
| Task ID | Task-240 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 238 and 239 are Done. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-restart-target-acknowledgement-timeout)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Qualify only the Task-239 helper and the preflight for its single new
  destination. Reject mixed selections, collisions and altered inputs.
- Verify the local package independently, reopen it and reject changed
  copies. Keep installation and archive movement separately authorized.

## Offline qualification · 2027-01-01

PASS at editor `9a802332edaf93967c6a214cae8a841d1b6069f9`, tree
`971c11b0b3252c6401943954325ba0e379ff6ae1`, macOS arm64 with the
Task-239 environment. The new selection test first failed with
`arguments_rejected`. After adding the single destination, all 21
preflight tests and 30 build profile tests passed. Static review found
no blocking issue. Private adapters and logs are in Task-166 evidence
under `restart-timeout-240`.

```sh
D=experiments/task166-download-review
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
rustfmt --edition 2024 --check experiments/task153-broker/src/install_preflight.rs
python3 -IB "$D/test_foreground_build.py"
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$R240/adapt.py" "$(git rev-parse HEAD)" "$(git rev-parse HEAD^{tree})"
python3 -IB "$R240/test_restart_timeout_contents.py"
python3 -IB "$R240/test_restart_timeout_package.py"
python3 -IB "$R240/restart_timeout_package.py" --stage-restart_timeout review
J240=06d592b362213b1ecc44ff52b47aab24f73c300958a08aaf6bfa0b29f67e351f
K240=528781a4fd416d56a67e1778feecee6e81b6f50c54051133185ddabb59f0b58e
python3 -IB "$R240/restart_timeout_package.py" --check-restart_timeout review "$J240"
python3 -IB "$R240/independent.py" "$J240" "$K240"
python3 -IB "$R240/mutations.py" "$J240"
```

The four contents tests and five package tests passed. The reopened
inventory matched byte for byte. Independent expansion confirmed one
payload, the fixed preinstall script and preflight, arm64 ad-hoc
signatures, hashes, system libraries, modes, ownership and absent
destination. All three altered copies were rejected. The installer is
unsigned. Installation, archival and hardware were NOT RUN during
qualification.
