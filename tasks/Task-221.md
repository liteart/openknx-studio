# Task-221: Preserve one interrupted allocation after independent recovery

| Field | Value |
|---|---|
| Task ID | Task-221 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-218](Task-218.md) and [Task-219](Task-219.md) are Done. The
[interruption and separate ETS recovery](Task-027.md#independent-recovery-check--2026-12-31)
require a different evidence class. Follow the [download contract](../docs/POC-C-DOWNLOAD-PLAN.md)
and [operator procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

- Pin the expired review, diagnostic pair, metadata, protected assertion
  and exact 36-line quarantined journal. Require unchanged credential
  state, predecessor and proposal binding, the mismatch at index 15,
  closure and no subsequent attempt. Keep Task-218 strict.
- Preserve the eight entries exclusively at a new fixed destination under
  lock, retaining all three prior archives. Exercise omissions, collisions,
  substitution and interruption. Refuse retries and ambiguous state.
- Test the offline command and hostile inputs with synthetic fixtures.
  No installation, privileged execution, connection to a device,
  reauthorization or declaration of deployment success.

## Offline acceptance · 2026-12-31

PASS at `7c3d16ab7f97154bd453818129b34cb62d673c9e` on macOS 27.2.1 arm64 with Rust 1.99.1,
Python 3.14.6 and the [Task-216 inputs](Task-216.md#verification-record--2026-12-30).
The original incident and [public comparison](Task-027.md#public-credential-comparison--2026-12-31)
remain separately recorded. The eleven known metadata entries were
observed without opening their contents. The private metadata script
and digest are in `interrupted-221` under Task-166 evidence.
The journal and assertion pins come from their separate owner-approved
checks. The operator must recheck recovery evidence outside the helper.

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

The native unprivileged harness passed 43 selected preservation tests
and 163 tests in the offline suite, including the earlier refused
handoff. The new command rejected all 17 invalid or unprivileged cases.
The private logs are `control-220/archive221.log` and
`control-220/full221.log`. All 18 profile, 73 browser and 34 script
tests passed. Independent static review found no blocking issue.
The final source preserves the fixed-byte check in addition to
classification. The synthetic positive case uses synthetic digests
in the test harness only. No privileged execution, installation,
actual archive, Windows or hardware test ran.
