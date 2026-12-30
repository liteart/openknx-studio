# Task-217: Prepare a reversible local update for the longer review window

| Field | Value |
|---|---|
| Task ID | Task-217 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Owner | Primary coordinator and Rust implementation agent |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Local unprivileged macOS tests and package inspection |

## Scope and prerequisites

[Task-197](Task-197.md), [Task-200](Task-200.md), [Task-214](Task-214.md),
[Task-215](Task-215.md) and [Task-216](Task-216.md) are Done.
[Task-027](Task-027.md) recorded retirement of the successful diagnostic.
The operator requested preparation only. Follow the
[update contract](../docs/POC-C-DOWNLOAD-PLAN.md#prepare-the-local-host-update)
and [operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).
Installation, privileged exchange, restoration and subsequent commissioning
each remain outside this task.

## Acceptance criteria

- [x] AC-001. Build an offline updater and preflight from pinned source.
  Allow exactly two unused destinations and no launch or overwrite.
- [x] AC-002. Bind activation and explicit restoration to opposite orders
  of the previously reviewed pair. Require the installed updater identity,
  retired inventory, existing exclusive lock and inactive service images.
  Preserve both files on exchange and fail closed on uncertain outcomes.
- [x] AC-003. Exercise actual filesystem exchange and restoration in
  temporary directories, including refusal and post-exchange failures.
- [x] AC-004. Inspect the local installer, exact signed host bytes,
  preflight, scripts and file metadata. Reject modified copies, retain
  private hashes and leave the installed host alone.

## Implementation and reproduction

Editor `715ae8cc1c52028333bd0300d7f9f01bf8072657`, tree
`8c6ef8102769f76b15c78037d42286cb52ca9b01`, macOS 27.2.1
(26B131), arm64, Rust 1.99.1. The updater uses the existing rustix
1.1.6 exchange operation. The offline graph uses knust
`287bd5c94644688ac2eb93bf09f10a37bc509e0c` with only `dpt` and exacl
`18275aa1a82aae9a786b108b0db0992a4d06e6e2`.
The application host is the exact previously reviewed Task-216 artifact,
built from `e86b25d0a8a81d6ec1bfc0e60199cc3e10b35d05`. Its retained
inventory SHA-256 is
`7b81f54db5a627ba0630e5f60cc0aaf1ee4aa7b6044bbdd93d628afccd51ece7`.

Use the Task-216 offline proof environment with a separate target
directory and the archived property fixture for the proof. The package
driver exports the committed tree to a new directory and uses a separate
clean build environment. The private scripts are local adaptations of
the Task-215 stager and policy. The builder preserves the existing
signature on the second host. It signs only the updater and preflight.
The stage operation requires a fresh name. Use only the check commands
for a retained package.

```sh
D=experiments/task166-download-review
B=experiments/task153-broker/Cargo.toml
L=private/evidence/task166-download-approval-20261229/update-217
python3 -B "$D/verify.py" --update-only
python3 -B "$D/verify.py" --build-update
python3 -IB "$D/test_foreground_build.py"
cargo test --locked --offline --manifest-path "$B" --lib service_upgrade::tests
cargo test --locked --offline --manifest-path "$B" --bin task153-install-preflight
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
python3 -IB "$L/test_update_contents.py"
python3 -IB "$L/test_update_package.py"
```

PASS for seven updater cases, ten preflight cases, eight unprivileged
command refusals, sixteen profile tests, four contents tests, five
package tests and workspace checks including 34 script tests. The
separate broker regression run initially hit a sandbox denial creating
a temporary Unix socket. All seven service upgrade cases and ten
preflight cases passed on rerun outside the sandbox. Temporary files
exercised real filesystem exchange in both directions. Signatures and
service presence in those tests used controlled observations. The
independent static review found no blocking issues.

## Local candidate and decision

The stager called `main(["--stage-update", "review"])` as the ordinary
user. The exported build completed with the expected offline graph.
Git emitted temporary directory lookup warnings during export. The
clean build used a dedicated private temporary directory. Verification
used the retained inventory pin before native decoding.

```sh
h=07a5ff4cf898cc8c861e942084ab2ecb9783365c149dbcaaa8959f08c929cbb4
python3 -IB "$L/update_package.py" --check-update review "$h"
python3 -IB "$L/test_update_package.py" --with-candidate review "$h"
python3 -IB "$L/update_package.py" --check-update review "$h"
```

PASS. All 15 altered copies were rejected and the original reopened.
Independent `pkgutil --expand-full`, `lsbom -p fmug`,
`codesign --verify --strict`, `otool -L` and exact byte comparison
confirmed the two root/wheel 0755 payloads, 01755 parent, ad hoc
runtime signatures and unchanged foreground host. The only preinstall
command runs the bundled preflight with `--replacement-update`.
Both destination names were still unused. The installed host retained
SHA-256 `d0a1b5eb0352863bbd871fdba5f16cc942633bda8ac5f09f271b254c517923c3`.
The installer is unsigned and retained privately under
`private/evidence/task217-update-review`. No distribution is authorized.

| Private artifact or check | SHA-256 |
|---|---|
| `adapt.py` | `c4efae443730fa64bdfbd7ca5f7ef588aa6ecb7f077d62cd13868555164854f5` |
| `builder.py` | `3c59c7cdfe370ad6bd05b2c3f09c3e596ab0fc5f600e19d2270cfed21d796e8b` |
| `update_package.py` | `da804ac1ff1d2bb0f98461506a608c98552690260c4ef49fdcdd39378547885e` |
| `update_contents.py` | `ece54aa674d55afb888013339da7baeb97788ff97e16cdc31f1381d2acd9c909` |
| `test_update_package.py` | `049f806bccc4c8a827a140eb0049e0dc563d2a62b67af58907a4ac7992f9f65f` |
| `test_update_contents.py` | `80bdb170712353909320b1133827d4da8ec877f3a6ad21f7463d6b94052af2ae` |
| `proof.log` | `db4a1032eace5a44a07e5c78e53976b3fc137d391c9a2aba4fad17e43ebee434` |
| `actualbuild.log` | `e379b8b50305809015b88292bf9315698f827f8ad42a655100214ca25bc7e504` |
| `workspace.log` | `960ad1dc6fd44c501b217d8396c9adadee06e927d2d916bb81a14e6a6f2bfbb1` |
| `checks.log` | `202b5d2c032c126ee7d3a5af523b860477e1dad38a87111e47ec558cbd89ec3f` |
| `broker-local.log` | `d2d19acd54284f088990692ced75626ac7936b467bd4fe7b9f479fec4daa0b99` |
| `verify-review.log` | `1b33ddd9d42fc5354bbc0e95df686e4404dcaf7554e045dc4394f0a741c1e935` |
| `OpenKNX-Studio-Host-Update.pkg` | `d16981cc33cde0fddd5670b55e620413e7c8b9407ea7cb84e84283cc614ed0e7` |
| `build.log` | `c499f20c54e7b3c68f748d057f5fc341dfecd2fafb0979471e9748bedd95e814` |
| `update-inventory.json` | `07a5ff4cf898cc8c861e942084ab2ecb9783365c149dbcaaa8959f08c929cbb4` |

Technical acceptance covers preparation only. NOT RUN for installation,
privileged activation or restoration, installed service startup, passkey,
Windows and KNX. Task-027 remains blocked pending the operator steps.
No phase decision changed.
