# Task-158: Qualify the selected Glass Lite download profile

| Field | Value |
|---|---|
| Task ID | Task-158 |
| Status | Done |
| Stage | PoC input qualification |
| Component | knx-editor / product-download compiler |
| Dependencies | Task-154 |
| Required phase gate | None |

Establish the product-specific evidence needed to compile and load the
selected Glass Lite project/11 application. Investigate the absent RAM
payloads, allocation/property mapping, property comparison representation,
and conditional or module activation. Distinguish values present in the
registered manufacturer input from independently observed ETS behavior and
from generic KNX protocol rules. Preserve conflicting or incomplete evidence;
do not guess executable bytes or steps.

The owner-authorized ETS observation in Task-021 is incomplete and cannot by
itself establish a full download sequence. Task-155's matched application
identifier and mask narrow identity uncertainty but do not prove the exact
archive, configuration, hardware variant or fingerprint.

Acceptance requires reviewed primary or independent reference evidence for
the selected profile, reproducible offline input hashes, explicit unsupported
cases, and sufficient qualified information for Task-024's image work and
Task-021's applicable primitive selection. This task creates no device write,
does not write to the device or publish manufacturer inputs or private captures.
The owner subsequently authorized using the production ETS project, scoped
exclusively to device `1.1.231`; preserve unrelated project data and settings.

## Qualification checks

Work through these in order; an observation closes a check only to the extent
that it actually establishes the stated behavior. Keep actual device/project
data private and record INCONCLUSIVE where a comparison lacks a known input.

- [x] Reproduce and independently review the new 1,024-byte snapshot against
  the pinned trace and archive; identify coverage and differing offsets without
  interpreting unknown production parameter values.
- [x] Record the owner-confirmed hardware separately from the ETS selector
  and trace both catalog entries to the application.
- [x] Export two isolated ETS project states with the 4-fold selector and
  one intentional change to startup time.
- [x] Verify the exported application identity, parameter difference and
  recorded group object activity for the two isolated ETS projects.
- [x] Classify the ordered application definition differences between
  9BDB and D12F and test their conditional branches against the A/B trees.
- [x] Obtain and compare independently compiled segments and parameter
  activation for both states on the exact profile under test. Keep the
  production installation out of the controlled comparison.
- [x] Qualify the two absent RAM payloads and their allocation/load behavior
  against primary evidence or the controlled ETS reference.
- [x] Cross-check the `0x80` EEPROM allocation attribute against an approved
  property-based conformance test and the observed PID5 exchanges.
- [x] Resolve the PID78 comparison representation and remaining checksum
  behavior from authoritative evidence or a sufficiently complete controlled
  trace. Keep unresolved behavior explicitly unsupported.
- [x] Establish the profile's applicable load sequence and generic primitives
  from complete enough independent evidence, with identity and path limits.
- [x] Review the evidence and reproducibility against the acceptance criteria;
  identify any cases that must remain unsupported before requesting acceptance.

Any further live operation requires applicable owner coordination. These checks
do not authorize a device write or access to unrelated project objects.

## Completion record

The owner accepted the bounded qualification on 2026-12-28 after review
of evidence commit `3ca97eb2db14845222b4cc58b7749fddc0b2885b`.
The acceptance covers the two offline startup vectors and the observed
service inventory. It grants no device access or write authorization.

**Technical review PASS for input qualification.** The [controlled
results](#controlled-ets-transfers-2026-12-28) below supersede the earlier
progress reports. They give Task-024 a reviewed A/B vector for the selected
D12F parameter segment and Task-021 an inventory of required services.
ETS compiled 9BDB. Only the explicitly checked projection connects that
observation to D12F. The two fingerprints remain distinct. No executable
plan, independent download, device qualification or phase gate is approved.

### Prior investigation

The registered archive and selected application member were rechecked against
their Task154 SHA-256 pins. The two RAM segment declarations have no `Data`
payload; the input does not establish whether they are generated or filled.
The load procedure's property-78 comparison contains ten bytes, whereas
Resources v01.10.01 §4.3.28 defines `PID_HARDWARE_TYPE` as six bytes. The
relationship remains unresolved; no truncation is assumed. The procedure
also uses allocation checksum flag `0x80`, whose property-based semantics
remain unqualified as documented in Task-021. These findings are structural
evidence only, not downloadable bytes or an executable plan.

An independently produced ETS reference for the exact selected application is
a candidate for resolving these gaps. Its ability to expose the needed
compiled data has not been established. The owner initially deferred the
production project and subsequently authorized access limited to `1.1.231`.

The owner-authorized ETS capture was subsequently inspected offline against
the corrected cEMI layout and primary application-layer definitions. It
contains 20 positive classic MemoryWrite confirmations to the selected device
and 20 matching MemoryResponses, with exact address, length and data equality
in capture order. The observed write counts are 1, 10, 15, sixteen blocks of
52, and 30 bytes. This supports the observed traffic and service-internal
responses, not independent readback or a complete transaction trace.

The observed writes cover all 364 bytes of candidate segment AS-4400 and all
498 bytes of AS-456C, but only 11 of 513 bytes of AS-4000 and 15 of 511 bytes
of AS-4201. No direct writes to the two RAM segments were identified. The two
complete observed segment snapshots differ from the manufacturer archive
baselines; their actual contents and configuration remain private. These
observations do not resolve RAM omission, profile activation or checksum
semantics. Independent review reproduced the pair and coverage counts; no
physical operation was performed during analysis.

A further offline count of positive link confirmations in the same pinned
capture found four property-based absolute data-allocation events with memory
attribute bit 7 set, and one with it clear. One stack-allocation event had the
bit clear. The decoder used the ten-byte load-event layout in Management
Procedures v02.01.02, pages 139–140, and selected property 5 writes to the
observed target. This shows that ETS sent those event payloads on this run;
link confirmation alone does not show device acceptance, checksum behavior,
or justify enabling this attribute in an independent download.
Reproduce with `python3 private/evidence/task158-trace-reference-20261113/count_allocations.py`;
the private script SHA-256 is
`148055325229183a8e72e290bc52f5b389c1605741b5d8bb9151a295eb176680`.
For each of these six confirmations the next observed PID5 response with the
same object and selector returned `02`; Resources v01.10.01 defines load
state 2 as `Loading` (page 294). The separate pinned-capture check
`python3 private/evidence/task158-trace-reference-20261113/count_allocation_responses.py`
(SHA-256 `6907f8993b1d2c71480606a4515e5df98edd8ee915baf1bef1d7f15f0c3d5b67`)
reproduces the ordered associations. This is evidence of a subsequent state
response, not proof that the checksum was calculated or verified; the capture
still lacks the original outbound ETS packets and a complete procedure trace.

Two observed PID78 reads and their matching six-byte responses have identical
values. Those bytes equal the first six bytes of the candidate's ten-byte
inline comparison data. Independent review confirmed the selectors and prefix
equality. The remaining four bytes and ETS comparison semantics are still
unknown; this observation does not justify truncation.

Further primary-source review narrows the uncertainty. Configuration
Procedures Management v02.01.01 maps `LdCtrlCompareProp` to
`DM_InterfaceObjectVerify` (page 73, load-control implementation); Management
Procedures v02.01.02 §3.26 describes reading the selected property and
comparing the returned value with the supplied data. A mismatch or missing
response is an error. The project/22 schema defines `InlineData` as
`xs:hexBinary` without a length restriction and defaults `Count` to one.
Neither source establishes how ETS handles this candidate's ten-byte value
against the six-byte property response. The prefix match therefore remains
INCONCLUSIVE, and no executable comparison rule follows from it.

The observation was reproduced and saved as private, pinned reference
artifacts under `private/evidence/task158-trace-reference-20261113/`. The
offline extractor SHA-256 is
`68c34ba53b311d03cf62614773fda062395f969f6816bc88031c2ec464df0fc6`;
its report SHA-256 is
`b0666516fc75aeae203ee426b229d90638d1c985587dd293b85083ef4d406cbe`.
An independent reviewer re-parsed the capture and verified the source pins,
pairing, coverage, private artifacts and stated limitations. This is a bounded
reference observation, not a general packet-parser qualification or complete
download image. No manufacturer input or actual configuration was published.

## Coordinated read-only snapshot — 2026-11-13

After the owner confirmed the bus was free, the Task164 diagnostic from local
fork `cff2be7d7a80097e51eb9ee498efbab3128b4c7e` read the concrete address
range `4000`–`43FF` on `1.1.231` through the selected gateway. Mask `0705`,
application object type 3 and program identifier `0083009013` matched before
the memory requests. All 1,024 bytes were read in 86 standard-frame blocks;
device cleanup was locally confirmed and gateway cleanup remotely confirmed.
No writes were performed. The private stdout SHA-256 is
`843b460077b6bd83ee67ab8fe49cf6a33a290a6e7966e00e86c91431bb24927e`;
the example binary SHA-256 is
`c24fd88c4030cbd3de76715ed434e8b28521b5d8f39aab5536ed55121435a5ad`.

All 11 bytes previously observed in candidate segment AS-4000 and all 15 in
AS-4201 matched the corresponding snapshot offsets. This is a current raw
memory observation and partial cross-check against the ETS trace, not proof
that the full range is the correct compiled image, writable, dynamically
allocated as assumed, or sufficient for a download. Data remains private.

The pinned offline comparison
`python3 private/evidence/task158-trace-reference-20261113/compare_snapshot.py`
(script SHA-256 `7d9bca22debccdd293c0fcbd4835dccdfc149d63f8427005382353efb4b88aa1`)
reproduced the trace overlap and compared all 513 and 511 respective bytes
with the registered archive: 16 and 10 bytes differ. An independent reviewer
repeated the comparison and separately decoded the pinned XML and snapshot,
confirming the counts and uniqueness of the captured offsets. These differences
do not identify parameter settings or qualify a downloadable image.

## Owner-scoped ETS reference observation

The owner authorized access to the production ETS project exclusively for
device `1.1.231`. In the existing ETS 6.4.1 session, that device's displayed
`Geräteanlaufzeit` was 2 seconds. The first two bytes of the previously
captured AS-456C segment match the unsigned big-endian encoding of 2, the
candidate's declared `startupTimeout` default. This is one consistent
observation, not an independent controlled change, proof of the parameter's
absolute mapping, activation or complete image. No project parameter or device
was modified during this observation.

The selected device's `Geräteausführung` currently displays
`BE-GTL2Tx.01 NEUTRAL 2-fach`, while the owner previously identified the
hardware as `BE-GTL4Tx.01`. Offline inspection of the pinned application
shows that this display is a configurable `DeviceType` parameter; its 2-fold
and 4-fold product variants reference the same application but select
different conditional branches. The display alone does not establish physical
hardware identity. No setting was changed.

## Profile cross-check, 2026-12-24

The owner confirmed the **BE-GTL4Tx.01 (4-fold)** hardware for the scoped
device. This resolves the owner identification question. Keep the earlier
2-fold ETS observation separate. The physical label was not inspected and
the selector was not changed. Neither the live application ID nor the
observed parameter value identifies the exact installed hardware on its own.

### Choosing the controlled reference

The pinned Task154 archive links the 2-fold product via hardware H-144-1
and the 4-fold product via H-142-1 to the same application. In that
application, P-2 (`DeviceType`) has no direct memory child. Its default
and enumeration value 0 correspond to the neutral 2-fold option, while
4 corresponds to the neutral 4-fold option. Its single reference occurs
in 26 `choose` selectors. The display is consistent with a default, but
does not tell us how the project acquired that value.

P-3 (`startupTimeout`) and P-2 each have a direct placement under PB-1
in the channel-independent block. P-3's only parameter reference has no
value override and no matching condition or assignment edge. Its unsigned
16-bit field starts at byte and bit zero in AS-456C. No other declared
memory field starts in the first two bytes. The selected application has
no module definitions or instances. The archive baseline starts with two
zero bytes, whereas the captured pair is consistent with the displayed
default when read most significant byte first. The display and capture
are separate observations. They do not prove the mapping.

For a controlled comparison, use the **same** 4-fold product and explicit
4-fold selector in both isolated reference configurations. Record the
application identity, effective inputs and segment coverage for each.
Change only P-3 from 2 to 3 seconds (both within 2–240). Compare the full
compiled segments, including differences outside the predicted field.
Treat a missing range as unknown. Investigate any additional difference
before attributing it to the parameter. The prior 2-fold display and
one-way trace cannot serve as a controlled 4-fold baseline. Keep the
production project unchanged. No second compilation was available.

### Observed load controls

The check aligns the 18 consecutive XML load controls between the comparison
and restart with **18 positive PID5 write confirmations** in order. Each has
a later response from the selected device with the same object and selector
(one element at index 1). Numbers below are zero-based positions in the
existing extractor's 198-frame list, including unrelated frames.

| Observation | Confirmation positions | Observed response |
|---|---|---|
| Unload objects 1, 2, 3 | 31, 35, 39 | Unloaded for each |
| Object 1 start, data allocation, task, completion | 43, 47, 67, 71 | Loading through task, then Loaded |
| Object 2 start, data allocation, task, completion | 75, 79, 88, 92 | Loading through task, then Loaded |
| Object 3 start, data, stack, two more data allocations, task, completion | 96, 100, 104, 109, 142, 186, 190 | Loading through task, then Loaded |

All six absolute allocations agree with XML on object, subtype, start,
length, access, memory type and flags. Positions 100 and 104 correspond
to the two absent RAM payloads, respectively data (316 bytes) and stack
(one byte). Both have clear flags. The four EEPROM allocations carry
`0x80`. The three task records agree with their XML start addresses.
Each carries the application's declared PEI type and the same five-byte
manufacturer/application/version tuple, even for the two table objects.
These are values observed in this run. They establish no general rule for
omitted task fields or checksum handling.

The two PID78 responses match the six-byte prefix of the XML comparison.
The remaining four XML bytes are all zero. Equality after padding and a
prefix-only comparison cannot be distinguished from this example.

After the first allocation and before the first memory write, a PID14
read and write were confirmed (51 and 55). The write differs from the
read response only by setting bit 2 (Verify Mode). Its response matches
the write. This operation is absent from the explicit XML control list.
There is no independent restoration evidence here for Task-020.

All 20 classic memory confirmation/response pairs occur after their
respective allocation responses and before the next allocation or task.
The first segment covers offset 0 and offsets 3–12. The only two zero
mask bytes in its 513-byte XML mask are at offsets 1 and 2. This matches
the internal gap but cannot explain the unobserved tail. Neither RAM
range has an observed classic memory write. Do not infer zero fill,
preservation or a general rule to omit writes from this one-way capture.

### Reproduction and limits

Editor base `17890b47311e8adbcedbf883af2388e67b80f147`, macOS arm64,
Python 3.14.6. Run from the editor root with the private inputs above.

```sh
python3 -I -B private/evidence/task158-trace-reference-20261113/profile_check.py
```

Private experiment SHA-256
`8ccf6b7da76c94750df591762a98fc99461df170fb5bee803d5d4c26b76833e5`.
It uses the pinned extractor above, Task154 archive and application,
Task021 capture and observed AS-456C artifact (SHA-256
`e136b2c48f26002437b7e62e7c99a104a0c32f1386030e0373d3a0ad92edb850`).
The fixed-position checks passed, including rejection of seven in-memory
mutations of allocation, task, state, Verify Mode and memory evidence.
The original extractor excludes 19 TCP payloads from frame analysis.
Position matching cannot establish capture completeness or causality.
An independent verifier and reviewer each repeated the private experiment
successfully. The reviewer also checked the cited source hashes and the
scope of the conclusions. This review does not grant task acceptance.

The field checks use Management Procedures v02.01.02 §3.31.3, pp. 138–140
(extracted text SHA-256
`9f7c205ad2e598aa0a2a0f3d3f06ec627353d784eb266500a6eae3e14b05715e`)
and Resources v01.10.01 §4.2.14.7 and §4.23.2, Tables 92–93
(extracted text SHA-256
`d4edb0c46242843cd0e4e39d1767f0d420b86a34bc3b2a00d22e07c06a81ea1a`).
The property-based allocation definition specifies the disabled bit value
only. A Loaded response does not establish how the enabled bit was handled.

Overall result remains INCONCLUSIVE. The controlled comparison, RAM data
policy, PID78 comparison and checksum behavior remain open. ETS execution,
Windows tests, live reads, writes and independent download were NOT RUN
in this increment. No compiler or protocol behavior changed.

## Controlled ETS project pair, 2026-12-24

On Windows, ETS6 Home 6.4.1 (build 8718) created a separate local
project with standard topology and one catalog device. The production
project's automatic opening prompt was cancelled. The new project used
the MDT BE-GTL4Tx.01 with temperature sensor, application version 1.3.
No group addresses were assigned and no programming was requested.

The freshly inserted 4-fold catalog product initially displayed the
neutral **2-fold** selector and a 2-second startup time. This reproduces
the earlier display in a fresh project. The reference explicitly selects
the neutral **4-fold** option before either export.

| Export | Device selector | Startup time | File size in bytes |
|---|---|---|---:|
| A, `task158a2s.knxproj` | BE-GTL4Tx.01 neutral 4-fold | 2 s | 248328 |
| B, `task158b3s.knxproj` | BE-GTL4Tx.01 neutral 4-fold | 3 s | 248392 |

Reopening the local project after export A confirmed both settings.
For B, the only intentional edit was one increment of the startup control
on the same device. Both displayed values were checked before closing
the project and exporting it under a new name.
ETS reported success for both exports. Windows file properties confirmed
the names and sizes on the VM desktop. Both archives remain private.

The manual export check passed on Windows 11 with editor base
`e3c00d96d5445a950947506b28b5ea468c6f8c3f`. Independent static review
covered the UI observation record. Archive hashing and content comparison
were NOT RUN because the files remained on the VM without authenticated
shell access. The earlier one-way capture predates both exports.
Compiled segment and activation comparisons remain INCONCLUSIVE.
No physical device test or independent download was run.

Documentation checks passed on macOS with `python3 -B scripts/check_project_scope.py`
and `git diff --check`.

## Offline comparison of the controlled exports, 2026-12-28

**PASS for the project inputs.** Both private ETS6 exports use project/23.
Each contains one device. The device, catalog, hardware and program links
agree on BE-GTL4Tx.01, H-142-1 and `M-0083_A-0090-13-9BDB` (application 144,
version 19, mask MV-0705). The embedded program name says 2-fold. Both
projects explicitly store P-2 = 4, which the embedded enumeration labels
as the neutral 4-fold variant. The name alone cannot select the variant.

| Observation | A | B |
|---|---|---|
| P-3 instance | absent | explicit 3 |
| Startup time | 2 s from the declaration, consistent with the ETS display | 3 s |
| Calculated group object tree | 10 channel-independent references and one under CH-4 | identical |
| Static AS-456C data | 498 bytes starting with `00 00` | identical |

The application-level P-3 reference has no override. Its unsigned 16-bit field starts
at byte and bit zero in AS-456C. After removing B's additional P-3 instance
and the device modification timestamps, both installation XML trees agree
in element order, attributes and nonblank text. The global project XML
trees agree after excluding modification time and project traces. Five of
11 members differ in content, consisting of those two XML files and three
validation, certificate and signature members. No signature validation
was performed.

Both exports have `IsActivityCalculated=true`. The 11 ordered references
resolve to object numbers 72, 71, 0, 1, 10, 11, 20, 21, 30, 31 and 73.
This records ETS activity for these inputs only. It does not establish
which invisible parameters contribute to a download. See KNX Association,
[Project Schema v2.3](https://support.knx.org/hc/en-us/article_attachments/17389755651474)
(2024-03-01, pp. 4, 44, 47, 51–52, 64) for the scope, activity flag,
omitted defaults, group object tree and application filename fingerprint.

### Relationship to the Task-154 candidate

The application XML is byte-identical across A and B. Its filename
fingerprint matches the previously reported 9BDB. The Task-154 manufacturer
input is project/11 with fingerprint D12F. KNX Association's
[Fingerprint](https://support.knx.org/hc/en-us/articles/115003470289-Fingerprint)
(updated 2026-09-23, marked deprecated) notes that ETS versions can yield
different fingerprints for the same device. This does not explain this
particular difference or identify the program installed in hardware.

Comparing the two definitions by local element names and substituting
only the respective application ID in attribute values gives matching
Code, Parameters, ParameterRefs, AddressTable, AssociationTable and
LoadProcedures subtrees. The four present data fields (513, 511, 364 and
498 bytes) and the AS-4000 mask match byte for byte. Neither definition
provides RAM data for AS-0700 or AS-083C. Neither declares module elements.

The two master XML files have different hashes. Their MV-0705 subtrees
match by local element names, ordered children, attributes and nonblank
text. Both declare `PropertyMappedLsms=1` alongside four standard-memory
`LoadControl_M112` resources. Both describe HardwareType and HardwareConfig1
as six bytes at object 0, PID78. The application comparison still supplies
ten bytes. The second source confirms the same open questions about
resource selection and length handling.

The Dynamic subtrees differ. Only 9BDB sets
`DownloadInvisibleParameters="Background"` explicitly. Objects 19, 29,
49 and 70 declare both transmit and update flags enabled in D12F and
disabled in 9BDB. References for 49 and 70 explicitly enable both flags
in both definitions. References for 19 and 29 omit them. None of these
four objects appears in the controlled tree. These are declaration
differences, with no demonstrated effect on the compiled bytes. Keep both
application identities separate.

**INCONCLUSIVE for compilation.** Neither export yielded a separate
instance image. The static fields cannot verify a compiled 2-to-3 change,
RAM initialization, PID78 handling or the allocation checksum. The next
comparison needs independent A and B image evidence with the exact
fingerprint and covered ranges recorded. Do not substitute the earlier
production trace. KNX Association's [Device Compare](https://support.knx.org/hc/en-us/articles/360022136799-Device-Compare)
describes a comparison involving physical device reads. It was not used.
No KNX device operation, production project edit or compiler change was
performed. Task-158 remains in progress.

### Reproduction

Editor base `40f39d48ba28d8919b9126539278af6535c8432f`, macOS arm64,
Python 3.14.6. File sizes matched the Windows observations. SHA-256
values measured locally after transfer follow. The private inputs and
experiment files are excluded from Git.

| File | SHA-256 |
|---|---|
| `task158a2s.knxproj` | `a41019223544ac82cfb02b0422a2738f93a9c9d4a1efc2c5b3d3e743bf74c0cd` |
| `task158b3s.knxproj` | `eacfd7c14ebe51a8d7af21d121d30c857c56f9a8db7ad297e2552689fea8137b` |
| Embedded 9BDB application XML | `d65c293c28904692ca8e62dede65f234d4f99106320248f8b7bb29c5d252abf5` |
| Exported master XML | `db938dee781ff084aa79d4aa6074c6c9733017addab90d941d1162b479ba1473` |
| Task-154 master XML | `55721095eabdec1df0ef2e8348325a4b65fb15ee2e8354eea46363ba4e8411f2` |
| `compare.py` | `1dda5a2e484f5ea0bb5eaf82a30d9614a79511e652a75f226a0c96b28b2bc882` |
| `verify_pair.py` | `f9c62df17869723af81f3681381a597c6abe0426592170964bce91f6f6a58f4e` |
| `test_compare.py` | `188cbedd9c4a4788f990eac12cbfa5589b7f5949182a10bc8d8dcb344dfb7462` |
| `test_pair.py` | `c64c98a1cacb05cf591dd5da4eee688ce2f95133b7561799080ce5dd20329b7a` |

Run from the editor root with the Task-154 archive and private pair.

```sh
cd private/evidence/task158-ets-ab-20261224
python3 -I -B verify_pair.py
python3 -I -B test_pair.py -v
python3 -I -B test_compare.py -v
```

The pinned comparison and nine tests passed, including synthetic archive
and XML checks and negative controls on in-memory copies. An independent
offline check reproduced the input hashes, selector, startup overrides,
program identifiers and static data comparison.

## Application definitions and conditional activity, 2026-12-28

**PASS for the structural comparison.** The private experiment compares
12,958 elements in order in each `ApplicationProgram`, including attributes,
child counts and nonblank text. It compares local names across the two
schema namespaces and substitutes the program ID in attribute values.
The scope excludes translations outside the program and does not establish
that the two fingerprints are interchangeable.

In addition to the name, hash, object flags and download option above,
the following differences account for the remaining changes.

| Area | D12F to 9BDB |
|---|---|
| Two color types | A 56-bit text declaration with a pattern naming RGB or HSV becomes a corresponding `TypeColor`. Each type has 18 parameter declarations. |
| Labels | 862 object references and 14 parameter blocks move the numeric text marker to a separate parameter reference and use marker zero. |
| Dynamic display | 18 single-space separator labels become empty, seven separators add a ruler hint and two `ParameterBlockRename` elements become `Rename`. |

The ordered `choose`, `when`, `Assign`, parameter placements and object
placements agree after ID substitution. The two changed color types are
absent from the reached parameter placements, assignment endpoints and
selectors in both trials below. This does not establish how inactive union
members affect memory.

### Two interpretations checked against the exports

The experiment uses the numeric conditions, all matching branches, fallback
and nesting described in KNX Association,
[Design Dynamic Structure](https://support.knx.org/hc/en-us/articles/360000129420-Design-Dynamic-Structure),
section 3 (updated 2026-09-01). Reference overrides follow the distinction in
[Restrictions on the dynamic structure](https://support.knx.org/hc/en-us/articles/360000160180-Restrictions-on-the-dynamic-structure).
The second input definition receives the same two sets of instance values
by local reference suffix. ETS exported only the 9BDB pair.

| Trial on both definitions, both inputs | Parameter placements | Ordered group objects |
|---|---:|---|
| Evaluate even an unplaced, unassigned selector from its declared default | 156 | 12, including an extra object 79 |
| Evaluate a selector only after reaching its placement or an assignment to it | 154 | All 11 match the ETS tree in order |

The only selector that separates these trials is P-466 R-2726. Neither
placement is reached with P-464 at 2 and P-465 at 0. Using P-466's default
anyway selects the brightness input and P-467 and P-468. Both exports
contradict that extra object. The second trial reaches 95 choices, six
with two matching branches. All ten reached assignments copy a value
already present at their target. The A/B runs differ only at P-3 in the
projected parameter list. Of the 154 placements, 60 have `Access=None`
on the reference or its underlying parameter after applying overrides.

**INCONCLUSIVE for compiled activation.** Object agreement cannot determine
how ETS handled those 60 placements, inactive defaults, or assignments
that would change a target. No generic rule follows from this single
unplaced selector. The missing RAM data, PID78 representation, allocation
attribute and complete procedure remain open. No live or Windows operation
was run for this experiment.

Editor base `a147f9254cd5d4140fe79873f9293e69d6b80f0f`, macOS arm64,
Python 3.14.6. Reuse the pinned inputs and scripts above.

```sh
cd private/evidence/task158-ets-ab-20261224
python3 -I -B profile_scope.py
python3 -I -B test_profile_scope.py -v
```

Both commands passed independently on repeat. Eight tests include seven
negative controls covering a conditional change, a label target, a color
space, the extra object, an assignment, an unsupported test and a duplicate ID.
Private script SHA-256 values in command order are
`928894ae464537b28a06e222c0fa348f2622f40836db5c143d7ae90b6875c365` and
`4ebe80e79564dded8752a304ff4293d6165bca45ef29a457386c66388229eb15`.

## Receive-side continuity and observed services, 2026-12-28

**PASS for continuity on the recorded side.** Rechecking the pinned
Task-021 capture accounts for all 223 TCP packets from gateway port 3671.
The three streams contain 3, 3 and 217 packets. Sequence numbers advance
without a gap or overlap from SYN/ACK through FIN/ACK in each, counting
control flags as in [RFC 9293 §3.4](https://www.rfc-editor.org/rfc/rfc9293.html#section-3.4).
All 19 packets skipped by the previous extractor have **zero** TCP payload
bytes. Each other payload holds a single length-matched KNXnet/IP message.
Of 198 tunnelling requests, 191 concern the selected individual address
pair. This check excludes all other address pairs.

| Selected exchange | Count and order on the recorded side |
|---|---|
| Transport connection | One positive connect confirmation at position 1 |
| Preflight | Descriptor 0, PID56, authorization exchange, PID11, PID12 and PID78 twice |
| Load and memory | 18 PID5 writes, PID14 read and write, and 20 classic memory writes interleaved as recorded above |
| End | Basic restart confirmation at 194, disconnect confirmation at 196 |

The 47 exchanges between connection and restart each have four records
in order. They are the positive data confirmation, incoming transport ACK,
incoming response and positive confirmation of the return ACK. Both
directions follow the four-bit sequence from zero with two wraps. The
next numbered confirmation is the restart. No incoming transport ACK
for that restart occurs in this sequence. Restart success remains unknown.
Do not infer any authorization value or a reusable credential from this run.

The PID56 response reports 55, consistent with the separate Task-162
observation. The largest selected cEMI information length is 55. This is
compatible with the observed 52 data bytes in a classic memory write.
The interface and complete router path still require independent qualification.

The observed allocation of both RAM ranges without a corresponding
classic memory write is now supported across the contiguous receive
sequence. The check cannot establish internal initialization, the original
outbound requests, the effect of the EEPROM attribute, a comparison rule
for PID78, or the absence of any unconfirmed attempt. No execution policy
is inferred. Task-158 remains open.

Use KNX Transport Layer v01.02.03 Figure 3, Application Layer v02.01.01
page 10, cEMI v01.04.02 §4.1.5.3.2 and Resources v01.10.01 §4.3.7.
The first three extracted texts in `private/evidence/task016-specs` have
the following SHA-256 values.

| File | SHA-256 |
|---|---|
| `tl_peer.txt` | `426d25f667dc8bc3ffa2d7e586424c2b407cc5c838a08581f546bcb0f2981ff8` |
| `app_peer.txt` | `f2467f793bfb07f470bc823911099ce2ac841a986ff6cb3bb4eac0afee763517` |
| `emi_peer.txt` | `9465b8ceaf06ab47cf66b60563404cfa2a53d5b4fec3c04a9b44b1a576dd7c6b` |

Editor base `84154e7c90add02a9bceac2dee2d24d7032b926a`, macOS arm64,
Python 3.14.6. Run
`python3 -I -B private/evidence/task158-trace-reference-20261113/continuity.py`.
Private script SHA-256
`db227b62c80c74a4ae75841c23b7952786d4812260a3b5a383d76903a3008c04`.
The experiment reuses the pinned profile and capture checks above and rejects
seven in-memory mutations. No Windows, simulator or device operation was run.

## Allocation controls in the KNX conformance tests

**PASS for the presence of the attribute in a property-based test.**
KNX Test Suite Supplement G, Load State Machines Tests v01.02.01,
§2.3.1 pp. 12–13, prepares an association table by starting the load
and writing an absolute EEPROM data allocation with attribute `0x80`
via object 2 PID5. The expected response is Loading. The same preparation
appears on pp. 15, 17, 20, 22 and 24. The event on p. 10 belongs to a
different starting state and is excluded. The checksum description on
p. 13 appears inside the bracketed memory alternative. The property
example itself contains the flag. This is independent evidence for the
wire value used in the selected observation, including position 79.

KNX Cookbook, Load Controls v01.00.02, pp. 8–12, distinguishes data and
stack allocation from task setup. Its two table examples identify the
EEPROM flag as enabling checksum control. It shows two RAM allocations
with the flag clear. Its application EEPROM record on p. 12 contains
an enabled flag but the explanatory text describes a disabled one.
The Cookbook is guidance outside the approval procedure. Its S-record
checksum concerns the file record only.

The Cookbook describes a comparison of up to ten bytes against the same
number of property bytes (p. 9). Its example on pp. 10–11 selects one
element of object 0 PID78. Ten bytes remain in the raw record after the
selector, ending in four zero bytes. The annotated example groups only
nine as data and shows the last zero separately. This does not define
the effective comparison length for the candidate's XML. Do not infer
truncation or padding from the zero suffix.

**Checksum responsibility.** Management Procedures v02.01.02 §3.31.3.3
(p. 139) requires checksum calculation on LoadCompleted. Resources
v01.10.01 §4.23.2.3.2, Tables 92–93 (pp. 294–295), places applicable
calculation in the server's load state machine. It allows LoadCompleting
and requires that intermediate state for a transition taking over two
seconds. The three observed completion responses were Loaded. These
responses cannot prove which bytes were covered or that calculation
succeeded internally. The completion event carries no client checksum.
Section 3.31.3.4 still specifies only the disabled bit value for the
property-based allocation. Explicit support for sending the enabled
attribute remains unqualified.

**Profile scope correction.** The earlier Configuration Procedures
v02.01.01 p. 73 mapping for `LdCtrlCompareProp` is in §3.9.3.2 for mask
57B0. Section 3.9.2.2.2 (pp. 67–68) uses the EEPROM attribute in a
property procedure for mask 5705 and includes a user RAM write from
program data. Neither example defines the 0705 procedure. Do not import
its RAM write or comparison semantics. The extracted text SHA-256 is
`6643e6573c32db7d09a9769b0cf9bdff0a75ac7abcdf4ed78d6faffab500d3f4`.

The private inputs are from KNX Standard v3.0.0. On the editor base above,
run the following from the root. PDFKit reported a CoreGraphics warning
on the Cookbook. The relevant example pages were also checked visually.

```sh
reader=private/evidence/task024-primary-additional/pdf-read
for pdf in private/downloads/The*/02*/02_03_01*.pdf private/downloads/The*/08*/08_TSSG*.pdf
do
  shasum -a 256 "$pdf"
  "$reader" text "$pdf" | shasum -a 256
done
```

| Document | PDF SHA-256 | Extracted text SHA-256 |
|---|---|---|
| Load Controls | `55e630a170c64ed1945c88b209d1ace22755568235ebe5438654d7489d99237e` | `930a3c17e4098a0ac07c20adf49e856ec9d8c646fe7a0cb087cb5dc63ad9f4f6` |
| Supplement G | `95600338828dc980cf69b27e2c89fad491b2d0a7fbdb24442f53540e01e03f3e` | `0c516d0d07187234f8a5d5c9c475efd26670a678b24c63a4188687a71549dd29` |

## Controlled comparison points, 2026-12-28

**PASS for static selection.** The 154-placement trial reaches 94 direct
memory parameters, eight members in eight distinct unions and 52 parameters
without storage. All ten assignment targets lack storage. Across the whole
definition, 187 direct declarations and 52 union containers name AS-456C.
None points into either RAM range. Counting each container once and using
the 16-bit DPT-9 width in both master files for the two float declarations
gives 2,087 distinct declared bit positions in 272 bytes. The calculation
uses eight times the byte offset plus the bit offset. It checks container
bounds and overlaps without choosing any union member for compilation.

Of 113 aligned direct eight-bit fields, 44 have a placement in this trial.
Among these 44, 23 have effective access `None`. Thirteen of the 23 have
a projected value different from the static byte. Four distinguish **three**
possibilities at once. At zero-based offsets 13, 61, 109 and 157 the static
byte, parameter default and reference override all differ from one another.
The same four locations distinguish the alternatives for both inputs on
both definitions. Check these positions in each independent compilation
as well as the startup field at offsets 0 and 1. Record missing coverage or
a fourth value explicitly. Even agreement at all four locations would
leave other parameter types, packed fields and union precedence unresolved.

Editor base `dcf87add9905a5bbe6c756536cc7df7acdcbc89c`, macOS arm64,
Python 3.14.6. The private checks use the pinned inputs and projection above.

```sh
cd private/evidence/task158-ets-ab-20261224
python3 -I -B probe_scope.py
python3 -I -B test_probe_scope.py -v
```

Both commands passed. The six tests include a collision, an out-of-bounds
offset, a changed segment, loss of a distinguishing value and an unknown
float encoding. Script SHA-256 values in order are
`da7effe89bd98997c735b1cc9d97ace942bb9f96cf58e5d43ed2e06d88cf13f6` and
`b652d36f655ee7cfdf4659147780a27acd92b7af79889e8b9b2c843712c72763`.

### Independent simulator preparation

The private reference uses
[knx-sim 0.12.0](https://github.com/tmbo/bussard/tree/849c79b9da224f4e36e08e3b62dbd928a254b6f1/knx-sim)
as an external test tool. No editor or fork dependency changed.
The pinned archive and standalone lockfile SHA-256 values are
`8f550ee57aba806155074bafbcf453cac1d737e97058097b7572b8ab5375e082` and
`a78a4acb5940844f77f61e15c437f8dc8cf3031ceefef27e858005ca3549776d`.
Source review matched 55 Rust files to the archive. The initial Cargo
fetch used the network. Subsequent locked offline release builds for
macOS arm64 and Windows x86-64 and six selected simulator tests passed.
Both native startup checks produced only a 24-byte capture header.

Use the same export A as the static product source in both scenarios.
The ETS instance supplies the configuration. Each scenario starts
unloaded on IPv4 loopback with one simulated device. The six-byte PID78
and PID56 value of 55 are explicit test inputs. The simulator seeds PID78
from product data by default (`src/device/build.rs`). Its absolute allocation
decoder retains start, length and subtype and discards access, memory type
and attribute (`src/device/sys7_lsm.rs`). A successful exchange could
show how ETS behaves with those inputs. It could not establish a general
PID78 comparison algorithm, device checksum behavior or RAM contents.

The private directory `private/evidence/task158-loopback-20261228`
contains `setup.md` with build commands, platform and toolchain, and
`setup.sha256` with seven package hashes. From that directory run

```sh
shasum -a 256 -c setup.sha256
python3 -I -B test_packet_inventory.py -v
```

All seven checks and eight synthetic tests passed. The inventory screens
the simulator's synthesized raw IPv4 UDP records for size, loopback,
a shared peer in both directions and distinct file hashes. These checks
cannot establish transaction completeness, scenario identity or delivery.
The manifest, inventory and test SHA-256 values are respectively
`12cea4958d1c5a207d2ebfb1869379a1630f13e1d389f83f6a5059ffea667096`,
`2db0460957263a11a50af23dcc547e46ac7133dd45bed6ebf8b80938fd318721` and
`122fb531d635e89edc9b5b7c7b1adec17a6df11dd737f94a880cef5a089c04f6`.

**NOT RUN at this checkpoint:** Windows simulator execution and controlled
ETS transfers. **INCONCLUSIVE:** compiled activation and load behavior.
No real gateway or physical device was used for this experiment.

## Controlled ETS transfers, 2026-12-28

**PASS for the selected offline evidence.** On Windows 11, ETS6 Home
6.4.1 (8718) completed two application-only transfers to fresh simulated
devices. The operator used the same separate, unlinked project as the
pinned project/23 exports, with the neutral 4-fold selector and 11 group
objects. The only intentional parameter change was one increment of
startup time from 2 to 3 seconds. The connection was explicitly selected
and checked on each run. Both ETS history entries reported completion
over the loopback interface. The simulation used no physical gateway,
individual address assignment or device. ETS generated the reference
traffic. No editor-initiated transfer was tested.

The first Windows launch failed before capture because the executable
imports `libunwind.dll`. The matching x86-64 LLVM-MinGW runtime was
placed beside the unchanged executable. Its SHA-256 is
`e186f7ff3ab6f167770e4f02753a7176e77eba1fa40d780f44fc16b6217245a8`.
The two launches used the same product fixture, PID56 and PID78 overrides
documented above. Package hashes were checked on the build host. The
private run record identifies the UI observations, file origins and times.
The project fingerprint is established by the prior exports and continuity
of the test project. The packets alone cannot identify an XML file.

| Run | UTC first to last record | PCAP bytes | SHA-256 |
|---|---|---:|---|
| A, 2 s | 09:24:10.864520–09:24:19.788089 | 38,648 | `203936870945afea3c0fa6beb1daf4225d579da64df8ef2091e7ee1d7004000a` |
| B, 3 s | 09:25:47.380841–09:25:50.277954 | 38,648 | `142bf1e5e3ce5686185b92e7fc94566bdd5d1d080b6bf87ba18fc6e993559b1d` |

### Covered bytes and conditional activation

Each run contains 19 matching classic memory write/response pairs,
covering 864 bytes without overlap. Two one-byte writes precede sixteen
52-byte writes and one 30-byte write. Uncovered bytes are unknown.
A service response is not independent readback.

| Segment | Observed per run | Result |
|---|---|---|
| AS-4000 | Offset 0 only of 513 | Same single byte in A and B |
| AS-4201 | Offset 0 only of 511 | Same single byte in A and B |
| AS-4400 | 364 of 364 | Same SHA-256 `ac08fff0d8bbc00c667ae982ad852728dd71d9be54c46a39acbb68cec5f6a920` |
| AS-456C | 498 of 498 | A `846c1197f1bb1ba719f0287ad1d4e97f11c3f0e8ca08dc402e27bc9e5b5f0105`, B `9cb2c9c45555239ad7459d7254895493d8cebedf8c7c85f49ff0d77cd1c20719` |
| AS-0700, AS-083C | 0 of 316, 0 of 1 | Separate data and stack allocations, no payload writes |

**Task-024 reference.** The only differing memory byte is AS-456C offset
1 (address `0x456D`). The two-byte unsigned field at offset 0 reads
`00 02` in A and `00 03` in B. The original static field is zero in both
definitions. Compare the complete parameter segment against the hashes
above. All other transferred bytes must remain equal for this pair.
Across the two sets of UDP payloads only the client endpoint ports and
this single byte in the request, confirmation and response differ.

For each input, the private comparison evaluates the previously checked
placements on each definition separately. It reads the observed bits
starting with bit offset zero at the most significant bit of an octet,
with multi-octet values in big-endian order. It checks 94 direct fields
and eight union members, 615 bits in 88 bytes. All remaining 3,369 bits
match the respective pinned baseline. Both projections match both
corresponding 498-byte observations exactly. The sole signed number in
this trial is zero. There is no evidence here for negative encoding.

Of the 102 projected fields, 58 differ from their original bits, including
41 with effective access `None`. The four previously identified probes
all select the reference override. For the other 44 fields the observed
bits already match the static data. Their individual activation cannot
be distinguished from leaving them untouched. The comparison does not
generalize to other assignments, selectors or overlapping union choices.

| One change to the comparison model | Mismatching AS-456C bytes in each case |
|---|---:|
| Count sub-byte offsets from the least significant end | 32 |
| Read the three two-byte values little-endian | 6 |
| Skip every restricted placement | 41 |
| Skip all reached union members | 4 |

The AS-4400 observation differs from its baseline at 96 positions. At
offsets `5 + 4 × n` for the 88 declared object numbers, the 11 active
numbers differ from the common value of the other 77. The eight additional
changes at `6 + 4 × n` coincide with active size overrides from four bytes
to one bit. The four declarations whose flags differ between D12F and
9BDB all fall in the inactive set. This correlation and the full table
hash are useful cross-checks. No general table format, pointer arithmetic
or behavior with linked group addresses is inferred.

### Task-021 service selection and limits

Each capture has 592 loopback datagrams. The four tunnel feature exchanges
and the 95 outgoing and 188 incoming tunnelling requests account for all
291 positive tunnel acknowledgements, with consecutive per-direction
sequence numbers. All 95 ETS cEMIs match their positive confirmations
after accounting for message code and source assignment. One connected
session contains 46 numbered request/response exchanges, followed by
basic restart, its transport ACK and disconnect. The earlier receive-only
trace lacks that restart ACK. Neither case proves restart completion.

1. Connect, read descriptor 0 (0705), read PID56 (55), perform the
   authorization exchange and read PIDs 11, 12 and 78, the last twice.
   PID11 returned zero elements in simulation. The earlier observation
   returned six data bytes. Require real identity checks independently.
   Never treat the simulated response as a usable serial number.
2. Unload objects 1, 2 and 3 via PID5. For object 1 start loading and
   allocate AS-4000. Read and write object 0 PID14 to set Verify Mode,
   then write the observed address-table byte, submit the task record
   and complete loading. No restoration policy follows from this trace.
3. For object 2 start loading, allocate AS-4201, write its one observed
   byte, submit the task record and complete loading.
4. For object 3 start loading, allocate AS-0700 and AS-083C, then allocate
   and write AS-4400 followed by AS-456C. Submit the task record and
   complete loading. Restart and disconnect as observed above.

All 18 PID5 requests and their state responses match the earlier observed
pairs byte for byte. The earlier checker independently ties them to the
D12F procedure, whose ordered controls agree with 9BDB. The three task
records use the application PEI and identity tuple even for the two table
objects. This establishes the property path for this reference despite
the master file's memory resource entries. The earlier linked configuration
had an additional memory exchange. Do not hard-code the unlinked counts
or the 52-byte maximum for any other input or path.

**RAM.** Both XML declarations omit data. Both controlled runs allocate
the declared ranges with clear attributes, proceed to the next allocation
and send no RAM bytes. Preserve absence and the allocation events in this
profile. No fill, internal initialization, retention or readback is implied.

**PID78.** Resources §4.3.28 defines one six-byte element. The exact
ten-byte XML constant has the observed six-byte value followed by four
zero bytes. ETS continued after both reads in each run. For offline
comparison require the pinned constant and the exact observed six-byte
response. The simulator supplied that response explicitly. The observations
cannot discriminate padding, prefix comparison or another client policy.
Other values, lengths, nonzero suffixes and generic execution remain
unsupported. Do not synthesize a ten-byte device response.

**Checksum.** The four EEPROM allocations each carry `0x80`, including
both application ranges. The two RAM allocations carry zero. The observed
completion events have no client-supplied checksum. The management and
resource clauses cited above place applicable calculation at the server.
The conformance test independently corroborates the property attribute.
Keep the exact observed flag in reference data. The simulator discards
it. Its responses cannot establish checksum coverage or validity. Sending
an enabled attribute remains unsupported in the fork pending separate
qualification. Do not silently clear it.

### Reproduction and review

Editor base `a2faa2def428fc8ff02c00173c2ee045c71cbb7b`, macOS arm64,
Python 3.14.6, Rust 1.99.1. Run from the editor root with the pinned
private inputs, previous checks and the two recordings under `receive/`.

```sh
(
  cd private/evidence/task158-loopback-20261228
  shasum -a 256 -c setup.sha256
  python3 -I -B test_packet_inventory.py -v
  python3 -I -B packet_inventory.py
  python3 -I -B captured.py
  python3 -I -B match_fields.py
  python3 -I -B test_captured.py -v
)
python3 -B scripts/check_project_scope.py
git diff --check
```

| Private evidence | SHA-256 |
|---|---|
| `setup.md` | `991ea06b7d30ef6f2969a04b6d3ec9f30630e9e4fe5a123a860acc572308838c` |
| `captured.py` | `c499a79f9c22750df12b57c9711fb75120871e759f0fa18ab83ebbcff237dc10` |
| `match_fields.py` | `a7196ba120081f376ee6b223713da6470fbc400ca2c6f20d7bda67c0abe87726` |
| `test_captured.py` | `198067ce409b57edb93c70ee5870e2391d108e0ea95074840a677f86d690286e` |

The eight new tests include truncation, tunnel sequence and ACK errors,
a changed allocation, an unexpected memory address, a changed table byte,
a scenario swap and a modified unoccupied bit. The first table mutation
showed the position check alone was insufficient. The checker now also
verifies the complete table hash. All eight passed on independent review.
Separate verification reproduced the coverage, field comparisons and
counterfactual results. Scripts and raw observations remain private.

The unchanged product parser also passed the following regression checks
with `KNXPROD_GLASS_LITE_FIXTURE` set to the pinned Task-154 archive.

```sh
cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check
cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings
cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features
cargo test --manifest-path poc/product-download/Cargo.toml --locked --offline --no-default-features registered_lite_private_fixture -- --ignored
```

**Scope.** The bounded input qualification supplies independent reference
vectors and a service inventory. The D12F projections depend on the
checked common definitions, unchanged branches and the specific two
inputs. A native D12F ETS compilation, general fingerprint equivalence,
other parameter combinations, device state, checksum internals and the
complete physical route remain unverified. Hardware and independent editor
download were NOT RUN. No manufacturer input, captures, configuration,
credentials or executable artifacts are included in this change. Task-024
implementation, Task-021 execution support and all gates retain their own
acceptance requirements.
