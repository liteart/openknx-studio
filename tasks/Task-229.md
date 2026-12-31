# Task-229: Preserve the refused Device Control review

| Field | Value |
|---|---|
| Task ID | Task-229 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-218](Task-218.md), [Task-220](Task-220.md), [Task-221](Task-221.md)
and [Task-225](Task-225.md) are Done. Follow the [preservation
contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-stopped-physical-review)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Bind a separate offline command to the second [index-zero refusal](Task-027.md#corrected-plan-stopped-before-dispatch--2026-12-31).
  Validate the expired review, exact files, diagnostic, metadata, spent
  assertion and two-record journal. Preserve all four prior archives
  and their identities. Publish only to `replacement-refused-control`
  with the same lock, endpoint refusal, durability and no-replace rules.
- Test substitution, different incident types, busy endpoints, collision,
  interruption and no retry with synthetic fixtures. Verify existing
  commands keep their fixed profiles and run the offline regression tests.
- Packaging and installation are separate. No real preservation,
  new admission, host exchange or device operation in this task.

## Offline acceptance · 2026-12-31

PASS at `d2912ad64008853765a2d23131ccd889609f4580` on macOS 27.2.1 arm64, Rust 1.99.1
and Python 3.14.6 with the Task-221 environment. The private
`refused-229` evidence folder contains the metadata observation
script, digest, selected and full test logs. The observed twelve
metadata entries matched twice without opening the files. The four
remaining pins matched the retained publication, archived diagnostic,
owner-approved public assertion comparison and journal inspection
in the Task-027 evidence. The latter two checks were not repeated
against the protected files.

```sh
D=experiments/task166-download-review
python3 -B "$D/verify.py" --checked-archive-only
python3 -B "$D/verify.py"
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs
ruff check "$D/verify.py"
python3 -IB "$D/test_foreground_build.py"
node --test "$D/review_test.mjs"
python3 -B -m unittest discover -s scripts
cargo fmt --all -- --check
python3 -IB scripts/check_project_scope.py
git diff --check
```

The sandbox denied temporary socket creation. Both suites passed
as the ordinary user with local socket access. The selected suite
passed 52 tests, the full suite 173, and the new CLI checks rejected
34 cases. The 20 build profile, 81 browser and 34 script checks passed.
Independent static review found no blocker. No privileged execution,
actual preservation, Windows or hardware test was run.
