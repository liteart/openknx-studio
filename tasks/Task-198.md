# Task-198: Place a verified review in the protected store under the existing lock

| Field | Value |
|---|---|
| Task ID | Task-198 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025, R-028, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline macOS placement command and unprivileged filesystem fixtures |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-167](Task-167.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-176](Task-176.md), [Task-183](Task-183.md), [Task-191](Task-191.md), [Task-196](Task-196.md), [Task-197](Task-197.md) are Done.
[Task-027](Task-027.md) has separately identified tools and can
prepare a private review. The installed host must find exact protected
inputs and an empty execution directory under the earlier route lock.
The checked preparation command cannot place these inputs. Read
[AGENTS.md](../AGENTS.md), [the protected selection](../docs/POC-C-DOWNLOAD-PLAN.md#protected-selection-for-review),
[the previous operation](../docs/POC-C-DOWNLOAD-PLAN.md#one-replacement-after-the-property-operation),
[the host check](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check),
[the preparation contract](../docs/POC-C-DOWNLOAD-PLAN.md#local-preparation-of-the-review-files)
and [the local tools](../docs/POC-C-DOWNLOAD-PLAN.md#local-foreground-candidate).

## Acceptance criteria

- [x] AC-001. For one private operator directory, rebuild the physical
  selection, host record and exact preview from the pinned product,
  material and preparation. Bind all six files and the owner to a
  separately checked digest. Refuse rehearsal, a changed input, an
  untrusted file or directory, stale input and unexpected commands.
- [x] AC-002. Keep placement in a separate offline command. Require
  root and wheel, fixed installed identities, independent file and
  helper pins, the selected operator, the existing exclusive lock,
  verified property history, route, target and prior manifest.
  Recheck under the same lock. Do not enroll, issue a challenge,
  create a listener, change a predecessor or expose a device command.
- [x] AC-003. Create only the four fixed protected files and an empty
  private execution directory. Preserve the baseline and preview outside
  the store. Require exclusive creation, trusted permissions and ACLs,
  bounded reads and durable writes. Publish the execution directory last
  without replacement. Retain partial state on any interruption. Report
  uncertainty if the final publication cannot be confirmed. Never delete
  stale sockets or retry an incomplete placement.

## Required checks

Test valid and changed inputs including proposal, precursor and target,
the real offline command refusals, held and replaced locks, file and
directory conflicts, failed writes, sync and final publication. Reopen
a successful temporary placement with the existing host and route readers.
Keep the earlier preparation, preview, broker, connected and repository
checks. The proof may use disposable credentials and unprivileged files.
An installed run, privileged access, operator enrollment or approval,
endpoint retirement, KNX access and any device effect remain separate.

## Completion record

### Technical acceptance · 2026-12-29

Source `fcb56139275b33250d981e8308994d2fa9cb484a` on macOS 27.2.1 arm64 with Rust and Cargo 1.99.1
and Python 3.14.6. Independent static review reported no material finding.
See [the placement contract](../docs/POC-C-DOWNLOAD-PLAN.md#place-a-verified-review-in-the-protected-store).
The initial source assertion found no placement command. The final
offline assembly exports it separately from the connected host.

- AC-001 passed with a private directory and independently computed
  file, preview and proposal digests. Tests changed each source and
  rejected a rehearsal with a substituted preview, bad target, changed
  file identity, missing file, links, unsafe permissions, expiry and
  a backward clock. Semantically equivalent preparation JSON with
  different bytes produced a different file set digest. Publication
  compares the expected pin before parsing the operator data.
- AC-002 passed for the unprivileged proof. The actual command
  refused twelve invocations including a well-formed publish request
  by the login user. Injected observations exercised account, ACL
  and image mismatch. The existing selection and host readers reopened
  the synthetic published files. The acquired exclusive lease blocked
  a second acquisition of the same lock. Missing or replaced locks, stale history,
  an altered route, manifest, plan, property file or spent assertion
  failed closed.
- AC-003 passed for the temporary filesystem. Five storage tests cover
  exclusive creation, altered names, native ACLs, links and eleven
  simulated interruptions. The integrated tests distinguished a
  retained incomplete placement from a post-rename failure and
  refused to resume either one. The original credential, assertion
  and six property journal files remained unchanged. The baseline
  and HTML stayed outside the store.

Use `PROOF=experiments/task166-download-review` and
`M=experiments/task153-broker/Cargo.toml`. The [historical property writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer),
product `c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`,
local fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and
[peer inventories](Task-185.md#technical-acceptance--2026-12-29) were
unchanged. The offline lock SHA-256 was
`68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0`,
connected lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.

| Command | Result |
|---|---|
| `RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py" --placement-only` | PASS 13 placement cases and 12 command refusals before moving the digest check ahead of parsing. All repeated in the full suite |
| `RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py"` | PASS 82 plus 1 and 12 CLI refusals |
| `RUST_TEST_THREADS=5 python3 -B "$PROOF/verify_connected.py"` | PASS 134 connected and 3, 7 and 9 supporting cases, seven signal processes and eleven CLI refusals |
| `cargo fmt --manifest-path "$M" --all -- --check`, `cargo clippy --locked --offline --manifest-path "$M" --all-targets -- -D warnings`, `RUST_TEST_THREADS=4 cargo test --locked --offline --manifest-path "$M"`, `node --test experiments/task153-broker/browser_test.mjs` | PASS 126 Rust and 9 browser cases |
| `node --test "$PROOF/review_test.mjs"`, `python3 -B "$PROOF/test_checker_candidate.py"` | PASS 73 and 5 |
| `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`, `cargo test --workspace --locked --offline` | PASS 58, one archived test run separately |
| `cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored` | PASS 1 |
| `python3 -B -m unittest discover -s scripts`, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS 34 and both repository checks |
| `rustfmt --edition 2024 --check --config skip_children=true "$PROOF"/*.rs`, same for `experiments/task153-broker/src/service_upgrade.rs`, `ruff check "$PROOF"/{verify,verify_connected,foreground_build,test_foreground_build}.py` | PASS |

The private command `python3 -IB "$PLAN_BUILD/trial198c_preview.py" first "$digest"`
used the retained [Task-197 inventory](Task-197.md) and a synthetic
route. The corrected harness compares the intentionally returned
proposal digest and still rejects disclosure of the plan, route and
private text. It independently matched 868 historical bytes in 13
segments, the 54-step proposal, six-file digest and HTML, and rejected
an appended space. The script SHA-256 was
`a0d2cd3ab1530b89a93efbf8d9d87d37c2d0b73dd95f2da5f72d539eaa7bb77b`.
The development command SHA-256 was
`9dffd2c58072cf03ac442ce24fe8d256477dbdd83649f692051fcc930b46cbc9`.
It is not an installation pin.

Private logs under the Task-166 evidence directory

| File | SHA-256 |
|---|---|
| `198-red.log` | `4aa87cfc6684406951e1a069c8469a43cfe49997a5b804159c5af934abe42435` |
| `198-int5.log` | `1597419463ae731973da8235c5d28c129ede8704cd1f6343743765fcc0b0a0d5` |
| `198-offline.log` | `d8102128c102cf3fafd5276b8851722fd516a11b20abc5ea89dc75a5cf923284` |
| `198-connected.log` | `d1797675b391b0c5fa31d7dd69eb075966213c047d2a798c62e398542dc684ba` |
| `198-broker.log` | `3c7bd148909d75b989030d0d44ba20ca0d410294a272bfc6c9c7e78986a14c9c` |
| `198-base.log` | `2b668e2ee972b020ea82d80702dc326cbc7ce2651ee111d3c0b9bd980bd9162f` |
| `198-web.log` | `b15c9de3053dc7e9b0ebe86b206f8a96f90ff11a82e5fefef7f02db9b5e027ab` |
| `198-historical.log` | `7ffd4093c89bbd33572bb6bc705d9fcb0153c1cb49374211aa0278e45f07eafb` |

NOT RUN for installation, root and wheel publication, actual installed
signatures or cross-account access, endpoint retirement, enrollment,
operator approval, hardware and recovery. The phase gate remains closed.
