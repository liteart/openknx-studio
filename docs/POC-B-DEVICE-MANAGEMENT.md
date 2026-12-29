# PoC B — bounded device management

**2026-12-29 · [Task-022](../tasks/Task-022.md) · INCONCLUSIVE**

## Question and minimum scope

Can the independent non-secure KNXnet/IP path identify a reference device,
read a property, change it once, verify the change, restore the original
value, verify restoration and close both sessions on an approved isolated
bench? The [PoC B requirement](../GOALS.md) includes isolation. The
historical observations support a narrow property operation. They leave
the bench condition and execution provenance unresolved.

| Required test | Outcome | Evidence |
|---|---|---|
| TEST-001 · isolated hardware sequence | NOT RUN for Task-022 | Task-020 records a previous operator run. No registered isolated run was found. |
| TEST-002 · simulated failure | PASS | The connected peer rejects a dispatched write. Missing replies and rejected tunnel status also leave an unknown outcome. |
| TEST-003 · incomplete evidence | PASS | Removing either readback or cleanup prevents the transcript check from succeeding. The pinned owner transcript matches its plan. |

## Inputs, environment and authorization

The November 2026 development runs used macOS arm64. The private route is
identified here as gateway G and target T. Four archived read plans from
Tasks 018, 019, 020 and 151 match the gateway endpoint and individual
address in the write plan. This comparison establishes address continuity
only. The gateway model, firmware, path isolation and unique target identity
at the time of the write are unverified. The operator identified the
target as an MDT BE-GTL4Tx.01. The observed DD0 mask was `0705`.
[Task-018](../tasks/Task-018.md) records the independent archive comparison
with application `M-0083_A-0090-13-D12F`. The later application value
`0083009013` supports a version match. Neither the variant nor the installed
image, serial, ETS fingerprint or device firmware follows from those fields.

[Task-020](../tasks/Task-020.md) records the operator's target-specific
permission, passkey-approved one-shot plan and owner-reported execution.
The approved selector was Device Object 0, PID 14, index 1, one element
of one byte. The value change selected Verify Mode bit 2 under the
connected procedure in KNX Resources v01.10.01 §4.2.14.7. The plan permits
restoration only after verified desired readback. An uncertain result
requires stopping, preserving quarantine and operator inspection. The owner
had a saved ETS project for recovery. This historical approval is consumed
and expired. It grants no new operation. Do not replay it.

The [inventory](../config/reference-inputs.toml) still records
`isolated-bench` and `knxnetip-gateway` as Missing. It contains no qualified
isolated topology or target-specific power and recovery record for this
experiment. A quiet commissioning interval would not establish separation
from the live installation.

## Redacted observations

These are separate service-level observations. No raw write telegrams
or direct copy of the protected journal were available for this review.
Rows from different dates or sessions must not be joined into a single
packet trace.

| Date (UTC) | Evidence and local fork revision | Recorded observation |
|---|---|---|
| Nov 6 | [017](../tasks/Task-017.md) · `c62a89ac03005e415bcba72c19d6242ebc683c4d` | G accepted tunnel connect, heartbeat and disconnect. |
| Nov 6 | [018](../tasks/Task-018.md) · `2f51b48f96a9de2734f368f259c03c8bec5f2399` | T returned descriptor 0 mask `0705`. Own channel closed. |
| Nov 6 | [019](../tasks/Task-019.md) · `e1d3d9b0ad7ec0edad6b4c82782cd3148ff65d56` | Mask rechecked. Manufacturer PID 12 returned `0083` on both runs. Device Control PID 14 separately returned `00` in Task-020. |
| Nov 6 | [151](../tasks/Task-151.md) · `ae1ef36eb190b40a1fab02f7d673e12e9b2d9757` | Connected descriptor matched. PID 14 returned `00`. Local network confirmation for device close, remote confirmation for gateway close. |
| Nov 8, 07:10:11 | [020](../tasks/Task-020.md) and [153](../tasks/Task-153.md) · owner transcript | Plan `00 → 04 → 00`. Ordered states `DESIRED_READBACK_VERIFIED`, `RESTORED_VERIFIED`, `DEVICE_AND_GATEWAY_CLEANUP_CONFIRMED`. All three have the same second-resolution timestamp. |
| Nov 13 | [155](../tasks/Task-155.md) · `3ebe3d979f61c699283c1f7ac07c7de920eb2c3e` | Application object type 3 and PID 13 returned the five-byte identifier above. |
| Nov 13 | [161](../tasks/Task-161.md) and [162](../tasks/Task-162.md) · `f9441237b878b48c4423076044c50a80ec0f4202` | Gateway Feature07 returned 240 and target PID 56 returned 55. Router path unknown. |
| Nov 13 | [158](../tasks/Task-158.md) using [164](../tasks/Task-164.md) · `cff2be7d7a80097e51eb9ee498efbab3128b4c7e` | The owner-coordinated snapshot read 1,024 bytes in 86 standard blocks and closed both sessions. |

The Nov 8 values come from the validated plan combined with reported
verification states. They are not raw reply bytes. The owner reported
restoration and cleanup then. **Current physical state is unknown.** The
later read-only observations cannot reconstruct the original operation.

## Provenance and limits

The [Task-153](../tasks/Task-153.md) service export used editor
`de571a6a582c87a0af8386c7431968037e8d1ba5` and local knust
`4d296afb0906d17b6724b56c912f2e9e3f6680a5` with default features off and
only `dpt` enabled. Secure was disabled. The archived build metadata matches
54 editor and 172 fork blobs. Its synthetic integration included independent
reads and cleanup. The export SHA-256 is
`fd0334e9ec364da7dbed7ba08d575d4cc792186cf61e83c09210d84d99b80d9c`.
The pre-upgrade receipt lists a different executable SHA-256,
`1afd873e14d9bf9e8c5d808b46d1b1077613b95001b2f1ff9f144dc647016b0d`.
The packaging process includes signing. The available pre-upgrade review
and owner report do not independently bind the running image to the export.
Do not infer either byte identity or a failed installation from this difference.

On 2026-12-29 the installed macOS service file matched the upgrade receipt's
new executable hash. Both the installed file and the archived export passed
`codesign --verify --strict`. Read-only comparison using `otool -l` found
the same Mach-O UUID, names, offsets and sizes for all 17 sections and
matching SHA-256 values for the 14 file-backed sections. This comparison
excludes other file regions. It cannot identify the process running on
Nov 8. Neither executable was launched.

The historical plan was single-use. A new operation requires a fresh,
independently approved plan and its own protected journal. Preserve the
original journal. The existing recovery helper is limited to unused stores
after failed startup and cannot renew a consumed approval.

Private records below live under `private/evidence/`. Their SHA-256 pins
distinguish the raw plan file from the validated plan digest
`218597ef337c7001d8d7469434d1eb02f5d894860104fce40b17507cc7d3c165`.

| Artifact | SHA-256 |
|---|---|
| `task153-service-build-20261108T064526827601Z/source-proof.json` | `242a2667005c06ff921c6815d8d3b082534d516e3f03e6d833ab56cacedd25e4` |
| Same directory, `result.json` | `c2b7cdca1945dc5e91accdb57ad32a681e0b438fd6bb754e691f28b8a582eac1` |
| `task153-service-upgrade-20261108T070054Z/upgrade-receipt.json` | `32d8d0c35b89207370a53126fd9310082834823138dbbf846c3b91e11884d7cb` |
| `task153-provision-20261108T060019Z/write-plan.json` | `c6b06a123a038917940e7fdacf0bc615216f73dbe1288aa0b8d81a6c2ca1b5b8` |
| `task020-owner-report-20261108/report.txt` | `8315dac424c6098d6f25e65184060819fc9c04d9c473e0f2c1459b42ea089ed8` |
| Same directory, `journal-owner-transcript.json` | `9cf5cbc188279398ef6abcbec03fc086cece2cf3c6fff2c9b7dee956dbdcdbb2` |

## Service coverage

The table covers the PoC B and selected [Task-021](../tasks/Task-021.md)
service set. Later simulator evidence at fork
`4cc15e1af93f5570fafc57676520f0441895b349` includes opt-in
`experimental-management-writes`. It does not extend the November build.

| Service | Simulator or offline coverage | Physical evidence through the fork |
|---|---|---|
| Non-secure tunnel, heartbeat, acknowledgements, sequencing, close | Lifecycle, timeout, duplicate and lost reply cases | Successful lifecycle above. Negative paths not deliberately induced. |
| Device transport connect, DD0, disconnect | Selected address, sequence, cancellation and close | Connected descriptor and bounded cleanup above. |
| Classic property read | Selector, width, denial, malformed data and timeout | PIDs 12, 14, 13 and 56 above plus object type. Optional description query gave ambiguous remote failure. PID 11 serial and PID 78 comparison unqualified. |
| Classic property write and independent readbacks | Connected one-attempt, denial, missing reply, cancellation and quarantine | Owner-reported PID 14 only. No separate physical connectionless write proof. |
| Feature07 and route bounds | GET, explicit failure, conservative minimum | Interface and target observed separately. No complete route qualification or Feature SET. |
| Standard memory reads and writes | Bounded connected reads and opt-in writes, mismatch and uncertainty | Read-only snapshot. Writes NOT RUN. |
| Extended framing and long classic blocks | Short EFF=0 receive, long codecs and in-memory peer | No long-block dispatch qualification. MemoryExtended services untested. |
| Authorization exchange, load-state reads and property load control | Simulated authorization, unload, start, absolute data, stack, task, completion and error states | NOT RUN through the fork. No device checksum, RAM initialization or allocation proof. |
| Basic restart and retirement | Simulated ACK and disconnect | NOT RUN. Restart completion unverified. |
| Other operations | Outside this experiment | No individual addressing, programming-mode change, reset, firmware transfer, application, parameter or association download, DCA bus transfer or Secure qualification. |

The partial ETS observation and the two ETS simulator transfers from
Task-158 are separate reference inputs. They cannot supply missing
physical editor requests or prove a complete application download.

## Reproduction and independent checks

On macOS arm64 with Rust 1.99.1, the following tests used the local fork
at `4d296af` and only owned UDP loopback peers. The build output went
to a private target directory. No KNX interface was used.

```sh
cd private/worktrees/task151-connected-management
test "$(git rev-parse HEAD)" = 4d296afb0906d17b6724b56c912f2e9e3f6680a5
git diff --exit-code HEAD
cargo test --locked --offline --no-default-features --features dpt --test test_property_write --test test_management_session -- --test-threads=4
```

All 14 session and nine property-write tests passed. In
`target_nak_after_write_dispatch_preserves_unknown_and_does_not_retry`
the peer sees one write and sends a NAK. The client returns `TargetNak`,
retains `OutcomeUnknown` and closes without replay. In
`silence_rejection_budget_and_noise_all_preserve_uncertainty_without_retry`
silence yields a deadline and rejection retains the tunnel status.
Neither result establishes that the target stayed unchanged.

From the editor root at `67d2b42c85b6251c1d89a71056943ba78a9a822f` the
following offline commands passed. The second command requires the pinned
private plan and transcript. Ordinary workspace tests need neither.

```sh
cargo fmt --all -- --check
cargo test --locked --offline --test task020-guard task022_evidence -- --include-ignored
cargo clippy --workspace --all-targets --locked --offline -- -D warnings
cargo test --workspace --locked --offline
```

The workspace passed 58 tests and skipped the private case by default.
All three focused cases passed with private inputs enabled, including
the two public tests also counted in the workspace. The [review code](../experiments/task020-guard/task022_evidence.rs)
calls the guard's real plan validator. It checks the operation, digest,
ordered states and timestamps against expiry. Missing, duplicated, reordered
or mismatched records fail. The evidence tests have no approval or device
execution capability.

Private review directory `task022-poc-b-20261229/` contains the following
logs. Run `python3 -B private/evidence/task022-poc-b-20261229/review_sources.py`
for the independent source and route comparison with the private archive.
The installed-file comparison used
`python3 -B private/evidence/task022-poc-b-20261229/compare_installed.py`
on the development Mac.
The first local compile failed because the SHA-256 output lacked a lower-hex
formatter. The corrected test formats each byte explicitly.

| File | SHA-256 |
|---|---|
| `fork.log` | `a98a9da02919c3f9b7b127516d0e8905f3382e7ceae68c7b223bd96ff57604f3` |
| `editor-retest.log` | `535b7cbf819e5adcb53fed2e7ece7ca5ea2e9f8af6020f42aea221a415e6e207` |
| `review_sources.py` | `2d2e27c284313a9502490974638b2ecfb2733c3bb469aed2322a00b50d7ce22c` |
| `provenance.log` | `2d0ce88cc5b33fe8963c8c6ae5061f1bd948dce24db8165f4153109a2e3b086f` |
| `compare_installed.py` | `4120fcc7354b8a807ebcabddd2069d8ba1bcb3be5d11e4c94f961db510a1d6cc` |
| `installed-comparison.log` | `744e695e87b4b73100664a282d88fc17664ee346e559f514da64c0518ad756b9` |

## Result, review and next decision

AC-002 is met for the selected services. AC-001 remains open for an
isolated reference sequence. AC-003 remains open for reproducible physical
execution tied to the running image. The offline checks are reproducible.
Generic KNX behavior stays in the fork. The editor changes only test
evidence. No fork publication, dependency change or phase approval occurred.

Before TEST-001, register an isolated line, gateway and exact test device
under the [bench policy](REFERENCE-INPUTS.md). Record the power and recovery
arrangements, executable provenance, exclusive route, immediate identity
check and a fresh human-approved immutable plan. Verify eligibility for that
specific device without carrying over the old selector or values. Retain
a redacted service trace of initial read, approved write, independent
readback, conditional restoration, final readback and both cleanup outcomes.
Stop on uncertainty and keep the route quarantined for operator review.

Independent agent review of the transcript tests and report passed. Human review and
hardware authorization for a new bench remain outstanding. This result
does not unlock [Task-027](../tasks/Task-027.md) or the [PoC gate](../tasks/Task-028.md).
