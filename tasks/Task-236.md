# Task-236: Qualify the reversible restart diagnostic host update

| Field | Value |
|---|---|
| Task ID | Task-236 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Tasks 226 and 233 are Done. Follow the
[download contract](../docs/POC-C-DOWNLOAD-PLAN.md) and
[operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
The Task-027 offline candidate was checked at 69a94a0.

- Bind the existing exchange to the exact installed Control host and
  new restart diagnostic host. Require all seven prior review archives
  and confirmed administrative quiescence. Preserve all older images.
- Test both directions, absent archives, wrong names, occupied or
  stale destinations, lock, process and partial exchange refusals.
- Qualify an additive two-file package with new destinations, preflight,
  independent inspection and mutation tests. No installation, privileged
  exchange or device operation. Live use requires completed preservation.

## Offline acceptance · 2026-12-31

On macOS 27.2.1 arm64, Rust 1.99.1, the production process inspection
test first rejected the exact next image. After adding only that path
to the allowlist the regression passed. The installed Control SHA-256
and the new host SHA-256 and CDHash matched their foreground inventories.
Independent static review found no blocking issue. The combined preflight
retains the Task-235 destination and adds the two update paths.

Use the Task-234 environment and private `restart-update-236` adapter
directory under the Task-166 evidence root. The exported tree was
`ee623da7c76d40c777ecd75668b15e77cc5d725b`. The staging command
requires an unused destination.

```sh
D=experiments/task166-download-review
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --lib service_upgrade::restart_diagnostic_image_path_is_an_exact_additive_selection
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --update-only
python3 -B "$D/verify.py" --build-update
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$R236/test_update_contents.py"
python3 -IB "$R236/test_update_package.py"
python3 -IB "$R236/update_package.py" --stage-update review
J236=7575f27fd7fa327b6cff6cd0ef827f59c2bdbe33e5a21fdcd7e3bde095a92633
K236=3fd89b91b363175032501cb8585b7eed01b6a1894bbcd6ab79b389e7edaa5fcc
python3 -IB "$R236/update_package.py" --check-update review "$J236"
python3 -IB "$R236/independent.py" "$J236" "$K236"
python3 -IB "$R236/mutations.py" "$J236"
python3 -IB "$R236/test_update_package.py" --with-candidate review "$J236"
```

PASS for 13 exchange tests, 19 preflight tests, eight CLI refusals,
58 workspace tests, the archived control, 34 script tests, four
contents and five package tests. The independent expansion matched
both payloads, preflight, system dependencies, ad-hoc signatures,
permissions and destination checks. Three altered files and 15 modified
package cases were refused. The original reopened. Git issued temporary
directory fallback warnings. The local installer is unsigned. Installation,
activation, Windows and device operations were NOT RUN during qualification.

Source `5f53b5b849a894fe798e8f054f7431f7ea19bc5a`. Offline update qualification PASS.
