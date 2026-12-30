# Task-010 retained product dependency records

This supplemental offline test checks one retained Windows 26300 edit profile.
It does not complete TEST-002 or authorize execution. Task-010 remains Blocked.
The complete guest window was compared separately. This test reads one
explicitly supplied original log. No Windows or vendor process runs.

The approved 59,876-byte log has SHA-256
`a00adec2a5036acc45e682b3845ab493ce23ecccbe49eefced484fe6406bb24a`.
No transcript, private path, timestamp, run ID or vendor payload is included here.
Expected record bodies are constructed from public producer formats and assembly
metadata. The synthetic fixtures use unrelated fixed timestamps.

## Producer and independent expectations

The reviewed producer revision was `81fdd4da412eacfccf5d773d88a5381d88be6dba`.

| Source | SHA-256 |
|---|---|
| `ProjectConstructorProbe.cs` | `1db8a1b2731a8dd45e2f6eb9bdac5297057034fd25c788bbdd6888b38a57ac0b` |
| `OriginalProductImportProbe.cs` | `654f528e05579f40aba2b6f9d4a1b53a33532ab93309cfefa3ab395d1336a54f` |

The producer's `ProductDependencyReferencePolicy` requires the exact assembly
identity and private staged filename, rejecting dynamic, reflection-only and
GAC references. `Audit` emits its decision after the load. `ResolveProductDependency`
emits the held hash after its reference check. `ResolveProductLoggingLegacy`
records the exact legacy logging request, CLR policy, fixed source-policy target
and returned assembly. A null requester remains `NULL_UNKNOWN`. It establishes
no caller identity. The test cannot independently inspect those runtime facts.

The test reuses `audit_guest_run.events` and `check_host`. The UTF-8, control character,
timestamp, chronology, 65,536-byte, edit lifecycle, fault and independent 45-pin
Windows-profile checks remain required. It additionally compares all eight
retained `PRODUCT_IMPORT_DEPENDENCY_AUDIT` records against the public identity/hash
pairs, the single CvNext resolution, the logging alias and return, their order
and exact multiplicity. The terminal summary must retain 59 checked load events
and 42 compacted healthy nondynamic logs. Extra fields and unknown records within
these selected families fail the comparison. The fixture does not require a
CryptoXml load merely because that assembly was pinned.

Before implementation, changing the retained DotNetZip audit's held hash left
the existing general host check satisfied. The focused regression now
requires rejection of that change.
Synthetic cases cover each observed identity/hash, cross-swaps, each missing or
duplicate selected record, order, alias mismatch, contradictory flags, injected
GAC/reflection/origin fields, input-pin changes and malformed or oversized data.

## Reproduce

Run these checks from the repository root without private inputs.

```sh
python3 -IB -m unittest discover -s experiments/dca-constructor -p test_guest_dependencies.py -v
ruff check experiments/dca-constructor/test_guest_dependencies.py
ruff format --check --line-length 100 experiments/dca-constructor/test_guest_dependencies.py
git diff --check
```

To include the one approved historical file, independently set
`TASK010_DEPENDENCY_LOG` to its absolute local path in the Python command's
environment. The test opens a regular, single-link file without following its
final symlink, reads at most 65,537 bytes, checks held metadata for concurrent
changes and requires the exact approved SHA-256. It reads no sidecars or other
private files. Ordinary discovery skips that case when the variable is absent.

## Limits

This is correspondence of retained claims with reviewed metadata and input pins.
It cannot authenticate the producer, inspect loaded bytes or establish absence
of ETS, service access, network traffic or direct vendor paths. The 42 compacted
healthy records cannot be reconstructed from the summary. Other audit families
and separate observations of module origins are outside this comparison.
The check grants no runtime authorization, clean-machine qualification, Task-010
acceptance or phase decision. No Windows or hardware test is performed here.
