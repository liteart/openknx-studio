# Task-223: Package the interrupted allocation archive helper

| Field | Value |
|---|---|
| Task ID | Task-223 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

Depends on [Task-219](Task-219.md) and [Task-221](Task-221.md).
Follow the [interruption contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-interrupted-allocation-after-recovery)
and [operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Select the Task-221 binary and read-only preflight from an exact
  committed export with pinned tools and offline dependency graph.
  Verify profile isolation and reject an occupied destination.
- Prepare and independently inspect one additive macOS arm64 package,
  its preinstall script, payload ownership and executable identities.
  Reopen by inventory digest and test altered copies.
- Record checks, pins and limitations. Exclude installation, privileged
  execution, changes to the protected store and device contact.

## Offline acceptance · 2026-12-31

PASS at `8ffef54d9f3ccfd8201c5ce39a4b845249d1b576`, tree
`1ee2e05a5387ae3f0ab0f5f1625e212f18295d87`. macOS 27.2.1 arm64,
Python 3.14.6 and Rust 1.99.1. Use the Task-219 environment with the
same offline graph and dpt-only dependency. All 20 profile, 12 preflight,
58 workspace and 34 script tests passed, plus the selected archived case.
Independent source review passed. Git reported temporary directory
fallback warnings during the export. The build and both inspections
succeeded. Private preparation scripts under `interrupted-223` adapt
the Task-219 procedure to this revision and this new leaf only.

```sh
D=experiments/task166-download-review
U=private/evidence/task166-download-approval-20261229/interrupted-223
ruff check "$D"/{foreground_build,test_foreground_build,verify}.py
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --build-interrupted
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/install_preflight.rs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$U/test_interrupted_contents.py"
python3 -IB "$U/test_interrupted_package.py"
J=d2586b95a5fb2d56859123007dca953aa70ec50373ea4ca079f64994e63c479b
K=3f348cb2b8e8f14f7d0348cdadb02a36605873492adff00a65b1eca56ffd5552
python3 -IB "$U/interrupted_package.py" --check-interrupted review "$J"
python3 -IB "$U/independent.py" "$J" "$K"
python3 -IB "$U/mutations.py" "$J"
```

Four contents and five package tests passed. The private invocation
`main(["--stage-interrupted", "review"])` used the pinned export once.
Never reuse that staging name. J and K above identify the immutable
inventory and unsigned package under `task223-interrupted-review`.
Separate expansion verified the sole additive payload and fixed
preinstall, owner, modes, arm64 architecture, ad hoc signatures and
system libraries. Modified copies of the log, inventory and package
were refused. The installed destination was absent during inspection.

| Program | SHA-256 | CDHash |
|---|---|---|
| Interruption helper | `8a49dd5d289c6425b9c423d34b1a5ea1de9ff0e228df19bbc26fc988c17ac92c` | `fd1874fb459b290d185a4bb0a904298991de838c` |
| Preflight | `7bab40048580b2904186cfea7a491cd34afd73bf710e265591c8d456f2ca7fd7` | `5b5771ce09f2e9a63965829c4754d4841bfa0ca3` |

Installation and preservation require separate Task-027 decisions.
No privileged execution, Windows or hardware test was part of this proof.
