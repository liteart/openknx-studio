# SPDX-License-Identifier: Apache-2.0
#requires -Version 7.6
# Original inputs must use the fixed guarded metadata experiment.
[CmdletBinding()]
param(
 [Parameter(Mandatory)][string] $InputPath,
 [Parameter(Mandatory)][string] $InputSha256,
 [switch] $Query,
 [switch] $ViewSelection,
 [switch] $DialogStartup
)
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
try {
 if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAGROUP_RUNTIME' }
 if (-not ('Task201.GroupAvailabilityMetadata' -as [type])) {
  Add-Type -ReferencedAssemblies @(
   'System.Reflection.Metadata', 'System.Collections.Immutable', 'System.Collections',
   'System.Text.Json', 'System.Security.Cryptography', 'System.Text.Encoding.Extensions',
   'System.Linq', 'System.Reflection.Primitives', 'System.Reflection.Emit.ILGeneration'
  ) -TypeDefinition ([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'GroupAvailabilityMetadata.cs')))
 }
 $profiles=0
 foreach ($flag in @($Query,$ViewSelection,$DialogStartup)) { if ($flag) { $profiles++ } }
 if ($profiles -gt 1) { throw 'DCAGROUP_PROFILE' }
 if ($DialogStartup) {
  [Task201.GroupAvailabilityMetadata]::ReadDialogStartup($InputPath,$InputSha256)
 } elseif ($ViewSelection) {
  [Task201.GroupAvailabilityMetadata]::ReadViewSelection($InputPath,$InputSha256)
 } elseif ($Query) {
  [Task201.GroupAvailabilityMetadata]::ReadQuery($InputPath,$InputSha256)
 } else {
  [Task201.GroupAvailabilityMetadata]::Read($InputPath,$InputSha256)
 }
} catch {
 $code='DCAGROUP_IO_OR_METADATA'
 if ($_.Exception.ToString() -match 'DCAGROUP_[A-Z_]+') { $code=$Matches[0] }
 throw [InvalidOperationException]::new($code+': Static group availability observation failed. No runtime conclusion.')
}
