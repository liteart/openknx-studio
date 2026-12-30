# Task-208: Compare a switch observation selection with a released device readback

| Field | Value |
|---|---|
| Task ID | Task-208 |
| Status | Done |
| Stage / required gate | PoC / none |
| Component / Git project | knx-editor / poc/product-download functional test |
| Requirement references | [R-010, R-022, R-023, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-173](Task-173.md),
[Task-174](Task-174.md), [Task-179](Task-179.md), [Task-180](Task-180.md),
[Task-182](Task-182.md), [Task-189](Task-189.md) and [Task-193](Task-193.md)
are Done. [Task-027](Task-027.md) DR-004 and AC-002 need evidence
from the same selected switch. The [passive observer](../docs/POC-C-DOWNLOAD-PLAN.md#passive-observation-command)
checks one selection in isolation. It can accept a different but valid
group, source or gateway without the [independent device After](../docs/POC-C-DOWNLOAD-PLAN.md#independent-device-after-selection).
Offer a separate offline consistency check for that handoff. Follow
[AGENTS.md](../AGENTS.md) and the [functional observation contract](../docs/POC-C-DOWNLOAD-PLAN.md#functional-switch-observation).

## Acceptance criteria

- [x] AC-001. Add one explicit offline observer command
  `--check-observation-link` with the observation input SHA-256 and
  the independently released readback SHA-256. Check all three fixed
  private files, their bounds, both references, the two complete
  readback lines and their common selection digest. Require a schema 4
  device After, successful image comparison and all 13 confirmed
  sections. Reject incomplete, inconsistent or ambiguous evidence.
- [x] AC-002. Match the gateway, target individual address and selected
  group to the proposed command source and group. Preserve the existing
  observation policy, its fresh window and the historical reader's
  separate clock. Give no credit for current routing, source
  authentication, provenance, device function or physical effect.
  Keep the existing two commands and their argument limits unchanged.
  The new check must never open a tunnel or create a receipt.
- [x] AC-003. Test the exported command with synthetic linked evidence
  and repinned substitutions, including source, group, gateway, report,
  image, closure and clock mismatches. Cover prior modes, wrong pins,
  duplicate keys, incomplete or extra records and unsafe files. Repeat
  the existing owned loopback tests and repository checks.

## Constraints

Use the Task-173 fork and existing observer dependencies. Keep the
independent reader, writer, protocol fork and protected installation
unchanged. The consumer checks consistency using a trusted release
reference. It cannot issue the reference or replace a successful
reader run. No live device access, approval, key or real writer
evidence is involved in this experiment.

## Completion record

PASS for the offline comparison on 2026-12-30. Editor
`167ad5e38d0eb9d28dc86648111afb7635723b63`, based on
`18fa0a1d41cec590e4f7611c85320871abe4087f`. Independent
source review compared the selection and output with the current
reader, writer timing checks and section schedule. All six files
matched the reviewed copies on integration.

- Initial observation. The preceding observer (SHA-256
  `c5fe7fc1a6bdedf753aa629801028357a8f00768c55f22076aef91e406b50880`)
  accepted a base input and four separately pinned alternatives with
  a changed gateway, command source, group or readback reference.
  None required a readback file. The first positive comparison test
  failed on that binary. Its standalone check is still supported.
- AC-001 PASS. [The comparison](../docs/POC-C-DOWNLOAD-PLAN.md#compare-the-switch-selection-with-the-released-after-report)
  checks the observation reference, the independent release and the
  complete report. It matches both compact lines against the exact
  selection, shared scope, confirmed closures and image evidence.
  A second read of all three files must still agree.
- AC-002 PASS. A completed reading may predate the new observation
  window. The check uses the original read deadline and requires a
  fresh observation budget. It rejects a mismatched gateway, command
  source or group and returns before the network runtime or report
  creation. Both existing modes retain their original arguments.
- AC-003 PASS. The observer passed 22 Rust tests and 32 offline
  command cases. Two synthetic selections with opposite starting
  states passed. The 30 refusals include a coherent change to both
  scopes while retaining the earlier release, torn and extra lines,
  changed selection, duplicate keys, unconfirmed closure, missing
  file, links and incorrect permissions. No receipt was created.
  The first local peer invocation passed the unit tests, then the
  sandbox denied all three socket binds. The separately authorized
  IPv4 loopback run passed all three peer cases including cancellation,
  missing closure, feedback conflicts and refusal to reuse a report.

## Reproduction

Use macOS 27.2.1 (26B131) arm64, Rust 1.99.1, Python 3.14.6,
Ruff 0.15.0 and the provisioned offline Cargo cache. Follow the
[passive observer setup](../docs/POC-C-DOWNLOAD-PLAN.md#passive-observation-command)
for `OBS_FORK` at `7c444cb48a1960e967adb744180db5b35d0ea2ee`.
Only the `dpt` feature was enabled. The generated observer lock
retained SHA-256 `11b89d1b57eace8609456c1ef4fc6ce8156be8ca4e7ed2a649b500c50dfc81e4`.
No fork or dependency change was needed. The
[independent reader regression](../docs/POC-C-DOWNLOAD-PLAN.md#independent-command-and-inputs)
uses `PLAN_FORK` at `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`,
the registered Glass Lite archive with SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`
and the stock `PLAN_SIM` input manifest digest
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`.

```sh
proof=poc/product-download/function-proof
rustfmt --edition 2024 --check --config skip_children=true "$proof"/{observer.rs,observer_tests.rs,observation_link.rs,observation_link_tests.rs}
ruff check "$proof"/{test_observation_link.py,observer_check.py,postcheck_check.py}
ruff format --line-length 100 --check "$proof"/{test_observation_link.py,observer_check.py}
python3 -IB "$proof/observer_check.py" --build-observer
python3 -IB "$proof/observer_check.py" --loopback
python3 -IB "$proof/verify.py" --loopback
python3 -IB "$proof/postcheck_check.py" --loopback
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
```

The retained observer export on main has SHA-256
`5c460235f764a6a6a3b6913ca91b5eb8cefd1dad36270fc13b22ae3637fa37d8`.
A separate invocation of `test_observation_link.py::verify` against
those exact bytes passed all 32 cases after code-signature, mode and
digest checks. The previous private standalone regression passed with
both initial states and 14 refusals. It used a historical mapping,
a synthetic endpoint and a synthetic readback reference.

The additional private check enumerated all 121 object members of
the two report lines, including the two scopes and all 13 sections.
It deleted each member once and changed its type once. It rehashed
the report and observation on every invocation. The exported command
refused all 242 mutations, accepted both unchanged controls and left
the directories unchanged. The private script
`test_report_fields.py` has SHA-256
`63e58dbf7d6d36f2e05f1e33d47eb294c84b7d2ea95b05301476fe0aa4e5330f`.
Run it with `python3 -IB private/evidence/task208-switch-link-20261230/test_report_fields.py`
from the root with that retained binary. Rebuilt binaries must be
separately identified.

The separate feedback assessment passed six unit and four local
peer tests. The reader passed 13 unit tests and 11 command tests with
the pinned local simulator and synthetic transcripts. The workspace
passed formatting, Clippy, 58 tests, the separately selected archived
transcript and 34 script tests. Project scope and whitespace checks passed.
Sandboxed Git and the compiler tools emitted warnings about the
temporary directory lookup. The builds completed.

## Limits

The trusted release must come from a successful independent reader
process. The comparison cannot authenticate that source, confirm
retirement, recheck the writer journal or establish current routing
and feedback. See [Task-027](Task-027.md) for the physical test.
Hardware, approval, protected installation changes and real observation
were NOT RUN for this task. There is no automatic transition to a live
command.

## Evidence

The private logs are in `private/evidence/task208-switch-link-20261230`.
The first two logs reproduce the prior behavior. The first build
preceded the stronger substitution test in `revised-export.log`.
The initial socket failure is in `loopback.log`. The working copy and
integrated reruns are in `loopback-local.log` and `mainpeer.log`.

| File | SHA-256 |
|---|---|
| `initial.log` | `1549c71522725915c5693b3955f6135855b2f4fa33e0d0a6da81b345e2090294` |
| `link-red.log` | `45116f63b153f110ebd063991cb2d0ccc761d563a6c35a049ff38ebafe1df172` |
| `first-build.log` | `a87ae78219058f8d570dd3130ab7c64ff1875d9c9515533488fc5a873d1e2e90` |
| `revised-export.log` | `011c2268e337ff676dc3f4bb5c6a877e6f624957cc2439558a17e0e6b07a564d` |
| `local.log` | `d2bf007007aaa7d6d170437c613845df817282263a3d6423a8f8b80f48c222b1` |
| `loopback.log` | `8b7576ec19a1a71681c59760bcfa57e84a9b3b915b18104b680571b77320b803` |
| `loopback-local.log` | `0ff442528e1aab2c2f4ee9063023f4f9a02965cd447fefdba4bb5b2a7935a581` |
| `mainbuild.log` | `aceec318a6a1651b2fe7317904bf280d3f15963f6886b5953efdbc34020d83bd` |
| `main-export.log` | `bec6406efe406cbfb0434d6f22c35d4aaddf0fc4553dfb0b16dcda0531b2e035` |
| `main-old.log` | `dfc8bc97f45a1f5f05190611423dbfa9ed69dbbca6d9541e3d0ce7098e1f4d73` |
| `export-fields.log` | `15c7ddc89598097ff1a0313fc80ab1aacc88a533109027c49ac1e9e40fdcf765` |
| `policy.log` | `f506cec0491f52c708b2a1f8046b95766081cb25fb0d64f639b5cc24a3b1c78f` |
| `mainpeer.log` | `b9469469ae0703659b8befab860359889b4cdc3784179e4b39e3a27611a89f73` |
| `reader-peer.log` | `a89a4b47b63614e2920a10484abfba26bf1f87008cfecc968bea8fac85ef5656` |
| `project.log` | `c86725fd1b80d246026d29988222788dd84265b26b45669fdd56bc109fb439ff` |
