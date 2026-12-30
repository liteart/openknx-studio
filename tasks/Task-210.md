# Task-210: Preserve an expired failed diagnostic and its unused replacement files

| Field | Value |
|---|---|
| Task ID | Task-210 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged macOS filesystem and Unix socket proof |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-172](Task-172.md), [Task-178](Task-178.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md) are Done.
The failed attempt in [Task-027](Task-027.md) left a closed socket,
four files and an execution directory under the protected names.
The [private comparison](../docs/POC-C-DOWNLOAD-PLAN.md#check-an-expired-failed-connection-attempt-offline)
cannot inspect or move them. Provide one explicit offline command
to preserve this specific failure if the protected facts agree.
Follow [AGENTS.md](../AGENTS.md),
[the placement rules](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [the success-only comparison](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).
Neither admission nor Task-028 changes.

## Acceptance criteria

- [x] AC-001. Require independently checked private review and
  failure digests, the fixed closed-process inventory, the selected
  account and matching expired review. Verify the installed command,
  both service identities, enrolled account, previous property inputs,
  restored history and existing exclusive lock. Refuse any mismatch,
  non-empty execution, unknown store entry, active process, live or
  ambiguous socket or change during comparison. Send no request bytes.
- [x] AC-002. Under that lock, preserve the exact empty execution
  directory, four deployment inputs and the closed socket without
  replacing or deleting anything. Use the staging name already refused
  by placement during the transition. Preserve file identities, bytes,
  permissions and socket ACL. Recheck names and descriptors, sync both
  directories and publish a fixed, unused archive with no replacement
  only after the entire set is accounted for.
- [x] AC-003. Keep refusals before mutation distinct from partial or
  uncertain outcomes. Never automatically retry, remove evidence,
  issue approval, reopen a service or write a device. A confirmed
  archive retains the failure and permits only a separately authorized
  fresh placement. Neither expiry nor the archive proves historical
  inactivity. Existing property files and the successful diagnostic
  path must remain intact.

## Required tests and limits

Use temporary operator and store directories, local test sockets,
native ACLs and explicitly synthetic process and installed image
observations. Exercise the real command's refusals, a live listener,
wrong evidence, wrong account, held or replaced lock, conflicting
names, non-empty execution, changed files, unsafe aliases and failure
injection across each durable transition. Confirm that the old paths
refuse partial state and require a new review after completion.
Run the relevant offline and project regressions and record commands,
source, outcomes, hashes and independent review.

This proof grants no authority to install or run a privileged command.
Keep the existing installation unchanged. Packaging and real use
require separate review and owner authorization. An inconclusive
result stops the attempt. Preserve all records for human review.

## Completion record

### Technical acceptance · 2026-12-30

PASS for the [offline archive proof](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-failed-connection-attempt)
at editor `34835b01ae5b366270a117f2998e7b667393df09`. macOS 27.2.1 arm64, Rust and Cargo 1.99.1,
Python 3.14.6. Used the [Task-198 fixture and build inputs](Task-198.md#technical-acceptance--2026-12-29),
product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`,
combined lock SHA-256
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.
The connected host and previous administration build exclude the
new executable. A build-only foreground comparison used clean fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and reproduced graph
`9899284afbd236a8f65905d8cbe26437247d55de5dc6a05b71963dba9d8543f0`.
Git reported a sandbox fallback for its temporary directory. The
source and graph checks passed. The administration graph remained
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.

- AC-001 PASS. Compared the private originals again with the
  [Task-209 checker](Task-209.md#technical-acceptance--2026-12-30)
  and independent encoder. Both comparisons and three refusal cases
  gave the expected results. Reconstructed all 1,096 bytes of
  `failed-diagnostic-closed.txt`, SHA-256
  `e86795b0cf9ea0ce87909f3eddb998dffbb93f6d2a1ea2ef8c021df1b6a6c139`.
  Unprivileged metadata checks confirmed the named socket and
  directory identities, deployment file lengths, predecessor types,
  owners and modes, plus the absence of `operator.sock` at that
  instant. This does not establish the entire protected listing,
  bytes, ACLs, history, directory emptiness or process activity.
- AC-002 PASS in temporary same-account stores. The first build
  found a test digest formatting error. The first integrated run
  exposed a missing prior `execution` directory in the synthetic
  store model. The corrected transition requires it and holds its
  descriptor while the history reader rechecks all six original
  records. It rejects an unexpected property endpoint without
  connecting. A live replacement listener observed EOF without
  request bytes. Inode, content and native ACL checks, altered
  records, aliases, lock changes and 43 injected transition faults
  passed. Each failure retained all four inputs.
- AC-003 PASS. Tested loss of the final process observation after
  publication and both ends of the staged transition. The existing
  selector and a new placement refused partial state. A confirmed
  archive retained the failure, refused the old review and left
  room for different, freshly prepared files. The original success
  path passed its regressions. Independent source review found no
  material issue. A separate compatibility review identified the
  need to check the earlier socket name and supply a separate
  installation candidate. The metadata check addressed the first.
  Packaging and privileged use remain separate.

The earlier proof refused the new mode. The final focused run passed
17 tests and the command refused all 15 negative cases.
The full offline suite passed 117 tests plus one browser argument
test. All negative command checks passed. These covered 12 cases
for placement, 14 for Task-199 and 15 each for Task-209 and Task-210.
The browser suites passed 9 and 73 tests. Python packaging suites
passed 5, 10, 5 and 8 tests. Workspace checks passed 58 tests plus
the explicitly selected transcript and 34 Python tests. Formatting,
Clippy, Ruff, planning scope and diff checks passed.

From the repository root with the pinned tools and private fixture
variables. `CHECKS` and `CHECKS209` identify separate private evidence
directories. `RUN` selects the unchanged incident and `PH` the fixed
store. All new output stayed outside the incident.

```sh
python3 -IB "$CHECKS/observed_names.py"
python3 -IB "$CHECKS/observed_prior.py"
python3 -IB "$CHECKS/compare_closed.py"
RUST_TEST_THREADS=3 python3 -B "$PROOF/verify.py" --failed-archive-only
python3 -IB "$CHECKS209/compare_originals.py" compare
python3 -B "$PROOF/verify.py" --build-administration
python3 -B "$PROOF/verify_connected.py" --build-foreground
RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"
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
rustfmt --edition 2024 --check --config skip_children=true experiments/task153-broker/src/service_upgrade.rs
git diff --check
```

| Private record | SHA-256 |
|---|---|
| `210-red.log` | `0a7935692abc029c3cb77b00970fb6c6d627fe8b668a37a70d2a619e1ab0c0a9` |
| `210-run-a.log` | `fa3d89780d2bcaefb909a7c90327bdbab48ab15f7e208360facba3dbe4d3bbb7` |
| `210-run-b.log` | `ddc63ac1f33ef4265a922ce9923ebe2a64a0c41b032d455ece7dffe5b3059ad8` |
| `210-run-e.log` | `56e279086156b1529460ff996909aed3e909d3c121bbf029fbc9cae8635afc22` |
| `210-project-b.log` | `adf8870ca57964b3b8b10f9d80215c55ee25d0bee0337eac7448785ee80da5bc` |
| `210-packaging-a.log` | `ddcb7def51ed6170b9b23cf0048fd1b92f131ddccf1f48bb28acfc436c8db909` |
| `210-old-administration-a.log` | `a67f8f82894be911de95bebf916789b22ba318d22af3c5adcc74e781a30d78f9` |
| `210-offline-a.log` | `a979c78c9a68010e1f9b6c0a0a1c04b7e4014d312b5fa617bbb8067783156df8` |
| `observed_names.py` | `73ccab53b52f1a47ae61e07eafbd11a3d2cbac40bc4d08b83c524d1626e79f16` |
| `observed_names.log` | `25d73a2281231b3343cd81691d52c1d7650b66f582c474bbcc61ecbf2837d470` |
| `observed_prior.py` | `9028ef37e261bd3e8a03557912bbc878fdb13b19cd0eaea1120af562aebfe98b` |
| `observed_prior.log` | `9798f71b299a2573ffcc7c27678255111291ffe216e8ea5e044b71871d8eb500` |
| `compare_closed.py` | `fba3fd267d8891dfe32a6afedd4a0f1f6dbaa51aba7229c55084df85b619ded6` |
| `reconstructed.log` | `ccf49b9cf942b560b71b2563ddc8bde5cdefa6226787b62fe677aa803a110b48` |
| `209-retained-c.log` | `971b5b028e65e25e1e888e08e7bc02a8c81a6b4b650395200d634caa0f74889a` |
| `210-foreground-a.log` | `0647531e3bcb6cd1ed90b81f3d836fca1e5d820b94c768cef0aa08c68aa3567b` |

**NOT RUN** on a protected store. No protected contents were opened,
no actual listener was probed, and neither process exclusion nor
installation was tested with administrator privileges. The process
and installed image observations in the fixtures are synthetic.
Hardware, a new connection and a new authorization remain outside
this proof. Keep Task-027 blocked pending the separate owner steps.
