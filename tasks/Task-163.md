# Task-163: Encode bounded classic long memory blocks

| Field | Value |
|---|---|
| Task ID | Task-163 |
| Status | Done |
| Stage | PoC protocol codec |
| Component | knust-fork / classic memory services |
| Dependencies | Task-016, Task-019, Task-151; related: Task-021, Task-160, Task-162 |
| Required phase gate | None |

Implement typed classic A_Memory_Read, A_Memory_Write and matching response
encoding for caller-selected blocks beyond the existing standard-frame limit,
using the verified six-bit count and 16-bit address in the supplied primary
application-layer specification. Preserve existing standard-only behavior and
do not add MemoryExtended services, session dispatch, automatic splitting,
retries or product-specific memory addresses.

The owner-authorized ETS observation contains classic memory writes with up to
52 data bytes and matching service-internal responses. That is useful evidence
of the selected device's observed traffic, not proof of a complete download or
authorization to write. An APDU for a 52-byte classic write has cEMI length
55; runtime use still requires a qualified end-to-end path and separate guarded
execution.

Acceptance requires normative wire vectors, 1/12/13/52/63 and overflow
boundaries, address overflow, malformed and mismatched response tests,
preservation of existing standard-session restrictions, offline checks and
independent review. No hardware contact, Secure activation or fork publication
is included.

## Completion record

### Technical acceptance — 2026-12-29

The seven long-block tests and six memory regressions passed again.
The vectors exercise counts 1, 12, 13, 52 and 63, invalid sizes,
wrapping address ranges and exact reply matching. The implementation
diff is confined to protocol types and exports. Standard constructors
still reject counts above 12 and no dispatch path was added.

The following checks passed on macOS arm64 with Rust 1.99.1 at local fork
`bc8133e9912ea31bfabf5921fd3dd43cf9c51f55`, an ancestor of Task-021 revision
`4cc15e1af93f5570fafc57676520f0441895b349`. The private log is
`private/evidence/open-tasks-20261229/163.log`. The fork package was rebuilt in a private target directory. No device was contacted.

```sh
cargo test --locked --offline --no-default-features --test test_classic_long_memory
cargo test --locked --offline --no-default-features --lib protocol::memory
cargo clippy --locked --offline --no-default-features --lib --test test_classic_long_memory -- -D warnings
cargo fmt --all -- --check
```

### Earlier evidence

The explicit classic long-memory codecs are committed in local unpublished
fork `bc8133e9912ea31bfabf5921fd3dd43cf9c51f55`, based on
`f9441237b878b48c4423076044c50a80ec0f4202`. Existing standard constructors
remain limited to 12 bytes and the new types provide no session dispatch.
Seven new codec tests and six existing memory tests passed, as did focused
Clippy, DPT all-target compilation, formatting and diff checks. An independent
reviewer repeated the codec tests and checked the supplied application-layer
specification. Exact commands and evidence are in
`TASK163-CLASSIC-LONG-MEMORY.md` at the fork commit.

Windows, hardware, route qualification, long-frame session dispatch and the
full download remain NOT RUN. The fork remains
unpublished.
