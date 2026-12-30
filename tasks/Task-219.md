# Task-219: Package the stopped review preservation helper

| Field | Value |
|---|---|
| Task ID | Task-219 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Owner | Primary coordinator |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

## Scope and acceptance

[Task-215](Task-215.md) and [Task-218](Task-218.md) are Done.
Follow the [offline preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-stopped-physical-review)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- [x] Build only the stopped helper and its preflight from an exact
  committed local export. Check the offline graph, pinned sources and
  strict exclusion of other selections. Refuse any existing destination.
- [x] Prepare a single private macOS arm64 additive package. Inspect
  raw and expanded bytes, scripts, ownership and code identities.
  Reopen it by inventory pin and reject altered copies.
- [x] Run the preflight, profile, package and repository checks, review
  and record evidence. No actual installation, privilege, preservation,
  service, passkey or device action belongs to this task.

## Technical acceptance · 2026-12-30

PASS for unprivileged local preparation on macOS 27.2.1 arm64 using
Python 3.14.6 and Rust 1.99.1. Source
`73f8a88e795e113c0f47e9dc57969254d41b7cb5`, tree
`b82691946fad946a59e7a786a2513cf3cf97ba7d`, Task-215 offline
dependencies, lock and toolchain. Only `dpt` was enabled on knust
`287bd5c94644688ac2eb93bf09f10a37bc509e0c`. The graph digest was
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.

Independent review requested direct coverage of the new profile.
The new test exposed a missing synthetic dependency. After correcting
the fixture, all 18 profile cases passed, including substitutions of
origins, targets, features and graph. All 11 preflight tests, 58
workspace tests, the archived case, 34 script tests, four contents
and five package tests passed. Use the Task-218 environment.

```sh
D=experiments/task166-download-review
Z=private/evidence/task166-download-approval-20261229/stopped-219
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-stopped
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/install_preflight.rs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$Z/test_stopped_contents.py"
python3 -IB "$Z/test_stopped_package.py"
```

The private Task-215 adaptation used `main(["--stage-stopped", "review"])`
once against the exported source. Reserve a new name for any rebuild.
The unsigned package contains only the new helper under
`/Library/PrivilegedHelperTools`. Its fixed preinstall calls the bundled
preflight with `--replacement-stopped`. The destination was absent.
The raw and expanded checks matched. Independent inspection confirmed
root/wheel 0755, parent 01755, arm64, ad hoc runtime signatures, both
code identities and system library locations. Git and otool warned
about temporary directory discovery. The independent check initially
included that stderr warning as a library name and was corrected to
parse stdout. Unchanged package bytes passed. All 14 altered copies
were rejected. Reopening returned identical results.

```sh
h=c9dfd62dcc3e3f1d8264547615cd722234e24461fa9ed30a034a76543a0258f0
pkg=24f9156ef8ef23e948fb2fa9251f4ee3fe68672a2aee1b9163c6c2c29616a046
python3 -IB "$Z/stopped_package.py" --check-stopped review "$h"
python3 -IB "$Z/independent.py" "$h" "$pkg"
python3 -IB "$Z/test_stopped_package.py" --with-candidate review "$h"
python3 -IB "$Z/stopped_package.py" --check-stopped review "$h"
```

The previous Task-215 and Task-217 packages, logs and inventories
still match their byte pins. Strict reopening of Task-215 failed the
attribute allowlist after prior use. Both old packages carry the macOS
last-used attribute. No attribute was removed and no older package
was reused. Keep the current candidate private in
`private/evidence/task219-stopped-review`. Installation, privileged
preservation, new approval and hardware are NOT RUN by this task.

| Private evidence | SHA-256 |
|---|---|
| Adaptation | `c6c7a0aa821e941d862748511abf40f630131ad6f02a265ce6e97abe15cbeb33` |
| Stager | `5a44ee7a28229cd4e8dde9f00abb52a554134f2cdbc53886e407efc1b6ae9b32` |
| Independent checker | `dbf60d349272a273607e992efa26a85293c387bbf2bb0eeb2705bdbed5ce8806` |
| Build log | `77d5b3a534b9e0aee88cfacd7acab38c448854179c82435e54211767a2257a32` |
| Workspace | `6b0b60457c808f22c7cd35f7e7e7b8188ed4399c8b4ece692606c587adcb1577` |
| Extended profile tests | `9e70db4ae61abbbdfa51ebaa74797803f15ced40e7c6f0ebd8f4118ce809d296` |
