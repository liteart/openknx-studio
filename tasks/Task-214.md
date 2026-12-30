# Task-214: Preserve one expired review after a successful connection check

| Field | Value |
|---|---|
| Task ID | Task-214 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS archive proof |

## Purpose and dependencies

[Task-153](Task-153.md),
[Task-167](Task-167.md),
[Task-172](Task-172.md),
[Task-178](Task-178.md),
[Task-191](Task-191.md),
[Task-192](Task-192.md),
[Task-196](Task-196.md),
[Task-197](Task-197.md),
[Task-198](Task-198.md),
[Task-199](Task-199.md),
[Task-200](Task-200.md),
[Task-209](Task-209.md),
[Task-210](Task-210.md),
[Task-213](Task-213.md) are Done. The
[second diagnostic](Task-027.md#recovery-and-corrected-connection--2026-12-30)
left the closed socket at the Task-199 archive name. Its expired
placement occupies the fixed paths needed for another review. Only
this incident qualifies. Follow [AGENTS.md](../AGENTS.md), the
[operating contract](../docs/POC-C-DOWNLOAD-PLAN.md) and the
[operator instructions](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [x] AC-001. Add a distinct installed-only command to recheck the
  exact Task-213 evidence under the existing lock. Require actual
  expiry, the enrolled account, selected host and helper identities,
  trusted history, unchanged private inputs and a quiet installation.
  Keep the ordinary account comparison and earlier commands distinct.
- [x] AC-002. Retain the earlier failed archive and the property
  evidence. Require an empty execution directory, all four exact files
  and the single archived diagnostic socket. Preserve them together
  at a fixed new name with exclusive moves through the placement
  staging fence and synchronous directory checks. Require connection
  refusal before and after with no application bytes. Preserve
  ambiguity and partial moves without overwrite, repair or retry.
- [x] AC-003. Exercise the focused cases below and the existing
  offline and repository regressions. Record commands, revisions,
  input and output hashes, independent review and limitations.

## Tests and limits

Use fresh private macOS fixtures with real Unix sockets and ACLs
and synthetic installed identities. Cover substitutions, changes to
the earlier archive or property records, unsafe aliases, missing and
extra names, a live endpoint, clock and lock changes, interrupted
moves and syncs, missing final confirmation and command refusals.
Demonstrate that staging blocks reuse and a completed preservation
cannot serve as a new review.

No privileged execution, installation change, live protected data
access, device access or new approval. Packaging and real use remain
separate decisions. This task cannot close Task-027 or its gate.

## Completion record

### Technical acceptance · 2026-12-30

[Offline preservation of the expired checked review](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection)
at editor `fd24d2f87465b5c45d73c6b5723d14bd3478be9c`. Base
`06d3122ed18a85b7dd74e212ef88d2714232f57e`. Used macOS 27.2.1 arm64,
Rust and Cargo 1.99.1, Python 3.14.6, Node 25.6.1 and Ruff 0.15.0.
The [Task-198 inputs](Task-198.md#technical-acceptance--2026-12-29)
include product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The offline proof kept knust at
`287bd5c94644688ac2eb93bf09f10a37bc509e0c` and combined lock SHA-256
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.

- AC-001. Both retained Task-213 results had SHA-256
  `638dd180a67b1b8077fe1af6cc70ff7e81821ddd65b9bcb38b59211dbd4b9981`.
  The administrator path fixes the six-file digest before interpreting
  the records and requires the [recorded pair](Task-213.md#reproduction-and-evidence).
  The tests repeated the ordinary comparison under the existing lock in
  a temporary store. They exercised substituted identities, lock and
  account changes, time rollback, active reviews, renamed inputs and
  inconclusive process checks. The new binary rejected 26 invocations.
  The five existing commands rejected 12, 14, 15, 15 and 21 as expected.
- AC-002. Checked the exact directory and socket identities, four file
  contents, modes and native socket ACL. A live test listener received
  zero payload bytes. Each of 43 injected stops before and after moves
  and synchronization retained the material and did not overwrite
  conflicting entries. Interrupted staging prevented both selection
  and fresh publication. Successful preservation allowed a separately
  prepared placement and rejected reuse of the expired selection.
  The earlier archive kept its original directory and test contents.
  Only that directory's metadata is checked by the helper.
- AC-003. A first compile identified a missing test import. The next
  sandboxed run refused native temporary socket creation in 18 cases
  and account checks in six. The same tests passed as the ordinary
  account outside that sandbox. An additional regression then produced
  an incorrect success when a byte-identical file replaced the original
  during the final process observation. That run failed one of 25 cases.
  Keeping the descriptors across that observation and validating them
  again before success fixed the issue. All 25 focused cases passed.

The full offline run retained the original 117 cases, the seven
ordinary comparison tests and the browser argument case. It selected
the 15 additional cases separately under the same 360-second limit
per Cargo invocation. A name comparison found exactly 140 distinct
passing cases. No old test was skipped or counted twice.

Each earlier administration profile built with graph SHA-256
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.
The foreground build used the clean fork at
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and reproduced graph
`9899284afbd236a8f65905d8cbe26437247d55de5dc6a05b71963dba9d8543f0`.
Git warned about a fallback temporary directory in the sandbox.
All three build and Clippy checks passed. The eight Python suites
passed 5, 6, 12, 5, 5, 8, 5 and 4 cases. The two Node suites passed
9 and 73. The Rust workspace passed 58 cases plus the separately
selected archived transcript. All 34 script cases, formatting,
lint, scope and whitespace checks passed. Independent static review
found no material issue.

All successful preservation and injected failure cases used disposable
directories with synthetic installation and process observations.
No live protected data, service, installation, credential or hardware
operation was exercised. Real process exclusion, packaging and
privileged use remain unqualified by this proof. Task-027 still
requires fresh inputs, separate approvals and hardware evidence.

#### Reproduction and evidence

Use the private input variables from Task-198. `PROOF` is the
absolute path to `experiments/task166-download-review`. `CHECKS`
identifies the private `checked-pair-214` evidence directory.
The comparison reads the retained Task-213 full log and the final
focused and full logs. Run from the repository root.

```sh
umask 077
export RUST_TEST_THREADS=4
python3 -B "$PROOF/verify.py" --checked-archive-only
python3 -B "$PROOF/verify.py"
(cd "$CHECKS" && python3 -IB names.py --compare-passed-names)
export CARGO_BUILD_JOBS=1
python3 -B "$PROOF/verify.py" --build-administration
python3 -B "$PROOF/verify.py" --build-retirement
python3 -B "$PROOF/verify_connected.py" --build-foreground
export CARGO_BUILD_JOBS=3
rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs
ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py
for suite in checker_candidate connected_groups foreground_build foreground_candidate administration_package administration_contents retirement_package retirement_contents; do
    echo "$suite"
    python3 -B "$PROOF/test_$suite.py"
done
node --test experiments/task153-broker/browser_test.mjs
node --test "$PROOF/review_test.mjs"
export CARGO_TARGET_DIR="$PWD/target"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
```

| Private evidence | SHA-256 |
|---|---|
| `214-a.log` | `e2102a3ec804c135b463a4c4e968e7ee4c072f4be4fe945d1c26b4384d96f24c` |
| `214-b.log` | `a38e869dc0a6d2c0fd21f8d1332d4f6574282503355fc2913bbc9dc9d33616dc` |
| `214-c.log` | `8982dc779a3e26b7ded1c08a83775747f1c225f657f7189691455126d91e012e` |
| `214-d-regression.log` | `a38090d4e46475fcd97cb2e26a74202c558622403a8d970f0ff41bda90c5dfd1` |
| `214-e.log` | `09113c4ee8e63399c83af96027ef1edccdab98a8a9e840f82e869ec7e5b43f28` |
| `214-full.log` | `e24d1faebc1ca285223eedababb1b6df4b721513b6b8a2f70c440faeeba672e3` |
| `214-build-only.log` | `933953286a4181d68162cd97317953552ae7a56d5d4f8355b4514e7c35892fc6` |
| `214-final-checks.log` | `a0168d9c5492285f42a792f2f34be7a75bf0c3af774564185aac566ec6c6e401` |
| `names.py` | `d0b3aceacc21e9a4719689fca63a1769e0c7632cde931a73e873f0f1d444e945` |
| `names.log` | `6ab8cb12098973ee31dfe148abaeb6c6e9c9d8dbb121d9eef2f922234ce83403` |
