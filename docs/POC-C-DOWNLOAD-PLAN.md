# Glass Lite offline download plan

[Task-026](../tasks/Task-026.md) combines the [fixed startup parameter](POC-C-PARAMETER-ENCODING.md),
[single association](POC-C-ASSOCIATION.md) and [qualified management services](../tasks/Task-021.md).
The Rust entry point is `glass_lite_plan::build` in `poc/product-download`.
It has no bus access. The separate proof uses an in-memory device.

## Scope and review

Supply the registered project/11 D12F archive, expected target, startup time
of 2 or 3 seconds, one non-secure DPT 1.001 binding for active object 0 and
a cancellation flag. The input is the initially unlinked, neutral four-fold
profile. Merging an existing installation is unsupported. The target carries
an individual address, six-byte serial, descriptor mask and five-byte
manufacturer/application/version. This offline selection cannot identify
the hardware variant, prove the installed XML fingerprint or grant access.

The archive is inspected once. The exact application member pins PEI 0.
The compiler checks the six segments, masks, absent RAM payload and every
attribute of all 22 ordered XML controls. It uses the same typed control list
to assemble the plan. Unknown, extra, missing or reordered operations block
output. The PID78 constant must match the exact ten-byte source. Both reads
must return the selected six-byte value. This is the specific comparison from
[Task-158](../tasks/Task-158.md), with no general truncation or padding rule.

`Plan::preview()` returns a private UTF-8 record of the complete intent,
including all memory bytes in hex, control fields, expected results, target
and fork revision. The lowercase SHA-256 from `digest()` covers exactly
those bytes including the final newline. The example appends a separate
digest line. Keep both the preview and its inputs private. Never put the
authorization key in the plan. It is an external input to a single exchange.

Inspect the preview first. Supply the reviewed digest to `Plan::review`.
Only the resulting borrowed view exposes `simulation_steps`, after comparing
the supplied target again. For a device proposal use the separate
[device review](#physical-replacement-review). Changing any write or target requires a fresh
review. Digest matching detects a different plan. It does not authenticate
a reviewer. The compiler itself issues no approval or device command. The test pins
the reviewed example digest independently and checks the returned descriptor,
serial, manufacturer, application object type and program version before
the first unload. The extra object type and program reads follow
[Task-155](../tasks/Task-155.md). The Task-158 simulation returned no usable
serial. The new peer supplies an explicit synthetic serial and application
identity for the positive case.

## Ordered example

The synthetic example selects group `1/2/3`, startup 3 seconds and a
simulated path with minimum cEMI information length 55. All numbers in the
step column are zero-based. Segment addresses below are hexadecimal.

| Steps | Intent and required result |
|---|---|
| 00–09 | Connect, descriptor 0, PID56, single synthetic authorization, PIDs 11 and 12, PID78 twice, object 3 type and version. Require the complete route bound and exact identity. |
| 10–12 | Unload objects 1, 2 and 3. Require Unloaded for each. |
| 13–20 | Start object 1 and allocate 4000. Require the reviewed Device Control value, set Verify Mode and require the exact echo. Write only 4000 and 4003–4004. Submit task 4000 and complete. |
| 21–25 | Start object 2, allocate 4201, write its three association bytes, submit task 4201 and complete. |
| 26–49 | Start object 3, allocate RAM data 0700 and stack 083C without writes. Allocate and write 4400 (364 bytes), then 456C (498 bytes). Submit task 4400 and complete. |
| 50–53 | Basic restart with transport acknowledgement, disconnect, require six seconds of retirement and separate postcondition checks. |

All four EEPROM data allocations request checksum control. The RAM attributes
stay clear. Require Loading for each start, allocation and task, then Loaded
for each completion. The 39 writes comprise 18 PID5 controls, one PID14
write and 20 classic memory blocks covering 868 bytes. No block spans an
unused gap. Bytes 4001–4002, unused entries and RAM contents remain unknown.
The 52-byte upper block length is specific to this simulated path. A
different or unknown bound stops this example before the first write.
There is no automatic splitting or alternative transport on failure.

## Device Control after allocation

[Task-220](../tasks/Task-220.md) separates the original Task-158
simulation from the [observed stopped program](../tasks/Task-027.md#device-control-evidence--2026-12-31).
The following bytes are hexadecimal. The builder selects the expectation
before review. All other 52 steps remain identical for the same inputs.

| Compiler entry | Index 15, object 0 PID 14 | Index 16, write and confirm |
|---|---|---|
| `build` (historical peer) | 00 | 04 |
| `build_stopped` (stopped program) | 01 | 05 |

Each selection keeps bit 0 and sets only bit 2. The protected material
and independent reader use `build_pinned` to reconstruct the exact plan
from its digest. A matching digest alone carries no permission. The
connected path prepares all requests before unload and requires the
reviewed one-byte result at index 15. The write response and a separate
read must both match the selected value before any memory block. A
mismatch stops the operation in quarantine. Never switch to the other
plan after observing a mismatch. Clear Device Control before authorization
and after restart remains mandatory.

The outcome at index 16 retains the write echo before the second
read. A single matching read enables the next intent. At index 17 the
journal includes a required `control_confirmation` property length and
digest inside the durable intent. The reader reconstructs this field
from the preceding step and checks the write echo independently.
The successful transcript still has 108 records. Older transcripts
without this field cannot pass the updated reader. Historical attempts
remain available for investigation and must never be rewritten.

The Task-158 peer does not independently model the physical transition
after unload. The new in-memory test explicitly seeds the property
after allocation through a fixture exchange. That exchange is absent
from the plan and the connected writer. The synthetic 05 echo and
readback cannot establish physical acceptance of the new write.

## Cancellation and recovery

- Before dispatch, discard a cancelled plan. During preflight, close any
  open session on failure or cancellation. Send no configuration writes.
- From the first possible unload, a timeout, missing response, unexpected
  state, cancellation or partial write means the device may be modified.
  Stop further commands, record the last attempted step and its uncertain
  outcome, close the session at the safe boundary and quarantine the target.
  Never retry, fill gaps, restart, resume or roll back automatically.
- After possible restart, preserve the disconnect and retirement obligation
  even if the caller cancels. An ACK does not prove restart or application
  success. Before real recovery require independent re-identification,
  inspection of load state, a known recovery image and operator approval.
  Real deployment also requires durable evidence, an approved installation, an
  exact approved plan, fresh path qualification and independent verification
  of application status, startup timing and group behavior. This PoC does
  not implement those physical operations.

## Reproduction

Use Rust 1.99.1 and the provisioned offline Cargo cache. From the editor root,
set the fixture variables as in [Task-024](POC-C-PARAMETER-ENCODING.md#reproducing-the-comparison).
Set `PLAN_BUILD` to an isolated absolute build directory, `PLAN_FORK` to
the clean Task-165 worktree and `PLAN_SIM` to the Task-158 standalone
knx-sim source. The example and the peer require only the private
`KNXPROD_GLASS_LITE_FIXTURE`. The full regression run needs the other
fixture variables too.

```sh
export CARGO_TARGET_DIR="$PLAN_BUILD/target"
cargo fmt --manifest-path poc/product-download/Cargo.toml --all -- --check
cargo clippy --manifest-path poc/product-download/Cargo.toml --workspace --all-targets --locked --offline --no-default-features -- -D warnings
cargo test --manifest-path poc/product-download/Cargo.toml --workspace --locked --offline --no-default-features -- --include-ignored
sh poc/product-download/plan-proof/verify.sh
umask 077
cargo run --manifest-path poc/product-download/Cargo.toml --example glass_lite_dry_run --locked --offline --no-default-features > "$PLAN_BUILD/preview.txt"
```

The public Cargo manifest still uses the common upstream baseline
`287bd5c94644688ac2eb93bf09f10a37bc509e0c` for group and DPT types.
The isolated proof separately checks out no code and downloads nothing.
It verifies and links the unpublished fork at
`a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0` with only `dpt` and
`experimental-management-writes` enabled. Each intent maps to a public
typed service in the test adapter. Only the simulator handles responses
as a device. Secure operations stay disabled. The [independent test tool](https://github.com/tmbo/bussard/tree/849c79b9da224f4e36e08e3b62dbd928a254b6f1/knx-sim)
has its own dependency tree and includes unused security code. Neither
the local fork path nor the simulator is an editor Cargo dependency.

The simulator checks the resulting load states, both application region
hashes and object 0's transmit address. Its allocation model discards
checksum attributes. The proof checks the retirement step's position without
waiting in real time. It cannot verify EEPROM checksums, elapsed physical
restart time, actual switch behavior or gateway interoperability. The one-link
reference combines evidence from two configurations. No single-link ETS
capture or physical download is claimed.

## Connected transport prerequisite

[Task-165](../tasks/Task-165.md) adds a separate connected Verify Mode
service for a caller-qualified path. The existing short-block API retains
its 12-byte limit. Only the new service accepts a 52-byte block with a
complete, long-capable path of at least L=55. A response verifies the
individual exchange. Independent readback and functional verification
remain necessary. A delayed long frame after cancellation can prevent
normal cleanup. Preserve uncertainty and retire that tunnel.

The Task-026 proof used fork `4cc15e1af93f5570fafc57676520f0441895b349`.
The current synthetic plan has SHA-256
`48be7bef180d86b3863e9d0a89732375e01273054117522101cfb9913eeb0cec`.
Only the fork revision changed in the preview. The old digest fails review.
The in-memory peer still exercises the codecs directly. The connected
dispatch tests run separately in the fork with a synthetic UDP peer.

## Review of a temporary replacement

For an existing working switch, call `Reviewed::propose_replacement`
with a `ProposalScope`, a complete `Readback` and the current UTC epoch
second. The PoC accepts a direct line, an IPv4 gateway endpoint and a
different starting image with all three objects Loaded. Initial commissioning
of an unloaded device is outside this particular replacement workflow.

The private record includes the exact preview and digest, gateway, route,
physical and group addresses, model, operation ID, expiry, before and
planned image digests, and hashes of the affected functions and recovery
records. The caller must supply and verify those records and show their
contents to the operator. A nonzero hash alone does not establish either
record's validity. The temporary toggle replaces the existing bindings and
receives no feedback. Manual ETS recovery is separate from execution.

The proposal also binds the exact `installed_firmware` version and
`firmware_record_sha256`. The trusted caller must independently verify
the source record, including the selected device, observation time and
reported version, and supply its SHA-256. The page displays both fields
inside the proposal. Changing either invalidates the old proposal.
The previous proposal without this line cannot be used for review.

For this proof the display token allows up to 32 ASCII letters, digits,
periods, hyphens, plus signs and underscores and requires at least one
digit. Preserve case and punctuation. Stop on an unsupported value.
This is a display constraint. Only the caller can establish the meaning
and freshness of the version or the authenticity of the evidence.
Never substitute the ETS application version, housing revision, update
package version or a firmware image offered for installation.

The successor ceremony requires `DownloadProposal::operator_review`
with the actual effects and recovery text. Each record must be nonblank
UTF-8 of at most 8192 bytes. LF is the only permitted control character.
Explicit bidirectional formatting controls are rejected. The digest is
checked over the exact bytes, including the final line ending. No trimming
or normalization occurs. Keep the immutable `OperatorReview` together
with its proposal and display each field separately as literal text.
The caller must still verify completeness and accuracy and establish
that the operator saw the material in a trusted session.

`DownloadProposal::recheck` reconstructs the record, rejects expiry and
requires byte-for-byte equality. Use an independently trusted clock and
new observations. The comparison cannot establish freshness or authenticate
the operator. The proposal is private review material. It cannot initiate
a session, approve a write, consume an assertion or replace a durable
journal. The protected service still needs to enforce those operations
and to qualify the actual route immediately before dispatch.

### Physical replacement review

[Task-183](../tasks/Task-183.md) separates the two meanings of a review.
The original plan digest continues to identify the exact offline
compiler output in historical evidence and independent readback.
`Reviewed::propose_replacement` retains the original rehearsal format.
A rehearsal cannot authorize a physical change, even when its gateway,
device, starting image and intended bytes agree with a device proposal.

For the selected hardware profile use `Reviewed::propose_device_replacement`.
The scope must have a private IPv4 gateway on port 3671, a confirmed
direct line and the three-second startup change. The trusted host
must independently qualify the actual gateway, target, profile, route,
access, timing and freshness. A private address alone proves none of
these. The immutable record includes the original plan digest, risks
and all 54 steps rendered from the same typed plan. Its distinct
`glass_lite_replacement.v2 physical_device` header and step 03 specify
a single external authorization with a level-zero requirement. This is
a restrictive stop condition for this PoC. It makes no prediction
about the response of the device. No secret is included in the plan.

The physical proposal digest covers every byte of that record.
`DownloadProposal::device_steps` requires this purpose, the matching
reviewed plan, scope, current time and complete Before evidence to
reproduce the proposal before returning a borrowed step list. The
list conveys no permission or transport capability.

Use schema 2 with an additional field `purpose` containing exactly
`temporary_physical_replacement` in the protected material. Schema 1
forbids that field. The input schema for preparation and the selection
schema remain unchanged. Both preparation and protected review derive
the purpose from those same material bytes. The challenge also checks
the protected purpose against the proposal. The two records use the
following distinct values.

| Stage | Rehearsal | Physical replacement |
|---|---|---|
| Material and page schema | 1 | 2 |
| Ready status | `replacement_ready` | `device_replacement_ready` |
| Receipt status | `replacement_recorded` | `device_replacement_recorded` |
| Journal header | `download_step_journal.v1` | `device_step_journal.v2` |

The client cannot select the purpose. It checks both the receipt type
and digest. The page checks the device record's numbered steps,
authorization policy, risks, restart and digest of the corresponding
offline preview. It shows distinct warning, acknowledgement and button
texts, then checks the displayed fields before and after the prompt.
The ready message keeps `physical_authorization` false in both cases.
A receipt only confirms recording. The loopback driver refuses a device
journal without starting a session or publishing a rehearsal receipt.

## Durable review in the offline broker proof

The [Task-027 proof](../tasks/Task-027.md) compiles the replacement adapter
into a temporary broker copy. For a first operation a verified assertion
reserves the same single-use file as the property operation.
Schema 2 includes the exact private
review text, operation kind, digest, updated public credential, assertion and
enrollment hashes, verification time and effective deadline. Keep this file
private. The earlier property record has schema 1 and blocks reuse.

Only successful persistence returns a single-use in-process witness. It
consumes itself on any recheck, including failure. The caller supplies the
reviewed plan, current scope, complete readback and trusted time. Clock
rollback or expiry, including monotonic expiration since challenge issuance,
blocks the continuation. An observation or stored JSON cannot reconstruct
the witness. This proof does not establish a live route lock, trusted display,
device access or the origin and freshness of the measurements.

## One replacement after the property operation

[Task-167](../tasks/Task-167.md) handles exactly one successor in the
temporary broker. A fixed protected file selects the previously reviewed
property plan and complete spent schema 1 assertion. Before any live
use, separately establish the previous operation's final state and
recovery evidence. An assertion alone cannot prove either.

The successor holds the existing enrollment lock, verifies the enrolled
credential against the spent record and carries forward its updated
public state. A fresh challenge binds the replacement proposal.
Before reserving the successor, it rechecks the original files,
activation fence and identity of the empty private directory
`replacement-execution`. The new file `replacement-assertion.json`
contains the predecessor digest and the complete schema 2 assertion.
Only a durable write can lead to the step journal in that directory.
Dropping the journal releases the lock. An existing or partial entry
blocks another review. Keep the original property journal and its
assertion intact. The lock coordinates writers using this store.
It cannot exclude other commissioning tools on the line.

### Protected selection for review

The non-test entry point takes the current UTC time and a cancellation flag.
It opens `replacement-selection.json` beside the fixed enrollment under
the same exclusive lock. The service reader checks root ownership,
mode 0600, link count, ACL, file type and stability. Input is a single
JSON object of at most 16 KiB. Reject unknown or duplicate keys and
positional arrays. Each SHA-256 value is an array of 32 unsigned bytes.

| Field | Meaning |
|---|---|
| `schema` | Integer 2 |
| `property_plan_sha256` | Digest of the canonical prior property plan |
| `property_file_sha256` | Digest of the original write-plan file bytes |
| `spent_assertion_sha256` | Digest of the complete spent assertion file |
| `material_sha256` | Digest of the complete protected material file |
| `proposal_sha256` | Digest of the exact private replacement proposal including the expected starting image and review material hashes |
| `expires_at_utc_seconds` | Same exclusive deadline as that proposal |

The service checks both forms of the old plan against the same read.
It verifies the selection bytes again before sampling, before issuing
the challenge and before consuming the response. Sampling cannot extend
the selected lifetime. A different proposal requires a separate selection.
Only tests can supply synthetic pins directly. The selection conveys no
authorization. No installer, firmware identification, device access key,
operator interaction or real dispatch is provided by this reader.

### Protected replacement material

[Task-170](../tasks/Task-170.md) uses two fixed files beside the selection
while the predecessor store is locked. The selection now requires schema
2 and a material digest. There is no fallback to an earlier selection.
The original property plan and spent assertion retain their own schemas.

- `replacement.knxprod` must contain exactly the 601,604 registered bytes
  with the [Task-026 product digest](../tasks/Task-026.md#reproduction-pins).
  The reader checks ownership, mode 0600, single link, regular file,
  access control and stable metadata via an open descriptor. It hashes
  the bounded bytes before handing them to the existing profile parser.
- `replacement-material.json` uses the same file checks and 16 KiB
  limit as the selection. Schema 1 describes a rehearsal with exactly
  the fields below. A [device review](#physical-replacement-review)
  requires schema 2 and an explicit purpose. No filename, access key, prior memory image, command or
  additional operation can be supplied.

| Field | Meaning |
|---|---|
| `schema`, `operation_id` | Integer 1 and a nonzero 16-byte array |
| `individual`, `group` | Three unsigned byte components each, validated by knust. The individual address must match the previous route |
| `serial`, `mask`, `application` | Six serial bytes, unsigned 16-bit mask and five application bytes for the selected device |
| `direct_line_confirmed`, `secure_required` | Required booleans true and false respectively |
| `plan_sha256` | Lowercase hexadecimal digest of the previously reviewed plan preview |
| `installed_firmware`, `firmware_record_sha256` | Exact display token and 32 unsigned bytes identifying the retained observation |
| `effects`, `recovery` | The two literal UTF-8 review texts, each at most 8 KiB within the combined record limit |

The gateway comes from the previous route and the deadline from the
selection. Rebuild the three-second startup change and one object 0
switch binding. Match the preview digest before sampling. Reconstruct
the proposal only with a separate complete sample. The firmware token,
texts and proposal digest must pass the existing review checks. The
origin of the observation, recovery source and freshness of the sample
remain the responsibility of the qualified host and operator.

The verifier checks both input files again before sampling, before
issuing a challenge and before durable reservation. Tests substitute a
private directory owned by the test user. The non-test entry requires
root and wheel. This proof does not provision files or authorize a run.

### Local preparation of the review files

[Task-176](../tasks/Task-176.md) adds `task176-prepare-review` to the
temporary macOS proof. Build with the [offline verifier](#reproduce-with-the-historical-writer)
and an explicit private `CARGO_TARGET_DIR`. Run the following command
as the login user in a new mode 0700 directory owned by that user.

```sh
"$CARGO_TARGET_DIR/debug/task176-prepare-review" --prepare-review
```

Supply the [product and material](#protected-replacement-material)
and `preparation.json` as private, single-link regular files with mode
0600. The same owner must hold all three. The reader rejects granting ACLs and symbolic
links. It accepts no path overrides or credentials and opens no connection.
The 16 KiB limit applies separately to each JSON input. Digests use
arrays of 32 bytes. The preparation object contains exactly these fields.

| Field | Source |
|---|---|
| `schema` | Integer 1 |
| `property_plan_sha256`, `property_file_sha256`, `spent_assertion_sha256` | The three predecessor pins described above |
| `property_manifest_sha256` | Expected digest of the preceding service manifest |
| `executable_sha256`, `executable_cdhash` | Digest and 40 hexadecimal code identity digits of the intended checker |
| `material_sha256` | Expected digest of the complete material file |
| `gateway`, `expires_at_utc_seconds` | IPv4 address and port as one socket address string, exclusive UTC deadline as an unsigned integer |
| `baseline` | Independent starting sample described below |

The baseline contains `individual`, `serial`, `mask`, `application` and
`secure_required` using the material field shapes. Supply three explicit
`"loaded"` entries in `load_states` for objects 1 through 3 in order.
Each of the five objects in `spans` contains an unsigned integer `address`
and a byte array `data`. Memory at the gap is never inferred.

| Address in decimal | Length |
|---:|---:|
| 16384 | 1 |
| 16387 | 2 |
| 16897 | 3 |
| 17408 | 364 |
| 17772 | 498 |

The command checks the plan, distinct starting image and review texts.
It creates `replacement-selection.json` and then `replacement-host.json`
exclusively and syncs each file and its directory. A failed or interrupted
run may leave files behind. Discard that directory as a candidate and
prepare a fresh one. Never resume from partial files.

The candidate binds the expected inputs. It cannot attest their origin,
the installed binaries, the freshness of the sample or the preceding
operation. Keep the baseline private and outside the protected store.
The [checker](#replacement-host-check) must independently qualify the
protected files and a fresh sample must match before operator approval.
No installation, challenge, assertion or programming follows preparation.

### Preview the prepared device review

[Task-191](../tasks/Task-191.md) adds an optional offline document for
reading the full device proposal before opening the timed operator
session. Use the same private directory and original three inputs as
[local preparation](#local-preparation-of-the-review-files). First
prepare the two candidate records with `--prepare-review`. Keep both
records unchanged. Only schema 2 device material is accepted here.

```sh
"$CARGO_TARGET_DIR/debug/task176-prepare-review" --preview-device-review
```

The command takes no endpoint or input path. It runs as the login user
without a listener, challenge, terminal credential or device operation.
It rebuilds the same operator review and requires byte equality of both
the selection and host records. It checks all five private files before
and after writing a new `replacement-preview.html` in that directory.
The document must be a single-link mode 0600 file with the original
owner and no granting ACL. The output limit is 128 KiB. The command
syncs and reads back the exact file. Success prints only
`preview_sha256=<64 lowercase hex digits>`. Compare that digest with
the file before opening it. Never reuse a partial result or infer
success from file presence. A repeated request refuses to overwrite.

The document is plain static HTML with embedded, digest-pinned styling.
No script, approval control or external resource is needed. The
complete proposal, effects and recovery texts are separate escaped
text nodes. Read the UTC expiry and the private risk statements before
starting the live session. The decimal timestamp is the original
exclusive proposal deadline. The live submission cutoff will be earlier.
The preview cannot stop or extend either clock.

Keep the document and baseline outside the protected service store.
Do not share them or add them to source history. The file digest
identifies this HTML copy. The proposal SHA-256 displayed inside it
identifies the exact review bytes. Compare that second digest and the
complete displayed review with the live view. Stop on any change,
uncertainty or insufficient review time. An earlier document grants
no authority and establishes no device access or recovery outcome.

### Place a verified review in the protected store

[Task-198](../tasks/Task-198.md) adds `task198-place-review` only to the
offline macOS assembly. The connected host has no placement option.
Use the [private preparation directory](#local-preparation-of-the-review-files)
and the completed [preview](#preview-the-prepared-device-review) for both
steps. The preview is mandatory for this placement method. Run
`--check-review-files` as the operator. It reads six fixed names,
reconstructs the exact physical review and prints `published=false`,
`files_sha256`, `proposal_sha256` and `preview_sha256` on separate lines.
Keep the values private. Independently compare the proposal and preview
with the document and retain the file set digest for the second step.

For an independent check, hash the following sequence using SHA-256.

1. The ASCII bytes of `openknx-studio.review-files.v1`, a zero octet,
   and the unsigned operator UID in four big-endian bytes.
2. For each of the six files below, append its ASCII basename, a zero
   octet, its length in eight unsigned big-endian bytes and all original
   bytes. Preserve this order and retain whitespace.

| Order | File | Destination |
|---|---|---|
| 1 | `replacement.knxprod` | Protected copy |
| 2 | `replacement-material.json` | Protected copy |
| 3 | `replacement-selection.json` | Protected copy |
| 4 | `replacement-host.json` | Protected copy |
| 5 | `preparation.json` | Operator only |
| 6 | `replacement-preview.html` | Operator only |

A separate, owner-controlled installation and authorization are required
before any privileged use. The only publication form takes
`--publish-review-files` followed by the retained file set SHA-256,
the installed placement tool SHA-256 and its CDHash in that order.
Supply the two code pins from a separately checked inventory.
All three arguments are nonzero lowercase hex strings of lengths 64,
64 and 40. No path, endpoint, credentials or operator choice is accepted.

Only root and wheel can publish from the fixed installed executable
`/Library/PrivilegedHelperTools/org.openknxstudio.replacement-place`.
Verify the running code, fixed files, store and existing exclusive
`enrollment.lock`. The previous manifest selects the operator. Match
both service images and their code requirements, the native account
and ACL identity, the enrolled credential, spent assertion, complete
restored property history, route, target, digests and deadline. Repeat
the checks under the lock. Installation must exclude concurrent
privileged changes. The lock only coordinates cooperating tools.

Create an empty private `replacement-execution.staging` directory,
then four exclusive mode 0600 files. Sync and reread the exact bytes
and recheck the held descriptors against their names. Publish the
empty mode 0700 directory as `replacement-execution` last, with a
no-replace rename. Sync its parent and verify the result before
reporting `published=true`. A retained `replacement.sock`, activation
fence, existing destination or partial state blocks publication.
Leave the previous files and operator originals in place.

This is a sequence of durable changes. After interruption, partial
output, uncertain publication or lost receipt, preserve the store
and reconcile it before any further action. Never automatically retry,
remove a socket or start a service. This command cannot approve a
write or establish the current state of a physical device.

Run `python3 -B "$PROOF/verify.py" --placement-only` with the same
private proof inputs as the [offline tests](#reproduce-with-the-historical-writer)
to exercise unprivileged temporary stores and the command refusals.

### Replacement host check

[Task-172](../tasks/Task-172.md) builds `task172-replacement-check`
in the temporary macOS proof. The sole argument is
`--check-replacement`. The program has no mode to start a listener,
approve an operation or contact a gateway. Successful input validation
does not establish readiness to program a device.

The check requires root and wheel, the fixed installed name
`org.openknxstudio.replacement` in the system privileged helper directory,
and the existing protected operator store. It checks its running code
identity and installed executable digest before reading enrollment state.
The fixed `replacement-host.json` is one strict object under the same
16 KiB, 0600 and descriptor rules as the selection.

| Field | Meaning |
|---|---|
| `schema` | Integer 1 |
| `executable_sha256` | 32 bytes identifying the separate replacement checker |
| `executable_cdhash` | 40 hexadecimal digits identifying the running macOS code |
| `property_manifest_sha256` | SHA-256 of the complete historical `service-manifest.json`, as 32 bytes |
| `selection_sha256` | SHA-256 of the exact schema 2 selection, as 32 bytes |

The predecessor must already have an empty private enrollment lock.
The check acquires it exclusively without creating it. It rechecks the
name against the held file identity, binds the host and property
manifests, and requires the spent property digest and gateway to agree.
An expired property plan remains historical. The replacement selection
has its own deadline. The same-account operator UID, primary GID and
native ACL identity must match the previous manifest. The native identity
probe uses a new scratch file in a private temporary directory. Neither
the store nor either installed executable is modified. The prior helper
is checked by its file digest and is never invoked.

Temporary tests supply synthetic principal and image observations.
Only successful image and account comparisons produce a binding token.
The handler checks the account observed on the socket, the selection
digest and the prepared gateway against that same qualified lease before
sampling. Failed comparisons leave a new lease unbound.
The connected test admits a single operator with kernel credentials,
limits the sectioned read by the operator connection and selected expiry,
and uses the same challenge, recording and loopback operations described
below. Loss of the receipt after recording results in a cancelled
terminal report without a programming connection. A completed recording
cannot be reused. This test provides no activation path for hardware.

### Check-only candidate on macOS

[Task-177](../tasks/Task-177.md) stages a local arm64 candidate for
checking a proposed installation. Use the registered product environment
from [the offline proof](#reproduce-with-the-historical-writer). The
script uses the local pinned toolchain and caches. The page test
requires the pinned Homebrew Node v25.6.1 launcher on arm64. Run
unprivileged. Choose a new short lowercase alphanumeric name for each
build and record the returned inventory digest before checking it.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_checker_candidate.py"
python3 -IB "$proof/checker_candidate.py" --stage-checker "$name"
python3 -IB "$proof/checker_candidate.py" --check-inventory "$name" "$digest"
python3 -IB "$proof/test_checker_candidate.py" --with-candidate "$name" "$digest"
```

Keep the successful stage command's `inventory_sha256` independently as
`digest`. Never take
a replacement digest from the directory being checked. Use the verified
`executable_sha256` and `executable_cdhash` fields for a private
[preparation](#local-preparation-of-the-review-files). No path to an
external binary is accepted.

The stager exports the exact Task-176 editor tree and runs its default
offline verifier in a private temporary directory with a new Cargo target.
This excludes the connected rehearsal. It requires the pinned combined
lock, both test groups and Clippy. The Task-153 packaging helper copies
only the checker and uses an ad-hoc hardened runtime signature without a
signing identity. Strict local signature, architecture and direct library
checks run on both the copy and the published bytes. The digest of the
original linker output is retained separately.

The private `task177-checker-<name>` directory under `private/evidence`
contains only the check-only executable and `checker-inventory.json`.
Keep the adjacent private build log for reproduction. A partial failed
output is never reused. Do not distribute or install these artifacts.
The signature and inventory identify local bytes. They provide no
independent build attestation, vendor trust, installed startup evidence,
listener, approval or device session.

### Building only the foreground commands

[Task-197](../tasks/Task-197.md) selects four commands from the same
temporary connected source assembly. The preparation command handles
the private preview, the diagnostic carries the operator's connection
check, the collector opens the review page and receives the journal,
and the foreground host offers the three fixed installed modes.
The standalone browser from Task-169 is unnecessary for this flow.

To check the build recipe as an ordinary user on arm64 macOS, use
the pinned Rust 1.99.1 toolchain, its provisioned offline cache, a
private `CARGO_TARGET_DIR` and `PLAN_FORK` pointing at the clean
Task-165 revision. No simulator, product file, key or user proposal
is required. Only a later private staging step may identify a candidate.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_foreground_build.py"
python3 -EsB "$proof/verify_connected.py" --build-foreground
```

Cargo metadata validates the lock union, fork, terminal features and
local manifest locations. That union can include development features.
Before compiling, the build checks the pinned `cargo tree` output for
normal and build dependencies on `aarch64-apple-darwin`, including
edge depth and resolved features. Only the temporary root prefix is
normalized. The checked tree contains 208 distinct package name and
version pairs. It excludes the simulator and test authenticator.
The command builds and lints only the four explicit binary targets,
without running them. It returns before peer compilation or tests.
Do not install directly from this diagnostic build.

### Local foreground candidate

Use the [four-command build prerequisites](#building-only-the-foreground-commands)
and a new lowercase name. The stager uses its own temporary Cargo
target. Run these commands as the ordinary operator on arm64 macOS.
Keep the account's standard `TMPDIR` available for the Apple tools.
The architecture check rejects ambiguous output, including diagnostics
mixed with the architecture name.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_foreground_candidate.py"
python3 -IB "$proof/foreground_candidate.py" --stage-foreground "$name"
```

Save the returned `inventory_sha256` outside the candidate directory.
Use that trusted value as `digest` for the following checks. Do not
derive a new digest from the output being verified.

```sh
python3 -IB "$proof/foreground_candidate.py" --check-foreground "$name" "$digest"
python3 -IB "$proof/test_foreground_candidate.py" --with-candidate "$name" "$digest"
```

The [Task-197](../tasks/Task-197.md) stager exports editor
`0c4f4b13fd46f06e66ca767ee6a8e393886f0312`. The build exports the
pinned Task-165 fork. The stager checks the Rust and Cargo host,
release and commit, and compares Cargo's local Git checkout of
`exacl` with the pinned upstream tree before and after compilation.
Use a trusted local toolchain and dependency cache. These checks
provide no independent attestation of the compiler or registry cache.

Each private `private/evidence/task197-foreground-<name>` directory
must have mode 0700. It contains a private `build.log` and canonical
`foreground-inventory.json` at mode 0600, and exactly four signed
executables at mode 0755. The inventory binds their source, graph,
log digest, original linker output digests, signed bytes and CDHashes.

| Staged filename | Intended use |
|---|---|
| `task176-prepare-review` | Prepare the private selection and [review preview](#preview-the-prepared-device-review). |
| `task192-replacement-host` | Run the ordinary operator side of the [diagnostic](#checking-the-operator-connection-without-a-device-read). |
| `task194-collect-review` | Open the review page and separately collect the closed journal. |
| `org.openknxstudio.replacement` | Identify the [foreground host](#one-use-foreground-host) built from `task196-replacement-session`. |

For host preparation use the `executable_sha256` and `executable_cdhash`
of the `task196-replacement-session` row. Do not use the build input
digest or the older check-only binary. The build and signature checks
are local. Ad-hoc signatures provide no publisher identity. No command
here installs a helper, modifies the protected store, creates a socket,
issues approval or accesses a device. Keep an incomplete set separate,
never reuse its name, and retain the original inventory digest.
Any later provisioning step must check the exact bytes again.

### Offline administration build

[Task-200](../tasks/Task-200.md) builds two offline maintenance
commands and the read-only installer check. On arm64 macOS use the
pinned Rust 1.99.1 toolchain, a private Cargo target and the previously
provisioned offline cache. No product archive, plan, interactive input,
simulator or working copy of the connected fork is required.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_foreground_build.py"
python3 -EsB "$proof/verify.py" --build-administration
```

This mode excludes every proof and returns before running a binary.
The three explicit build and lint targets are `task198-place-review`,
`task199-preserve-diagnostic` and `task153-install-preflight`.
The offline assembly checks the same lock as the placement proof.
Its only KNX dependency is the pinned `287bd5c` revision with `dpt`
enabled. The separate native normal and build graph contains 208
distinct package name and version pairs. It retains feature sets,
edge depths, source annotations and local paths relative to the
private temporary root. A change to the connected profile, a protocol
feature or an unexpected local dependency cannot select another
installer payload through this command.

The preflight's only new selection is `--replacement` with no other
arguments. It requires the existing protected parent directories and
refuses any existing or uninspectable destination, including a
dangling symlink. Only the three new leaves under
`/Library/PrivilegedHelperTools` are checked for absence.

| Program | Destination leaf |
|---|---|
| Identified Task-197 foreground host | `org.openknxstudio.replacement` |
| Task-198 placement | `org.openknxstudio.replacement-place` |
| Task-199 diagnostic preservation | `org.openknxstudio.replacement-archive` |

The preflight runs only as an installer script dependency. The original
property service stays outside the payload. An absence check observes
one moment. It cannot protect against concurrent administrator changes.
Keep other installations and privileged writers idle through any
separately approved installation. Never install the outputs of this
development build directly.

### Prepare and reopen the local installation package

Run as the ordinary operator on arm64 macOS. Use the provisioned
toolchain, caches and Apple tools with the account's standard `TMPDIR`.
Choose a new short lowercase `set_name`. Set `foreground` to the
[Task-197 candidate name](#local-foreground-candidate) and
`foreground_pin` to its independently retained inventory digest.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_administration_contents.py"
python3 -IB "$proof/test_administration_package.py"
python3 -IB "$proof/administration_package.py" --stage-administration "$set_name" "$foreground" "$foreground_pin"
```

Keep both returned SHA-256 values and the identities of all four
embedded programs independently. Do not obtain substitute values from
the output directory. Use the returned `inventory_sha256` as
`package_pin`. A new check reopens both inventories, even when the
package has already passed an initial inspection.

```sh
python3 -IB "$proof/administration_package.py" --check-administration "$set_name" "$foreground" "$foreground_pin" "$package_pin"
python3 -IB "$proof/test_administration_package.py" --with-candidate "$set_name" "$foreground" "$foreground_pin" "$package_pin"
```

The directory `private/evidence/task200-administration-<set_name>`
must have mode 0700. Only `build.log`, `administration-inventory.json`
and `OpenKNX-Studio-Replacement-Review.pkg` belong there, each with
mode 0600. Retain failed directories for investigation. Never reuse
their names, install partial output or distribute the package.

The preparer exports editor `8637fe9728e57cdfb09d5319b78784662c225c2d`
from Git blobs. It checks the pinned compiler, Cargo, both Git
dependency trees, offline lock, graph and target selection. It builds
the three administration commands in a new target directory. It adds
only the signed foreground host from the identified Task-197 set.
The host's SHA-256 and CDHash must match that set after staging and
after product expansion. The remaining three staged executables
must match their own retained identities. Every executable must be
arm64, pass strict ad-hoc signature verification with the hardened
runtime flag and list only system library dependencies.

Both checks use a fresh private copy of the product. The checker
validates the outer XAR members, component identifier, distribution,
architecture, install location, non-relocation and permission policy,
and the sole script declaration. The unexpanded payload and scripts
must match the bounded single-member gzip and `odc` records, ownership,
modes, exact names and signed bytes. The bill of materials must also
specify the pre-existing root/wheel directory mode 01755 and the
three root/wheel executables at 0755. In the observed environment,
`pkgutil --expand-full` produced a temporary payload directory at
0755. Its extracted directory mode cannot establish the installed
parent's mode. The expanded files and their signatures are checked
again. The only script invokes the bundled preflight with
`--replacement`. No other script, agent, job, credentials, product
configuration or user records belong in the payload.

This is a check of one local recipe using the installed Apple tools
and a trusted development environment. It accepts only the observed
component format. It is unsuitable for arbitrary installer inspection.
The checks cannot attest the build machine, registry cache, publisher
identity or how Installer will behave on a different host. See
[Apple's packaging guidance](https://developer.apple.com/documentation/xcode/packaging-mac-software-for-distribution)
and the [local operator policy](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md).

**Stop before installation.** The package is unsigned and has no
notarization. Installation requires explicit owner approval, renewed
parent and destination checks, review of the launch environment and
the owner's separate OS authentication. Respect a refusal by macOS.
The package starts no service. Verify all installed bytes, modes,
owner, parent protections and code identities independently before
considering a [separate placement](#place-a-verified-review-in-the-protected-store).
If a result is uncertain, preserve the package, receipts and any
affected paths for inspection. Do not retry over existing files.
Neither an installed binary nor this inventory grants permission for
a privileged command or a device operation.

### Separate operator page

The [Task-168 proof](../tasks/Task-168.md) uses a dedicated page in the
temporary build. It requires Node on PATH for the simulated DOM. Keep the
property interface separate. Its automatic restoration wording would be
incorrect for an application replacement.

1. Under the held lease, `present` reconstructs the proposal and requests
   a challenge for that exact record. One private response contains the
   challenge, the earlier of both deadlines, the proposal and its SHA-256,
   the affected functions and the manual recovery text.
2. The request router uses Task-153's origin and session checks. It serves
   static content separately, delivers the private response once and
   accepts one finish body after that response. The page verifies all
   three digests, renders literal text, and checks the visible fields
   before the passkey prompt and again before submission.
3. The page submits only the credential. The consuming Rust session checks
   the assertion, the exact review and the protected files. Only a durable
   successor reservation and journal can return a [matching receipt](#physical-replacement-review).
   This receipt refers to the proposal digest. It establishes neither
   dispatch nor a device outcome. A lost reply requires inspection.

In the test, Rust creates a software assertion for its challenge and a
Node process supplies it to the page's simulated credential API. Rust
verifies the serialized form and sends the actual receipt back to the
waiting page. The private test files and pipe exist only in the harness.
The authenticated service channel, bootstrap in an isolated operator
session and actual browser interaction still require live qualification.
The verifier cannot independently attest what a person saw on a screen.

### Operator connection in the connected rehearsal

The temporary connected build also tests the service and browser bridge
over a private macOS Unix socket. The service checks the kernel peer
against the operator policy and requires assertion access. Its normal
entry requires root and wheel. The ordinary client checks the service
peer at the fixed endpoint. Both ends use bounded length-prefixed frames
and absolute session deadlines.

The initial object permits only `schema` 1 and `operation`
`begin_replacement`. The service supplies the entire challenge and
review. A client sends one credential object inside the page's submission
envelope, then closes its write half. Extra bytes stop verification.
Only a matching recorded digest can reach the page as confirmation.
If the service fails to send the receipt it drops the journal without
dispatch. A durable reservation still blocks a second attempt. Even a
successful send cannot establish that the page received the receipt.

The test uses a temporary listener and two unprivileged peers. Only
test constructors permit this pairing. Real kernel credentials and the
operator policy are checked at the service end. Rejection of ordinary
processes by the normal privilege checks is tested separately. The
test makes no connection to the installed endpoint. The installed
property service still has no replacement operation.

### Dedicated replacement endpoint

[Task-178](../tasks/Task-178.md) routes the replacement browser only
to `replacement.sock` in the fixed protected operator directory.
The property client keeps `operator.sock`. There is no fallback, path
argument or environment override. The normal client verifies the root
service peer before sending its first frame. An unavailable or untrusted
endpoint ends the attempt without sending a command.

The connected test creates a private directory with a property listener
and a separate one-use replacement listener. It checks the lease, the
selected account and prepared inputs, binds exclusively, applies the
existing native socket ACL policy and checks the socket identity.
It closes admission on the first accepted connection, before reading
the command. An invalid or stalled request cannot create a second
admission window. The original deadline, session cap and selection
expiry limit admission. Cancellation also stops an incomplete frame.

The test uses the real client connection and frame exchange, with a
test-only same-account peer policy. It checks the kernel credentials
and the native ACL on a socket owned by the test user. It cannot
prove access across different UIDs. The test directory and both
listeners are confined to the synthetic proof. Nothing installs,
starts or changes a service. The check-only helper has no listener.

### Installed operator admission

[Task-181](../tasks/Task-181.md) connects the installed host checks
to one admission in the connected library. The check-only command
continues to exit after verification. The dedicated host entry
requires effective root and wheel, the fixed installed executable
and a verified operator under the existing lock. There is no public
choice of path, account, endpoint, plan or approval. The caller must
run the entry in its own one-use process. It sets a restrictive
process mask before creating the socket.

The fixed store must be the same directory held by the lease, with
mode 0711 and no granting ACL. The named socket must be new, mode 0600
and have exactly the pinned user's native write grant. A stale name
blocks admission. The host retains the original absolute deadline,
the two-minute cap for this admission and the earlier of the selected
wall and monotonic deadlines, including time spent checking the
installation. The [device journal capture](#review-time-for-a-new-device-replacement)
has a separate limit.
The listener closes on the first accepted socket. Both before and
after receiving the first command, the handler checks the protected
records, lock, prepared material, directory, socket identity and ACL.
The peer must match the operator at both ends of the frame. Only
`begin_replacement` in the existing schema can reach the handler.

Only the test build permits a temporary owner-only store and a
same-account service peer. The non-test entry returns the admitted
connection and the original locked selection together. Admission
alone neither issues a challenge nor starts a tunnel. This library
change supplies no installed service, cross-account evidence, or
programming permission. Keep an abandoned socket and any associated
records for reconciliation. Never select the property endpoint when
the replacement endpoint is unavailable.

### Checking the operator connection without a device read

[Task-192](../tasks/Task-192.md) adds `task192-replacement-host` only to
the temporary connected build. It has three exact modes. There is
no action on an empty, unknown or extended command line. The
[original checker](#replacement-host-check) remains a different
executable and rejects both connection flags. A digest of that
checker cannot qualify the foreground host.

| Argument | Account and action |
|---|---|
| `--check-replacement` | Root and wheel. Check the installed image and protected records, then exit without listening. |
| `--serve-connection-check` | Root and wheel. Repeat qualification, require device material and serve one diagnostic for up to 30 seconds including startup. |
| `--check-operator-connection` | The selected login user. Contact the fixed replacement socket once. Allow up to 2 seconds for connection within 5 seconds total. |

For the [Task-200 installation](../tasks/Task-200.md), select **two
different programs** from the same verified
[Task-197 inventory](../tasks/Task-197.md). Check both executable
hashes, code directory hashes and account roles before starting the
server. The names below identify roles. A name alone cannot establish
which image is running.

| Terminal | Executable | Argument |
|---|---|---|
| Administrator | Installed `org.openknxstudio.replacement` (Task-196) | `--serve-connection-check` |
| Selected login account | Private export `task192-replacement-host` (Task-192) | `--check-operator-connection` |

For a combined placement and diagnostic request, use the
[Task-228](../tasks/Task-228.md) two-prompt workflow by default.
Inspect the selection under the login account. Authorize only the
fixed publication helper, then compare its exit, stderr and full
receipt against the independently prepared expectation. Placement alone
leaves validation pending. After those checks, authorize the installed
host once with `--serve-connection-check`. This repeats qualification
inside the service and enforces the handler and access checks before
admitting a peer. Keep `--check-replacement` for a standalone inspection
when a listener is unwanted. Do not start a listener on inspection-only
authority.

Require both successful exits, matching correlation and proposal, and
independent verification before treating the diagnostic as complete.
On any failure, preserve the records and check the actual endpoint state.
A failure during binding can leave a socket name. The combined flow
does not cover archiving, live service startup or recovery.

The installed Task-196 program rejects the operator flag before opening
a connection. The Task-194 journal client uses another protocol.
If a role or pin is uncertain, stop before opening a listener.
Verify the intended proposal digest in the
[prepared preview](#preview-the-prepared-device-review).
Start the foreground server in the first terminal, then the operator
check in the second. The ordinary browser review, enrollment,
property service and any other commissioning work must stay closed
during the test. Do not supply a passkey, a device key or a path.
No live test is run by the build instructions below.

The 30-second service clock starts inside the diagnostic process.
A pending administrator prompt can outlast a separately timed
operator wait. If preparing the operator side in advance, keep its
wait within the original selection lifetime and connect only after
the service has created the new endpoint. The five-second client
limit applies to the actual probe. A recent marker file cannot prove
that a waiting process is still alive. Preserve all available records
and reconcile any missed or one-sided exchange before further work.

The server keeps the same lease, store, account and native socket
ACL as [installed admission](#installed-operator-admission). Both
directions require a single length-prefixed JSON object, at most
512 bytes, followed by EOF. The request has schema 1, operation
`check_replacement_connection` and a fresh 32-byte correlation
generated on the client. The reply has schema 1, operation
`replacement_connection_checked`, the same correlation and
`proposal_sha256` from the locked selection. Both values use 64
lowercase hexadecimal digits. The probe cannot produce an admitted
review handler. A real review command fails the diagnostic. A probe
command fails real admission. Neither failure opens another slot.

Require **both** commands to exit successfully. Match the two
`connection_check.correlation` lines and compare both
`proposal_sha256` lines with the independently checked proposal.
A one-sided result is inconclusive even if a complete frame arrived.
A match demonstrates the connection for this check. It cannot serve
as a challenge, approval, observation of device state or authorization
for a subsequent operation.

The listener closes before reading the first command. The named socket
remains in the protected store after exit, even on success. Never
replace an existing name or retry after a failed connection. Record
the result, confirm process exit and reconcile the retained name
and store under administrator control before any subsequent start.
If the endpoint identity or outcome is uncertain, preserve it for
investigation. A failed pair cannot be processed by the successful
diagnostic preservation procedure below. Expiry neither removes the
endpoint nor permits a fresh placement. Preserve both outputs, errors,
statuses, the original review and protected state for separate recovery.

```sh
python3 -B experiments/task166-download-review/verify_connected.py --connection-only
```

The test build uses disposable directories, native ACLs and temporary
Unix sockets with a same-account peer. It does not install anything or
qualify access across accounts on the intended machine.

### Preserve a closed diagnostic endpoint

[Task-199](../tasks/Task-199.md) supplies a separate offline command,
`task199-preserve-diagnostic`. It can preserve a single retained
diagnostic socket after the [operator comparison](#checking-the-operator-connection-without-a-device-read).
It never starts either participant, grants review access, issues an
assertion or contacts a KNX interface. Use it only for an explicitly
authorized diagnostic with no other privileged writer or service start.

**Retain both results.** Use the original private review directory.
Create `connection-host.txt` and `connection-operator.txt` separately
under the operator account with mode 0600 and exclusive creation.
Capture each command's standard output in its own file, keeping
diagnostics separate. Record the exit status immediately after the
respective command. A successful record contains exactly these three
LF-terminated lines, including the final newline.

```text
connection_check.correlation=<64 lowercase hexadecimal digits>
proposal_sha256=<64 lowercase hexadecimal digits>
exit=0
```

The first two lines must come from the actual commands. The last
line records the command's exit status. Preserve failures and partial
records for investigation. Never copy the first result to create the
second. Independently observe both exits and compare the complete
values with each other and the reviewed proposal. An absent, changed,
ambiguous or unsuccessful result ends the procedure. These operator
files cannot authenticate the process exits.

**Compare without connecting.** After both processes exit, use
`--check-diagnostic` followed by the [original file set digest](#place-a-verified-review-in-the-protected-store).
The ordinary account checks its six original files and the two records,
each bounded to 256 bytes. A record that predates the socket's last
metadata change is ineligible. The account examines the fixed directory
and socket metadata without opening the protected store or connecting.
Check `archived=false` and compare `proposal_sha256` again. Retain
`diagnostic_sha256` separately.

For the diagnostic SHA-256 concatenate the following bytes in order.
Each integer is big-endian and eight bytes wide. Times use signed
seconds and nanoseconds separately. All other integers are unsigned.

1. ASCII `openknx-studio.closed-diagnostic.v1`, a zero byte, and the
   64 ASCII characters of the file set digest.
2. Device and inode of the protected directory, device and inode of
   the retained socket, and the socket's change time.
3. For the host file and then the operator file, append the ASCII
   basename and a zero byte, device and inode, modification and change
   times, length and exact file bytes.

**Preserve once.** Only the fixed installed
`/Library/PrivilegedHelperTools/org.openknxstudio.replacement-archive`
may run the administrator action as root and wheel. Its sole action
takes `--preserve-diagnostic` followed by the file set digest, diagnostic
digest, archive helper SHA-256 and archive helper CDHash. Obtain the
two image pins independently. The existing lease must still select the
same physical proposal, selected account and prior operation with
an empty execution directory. Check the fixed images, deadline, store,
evidence and absence of the foreground process. Require one single-link
mode 0600 socket with the exact operator write ACL.

The [archive helper](../experiments/task166-download-review/archive_socket.rs)
attempts a **local Unix socket connection** before the rename and
another at the archived name after syncing the parent. Each probe has
a one-second timeout and sends no request bytes. Both must return
`ECONNREFUSED`. An unexpected successful connection can consume a
listener and requires investigation. The command renames
`replacement.sock` to `replacement-diagnostic.sock` without replacement.
It checks the same inode, ACL and absence of the old name. It leaves
`operator.sock` unchanged.

Retain the socket change time from **before** the rename alongside
the directory and socket device and inode numbers. The diagnostic
digest in both receipts uses that original time. A rename can change
it. For an independent comparison, match both identities again and
recompute the digest with the saved time and the original two files.
If the time changed, check that it falls between the observed start
of preservation and the output of its receipt. A later change cannot
be attributed to the rename. Even a matching interval cannot prove
uninterrupted inactivity.

Only a confirmed result prints `archived=true`. Check both returned
digests against the retained values. Preservation provides no evidence
of a device effect. On any failure or lost result, keep the files,
stop and reconcile the state. Never delete, retry or automatically
launch a service.

Run `python3 -B "$PROOF/verify.py" --archive-only` with the
[offline test inputs](#reproduce-with-the-historical-writer). This
uses temporary local sockets and same-account fixtures. Installed
access and the administrator's actual process observation require
separate evidence.

### Check the expired review after successful diagnostic preservation

[Task-213](../tasks/Task-213.md) compares the [second, expired
review](../tasks/Task-027.md#recovery-and-corrected-connection--2026-12-30).
The first failure must already be preserved. The original Task-199
inspection used the socket change time before rename. The new check
binds that time to the same socket inode and separately verifies its
current metadata under the archived name.

Use the ordinary account. The original review directory must still
contain the six operator files and the two retained command results.
Keep the three original Task-199 receipts separately. Confirm that
the inspection and preservation reported the same diagnostic and
proposal hashes, empty stderr and zero exit. Check the historical
`before.log` record and the original archive interval separately.
Do not reconstruct evidence from the current socket time or copy
a successful result between roles. The file set digest comes from
the original placement. The original change time comes from the
independently retained pre-rename record in decimal Unix nanoseconds,
with exactly 19 digits.

The [offline build](../experiments/task166-download-review/verify.py)
accepts `--expired-pair-only`. It requires the same private offline
environment as Task-210. The following commands show the argument
order. Select the reviewed comparison executable and its verified
digest before reading private inputs. Set `REVIEW` to the original
directory, `FILES_SHA256` to the file set digest and
`ORIGINAL_CTIME_NS` to the pre-rename time. Do not use a working
directory returned by a guest, a browser or a log.

```sh
python3 -B "$PROOF/verify.py" --expired-pair-only
(cd "$REVIEW" && "$CARGO_TARGET_DIR/debug/task213-check-expired-pair" --check-expired-pair "$FILES_SHA256" "$ORIGINAL_CTIME_NS")
```

The command rejects a privileged caller. It verifies the file set
digest before interpreting the inputs, reproduces the selection,
host binding and preview at the original observation time, and
requires expiry against the current clock. A backwards clock is
inconclusive. The original file contents and modification times
must predate or match the original socket change. A later change time on
the preview is allowed only before expiry, as observed after viewing it.
The check cannot identify the reason for a metadata change.
The command rechecks the held identities and both successful
results. It uses the [original diagnostic calculation](#preserve-a-closed-diagnostic-endpoint)
with the pre-rename time and the archived inode. Both results must
fall within the observed times.

The command examines only fixed names with metadata queries under
the protected directory. The active replacement socket, the property
socket, the activation marker and replacement staging directory must
all be absent. An error other than a missing entry is inconclusive.
A dangling link is present. The command cannot read the protected
files, examine entries in either protected child directory, check
the socket ACL, establish inactivity or acquire a lease.

**Independent comparison.** Calculate SHA-256 over these five ASCII
lines in order, followed by the eight metadata lines below. Each
line ends with LF, including the last one. Each hash uses 64 lowercase
hexadecimal characters.

```text
openknx-studio.expired-pair.v1
files_sha256=<original file set digest>
inspection_sha256=<SHA-256 of inspect.stdout>
before_sha256=<SHA-256 of before.log>
preservation_sha256=<SHA-256 of preserve.stdout>
```

The private pre-rename observation is one LF-terminated ASCII line
`closed-pair.v1 <original change time in ns> <diagnostic digest>`.
The inspection and preservation outputs each use these three lines
with LF endings. The first reports `false`, the second `true`.

```text
archived=<boolean>
diagnostic_sha256=<diagnostic digest>
proposal_sha256=<proposal digest>
```

For the directory itself use the name `.`. Continue with
`replacement-failed`, `replacement-execution`,
`replacement-diagnostic.sock`, `replacement.knxprod`,
`replacement-material.json`, `replacement-selection.json` and
`replacement-host.json` in that order. Separate fields with one
ASCII space. Write each integer as unsigned decimal with no padding.
Use the complete mode including file type, byte length as reported
by the filesystem, and Unix timestamps in nanoseconds.

```text
<name> <dev> <ino> <mode> <uid> <gid> <nlink> <size> <mtime_ns> <ctime_ns>
```

The production comparison fixes one independently recorded digest.
Its result includes the file set, proposal, diagnostic and recorded
pair hashes and `authorization=false`. Do not change the expected
digest after a refusal or use the time argument to revive a review.
This output binds historical observations. It cannot establish
command authenticity, protected contents, an empty journal, absence
of a previous operation or permission to move anything.

### Preserve the expired successful diagnostic and unused selection

[Task-214](../tasks/Task-214.md) applies only to the second placement
identified by the [ordinary comparison](#check-the-expired-review-after-successful-diagnostic-preservation).
Its diagnostic connection completed before the placement expired.
The protected selection and the empty execution directory still
occupy the working names. The first attempt remains in
`replacement-failed`. Keep both sets of original operator records.

The following proof runs under an ordinary macOS account. It uses
private temporary stores, native local sockets, synthetic process and
installed image observations and the Task-198 offline build inputs.

```sh
RUST_TEST_THREADS=4 python3 -B "$PROOF/verify.py" --checked-archive-only
```

The [administrator command](../experiments/task166-download-review/checked_preservation.rs)
has a distinct fixed path under `/Library/PrivilegedHelperTools` with
the leaf `org.openknxstudio.replacement-checked`. It has one mode
`--preserve-expired-pair`. The five arguments in order are the
operator file set SHA-256, original socket change time in decimal
Unix nanoseconds, recorded pair SHA-256, installed helper SHA-256
and CDHash. The command fixes both review digests independently.
The recorded digest covers the original change time. The other
identities must come from a separately reviewed installation.
The proof provides no package or permission to install or run it.

Before any future handoff, reconcile all three Task-199 receipts with
the two original successful exits and repeat the ordinary comparison.
Require real expiry and the owner's permission for this specific
preservation. Exclude other administrators and stop if either service
is active or its state is unclear. Keep the original working directory
and all eight input files stable. Direct output elsewhere.

The command checks the installed helper and acquires the existing
enrollment lock. The locked prior manifest identifies the ordinary
operator. The command repeats the Task-213 comparison and verifies
the installed images, account, selected route, restored property
history, original records, four protected files and socket ACL.
It checks the earlier archive directory's identity and metadata
without enumerating or reading its contents. A changed directory
blocks the transition. This check cannot attest the contents of
that earlier archive.

The [store](../experiments/task166-download-review/failed_store.rs)
checks the exact inventory, then checks the original observations
with all file descriptors held. A local connection attempt to
`replacement-diagnostic.sock` must return `ECONNREFUSED`. The
command moves the empty `replacement-execution` directory to
`replacement-execution.staging`, moves the four files and archived
socket into it and publishes it as `replacement-checked`. Each move
requires an unused destination, identity checks and synchronization
of both directories. A second probe at the final socket path must
also return `ECONNREFUSED`. Each probe has a one-second limit and
sends no request bytes. Retain the lock and descriptors through the
last service observation and store comparison.

Require zero exit, empty stderr and these seven lines with the four
digests from the ordinary comparison.

```text
archived=true
diagnostic=checked
authorization=false
files_sha256=<digest>
proposal_sha256=<digest>
diagnostic_sha256=<digest>
recorded_pair_sha256=<digest>
```

An interrupted operation, failed move or missing final confirmation
requires manual reconciliation. Keep every entry including staging.
Do not repair, retry or start a service. A confirmed archive retires
the expired selection. Another placement requires fresh inputs and
separate authorization.

### Check an expired failed connection attempt offline

[Task-209](../tasks/Task-209.md) checks one observed failure in which
the installed server timed out or otherwise failed and the operator
invoked the server image with an unsupported client argument. It cannot
tell which server failure occurred. Never substitute this comparison
for the two successful outputs required above.

Use the private, unchanged incident directory as the working directory
of the original login account. Both directories must have mode 0700.
Require its `retained-failure` child to contain six independent copies
of the [review files](#place-a-verified-review-in-the-protected-store)
in the documented order and two copied records, `connection-host.txt`
and `connection-operator.txt`. Each record must contain exactly
`exit=1` followed by LF. Keep all originals, prior independent pins
and the private inventory. Each input must be a single-link regular
file owned by that account with mode 0600 and no granting ACL.

The ten original records in the parent must appear in this time order.

| Name prefix | Files in order | Required contents |
|---|---|---|
| `publication` | `.stderr`, `.stdout`, `.exit` | Empty errors, exact publication with matching files, proposal and preview hashes, exit 0 |
| `host-check` | `.stderr`, `.stdout`, `.exit` | Empty errors, the exact input check success line, exit 0 |
| `operator-exchange` | `.stderr`, `.exit` | Exact argument rejection, exit 1 |
| `host-exchange` | `.stderr`, `.exit` | Exact diagnostic failure, exit 1 |

Use the temporary unprivileged proof and an independently checked
`files_sha256` from the initial inspection. Build outside the incident
directory and keep all output outside both directories.

```sh
RUST_TEST_THREADS=3 python3 -B "$PROOF/verify.py" --failed-diagnostic-only
(cd "$INCIDENT" && "$CARGO_TARGET_DIR/debug/task209-check-failed-diagnostic" --check-expired-diagnostic "$FILES_SHA256")
```

The check uses the original publication output's modification time
in whole UTC seconds to reconstruct the historical preview. It requires
expiry against the real clock before and after comparison. The recorded
operator failure through the server exit must fit within 30 seconds.
All originals must precede expiry. Each original's modification and
status change times must be ordered before the next file. The copies
must follow the final server record. These checks assume a stable
clock and a quiescent working directory. File metadata cannot prove
when an action occurred or authenticate its author.

Exit 0 means only that these local records match. Check these six lines
in order. Each digest uses 64 lowercase hexadecimal digits.

```text
diagnostic=failed
protected_state=unknown
authorization=false
evidence_sha256=<digest>
files_sha256=<digest>
proposal_sha256=<digest>
```

An active review is refused with `ReviewActive`. An unavailable or
decreasing clock is refused with `Clock`. A failed check, changed input
or missing output requires investigation. The procedure checks no
socket, protected file or device state.

For an independent reconstruction of `evidence_sha256`, concatenate
the following fields and hash once with SHA-256. Use big-endian
integers. A name is ASCII terminated by one zero byte. UIDs use four
unsigned bytes. Device numbers, inode numbers and lengths use eight
unsigned bytes. Times are modification then status change, each as
signed eight-byte Unix seconds followed by signed eight-byte
nanoseconds within the second.

1. The name `openknx-studio.failed-diagnostic.v1`, then operator UID.
2. For each directory, first `.`, then `retained-failure`, append its
   name, owner UID, device number, inode number and times.
3. Append the 64 ASCII characters of the six-file digest without
   a terminator.
4. For each of the eight copies, then the ten originals in order,
   append the relative name, owner UID, device number, inode number,
   length, times and original bytes. Prefix copied names with
   `retained-failure/`. Other entries are outside this comparison.
   Adding a file can change the directory times and invalidate the
   expected digest.

The command issues no approval and cannot archive a socket, renew a
selection, restore hardware or make the next connection. Retain all
evidence and obtain a separately reviewed and authorized procedure
before changing protected state.

### Preserve the expired failed connection attempt

[Task-210](../tasks/Task-210.md) covers only the specific incident
recorded in [Task-027](../tasks/Task-027.md). It cannot preserve a
successful result, grant approval, extend the review or start a service.
The unprivileged proof uses temporary stores and synthetic installation
and process observations.

```sh
RUST_TEST_THREADS=3 python3 -B "$PROOF/verify.py" --failed-archive-only
```

Keep the original incident directory and child unchanged. Store all
new output elsewhere. First repeat the independent comparison above.
The additional mode 0600, single-link file `failed-diagnostic-closed.txt`
in the incident directory has a fixed SHA-256 in the command. Reconstruct
it from the four command results and the protected directory and socket
metadata before accepting it. The six ASCII lines end with LF. Separate
fields with one space.

1. In order, `publication`, `host-check`, `host-exchange` and
   `operator-exchange`. Each line gives the name, exit file modification
   time in UTC with six fractional digits and `+00:00`, then lowercase
   SHA-256 of output, errors and exit file. For the last two outputs
   use the corresponding retained `connection-*.txt` records.
2. In order, `replacement-execution` and `replacement.sock`. Each
   line gives the name, device number, inode number, complete mode
   and status change time in Unix nanoseconds. All four numbers
   use decimal notation.

A protected operation requires an independently reviewed installation,
owner approval for this transition and administrator authentication.
Exclude concurrent privileged changes and service launches. The only
eligible image is
`/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire`.
It requires root and wheel. Use the unchanged incident directory as
working directory. The sole action `--preserve-failed-diagnostic`
takes the independent file set and evidence hashes in that order,
then this image's independently verified SHA-256 and CDHash.

Under the existing nonblocking enrollment lock, check the installed
images, operator, prior assertion and completed property history,
original evidence, expiry and exact store. Keep the five prior files
and the `execution` journal intact. Any additional entry, including
a property socket, stops this procedure. Both service images must
pass the bounded process inspection. One bounded connection attempt
to the local replacement socket must return a refusal. No request
bytes are sent. A successful connection could consume a listener
and requires investigation.

The first no-replace rename moves the empty `replacement-execution`
directory to `replacement-execution.staging`. This prevents another
placement while the original four files and socket move into it,
each under its original name. Each step checks identities, contents
and permissions and syncs both directories. Only the complete set
can move to the unused name `replacement-failed`. After the last sync,
the [helper](../experiments/task166-download-review/failed_store.rs)
makes a second local connection attempt at the archived name. Both
probes have a one-second timeout, send no request bytes and require
`ECONNREFUSED`. Recheck the process observation and all remaining
inputs. These checks cannot establish past inactivity.

Require exit 0 and the following output, comparing all three digests.

```text
archived=true
diagnostic=failed
authorization=false
files_sha256=<digest>
evidence_sha256=<digest>
closed_sha256=<digest>
```

A refusal before the first rename leaves all names intact. A failure
from the first rename attempt onwards, missing output or interrupted
operation requires manual reconciliation, even if the final name is
visible. Preserve every entry. Never retry, repair, remove a blocker
or launch a service on an uncertain outcome. A confirmed archive
still requires a separately authorized fresh review and placement.

### Prepare a local package for the expired successful review

[Task-215](../tasks/Task-215.md) prepares one additional helper for
the [checked review archive](#preserve-the-expired-successful-diagnostic-and-unused-selection).
The package holds only `org.openknxstudio.replacement-checked`, a
read-only preflight and a fixed preinstall. The preflight accepts only
`--replacement-checked` and refuses an existing destination. It
does not start either service or perform the archive.

Build the package under the ordinary macOS account with the pinned
offline toolchain. Choose a new lowercase candidate name and use a
previously unused private evidence directory. The preparer exports
the exact reviewed source revision and tree, verifies the Cargo lock
and two-command dependency graph, and checks the native arm64 build.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_checked_contents.py"
python3 -IB "$proof/test_checked_package.py"
python3 -IB "$proof/checked_package.py" --stage-checked "$candidate_name"
```

Retain the reported inventory SHA-256 separately. Reopen the same
candidate with that pin before any installation review. Recheck the
package and its independently verified contents after the negative
copy tests.

```sh
python3 -IB "$proof/checked_package.py" --check-checked "$candidate_name" "$inventory_pin"
python3 -IB "$proof/test_checked_package.py" --with-candidate "$candidate_name" "$inventory_pin"
```

This task grants no installation or protected store operation. The
owner handles macOS installation separately, and archive execution
requires its own recorded decision. Keep the earlier packages and
protected records unchanged.

### Prepare the local package for a failed diagnostic

[Task-211](../tasks/Task-211.md) adds one component to the existing
installation. Its only destination is
`/Library/PrivilegedHelperTools/org.openknxstudio.replacement-retire`.
The installer checks the parent directories and absence of this leaf.
Its preinstall invokes only the bundled read-only preflight with
`--replacement-retire`. The package cannot install a service, change
the existing three helpers or perform the archive.

Use the ordinary account on arm64 macOS. Keep the established
offline toolchain and caches. Choose a new lowercase candidate name.
The package preparer exports raw Git blobs from editor
`1f34b158731a448e62833d8ee8d596148d9f28f3`, checks the compiler,
Cargo, both Git checkouts, combined lock and normal build graph and
invokes `verify.py --build-retirement` in a private temporary tree.
Only the archive helper and the installer preflight are selected.
No product, incident files or simulator are required.

```sh
proof=experiments/task166-download-review
python3 -IB "$proof/test_retirement_contents.py"
python3 -IB "$proof/test_retirement_package.py"
python3 -IB "$proof/retirement_package.py" --stage-retirement "$set_name"
```

Retain the printed inventory and package SHA-256 values, both program
identities and the build record independently. The fresh mode 0700
directory `private/evidence/task211-retirement-<set_name>` contains
only `build.log`, `retirement-inventory.json` and
`OpenKNX-Studio-Expired-Diagnostic.pkg`, each mode 0600.
Never reuse a directory or continue from a partial result.

Set `inventory_pin` to the recorded inventory SHA-256. Reopen the
candidate before any installation handoff. The last command makes
disposable private copies for negative checks.

```sh
python3 -IB "$proof/retirement_package.py" --check-retirement "$set_name" "$inventory_pin"
python3 -IB "$proof/test_retirement_package.py" --with-candidate "$set_name" "$inventory_pin"
```

Verification checks the inventory, log and product digest before
using the native package decoders. It compares distribution and
component policy, the raw file table, bill of materials, modes,
owners, payload and script archives, then compares the expanded
contents and executable identities. Preserve an unexpected attribute
or any mismatch and investigate it. Never remove metadata to make
a package pass.

The package is unsigned. The local ad-hoc signatures of both arm64
programs use the hardened runtime. They do not attest publisher
identity. Apply the [owner installation procedure](../experiments/task153-broker/provisioning/OPERATOR-ACTIONS.md)
to the exact candidate. The owner must separately approve and open
the package and handle macOS authentication. Respect any platform
refusal. Verify the installed receipt, sole new leaf, code identity,
permissions and original helpers independently. Installation cannot
authorize [preserving the failed attempt](#preserve-the-expired-failed-connection-attempt)
or a new diagnostic.

### One protected device ceremony

[Task-187](../tasks/Task-187.md) consumes the retained continuous
observation. Only its first call can take the operator connection and
lease. Before displaying the challenge the broker checks the original
admission, selected host and material, exact physical proposal, effects,
recovery and five spans again. A rehearsal connection cannot submit a
physical proposal through the previous review method.

The challenge, proposal and existing session all impose exclusive
deadlines. Retain the earliest monotonic deadline and the latest
observed wall time including fractional seconds. A backwards clock,
expiry or latched cancellation blocks progression. During operator I/O
the broker checks both clocks and cancellation around short socket
waits, including partial frames and the final client half-close.
Accept only one nonempty submission within the frame limit and require
EOF before verifying it. Recheck the protected inputs under the same
lock after the interaction.

The exact signed review and first journal record must be durable
before a receipt can be sent. Check the bound journal and deadlines
before and after sending the receipt. Local send completion only
indicates socket delivery to the operating system. It cannot establish
that the browser displayed the receipt. A refusal after recording
consumes the journal and appends a stopped record if the evidence
files remain trusted. A partial or untrusted record stays blocked.
Neither the receipt nor the in-memory handoff can be restored from
disk to retry the session.

The handoff retains the borrowed plan, checked device journal, original
lock, cancellation and deadlines. It contains no device key. The
[foreground dispatcher](#foreground-dispatch-from-one-admitted-handler)
consumes this handoff. Only a disposable test endpoint, local peer and
software authenticator were used to exercise it. The check-only
executable remains unchanged.

### Delivering the closed journal to the reviewing account

[Task-194](../tasks/Task-194.md) adds a capture client to the connected
build. The unprivileged operator uses a fresh private directory (mode
`0700`) and `task194-collect-review --review-and-collect <proposal_sha256>`.
The pin must come from the separately selected device proposal. The
client exclusively reserves `download-steps.jsonl` (mode `0600`) before
connecting. No other destination or socket can be selected. Keep the
directory stable throughout the interaction.

The device endpoint accepts only the distinct schema 1
`begin_replacement_with_journal` request with the selected
`proposal_sha256`. Both peers retain the authenticated connection.
The browser still receives just the recording receipt. A separate
request, diagnostic connection or previous review cannot retrieve a
journal. The server deducts two seconds from the original admission
window before review. The device ceremony still needs its complete
timing reserve. Transmission has at most two seconds and remains
subject to the original deadline, expiry, clock and cancellation checks.

The dispatcher retains a snapshot of the exact checked terminal file
under the protected lock, after matching internal readback and all four
confirmed closures. It releases no assertion or authorization material.
The server sends the following fields once, in order, then closes its
write half.

| Field | Encoding |
|---|---|
| Marker | ASCII `OKNS-JOURNAL-1` followed by LF |
| Selected proposal and full journal digests | Two consecutive 64-character lowercase SHA-256 strings |
| Length | Four-byte unsigned big-endian byte count, 1 through 65536 |
| Journal | Unmodified redacted JSONL of exactly that length |

The client verifies the service, framing, digest, EOF and 108 compact
records including the header and matching terminal association. It
checks the reserved file and directory again, syncs and reads back the
bytes before printing `operator_journal_sha256`. Its own session limit
starts before reservation. Only the [independent reader](#independent-device-after-selection)
checks the full ordered transcript against its own plan.

There is no second submission or acknowledgement. Require both the
protected result and an equal operator digest before selecting an
independent readback. A lost connection or local filing failure may
follow device writes. Retain empty, partial and one-sided evidence for
reconciliation and do not retry automatically. The connected rehearsal
uses the [foreground host](#one-use-foreground-host) transfer path.
Installation, cross-account operation and physical transfer remain
unqualified.

### One-use foreground host

[Task-196](../tasks/Task-196.md) builds `task196-replacement-session` in
the temporary connected project. It is a separate executable from
`task172-replacement-check` and `task192-replacement-host`. Both earlier
commands continue to reject the device mode. The foreground host accepts
exactly one of the following arguments.

| Argument | Effect |
|---|---|
| `--check-replacement` | Check the running installed image and protected inputs, then exit. |
| `--serve-connection-check` | Serve the one-use [connection diagnostic](#checking-the-operator-connection-without-a-device-read) for the selected account. |
| `--serve-reviewed-replacement` | Admit one journal capture on the fixed replacement socket. A valid admission can start the fresh device read. The live passkey review, durable receipt and terminal authorization precede any write. |

For the third mode, start only in a dedicated foreground terminal with
effective root and wheel. All three standard descriptors must be terminals
with the calling foreground process group. Keep the terminal stable and
under the operator's control. The session cap starts before the terminal
and signal checks. The existing protected admission checks the installed
path and image pins, lock, operator, peer, material, proposal and clocks.
The command rechecks the terminal before passing the same authenticated
channel to the device handler. Only the separate unprivileged capture
client supplies the proposal digest and receives the journal. The device
key is requested at the [controlling terminal](#one-foreground-authorization-input)
only after review. It has no command-line or environment input.

The command installs a single cancellation observer before admission.
Using [nix 0.31.3](https://docs.rs/nix/0.31.3/nix/sys/signal/struct.SigSet.html),
it adds INT, TERM, HUP, QUIT and TSTP to the initial thread's mask.
The observer verifies inheritance and calls
[sigwait](https://developer.apple.com/library/archive/documentation/System/Conceptual/ManPages_iPhoneOS/man2/sigwait.2.html)
on exactly those supported signals. The first observed request latches
cancellation. Further requests leave cleanup under the same limits.
The observer has a two-second startup bound. All threads must inherit
and keep the mask, and the launcher must leave these signals available.
Inherited ignored signals are discarded by the OS. Termination by KILL,
STOP, a crash, lost terminal or OS failure can defeat normal cleanup.
Do not embed this one-shot entry in a long-lived application. The mask
and observer last until process exit.

Require a successful exit and matching `writer_journal_sha256` and
`operator_journal_sha256` values. The writer confirms its local send
only. A missing report, cancellation, failed write, lost peer or failed
operator filing requires investigation. Preserve the named endpoint and
all records, check the physical state independently and do not reissue
the operation. Even a matching pair still needs independent readback
and physical function evidence.

The temporary test binary has no installation authority. Use an explicitly
qualified build with its own protected executable and code-signature
pins, current physical selection and separately authorized installation.
Verify both accounts and the correlated diagnostic, then reconcile the
retained socket and check actual route, recovery, access and timing
before opening a device session. The offline tests run unprivileged
with ephemeral credentials and a local simulated peer.

### One foreground authorization input

[Task-184](../tasks/Task-184.md) supplies a private input module for the
dedicated macOS host. The library dispatcher must already have the
locked physical selection and the single verified
review, including successful receipt delivery. Terminal access establishes
no human approval. Refuse a lost or expired review, a rehearsal, or any
request without the qualified execution path. No key goes through the
browser, IPC, MCP, arguments, environment, files or journal.

Use a trusted foreground console dedicated to the operation. The selected
notation is exactly eight ASCII hexadecimal digits for the unsigned
32-bit value, with leading zeroes preserved, followed by Return. This
is a host convention. It neither selects a key nor interprets the
blank ETS field. A malformed line cannot be retried. The service gets
one typed `AuthorizeRequest` from the pinned fork, only after restoration.
The device can still refuse access. Do not log the request or its bytes.

The reader opens only the controlling terminal. It verifies the foreground
process group, disables and checks echo, discards pending input, then
prompts. It observes cancellation and the earlier of the supplied
monotonic deadline and a 30-second input limit. It stores at most eight
digits and reads at most 256 bytes into fixed-size buffers. Invalid
input stays hidden while the current line finishes. At the discard
limit the reader waits for cancellation or expiry without further reads.
It changes the calling thread's job-control signal mask temporarily.

Restoration flushes pending input on both sides of the immediate settings
change and compares the entire terminal state and original signal mask.
The first macOS tests found a pending-input bit after restoring canonical
mode. Apple's [XNU terminal implementation](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty.c#L1313-L1345)
and [input flush](https://github.com/apple-oss-distributions/xnu/blob/xnu-12377.1.9/bsd/kern/tty.c#L1778-L1785)
explain the observed transition. The code checks exact equality after
the final flush. A pre-existing pending-input bit prevents prompting.

Fatal signals, process death or a lost terminal can interrupt cleanup.
No time guarantee covers stalled operating-system calls. A changed or
untrusted terminal, other observers, input injection and terminal
recording are outside the protection of an echo flag. Clearing owned
buffers cannot guarantee erasure of all copies in the system or fork.

Run the terminal suite unprivileged on arm64 macOS with the same clean
`PLAN_FORK` used for the connected rehearsal. The focused mode needs
neither a manufacturer archive nor the two simulator trees. It uses owned
pseudo-terminals with synthetic data and an injected foreground check.

```sh
python3 -B experiments/task166-download-review/verify_connected.py --terminal-only
```

### One-use replacement browser

[Task-227](../tasks/Task-227.md) shows the physical handoff next to
approval. The passkey response submits automatically. A matching receipt
directs the operator to Terminal. Enter the hidden value only at
`device_input.prompt`. The host allows at most 30 seconds from that
prompt, including any delay before the browser displays the receipt.
Type all eight characters in one sequence and press Return once.
The terminal hides input and does not support editing. Backspace and
Delete invalidate the entire entry. If you make a mistake, stop and
report the cancellation without sharing any input.
If the prompt is absent or the session has ended, stop and reconcile.
Rehearsals never request terminal input.

[Task-169](../tasks/Task-169.md) builds a separate macOS client inside
the temporary proof. The offline build uses the ordinary product
dependency without management writes. The connected build adds only
test peers for this client. Neither build installs a service.

The only accepted invocation is `task169-replacement-review --review`.
It requires a qualified operator session, a clean Safari profile and a
replacement-capable service at the fixed endpoint. The installed
property service does not meet this requirement. Do not run the client
against it. No plan, socket name, URL or credential is accepted on the
command line.

After checking the service peer, the client requests a replacement
review and caps the remaining local session at the earlier of its
original monotonic deadline and the returned challenge expiry. It binds
only the Task-153 IPv4 loopback address. The bootstrap opens the fixed
localhost origin and passes the session secret in the fragment. Static
page and script responses contain no review data. The first valid
ceremony request consumes the view. The client must remove its bootstrap
file before sending the view. It forwards the original submission bytes
once, half-closes the Unix stream and accepts only a matching recording
receipt. Loss of the receipt leaves the outcome uncertain. Check the
protected journal before considering any further action.

The transport tests use ephemeral loopback ports with the fixed Host
and Origin headers, a private bootstrap file and Unix socket pairs.
They exercise the HTTP parser, response headers and one-use exchange.
They do not open Safari, check an installed root peer, use an actual
credential or establish what an operator saw.

## Prior property journal

The successor checks the Task-153 property plan against the spent assertion,
the proposal's direct gateway and the individual address. The old plan may
have expired. Its original consumption must fall inside the approval window.
The protected `execution` directory must contain exactly the six records
left by the one-shot guard. A remaining route marker, missing file,
unknown file or inconsistent record blocks review.

The consumed grant name uses the first 16 bytes of the assertion digest.
The intent and four ordered records use the operation ID digest. Check
the embedded plan, grant ID, initial uncertainty, desired readback,
restore intent, restored readback and confirmed device and gateway closure.
Require nondecreasing timestamps. An already started restoration may finish
after the approval expires. This check concerns historical file evidence.
It cannot identify the current device or prove exclusive use of the bus.

The lease checks the original plan file and all six named records when
acquiring the lock. Before issuing the challenge and before storing the
response, it repeats the checks and compares the combined digest. The successor envelope now
uses schema 2 and includes `property_history_sha256`. An existing envelope
of either schema still prevents reuse. The reader never deletes a route
marker or repairs a predecessor.

### Reproduce with the historical writer

The default verification uses the current Task-020 filesystem writer.
To use the archived writer, prepare the following three editor blobs in
a fresh private directory and follow the [connected rehearsal](#connected-loopback-rehearsal)
with the same environment. Only the test writer is replaced. The
verifier checks each archived SHA-256 before compilation. Neither form
accesses the installed property service.

```sh
umask 077
export TASK027_PROPERTY_SOURCE="$PLAN_BUILD/property-de571a6"
mkdir "$TASK027_PROPERTY_SOURCE"
for name in guard.rs dispatcher.rs dispatcher_tests.rs
do
    git --no-replace-objects show "de571a6a582c87a0af8386c7431968037e8d1ba5:experiments/task020-guard/$name" > "$TASK027_PROPERTY_SOURCE/$name"
done
python3 -B experiments/task166-download-review/verify_connected.py
```

## Step journal

The temporary broker now consumes the witness directly into a synchronous
journal. Its production constructor requires a fresh protected execution
directory. The offline tests use a private temporary directory. Creation
is exclusive and every record requires both file and directory sync. The
header binds the exact proposal digest. A durable attempt precedes exposure
of each ordered step. A typed observation must match before advancing.
A received response is recorded even if cancellation or expiry intervenes.
The journal bounds each record to 2 KiB and the whole file to 64 KiB.
Byte payloads are compared directly and represented by length and digest
in private evidence. Raw hardware evidence still requires separate capture.

The fork performs basic restart, disconnect and retirement together.
One intent covers indices 50 through 52. Even a matching outcome leaves
index 53 pending. No journal record proves independent postconditions,
restoration or a physical effect. A surviving partial file blocks reuse.
There is no resume path. Keep journal I/O off the async executor. A real
dispatcher must still own the route, enforce trusted time, check cancellation
and collect qualified evidence for the connection and each operation.

### Basic restart failure evidence

[Task-233](../tasks/Task-233.md) scopes a terminal diagnostic to the
single error returned by the pinned public `restart_basic` call. At
knust revision `a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0`,
`src/transport/management_session/basic_restart.rs` awaits retirement
before returning the acknowledgement result. A retirement error can
therefore obscure an earlier error. A deadline alone cannot identify
the phase. Separate cleanup flags describe the outer session only.

Keep the grouped outcome unknown and the device quarantined on failure.
Preserve the original generic `download_link.restart` in historical
records. Neither elapsed time nor a later matching memory sample can
reconstruct missing transport evidence. Changes to the adapter require
a separately reviewed host build before they apply to hardware.

### Protected device journal

[Task-186](../tasks/Task-186.md) keeps the original route lease,
including its host binding and store lock, together with the open file
for the exact assertion written by this invocation. Derive the expected
length and SHA-256 from the serialized record in memory. Only the
successor can make this handoff. A pathname or a surviving file cannot
reconstruct it. The standalone property directory cannot receive a
physical replacement journal.

For the physical purpose the same protected execution directory must
contain only `replacement-assertion.json` before creating the journal.
After creation require exactly that file and `download-steps.jsonl`.
Compare each open file with the current leaf under the held directory.
Check the owner, private mode, ACL, type, single link, length and digest.
Bound the assertion to the broker configuration limit and the journal
to 64 KiB. Update the expected journal digest from successfully synced
records, including their LF terminators. Verify the record files before
and after appending. Recheck the fixed store path in the installed build.

An offline review can record an assertion and header. Returning a device
intent also requires a bound host. Before preparing an intent and again
after syncing it, recheck the lock identity, manifest digests, protected
selection and archive, predecessor assertion and completed property
history. A lost binding stops the in-memory journal permanently. Keep
all partial evidence. Do not append a diagnostic to an untrusted journal.
An outcome already received can still be recorded in intact files after
expiry or a change to the host selection. It cannot enable another step.

These checks assume cooperating privileged processes honor the store
lock. They detect observed changes at file boundaries. They provide no
atomic snapshot against a concurrent privileged writer. The issuer of
a future request must still check clocks, cancellation and the live
device at the appropriate dispatch boundaries. No stored evidence
enables replay or establishes a physical operation.

## Preparing the selected writes

The test adapter in `poc/product-download/plan-proof/selections.rs` takes the
reviewed plan, supplied target and complete path capacity. It prepares 18
load controls, one Device Control change and 20 memory writes before the
peer can unload an object. Both request and Verify Mode response lengths
must fit. An unexpected index invalidates the remaining sequence. The
peer must exhaust it before basic restart.

A separate check consumes each selection into the corresponding public
knust connected attempt. Construction leaves every attempt undispatched.
Approval, actual authorization, Verify Mode, session ownership and evidence
of delivery must be enforced independently at execution time.

## Connected loopback rehearsal

The opt-in Task-027 test runs a temporary unprivileged broker and a separate
UDP simulator on 127.0.0.1. It rejects external gateways. The regular
Task-166 test keeps its offline behaviour. Use the [reproduction inputs](#reproduction)
above on arm64 macOS and retain the original MIT notice in the parent of
`PLAN_SIM`. Set `PLAN_SIM_EXTENDED` to a separate private copy of the
standalone simulator with the same notice inside that directory.

The original knx-sim 0.12.0 peer sets the standard frame flag in
`src/device/transport.rs` in `respond` even for long replies. In the
second copy only, change that one `ctrl1` field to
`if tpdu.len() > 16 { 0x3c } else { 0xbc }`. See the Task-165 fork record
`TASK165-QUALIFIED-MEMORY.md` for the cEMI v01.04.02 frame and length rules
in sections 4.1.5.2.3 and 4.1.5.3.2. Keep the fork's rejection unchanged.
The original peer is required for the failure case. Neither peer is shipped.

The script checks both Rust source trees and Cargo files, the license,
product archive, clean fork revision, exact feature set and combined lock.
It builds each peer separately. Use a private build directory. Each
peer announces only its endpoint. The driver obtains the starting
image through the fork's typed management reads on loopback.

```sh
umask 077
export CARGO_TARGET_DIR="$PLAN_BUILD/target"
mkdir -p "$CARGO_TARGET_DIR"
rustfmt --edition 2024 --check --config skip_children=true experiments/task166-download-review/*.rs
python3 -B experiments/task166-download-review/verify_connected.py
```

Before the challenge, the driver holds the store lock and reserves
`sampling.pending` in the empty successor directory. Both the file and
directory are synced before possible contact. An interruption or uncertain
close leaves the marker in place and blocks reacquisition. Only absent
contact or confirmed cleanup permits removing it and syncing the directory.
The driver checks the selected route, capacity, identity, control and load
states, then reads five spans in chunks of at most 12 bytes without a key.
Only a complete different starting image with confirmed cleanup can return
to the caller for review. The store lock continues through the challenge,
dispatch and final cleanup. Separate tools on the bus remain independent.

[Task-171](../tasks/Task-171.md) divides the five spans into 1, 1, 1,
4 and 6 sections respectively. Each section is at most 96 bytes and
uses a separate tunnel and management session. Each repeats descriptor,
path capacity, clear Device Control, serial, application and loaded-state
checks. Only the expected address and length may advance a section.
Every attempted section retains its primary failure and both closure
observations in a fixed in-memory report. The fence covers the whole
sequence. There is no saved cursor or retry.

One 90-second monotonic limit and the earlier selection expiry constrain
the preflight. Gateway setup, capacity and device requests share this
budget. Cleanup remains separately bounded after cancellation or expiry.
The physical observation used the same span boundaries with different
checks and pacing. It measured neither this implementation's timing nor
the reliability of the longer in-session comparison. The result is
sequential and cannot establish atomicity.

### Independent peer baseline

The registered product application member has no `CompareMem` element.
For this mask the pinned peer seeds System 7 memory from those comparisons
(`src/device/build.rs`, `build_system7`). Unwritten cells read as zero
(`src/device/memory.rs`, `Memory::read`). The mapped load-state status
area is outside the five spans. The complete rehearsal therefore pins
868 zero bytes before opening the first tunnel. A successful comparison
with this synthetic baseline is not evidence about a physical device.

### Dispatch and independent check

During dispatch the driver checks identity before a single synthetic authorization, reads
all five spans and compares the starting digest before unload. A separate
PID14 read must confirm Verify Mode before the first memory write. After
the fork retires the restart and the gateway closes, a fresh tunnel checks
the descriptor, cleared mode, identity, three load states and all 868 bytes.
The synchronous journal records intents and observations between exchanges.
An exclusive terminal receipt preserves the proposal digest, result,
quarantine decision and cleanup of both sessions even if the step file
has a partial line. An unavailable receipt fails closed. The temporary
directory is discarded after assertions. No physical success or functional
effect can be established here. A possible write still requires quarantine.

### Rehearsing the recorded device proposal

[Task-188](../tasks/Task-188.md) joins the single review to the
connected executor in the simulator test build. The only entry
consumes the in-memory handoff. Its destination is the same IPv4
loopback endpoint used for the first continuous observation. The
private gateway in the proposal is never used for these datagrams.
The existing rehearsal entry still refuses device proposals. There
is no installed entry for this exercise.

The test supplies one synthetic authorization request through a
callback. Before requesting it and after it returns, check the held
selection, evidence, both clocks and cancellation. Reserve more than
96 seconds before asking. That allowance consists of 20 seconds for
a new tunnel, the identity and authorization steps and the complete
starting comparison, plus the 76 seconds for the remaining simulator
work described below. Give the input at most 30 seconds from the
excess. A 120-second window with no elapsed time therefore leaves at
most 24 seconds for input. No elapsed time can be recovered by opening
a new connection.

After the path and device capacities have been checked, construct
the typed writes from the journal's immutable device steps. The
separate simulation selector is used only by the original rehearsal.
Check the cleared control mode, serial, manufacturer, both comparisons,
application and loaded objects before supplying the test credential.
The selected authorization level is zero. Recheck the entire starting
image on that same session before the first unload. The fork owns
every transport exchange, including restart and retirement.

After successful writer retirement and gateway close, use a new
session for the full comparison. Check the fresh path and device
profile, three loaded objects and five spans. Append
`device_rehearsal_terminal.v1` within the same journal, with the
proposal digest and closure observations. A subsequent
`device_rehearsal_filing_refusal.v1` overrides a comparison if the
last sync consumes the remaining time or a final check fails.
Untrusted evidence blocks appending. Any possible change retains
quarantine, including a matching simulated result.

Two failure tests retire the first simulator after review and start
a second simulator on the same dynamic loopback port. Only these two
modes accept the previous port on standard input. They emit at most
one marker for the simulator's public authorization event. The marker
contains no key or telegram. A changed profile must prevent this
event. A changed starting byte must prevent the unload, even after
an accepted synthetic credential. The unmodified peer separately
tests an unconfirmed long memory response and uncertain device close.

Run the connected command above. For a serial run of just the
device cases, add `--device-only`. The runner allows up to 12 seconds
for the child process to import the product and announce its endpoint.
This wait cannot extend an already issued review. This test supplies
no physical writer receipt, functional observation or qualification of the
simulation time limits on hardware.

### Timing before the first unload

[Task-175](../tasks/Task-175.md) adds a timing policy to the synthetic
connected rehearsal. The operator socket limits sampling, review and
receipt delivery. It does not renew the challenge. The journal inherits
the challenge's monotonic deadline and the earlier of the proposal and
challenge expiries. Before issuing new work, use the smaller remaining
interval on those two clocks. A backward wall-clock observation,
cancellation or exhausted interval stops progression.

After matching the complete starting image, require **more than 76
seconds** of remaining authority before preparing the first unload.
Repeat that test after persisting its intent. An insufficient window here
before the intent
leaves ten read and authorization steps, a timing refusal and the
terminal report. A durable unload intent without an outcome requires
conservative quarantine even if a timing check stopped dispatch.

| Stage | Reserved seconds in the simulator |
|---|---:|
| Configuration through the last completion, including journal writes and Verify Mode confirmation | 20 |
| Basic restart with its own disconnect and retirement | 12 |
| First gateway disconnect | 5 |
| Independent reconnect, capacity, status and all readback spans | 20 |
| Final device close | 12 |
| Final gateway close | 5 |
| Journal margin | 2 |

The configuration and independent readback each have an aggregate
deadline. A new request must fit the remaining stage window and leave
the later reserves intact. Await the fork's restart directly after
checking the full restart allowance. Cleanup has separate bounded time
even after expiry. Record an observed Verify Mode response before
attempting its independent property read. A failure there prevents
further configuration.

Recheck the remaining interval after recording independent readback and
closing both sessions. Carry the last precise wall time through filing.
If the terminal sync crosses expiry or cancellation, preserve the sealed
comparison and write `loopback-filing-refusal.json` for the same proposal.
This refusal takes precedence over `loopback-terminal.json` and requires
quarantine. Failure to file either record also requires quarantine. An
interrupted filing or a terminal file alone cannot establish success.
No file permits resumption.

These values are limits for the local peer. Neither a completed rehearsal
nor the older sectional sample establishes time bounds for a real
device or filesystem. Do not apply these simulation thresholds as a
hardware qualification.

### Foreground dispatch from one admitted handler

[Task-190](../tasks/Task-190.md) joins the admission, continuous
Before, single review, foreground authorization input, connected writer
and internal comparison in the temporary macOS library. In a non-test
build `Handler::run_device` consumes the admitted handler with no other
argument. There is no command line for a gateway, file, input callback,
key or received assertion. The earlier checker still only checks its
inputs. The library is neither an installed nor a qualified writer.

The route value retains the selected and observed gateway, target and
elapsed monotonic time of the complete locked Before. Its fields are
private. The non-test path requires equality of both destinations,
the exact current private IPv4 selection on port 3671, the same target
and the direct non-Secure profile. Recheck the route before the review,
input and both sessions. Only a test build accepts a local replacement
peer and synthetic input. It requires the observed 127.0.0.1 endpoint
throughout. A rehearsal cannot switch to the selected physical gateway.

#### Operating limits for the selected experiment

A time check can prevent a late start. It cannot predict the time a
physical write will take. For each of the three work intervals use
the larger of the [measured 12.533 seconds](../tasks/Task-027.md#continuous-before-on-hardware--2026-12-29)
and the current locked observation. Round that duration up to whole
seconds, add one five-second request allowance and two seconds for
filing. The repeated allowance is a conservative admission policy for
this experiment, with no equivalence claim between reads and writes.
It refuses to shorten an interval after a faster sample. Reject an
empty measurement or one exceeding the 90-second observation limit.

- Reserve one interval for opening the writer, rechecking the profile,
  authorizing once and matching all starting bytes in that session.
- Reserve one for configuration, including the Verify Mode observation
  and synchronous journal checks. Require the entire remaining
  configuration and cleanup allowance before the first unload and
  again after its durable intent.
- Reserve one for the new session and full comparison after restart.
  Separately retain 12 seconds for restart and retirement, 5 seconds
  for the writer gateway, 12 seconds for the last device close,
  5 seconds for its gateway and a final 2 seconds for filing.

For a 12.533-second observation this reserves 3 × 20 + 36 = 96 seconds.
The remaining allowance at the first unload must exceed 76 seconds.
At 13.001 seconds these minima become 99 and 78 seconds. A 16-second
observation needs 105 seconds after input. Even without other costs,
the original 120-second session could then have only 104 seconds left
and the service refuses before presenting a challenge. These are hard
limits on permitted work. The actual device, interface, authorization,
write and restart timing still require separate assessment. Never
extend a deadline or hurry a review to fit these limits.

Before displaying the challenge, subtract the full execution reserve
from the earliest remaining wall and monotonic limits. Round the
exclusive submission time down to a whole UTC second and refuse
an empty interval. The browser receives that earlier submission
deadline in `expires_at_utc_seconds`. The original challenge, proposal
bytes and immutable operational expiry remain unchanged. The service
enforces the reduced window through receipt of the entire frame and EOF.
It rechecks the full reserve before recording and sending the receipt.
The terminal receives at most 30 seconds of the remaining excess.
Nothing can renew either operational clock.

The [controlled delay test](../tasks/Task-203.md) also charges the
two seconds reserved for journal delivery. With exactly 12.533 seconds
spent on the Before, at most 120 − 12.533 − 96 − 2 = 9.467 seconds
remain for all other work through terminal input. Admission, browser
review, confirmation, whole-second rounding of the submission limit
and the handoff to the terminal can reduce the usable time further.
The local peer accepted a synthetic assertion, then refused a late
terminal response before dispatch. A confirmed receipt alone cannot
establish execution or qualify the time available to a human operator.

[The HTTP timing test](../tasks/Task-212.md) uses the same budget with
a disposable capture client and an ephemeral loopback server. It waits
250 ms before connecting and 350 ms before requesting the page.
The server must remove its temporary bootstrap before returning the
challenge. The service sends its receipt over the local socket.
The HTTP reply and the terminal prompt can then proceed independently.
The test records both times and waits for its simulated page to accept
the receipt before declining terminal input. A separate run leaves the
displayed challenge unanswered through expiry.

#### Review time for a new device replacement

[Task-216](../tasks/Task-216.md) separates the time for authentication
from the time reserved for the device work. In the updated source the
dedicated foreground host and journal capture client each start a
200-second timer. The host starts before checking its terminal. Connecting
the client later cannot restart the host timer. The diagnostic, property
and proposal-only paths retain their previous limits. Installed copies
retain their original policies until separately qualified and replaced.

At issuance the device operation gets at most 200 seconds, subject to
the original proposal expiry. The host still enforces the earlier
session limit and reserves two seconds for delivery. Record the device
operation expiry with the assertion and journal. Each subsequent check
must honor the shorter remaining interval on the wall and monotonic
clocks. A successful assertion cannot restart either clock.

Authentication still expires within 120 seconds of issuance. The
submission deadline is the earlier of that limit and the remaining
operational deadline less the full dispatch reserve. Round down for the
displayed exclusive UTC cutoff. Browser work remains limited to 110
seconds from client setup and terminal input to 30 seconds within the
remaining excess. The terminal allowance is part of the combined budget.

[Task-222](../tasks/Task-222.md) applies the 200-second replacement
ceiling to the independent reader. Reject a zero or longer journal
interval, timestamps at or beyond its recorded expiry and a measured
Before plus dispatch reserve that exhausts the session. Retain the
strict remaining-time checks at unload and restart. The evidence check
can reject an impossible schedule. It cannot renew a session or prove
the monotonic timing of a past operation.

| Before | Dispatch reserve | Maximum combined review and input |
|---|---|---|
| 12.533 s | 96 s | 89.467 s |
| 13.001 s | 99 s | 85.999 s |
| 16 s | 105 s | 77 s |

These upper bounds assume immediate setup and sufficient proposal
lifetime. They do not establish a minimum time available to a person.

For an actual review, time starts before the foreground terminal checks
and waiting for the client. Review the [inert preview](#preview-the-prepared-device-review)
before starting the foreground session. The live review still requires
checking the displayed proposal, effects, recovery, digest and deadline.
Decline if there is insufficient time. The simulation uses a software
authenticator and no Safari launch. Its timings cannot establish the
time a person needs or the duration of device operations.

#### Terminal records and release

The device route uses `device_writer_terminal.v1` and the overriding
`device_writer_filing_refusal.v1`. The terminal adds `locked_before_ns`
and `dispatch_reserve_seconds` to the fields of the
[rehearsal evidence](#reader-acceptance-of-a-closed-writer-journal).
The original clock and protected journal are checked after syncing the
terminal. Only a matching full comparison, four confirmed closures,
preserved quarantine and successful final checks return the digest of
the entire journal. Refusal, cancellation, filing failure and uncertain
cleanup release no digest. No result establishes functional operation
or recovery. Never derive a missing trusted reference directly from a
possibly incomplete file.

The existing `--device-only` test selector uses disposable admission,
an in-process authenticator and local peers for this flow. The only
foreground records created by the offline tests use synthetic
inputs. The independent reader checks the device format under
[a separate selection](#independent-device-after-selection).
No house access or installation follows from these tests.

## Continuous Before measurement

[Task-182](../tasks/Task-182.md) measures the read-only part of a
continuous session. The earlier [longer read](../tasks/Task-027.md#first-authorized-hardware-preflight--incomplete)
failed after a partial range. Sectional observations cannot answer
whether one session can return all five ranges. This measurement
has its own operator-selected purpose. It cannot reserve a write,
satisfy a postcondition, replace the fresh checks under the approval
lease or establish an upper bound for a future operation.

Use the [readback build and file controls](#independent-image-readback)
in a fresh private directory. Keep the same two input filenames.
For the Before command use schema 2 with the same gateway, individual,
group, serial, mask, application, plan, direct-line confirmation,
Secure exclusion and expiry fields. Omit both `writer_retired` and
`download_receipt_sha256`. Supply exactly these two additional fields.

| Field | Meaning |
|---|---|
| `exclusive_commissioning_confirmed` | True after confirming no competing work on the selected route |
| `before_image_sha256` | Nonzero lowercase SHA-256 string from the previous complete sparse Before comparison |

The operator must independently confirm the target, prior evidence,
route and permission to read. Passing the input SHA-256 to
`--check-before` checks the files offline. Only `--measure-before`
with that digest selects a continuous read. The command exclusively
creates and syncs the intent in `switch-readback.jsonl` before contact.
An existing partial or complete record prevents reuse. Never replay
an interrupted attempt automatically.

The device session checks the selected profile, including both PID78
comparisons, without sending an authorization request. Each memory
read selects at most 12 bytes. The five spans require 76 successful
reads covering 868 bytes. Allow at most 30 seconds for the observation
and the same independent device and gateway cleanup limits as the
After command. Preserve the observed durations, partial lengths and
separate closure results even when comparison is unavailable.

Only a complete, closed sample different from the plan and equal to
the prior image can produce `baseline_reproduced: true` and a
`measurement_sha256` over both records. Do not give that digest to
the passive observer. A changed baseline requires a new review. No
result is a deployment receipt, write timing qualification or evidence
of access level. A physical measurement and an owned peer result must
be recorded separately.

## Continuous observation under the operator lock

[Task-185](../tasks/Task-185.md) adds a read-only preparation step to
the temporary broker. The original one-use endpoint passes its accepted
operator, route lease, prepared selection, cancellation flag and latest
precise wall-clock reading together. Only the endpoint can construct
this admission in a non-test build. The handler accepts no route or
plan from the browser. It requires the physical purpose, the locked
private IPv4 gateway at port 3671 and the same individual and direct
line. The test build substitutes only a local IPv4 loopback peer.

Before contact the operator must still be waiting for the first reply.
An expired or cancelled request, backwards clock, EOF, unexpected
input or changed protected material prevents preparation. Reserve and
sync `sampling.pending` under the original lock. After both syncs
repeat the protected input checks and require precisely the held
marker in the same private directory before opening the tunnel.
Check the file identity, link count, owner, permissions, ACL and
empty contents again before removing it. A changed marker, unexpected
entry or uncertain close stops normal cleanup of the fence. This
assumes the exclusive lock is respected by other privileged processes.
Record the elapsed milliseconds and both closure
observations separately from the primary result. The read window is
capped at 90 seconds under the earlier operator and selection limits.
Cleanup retains its separate limits.

The session checks the descriptor, Device Control, exact PID56 value
and complete path capacity. It compares the serial, manufacturer,
both PID78 values, object 3 type and application. Repeat the device
and application identity and check all three load states immediately
before the 76 memory reads. The compiler and the reader use the same
profile constants. No authorization or write request is prepared.
Only complete, different data with confirmed cleanup can proceed.
Recheck the protected inputs and original clocks, reproduce the exact
proposal and retain the lock, operator and five spans together.

The returned value is an in-memory input for the later ceremony.
Dropping it abandons the connection. The preparation itself issues no
challenge and confers no execution permission. The foreground dispatcher
checks the complete Before again in its own session before unloading.
The local test uses a disposable socket and a simulated identity.
No installed listener or hardware invocation is added here.

## Independent image readback

### Reader acceptance of a closed writer journal

[Task-189](../tasks/Task-189.md) replaces the former After declaration
with a pinned transcript. The protected local rehearsal can transfer
evidence only to a reader using
the same IPv4 loopback socket. A physical writer requires its own
qualified producer and an independently trusted reference. A file,
its name, a receipt hash or a statement of retirement grants no
authority. The continuous Before command retains schema 2 and needs
no writer journal.

The rehearsal finishes inside the existing protected journal. Its
terminal record includes the observed endpoint, plan digest, assertion
file digest and SHA-256 of every preceding byte including the last LF.
The digest handed to the reader covers the **entire** closed journal,
including the terminal LF. Obtain that digest from a trusted source
after the writer has finished. It cannot be stored in the file it
identifies. A digest supplied alongside arbitrary replacement bytes
does not authenticate those bytes. Do not copy the credential or
assertion to the reader.

Use the exact 108 compact JSON lines emitted by the successful writer.
Limit each line to 2,048 bytes including LF and the file to 64 KiB.
Reject duplicate keys, optional decoration, unsupported records, torn
writes, trailing bytes and any later refusal. Validate the exclusive
lifetime and ordered timestamps. The reader checks each recorded
intent and outcome against the locally rebuilt plan. The sequence
includes one level-zero authorization observation, a different
starting image before the first unload, matching memory addresses,
lengths and digests, acknowledged restart and retirement, pending
postconditions and a matching full image. Both device and gateway
closures in both sessions must be confirmed. Quarantine remains in
effect. The transfer makes no claim about a physical load.

The readback records carry the input, plan, review, original assertion,
writer journal and image digests. Recheck private inputs before and
after acquiring the image and before returning a digest. The reader
must match both the locally compiled image and the writer's observation.
A later functional observation cannot be inferred from these records.

Use `python3 -IB poc/product-download/function-proof/postcheck_check.py --handoff`
with the same fork, both peer trees, archive and prior writer inputs
as [the protected rehearsal](#connected-loopback-rehearsal). The
temporary build compiles the reader with only the fork's `dpt` feature.
It stages that exact executable with the separate operator test build.
The writer releases the lease before a fresh process checks the same
peer. The test transfers the original journal unchanged, checks all
13 fresh sections and separately exercises a rejected filing and
uncertain device closure. It accepts no reader path or gateway argument.

### Independent device After selection

[Task-193](../tasks/Task-193.md) adds schema 4 for the physical
writer format. It keeps schema 2 for the continuous Before and schema
3 for the local rehearsal. Use the same private directory and file
controls as [the independent reader](#independent-command-and-inputs).
Keep credentials, executable material and assertions out of the reader
directory. The read-only build still enables only `dpt` in the fork.

Check the reader's build identity before preparing the selection.
The [earlier exports](../tasks/Task-027.md#offline-qualification-of-the-after-reader-and-observer--2026-12-30)
have the same executable name. Only a reader with the device journal
checks can accept this selection. Preserve the original measurement
tool with its evidence. Do not change the schema or fall back to an
earlier mode if this check fails.

Obtain the immutable, complete `download-steps.jsonl` through an
authorized handoff. Independently record the full journal SHA-256
released by the [qualified foreground writer](#terminal-records-and-release).
Confirm successful writer exit, session retirement and exclusive use
of the route. If a reference was never released or closure is uncertain,
stop. Calculating a new digest from a file cannot replace the writer's
result. The reader checks equality. It cannot establish the source of
a pasted value, the writer's identity or the account boundary.

Start with the field types in the schema 3 input table below. Use
`schema` 4, the exact selected private IPv4 gateway on port 3671 and
the original identity, group and plan. Require `writer_retired`,
`exclusive_commissioning_confirmed` and `direct_line_confirmed` all
true, and `secure_required` false. Include the following references.

| Field | Trusted source |
|---|---|
| `plan_sha256` | Reviewed product plan, recompiled by the reader |
| `proposal_sha256` | Exact device proposal verified by the operator |
| `before_image_sha256` | Original different five-span image, matched to the writer's confirmed Before |
| `download_receipt_sha256` | Released SHA-256 of the entire writer journal |

Use four distinct, nonzero, lowercase SHA-256 values. The reader's own
exclusive expiry is independent of the expired or spent write approval.
The two positional digests after the command are the private selection
file SHA-256 and the separately obtained full journal SHA-256, in that
order. Neither identifies a file path.

```sh
task180-image-readback --check-device-readback "$INPUT_SHA256" "$RELEASED_JOURNAL_SHA256"
```

This command verifies the inputs offline. Only a separate explicit
`--readback-device-after` with the same two arguments requests contact.
The old commands cannot activate schema 4. The device commands refuse
a loopback route or rehearsal terminal. Do not launch the contact
mode without the actual authorization and evidence for that operation.

The reader checks the same complete ordered transcript and requires
`device_writer_terminal.v1`. It recomputes the [dispatch reserve](#operating-limits-for-the-selected-experiment)
from the locked measurement, including its floor and rounding. Refuse
an impossible total session or a journal with insufficient time at
creation, first unload intent or restart intent. Whole-second events
can show a contradiction. They cannot reconstruct the writer's
monotonic clock. The intent records both timing values, the terminal
kind, the Before and the already required evidence digests. Only a
successful independent comparison can yield a readback digest. The
physical switch test and recovery still require their own evidence.

### Independent command and inputs

[Task-180](../tasks/Task-180.md) covers one independent observation after
the writer has retired. Check the original operation receipt, actual
retirement, absence of concurrent commissioning, direct route and target
against current evidence before considering any contact. A declaration
or hash in the input cannot establish any of these facts. A different
device, unresolved writer or uncertain closure stops this procedure.

On macOS arm64, with the pinned toolchain and clean Task-165 checkout
in `PLAN_FORK`, run `python3 -IB poc/product-download/function-proof/postcheck_check.py`.
The default runs offline checks. The separate `--loopback` mode requires
the registered private `KNXPROD_GLASS_LITE_FIXTURE` and stock `PLAN_SIM`
from the connected rehearsal. It uses synthetic identity and a selected
memory image supplied to the local simulator through its public product
model. Only `--build-readback` exports a private uninstalled binary.
The local builders accept no operator endpoint.

Use a private directory with mode 0700. Keep the exact registered
`replacement.knxprod`, `switch-readback.json` and, for After only,
`download-steps.jsonl` as separate operator-owned regular files with
mode 0600, one link and no granting ACL. The rehearsal After input is a single
JSON object of at most 4096 bytes with exactly these fields.

| Field | Meaning |
|---|---|
| `schema` | Integer 3. The earlier declaration-only schema 1 is refused |
| `gateway` | The observed 127.0.0.1 socket with its original nonzero port |
| `individual`, `group` | Individual target and selected command group, each as three unsigned byte components |
| `serial`, `mask`, `application` | Array of six bytes, unsigned 16-bit integer and array of five bytes |
| `secure_required` | False |
| `direct_line_confirmed`, `writer_retired` | Both true after independent confirmation |
| `plan_sha256`, `proposal_sha256`, `download_receipt_sha256` | Distinct nonzero lowercase SHA-256 strings for the plan, reviewed proposal and complete closed journal |
| `expires_at_utc_seconds` | Exclusive integer deadline with more than 90 and at most 300 seconds remaining |

Run the binary from this directory. `--check-readback` with the exact
input file SHA-256 reconstructs the fixed three-second object-zero
DPT 1.001 profile offline and checks the plan digest. Only the separate
`--readback-after` mode with that same pin requests contact. It reserves
and syncs `switch-readback.jsonl` before any connection. Never delete a
partial record to resume. Its existence prevents a second run there.

Each of 13 sections repeats interface and device capacity, mask,
control, serial, application and three loaded-state checks. The five
spans use at most 96 bytes per session and 12 per memory read. No
credential, authorization request, write, restart or automatic replay
is available. Cancellation stops the next request after the current
exchange returns. Device and gateway cleanup have separate bounds of
12 and 5 seconds. A failed opening may leave a reservation uncertain.

The terminal entry records the primary outcome, section lengths and
closure results. Matching requires the complete 868-byte After
comparison, confirmed cleanup, stable private inputs and valid timing.
Only a matching run emits `readback_sha256` over both synced lines for
the next observation. Check both records and the private input before
using that reference. No raw device image is logged. This sectional
sample cannot prove an atomic snapshot, successful download or physical
effect. Check the actual function separately.

## Functional switch observation

[Task-174](../tasks/Task-174.md) correlates the command group with a
distinct feedback group. The command must come from the selected button.
The feedback source must be the independently verified reporting device.
Supply the initial state separately and verify both group declarations
as non-Secure DPT 1.001. A one-bit payload alone cannot establish that
type. Never use an old project export as a measurement of current state.

For this test, record the initial light state, have the operator press
the selected button twice with time to observe each result and record
whether the physical light changed after each press. Keep the observations
separate from the indicated source addresses, which are unauthenticated.
The software does not issue lighting commands, poll for status or infer
a physical press. There is no feedback association in the new button
image. A first toggle can repeat the initial state. That window cannot
establish two transitions.

The evaluator consumes one completed receiver report. Confirmed gateway
disconnect is required even with four matching events. Exactly four
selected writes must arrive in strictly increasing receive-time order.

| Event | Required source | Required state |
|---|---|---|
| First command | Button | Opposite of the initial state |
| First feedback | Reporter | Same as the first command |
| Second command | Button | Initial state |
| Second feedback | Reporter | Initial state |

A second sender, additional selected write, missing feedback, ambiguous
ordering or a frame marked as repeated on the medium makes the result
inconclusive. Identical IP retransmissions have already been handled by
the fork. The result retains the two state transitions and their relative
command and feedback times. It cannot prove causation, delivery across
the entire bus, actuator state or physical operation. Task-027 still
requires current routing, independent postconditions and physical evidence.

### Reproducing the feedback experiment

Set `OBS_FORK` to a clean local checkout of the
[Task-173 pin](../tasks/Task-173.md#technical-acceptance--2026-12-29).
The observer and the Task-165 writer have separate pins. Use the pinned
Rust 1.99.1 toolchain, Python 3 and the provisioned offline Cargo cache.

```sh
python3 -IB poc/product-download/function-proof/verify.py
python3 -IB poc/product-download/function-proof/verify.py --loopback
```

The first command runs only policy tests. The second also runs the
receiver over owned IPv4 loopback sockets. There is no device endpoint
argument. Each run exports the exact fork blobs into a private temporary
directory and adds the editor test modules to the exported test target
to reuse its peer. The fork worktree, manifests and lockfile remain
unchanged. The proof checks the resolved host features and compiles
only with `dpt`. Its results cannot authorize a physical download.

### Passive observation command

[Task-179](../tasks/Task-179.md) builds a separate unprivileged Rust
command on macOS arm64. Use the same `OBS_FORK` and offline cache as
above. These commands check the policy and the real command against
the owned loopback peer, then export a private development binary.

```sh
proof=poc/product-download/function-proof
python3 -IB "$proof/observer_check.py"
python3 -IB "$proof/observer_check.py" --loopback
python3 -IB "$proof/observer_check.py" --build-observer
```

Only the middle command opens sockets, confined to its local peer.
Set `CARGO_HOME` to the offline cache holding the Task-153 exacl
checkout. The verifier exports its pinned Git tree separately.
The last command prints the relative binary path and its SHA-256.
Verify the digest before use. The command does not install anything.
Dependency resolution is confined to the pinned temporary project.
The only enabled knust feature is `dpt`. No writer is linked.

Prepare a fresh private directory owned by the operator, mode 0700,
without additional access grants. Directory, input and report checks
inspect the open descriptor for macOS ACLs and reject grants or unknown
entry types. Supply one regular single-link mode
0600 file `switch-observation.json` in that directory. Require a single
JSON object of at most 4096 bytes. All fields are required.

| Field | Meaning |
|---|---|
| `schema` | Integer 1 |
| `gateway` | One private or loopback IPv4 socket address string with explicit nonzero port |
| `command_group`, `feedback_group` | Distinct KNX group addresses as three unsigned byte components each |
| `command_source`, `feedback_source` | Two different expected individual addresses in the same component format |
| `command_dpt`, `feedback_dpt` | Each the string `1.001` |
| `command_secure_required`, `feedback_secure_required` | Each false |
| `starting_state` | Independent observation of the actual load, boolean true for on |
| `route_sha256`, `readback_sha256` | Distinct nonzero lowercase SHA-256 strings referencing independent current mapping evidence and completed readback |
| `expires_at_utc_seconds` | Exclusive integer deadline within five minutes. Leave more than the observation window plus three seconds |
| `window_ms` | Integer 100 through 30000. Choose enough time for two distinct physical presses and responses |

Run the verified binary from the private directory. `--check-observation`
followed by the expected SHA-256 of the exact input bytes performs
offline validation. It cannot establish the source, currency or content
of either external reference. The operator must verify both, confirm
writer retirement, the known starting state and the approved route.
Do not use a historical mapping alone or another commissioning session.

Only `--observe-switches` followed by the same input digest requests
contact. That operation opens one plain UDP tunnel and acknowledges
transport traffic. It sends no group read, group write or management
request. The receiver allows 256 datagrams and 16 selected events.
Setup uses the fork's two-second timeout and strict close uses one
second independently. An interrupt or termination signal during
observation requests cancellation with cleanup. Loss of setup evidence
can still leave a gateway reservation uncertain.

The command exclusively creates `switch-observation.jsonl` and syncs
the attempt and directory before contact. The terminal entry retains
the two status results, selected events, relative nanoseconds and counts.
Each line is bounded to 16 KiB. Keep the original input and both records
private. A previous or partial file blocks another invocation. Check
uncertain closure independently before any further work. No automatic
retry or continuation exists.

The observer returns success only for the two correlated transitions
in a complete window with confirmed closure. Record the actual presses
and physical load changes separately. All records retain
`physical_success: false`. This command cannot turn a historical trace,
a synthetic peer or a matching telegram sequence into a hardware PASS.

### Compare the switch selection with the released After report

[Task-208](../tasks/Task-208.md) adds a separate offline comparison
to the passive observer. Use it after a successful
[device After](#independent-device-after-selection). Keep the digest
released by that exact reader process. Exit status, the original
writer reference and reader retirement still need independent
confirmation. A hash calculated from files supplied together cannot
establish the source of either file.

In the private observation directory keep these three files under the
same ownership, mode and ACL rules as the observation input.

| File | Contents |
|---|---|
| `switch-observation.json` | The fresh proposed observation, including both the current route reference and the separately released `readback_sha256` |
| `switch-readback.json` | The exact schema 4 selection bytes used by the successful reader |
| `switch-readback.jsonl` | Both synced reader lines in order, including the final LF |

Use byte-for-byte copies for the two reader files. Preserve the
originals and exclude the product archive, assertion, key, writer
journal and execution material from this handoff. Supply the SHA-256
of the selected observation input first. Supply the independently
retained readback digest second. Use the linked observer build in
[the experiment record](../tasks/Task-208.md#completion-record) or
qualify a fresh build. Earlier exports have the same file name.

```sh
task179-switch-observer --check-observation-link "$OBSERVATION_SHA256" "$RELEASED_READBACK_SHA256"
```

The observer first checks its own selection. It binds the released
reference to the entire reader file and the observation's
`readback_sha256`. Both lines must share a scope matching the exact
reader selection, its plan and its journal reference. The two JSON
inputs are limited to 4,096 bytes each. Each compact report line is
limited to 16,384 bytes including LF. All 13 sections must match the
selected layout and confirm closure of both device and gateway
connections. The image read from the device must match both the plan
and the writer's result. It must differ from the initial image.

The check compares the recorded start and finish of the completed
read with its original deadline. That deadline may already have
passed when the operator runs this comparison. The proposed observation
must still have its own full window plus the setup and close allowances.
Neither clock is extended. All three files are checked again before
reporting agreement.

`switch_observation.linked` means that the gateway, target address
and command group agree across the selected records. The command
source is compared with the intended button's address. Confirm the
current routing, feedback device and group, DPTs and initial load
state separately. The reader cannot attest to those facts. The
comparison cannot establish that a source is authentic or that a
user pressed the button. It cannot validate the origin of the
released digest, authenticate a journal or establish the current
physical state.

This mode opens no tunnel, writes no receipt and starts no observation.
Investigate any discrepancy before proceeding.
The original `--check-observation` still checks only its own input.
The separate `--observe-switches` command accepts only its original
input digest. Preserve the same exact selection for any authorized
observation.

## Prepare the local host update

Task-217 is a local preparation proof for the Task-216 review window.
The unsigned development package may add only the updater and a second
copy of the reviewed host under the unused names ending in
`replacement-update` and `replacement-next`. Its sole preinstall action
runs the bundled destination checker. Stop on any mismatch, occupied
destination or installer refusal. Require exclusive administration
throughout installation and any later exchange.

After a separately approved installation, independently compare both
installed files and the original host with the retained inventory.
Activation and restoration are distinct operator decisions. Each operation
must verify its own installed identity and the exact ordered pair, hold
the existing enrollment lock, check the retired store and observe no
running service images. Exchange the two names in one filesystem operation,
sync the directory and verify the reversed identities. The inactive name
keeps the other version. No copying over a running image, deletion,
automatic reversal, service start or device authorization is included.
Process observations cannot exclude a concurrent privileged launch.
If the outcome is uncertain or the receipt is missing, preserve both
names and reconcile the state before deciding on any further action.

## Preserve the stopped physical review

[Task-218](../tasks/Task-218.md) covers only the expired
[pre-dispatch refusal](../tasks/Task-027.md#first-live-device-review--2026-12-30).
The owner separately allowed comparison of the protected predecessor
and successor. Both had identical full public credential state, including
the counter and backup fields. A changed state requires a separate
lineage design. Never restore an older credential, edit the assertion
or infer success from an empty capture.

The operator must confirm both process exits, the prompt, protected
journal classification, private receipt comparison, original diagnostic
time and uninterrupted custody of the files. Check the four protected
inputs, two sockets, execution directory, both earlier archives and
store metadata against the retained digest. The canonical record starts
with `openknx-studio.stopped.v1` and LF followed by the ten lines in
`stopped_preservation.rs` order using the Task-213 metadata encoding.
Keep private inputs and evidence outside source control.

The offline command accepts only `--preserve-stopped-review` with
the six-file digest, original diagnostic change time in nanoseconds,
metadata digest, installed helper SHA-256 and CDHash in that order.
Run only after separate package qualification, installation and approval.
Use the original private operator directory. Exclude service launches
and competing writers throughout. The enrollment lock coordinates only
cooperating processes. Both endpoint probes require connection refusal
and send no application bytes.

The exact receipt must identify the predecessor, restored property
history, same enrollment and credential, and the specific physical
proposal. The only eligible step journal contains its header and a
handoff refusal at index zero. Require actual expiry before moving
the spent directory through the placement staging fence. Add the four
files and both sockets with exclusive moves and publish the directory
as `replacement-stopped`. Preserve all eight entries. Neither earlier
archive is opened for modification. A failure or missing receipt
requires inspection of every retained location. Never resume moves.

This exception retires one refused handoff. It cannot reset the
credential, reuse a proposal, reconstruct authority or start a service.
Even after confirmed preservation the operator must independently
confirm the archive, fresh operation ID, exact new review, original
recovery source, current device identity and a new passkey. Any other
outcome, including another interruption, remains blocked.

### Local package for the stopped review

[Task-219](../tasks/Task-219.md) selects the offline archive executable
and the read-only installation preflight. Check the retained candidate
and inventory before asking the owner to open the unsigned package.
Never bypass a macOS refusal. The only installed leaf is
`org.openknxstudio.replacement-stopped`. Check the installed owner,
mode, ACL, SHA-256 and CDHash separately. Installation gives no
authority to run the helper. Preservation requires its own confirmation,
the original files and current observation of the protected names.

## Preserve the interrupted allocation after recovery

[Task-221](../tasks/Task-221.md) handles only the independently
[reconciled allocation interruption](../tasks/Task-027.md#independent-recovery-check--2026-12-31).
The earlier helper continues to refuse this class. Before authorizing
a move, confirm the original host and client exits, separate ETS recovery
and six independent post-recovery reads, credential comparison, original
diagnostic change time and uninterrupted custody. Keep the recovery
manifests separately. The archive helper cannot measure the device.
Temperature reporting and byte-for-byte restoration remain unverified.

Use the original private operator directory. The helper requires the
fixed six-file digest, diagnostic digest, spent assertion and complete
journal digests, matching proposal and predecessor, unchanged credential
and actual expiry. The metadata digest uses the Task-218 encoding with
the header `openknx-studio.interrupted.v1` and LF. Insert
`replacement-stopped` immediately after `replacement-checked`.
All three prior archive identities must remain stable. Require 36 records
with the Before confirmation, exact property mismatch at index 15,
terminal prefix digest, session closure and quarantine. A later attempt
or a missing record is ineligible even if recovery succeeded.

The separate `--preserve-interrupted-review` command accepts the six-file
digest, original diagnostic change time in nanoseconds, metadata digest,
installed helper SHA-256 and CDHash in order. Use only a separately
qualified and installed `org.openknxstudio.replacement-interrupted`.
Obtain explicit operator confirmation and exclude competing service
administration. Keep the existing lock, both refusal probes without
application data, exclusive staging and the eight original entries.
The only publication name is `replacement-interrupted`. Inspect all
retained locations on failure or lost output. Never repeat a move.

The archived journal remains quarantined. Preservation cannot establish
success, issue authority, reuse the plan or qualify a replacement host.

### Local package for the interrupted allocation

[Task-223](../tasks/Task-223.md) builds only the interruption helper
and preflight with the offline graph. The preinstall checks the unused
`org.openknxstudio.replacement-interrupted` destination. Before requesting
installation verify the exact package digest and inventory, including
the expanded preinstall, executable owner, mode and code identities.
Only the owner opens the unsigned package. Stop on a macOS refusal.
Recheck the installed image and obtain a separate preservation approval.
No service, host upgrade or KNX action is included.

## Corrected foreground host

[Task-224](../tasks/Task-224.md) binds the current review216 host
to the control220 candidate from the Task-223 source tree. This
revision of the offline updater supersedes the source pins for the
previous exchange. Reproduce Task-217 only at its recorded revision.
The installed Task-217 updater and its rollback file stay untouched.
The new package targets only the two unused helper names ending in
`replacement-update220` and `replacement-next220`. The preflight
refuses occupied destinations. Preserve the original signed foreground
bytes. Do not start the host during installation or verification.

Before a separately approved activation or restoration, require
exclusive administration and the exact five protected files and five
directories. The original execution directory and all four retired
review directories must remain stable. The interrupted allocation
must already be preserved and independently reconciled. Any live
review, staging directory, active endpoint, competing lock, signature
mismatch or unexpected entry blocks exchange. Keep both images and
stop for inspection on an uncertain outcome. Do not retry or roll back
automatically. Placement and diagnostic preservation for the changed
plan also require compatible, independently qualified helpers.

### Placement for the corrected foreground host

[Task-225](../tasks/Task-225.md) keeps the two Task-200 helpers at
their original paths. Use the separate `--replacement-place220`
preflight for the unused `org.openknxstudio.replacement-place220`
and `org.openknxstudio.replacement-archive220` destinations. The new
placement and diagnostic commands enforce their own installed paths.
The package excludes the active host, updater and all earlier helpers.
Before use confirm the active control220 host and each installed
helper independently. The same owner approvals, exact six-file
selection, protected placement checks, two matching diagnostic
receipts and separate diagnostic preservation decision still apply.
An updated helper cannot recover or reauthorize a prior operation.

### Versioned host process inspection

[Task-226](../tasks/Task-226.md) supersedes the Task-224 updater for
exchange. The original updater requests inspection of the versioned next
host but its shared inspection policy rejects that name. Keep the
refused updater in place. Only the additive `replacement-update226`
helper belongs in the repair package. It checks the operator, replacement
and replacement-next220 executable paths before and after exchange.
The shared policy retains the legacy next host and accepts the exact
versioned path. Each observation still requires a conclusive no-match.
Use the existing signed host pair, retired store and separate owner
approval for each action. Never infer permission from a prior refusal.

### Preserve the refused Device Control review

[Task-229](../tasks/Task-229.md) handles only the expired second
handoff refusal at index zero. Use a separate fixed command
`task229-preserve-refused-control` and flag
`--preserve-refused-control-review`. Match the measured four-file
digest, closed diagnostic, spent assertion and full two-record journal.
Require the same credential state and exact stop classification as
[the first refusal](#preserve-the-stopped-physical-review).

Hash the metadata lines under `openknx-studio.refused-control.v1`
followed by LF. Keep the interrupted review ordering and insert
`replacement-interrupted` immediately after `replacement-stopped`.
All four previous archive identities must remain intact. Preserve
the eight entries exclusively at `replacement-refused-control`
with the existing lock, closed endpoint checks and durable publish.
A collision or partial result requires reconciliation. Never reissue
an earlier command against this selection. The offline proof cannot
install a helper, move this review or authorize another operation.

### Preserve the unused review before diagnostic archival

[Task-231](../tasks/Task-231.md) covers a successful local exchange
whose selection expired while the original socket still occupied
`replacement.sock`. The original diagnostic command requires a live
selection. Never adjust its cutoff or replay it after expiry.

Before requesting administrator approval, reconcile the publication,
both successful exits and the two matching receipts against the original
file set, inspection and socket change time. Check that the original
archive command never started. Retain the operator directory unchanged.
The private observation is SHA-256 over the following LF-terminated
UTF-8 lines followed by the metadata lines in the Task-213 format.

```text
openknx-studio.unused-pair.v1
files_sha256=<file set digest>
inspection_sha256=<original archived=false receipt digest>
before_sha256=<closed-pair.v1 record digest>
```

Use the same eight names in order as Task-213, substituting
`replacement.sock` for the renamed diagnostic socket. Append
`replacement-checked`, `replacement-stopped`, `replacement-interrupted`
and `replacement-refused-control` in that order. Require the original
socket change time to match exactly. Both receipts must predate expiry.
Metadata alone cannot establish the execution directory is empty.

The separate installed helper accepts `--preserve-unused-review` followed
by the file set digest, original socket change time in nanoseconds, recorded
digest, installed image digest and CDHash. Require separate approval for
this transition. Under the Task-214 lock and store checks, require all
five previous archives unchanged, an empty execution directory, the four
exact protected files and only the original socket. Both the archived
diagnostic name and `replacement-unused` must be absent. Apply the same
refusal probes and durable no-replace moves as Task-214, with the original
socket included in the final `replacement-unused` directory. Keep all
records after any interruption and stop for reconciliation. This operation
grants no permission for a new placement or any device access.

### Preserve the uncertain restart review

[Task-234](../tasks/Task-234.md) applies only to the expired, recovered
review that stopped on the grouped restart. Require the exact publication,
metadata, archived diagnostic, spent assertion and complete incident file
digests. The 106 records include the control confirmation in the intent
at 17, the failed group at 50 through 52 and the quarantined terminal.
The later manual sample and recovery stay separate from the writer record.

Only the separately installed and approved helper may use the existing
store lock to preserve this review as `replacement-restart-uncertain`.
Keep all six prior archives and reject an occupied destination, a changed
credential or a live endpoint. Do not retry after a move error. Preserve
the evidence for reconciliation. Archival neither releases a journal for
After nor authorizes a new review or automatic device operation.

### Restart diagnostic host selection

[Task-235](../tasks/Task-235.md) qualifies only the incident helper.
[Task-236](../tasks/Task-236.md) separately binds the reviewed Control
and diagnostic host bytes to the reversible exchange. The updater
requires all seven prior archives, the original enrollment files and
the historical execution directory. Keep the service stopped and the
operator session exclusive. A separate human decision is required for
activation or restoration. On uncertainty preserve both files and
reconcile before further action. The placement plan is unchanged.

### Preserve the refused restart host review

[Task-237](../tasks/Task-237.md) covers only the third pre-dispatch
refusal. The installed restart diagnostic host reached the device input
prompt. The journal contains a header and a stop at zero. It contains
no step intent. Require the independently checked five digests and the
same stopped-review controls as Task-229. Include the seven prior archive
identities in order, ending with the preserved uncertain restart.
Move only to the unused `replacement-refused-restart` directory after
expiry and explicit operator approval. Leave earlier profiles unchanged.
This grants no authority to publish another plan or start a device session.

[Task-238](../tasks/Task-238.md) selects only the Task-237 helper and
the single-destination preflight. The local installer adds
`org.openknxstudio.replacement-refused-restart` to the privileged
helper directory. It cannot replace an existing entry. The operator
must approve installation separately from archival. Verify the installed
bytes, signature and original directory stamps before moving anything.

### Preserve the restart target acknowledgement timeout

[Task-239](../tasks/Task-239.md) covers the expired grouped restart
with the exact target acknowledgement timeout. Keep the older generic
restart failure and the pre-dispatch refusals separate. Bind the five
independently checked digests and all eight prior archive identities.
The initial directory contains 21 expected names. Bound enumeration by
the exact profile plus dot entries and EOF and reject any extra entry.
Require the same exclusive lock, closed endpoints, unchanged public
credential and durable no-replace moves as Task-234. The only destination
is `replacement-restart-timeout`. The result preserves uncertainty.
Installation and the actual move each require separate owner approval.

[Task-240](../tasks/Task-240.md) qualifies one local package for
`org.openknxstudio.replacement-restart-timeout` under the existing
privileged helper directory. Reject any occupied destination. Require
the verified installed signature and exact image before archival.
