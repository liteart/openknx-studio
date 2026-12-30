# Guest observations for the reference DCA

Task-010 needs to connect the original package, Windows environment and UI
interaction to one run. This procedure collects a limited part of that evidence.
It has no launch capability and grants no permission. Task-013 still requires
external isolation evidence, an independently observed traffic window and
a benign original UI action that reaches the mediated denial.

## Scope and prerequisites

Use the approved Windows development guest, a non-elevated interactive
session and separate local directories on a fixed disk. Keep private inputs,
logs and output out of source control. Review the exact host, launcher,
collector, manufacturer input and reference pins before use. Use an audited
local directory without concurrent writers or redirected paths. Path checks
and held read handles do not protect against a privileged actor changing the
guest, its time or its filesystem.

Before vendor code can run, independently establish the guest identity and the
absence of an installed or running ETS. Include the origin and use of the
allowlisted standalone dependencies. From outside the guest, verify hardware
passthrough, device redirections, management paths and network isolation.
Retain console access independent of guest networking. Inspect the temporary
firewall rules, their expiry and the traffic observer before the run.
[Task-013](../../tasks/Task-013.md) records the limits of the previous
controls. A disconnected remote session or a timed-out connection is
inconclusive. Keep the original bus probe disabled.

The read-only collector counts indicators in both registry views for HKLM
and HKCU, seven standard install and data roots (immediate children only),
local process names and service and driver registry entries. It counts
non-loopback network interfaces and how many report Up. It checks the
[reference package](../../docs/REFERENCE-DCA.md) and staged DLL by exact
file name, length and SHA-256. The output includes the Windows build,
.NET Framework release and a per-run digest over length-framed fields
including the machine GUID, boot instant, user SID and session. Keep the
digest private. The run ID provides uniqueness, without authenticating a
guest or signing the observation.

An OBSERVED inventory records completion of those checks only. Filters can
miss renamed or portable software and incidental matches can occur.
Process modules, recursive filesystem inventory, live traffic, services on
other hosts and physical bus reachability need separate evidence. The
collector imposes count caps and elapsed-time checkpoints. A synchronous
OS call can exceed the checkpoint interval. Any error, missing inventory,
positive indicator, live non-loopback interface, unexpected origin or
unverified external control requires investigation before proceeding.

### Historical cleanup artifact

The development guest has one earlier project cleanup script under
`CommonApplicationData/OpenKNX-Temporary-Isolation-20261103/rollback.ps1`.
Its reviewed content targets the old isolation rules and scheduled task.
The observer never runs, changes or relocates that file. Schema
`openknx.guest-observation.v2` keeps the raw hit in both counts and adds
`inventory.install_roots.owned_cleanup`. The field is null unless the
observer inspects the exact counted entry in that root.

The only recognized record has one regular child, 282 bytes, SHA-256
`5afb2a11ede0bbded19fa1687888af193eec5d853c2260e1ac38a04f2b1fe37a`,
one unnamed file data stream and zero visible tasks of the same name
as the folder. Inspection rejects reparse components. It repeats the
entry and stream checks and checks metadata and the held file again.
The local task query must yield 1 to 4096 rows. Both observations must
agree on the complete record, including the number of visible tasks.
No other indicators can qualify. V1 observations continue to require
zero indicators. A pair cannot mix schemas or add evidence retroactively.
The offline result reports the count in `historical_cleanup_matches`.

[Windows PowerShell 5.1](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.management/get-item?view=powershell-7.2#-stream)
can enumerate streams on files. Directory stream inspection requires
PowerShell 7.2 or later and is outside this measurement. The task query
covers tasks visible to the non-elevated account. An independent administrator
check of the historical task and rules complements that observation.
These measurements cannot establish system-wide inactivity or exclusion
of concurrent changes.

## Collect a pair

Choose a fresh lowercase, nonzero 32-digit hex ID per run. Use separate
pairs for the edit and the CvNext denial. In a trusted Windows PowerShell
session inside the new evidence directory, set `$collector`, `$package`
and `$assembly` to the reviewed local files by absolute path. The package
is `SCN-DA64x-04_MDT_DCA_v4_0_0_0.etsapp` and the staged assembly is
`MDT-DaliDcaPlus.dll`. Preserve the original filenames.

```powershell
$runId = [Guid]::NewGuid().ToString('N')
$phase = 'before'
```

Run the following collection block once per phase. It launches only the
owned observer. A complete observation can still contain indicators.
Review the JSON and independent evidence separately.

```powershell
$lines = @(& "$PSHOME\powershell.exe" -NoLogo -NoProfile -NonInteractive -File $collector `
    -RunId $runId -Phase $phase -Package $package -Assembly $assembly)
$status = $LASTEXITCODE
if ($lines.Count -ne 1) { throw 'Observation output incomplete' }
$bytes = [Text.UTF8Encoding]::new($false, $true).GetBytes($lines[0] + "`n")
$path = [IO.Path]::Combine((Get-Location).ProviderPath, $phase + '.json')
$file = [IO.File]::Open($path, 'CreateNew', 'Write', 'None')
try { $file.Write($bytes, 0, $bytes.Length); $file.Flush($true) }
finally { $file.Dispose() }
if ($status -ne 0) { throw 'Observation refused' }
```

For a separately authorized run, preserve the host's `original.log` and the
launcher's complete console stream `launcher.log` in UTF-8. Keep source
audits, build receipts, process status, conversion manifest and external
observations separately. Do not truncate or filter the streams. After
confirmed child exit and cleanup, set `$phase = 'after'` and repeat the
block with the original ID, working directory and inputs. The observer
hashes the raw bytes of `before.json`, `original.log` and `launcher.log`.
Each pair must fit in a single 15-minute observation window.

## Compare the private directory offline

From the directory containing those four files on the Mac, use a trusted
absolute path to the checked-out script. Set `case_name` to `edit` or
`cvnext` according to the independently recorded run.

```sh
python3 -IB "$audit" "$case_name" "$run_id"
```

Exit 2 is inconclusive. Exit 0 records local correspondence, the selected
45-event digest and the four file hashes. The tool always leaves external isolation unestablished and
runtime authorization false. Check provenance and actual source revisions
independently. The tool cannot detect a fabricated set of matching files.

- The 45 contiguous pin events use the [selected Windows profile](../../tasks/Task-195.md).
  The aggregate hashes the UTF-8 body of each pin event after its
  timestamp and first space, in order with one LF each. This comparison
  includes literal path spelling. Preserve any differences for review.
  Both observations must select the same Windows build and Framework
  Release value. Other combinations are inconclusive.

  | Windows build | Framework Release | Required SHA-256 of the 45 events |
  |---|---|---|
  | 26200 | 533509 | `2168947963beb57d7cf739e3e67324c094b5ee596f7d21cf4ca4873a66f4be08` |
  | 26300 | 534296 | `e5329a5c0aec1c4f9686a2d7d7772999bfb59270201f03ce31efcf225104fbbb` |

  The first digest matches the historical `dca012e12701` and
  `dca012a13301` inputs. The second was derived before running the
  updated host. Keep the first 43 events unchanged, including the
  staged netstandard file. In events 44 and 45 replace only the byte
  counts and hashes of the two GAC files in order, System.ValueTuple
  then netstandard. Both December 30 Windows observations matched
  this independently predicted digest.
- The edit profile expects a 660-second launcher deadline and the 600-second
  UI option. It checks the original view, the exact fixture text in the
  requested change and SDK readback, Enter and Tab, close, successful final
  revalidation, the job limit and cleanup. This establishes neither physical
  application compatibility nor a persisted change.
- The [CvNext profile](TASK010-RUNTIME-DEPENDENCY-NEGATIVE.md) expects a
  45-second deadline, the exact pre-load denial, the conversion failure,
  the named file exception and the sticky SDK wrapper fault with child exit
  2. It rejects a resolved converter, UI execution and a generic startup
  failure. This is the original prediction for the four-file profile.
  The actual 03c run reached an additional cleanup failure. Its records
  require the [complete comparison](#observed-converter-denial-in-03c).

## Compare the two guest control records

For the specific Windows 26300 guest run with the reviewed v2 observer
and policy helper, use the additional offline check below. Keep the
four files above and all seven additional files in one private local
directory. Copy the originals byte for byte after restoration, retaining
the source copies and their provenance. An empty `launcher.stderr` is
required. Omitting the file cannot establish that it was empty.

| File | What must agree |
|---|---|
| `selection.json` | Case, ID, build, collector, report, reference and helper pins, non-elevated console session and disconnected adapter |
| `active.json` | The same adapter, profiles, rule group and both directions |
| `process.json` | Distinct worker, launcher and child IDs, options, byte counts, elapsed time, link checks and expected exit |
| `launcher.stderr` | Zero bytes |
| `end.json` | Enforcement and adapter state after both captures |
| `events.jsonl` | The separately recorded baseline, enforcement, periodic checks, worker completion, final enforcement and cleanup |
| `status.json` | Completed evidence collection, quiet processes and a confirmed restoration without a failure signal |

```sh
python3 -IB "$audit" "$case_name" "$run_id" --window
```

The check binds all eleven file digests to one local report. It repeats
the four-file comparison, requires the measured cleanup artifact and
checks that both observations enclose the same host logs and fall inside
the recorded policy window. Both guest clocks must fit within 900 seconds.
The comparator flags discrepancies over one second between separately
sampled elapsed and UTC times. The helper schedules a first check after
30 seconds, rounds to whole seconds for subsequent checks and polls for
completion at one-second intervals. Duplicate samples, gaps covering
two polling intervals and missing final coverage require investigation.
The worker's own process and link checks are separate.

Collect the observer and helper source hashes, build report, reference
manifest and the elevated event file independently. The initial
digests are in `WINDOW_PINS`. For the separately prepared denial attempt
the SHA-256 of the supplied ASCII run ID must match
`CVNEXT_RETRY_RUN_SHA256`. Only that ID selects `CVNEXT_RETRY_HELPER`
for the policy helper. The separately reviewed 03c run requires
`CVNEXT_ADMISSION_RUN_SHA256` and `CVNEXT_ADMISSION_HELPER`. These profiles
are exclusive. The caller supplies an independent ASCII run ID.
Its SHA-256 determines the profile. All other IDs retain the original
helper pin.
Both derived profiles require `cvnext` and reject `--wfp` because that
collector belongs to the initial stage. All other pins and checks stand.

The 03c run-ID digest is
`e12fc759591b6b83da738657afe4af4c5162d4f06c4d9d3596cd59939ea3be29`.
Its helper SHA-256 is
`17e22a62c229b0a3cfccea7e710d7e694777d7f8f883fbaa2cf5c3c882f32efb`.
The separately reviewed `Start.ps1` SHA-256 is
`258331dd98f27755be7bf636e9672af8fdc7735c95364d55b9c412c3c7e49844`.
This version bounds worker admission at 180 seconds and requires a one-use
Windows event before the helper creates its receipt directory or changes
policy. The `BASELINE` through `CLEANUP` ledger format and post-admission
safety limits are unchanged. The comparator does not observe that event
or authenticate the sources. Collect their exact bytes independently.
The [December observation](../../tasks/Task-010.md#closed-windows-observations--2026-12-30)
records the original execution, the external observations and their limits.

Never combine files across attempts or infer the run ID from the guest's
own selection. A different build or provisioning set
requires its own comparison. Do not edit receipts to match a profile.
Exit 2 is inconclusive. Never fall back to the four-file result to
qualify a missing control record.

Even exit 0 only reports `guest_controls=LOCAL_RECORDS_ONLY`.
The comparison cannot authenticate the log producers or observe network
traffic. Match the hypervisor identity, device assignments, management
paths, link state and independently timed traffic observations to this
same run. Review the separate firewall logs and verify the actual cleanup.
An empty traffic file, a guest claim, or an unchanged pair of snapshots
cannot independently establish network isolation or rule restoration.
The comparator always leaves authorization false.

### Observed converter denial in 03c

The Windows test used frozen host source
`81fdd4da412eacfccf5d773d88a5381d88be6dba`. During product conversion
the explicit loader refused the pinned CvNext assembly before loading it.
The original record names the dependency, the conversion failure and
the first `FileNotFoundException`. The stack and absence of an earlier
converter resolution event distinguish the caller on this build.
The wrapper failed before the original UI could open.

During disposal of the partial project an unbound store request for
`IProductStore.get_FilePath` was refused. The content audits detected
the shared failure. The master had never been bound. Trace disposal
returned, but its post-disposal lifetime check failed. The final
cache audit reported a fault. Later checks in
`finally` changed the final error reported by the launcher. Retain
all five exceptions in order, including repeated content failures.
The launcher captured the 85-byte terminal content denial, child exit 2,
an empty job and removal of its temporary tree. The host's cleanup
audits failed even though the launcher finished its own cleanup.

Only `cvnext` with `--window`, the independent 03c run-ID digest and
all eleven `OBSERVED_CONVERSION_PINS` can report this observation.
The comparator checks the sequence, other fault indicators, callback
counts, launcher and guest controls as well as those hashes. It emits
`negative_observation=CVNEXT_DENIED_WITH_SECONDARY_AUDIT_FAILURES`,
both secondary error codes, `trace_dispose_returned=true`,
`trace_lifetime_passed=false`, `cache_faulted=true` and false values for `conversion_completed`,
`startup_healthy` and `runtime_authorized`. Comparator exit 0 here
means the records match a known failed startup. The four-file check
rejects this observation. There is no 03c WFP collection.

## Optional application event check for Task-013

This diagnostic compares **requested** time windows. It cannot show
whether Windows retained every event. It adds no network path, starts
no capture and makes no audit or firewall change. Keep the existing
containment, permission, recovery and independent observation steps.

Use only the reviewed guest build and scripts with their recorded
hashes. The local private staging directory has sibling directories
`build01`, `isolation01` and `wfp01`. The collector goes in `wfp01`.
Run from that directory using 64-bit Windows PowerShell 5.1. Protect
the staging tree from concurrent changes and check its permissions.
The same two executable names must be inactive. To check the measured
one-second idle response without creating a receipt, use

```powershell
powershell.exe -NoLogo -NoProfile -NonInteractive -File .\Get-GuestWfpObservation.ps1 -Idle
```

For a separately approved run, first verify the recorded case, quiet
processes, helper exit, complete restoration and private case directory.
Keep the hypervisor link down while collecting the results. If any
check is uncertain, follow the recovery procedure. Only after closure,
set `$caseName` to the independently verified `edit` or `cvnext` case
in `isolation01`. A guard timeout with no `process.json` is ineligible.
The separate `isolation02` retry has no collector profile.

Run in a console that remains open with the approved permissions.
Use the absolute path and exact filename of the reviewed collector.
Preserve the single output line and immediate exit code together.
A temporary child window that disappears can lose both.

```powershell
if ($caseName -isnot [string] -or $caseName -cnotin @('edit','cvnext')) { throw 'Invalid case' }
$scriptPath = (Get-Item -LiteralPath .\Get-GuestWfpObservation.ps1 -ErrorAction Stop).FullName
$lines = @(& "$PSHOME\powershell.exe" -NoLogo -NoProfile -NonInteractive -File $scriptPath -Case $caseName)
$collectorExit = $LASTEXITCODE
$lines
$collectorExit
```

`GUEST_WFP REFUSED` and `GUEST_WFP INCONCLUSIVE` both return 2.
Only the latter expects a new receipt. `GUEST_WFP REVIEW_REQUIRED`
expects a new receipt and exit 3. Preserve any partial output. Missing
or inconsistent results leave the collection unresolved. Do not repeat
a case, overwrite a result or infer whether either query ran from the
absence of a file.

The fixed [Windows Filtering Platform queries](https://learn.microsoft.com/en-us/windows-server/administration/windows-commands/netsh-wfp)
request the last 900 seconds for the launcher and then the project
probe. The collector saves one private `wfp.json` in the case directory.
It records the script, system tool, build report and image identities,
the hashes of the three case files, the UTC bounds for each call and
up to 65,536 unparsed bytes per response. Base64 does not hide
addresses or identifiers. Keep the originals private. Review nonempty
responses as untrusted input. A tool error, truncated output, missing
receipt or existing file prevents a successful collection.

Copy the receipt with the other eleven originals to the private
comparison directory. From there run

```sh
python3 -IB "$audit" "$case_name" "$run_id" --window --wfp
```

The audit rechecks all eleven records. Both queries must start after
the recorded restoration, run serially for at most ten seconds each and
request an interval reaching the start of the launcher even at the end
of the second call. Check the clock separately. The audit uses the
exact empty response measured on the guest. It never parses the XML
or prints the response. The additional profile has **no passing exit**.

| Exit | Interpretation |
|---|---|
| 2 with a report | Both fingerprints match the idle response. Traffic and mediation remain inconclusive. |
| 2 without a report | Evidence is missing, late or inconsistent. Preserve it for investigation. |
| 3 | At least one other response requires review as a potential direct access blocker. The report identifies the affected image names. |

The underlying event buffer can lose records. The observed keyword
settings exclude broadcast and multicast. Path selection can span
other runs and cannot identify a particular PID, DLL or cause. An
error returned as ordinary output can also change the fingerprint.
Correlate each potential match with the actual process interval,
firewall logs and independent observation. A confirmed bypass blocks
mediation. No result grants permission, clears an unresolved attempt
or establishes that the original DCA sent no traffic.

## Reproduce the owned checks from the repository root

```sh
pwsh -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-GuestObservation.ps1
pwsh -NoLogo -NoProfile -NonInteractive -File experiments/dca-constructor/Test-GuestWfpObservation.ps1
python3 -IB -m unittest discover -s experiments/dca-constructor -p 'test_*.py' -v
```

With authorized private evidence, set
`TASK010_UI_EVIDENCE="$PWD/private/evidence/task010-sdk-wrapper/iteration01"`
in the environment of the Python command to include both historical runs.
The historical edit is recognized, and the restore-only log is rejected as
an edit. Both historical launchers lack the later [process containment
evidence](TASK013-PROCESS-CONTAINMENT.md). With separate approval to
read the closed 03c records, set `TASK010_CONVERSION_EVIDENCE` to the
absolute directory containing all eleven originals. The integration
test checks its stored ID against the pre-recorded digest. Supply the
independently retained run ID for the CLI comparison. The tests execute
no vendor code or Windows inventory.
