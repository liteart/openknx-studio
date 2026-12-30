# Task-215: Package the separate preservation helper for the expired successful review

| Field | Value |
|---|---|
| Task ID | Task-215 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged macOS build and package inspection |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-197](Task-197.md),
[Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md),
[Task-209](Task-209.md), [Task-210](Task-210.md), [Task-211](Task-211.md),
[Task-213](Task-213.md) and [Task-214](Task-214.md) are Done.
The [checked review](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-successful-diagnostic-and-unused-selection)
needs its own additive helper. The existing installed commands and
both previous package candidates must remain unchanged. Follow
[AGENTS.md](../AGENTS.md), the [package procedure](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-package-for-a-failed-diagnostic)
and the [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

## Acceptance criteria

- [x] AC-001. Add one exact preflight selection for
  `/Library/PrivilegedHelperTools/org.openknxstudio.replacement-checked`.
  Verify the protected parents and refuse any existing destination.
  Select only the offline Task-214 helper and a read-only preflight.
  Require the reviewed source revision, tree, compiler, Cargo lock,
  dependencies and features. Preserve the other build selections.
- [x] AC-002. Build a new private arm64 macOS candidate with one
  additive component and its fixed preinstall and preflight. Require
  unique output, an exact inventory and an independent package
  digest. Exclude the product, incident files, credentials, other
  helpers, services, network and postinstall actions.
- [x] AC-003. Reopen against an independently retained inventory pin.
  Check install policy, raw and expanded contents, code identities,
  linked libraries, ownership and permissions. Independently inspect
  the real package, reopen the earlier candidates, test altered
  copies, and record commands, commits, limitations and hashes.

## Tests and limits

Exercise malformed, mixed and extended arguments, output reuse,
wrong profile and graph, path and inventory changes, file aliases
and substitutions. Run the relevant broker, packaging, proof and
repository checks. Require independent review before handoff.

Only prepare, inspect and test a candidate as the ordinary account.
No installation, real store access, administrative operation, service,
credential, endpoint or device action. Human approval and installation
are separate from authorization to archive anything. Task-027 and
its phase gate still require their own evidence.

## Completion record

### Technical acceptance · 2026-12-30

PASS for the local, unprivileged package candidate on macOS 27.2.1 arm64
with Rust/Cargo 1.99.1 and Python 3.14.6. The pinned source revision is
`91ea46b039b4aea29a14f710ca74030ce658c988`, tree
`56a9150842de62edb405d1e628167f2fc0c2bb18`. The package
builder and contents checks are in `055e4db`. The offline combined
Cargo.lock SHA-256 is
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.
The checked graph reproduced
`e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.

- AC-001 PASS. The exact `--replacement-checked` preflight refused
  occupied and aliased disposable destinations and all malformed or
  combined selections. Nine Rust preflight tests and 15 Python build
  profile tests passed. The real parent metadata was observed under the
  ordinary account. The sole new destination was absent at that
  observation. The checked build selected the Task-214 command and
  preflight alone. It did not change the older profiles.
- AC-002 PASS. The fresh candidate `first` contains one helper,
  one preflight and its fixed preinstall. The private inventory
  SHA-256 is
  `d6a7fe83a1c6a2806d826b9168690e9d51116ce7cc8192589ca0856f2c9bf047`.
  The 2.7 MiB installer SHA-256 is
  `c97810c592663099944801e7ee2de2ca9634ad926ecc3cd28888bf85b95d3510`.
  The build log SHA-256 is
  `a554b34a8d80dd323e3b09c87b68968d912401967ff133411bbd3fe073904550`.
  The installer was created without a developer signature and was
  not opened for installation.
- AC-003 PASS. Reopening with the independently retained inventory
  digest reproduced the exact package, compiled source identities,
  expected install location, XML, BOM, raw and expanded archives,
  scripts, file permissions and program hashes. Four content and
  five package tests passed. Fourteen modified package copies were
  rejected. Native `xar`, `pkgutil --expand-full`,
  `codesign --verify --strict` and `otool -L` checks passed.
  The two arm64 programs have ad-hoc hardened-runtime signatures
  without team identifiers or entitlements. The installer reports
  no signature. Its linked libraries are Security, CoreFoundation,
  libiconv and libSystem. An independent static review found no
  material binding or side-effect defect and identified two stale
  test headings, which were corrected and retested.

The historical Task-200 and Task-211 packages retained their original
bytes, inventories and build records. Their original installation
checkers refused the later macOS last-used metadata, as documented
in Task-211. A separate read-only comparison verified their pinned
raw and expanded content without altering those attributes.

A first full broker run in the sandbox failed because the OS denied
temporary Unix socket creation. The ordinary-account retry reached
the 360-second test limit after 84 passing cases and no test failure.
With eight test workers, the final run passed 117 existing cases,
seven expired-pair cases, 15 checked-preservation cases and one
browser argument case. The exact 140 test names match the accepted
Task-214 run, sorted names SHA-256
`5d055ac83bfcc15aa18f1994798b8e0533531ac2329756fe4499e37968970af3`.
The workspace tests, Clippy, format and 34 script tests passed.

The package candidate, inspection and tests used an ordinary account.
No installation, protected store change, service execution, credential
use, endpoint access or hardware write was run. Real installation and
archive execution require separate owner approval and verification.
Task-027 remains open.

#### Reproduction and evidence

From the editor root with the pinned local Rust and offline package
environment described in [Task-211](Task-211.md#checks-and-records).
The candidate is under the private
`private/evidence/task215-checked-first` directory. The comparison
logs are under the private
`private/evidence/task027-download-20261229/checked-package-215`
directory.

```sh
python3 -B experiments/task166-download-review/test_foreground_build.py
cargo test --locked --offline --manifest-path experiments/task153-broker/Cargo.toml --bin task153-install-preflight
python3 -B experiments/task166-download-review/verify.py --build-checked
python3 -IB experiments/task166-download-review/test_checked_contents.py
python3 -IB experiments/task166-download-review/test_checked_package.py
python3 -IB experiments/task166-download-review/checked_package.py --stage-checked first
python3 -IB experiments/task166-download-review/checked_package.py --check-checked first d6a7fe83a1c6a2806d826b9168690e9d51116ce7cc8192589ca0856f2c9bf047
python3 -IB experiments/task166-download-review/test_checked_package.py --with-candidate first d6a7fe83a1c6a2806d826b9168690e9d51116ce7cc8192589ca0856f2c9bf047
RUST_TEST_THREADS=8 python3 -B experiments/task166-download-review/verify.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
```

| Private result | SHA-256 |
|---|---|
| Build profile checks | `cb879f4b553465f01e4cc6fc8987be7e341a6cb43e72e60c09be5a04dde83869` |
| Workspace checks | `d52c88b398a8c8af1a22b4db0fbf98f3cefb1465dbacac0ab55d9e0ea77f7a53` |
| Final broker run | `e03ddf1954a7e52742d3c5cd16ef085c655d374d8b6fcfffb5fb2d4f9959e7a5` |
| Independent native inspection | `d7d25b9e61152051a96260a4256eddd2a63e8f651ecf656d76ba1c4f914a9af6` |
| Historical package comparison | `74bcf07b0ba065828bdd081ff83f9ae4d147ead23c7355fb580ac46287e718dc` |
| Inventory | `d6a7fe83a1c6a2806d826b9168690e9d51116ce7cc8192589ca0856f2c9bf047` |
| Installer | `c97810c592663099944801e7ee2de2ca9634ad926ecc3cd28888bf85b95d3510` |
