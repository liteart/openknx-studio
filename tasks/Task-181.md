# Task-181: Admit one replacement operator under the installed host lease

| Field | Value |
|---|---|
| Task ID | Task-181 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-022, R-025, R-030](../docs/REQUIREMENTS.md) |
| Evidence level | Non-test build and unprivileged macOS socket tests |

## Purpose and dependencies

[Task-153](Task-153.md), [Task-170](Task-170.md), [Task-172](Task-172.md), [Task-178](Task-178.md) are Done.
[Task-027](Task-027.md) needs the installed checks and the one-shot
listener to operate under a single lock. The current checker drops
the lease, and the [dedicated endpoint](../docs/POC-C-DOWNLOAD-PLAN.md#dedicated-replacement-endpoint)
is compiled only for tests. Join these two parts in the connected
broker without adding an activation mode to the diagnostic checker.

## Requirements and acceptance

- [x] AC-001. Compile a non-test, fixed-path, root-only entry which
  obtains the verified lease, prepared material, pinned operator and
  ACL identity from the installed checks. Preserve the original
  monotonic deadline, cancellation and the selection expiry.
- [x] AC-002. Bind exclusively inside the same protected store with
  the exact socket ACL. Recheck directory, socket, peer, lock and
  selected material through the first complete command. Reject any
  change, stale endpoint or second connection. Hand off only the
  original verified operator and locked selection.
- [x] AC-003. Keep arbitrary endpoints, simulated identity and receipt
  interruption confined to tests. Preserve the property service,
  check-only command and historical evidence. Admission by itself
  cannot issue an assertion or execute a device operation.

## Tests and limits

Build the connected library without test support and run formatting,
Clippy, scope, offline and owned local socket regressions. Exercise
wrong peer policy, cancellation, timeout, stale and changed socket
or ACL, and loss of host or selection integrity during admission.
Do not install, bind the protected path, contact hardware or request
a passkey in this increment. Cross-UID access, deployment, live
dispatch and real approval remain separate Task-027 evidence.

## Completion record

### Technical acceptance · 2026-12-29

Editor `7386bfc76aa7124743fd68e59aa1b7bb5d58770d`, macOS 27.2.1 arm64, Rust 1.99.1, Python 3.14.6.
Use the [connected proof](../docs/POC-C-DOWNLOAD-PLAN.md#connected-loopback-rehearsal)
with Task-165 fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` and the
[Task-178 pins](Task-178.md#technical-acceptance--2026-12-29).
The independent [checker](../docs/POC-C-DOWNLOAD-PLAN.md#replacement-host-check)
still exits without listening. The connected library compiles
`admit_installed` outside test configuration. It retains the qualified
lease, compares the store descriptors and rechecks the protected
selection, operator and exact ACL after the complete first command.
No executable starts that entry in this increment.

The earlier listener accepted a separate private directory and did
its last lease check before reading the frame. A synchronized test now
withholds the final byte until the first check finishes. Removing the
socket ACL, replacing the socket with a new inode at identical mode
and ACL, changing the host or selection, or replacing the empty lock
all stopped admission. The original enrollment, property assertion
and journal stayed intact. An unrelated private directory failed
before bind. The existing delayed and interrupted admissions, peer
checks, stale name, second connection and one-use rehearsals passed.

| Command from editor root | Result |
|---|---|
| `python3 -B experiments/task166-download-review/verify.py` | 53 offline and one browser test passed |
| `python3 -B experiments/task166-download-review/verify_connected.py` | 73 connected-proof and six browser tests passed twice |
| Non-test build, locked offline Clippy, rustfmt on changed Rust, Ruff on the connected driver, scope, whitespace and independent static review | PASS |

Private logs in `private/evidence/task166-download-approval-20261229/`.

| Log | SHA-256 |
|---|---|
| `t181-base.log` | `9c7f68f52af7faf077860da338023c9709bab29d91a2b37fff1671592fd9bb2c` |
| `t181-livebuild.log` | `61c6b01ff9ecd95b8e57b4be25ba9eb276502b0b174c283334d27ab1c227fc43` |
| `t181-full.log` | `b4edf1244f4f9da764866e8f4d99d04381bf6151432af4b7a746e072164c2404` |

The runtime tests used a temporary owner-only directory and owned
peers. Installed root startup, real cross-UID socket access, physical
approval and hardware were NOT RUN. No gate or writing authority follows.
