# Task-225: Qualify placement and diagnostic preservation for the corrected plan

| Field | Value |
|---|---|
| Task ID | Task-225 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md),
[Task-220](Task-220.md) and [Task-224](Task-224.md) are Done.
Both installed helpers independently reconstruct the plan. The original
ones predate the stopped selection. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Exercise the stopped plan through preparation, placement, reinspection
  and diagnostic preservation in disposable directories. Keep the
  historical selection, exact pins, scope, lock and refusal tests.
- Use new fixed install paths and a dedicated additive preflight.
  Reject occupied paths. Keep the host and previous helpers untouched.
- Verify the exact offline build and private two-helper package with
  independent expansion, code identity and mutation tests. Exclude
  installation, real placement, authorization and device access.

## Offline acceptance · 2026-12-31

PASS at `b2b5cda65abc3635c280474739edfb99931dc775`, tree
`55cef149589bca7cd8b51f62b801c6e83748e308`. macOS 27.2.1 arm64,
Python 3.14.6 and Rust 1.99.1. Use the [Task-224 environment](Task-224.md#offline-acceptance--2026-12-31),
the Task-216 registered product and the pinned administration graph.
The focused runs passed 13 placement and 44 archive cases including
the corrected preview, a crossed historical diagnostic digest, exact
preservation and refusal to repeat. Fourteen preflight tests passed.
The workspace passed 58 tests plus the selected archived control and
34 script tests. Independent source review passed.

```sh
D=experiments/task166-download-review
PF=experiments/task153-broker/src/install_preflight.rs
B5=private/evidence/task166-download-approval-20261229/control-placement-225
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B "$D/verify.py" --placement-only
python3 -B "$D/verify.py" --archive-only
python3 -B "$D/verify.py" --build-administration
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -IB scripts/check_project_scope.py
git diff --check
python3 -IB "$B5/test_placement_contents.py"
python3 -IB "$B5/test_placement_package.py"
BJ=b6181e368dbdc7b17df5a7c0a59b14d9ac48153db6c18dd012ff9fed65021748
BK=0917986435e6d25e63e236b134320bf5af4911e961f38fb4f71518f9de48f022
python3 -IB "$B5/placement_package.py" --check-placement review "$BJ"
python3 -IB "$B5/independent.py" "$BJ" "$BK"
python3 -IB "$B5/test_placement_package.py" --with-candidate review "$BJ"
```

The private Task-224 adaptation ran
`main(["--stage-placement", "review"])` once. Retain that staging
name. Git reported a temporary directory fallback. Four contents and
five package tests passed. BJ and BK are the inventory and unsigned
installer digests under `task225-placement-review`. Independent
expansion confirmed exactly the two new arm64 images, root ownership,
modes, system libraries, ad hoc runtime signatures, fixed preinstall
and unused destinations. Fifteen modified copies failed before
the original reopened.

| Helper | SHA-256 | CDHash |
|---|---|---|
| Placement | `8def4614953749c9ac27eba1fe914f1ac4667dbf440106001c4dadc12e728f78` | `2da56f4266e279a3d71a429cf69961fb32d6cc51` |
| Diagnostic | `0fe6eaf89c3dd58cff486deb6ca0d7604660c7b424fc77048078fb78713398c6` | `db9043772d5ed9c16f79f08665cf573463999654` |

No installation, protected placement, Windows or hardware work ran.
