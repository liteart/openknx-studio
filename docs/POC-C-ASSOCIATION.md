# One Glass Lite transmit association

[Task-025](../tasks/Task-025.md) compiles a single group binding for the
[Task-024](POC-C-PARAMETER-ENCODING.md) neutral four-fold Glass Lite fixture.
The starting configuration has no group links. The result describes sparse
table contents for offline review. It carries no load sequence, approval or
device access. Applying it over a device's existing links is unsupported.

## Contract

`compile_glass_lite_association(archive, bindings, cancelled)` checks the
archive through the [GlassLiteV13 inspector](POC-C-STATIC-IR.md#glass-lite-project11-candidate)
and accepts zero or one `GlassLiteBinding`. Zero reproduces the unlinked
reference. For one link the caller supplies all five fields.

| Field | Accepted input |
|---|---|
| `object_ref_id` | `M-0083_A-0090-13-D12F_O-0_R-51` |
| `object_number` | 0, the active toggle output |
| `group_address` | Validated nonzero `knust::protocol::GroupAddress` within the pinned codec's range |
| `dpt` | `knust::protocol::dpt::DptType::Switch` (1.001) |
| `secure_required` | `false` |

The reference overrides the base size of four bytes with one bit.
Communication and transmit are enabled. Read, write, update and read on
initialization are disabled. A different reference, incompatible type,
broadcast, invalid raw address, Secure requirement or additional binding
prevents output. The summary exposes the original binding, a stable key
and an English fallback. There is no address allocation.

### Golden example

For the synthetic group `1/2/3`, the editor places the raw address from
knust in big-endian order. Offsets are relative to each segment and bytes
are hexadecimal. Gaps are omitted and must stay untouched.

| Segment | Empty | With one link |
|---|---|---|
| AS-4000 | Offset 0 = `01` | Offset 0 = `02`, offset 3 = `0A 03` |
| AS-4201 | Offset 0 = `00` | Offset 0 = `01 01 00` |
| AS-4400 | Full 364-byte unlinked table | Only offset 5 changes from `43` to `47` |

The address count includes the individual address at offsets 1 and 2.
The archive mask excludes both bytes. Connection index (TSAP) 1 is the
first group. The sole association pairs it with object number (ASAP) 0
and is therefore the first sending entry. The compiler checks the
one-octet count, declared maximum of 255 and segment bounds independently.
The count permits at most 254 group addresses and 255 associations. The
public PoC supports only the single binding above.

For AS-4400 the editor copies the immutable template. It clears the
communication bit on the 88 declared object numbers and uses the reviewed
11 active references and their observed configurations, including eight
one-bit size overrides. The header, pointers, inactive sizes and tail
stay intact. The initial byte `5A` is preserved even though the XML declares
88 objects. No extra objects are inferred. The bound case enables
communication on object 0 only. Both full outputs must match their pins.

## Evidence and limitations

The **one-link golden is a composite**. The [Task-158 unlinked runs](../tasks/Task-158.md#covered-bytes-and-conditional-activation)
supply the empty counts and unlinked object table. Both ETS runs used
9BDB. The pinned D12F archive and both exported definitions agree for the
selected effective reference and reached object set. Their identities
remain separate. The earlier [linked recording and snapshot](../tasks/Task-158.md#coordinated-read-only-snapshot--2026-11-13)
corroborate the slot gap, index order and first association. The first
pair selects object 0 exactly once. All linked object numbers in that
recording match the communication bits. The snapshot corroborates the
address and association spans only.

The private comparison replaces the complete four-byte descriptor at
offset 3 in the unlinked capture with its counterpart from the linked
recording. Their pointers and type agree. The only difference is bit 2
of the configuration byte. The group address and single-entry counts are
synthetic. No other household entries are imported. This comparison
establishes neither a single-link ETS recording nor general table editing.

| Input or result | SHA-256 |
|---|---|
| Registered archive | `c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9` |
| D12F member | `8b4142ac7d695e0d8536525a23781ecd45ddb52650d88d90627f2782eeb272a8` |
| AS-4000 mask | `3a305b8b1e6e1debba3daf71a1ff213a3f22aeaee2322ec8fe08850afb7dca84` |
| AS-4400 template | `6bda85f9af535c7c387936a45b3014d3f6af1cfefe750a42885562b94cd46592` |
| Unlinked AS-4400 | `ac08fff0d8bbc00c667ae982ad852728dd71d9be54c46a39acbb68cec5f6a920` |
| Linked observation report | `b0666516fc75aeae203ee426b229d90638d1c985587dd293b85083ef4d406cbe` |
| Projected one-link AS-4400 | `0b8debfa3af16af280c80a99db6dca226aff62b780714820a8d83b04cfdfef81` |

### Layout sources

The pinned project/11 master for MV-0705 names `AddressTable_Bcu1`,
`AssociationTable_M112` and `GroupObjectTable_M112`. KNX Standard v3.0.0,
Resources v01.10.01, pp. 223–225, 245–246 and 263–266 illustrates analogous
formats for other masks. Page 251 explicitly compares first-match sending
with System 7. Those clauses alone do not define the 0705 descriptors.
The product mask, ETS data and [Bussard System 7 notes, section 7](https://github.com/tmbo/bussard/blob/849c79b9da224f4e36e08e3b62dbd928a254b6f1/dev/system7-spec.md)
together support this bounded layout. The simulator source comment and
the notes disagree on bit 7. The compiler retains the observed states
and assigns no general meaning to that bit.

## Verification

The Rust PoC pins the [knust fork baseline](KNUST-AUDIT.md)
`287bd5c94644688ac2eb93bf09f10a37bc509e0c` (MIT) through its public
upstream URL. It is the common commit with unchanged audited source.
The local fork supplied the Git objects. The application uses only
`GroupAddress` validation, raw value and display, and `DptType` identity
and formatting. Only the `dpt` feature is active. No protocol service or
Secure operation runs. The editor's package lock has SHA-256
`5f969cd076dd29e04fc4b821dbcfd708d31c62e1be1f14796c59c2b1e3389392`.

On macOS 27.2.1 arm64 with Rust 1.99.1, use the repository's private
toolchain and provisioned Cargo cache. Set the three archive variables
and `GLASS_LITE_REFERENCE_DIR` as in [Task-024](POC-C-PARAMETER-ENCODING.md#reproducing-the-comparison).
The new private Rust tests only require `KNXPROD_GLASS_LITE_FIXTURE`.
Use an isolated `CARGO_TARGET_DIR` for the compiler.

```sh
git -C knust-fork diff --exit-code 287bd5c f85e40d -- Cargo.toml Cargo.lock src LICENSE
git -C knust-fork diff --exit-code 287bd5c cff2be7 -- src/protocol/address.rs src/protocol/dpt
python3 -IB private/evidence/task158-trace-reference-20261113/compare_snapshot.py
python3 -IB private/evidence/task025-glass-lite-20261228/reference.py
cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check
cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings
cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features
cargo test --manifest-path poc/product-download/Cargo.toml --locked --offline --no-default-features registered_ -- --ignored
cargo tree --manifest-path poc/product-download/Cargo.toml --locked --offline --no-default-features --edges features --invert knust
python3 -B scripts/check_project_scope.py
git diff --check
sh private/evidence/task025-glass-lite-20261228/peer.sh
```

The private peer test uses only the in-memory System 7 table reader
in the [Task-158 simulator](../tasks/Task-158.md#controlled-ets-transfers-2026-12-28)
at commit `849c79b9da224f4e36e08e3b62dbd928a254b6f1`. Its standalone
library includes Secure code. It is built separately and never enters
the editor dependency graph. The check allocates the three synthetic
memory regions, initializes them with a sentinel, applies only the
returned chunks and compares all 364 object bytes with the independent
files. The parser recovers zero links or exactly one one-bit transmitter
at object 0 with send address `1/2/3`. It reports no read or write flag.
Clearing the communication bit eliminates the send address. The reserved
address bytes and unused table tails retain the sentinel. No socket,
simulator server, ETS session, device or hardware verification is involved.

| Private input or checker | SHA-256 |
|---|---|
| KNX Resources PDF | `1142650dd3f9a820a47a4c710b9de829b00f145d62091423b1f69349ef138fe7` |
| `compare_snapshot.py` | `7d9bca22debccdd293c0fcbd4835dccdfc149d63f8427005382353efb4b88aa1` |
| `reference.py` | `c0b888af576ac11241db48a022d3741e17f5077f854a87f926abfffaa727865c` |
| `peer.rs` | `be873810dae3239caabd71a4b0f8ce52a08e354d296dbf54c39412707044aea3` |
| `peer.sh` | `2e719e5e2f37daa6e61c0ac3cfa052251745c1878205fa5210e64785916359e8` |

The [completion record](../tasks/Task-025.md#completion-record) identifies
the tested revision and results.
