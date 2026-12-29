# Task-200: Prepare an additive local installer for the three replacement commands

| Field | Value |
|---|---|
| Task ID | Task-200 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Build and expand an unprivileged macOS review package without installing it |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-177](Task-177.md), [Task-196](Task-196.md), [Task-197](Task-197.md), [Task-198](Task-198.md), [Task-199](Task-199.md) are Done.
[Task-027](Task-027.md) needs the identified foreground service at
its fixed path and two separate offline administrator commands.
The existing installer components target different names. Read
[AGENTS.md](../AGENTS.md), [the installation policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md),
[the foreground inventory](../docs/POC-C-DOWNLOAD-PLAN.md#local-foreground-candidate),
[placement](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store)
and [diagnostic preservation](../docs/POC-C-DOWNLOAD-PLAN.md#preserve-a-closed-diagnostic-endpoint).

## Acceptance criteria

- [x] AC-001. Restrict preflight to one new component with exactly
  three fixed, absent helper paths. Keep the existing parent directory
  checks, installed property service and prior package modes unchanged.
  Build the offline placement, preservation and preflight commands
  from a pinned source tree, toolchain, dependency inputs and normal
  build graph without a product, peer, credential or device run.
- [x] AC-002. Use a private fresh directory. Recheck all Task-197
  tools against the independently retained inventory. Preserve the
  foreground image and code identity byte for byte. Build a local
  package with the three new helper leaves, a read-only preinstall
  check and no other operation, daemon, automatic launch or user data.
- [x] AC-003. Independently reopen the exact package, verify its digest,
  distribution, component policy, ownership and modes, payload, scripts,
  architecture, code signatures and links against fixed expectations
  and retained pins. Report exact hashes and limits for a human review.
  Refuse altered or incomplete artifacts and never install anything.

## Required checks

Test preflight selections and conflicts, wrong build inputs, command
and graph mutations, output collision and altered inventory or package.
Produce a real disposable local package, inspect its expanded contents,
reopen it against the retained digest and compare the exact foreground
bytes before and after packaging. Run the existing package, broker,
offline and project checks. An administrator's installation, credential
entry, any installed action, real diagnostic and device test remain
separate and require owner coordination.

## Completion record

### Technical acceptance · 2026-12-29

Builder and preflight `8637fe9728e57cdfb09d5319b78784662c225c2d`
(tree `24f01bded243a7b37cd94d1510a0aac6946915e6`), package inspection
and tests `1f96bc958347f616c1edae6dade64cd5c0373863`. macOS 27.2.1 arm64, Python 3.14.6, Rust and
Cargo 1.99.1. Independent static review reported no material finding. The build and packaging increments
were reviewed separately. No maintainer sign-off or installation
is implied. See the [procedure and limits](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-and-reopen-the-local-installation-package).

- AC-001 passed. The original verifier rejected the new flag and
  the new preflight selection regression initially received
  `arguments_rejected`. After the change all five preflight tests
  passed, including 15 invalid selections and 12 disposable file,
  directory and link conflicts. A separate observation under an
  ordinary account at 21:14:49 UTC checked uid, gid, mode, ACLs
  and absence of the three targets. All were as expected at that
  instant. The actual installer preflight remains untested.
- AC-002 passed. The exported administration build selected
  `287bd5c94644688ac2eb93bf09f10a37bc509e0c` with `dpt` only.
  The combined lock digest was
  `68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`.
  The native graph digest was
  `e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb` (208 distinct
  package/version pairs). The connected foreground build retained
  its own original graph. The four Task-197 executables verified
  before and after packaging. Only the host was included.
- AC-003 passed. The product contains exactly one component, the
  three fixed helpers, the replacement preinstall and its checker.
  Reopening compared the XAR table, distribution and component
  policy, original gzip/odc entries, BOM, expanded files, Mach-O
  architecture, system libraries, strict signatures and retained
  identities. The raw directory mode and BOM agreed at 01755.
  The temporary expanded payload directory was 0755. Ten altered
  or incomplete copies were rejected. The original still verified.
  A separate comparison of the 9,268,115-byte product with
  `pkgutil --check-signature` (expected unsigned status 1),
  `pkgutil --expand-full`, `codesign --verify --strict`,
  `codesign --display --verbose=4 --entitlements -` and `otool -L`
  confirmed the four runtime identities. No entitlements were
  returned. Each listed four system libraries. A direct byte
  comparison confirmed the host. During Git export the sandboxed
  Git client warned of its system temporary-directory fallback.
  The raw blob identifiers, tree and all checked digests matched.

The private candidate uses `set_name=first` and `foreground=first`.
The foreground pin from [Task-197](Task-197.md) is
`e6a1a6879470d980fa55c4104674823f0b4cd87a6c6e684a5f9628549cb02801`.
The separate inventory digest is
`5d61e0c5475e091beeb718580a51035b663fd110598929c41552acdb7723c711`.
The local product SHA-256 is
`ac72c4f6a365b0d0fcb7adf8ec412dc21a753603715f26b719f0a0e0a1e9f8b1`.
The build log SHA-256 is
`3c9a284cf8df6f53aedf468d84b26cb0339aafa3cd026f397e884e15d11f6806`.

| Embedded name | Signed SHA-256 | CDHash |
|---|---|---|
| `org.openknxstudio.replacement` | `d0a1b5eb0352863bbd871fdba5f16cc942633bda8ac5f09f271b254c517923c3` | `0cbd906422c63ea94bdca70b15993e65ba40b209` |
| `org.openknxstudio.replacement-archive` | `8de5e119924b5799b569cbdf03d355af2ee10443501f3da4e200c479d8dc50ff` | `c90d050b8e1a4821cb26bfae06d298955249c16b` |
| `org.openknxstudio.replacement-place` | `cc08fffd3e0b0b38363878987c12b56e3489b1fc618cc7b56a200950d1f6f787` | `e50c277a25b02d79cd49e0f016fec7e042321215` |
| `preflight` | `967d824a587bf26f64e0447f291ad9725e28c201eaf9bcefb24f88505ccbc323` | `061048212621f61bfc41866b73a52fa1b7a26de5` |

Use `PROOF=experiments/task166-download-review`,
`M=experiments/task153-broker/Cargo.toml` and the [Task-199 proof
inputs](Task-199.md#technical-acceptance--2026-12-29) for the default
offline suite. The administration build needs no product file.
For the connected build comparison only, point `PLAN_FORK` at clean
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`. Keep standard temporary
directory settings for Apple tools. Use the two independently retained
inventory digests above as `foreground_pin` and `package_pin`.

| Command | Result |
|---|---|
| `python3 -EsB "$PROOF/verify.py" --build-administration`, `python3 -EsB "$PROOF/verify_connected.py" --build-foreground` | PASS separate builds and Clippy with no product, peer or tests executed |
| `python3 -IB "$PROOF/test_foreground_build.py"`, same for `test_checker_candidate.py` and `test_foreground_candidate.py` | PASS 8, 5 and 5 |
| `python3 -B -m unittest discover -s experiments/task153-broker/provisioning` | PASS 23 |
| `python3 -IB "$PROOF/test_administration_contents.py"`, `python3 -IB "$PROOF/test_administration_package.py"` | PASS 8 and 5 including format mutations and claim rejection |
| `python3 -IB "$PROOF/administration_package.py" --stage-administration first first "$foreground_pin"` | PASS local unsigned review product |
| `python3 -IB "$PROOF/administration_package.py" --check-administration first first "$foreground_pin" "$package_pin"` | PASS independent reopen |
| `python3 -IB "$PROOF/test_administration_package.py" --with-candidate first first "$foreground_pin" "$package_pin"` | PASS 10 refusals plus clean checks |
| `RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"` | PASS 93 plus 1 and 12 plus 14 CLI refusals |
| `cargo fmt --manifest-path "$M" --all -- --check`, `cargo clippy --locked --offline --manifest-path "$M" --all-targets -- -D warnings`, `RUST_TEST_THREADS=4 cargo test --locked --offline --manifest-path "$M"`, `node --test experiments/task153-broker/browser_test.mjs` | PASS 129 Rust and 9 browser tests |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58, one ignored case run separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and repository checks |
| `rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs`, `ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py`, `ruff check "$PROOF"/{administration_contents,test_administration_contents,administration_package,test_administration_package}.py`, `ruff format --check` for the four new files and both foreground build files | PASS |

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `200-red.log` | `16820769f55023a8bf26bf1efcd6521cb482d12b982f696eb0e770a09e3ae58d` |
| `200-tree.log` | `96efef8597dd328f66e01c2dcae9c76305abfa1839239fee5f7490e3d0f41282` |
| `200-metadata.log` | `5572a28b2edb608dd5fbca97bb6f4af7a7d68929dc202ea0b1013c6ea4c48e62` |
| `200-admin.log` | `1dd6a559e5d78c58a41dcd0f85274674094903b22be36c291948227fc7696012` |
| `200-foreground.log` | `bc7ec6e58690c8099298bfaafe966e0ff05b3ef0ffe63f03524ae8efd7a4b791` |
| `200-base.log` | `464ef9bdee9ffa14d28149dee2aef9be750f2711b7a407742d2ca5c7276e09ed` |
| `200-broker.log` | `9cfc935498f608b968ea6851f49466cb1ea70cb31a0ff035e4a54ca995c9b281` |
| `200-prior.log` | `ebd33b91bb8057128b82ed8dbc115f592d1fe3942fef291a90062bf4ad496750` |
| `200-offline.log` | `a9788a5140698ab6b5efdb4107e317abcd29dba39c4cc2f1e9008ac2de759b03` |
| `200-compat.log` | `16b972f5606cdfa6ba672e7021458063ad95980893076a8cf81c7f188646b351` |
| `200-manual.log` | `fa71dcf7a59c1a429a471f2dd71e015c6e88f97e7428fe51ae700bd426ed1a4a` |
| `200-raw.log` | `e899132567e5286e8be74a8f4cc9d58d0814a8051aefd3be6e9aeccd52d8f1e8` |
| `200-xar.log` | `bc10a80147e8574f5010708bed1b670b4145ed48d48c06cdbdcaef5a3e5c6e3c` |
| `200-trial.log` | `b3bf10aa2a9d12c6cfc7ae63357284dd658345ad9159eb1072f8f9492272e1f5` |
| `200-pkgtests.log` | `81dc4915c428fa130d16e374d2ec2faa8cbfa57376bcab4691921b51b2c0280c` |
| `200-stage.log` | `2c757e2b5f22649c39b1cf9594769c53838f07089d8f5872f7dfd08bed8b006d` |
| `200-check.log` | `8282c758a786a655255e9ad61fa22295b180a7563669fc8456d24ea27c00da38` |
| `200-mutated.log` | `e28968f08ec81d62baa4980baebe894e087f2fe4d00b9ba2c67c5d53ab840111` |
| `200-parent.log` | `3a83410c8bab1c7e122966aad75521a0d859b87a5e5ef6408e43c669c3730025` |
| `200-independent.log` | `0cfcb193e95f50888a7599cca3839e86ea6da9559290f36beda00017f3ae1a43` |

No privileged action, installed service observation, credential entry,
operator approval, cross-account connection or hardware test was run.
The trusted local tools and registry cache are outside the
verification boundary. Respect any macOS refusal of the unsigned product.
The human installation and all physical evidence remain separate.
