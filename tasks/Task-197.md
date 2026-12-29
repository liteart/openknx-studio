# Task-197: Build and identify the foreground replacement tools from a pinned export

| Field | Value |
|---|---|
| Task ID | Task-197 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Unprivileged private macOS builds and independent inventory checks |

## Purpose and dependencies

[Task-165](Task-165.md), [Task-172](Task-172.md), [Task-176](Task-176.md), [Task-177](Task-177.md), [Task-191](Task-191.md), [Task-192](Task-192.md), [Task-194](Task-194.md), [Task-196](Task-196.md) are Done.
[Task-027](Task-027.md) needs matching executable identities for
the fixed host, the connection diagnostic, preparation and preview, and
the client that opens the review page and collects the journal over
the authenticated connection. The diagnostic-only
candidate from Task-177 cannot run a device review. Temporary test
outputs have no approved identity for installation.
Read [AGENTS.md](../AGENTS.md), [the host contract](../docs/POC-C-DOWNLOAD-PLAN.md#one-use-foreground-host),
[the earlier candidate](../docs/POC-C-DOWNLOAD-PLAN.md#check-only-candidate-on-macos)
and [the delivery contract](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account).

## Acceptance criteria

- [x] AC-001. Use the existing connected source assembly with a dedicated
  offline build path. Pin the editor commit and tree, exported local fork,
  lock, features and toolchain. Check the normal dependency graph. Exclude
  the simulator, live inputs, tests and unsupported targets from this build.
- [x] AC-002. Stage exactly the four required arm64 executables under a
  fresh private name with ad-hoc runtime signatures. Verify their code
  identities, digests and system library linkage. Bind the inputs and
  the private build log to a bounded canonical inventory. Reopen the
  entire set against an independently retained inventory digest.
- [x] AC-003. Reject bad modes, untrusted metadata, substituted or
  missing members, stale inventory, links, unexpected files and
  collisions. Exercise the checks on an actual new local build and
  disposable altered copies. Preserve the Task-177 checker.

## Required checks

Test build selection and graph refusals, validate a fresh candidate twice
and test rejection on altered copies. Run the existing candidate tests,
connected proof and applicable repository checks. Record exact source and
output identities. No installed endpoint, system directory changes,
passkey, device input, real service or hardware operation is in scope.
An identified local build confers no approval.

## Completion record

### Technical acceptance · 2026-12-29

Build source `0c4f4b13fd46f06e66ca767ee6a8e393886f0312`, editor tree
`8083bc36a8970161b2895dda4e23f08a23bbf79a`, stager and inventory tests
`0586739ac496a37253267fd3e1ff48f64019f2fd`. macOS 27.2.1 arm64, Rust and Cargo 1.99.1,
Python 3.14.6. Independent static review reported no material finding.
See [the build procedure](../docs/POC-C-DOWNLOAD-PLAN.md#building-only-the-foreground-commands)
and [the inventory contract](../docs/POC-C-DOWNLOAD-PLAN.md#local-foreground-candidate).

The original CLI refused the build flag. An initial attempt to infer
the build graph from the unified metadata returned 229 package pairs.
An independent `cargo tree --offline --locked --target aarch64-apple-darwin --edges normal,build --prefix depth --charset ascii --color never -f '{p}|{f}'`
check found 208. The final recipe requires the normalized latter graph,
including the fork's `dpt` and `experimental-management-writes` features.
Neither the simulator nor the software authenticator was selected.

| Input | Pin |
|---|---|
| Local fork | `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` |
| Fork tree | `a7466a8e87d5c1abfce986d05bb22acb98135157` |
| exacl | `18275aa1a82aae9a786b108b0db0992a4d06e6e2` |
| exacl tree | `8a283b273ca09aa8b1b0eac9dbfc71a94895c1b6` |
| Combined lock SHA-256 | `ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07` |
| Normal and build tree SHA-256 | `9899284afbd236a8f65905d8cbe26437247d55de5dc6a05b71963dba9d8543f0` |

The private directory `private/evidence/task197-foreground-first`
contains the six required files only. Its canonical inventory SHA-256,
retained from staging, is
`e6a1a6879470d980fa55c4104674823f0b4cd87a6c6e684a5f9628549cb02801`.
Its build log SHA-256 is
`a93e2465c2693f4bf04b000253623ef31d890e9f440c737f52c13ce05178a137`.
The inventory also includes the separate linker output digests.

| Build target | Signed SHA-256 | CDHash |
|---|---|---|
| `task176-prepare-review` | `fc3c9525262f8af2288aa7dddfc546dbfb2f6702bbd32b2fa939b50cefd759c3` | `3b25d62867fd8ad6774b9f88d54f0baa81c55950` |
| `task192-replacement-host` | `ffca1699df4696d044f70549d4a5ad7ded5a1a9436c65af0ffd85e3a9e4e81aa` | `bbe6fee4c1cb62c3c03d7818a70c1cb6fcc932b2` |
| `task194-collect-review` | `d2374bc9f3a5acc1fb713237e36ca4e5d1fddc3f57253e1eb917019706974c59` | `d285aaaee4b40ea62fc2070a2ec3ed8e32203be3` |
| `task196-replacement-session` | `d0a1b5eb0352863bbd871fdba5f16cc942633bda8ac5f09f271b254c517923c3` | `0cbd906422c63ea94bdca70b15993e65ba40b209` |

Run from the repository root with `PROOF=experiments/task166-download-review`
and the private inputs described above. `digest` denotes the retained
inventory SHA-256. Use a fresh name when rebuilding. The local approval
flag remained false. Results count overlapping tests.

| Command | Observed result |
|---|---|
| `env -u KNXPROD_GLASS_LITE_FIXTURE -u PLAN_SIM -u PLAN_SIM_EXTENDED -u TASK027_PROPERTY_SOURCE python3 -EsB "$PROOF/verify_connected.py" --build-foreground` | PASS build and Clippy with no peer or product |
| `RUST_TEST_THREADS=5 python3 -B "$PROOF/verify_connected.py"` | PASS 134 plus 3, 7 and 9 supporting tests, signal harness and 11 command refusals using the [same fixtures](Task-196.md#technical-acceptance--2026-12-29) |
| `python3 -IB "$PROOF/test_foreground_candidate.py"`, `python3 -IB "$PROOF/test_foreground_build.py"`, `python3 -IB "$PROOF/test_checker_candidate.py"` | PASS 5 each |
| `python3 -IB "$PROOF/foreground_candidate.py" --stage-foreground first` | PASS fresh private export, build, signing and verification |
| `python3 -IB "$PROOF/foreground_candidate.py" --check-foreground first "$digest"` | PASS on repeated independent opens |
| `python3 -IB "$PROOF/test_foreground_candidate.py" --with-candidate first "$digest"` | PASS 28 altered cases, then 29 including an unexpected extended attribute, and clean reopen checks |
| `python3 -IB "$PLAN_BUILD/trial197b_preview.py" first "$digest"` | PASS on the private Task-027 draft as described below |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58, one archived case run separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and both repository checks |
| `rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs`, `ruff check "$PROOF"/{foreground_candidate,test_foreground_candidate,foreground_build,test_foreground_build,verify,verify_connected}.py`, `ruff format --check "$PROOF"/{foreground_candidate,test_foreground_candidate,foreground_build,test_foreground_build}.py` | PASS after removing an unused test import |

An extra CLI exercise rejected name reuse, a stale digest, an unrelated
mode and an escaping name. Each signed binary refused
`--invalid-foreground-check` with exit 1 and no file creation.
The initial minimal environment omitted `TMPDIR`. The resulting
architecture check failed closed. Keeping that standard variable
restored clean tool output. No architecture or signature check changed.

The private trial used the historical 13 sections and 868 bytes,
[Task-191 inputs](Task-191.md) and synthetic routes. The signed
preparation command produced exact expected files and a preview with
the same 54 steps, effects, recovery, expiry and content policy.
The first private driver shadowed a command variable with a function
and failed its last subprocess invocation. The corrected full rerun
verified the signed inventory both before and after. The two private
driver hashes are recorded in `197-private-script-b.log` and the
corrected result in `197-preview-b.log`. No physical selection or
household file is included here.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `197-red.log` | `f4ed7b16cfbaf212fbede3ceaade1c82ea836a6b0bc1872f325357427e7aeed9` |
| `197-first-graph.log` | `48694cc63869dc53d27472794ec9b3668de1628276263a7c6c638c9f0fe4c4fc` |
| `197-audit-tree.log` | `319c108695fc3941b32fd8372f35c9a7694845341272bcd7bd53114c5de60269` |
| `197-tree.log` | `aa75be57e95c3a8f250a70a8996929e721d802b033336c0da99e521307e0ffc4` |
| `197-build.log` | `13abd194d25bc883d73040d103dc4d1c90df987a83ebdc85be944e53440ba8a8` |
| `197-connected.log` | `8dda5b456aa7413bb103e148a21578db7493035f1aa2703cb4524ce1d9099e8a` |
| `197-root.log` | `56dca7d158a7f1fd27a53f370242a9c9f71233785f3c73da2a1cfb31a4f2dd6c` |
| `197-stager-test.log` | `62c3a8332da9e485102f518ec2fedc959855763a9ab629a56319e7f8840f77a8` |
| `197-stage-first.log` | `62a8a8c0cfb62aea73ede8f109b754f0800400157040aff8efe3324ccccd4f1d` |
| `197-reopen.log` | `c80f01792aa60a62f28e76ffe09ca435ef606afc7708d0fc646857128f89f03d` |
| `197-rejections.log` | `7ed39c146d1e3fde8a84f4aa51de40eea5320cae43c7d522ca736625b363a9f9` |
| `197-checks-final.log` | `c20298a17607ea929e116dc1db0af28949cd802a2d2043560c63dbc2e744f47a` |
| `197-cli.log` | `2551b10fb60c848fdedb91f77f02d03d5e68747566591040051579ddd9ece724` |
| `197-cli-tmp.log` | `8891ee6f7fbfd1a4db190627c6fa7b2c3773799817df0340a85e3ed31259da9b` |
| `197-private-script-b.log` | `ce25fe712aa8d1425dfdb6382de72db498e99e77aa00791cb420f449a1c2556a` |
| `197-preview.log` | `355ed3578ba707e68687fb861b0f11f4f8b17a71c509e88f315698561eb56b80` |
| `197-preview-b.log` | `13bfcc8538b2702bd826a282461d7a71095af078bf9b0018a3c0a4cd6ec7dfab` |

The signatures identify these local bytes only. Installation, store
publication, cross-account qualification, handling an existing endpoint,
live passkey, device I/O, physical effects and recovery were NOT RUN.
