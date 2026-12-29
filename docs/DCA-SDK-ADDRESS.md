# SDK address capability in the MDT DALI fixture

[Task-202](../tasks/Task-202.md) follows the original
[group menu availability query](DCA-GROUP-AVAILABILITY.md). An
unassigned nullable address alone cannot predict whether the DCA
will ask for a connection. Keep the existing fixture unchanged until
the actual SDK getter and query have been observed in isolation.

## What the fixed metadata shows

The selected method references below are direct relationships.
They do not prove call order, values forwarded to other methods,
the branch taken or the effects of an SDK implementation.

| Image and method | Observed references |
|---|---|
| SDK `Project.Device.get_HasIndividualAddress` (`0600110D`) | The Boolean getter references `get_TypedBirdyObject` (`06001159`) and the ObjectModel device getter (member reference `0A000B54`). |
| ObjectModel `Project.Device.get_HasIndividualAddress` (`06001B28`) | References `DeviceExtensions.GetHardware` (`06008869`) and `Caching.HardwareInfo.get_HasIndividualAddress` (`060090B1`). Five conditional branches were counted. |
| ObjectModel `Caching.HardwareInfo.get_HasIndividualAddress` (`060090B1`) | One load of a Boolean field (`0400422D`) declared on the hardware information type. No field store, method call or conditional branch was observed. |
| ObjectModel `Factory.CreateDevice` (`0600014F`) | Parameter 3 of 12 is a nullable byte named `address`. The selected factory references the 14-parameter device constructor (`06001A68`), whose parameter 4 is a nullable byte with the same name. The constructor body was outside this inquiry. |

The [host fixture](../experiments/dca-constructor/ProjectConstructorProbe.cs)
supplies `null` for the factory address. Separately, the
[reference KNXPROD](REFERENCE-INPUTS.md) declares
`HasIndividualAddress="true"` on hardware `M-0083_H-193-1-O00EF`.
The same hardware owns the SCN-DA641.04 product and the selected
`HP-0155-40-4D9F-O00EF` association. This attribute describes the
reference hardware. It assigns no bus address. The XML observation
does not establish the value cached by the original SDK.

For [Task-013](../tasks/Task-013.md), observe the real getter in
the exact offline context, with the original UI and deny-only host
under verified isolation. A false value, busy view or already positive
availability cache can suppress a query. A true value cannot prove
that a query occurred. Require a separately observed callback, an
explicit offline failure and independent traffic evidence. Do not
supply a household address, invoke a menu command or infer isolation
from a disabled control.

## Private inputs and reproduction

The [private compatibility decision](ADR-005-owner-authorized-private-dependencies.md)
covers this investigation. Keep the reports, original files and
private member names outside source control. The worker checks both
input lengths and hashes before opening either PE. Both images must
report version `6.4.8718.0`, neutral culture and public key token
`61439873ec5e1159`.

| Input | Bytes | SHA-256 |
|---|---:|---|
| `Knx.Ets.Sdk.dll` | 6,979,024 | `7d28a8d549dd25b08fe798b8e0ee072eb5d5916713808f7ceffa1c35eaf7d989` |
| `Knx.Ets.ObjectModel.dll` | 14,204,880 | `73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a` |
| `SCN-DA64x-04_MDT_KP_V40a.knxprod` | 254,893 | `0cf819f5a9148bdfd5cd9c63d96e6c4eef273ec3593aec218cb7ebe04320b3cc` |
| Embedded `M-0083/Hardware.xml` | 7,256 | `d76bfe5afd8856721ab07fa182a0f4ab9f7522782a8eec64df7919bb98781d65` |

Use a new local mode 0700 stage outside Git with only the two pinned
single-link, owner-held 0600 DLLs. Use absolute paths without links
on macOS and the registered PowerShell 7.6.7. Only the
[guarded launcher](../experiments/dca-metadata/run_probe.py) may read
the original pair through the fixed worker.

```sh
python3 -IB experiments/dca-metadata/run_probe.py --experiment sdk-address \
  --stage "$PRIVATE_STAGE" --pwsh "$PWSH" --output "$PRIVATE_STAGE/observation.json"
```

The launcher requires both negative probes before metadata inspection.
It caps the SDK response at 32,768 bytes and 512 opening container
delimiters. It verifies the schema, the complete canonical report digest
and the input identities before creating the output. The
[reader](../experiments/dca-integration/SdkAddressMetadata.cs)
bounds selected signatures, nesting, metadata rows and relationships.
Each selected body has limits of 32 KiB, 4,096 instructions, 32 distinct
call references and 32 distinct field references. It never loads or
invokes a target assembly. Microsoft's
[PEReader guidance](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.portableexecutable.pereader?view=net-10.0),
[signature decoder](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.ecma335.signaturedecoder-2?view=net-10.0)
and [method body API](https://learn.microsoft.com/en-us/dotnet/api/system.reflection.metadata.methodbodyblock.getilbytes?view=net-10.0)
describe the inspection interfaces. Compatibility evidence is confined
to the pinned pair.

The product observation is a separate, bounded offline check. Match the
archive digest first, require a single case-insensitive match with exact
spelling for the hardware entry above and read at most 7,257 bytes.
Check the entry size and hash. Reject encrypted input, markup declarations
and NUL bytes. Parse the XML without external resolution. Require a unique
hardware element with the selected ID and unique matching product and
hardware-to-program descendants before reading its address attribute.
No vendor assembly or original UI is needed to inspect this attribute.
