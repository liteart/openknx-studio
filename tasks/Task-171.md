# Task-171: Collect the five readback spans in short confirmed sessions

| Field | Value |
|---|---|
| Task ID | Task-171 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-023, R-025](../docs/REQUIREMENTS.md) |
| Evidence level | Loopback UDP with the pinned independent peer |

## Purpose and dependencies

[Task-022](Task-022.md), [Task-026](Task-026.md), [Task-165](Task-165.md), [Task-167](Task-167.md), [Task-170](Task-170.md) are Done.
The [controlled starting sample](Task-027.md#complete-read-only-starting-sample--2026-12-29)
completed in short sections after a longer read failed. The current
[connected rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
still uses a single large session before the operator review.

## Requirements and acceptance

- [x] AC-001. Read the five exact spans as 13 ordered sections up to 96
  bytes, with existing typed reads of up to 12 bytes. Open a new session
  per section, check the target, path, clear Device Control and loaded
  states, and confirm device and gateway cleanup before continuing.
- [x] AC-002. Keep one exclusive lock, sampling fence and overall deadline.
  Never return partial data. Stop on cancellation, expiration, malformed
  response, identity or state change, or uncertain cleanup. Preserve a
  blocking fence if closure is uncertain. No section can be resumed.
- [x] AC-003. Verify the range schedule and negative cases, then reproduce
  the exact sample and challenge on loopback using the protected inputs.
  Preserve the single connected programming procedure and the independent
  post-restart check.

## Tests and limits

Run the connected and offline broker rehearsals, formatting, Clippy,
scope and whitespace checks. No installation or physical traffic. A
sequential sample does not establish atomicity, hardware reliability
or a sufficient dispatch deadline. Keep the existing final read and the
last in-session comparison before unload unchanged.

## Completion record

### Technical acceptance · 2026-12-29

PASS for the [sectioned rehearsal](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
at editor `a963c38449b06dbca75f9466b1312f3eb2f6e9fb`. The coordinator ran the
checks on macOS 27.2.1 arm64, Rust 1.99.1, Node v25.6.1 with the
[Task-170 pins](Task-170.md#technical-acceptance--2026-12-29).
Independent static review passed within the simulation scope.

The complete peer matched the independently predicted all-zero starting
image. It used a prepared selection and material, all 13 confirmed
sections, the software assertion, the same 54-step procedure and
independent postcheck. The stock peer still stopped at the long memory
exchange. The wrong serial stopped preflight after one session. A
changed starting image still stopped the dispatcher before unload.

Pure tests injected incomplete, shifted and out-of-order sections,
identity, load-state, cancellation and expiry failures. A separate
silent local gateway test exercised the shortened opening deadline
and retained the fence. This test cannot demonstrate a remote close.

| Reproduction | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 45 common and one client test passed |
| [Connected command](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal) with [archived writer](../docs/POC-C-DOWNLOAD-PLAN.md#reproduce-with-the-historical-writer) | 56 including common cases and six client tests passed |
| Rust formatting, Clippy, `python3 -B scripts/check_project_scope.py`, `git diff --check` | PASS |

Private logs under `private/evidence/task166-download-approval-20261229/`

| File | SHA-256 |
|---|---|
| `t171-final-proof.log` | `2e441acc40a79b0270df093b93388baf0e6994ddcb4ced70e1c21386113738bd` |
| `t171-final-local.log` | `360b65e88a59a2e93066bec18afe65c6bfb08e1d7cd02bbbfc307ab941e37b63` |

NOT RUN for the installed host and hardware. The earlier physical
observations used other programs, with different pacing and identity
checks. The sequential sample cannot establish atomicity or the
remaining execution time on a real installation.
