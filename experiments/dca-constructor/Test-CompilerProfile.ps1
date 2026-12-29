# Owned policy fixtures only; no Windows inventory, original assembly or device.
[CmdletBinding()]
param()
$ErrorActionPreference='Stop';Set-StrictMode -Version Latest
. (Join-Path $PSScriptRoot 'Get-ConstructorCompilerProfile.ps1')
$checks=0
function Check([bool]$Value,[string]$Code){if(-not $Value){throw $Code};$script:checks++}
function Denies([scriptblock]$Action){$failed=$false;try{$null=& $Action}catch{$failed=$_.Exception.Message -ceq 'COMPILER_PIN';if(-not $failed){throw}};Check $failed 'COMPILER_NEAR_MATCH_ACCEPTED'}
$oldVersion='4.8.9221.0 built by: NET481REL1LAST_25H2'
$oldHash='46809206887326d2d24db1eff1f3064de972c3451abe766b49111450a5e08e00'
$newVersion='14.8.10001.0 built by: bd501acdc000004'
$newHash='eca02e6b15cde93009a59a3d129d5a77fb5008f2e1cf62cf573b6737c747ecc3'
# Historical hash already fixes its bytes; no unobserved historical length is invented.
$profiles=@((Get-ConstructorCompilerProfile $oldVersion $oldHash 1),(Get-ConstructorCompilerProfile $newVersion $newHash 2569576))
Check ($profiles[0].Name -ceq 'windows-historical' -and $profiles[0].Define -ceq '') 'HISTORICAL_DEFAULT'
Check ($profiles[1].Name -ceq 'windows-26300-netfx534296' -and $profiles[1].Define -ceq 'OPENKNX_WINDOWS_26300_NETFX534296') 'NEW_COMPILE_SYMBOL'
foreach($case in @(@($oldVersion,$newHash,2569576),@($newVersion,$oldHash,2569576),@($newVersion,$newHash,2569575),@($newVersion,$newHash,2569577),@($newVersion.ToUpperInvariant(),$newHash,2569576),@($newVersion,$newHash.ToUpperInvariant(),2569576),@(($oldVersion+'x'),$oldHash,1),@($oldVersion,$oldHash,0),@('',$newHash,2569576),@($newVersion,'',2569576))){Denies {Get-ConstructorCompilerProfile $case[0] $case[1] $case[2]}}
foreach($profile in $profiles){
 for($f=0;$f -lt 2;$f++){for($fh=0;$fh -lt 2;$fh++){for($t=0;$t -lt 2;$t++){for($th=0;$th -lt 2;$th++){
  $valid=Test-ConstructorOsPair $profile $profiles[$f].PlatformFacadeSize $profiles[$fh].PlatformFacadeHash $profiles[$t].ValueTupleSize $profiles[$th].ValueTupleHash
  $selected=if($profile.Name -ceq $profiles[0].Name){0}else{1}
  Check ($valid -eq ($f -eq $selected -and $fh -eq $selected -and $t -eq $selected -and $th -eq $selected)) 'MIXED_OS_PAIR'
 }}}}
 Check (-not(Test-ConstructorOsPair $profile ($profile.PlatformFacadeSize+1) $profile.PlatformFacadeHash $profile.ValueTupleSize $profile.ValueTupleHash)) 'FACADE_LENGTH'
 Check (-not(Test-ConstructorOsPair $profile $profile.PlatformFacadeSize $profile.PlatformFacadeHash.ToUpperInvariant() $profile.ValueTupleSize $profile.ValueTupleHash)) 'FACADE_HASH_CASE'
 Check (-not(Test-ConstructorOsPair $profile $profile.PlatformFacadeSize $profile.PlatformFacadeHash ($profile.ValueTupleSize+1) $profile.ValueTupleHash)) 'TUPLE_LENGTH'
}

$source=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'ProjectConstructorProbe.cs'))
$match=[regex]::Match($source,'(?s)#if OPENKNX_WINDOWS_26300_NETFX534296\r?\n.*?#endif')
Check ($match.Success -and [regex]::Matches($source,'#if OPENKNX_WINDOWS_26300_NETFX534296').Count -eq 1) 'ONE_COMPILED_PAIR'
$constants=$match.Value.Replace('const int','public const int').Replace('const string','public const string')
# Compile only the production constants, with each real preprocessor choice.
for($index=0;$index -lt 2;$index++){
 $name='OwnedTask195Profile'+$index
 $text='public static class '+$name+" {`n"+$constants+"`n}"
 if($index -eq 1){$text="#define OPENKNX_WINDOWS_26300_NETFX534296`n"+$text}
 $type=Add-Type -TypeDefinition $text -Language CSharp -PassThru
 foreach($field in @('PlatformFacadeSize','PlatformFacadeHash','ValueTupleSize','ValueTupleHash')){
  Check ($type.GetField($field).GetRawConstantValue() -ceq $profiles[$index].$field) 'COMPILED_PAIR_MATCHES_SELECTOR'
 }
}
foreach($guard in @('stream.Length == PlatformFacadeSize','ProbeFiles.Hash(stream) == PlatformFacadeHash','stream.Length == ValueTupleSize','ProbeFiles.Hash(stream) == ValueTupleHash','" pinned-file-sha256=" + (platform ? PlatformFacadeHash : "NOT_ESTABLISHED")','" held-pin-sha256=" + (facade ? PlatformFacadeHash : hash)','Pin(facade, Hashes[6]);')){Check ($source.Contains($guard)) 'RUNTIME_PIN_AND_AUDIT_WIRING'}
Check ($source.Contains('"bbc58e1e5b1976b8093116007dbc428b09495c7c810a1350d4a379b87716c4bb", "692c324c02a922f890aaf5948c54ec9758f5ab7019b8e8ab169c106ddd3231f4"')) 'STAGED_FACADE_UNCHANGED'
foreach($file in @('Build-ConstructorProbe.ps1','Test-ProcessContainment.ps1')){
 $path=Join-Path $PSScriptRoot $file;$tokens=$null;$errors=$null
 $ast=[Management.Automation.Language.Parser]::ParseFile($path,[ref]$tokens,[ref]$errors)
 Check ($errors.Count -eq 0) 'BUILD_SCRIPT_PARSE'
 $text=$ast.Extent.Text
 Check ($text.Contains('. (Join-Path $PSScriptRoot ''Get-ConstructorCompilerProfile.ps1'')')) 'SHARED_SELECTOR_WIRING'
 Check ($text.Contains('(''/define:''+$compilerProfile.Define)')) 'EXACT_SYMBOL_WIRING'
 $checksBefore=@($ast.FindAll({param($node)$node -is [Management.Automation.Language.CommandAst] -and $node.GetCommandName() -eq 'Assert-ConstructorOsProfile'},$true))
 $compilerCalls=@($ast.FindAll({param($node)$node -is [Management.Automation.Language.CommandAst] -and ($node.GetCommandName() -eq 'Compile' -or ($node.GetCommandName() -eq 'RunBounded' -and $node.Extent.Text.StartsWith('RunBounded $Compiler')))},$true))
 Check ($checksBefore.Count -eq 2 -and $compilerCalls.Count -gt 0 -and $checksBefore[0].Extent.StartOffset -lt $compilerCalls[0].Extent.StartOffset -and $checksBefore[1].Extent.StartOffset -gt $compilerCalls[-1].Extent.EndOffset) 'OS_PAIR_PRE_POST_COMPILER'
}
Write-Output ('COMPILER_PROFILE_POLICY PASS checks='+$checks+' profiles=2 mixed-pairs=REJECTED Windows=NOT_RUN vendor=NOT_RUN hardware=NOT_RUN')
