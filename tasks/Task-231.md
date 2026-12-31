# Task-231: Preserve an unused review that expired before diagnostic archival

| Field | Value |
|---|---|
| Task ID | Task-231 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |

[Task-214](Task-214.md) and [Task-229](Task-229.md) are Done.
Follow the [preservation contract](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

The Task-027 diagnostic succeeded and its selection expired before the
socket rename. The archived-pair profile requires the renamed socket and
its destination is occupied. Keep both earlier profiles unchanged.

- Validate the exact expired selection, successful receipt pair, original
  socket time and metadata, empty execution directory and five prior archives.
  Require the diagnostic archive name to be absent.
- Preserve this single unused review under replacement-unused with the
  existing lock, refusal probes, durable moves and no replacement.
- Test positive and negative cases including active review, changed evidence,
  busy socket, prior archive substitution, collision and partial failure.
  Run offline regressions. Packaging and real operations are separate.

### Offline verification · 2026-12-31

PASS at `d9711a7bc50354ec3353be29063f4814b7c2d145` on macOS 27.2.1 arm64 with Rust 1.99.1
and Python 3.14.6 in the Task-221 environment. The private
`unused-231` folder contains the ordinary observation, independent
reconciliation and test logs. The observed metadata digest matched
on repeated checks. This comparison reads named metadata and operator
files only. It cannot attest protected file contents or an empty journal.

```sh
D=experiments/task166-download-review
python3 -B "$D/verify.py" --unused-archive-only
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

The sandbox denied socket creation. The ordinary account passed the
58 selected tests and 178 full-suite cases with temporary local sockets.
The CLI rejected 21 inputs and four earlier commands refused the new
arguments. All 22 build profile, 81 browser and 34 script tests passed.
No protected move, installation, Windows or device operation ran.

Independent static review found no blocker. The file set and original
socket time match the private Task-027 `closed-control220b-027` records
`reconciled.log` and `pre-rename.log`. The separate observation in
`unused-231/metadata.sha256` matched the fixed digest
`107c9ba125a143da338d0d66d54630d6a7446b80b73cfdce84e3d167d7ae06f9`.
