# SPDX-License-Identifier: Apache-2.0
#requires -Version 7.6
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAGROUP_RUNTIME' }
if (-not ('Task201.GroupAvailabilityMetadata' -as [type])) {
 Add-Type -ReferencedAssemblies @(
   'System.Reflection.Metadata', 'System.Collections.Immutable', 'System.Collections',
   'System.Text.Json', 'System.Security.Cryptography', 'System.Text.Encoding.Extensions',
   'System.Linq', 'System.Reflection.Primitives', 'System.Reflection.Emit.ILGeneration'
  ) -TypeDefinition ([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'GroupAvailabilityMetadata.cs')))
}
[Task201.GroupAvailabilityMetadata]::SelfTest()
[Task201.GroupAvailabilityMetadata]::SelfTestQuery()
[Task201.GroupAvailabilityMetadata]::SelfTestViewSelection()
