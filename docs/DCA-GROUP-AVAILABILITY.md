# Original MDT group menu and connection availability

[Task-201](../tasks/Task-201.md) identifies a possible way for
[Task-013](../tasks/Task-013.md) to observe a connection request before
a user executes any command. All relationships below come from one
static inspection. Menu display, command routing, SDK callbacks and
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
