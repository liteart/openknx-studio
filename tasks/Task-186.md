# Task-186: Carry the protected route binding into the device execution journal

| Field | Value |
|---|---|
| Task ID | Task-186 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Offline local files and synthetic passkey verification |

## Purpose and dependencies

[Task-166](Task-166.md), [Task-167](Task-167.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-183](Task-183.md), [Task-185](Task-185.md) are Done.
[Task-027](Task-027.md) needs its original host and selection checks
after the one-use review. The previous handoff kept the store lock and
the open journal but dropped the route lease. The earlier check for
an empty directory cannot apply once the review receipt has been filed.

Use the [download and operator contract](../docs/POC-C-DOWNLOAD-PLAN.md),
[AGENTS.md](../AGENTS.md) and the existing temporary broker. Retain
the original protected binding and validate the exact staged files.
Stored records cannot restore an execution capability. Keep this work
independent of device access, terminal input, timing qualification,
service installation and hardware approval.

## Acceptance criteria

- [x] AC-001. Move the original locked selection, validated predecessor,
  host binding and receipt identity into the device journal. Preserve
  the existing rehearsal and property behavior. Never recreate an
  authorization from filenames or from records on disk.
- [x] AC-002. Check the held directory and exact allowed entries as
  the receipt and journal are created. Check the pinned receipt bytes,
  held file identities, owner, type, mode, ACL, link count, bounded
  lengths and expected journal bytes. Detect changes between durable
  boundaries. A new or replaced record cannot be silently accepted.
- [x] AC-003. Before a device intent can escape, check the current
  predecessor, host, lock, selection, product and journal under the
  original lease, including after intent persistence. Fail closed on
  any loss of binding. Never append to an untrusted record or revive
  a stopped journal. Require an authenticated, matching host for a
  device handoff. An offline review alone cannot dispatch.

## Required checks

Use a private temporary store and software authenticator. Test a valid
protected handoff, lock lifetime, missing host, replaced files and
directories, extra names, link and permission changes, same-size
tampering, interrupted persistence, changed material and predecessor.
Check both before and after at least one durable step. Preserve the
predecessor evidence. Run the offline, connected and browser regressions
and repository scope checks. Record exact versions, commands and results.

## Completion record

### Technical acceptance · 2026-12-29

Editor `c52b81ae9e769fe48bf9f0b0042cb7dbdcdcbc8b`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6
and Node v25.6.1. See the [protected journal contract](../docs/POC-C-DOWNLOAD-PLAN.md#protected-device-journal).
The original lease and the original assertion file move into the
successor journal. Before returning an intent, both the full selection
and evidence checks run again after sync. A standalone device proposal
cannot use the property execution directory.

The disposable host used a software authenticator and protected fixture
files. The device case supplied 51 typed synthetic outcomes. It kept
the lock through 105 records and left independent postconditions
pending. The recorded durations of 1,865 ms and 2,067 ms are local
journal test observations only. No hardware timing follows from them.

- Unbound host, three injected journal failures, a same-length change
  immediately after syncing an intent and 16 independent substitutions
  or permission changes stopped progression. Restoring the original
  inputs did not make the stopped journal reusable.
- An in-flight outcome could still be retained after expiry or a
  host-manifest change. An altered receipt or journal refused further
  appends. The original property evidence remained unchanged.

| Command | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | PASS 63 offline broker and 1 browser |
| `python3 -B experiments/task166-download-review/verify_connected.py` | PASS 88 broker and loopback, 7 browser, 9 terminal |
| Same command with `--terminal-only` without product or peer inputs | PASS 9 |
| `node --test experiments/task166-download-review/review_test.mjs` | PASS 73 |
| `python3 -B experiments/task166-download-review/test_checker_candidate.py` | PASS 5 |
| `rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs`, Ruff on both verification scripts, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

Both full builds used the [pinned prior writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer)
and product archive SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The connected build checked local fork
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, the unchanged stock and
extended simulator [inventories](Task-185.md#technical-acceptance--2026-12-29)
and combined lock SHA-256
`ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07`.
Private logs under `private/evidence/task166-download-approval-20261229/`
include `186-binding-expanded.log` (SHA-256
`5a66159fd0dfe948997d8ff7ccdaab594f9f79a4c2f0cd7113e113e378c23bb3`)
and `186-connected.log` (SHA-256
`7339946ec799d124c3d165bbe246b6f0bcb3ce8c5a649482f0046ad9dc73a9e6`).
Independent static review passed for binding and failure handling.
No installed host, real credential, bus operation or hardware approval
was exercised.
