# Task-211: Build and verify one additive package for the expired failure archive

| Field | Value |
|---|---|
| Task ID | Task-211 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged build, package and independent inspection |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md), [Task-200](Task-200.md), [Task-209](Task-209.md), [Task-210](Task-210.md) are Done.
[Task-027](Task-027.md) needs the one offline preservation command
for the [expired failure](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-the-expired-failed-connection-attempt).
The three helpers supplied by [the previous package](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-and-reopen-the-local-installation-package)
must stay unchanged. Follow [AGENTS.md](../AGENTS.md) and the
[installation policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
This task covers a private candidate for human review only.

## Acceptance criteria

- [x] AC-001. Add one preflight selection for the sole new destination
  `/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire`.
  Require the established parent protections and refuse any existing
  leaf. Build only the offline preservation command and read-only
  preflight from a pinned source tree, dependency graph and toolchain.
  Keep the connected and original administration builds separate.
- [x] AC-002. Produce a fresh private local package and inventory.
  Include only this helper, the exact preinstall and its checker.
  No other helper, daemon, launch, postinstall, private fixture,
  credential, incident record or device operation is part of the
  package. Keep prior tools and output intact.
- [x] AC-003. Reopen the package using an independently retained
  digest. Verify component policy, installation location, ownership,
  modes, raw archive contents, expanded bytes, signatures, architecture
  and linked libraries. Keep the package, build and executable digests
  and explicit limitations for owner review.

## Required tests and limits

Exercise rejected arguments and destination conflicts, build-mode
exclusion, altered graph and command selections, output collisions,
malformed or changed package contents and inventory. Verify a real
disposable package on arm64 macOS and independently inspect the result.
Check the previous installation candidate against its original pins.
Run applicable broker, packaging, proof and project regressions.
Record commands, source commits, hashes, test outcomes and review.

Do not install or run a privileged action, change the original
deployment, probe a real endpoint or access a device. The owner
opens an approved candidate and handles OS authentication separately.
Archive execution, fresh placement and any physical action each
remain subject to their own requirements. This task cannot change
the status of Task-027 or the phase gate.

## Completion record

### Technical acceptance · 2026-12-30

Local candidate on macOS 27.2.1 arm64, Python 3.14.6, Rust/Cargo
1.99.1. Build selection and preflight
`1f34b158731a448e62833d8ee8d596148d9f28f3`,
tree `1d87e66d18a868458a85a0351fa9e30556c2d9ca`.
Package preparation and verification `4ed1c855b5e47867c3d2358e71b626a6e0d5e060`.
[Reproduction and handoff](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-package-for-a-failed-diagnostic).
Independent reviews covered the build and package increments separately.
They found no material issue. Neither review grants installation
or execution authority.

- AC-001 PASS. The old preflight rejected the new selection. The
  original verifier rejected the build flag, and the new test first
  found no matching profile. Seven preflight tests and twelve build
  tests now pass. Both offline commands refused unprivileged use
  and rejected incorrect modes. At 07:49:08 UTC an ordinary account
  observed three protected parent directories with the expected
  modes, ownership and no listed ACL. The sole new leaf was absent.
  The two new targets excluded the connected host and used only
  `dpt` from offline knust `287bd5c94644688ac2eb93bf09f10a37bc509e0c`.
  The offline combined lock matched
  `68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`
  and the graph matched
  `e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb`.
  Original administration and foreground builds reproduced their
  [previous graphs](Task-210.md#technical-acceptance--2026-12-30).
  Git warned that system temporary-directory discovery fell back
  to the temporary path during export. The raw source, lock and
  graph checks passed.
- AC-002 PASS. The arm64 package contains one new helper and exactly
  two scripts, the read-only preflight and its fixed preinstall.
  The command selected no product, archived test writer, peer,
  service or other helper. The two ad-hoc code signatures use the
  hardened runtime. The installer is unsigned. Package creation,
  verification and all negative copies ran as the ordinary account.
- AC-003 PASS. A closing comparison reproduced the inventory from
  the independently supplied digest and rechecked the package.
  Four content and five staging tests passed. Fourteen altered or
  incomplete private copies were refused, including a hard link,
  wrong embedded identities, swapped roles, new installation location
  and false authorization. The original reopened after these checks.
  Independent inspection with `pkgutil --check-signature` returned
  exit 1 for the unsigned installer. `pkgutil --expand-full` passed.
  `xar -tf` and `lsbom -p fmug` confirmed the single component
  and the two BOM entries, directory 01755 and helper 0755, both
  UID and GID zero. The preinstall matched the substituted template.
  `codesign --verify --strict` passed for both arm64 executables.
  Neither displayed a team identifier or entitlement list. `otool -L`
  reported only Security, CoreFoundation, libiconv and libSystem.
  Both inventory and package digests matched before and after
  inspection. No member was executed during this inspection.

The private candidate uses name `first`. Keep the returned digests
outside its directory. The following are build and review identities
only.

| Item | SHA-256 |
|---|---|
| Inventory | `ba32c60e8abcda2f798cebbda1b121dc340a2d1e50da0eb32bc5b3d03712fd16` |
| Installer, 2,843,465 bytes | `38e1ef86a167c58225dd4e89b50c105c4d9a1b4d6b1c2b78fe7d1b1229981bbe` |
| Build log | `7ab0af425bcd88e2eb740e5bcd6391abce3bee25151673325448f5b070dc4a79` |

| Embedded program | Signed SHA-256 | CDHash |
|---|---|---|
| `org.openknxstudio.replacement-retire` | `fd4e12d0a4cec18cb0e1399035cf337fe7523e8c2275d003462299f3d097bec8` | `c908b476ba9d911874e767d433e4a656b2999c0d` |
| `preflight` | `dd490c9077d3dfb3b4b323471961ec9ddc30b6d4788dfa9bdf5d1366421f4828` | `5ab533bf098a0090c14cad5a36c300335898a7e5` |

### Prior package comparison

The original Task-200 command returned **REFUSED** for the
post-installation copy. The previous package now carries
`com.apple.lastuseddate#PS` in addition to `com.apple.provenance`.
The original checker permits the latter alone. No attribute was
removed and no acceptance policy changed. A separate private read-only
comparison required those exact two attributes, the original package
length and SHA-256, inventory and build log, and the independent
Task-197 foreground inventory. It expanded the original with
`pkgutil --expand-full` for inspection. The distribution, component,
BOM, preinstall, four program identities and three installed helper
byte comparisons passed. The final inventories and metadata still
matched. This comparison concerns historical bytes only. It does
not requalify the old package for installation.

### Checks and records

The broker suite passed 131 tests. The offline proof passed 117 plus
one browser argument test and 56 command refusals. Browser suites
passed 9 and 73 tests. Previous candidate, component and build checks
passed. The workspace passed 58 tests and the explicitly selected
transcript. All 34 project script tests passed. Formatting, Clippy,
Ruff, diff and planning checks passed.

Use the repository root, `M=experiments/task153-broker/Cargo.toml`,
`PROOF=experiments/task166-download-review`, the
[offline proof inputs](Task-210.md#technical-acceptance--2026-12-30)
and `D211` for the private verification directory. The package
builder itself requires no private device or product files.

```sh
cargo test --locked --offline --manifest-path "$M" --bin task153-install-preflight
cargo clippy --locked --offline --manifest-path "$M" --bin task153-install-preflight --tests -- -D warnings
cargo fmt --manifest-path "$M" --all -- --check
python3 -IB "$PROOF/test_foreground_build.py"
(
unset KNXPROD_GLASS_LITE_FIXTURE KNXPROD_GLASS_FIXTURE KNXPROD_FIXTURE GLASS_LITE_REFERENCE_DIR PLAN_FORK PLAN_SIM PLAN_SIM_EXTENDED TASK027_PROPERTY_SOURCE
python3 -B "$PROOF/verify.py" --build-retirement
)
python3 -B "$PROOF/verify.py" --build-administration
python3 -B "$PROOF/verify_connected.py" --build-foreground
cargo clippy --locked --offline --manifest-path "$M" --all-targets -- -D warnings
RUST_TEST_THREADS=4 cargo test --locked --offline --manifest-path "$M"
node --test experiments/task153-broker/browser_test.mjs
node --test "$PROOF/review_test.mjs"
python3 -B "$PROOF/test_checker_candidate.py"
python3 -B "$PROOF/test_foreground_build.py"
python3 -IB "$PROOF/test_administration_contents.py"
python3 -IB "$PROOF/test_administration_package.py"
python3 -IB "$PROOF/test_foreground_candidate.py"
RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"
python3 -IB "$D211/compare_prior.py"
python3 -IB "$D211/inspect_parent.py"
python3 -IB "$PROOF/test_retirement_contents.py"
python3 -IB "$PROOF/test_retirement_package.py"
ruff check "$PROOF"/{retirement_contents,retirement_package,test_retirement_contents,test_retirement_package}.py
ruff format --check "$PROOF"/{retirement_contents,retirement_package,test_retirement_contents,test_retirement_package}.py
# Once in the original unused directory. Choose a new name for a new build.
python3 -IB "$PROOF/retirement_package.py" --stage-retirement first
inventory_pin=ba32c60e8abcda2f798cebbda1b121dc340a2d1e50da0eb32bc5b3d03712fd16
python3 -IB "$PROOF/retirement_package.py" --check-retirement first "$inventory_pin"
python3 -IB "$PROOF/test_retirement_package.py" --with-candidate first "$inventory_pin"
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

The original post-installation copy returned exit 1 as recorded above.

```sh
python3 -IB "$PROOF/administration_package.py" --check-administration first first e6a1a6879470d980fa55c4104674823f0b4cd87a6c6e684a5f9628549cb02801 5d61e0c5475e091beeb718580a51035b663fd110598929c41552acdb7723c711
```

| Private record | SHA-256 |
|---|---|
| `211-red-preflight.log` | `952061fa57d79606f2629be9dda355b37964780e3fe1439a2fbaf0fe56689f28` |
| `211-red-mode.log` | `83b554ea1b5a8081db882d3277ce8c8c0ccc21d594dc2da4bac8bb33a50aea7b` |
| `211-red-build.log` | `52844bfa01f4abb19f58018fada8cff4904a8c496ea33695f644dbc388e07a26` |
| `211-build-a.log` | `3be6b0228715ae371729e9648c60efebb9ab110c79a1aac88af3350277395c90` |
| `211-preflight-a.log` | `ce934b3f02e7cadf5ad8053a1f71fee7ebb993b63bfa038608836be68695d99a` |
| `211-retirement-build-a.log` | `629124f3eb394d0e67272aaf3550b05af3e5edb071a81bb4f09813b590ad25b7` |
| `211-binaries-a.log` | `f27c0ea0279ce11f0ac78a5ffb3023cdd76b9b9ab3e99dd313416137d96bf41f` |
| `211-existing-builds-a.log` | `17cca89e577fc74c56673382a0c3778084b49550a28784236fbaa1637cccbbd6` |
| `211-previous-tests-a.log` | `12c899ef76bc8b46b544ac16f407b06defc40a53a72b964457ee263c8169e113` |
| `211-broker-a.log` | `123db007a498af55a52c825a81c4f30604961df4114ebcfbcc2f8871d7210f49` |
| `211-proof-a.log` | `f11962f16843c44d9b72cf7c6cfeba349aa4d43819e2ffc3757412214d46ee09` |
| `211-parent-a.log` | `f986a44554f10af940c0dad05c223afb98cbe3bd4c86939d4c23f39600c60b5a` |
| `inspect_parent.py` | `3677778e50d7aaa59601b18238b987609fc019e83e9099bc0f9125250a0ce087` |
| `211-prior-check-a.log` | `9a024ab47042af2be282f88aaecb2a478a2e255dc2ac48621d74eb20fe2a0dd3` |
| `211-prior-diagnosis.log` | `f8ba0b8511362854b3306d85ea6960ccb70b7427baf551beff0860016f8b6e19` |
| `211-prior-content-a.log` | `7c084928b62cdbb2918daa3ab40e9bcaaa79300f7d727f4b7b57cc1f8108b3fd` |
| `compare_prior.py` | `5a305ce064ab2205e3949f65811bcaddcca84bf221c11e412c9753b0b85be31c` |
| `211-red-contents.log` | `e1c5e1b2db0bf6297b0022a8e2ef2f4ce7405fc3618ecff8e5e57610a48ce880` |
| `211-candidate-tests-a.log` | `b78517797248b0829c1cbd557c18a27481ac7a99e0f9ea758e7ed359707d3f7c` |
| `211-project-b.log` | `9f345dda3fe2d3cb835d9f7d1cdcfb7441b16fc7baa2b9cd1d035018b5e34a16` |
| `211-stage-first.log` | `581c968a2030c4ad6d309e29bae3da4adfeb419f4066d8da185e06f5df14594b` |
| `211-reopen-a.log` | `84843001f6d2978814422d5857534fe7dd3b66e45ae15b0709f3ee68af4340ca` |
| `211-handoff-a.log` | `b4c58002d730e0981ca6cee14430a4c513c5a58611ebda8a64ec534b50d3c81d` |
| `independent-binary-identities.log` | `3bfb470c8e023c3f501f5ae8cdb30f54b5aac966cedb22a7ebcc9dfb9c76f776` |
| `independent-bom-metadata.log` | `a2719494564310ad71dbacfab5eb120d901a7408db23c6c77c4ee9e7e213b767` |
| `independent-bom.log` | `e13208734f7a64b6e0fbc76aaa243998fc80dcd73111dfd870a53589f16558ed` |
| `independent-component-refs.log` | `188a2101e8bd825f4e271b85225c8912cecd23a075c8f23443f9dc7675f1ef3a` |
| `independent-expanded-modes.log` | `b08e7d9f106b285198617a996727a752fa5cf6f8fe966b3d61de17f002ba80b5` |
| `independent-packageinfo.log` | `622385a9caa7e6b9d56e765fc1e022232198ad9b720521c2bfc43c40455ab740` |
| `independent-raw-archive.log` | `23c5ea9452766c70b561dc4fe69973c5166532e0a91471c6efcd8e08503756bb` |
| `independent-summary.log` | `bd050763c465729af2b6072375b4e625073f27bf6aef12b9398f38dc9d7f7cb8` |
| `independent-system-tools.log` | `c3a112c91dd1be38e0512866a4c1e9087b42b5781571728d1c859d973df74e94` |

**NOT RUN** under this task. No installer was opened, no privileged preflight or archive action ran and no service, socket, device or passkey was used. The package and all original inputs remain private. Keep Task-027 blocked until the owner steps and hardware evidence are complete.
