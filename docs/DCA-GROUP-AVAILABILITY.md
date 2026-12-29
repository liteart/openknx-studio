# Original MDT group menu and connection availability

[Task-201](../tasks/Task-201.md) identifies a possible way for
[Task-013](../tasks/Task-013.md) to observe a connection request before
a user executes any command. The original relationships below come
from static inspection. Original menu display, routing, SDK callbacks and
denial on Windows remain untested by this experiment.

## Pinned input and method

The [MDT DALI reference](REFERENCE-DCA.md) contains
`MDT-DaliDcaPlus.dll`, 452,608 bytes, SHA-256
`4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d`.
The assembly reports version 4.0.0.0, neutral culture and public key
token `1a3211b0275a5581`. All metadata tokens below are hexadecimal and
local to this exact image. The [private use decision](ADR-005-owner-authorized-private-dependencies.md)
applies. The report field `rights=UNRESOLVED` makes no legal determination.

Use the [guarded wrapper](../experiments/dca-metadata/run_probe.py)
on macOS with PowerShell 7.6.7. Use an owner-only local stage (0700)
outside Git containing just the private DLL (0600). Supply absolute
paths without symbolic links and a fresh output name. Never invoke the
worker directly on original inputs.

```sh
python3 -IB experiments/dca-metadata/run_probe.py --experiment group-availability \
  --stage "$PRIVATE_STAGE" --pwsh "$PWSH" --output "$PRIVATE_STAGE/observation.json"
```

The wrapper requires affirmative denials from a file write probe and a
loopback TCP probe under the child policy. It accepts only a fixed worker,
bounds each child to 30 seconds and 2 MiB of output, and limits this
metadata response to 16,384 bytes and 24 opening container delimiters
before JSON parsing. It compares the complete typed observation with the
expected result and creates the private output exclusively.

The [reader](../experiments/dca-integration/GroupAvailabilityMetadata.cs)
verifies the size and digest of the bytes it parses before opening the PE.
It uses metadata and method bodies, then reads the embedded resource
directory and a limited set of BAML records as data. It neither loads the
target assembly nor deserializes resources into objects. The limits include
32,768 rows per metadata table, 32 KiB of IL and 4,096 instructions per
inspected method, 64 KiB of BAML, 4,096 records and 64 element levels.
Unknown formats or ambiguous selected relationships fail the experiment.

## Observations

1. The single `ui/commissioningview.baml` entry is 14,582 bytes with
   SHA-256 `58e766744a6f072d579939cf90c7d18818351e28c737a28715db369079af850e`.
   The name `treeViewGroups` appears on the element with connection ID 8.
   Its subtree references the deferred resource key `groupContextMenu`
   once through `ContextMenu`. The component connector (`06000376`)
   dispatches ID 8 to the `TreeView` field `04000167` of
   `Dali.DcaApp.CommissioningView`.
2. The loaded handler (`0600033A`) calls `Command.RegisterBindings`
   (`060002EB`). The registration method references `_Execute` and
   `_CanExecute`, calls `GetDelegate` (`060002EA`) twice and contains
   command binding construction and addition. The delegate helper uses
   method lookup and delegate creation. These are static call sites.
3. The table counts references inside the selected menu. Counts say
   nothing about how often WPF will query a command.

| Command field | Field token | References | Matching availability handler |
|---|---|---:|---|
| `CmdSwitchGroup` | `0400015B` | 3 | `0600035F` |
| `CmdBroadcast` | `04000159` | 4 | `06000361` |
| `CmdConverterInhibit` | `0400015E` | 1 | `06000367` |

Each inspected `_CanExecute` handler reads the data context, checks for
`ChannelManager` and skips its availability check if busy. Its other calls
set `CanExecute` and `Handled`. The manager's `IsConnectionAvailable`
property (`17000039`, getter `06000131`) can skip the call to
`Knx.Ets.Sdk.Root.IsConnectionAvailable` in either of two cases. The
availability cache is already true, or the SDK device reports
`HasIndividualAddress` as false. This analysis covers selected calls and
branches only. The effects of callees, other handlers and event timing
remain open.

## Direct effects of the selected query

[Task-205](../tasks/Task-205.md) extends the same experiment for
`CmdSwitchGroup_CanExecute` only. Use another fresh stage with the
same restrictions and input as above.

```sh
python3 -IB experiments/dca-metadata/run_probe.py --experiment group-query \
  --stage "$PRIVATE_STAGE" --pwsh "$PWSH" --output "$PRIVATE_STAGE/observation.json"
```

This profile allows up to 96 opening containers within the same 16,384
byte limit. The wrapper checks the original map, operation and the
SHA-256 of the complete additional observation, serialized as sorted,
compact Python JSON with ASCII escaping and finite numbers only.
The accepted digest is
`45150ebebd5dd3a4622a8174af640e4a66f61c62ff850fc26bb410adb3210cd0`.
The original profile still accepts only its original report.

The view (`0200003E`) declares a public static read-only command field
(`0400015B`). Its type `Dali.DcaApp.Command` (`02000030`) also owns
`RegisterBindings`. Its direct base reference is
`System.Windows.Input.RoutedUICommand` in `PresentationCore` 4.0.0.0,
neutral culture, public key token `31bf3856ad364e35`. The selected type
declares neither `CanExecute` nor `Execute`, has no MethodImpl rows and
lists no direct `ICommand` implementation. No base call, inherited
behavior or actual WPF route was observed.

The table gives decimal byte offsets within each body. Tokens remain
hexadecimal. All three method bodies contain zero exception regions.

| Method | Direct calls in order | Direct field access |
|---|---|---|
| Handler `0600035F`, 46 bytes | 1 DataContext getter, 17 busy getter, 25 availability getter, 33 CanExecute setter, 40 Handled setter | None |
| Busy getter `06000139`, 7 bytes | None | 1 read `0400008D` |
| Availability getter `06000131`, 64 bytes | 15 HasIndividualAddress getter, 28 Project getter, 33 Root getter, 44 IsConnectionAvailable (`0A00016F`) | 1 read cache `0400008F`, 10 read device `04000087`, 23 read context `0400008B`, 39 read device again, 52 write cache, 58 read cache |

The getter can update the availability cache and the handler can alter
event arguments. Neither the selected SDK call nor its caller is
covered by a local exception region. No direct execution call appears
in these three inventories. A failed call might still be transformed
by a callee or an outer handler. The absence of a local catch cannot
prove a denial reaches the observer.

The [earlier SDK inventory](../tasks/Task-013.md) for
`Knx.Ets.Sdk.dll` (6,979,024 bytes, SHA-256
`7d28a8d549dd25b08fe798b8e0ee072eb5d5916713808f7ceffa1c35eaf7d989`)
agrees in two independently selected reports. SDK
`Root.IsConnectionAvailable` (`060002AF`) takes a project `Device`.
Its body contains two host contract getter references (`0600015A`),
a typed object getter (`06001159`) and the Boolean
`IHostContext.IsConnectionAvailable` (`06000182`) taking an object-model
`Project.IDevice`. That body also has zero exception regions.
These tokens are local to the SDK. The SDK host boundary receives a
different argument type from the public SDK wrapper.

For a future isolated observation, use only the existing bound command
and target. Identify the actual handler during the callback and test
the offline failure independently of the return value. A busy manager,
a true cache, an absent capability, an ambiguous binding, or missing
attribution leaves the observation inconclusive. Do not set the cache,
supply a new address, invoke a command or grant a connection to make
the callback happen.

## From the main dialog to the group tree

[Task-206](../tasks/Task-206.md) relates the original window to the
view that owns the group tree. Use a fresh restricted stage and the
same private input as above.

```sh
python3 -IB experiments/dca-metadata/run_probe.py --experiment view-selection \
  --stage "$PRIVATE_STAGE" --pwsh "$PWSH" --output "$PRIVATE_STAGE/observation.json"
```

The reader checks the same menu and original identities first. It
selects two declared types and three method bodies. Each inventory
admits at most 16 calls, 16 field references and eight exception
regions. The wrapper requires the exact typed observation with
SHA-256 `9565493261d8781815d62481e349ed626b1e67f7b5c9abaa438a76969c65cf30`.
Keep the 16,384-byte worker bound and 96 opening container limit.

### Two different buttons

Both historical [visible runs](../tasks/Task-010.md#visible-original-ui-checkpoint--2026-11-02)
recorded `Dali.DcaApp.MainDialog` before the first visible marker.
Neither log identifies the active child. The archived `GetDcaUi`
body (`0600001E`) references the main dialog constructor
(`0600042B`). A constructor reference does not establish which
instance or branch was used at runtime.

| Declaring control | Connector and field | Click handler | Direct evidence |
|---|---|---|---|
| Main dialog `02000046` | `06000452`, button `040001B8` | `06000447` | Calls the view getter and content setter |
| Commissioning view `0200003E` | `06000376`, button `04000166` | `06000353` | Takes a delegate target for `StartCommissioning` (`06000369`) |

The archived connectors each reference a routed event handler
constructor and the click subscription. The second connector also
stores the separate group tree at `04000167`. Keep the inner action
out of the availability experiment. A label alone cannot distinguish
the two controls. See Microsoft's
[IComponentConnector.Connect](https://learn.microsoft.com/en-us/dotnet/api/system.windows.markup.icomponentconnector.connect?view=windowsdesktop-10.0)
and [ButtonBase.Click](https://learn.microsoft.com/en-us/dotnet/api/system.windows.controls.primitives.buttonbase.click?view=windowsdesktop-10.0)
for the WPF contracts.

### Observed selection methods

Both selected types directly reference the WPF `UserControl` base.
All three methods are declared on the main dialog. Offsets below are
decimal. None of these bodies has a local exception region.

| Method | Direct evidence |
|---|---|
| Toolbar handler `06000447`, 13 bytes | Calls the getter at 2 and setter at 7. The archived body agrees on both tokens, signatures and offsets. |
| Getter `06000442`, 26 bytes | Reads `040001A6` at 1, references the commissioning view constructor `06000339` at 9, writes that field at 14 and reads it again at 20. The declared result and field type are `FrameworkElement`. |
| Setter `06000441`, 219 bytes | Accepts a `FrameworkElement`. Its 15 call sites and 16 field references include a write to `040001A5` at 34. The scroll viewer `040001BC` occurs at 21 and 75, with content setters at 27 and 86. |

The setter references the data context getter at 46, the active
device getter `06000421` at 56 and the data context setter at 61.
The active device result type is the same `ChannelManager` expected
by the availability handler. Other sites concern visibility, layout,
a scenes tree rebuild at 157 and four property change notifications.
The reader flags literal references in these three methods without
resolving their values. The separate command registration check reads
the two suffixes it verifies. This inventory leaves data flow across
branches and effects of callees open.

This connects the selected declarations and identifies where to
observe the actual control and data context. It leaves the initial
content, live bindings, constructor effects, notifications and
[loaded events](https://learn.microsoft.com/en-us/dotnet/api/system.windows.frameworkelement.loaded?view=windowsdesktop-10.0)
open. Observe the existing rendered tree in an isolated session
before considering navigation. This evidence gives no basis for
pressing either button. Calling a getter that may construct a view or
assigning a new data context would change the state being measured.
A missing view remains inconclusive.

### Existing visual candidates in the read-only inspector

[Task-013](../tasks/Task-013.md) observes the nodes already dequeued
by [read-only inspection](DCA-STATE-ROUNDTRIP.md#read-only-inspection-profile).
Only `--ui-state-inspect 600` and `--ui-state-editors 600` participate.
The observer never selects a view, calls a command or reads the data
context. It leaves edits, capture, reload, the dependency negative
and the two original denial guards unchanged.

The root must match the original main dialog's type name, token and
runtime module. Count observed commissioning views from that module
under that exact root. For an exact WPF `TreeView` named
`treeViewGroups`, its nearest matching view on the
[visual parent chain](https://learn.microsoft.com/en-us/dotnet/api/system.windows.media.visualtreehelper.getparent?view=windowsdesktop-10.0)
must be the same instance seen by the scan. Require the same
dispatcher and reach the original root within 64 parent steps.
An unrelated or nested view cannot supply the tree. One matching
[name](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/advanced/wpf-xaml-namescopes)
cannot establish the identity of a private field or prove that a
command is bound.

The optional `group-tree=views,trees,state` suffix on
`DCA_STATE_INSPECTION_END` caps both counts at 2. `UNQUALIFIED`
indicates a root mismatch. `UNOBSERVED` means no qualifying pair
was seen. Two matching views or trees produce `AMBIGUOUS`.
`HIDDEN_CANDIDATE` and `VISIBLE_CANDIDATE` describe only the
[IsVisible](https://learn.microsoft.com/en-us/dotnet/api/system.windows.uielement.isvisible?view=windowsdesktop-10.0)
values sampled for a single pair. The outer host is disabled.
`_PARTIAL` records an incomplete traversal or ancestor check.
Even a visible candidate leaves route identity, data context,
availability, callback and isolation unproven.

The optional suffix uses at most 64 ASCII bytes. The observer
reserves 40 bytes for the existing timestamp and framing before
appending. If only the suffix cannot fit, the original end record
still goes through the normal 65,536-byte limit. A missing suffix
gives no new evidence. Preserve any later logging failure.

## Consequences for an isolated test

The existing diagnostic invokes the SDK directly before original UI
construction. It cannot prove that the original UI made the request.
The current fixture passes no individual address to the factory.
[Task-202](DCA-SDK-ADDRESS.md) found a separate hardware capability
behind the SDK query. The nullable address alone cannot predict that
result. Observe the actual getter before interpreting a missing
callback. Keep synthetic identifiers distinct from the installation.

Only consider observing availability in an independently isolated,
instrumented session. Establish the data context, busy state and cached
state. Distinguish startup and incidental queries from menu-related
requests, record all attempts and preserve an explicit offline failure.
A disabled menu alone is inconclusive. Do not select a command, run a
status action, change authorization, or relax the launcher guard. Neither
the metadata experiment nor the presence of a menu proves that displaying
it is harmless or that all bus access goes through a host callback.

## Owned WPF route check

[Task-204](../tasks/Task-204.md) exercised a separate owned command
on an unshown `Grid` with a `TreeView` child. It used the existing
deny-only host proxy and the owned interface. Only
`RoutedCommand.CanExecute` was requested. The test checks the order
of the preview and bubbling events, the actual source, parameter,
command and dispatcher, and a single recorded denial while the parent
handler is active. The query must fail explicitly. A closed lifetime,
zero in-flight calls and zero executions are required at the end.

From the constructor experiment directory in a clean Windows PowerShell
process, use the [pinned compiler and reference set](POC-CLEAN-HOST-CONSTRUCTOR.md#windows-26300-reference-build)
and a new local output directory outside any checkout.

```powershell
.\Test-OwnedAvailabilityRoute.ps1 -SelfTest
.\Test-OwnedAvailabilityRoute.ps1 -Compiler $Compiler -ReferenceDirectory $References -OutputDirectory $NewOutput
```

The self-test verifies receipt matching only. The second command
compiles the project-owned fixture and verifies the Windows result and
argument refusal. It needs no product, vendor SDK, display, address,
authorization or KNX input. The 12 cases include a direct callback,
busy, cached and absent conditions, a different member, duplicate and
late calls, a different target and parameter, a modified observation
and an omitted query. No case opens the original menu. The original
handler and connection paths still require their own observation.

### Correlating the denied call

The [Task-013](../tasks/Task-013.md) follow-up uses a project-owned
wrapper in the same unshown WPF tree. It converts one owned wrapper
device to the existing model fixture and calls the denial proxy.
A successful test requires the exact method on the expected interface,
the very exception instance thrown by that proxy, and one settled
request. It checks the event route independently. The proxy denies
before inspecting metadata and reads no callback argument. The count
and lifetime checks still apply after closing the scope.

The three added Windows cases discard a same-message replacement
exception, a swallowed denial returned as a Boolean and a real
rejection for a different typed member. The previous twelve cases
remain in the suite. Use the same build and tests above. The separately
guarded SDK diagnostic now requires the pinned host member taking
`ObjectModel.Project.IDevice` and the same exception identity.
Its reflection call still returns before original UI construction.
That diagnostic cannot establish which UI handler made a request.
If a runtime boundary recreates exceptions, this check gives no
credit for a matching message. Both original entry points remain
closed.

## Identifying the active callers

A denial can reach the same proxy through a different handler or by
skipping the SDK wrapper. Check the callers at the first rejected
request, on the thread that created the observer. The owned route
requires the wrapper, the selected handler and the enclosing query in
that order. Other runtime frames can intervene. The distinct pre-UI
diagnostic expects the SDK root and its diagnostic caller only.
Require each selected method exactly once, comparing runtime method
identity, module, declaring type and metadata token. Discard the
trace after the check. Keep the denial even if stack inspection fails.

The matcher rejects more than 96 frames. The CLR collects the stack
before this limit can be applied. Missing, repeated, reordered or
foreign-thread observations receive no credit. Test-only frame input
is excluded from the probe build. The Windows fixture also exercises
real capture with 106 nested calls, a different handler, a bypassed
wrapper and an inherited routed command.

Keep event checks independent. On the pinned Windows profile the
owned handler and enclosing query were observable but the public
WPF method was absent from the selected stack frames.
[StackTrace remarks](https://learn.microsoft.com/en-us/dotnet/api/system.diagnostics.stacktrace?view=netframework-4.8.1#remarks)
describe how optimizations can affect visibility. The cause here
is undetermined. Use the actual
[CanExecute events](https://learn.microsoft.com/en-us/dotnet/api/system.windows.input.routedcommand.canexecute?view=windowsdesktop-10.0)
to check routing. Neither managed caller observation nor a routed
event establishes network isolation.

## Interpretation references

The distinction between availability and execution follows the
[WPF commanding overview](https://learn.microsoft.com/en-us/dotnet/desktop/wpf/advanced/commanding-overview).
The format references were Microsoft's
[BAML records](https://source.dot.net/PresentationFramework/System/Windows/Markup/BamlRecords.cs.html),
[BAML reader](https://source.dot.net/PresentationFramework/System/Windows/Markup/BamlRecordReader.cs.html)
and [resource reader](https://source.dot.net/System.Private.CoreLib/src/runtime/src/libraries/System.Private.CoreLib/src/System/Resources/ResourceReader.cs.html).
They inform the selected format checks. The exact reference bytes and
observed relationships delimit compatibility. The
[PEReader documentation](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.portableexecutable.pereader?view=net-10.0)
also cautions against untrusted inputs. Retain the pin, bounds and child
restrictions even for static analysis.
