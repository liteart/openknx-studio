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
[Task201.GroupAvailabilityMetadata]::SelfTestDialogStartup()
foreach ($selection in @(@{Query=$true;ViewSelection=$true},@{Query=$true;DialogStartup=$true},
                         @{ViewSelection=$true;DialogStartup=$true},@{Query=$true;ViewSelection=$true;DialogStartup=$true})) {
 $denied=$false
 try { & (Join-Path $PSScriptRoot 'Read-GroupAvailabilityMetadata.ps1') -InputPath 'owned-not-read' -InputSha256 'owned-not-read' @selection }
 catch { if ($_.Exception.Message -notmatch 'DCAGROUP_PROFILE:') { throw }; $denied=$true }
 if (-not $denied) { throw 'DCAGROUP_SELFTEST_MIXED_PROFILE' }
}
'PASS owned_mixed_profile_cases=4 original_input=NOT_READ runtime_execution=NOT_RUN'
