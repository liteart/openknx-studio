# SPDX-License-Identifier: Apache-2.0
#requires -Version 7.6
$ErrorActionPreference='Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAADDRESS_RUNTIME' }
if (-not ('Task202.SdkAddressMetadata' -as [type])) {
 Add-Type -ReferencedAssemblies @(
  'System.Reflection.Metadata', 'System.Collections.Immutable', 'System.Collections',
  'System.Text.Json', 'System.Security.Cryptography', 'System.Linq',
  'System.Reflection.Primitives', 'System.Reflection.Emit.ILGeneration'
 ) -TypeDefinition ([IO.File]::ReadAllText((Join-Path $PSScriptRoot 'SdkAddressMetadata.cs')))
}
[Task202.SdkAddressMetadata]::SelfTest()
