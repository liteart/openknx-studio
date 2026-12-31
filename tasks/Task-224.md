# Task-224: Qualify the reversible Device Control host update

| Field | Value |
|---|---|
| Task ID | Task-224 |
| Status | Done |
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

## Offline acceptance · 2026-12-31

PASS at `23583e7a09814fcde84a9bd7ab6f8190b47e5006`, tree
`59f37f709737bcb4591bc2343689515f39fccdd4`, macOS 27.2.1 arm64,
Rust 1.99.1, Python 3.14.6. Use the Task-223 environment and offline
graph. [Corrected foreground rehearsal](Task-027.md#corrected-foreground-rehearsal--2026-12-31)
pins the candidate. The current installed image still matched the
review216 SHA-256 before the proof. Both additional names were unused.

All eight temporary exchange cases, 13 preflight tests, eight CLI
refusals and 20 profile tests passed. Independent source review passed.
Workspace checks passed with 58 tests, the separate archived case and
34 script tests. The private adaptation in `control-update-224` under
the Task-166 evidence root checks the Task-217 preparer digests.
It ran `main(["--stage-update", "review"])` once. Git warned about
falling back to a temporary directory. The exact export and build
passed. Never reuse that staging name.

```sh
D=experiments/task166-download-review
M=private/evidence/task166-download-approval-20261229/control-update-224
PF=experiments/task153-broker/src/install_preflight.rs
rustfmt --edition 2024 --check --config skip_children=true "$PF" "$D/update_host_tests.rs" "$D/update_host.rs"
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
python3 -B "$D/verify.py" --update-only
python3 -B "$D/verify.py" --build-update
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$M/test_update_contents.py"
python3 -IB "$M/test_update_package.py"
AJ=29177a89d55af49839d0697d5399112bb969b25efc663489091afbb28776d04d
AK=76ae0b1966d82fdec0bd5304950e70566b71b464be36a5f9186d9745c8e828fd
python3 -IB "$M/update_package.py" --check-update review "$AJ"
python3 -IB "$M/independent.py" "$AJ" "$AK"
python3 -IB "$M/test_update_package.py" --with-candidate review "$AJ"
```

AJ identifies the inventory and AK the unsigned private installer
in `task224-update-review`. Four contents and five package tests
passed. All 15 altered copies failed and the original reopened.
Independent expansion confirmed both payloads, root ownership,
modes, arm64, ad hoc runtime signatures, system libraries and the
fixed preflight. The packaged host matched the original signed
candidate byte for byte. Updater SHA-256
`a7072d761057d6ea0045896c7971f07c1c6fbf89f74212ff45ad23b5a4b3edc1`
and CDHash `7894f8aff1667f87e84772d00c50f2428c208ade`.
Installation, activation, hardware and Windows tests were NOT RUN.
