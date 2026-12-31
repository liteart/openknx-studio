# Task-230: Qualify the refused Control review package

| Field | Value |
|---|---|
| Task ID | Task-230 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-229](Task-229.md) and [Task-223](Task-223.md).
Follow the [archive contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-refused-device-control-review)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select only the pinned refusal helper and read-only installer preflight
  in an exclusive offline build. Test graph and destination refusals.
- Build a private macOS package from the committed export. Validate the
  exact candidate, single new destination, inventory, scripts and contents.
  Exercise altered copies and independently inspect the expanded result.
- Installation and executing a protected operation are out of scope.

## Offline acceptance · 2026-12-31

PASS at `947dad35cf62e760c6edbee30102ae90b0eff5b2`, tree
`4013b33fcb9fb8d3baa069005ffa4f4993cf9734`. macOS 27.2.1 arm64,
Python 3.14.6 and Rust 1.99.1 in the Task-223 environment.
The private `refused-230` directory holds the pinned packaging adapter,
separate inspector and mutations. The selected graph matched
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.
Static review found no blocker. Git reported a temporary directory
fallback while exporting. Staging and independent inspection succeeded.

```sh
D=experiments/task166-download-review
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-refused-control
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/install_preflight.rs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$RC/test_refused_control_contents.py"
python3 -IB "$RC/test_refused_control_package.py"
J230=6c5e3a0a2437d9d612c8e81e3404dc8d3a35017b93ecde1ae505bb7dd1dd3636
K230=cb6a889d3cb14108d311f03225bcb62d8c5e6b3d8366742eb95a69df81921110
python3 -IB "$RC/refused_control_package.py" --check-refused_control review "$J230"
python3 -IB "$RC/independent.py" "$J230" "$K230"
python3 -IB "$RC/mutations.py" "$J230"
```

All 22 profile, 16 preflight, 34 script, four content and five package
tests passed, as did the workspace and separate archived control.
The adapter staged `--stage-refused_control review` once. Reopening
with inventory SHA-256 J230 reproduced the result byte for byte.
The package SHA-256 K230 covers the single helper and its installer
checks. Independent expansion confirmed the unused destination,
ownership, modes, fixed preinstall, arm64 signatures and system
libraries. Each altered copy of the package, log or inventory failed.

| Image | SHA-256 | CDHash |
|---|---|---|
| Helper | `43566c6abcaf1cd0133186a987f373b364d6edbbb991dbb91b44fb61eaa7b36f` | `38186914ce4f3ee3f0b32f26b97faca0708ffaaf` |
| Preflight | `8aa3984280e2995e79d2178fcfc7ec9e9cc93f7d99aed344075ce991bcba3ca4` | `a758c10437276bbf449fe0cde2242866933b9bfb` |

No installation, protected operation, Windows or hardware test ran.
