# Task-213: Check one expired review after successful diagnostic preservation

| Field | Value |
|---|---|
| Task ID | Task-213 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS operator comparison |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md),
[Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md),
[Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md),
[Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md)
and [Task-210](Task-210.md) are Done. The
[second review in Task-027](Task-027.md#recovery-and-corrected-connection--2026-12-30)
expired after Task-199 preserved the closed socket. Its protected
files still occupy the placement names. The earlier failed-attempt
comparison expects two failures and the original socket name.

Compare the original six operator files, both successful records and
the fixed protected metadata against the independent observations
for this single incident. Preserve the distinction between the
pre-rename change time used in the pair digest and the current
post-rename time. Follow [AGENTS.md](../AGENTS.md) and the
[Task-199 procedure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).

## Acceptance criteria

- [x] AC-001. Add a separate ordinary-account command for this
  comparison. Require the exact reviewed file digest, canonical
  original socket change time and an independently recorded digest
  fixed in the non-test build. Recreate the Task-199 pair and the
  original inspection, before and archive receipt hashes. Recheck
  the reviewed sources and all fixed observations. Require actual
  expiry and a nondecreasing clock. A historical time can only
  reproduce past contents.
- [x] AC-002. Cover altered files, records, identity, metadata and
  timing, missing results, conflicting endpoint and staging names,
  changed protected observations and unsupported arguments. Inspect
  only named metadata through the searchable protected directory.
  Refuse root invocation. Never open the protected directory or any
  protected file, connect, modify, start a service or authorize a
  device session. Retain the existing diagnostic and failed archive.
- [x] AC-003. Compare the observed result twice with an independent
  private reconstruction and the reviewed earlier records. Document
  limitations, exact revisions, command, input and result digests and
  run the focused, full offline and standard repository checks.

## Required tests and exclusions

Use unprivileged temporary stores, staged operator input and local
Unix socket fixtures. Reject mutated identities, receipt substitutions
and all other generations. Compare real retained metadata only with
the ordinary read-only command after source review. Keep deployment
builds unchanged. No protected contents, permission changes on the
installation, live probes, product redistribution, credentials,
installation or hardware. This check cannot establish execution
directory emptiness, continuous inactivity, an authentic human
decision or eligibility for a move. A protected transition requires
a separately reviewed command and specific owner authorization.

## Completion record

At editor `f13520eccf0cc1c139b03408b0bc8109113643d3`,
`python3 -B "$PROOF/verify.py" --expired-pair-only` refused the
unrecognized option. The private log SHA-256 was
`782ab639332cc94fddf0c93d012b091e033172731f00621e4bff6bc2f13892fe`.
Two independent readings of the existing operator files, historical
receipts and fixed metadata produced the same value
`79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534`.
No protected contents were opened. This is a comparison input only.

### Technical acceptance · 2026-12-30

PASS at editor `c6d113580a3e143efce18ac288586d27623871f3` on
`ebf4910a132d783f143e3d726536374f2254bef7`. The
[ordinary comparison](../docs/POC-C-DOWNLOAD-PLAN.md#check-the-expired-review-after-successful-diagnostic-preservation)
is staged in the macOS offline proof only. This used the
[Task-198 environment](Task-198.md#technical-acceptance--2026-12-29),
macOS 27.2.1 (26B131, arm64), Rust and Cargo 1.99.1, Python 3.14.6,
Ruff 0.15.0 and Node 25.6.1. The private product SHA-256 was
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The combined lock SHA-256 remained
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.

- AC-001 passed. The original six-file digest and two successful
  results reconstructed the recorded diagnostic at the original
  change time. The command verifies actual expiry, performs repeated
  identity checks and reports `authorization=false`.
- AC-002 passed. The first focused Cargo test timed out at 360 s.
  Its child printed a result after 509.13 s. The final log digest
  below includes that late output. The run remains inconclusive.
  The corrected table fixtures reuse only reviewed input bytes and
  derived values. Each mutation has its own directory, files and
  genuine Unix socket. A separate case exercises the original
  placement and preservation. The next run exposed two failures
  because umask 077 masked the synthetic store search bits. The
  fixture now sets mode 0711 explicitly inside its private parent
  and tests the unmodified case. All seven groups passed in 66.75 s.
  The new command refused 21 invocations. The four older commands
  retained 12, 14, 15 and 15 refusals respectively.
- AC-003 passed. The two comparisons at 11:18:48 and 11:18:49 UTC
  produced identical five-line results, zero exit and empty stderr.
  The private Python reconstruction checked the original Task-199
  inspection, prior timestamp, preservation and earlier successful
  exits independently before each run and after both. No protected
  contents were read. Independent source review covered both the
  comparison and corrected fixtures.

The full offline run passed 117 existing cases in 321.79 s, seven
additional cases in 68.31 s and one browser argument test. Comparing
the passed names with Task-212 and the focused run confirmed the
exact union of 125 distinct names. Each command retained its original
360 s timeout. The eight Python suites passed 5, 6, 12, 5, 5, 8, 5
and 4 cases. The two Node suites passed 9 and 73. The Rust workspace
passed 58 tests and the separately selected archived transcript.
All 34 repository script cases, project scope, formatting, lint and
whitespace checks passed.

The original and archived times differ. The preview change time
advanced after preservation and before expiry. Its bytes and
modification time matched. The comparison does not identify the
reason for the metadata change. It cannot establish inactivity,
protected contents or permission to move or reuse the selection.
The protected store and installed commands remain untouched.
Windows, credentials, deployment and hardware were NOT RUN for this
proof. [Task-027](Task-027.md) remains open.

#### Reproduction and evidence

Use the private input variables from Task-198 and the proof directory
as `PROOF`. `CHECKS` identifies the separate private `expired-pair-213`
evidence directory. `REVIEW` and `STAGE` identify the unchanged
operator folder. `PAIR` holds the Task-199 receipts and `NEXT` holds
the separate placement and connection records.
The focused run used the same four proof sources in the Task-213
worktree based on `fc2ab6ea4325796731be2b18c74ec3e6c67ff30e`.
The integrated full suite used those exact bytes on main.

```sh
umask 077
export RUST_TEST_THREADS=4
python3 -B "$PROOF/verify.py" --expired-pair-only
python3 -IB "$CHECKS/observed.py" --recorded-expiry-only
(cd "$REVIEW" && "$CARGO_TARGET_DIR/debug/task213-check-expired-pair" --check-expired-pair a3b0807db4343555923855f4a5d138995a38211a0587eb5edece7103534d91ba 1798624526823833994)
rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs
ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py
python3 -B "$PROOF/verify.py"
(cd "$CHECKS" && python3 -IB names.py --compare-passed-names)
for suite in checker_candidate connected_groups foreground_build foreground_candidate administration_package administration_contents retirement_package retirement_contents
do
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

| Private evidence or field | SHA-256 |
|---|---|
| Connection result for each role | `6835145a3e4375e0927e3d8cdf361d292fd3a8f0b2e68987d5f7259aca57094d` |
| Original inspection | `f7f804bc2a857dbe75b89a78b621d23fc11c5c6a048e908fe1f2668cd9e83c7f` |
| Before preservation | `b1e4c1dea3cc2de6ee4dd89ee1453f225a26971214db6b8722a96e01fc3aedf3` |
| Original preservation | `d42f255dc41e6ab2da21356f64441635fe513ab4e474bc6cd75ffaabaf47d996` |
| Proposal | `62e2ab4af680e3ddc2c150da95b90a09cf8ad20cd98b279aa0a89af62a8d92dc` |
| Diagnostic | `0d9ffc4cebfcdaa576b5baefb6a321971c09cf56d1e4cf22c373a75ff0f2ccac` |
| Observed pair | `79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534` |
| Focused debug binary used twice | `4baf431605ed1a1ae60d2bee2c70a5683ec133ea3c390fe80688e9852e24f5d0` |
| `observed.py` | `9534787ef4e2128154b2ca9d40dc73019d8ef6d8a8533edfe3156268cf6a40cd` |
| `independent.log` | `4ad022ef26e9c886024a8efa151f0e122808a382158e8c7e9ff1220c5e206bf4` |
| `213-original-a.log` | `638dd180a67b1b8077fe1af6cc70ff7e81821ddd65b9bcb38b59211dbd4b9981` |
| `213-original-b.log` | `638dd180a67b1b8077fe1af6cc70ff7e81821ddd65b9bcb38b59211dbd4b9981` |
| `213-a.log` | `0609ac175be65addefd0b830e2a9729212ef69851e7803b87d4873425139b8d9` |
| `213-b.log` | `66d027279399ce333792e6c22442a81199138d353c0fbeeb9e5200bcb4e794ed` |
| `213-c.log` | `43c1ecab829cbf225fefab60859b0d5d77e0e913bc0befceb498fd301471bd1f` |
| `213-full-main.log` | `4330848b7b26e802a832524467671a1920f916582c188d0eb3637ef6749ee4fe` |
| `names.py` | `adb06e85b158d86440178a1b266610c6368d50527e6549865e15d7d73744fede` |
| `names.log` | `46a0877dde9c8d27bd7eda234a12eea9ef64acf529276f12ee59ec9edaf17f1f` |
| `213-standalone.log` | `5b8a4a5bafb1349497a9b50afea0986d5dd1b11ac7ecd2afca7cf52a65943852` |
| `213-repository.log` | `9ff37d85ccfeb9f8867c088eae6b5502cbc34840286abb850819f562557b59ed` |
