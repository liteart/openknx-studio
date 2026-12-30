# Task-212: Rehearse the review deadline through the capture client and local HTTP server

| Field | Value |
|---|---|
| Task ID | Task-212 |
| Status | Done |
| Stage / required gate | PoC / none |
| Priority | P0 |
| Owner | Primary coordinator and Rust implementation agent |
| Evidence level | Local macOS simulation with synthetic approval |
| Component / Git project | knx-editor / temporary operator broker |
| Requirement references | [R-010, R-022, R-024, R-025, R-030](../docs/REQUIREMENTS.md) |

## Purpose and dependencies

[Task-169](Task-169.md), [Task-187](Task-187.md), [Task-190](Task-190.md),
[Task-194](Task-194.md), [Task-196](Task-196.md) and [Task-203](Task-203.md)
are Done. [Task-027](Task-027.md) needs an assessment of the time
available for the review. The earlier delay test passes the simulated
submission directly to the client. The browser transport tests have
their own software peer. Neither test measures
waiting for the capture client and the browser under the same
[foreground deadline](../docs/POC-C-DOWNLOAD-PLAN.md#operating-limits-for-the-selected-experiment).

## Acceptance criteria

- [x] AC-001. Exercise the connected fixture, journal capture, real
  HTTP serving loop and temporary bootstrap together on ephemeral
  loopback. Use the normal page request order, one simulated review and
  the existing software authenticator. Check bootstrap removal, proposal
  binding and the receipt observed through HTTP. No Safari or enrollment.
- [x] AC-002. Debit the measured 12.533 s Before as in Task-203. Add
  bounded, separately measured waits before client connection and page
  access. Verify that admission, HTTP delivery and input share the
  original timing limits. Account for the two-second delivery and
  96-second dispatch reserves and the exclusive rounded submission cutoff.
  Refuse a deliberately declined terminal input and check no dispatch or
  successful transfer. Include an expired browser case with no submission,
  input callback or recorded approval.
- [x] AC-003. Retain the earlier timing, transfer and browser cases.
  Run focused, full connected and repository checks. Record actual
  results, revisions, known limitations and private evidence digests.
  Keep the production build, limits and permissions unchanged.

## Required checks

1. Reproduce the two separate paths in the prior source. Verify the
   original timing records and the pinned local peer and fork revisions.
2. Run both new cases and the earlier transfer cases with
   `verify_connected.py --transfer-only`. Require a released store lock
   and an empty operator file after both refusals.
3. Run the complete connected suite with the original browser and terminal
   tests, the standard repository checks and independent source review.
   A failed test or missing evidence leaves the corresponding claim open.
4. Follow up the first parallel run's failed store check. In the host
   dispatch and new HTTP cases require the busy result while the store
   is held and expose any error on immediate reacquisition. Keep the
   single attempt. Repeat the serial device cases and full invocation
   under `RUST_TEST_THREADS=4`. If the runner isolates process creation,
   compare the complete inventory with the earlier run to exclude lost
   coverage and keep every existing timeout.

## Constraints

Follow [AGENTS.md](../AGENTS.md) and the
[local transfer contract](../docs/POC-C-DOWNLOAD-PLAN.md#delivering-the-closed-journal-to-the-reviewing-account).
Test-only changes. Use the disposable same-account fixture, private
temporary files, loopback simulator and bounded waits. No installed
endpoint, privileged command, live credential, device key or physical
traffic. This test cannot qualify human timing, prove the presence of
a user or authorize hardware. It creates no new prerequisite for a
product phase.

## Completion record · 2026-12-30

PASS for the two local refusals in source
`c4a6488932c7b73b230580615d30eb42b4536726` on base
`346e1592d71f8005a1696b6b48e08ff5a18919b2`. The initial inspection
at `effd262e05a2f72383f2dd4951effbd7a07cc346` found the Task-203
transfer bypassed the HTTP path and the separate browser test supplied
its own peer. The installed command and the unprivileged diagnostic
client were checked separately against the [Task-197](Task-197.md)
inventory. No installed program was launched by this proof.

### Method and measurements

macOS 27.2.1 (26B131) arm64, Rust and Cargo 1.99.1, Python 3.14.6,
Node 25.6.1 and Ruff 0.15.0. Same [connected inputs](Task-203.md) with
local fork `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`, editor property
source `de571a6a582c87a0af8386c7431968037e8d1ba5` and product SHA-256
`c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9`.
The two local peer hashes were
`2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138`
and `c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf`.
The connected build checked the selected graph and lock. The test uses
a software authenticator, a local Unix channel and an ephemeral IPv4
loopback HTTP listener. No enrollment, Safari, real user interaction
or KNX hardware.

The simulated clock already charged 12,533 ms for the Before. Subtract
96,000 ms for dispatch and 2,000 ms for delivery from the same 120,000 ms
session. This leaves 9,467 ms at most. The table reports measured
milliseconds in the final full run. Waits are durations. Events and
the submission cutoff are offsets from the start of the remaining time.

| Measurement | Declined | Expired |
|---|---:|---:|
| Client wait | 251 | 250 |
| Admission | 302 | 294 |
| Browser ready | 427 | 404 |
| Browser wait | 350 | 352 |
| Page / challenge | 795 / 807 | 778 / 792 |
| Submission / HTTP receipt | 1,141 / 1,207 | None |
| Exclusive HTTP cutoff | 9,158 | 9,289 |
| Input request / refusal | 1,225 / 1,225 | None |
| Remaining allowance at input | 8,241 | 0 |
| Finished | 1,230 | 9,301 |

Both paths checked the actual bootstrap removal, proposal and rounded
cutoff. The simulated receipt attests only to recording. The terminal
callback and HTTP receipt may race. The test waits for the receipt
before declining. The expired case recorded no approval. Neither
dispatched or released a journal. Both left an empty operator file
and the store lock was immediately available again. The focused run
gave 8,254 ms of remaining allowance in the decline case. These results
cannot establish acceptable timing for a person or a future device read.

### Regression and scope

The initial parallel run passed 136 of 137 selected cases. The host
dispatch test failed its immediate lock check at line 126. Its old
boolean assertion did not preserve the error. All 26 serial device
cases passed on the same source. A separate private test in a disposable
broker copy acquired the lock immediately 2,048 times without a failure.
With 256 concurrent process launches, 48 of 2,048 attempts reported
`Busy`, none reported a file rejection or I/O error. That demonstrates
a possible cause on this host. It does not identify the first error.

The held-lock checks now require `Busy` and the first reacquisition
must succeed without delay or retry. With `RUST_TEST_THREADS=4` the
runner lists the original full selection, then runs six disjoint
groups serially using exact names. Comparison with the first run
confirmed the identical set of 137 unique tests. The groups passed
1, 10, 10, 7, 79 and 30 tests. The longest took 299.95 s under
the unchanged 360 s command timeout. The three foreground, seven
browser and nine terminal cases and 9 + 2 command refusals passed.
The focused transfer and device runs passed 15 and 26 cases.
The offline run passed 117 cases in 334.38 s and one browser case.
The placement, archive, failed diagnostic and failed archive tools
rejected 12, 14, 15 and 15 invalid invocations respectively.
The runner tests passed six cases. The two foreground script suites
passed 12 and five cases, Node passed 73, the workspace passed 58
plus one deliberately selected archived transcript and the scripts
passed 34. Static checks passed. Independent code review included
the timing assertions, exact grouping and immediate store checks.
No deployed runtime, time limit, grant or phase decision changed.

```sh
D=experiments/task166-download-review
export RUST_TEST_THREADS=4
python3 -IB "$D/foreground_candidate.py" --check-foreground first e6a1a6879470d980fa55c4104674823f0b4cd87a6c6e684a5f9628549cb02801
python3 -B "$D/verify_connected.py" --transfer-only
python3 -B "$D/verify_connected.py"
python3 -B "$D/verify_connected.py" --device-only
python3 -B "$D/verify.py"
python3 -B "$D/test_connected_groups.py"
python3 -B "$D/test_foreground_build.py"
python3 -B "$D/test_foreground_candidate.py"
node --test "$D/review_test.mjs"
ruff check "$D"/{verify,verify_connected,foreground_build,test_foreground_build,foreground_candidate,test_foreground_candidate,test_connected_groups}.py
rustfmt --edition 2024 --check --config skip_children=true "$D"/*.rs
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
cargo test --locked --offline --test task020-guard archived_owner_transcript_matches_the_validated_plan -- --ignored
python3 -B -m unittest discover -s scripts
python3 -B scripts/check_project_scope.py
git diff --check
```

Private evidence in `capture-http-212`

| File | SHA-256 |
|---|---|
| preflight.log | `ab6c5766215f381c2a50c32f07c9932f95a1a935f47df58a539d1fad7596966f` |
| candidate.log | `87b0a728680e8690a1da6c9f5c8ac8b9204e5dc34b6d4e5b8867e522f87e6cd1` |
| connected-main.log, initial FAIL | `59f9cc6d1c9a15ebd8c4a71092d028b996f8665955e83b7bfbbd1d9143301f79` |
| device-serial.log | `d99bb95f088a9c6ec58314bf64ba3962502500625cdcca3e6b5242f22bed63bc` |
| lock_probe.py | `f537d6648440f6ab10689b0105d26ef93396614293b760f105ffa1f28b077563` |
| lease-churn.log, contention reproduced | `4f1f0a80d7ebebb39a2d10cd1959b5f5b1513954e4914cb14b1f69bb194bc8c8` |
| focus-e.log | `fb192785f5b053d0041d271e1fb07ded6ad070c9aed6cd38214fb9d33b106c33` |
| group-e.log | `68503cde522ea7ae8bdd11008198312f6ff8157e9d3fa59a4a6bfd969381fb35` |
| device-e.log | `a01be534bf33bab20694e5a22eef06454c97a989fbe1d7c1762400f00c59a760` |
| offline-e.log | `65edbfd8e21c464b288c63770278eafa91b3e175f964d2c7e4ce1694f0aa711a` |
| project-e.log | `20ce0473c5334cb6adc633e85d105abf6ee7e76af6972178576e0e0d0320c579` |
