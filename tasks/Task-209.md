# Task-209: Check the expired private review and the two failed diagnostic records offline

| Field | Value |
|---|---|
| Task ID | Task-209 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS operator files |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md) are Done.
The installed server and the incorrectly selected operator command in
[Task-027](Task-027.md) both exited 1. The successful-pair requirement
in [Task-199](Task-199.md) must remain intact. The old review cannot
be submitted again. Check only the recorded failure against the prior
[review files](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [two command roles](../docs/POC-C-DOWNLOAD-PLAN.md#checking-the-operator-connection-without-a-device-read).
Follow [AGENTS.md](../AGENTS.md). This investigation supplies no gate
decision for [Task-028](Task-028.md).

## Acceptance criteria

- [x] AC-001. In an unprivileged, read-only Rust command require a
  separately retained six-file digest, the full private review, exact
  publication and host check records, and both observed failure
  records. Check the historical preview at the recorded publication
  time. Require the real clock to show expiry at both checks. Expose
  no clock input, device operation, approval or reusable review.
- [x] AC-002. Bind the operator, directory and file identities, times
  and exact bytes to a reproducible digest. Use only fixed names and
  bounded descriptor-relative reads. Recheck all inputs. Refuse
  ambiguous, one-sided, altered, unsafe or out-of-order evidence.
- [x] AC-003. Report only failed diagnostic evidence and private
  comparison digests. Keep protected state unknown and authorization
  false. Do not inspect the protected store or socket, change installed
  commands, create files, contact services, or alter the success path.
  A match cannot establish who ran a command or who contacted the server.

## Required tests and limits

Reproduce the missing comparison, exercise an exact synthetic case,
expiry and clock reversal, incorrect roles and statuses, malformed
files, aliases, permissions and replacement races. Run actual CLI
refusals, compare the retained private records and independently
reconstruct the digest. Check the placement and success-only archive
regressions, pinned offline build and workspace. Record source,
commands, hashes and limitations here and document the procedure.

Protected reconciliation, packaging, installation, new diagnostics
and hardware each require separate work and applicable authorization.
Any mismatch leaves the incident unresolved and every original intact.

## Completion record

### Technical acceptance · 2026-12-30

PASS for the read-only comparison at editor `ff66a90539110614692bc39866696cb9b463cfee`.
macOS 27.2.1 arm64, Rust and Cargo 1.99.1, Python 3.14.6. Use the
[Task-198 inputs](Task-198.md#technical-acceptance--2026-12-29),
including product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The temporary offline build checked the combined lock SHA-256
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.
The connected host and the administration build exclude this command.
See [the failed connection procedure](../docs/POC-C-DOWNLOAD-PLAN.md#check-an-expired-failed-connection-attempt-offline).

- AC-001 PASS. The previous proof refused the new option. Separately,
  after expiry the installed placement utility with `--check-review-files`
  in the private copied directory returned exit 1, empty stdout and
  `review_files.refused` with `Expired`. This supplemental observation
  is outside the failure digest. The new comparison required an expired
  review and the exact two failures. The final version distinguishes
  an active review from an unavailable or decreasing clock.
- AC-002 PASS. The independently retained six-file pin and eight copies
  matched the original files and inventory. The comparison agreed
  byte for byte with a separate Python encoding of both directory
  identities and all 18 records. Two invocations produced the same
  report. Three invalid pins were refused and the contents and metadata
  remained unchanged. Synthetic cases included changed roles, output
  and status, aliases, missing files, directory and file substitutions,
  broad permissions and inconsistent clocks. Both directory identities
  are rechecked before and after reopening the inputs.
- AC-003 PASS. The matched result remains `diagnostic=failed`,
  `protected_state=unknown`, `authorization=false`. Independent source
  review found no material issue. A second review compared the separate
  digest calculation and bounded logs. The first build regression
  detected a changed argument error. Restoring the prior prefix and
  adding explicit mode exclusions fixed it. The original successful
  comparison and placement tests still pass.

From the repository root with the pinned tools, `PROOF` and private
fixture variables. `CHECKS` names the separate private verification
directory. The retained comparison ran from the original incident
directory with the input file digest supplied independently.

```sh
RUST_TEST_THREADS=3 python3 -B "$PROOF/verify.py" --failed-diagnostic-only
RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"
python3 -B "$PROOF/verify.py" --build-administration
python3 -IB "$CHECKS/compare_originals.py" compute
python3 -IB "$CHECKS/compare_originals.py" compare
node --test experiments/task153-broker/browser_test.mjs
node --test "$PROOF/review_test.mjs"
python3 -B "$PROOF/test_checker_candidate.py"
python3 -B "$PROOF/test_foreground_build.py"
python3 -B "$PROOF/test_administration_package.py"
python3 -B "$PROOF/test_administration_contents.py"
export CARGO_TARGET_DIR="$PWD/target"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs
ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py
ruff format --check "$PROOF/test_foreground_build.py"
git diff --check
```

Seven focused cases and 15 new CLI refusals passed. The full offline
proof passed 100 cases and one browser argument case with 12 placement
and 14 preservation refusals. The two browser suites passed 9 and
73 cases. The Python utility suites passed 5, 9, 5 and 8 cases.
The workspace passed 58 cases, one separately selected archived case,
34 script checks, formatting, lint and scope checks. The temporary
socket tests used local fixtures only. The separate administration
build still qualified the original program list and graph
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.

| Private evidence | SHA-256 |
|---|---|
| `209-first.log` | `4818d46de35f87dec9ce27e0811b096560367ce85bb203a01701de70f5730b7d` |
| `ordinary.stderr` | `c9c310a06a08d5e95af5409ee6e283c9a0e0d5d7c9b91ff1fb64707e91f2bf54` |
| `ordinary-exit.log` | `d92ae0ef96c8e676b179e25714203941236e751c026bb5599b8c6ca2a7e54a5e` |
| `209-focus-b.log` | `34ee787b9249952b8c8fd4a9f30e1074e484e3e3fa1b1e51088fdf85a86647d1` |
| `compare_originals.py` | `ef9ecb27a891c944bd1b55292b42c9d5a565734d96a38322762dd00e6a1755f8` |
| `independent-compute.log` | `34695f633981b13423f3b79febaf72a72b96f6138fe7fe2afc24140cc05a9b9e` |
| `209-retained-b.log` | `d483e5dfbae5cc8a2c46195b52233bd5465415eadedec6749c34644fa927bf5e` |
| `209-procedures-a.log` | `99bcf9f75376817765ccd719b78c5d2f72a809c551de8876eda4a8f398ed7947` |
| `209-procedures-b.log` | `d38bc3b4cbb1dce101f080efb98d93614434f9712521e155e9127ddb883bdd5f` |
| `209-workspace-b.log` | `62f997c18a2ae769bf7ff5ea67af85a689395fca14eeaffa23f18c0dc941b033` |
| `209-admin-b.log` | `a96ae164319138f095fc1e7c8c5a2f3a579d218f60bc0ee7c8eab2eedc700928` |
| `209-offline-b.log` | `67c6ab52917b68410ece6175ef59f45e570b97761dca0278cb3585159fd3b88e` |

All records remain private. An operator can copy or fabricate files.
Nothing here identifies an unknown peer, establishes why the server
failed, verifies historical inactivity or reconciles the protected
socket. Privileged actions, installed service execution, Windows,
device access and approval were NOT RUN in this proof.
