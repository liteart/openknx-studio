# SPDX-License-Identifier: Apache-2.0
#requires -Version 7.6
# Original inputs require the fixed guarded sdk-address experiment.
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string[]] $InputPath,
 [Parameter(Mandatory)][string[]] $InputSha256
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
try {
 if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAADDRESS_RUNTIME' }
 if (-not ('Task202.SdkAddressMetadata' -as [type])) {
  Add-Type -ReferencedAssemblies @(
   'System.Reflection.Metadata', 'System.Collections.Immutable', 'System.Collections',
   'System.Text.Json', 'System.Security.Cryptography', 'System.Linq',
   'System.Reflection.Primitives', 'System.Reflection.Emit.ILGeneration'
  ) -TypeDefinition ([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'SdkAddressMetadata.cs')))
 }
 [Task202.SdkAddressMetadata]::Read($InputPath,$InputSha256)
} catch {
 $code='DCAADDRESS_IO_OR_METADATA'
 if ($_.Exception.ToString() -match 'DCAADDRESS_[A-Z_]+') { $code=$Matches[0] }
 throw [InvalidOperationException]::new($code+': Static address observation failed. No runtime conclusion.')
}
