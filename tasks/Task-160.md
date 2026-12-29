# Task-160: Accept bounded short extended management frames

| Field | Value |
|---|---|
| Task ID | Task-160 |
| Status | Done |
| Stage | PoC protocol correction |
| Component | knust-fork / connected management session |
| Dependencies | Task-151; related: Task-021, Task-157, Task-159 |
| Required phase gate | None |

Investigate the connected-session rejection of extended cEMI frames whose
payload fits the existing standard-frame bound. Implement only the tolerance
required by verified KNX cEMI rules, preserving source, destination,
sequence, confirmation, acknowledgement and length checks. The user-approved
ETS observation includes extended frames, but does not by itself establish
which long-frame services the selected download requires.

Use supplied primary specifications and deterministic simulator tests for
accepted, mismatched, malformed and oversized cases. Do not enable long APDUs,
infer negotiated limits, add product-specific policy, or perform hardware
operations in this task. Record exact local fork revision, checks and review.

## Completion record

### Technical acceptance — 2026-12-29

The receive check preserves canonical encoding and the length limit of
15 while allowing short EFF=0 frames. The supplied cEMI text matches
SHA-256 `9465b8ceaf06ab47cf66b60563404cfa2a53d5b4fec3c04a9b44b1a576dd7c6b`.
Both configurations passed all five focused tests, including the check
that an oversized write stays undispatched. An initial run reused the
preceding worktree's session binary and selected zero tests. It is excluded
from the result (`160-inconclusive.log`). Rebuilding the package corrected
the inventory.

The following checks passed on macOS arm64 with Rust 1.99.1 at local fork
`1275bacee12c087dc2a6d0335aedd862c023d58e`, an ancestor of Task-021 revision
`4cc15e1af93f5570fafc57676520f0441895b349`. The private log is
`private/evidence/open-tasks-20261229/160.log`. The fork package was rebuilt in a private target directory. No device was contacted.

```sh
cargo test --locked --offline --no-default-features --features dpt --test test_management_session short_extended::
cargo test --locked --offline --no-default-features --features dpt,experimental-management-writes --test test_management_session short_extended::
cargo clippy --locked --offline --no-default-features --features dpt,experimental-management-writes --lib --test test_management_session -- -D warnings
```

### Earlier evidence

Local unpublished fork commit `1275bacee12c087dc2a6d0335aedd862c023d58e`,
based on integrated fork `b86c9268f5f5f3b8e21e006862c266c6f7f45d1f`, accepts
short extended EFF=0 frames within the existing length bound. Existing
address, sequence and confirmation checks remain; outbound framing and long
APDU limits are unchanged.

Five new synthetic tests passed; the full session suites passed with 23 tests
feature-off and 38 with experimental management writes enabled. Focused
Clippy in both configurations, formatting and diff checks passed. An
independent reviewer repeated the five new loopback tests and checked supplied
cEMI v01.04.02 §4.1.5.2.3. Exact commands and limitations are recorded in
`TASK160-SHORT-EXTENDED-RECEIVE.md` at the fork commit. No hardware, Windows,
long-frame or full-download qualification is claimed.
The fork remains unpublished.
