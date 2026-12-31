# Task-226: Inspect the versioned host before exchange

| Field | Value |
|---|---|
| Task ID | Task-226 |
| Status | Done |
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

## Offline acceptance · 2026-12-31

Source `ca3b692a52647b735af8bd5fd061b6e3811dabe9`, tree
`db4dd402c6e3a7040b4d7a6a668a20a11ebb514c`, macOS arm64.
Use the Task-224 toolchain and offline dependency graph. Before adding
the path, the new production target test failed on the exact next220
leaf with eight passing tests. After the correction nine updater tests,
15 preflight tests, eight CLI refusals and 20 profile tests passed.
The earlier updater was included in the preservation fixture. Static
agent review found no blockers. Process observation in exchange tests
remains simulated. Path selection uses the same check as production.

The first standalone broker run failed 28 tests in the sandbox with
local socket restrictions. The same offline command passed all 139
tests with local sockets available. The workspace passed 58 tests plus
the separately selected archived case. All 34 script tests passed.

```sh
D=experiments/task166-download-review
R=private/evidence/task166-download-approval-20261229/update-226
rustfmt --edition 2024 --check "$D/update_host.rs" experiments/task153-broker/src/{install_preflight,service_upgrade}.rs
python3 -B "$D/verify.py" --update-only
python3 -B "$D/verify.py" --build-update
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$R/test_inspection_contents.py"
python3 -IB "$R/test_inspection_package.py"
RJ=e9218d2d9cbf366bceebb60d889f0bd42315d0b420c4c28d61071b0bf189c168
RK=d18de99c6f548ff3a8e1b27aa16148bff600eb2bc5e7e355e942fefc667e15d6
python3 -IB "$R/inspection_package.py" --check-inspection review "$RJ"
python3 -IB "$R/independent.py" "$RJ" "$RK"
python3 -IB "$R/mutations.py" "$RJ"
```

The private Task-223 single-component adaptation ran
`main(["--stage-inspection", "review"])` once. Keep this stage reserved.
Git warned about temporary directory fallback. Exact export, build and
reopen passed. During adaptation two test expectations still referenced
the wrong build mode and graph label. After aligning those fixtures with
the existing update profile and the activation field, four contents and
five package tests passed. RJ identifies the inventory and RK the
unsigned installer under `task226-inspection-review`. Altered copies of
the package, inventory and log were refused. The original reopened.
Independent expansion confirmed the unused single destination,
root ownership, modes, arm64, system libraries, ad hoc runtime
signatures and fixed preinstall. The sole updater SHA-256 is
`de1028db66e36b9d64ab87cf9f4d007cee64a52bd4d78131a6de949f246cede9`
and CDHash is `9fc50c12bfa8746ffc21c5ae748cec175f509764`.

Installation, actual process absence, activation and hardware remain
separate Task-027 operations. No Windows or physical test ran here.
