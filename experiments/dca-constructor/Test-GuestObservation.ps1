# Owned policy/byte fixtures only. Does not run Windows inventory or original code.
[CmdletBinding()]
param()
Set-StrictMode -Version 2.0
$ErrorActionPreference='Stop'
$collector=Join-Path $PSScriptRoot 'Get-GuestObservation.ps1'
$tokens=$null; $parseErrors=$null
$ast=[Management.Automation.Language.Parser]::ParseFile($collector,[ref]$tokens,[ref]$parseErrors)
if ($parseErrors.Count -ne 0) { throw 'COLLECTOR_PARSE' }
$functions=@($ast.FindAll({param($node) $node -is [Management.Automation.Language.FunctionDefinitionAst]},$false))
foreach ($definition in $functions) { . ([scriptblock]::Create($definition.Extent.Text)) }
$checks=0
function Assert-Test([bool]$Condition,[string]$Code) {
    if (-not $Condition) { throw $Code }
    $script:checks++
}
function Denies([scriptblock]$Action,[string]$Code) {
    $denied=$false
    try { $null=& $Action } catch { $denied=$_.Exception.Message -ceq $Code }
    Assert-Test $denied ('EXPECTED_DENIAL_'+$Code)
}
$run='1234567890abcdef1234567890abcdef'
Assert-GORun $run 'before'; Assert-GORun $run 'after'; $checks+=2
foreach ($bad in @('',('0'*32),('A'*32),('a'*31),('a'*33),($run+"`n"))) { Denies { Assert-GORun $bad 'before' } 'RUN_ID' }
foreach ($bad in @('','Before','AFTER','during',"after`n")) { Denies { Assert-GORun $run $bad } 'PHASE' }
$parts=Get-GOPathParts 'C:\owned\input.dll'
Assert-Test ($parts.Count -eq 2 -and $parts[0] -ceq 'owned' -and $parts[1] -ceq 'input.dll') 'LOCAL_COMPONENTS'
foreach ($bad in @('', 'C:input.dll','\\host\share\input.dll','\\?\C:\input.dll','C:/owned/input.dll','C:\owned\..\input.dll','C:\.\input.dll','C:\owned\\input.dll','C:\owned\input.dll:stream','C:\owned\input.dll.','C:\owned\input.dll ','C:\owned\*.dll',"C:\owned\line`n.dll",'C:\owned\"input.dll')) {
    Denies { Get-GOPathParts $bad } 'LOCAL_PATH'
}
foreach ($reserved in @('NUL.json','con','PRN','AUX.bin','COM1','com9.log','LPT1','Lpt9.json','CLOCK$','CONIN$.txt','CONOUT$','NUL .json',('COM'+[char]0x00b9+'.json'),('COM'+[char]0x00b2),('COM'+[char]0x00b3),('LPT'+[char]0x00b9),('LPT'+[char]0x00b2+'.log'),('LPT'+[char]0x00b3))) {
    Denies { Get-GOPathParts ('C:\owned\'+$reserved) } 'RESERVED_PATH'
    Denies { Get-GOPathParts ('C:\'+$reserved+'\owned.json') } 'RESERVED_PATH'
}
foreach ($ordinary in @('NULLED.json','console','company','COM10.log','LPT10','owned.bin')) {
    $parts=Get-GOPathParts ('C:\owned\'+$ordinary)
    Assert-Test ($parts.Count -eq 2) 'ORDINARY_DOS_LIKE_COMPONENT'
}
Assert-GOAttributes ([IO.FileAttributes]::Directory) $true; $checks++
Assert-GOAttributes ([IO.FileAttributes]::Normal) $false; $checks++
Denies { Assert-GOAttributes ([IO.FileAttributes]::ReparsePoint) $false } 'REPARSE_PATH'
Denies { Assert-GOAttributes ([IO.FileAttributes]::Directory -bor [IO.FileAttributes]::ReparsePoint) $true } 'REPARSE_PATH'
Denies { Assert-GOAttributes ([IO.FileAttributes]::Directory) $false } 'PATH_KIND'
Denies { Assert-GOAttributes ([IO.FileAttributes]::Normal) $true } 'PATH_KIND'

$sample=[Text.Encoding]::UTF8.GetBytes('abc')
$memory=[IO.MemoryStream]::new($sample,$false)
try { $hash=Get-GOHash $memory } finally { $memory.Dispose() }
Assert-Test ($hash -ceq 'ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad') 'KNOWN_SHA256'
$fields=@('openknx.guest-observation.binding.v1',$run,'owned-host','123456789','owned-user','7','owned-package','owned-assembly')
$binding=Get-GOBinding $fields
# Independently generated with Python hashlib and struct.pack('<i', byte_length).
Assert-Test ($binding -ceq '9d36c4b4706c9507da45c00960839b5e80d6438bd7ecfc44e6706591aa272c28') 'KNOWN_FRAMED_BINDING'
Assert-Test ((Get-GOBinding $fields) -ceq $binding) 'BINDING_STABLE'
for ($i=0; $i -lt $fields.Count; $i++) {
    $changed=[string[]]$fields.Clone(); $changed[$i]+='x'
    Assert-Test ((Get-GOBinding $changed) -cne $binding) 'BINDING_FIELD_SENSITIVE'
}
Assert-Test ((Get-GOBinding @('ab','c')) -cne (Get-GOBinding @('a','bc'))) 'BINDING_LENGTH_FRAMED'
Denies { Get-GOBinding @('') } 'BINDING_FIELD'
Denies { Get-GOBinding @('x'*1025) } 'BINDING_FIELD'
foreach ($indicator in @('ETS','ETS6','ETS-6','Knx.Ets.Sdk','C:\Program Files\KNX\owned.exe','KNX Association','EIBA','Falcon','owned-falcon.exe')) { Assert-Test (Test-GOIndicator $indicator) 'INDICATOR_PRESENT' }
foreach ($ordinary in @('','assets','widgets','pockets','owned-program','Falconer')) { Assert-Test (-not (Test-GOIndicator $ordinary)) 'INDICATOR_ABSENT' }
Denies { Test-GOIndicator ('x'*8193) } 'INVENTORY_TEXT_BOUND'
$script:GOWatch=[Diagnostics.Stopwatch]::StartNew()
$counter=[ordered]@{examined=0;indicators=0}
Add-GOExamined $counter $true 2; Add-GOExamined $counter $false 2
Assert-Test ($counter.examined -eq 2 -and $counter.indicators -eq 1) 'BOUNDED_COUNT'
Denies { Add-GOExamined $counter $true 2 } 'INVENTORY_BOUND'
Assert-Test ($counter.examined -eq 2 -and $counter.indicators -eq 1) 'NO_OVERFLOW_MUTATION'
$script:GOWatch=[pscustomobject]@{Elapsed=[pscustomobject]@{TotalSeconds=31}}
Denies { Add-GOExamined $counter $true 4 } 'INVENTORY_BOUND'
$script:GOWatch=[Diagnostics.Stopwatch]::StartNew()

$record=New-GORecord $run 'before'
Assert-Test ($record.result -ceq 'EVIDENCE_ONLY' -and $record.scope -ceq 'LOCAL_READ_ONLY_NO_ISOLATION_OR_DCA_READINESS_CLAIM') 'EVIDENCE_ONLY'
Assert-Test ($null -eq $record.captures -and $null -eq $record.binding_sha256 -and $record.error_codes.Count -eq 0) 'INITIAL_STATE'
Assert-Test ($record.started_utc -cmatch '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{7}Z$') 'UTC_FORMAT'
foreach ($name in @('registry','install_roots','processes','services','adapters')) {
    Assert-Test ($record.inventory[$name].status -ceq 'NOT_RUN' -and $record.inventory[$name].examined -eq 0) 'NO_ASSUMED_INVENTORY'
}
Assert-Test ($record.package.bytes -eq 1730085 -and $record.assembly.bytes -eq 452608) 'REFERENCE_LENGTHS'

# Replace only the Windows path adapter in this test scope. The real file opener,
# hashing, exact-byte bounds, metadata and final consistency checks run unchanged.
function Get-GOLocalPath([string]$Path,[bool]$Directory) { return $Path }
$temporary=Join-Path ([IO.Path]::GetTempPath()) ('openknx-guest-owned-'+[Guid]::NewGuid().ToString('N'))
$null=[IO.Directory]::CreateDirectory($temporary)
$fixture=Join-Path $temporary 'owned.bin'
$pin=$null
try {
    [IO.File]::WriteAllBytes($fixture,$sample)
    $pin=Open-GOBoundedFile $fixture 'owned.bin' 3 3 $hash
    Assert-GOPinnedFile $pin; $checks++
    Assert-Test ($pin.bytes -eq 3 -and $pin.sha256 -ceq $hash) 'ACTUAL_BYTES_PINNED'
    Denies { Open-GOBoundedFile $fixture 'other.bin' 1 4 } 'INPUT_NAME'
    Denies { Open-GOBoundedFile $fixture 'owned.bin' 4 4 } 'INPUT_LENGTH'
    Denies { Open-GOBoundedFile $fixture 'owned.bin' 1 2 } 'INPUT_LENGTH'
    Denies { Open-GOBoundedFile $fixture 'owned.bin' 3 3 ('0'*64) } 'INPUT_PIN'
    $pin.stamp[2]--
    Denies { Assert-GOPinnedFile $pin } 'INPUT_UNSTABLE'
    $pin.stamp[2]++
    $pin.stream.Dispose(); $pin.stream=[IO.MemoryStream]::new([Text.Encoding]::UTF8.GetBytes('abd'),$false)
    Denies { Assert-GOPinnedFile $pin } 'INPUT_UNSTABLE'
    $pin.stream.Dispose(); $pin=$null
    [IO.File]::WriteAllBytes($fixture,[byte[]]@())
    Denies { Open-GOBoundedFile $fixture 'owned.bin' 1 16384 } 'INPUT_LENGTH'
    [IO.File]::WriteAllBytes($fixture,([byte[]]::new(16385)))
    Denies { Open-GOBoundedFile $fixture 'owned.bin' 1 16384 } 'INPUT_LENGTH'
} finally {
    if ($null -ne $pin) { $pin.stream.Dispose() }
    [IO.Directory]::Delete($temporary,$true)
}

# Parse-level wiring checks supplement, rather than replace, the policy fixtures.
$cim=@($ast.FindAll({param($node) $node -is [Management.Automation.Language.CommandAst] -and $node.GetCommandName() -eq 'Get-CimInstance'},$true))
Assert-Test ($cim.Count -eq 1 -and $cim[0].Extent.Text -ceq 'Get-CimInstance -ClassName Win32_OperatingSystem -Property LastBootUpTime,BuildNumber -OperationTimeoutSec 5 -ErrorAction Stop') 'SINGLE_LOCAL_BOOT_QUERY'
$source=[IO.File]::ReadAllText($collector)
$pathDefinition=@($functions | Where-Object {$_.Name -ceq 'Get-GOLocalPath'})[0].Extent.Text
Assert-Test ($pathDefinition.IndexOf('$drive.DriveType -eq [IO.DriveType]::Fixed',[StringComparison]::Ordinal) -ge 0 -and $pathDefinition.IndexOf('$drive.DriveType',[StringComparison]::Ordinal) -lt $pathDefinition.IndexOf('$drive.IsReady',[StringComparison]::Ordinal)) 'FIXED_DRIVE_BEFORE_READY'
foreach ($required in @("@('before_sha256','before.json',16384)","@('original_sha256','original.log',65536)","@('launcher_sha256','launcher.log',131072)",'[IO.FileShare]::Read','Assert-GOPinnedFile $pin')) { Assert-Test ($source.Contains($required)) 'CAPTURE_STABILITY_WIRING' }

# Execute the real inventory status/error controller with owned category fixtures.
# No registry, process, service, adapter, or Windows API is queried here.
$controllers=@($ast.FindAll({param($node) $node -is [Management.Automation.Language.ForEachStatementAst] -and $node.Extent.Text.Contains("'registry' { Get-GORegistryInventory")},$true))
Assert-Test ($controllers.Count -eq 1) 'INVENTORY_CONTROLLER_ONCE'
function Set-OwnedCounter($Counter,[string]$Category,[int]$Minimum) {
    if ($script:failedCategory -ceq $Category) { throw 'PRIVATE_INVENTORY_PATH' }
    $Counter.examined=$Minimum
    if ($script:shortCategory -ceq $Category) { $Counter.examined=$Minimum-1 }
}
function Get-GORegistryInventory($Counter) { Set-OwnedCounter $Counter 'registry' 40 }
function Get-GORootInventory($Counter) { Set-OwnedCounter $Counter 'install_roots' 7 }
function Get-GOProcessInventory($Counter) { Set-OwnedCounter $Counter 'processes' 1 }
function Get-GOServiceInventory($Counter) { Set-OwnedCounter $Counter 'services' 1 }
function Get-GOAdapterInventory($Counter) { Set-OwnedCounter $Counter 'adapters' 1 }
$script:failedCategory=''; $script:shortCategory=''
foreach ($mode in @('complete','throw','short')) {
    $categories=@('registry','install_roots','processes','services','adapters')
    if ($mode -ceq 'complete') { $categories=@('') }
    foreach ($affected in $categories) {
        $script:failedCategory=''; $script:shortCategory=''
        if ($mode -ceq 'throw') { $script:failedCategory=$affected }
        if ($mode -ceq 'short') { $script:shortCategory=$affected }
        $record=New-GORecord $run 'before'
        . ([scriptblock]::Create($controllers[0].Extent.Text))
        foreach ($name in @('registry','install_roots','processes','services','adapters')) {
            $expected='OBSERVED'
            if ($name -ceq $affected) { $expected='INCONCLUSIVE' }
            Assert-Test ($record.inventory[$name].status -ceq $expected) 'INVENTORY_FAILS_CLOSED'
        }
        if ($mode -ceq 'complete') { Assert-Test ($record.error_codes.Count -eq 0) 'COMPLETE_IS_EVIDENCE_ONLY' }
        else { Assert-Test ($record.error_codes.Count -eq 1 -and $record.error_codes[0] -ceq ($affected.ToUpperInvariant()+'_INCONCLUSIVE')) 'INVENTORY_SANITIZED_ERROR' }
        Assert-Test ($record.result -ceq 'EVIDENCE_ONLY') 'NO_INVENTORY_APPROVAL'
    }
}

# Refusal smoke tests exercise the real CLI; no inventory or vendor load follows
# invalid arguments, and non-Windows exits before platform-dependent operations.
$engine=[Diagnostics.Process]::GetCurrentProcess()
try { $executable=$engine.MainModule.FileName } finally { $engine.Dispose() }
foreach ($case in @(@('BAD','before','ARGUMENTS_REFUSED'),@($run,'Before','ARGUMENTS_REFUSED'))) {
    $output=@(& $executable -NoLogo -NoProfile -NonInteractive -File $collector -RunId $case[0] -Phase $case[1] -Package 'PRIVATE_PACKAGE_PATH' -Assembly 'PRIVATE_ASSEMBLY_PATH' 2>&1)
    Assert-Test ($LASTEXITCODE -eq 2 -and $output.Count -eq 1) 'CLI_REFUSAL_EXIT_AND_SINGLE_RECORD'
    $json=$output[0].ToString(); $parsed=ConvertFrom-Json $json
    Assert-Test ($parsed.result -ceq 'EVIDENCE_ONLY' -and $parsed.error_codes.Count -eq 1 -and $parsed.error_codes[0] -ceq $case[2]) 'CLI_FIXED_ERROR'
    Assert-Test (-not $json.Contains('PRIVATE_') -and -not $json.Contains('BAD') -and $json.Length -le 16384) 'CLI_REDACTION_AND_BOUND'
}
if ($env:OS -cne 'Windows_NT') {
    $output=@(& $executable -NoLogo -NoProfile -NonInteractive -File $collector -RunId $run -Phase before -Package 'PRIVATE_PACKAGE_PATH' -Assembly 'PRIVATE_ASSEMBLY_PATH' 2>&1)
    Assert-Test ($LASTEXITCODE -eq 2 -and $output.Count -eq 1) 'NON_WINDOWS_REFUSAL'
    $parsed=ConvertFrom-Json $output[0].ToString()
    Assert-Test ($parsed.error_codes.Count -eq 1 -and $parsed.error_codes[0] -ceq 'WINDOWS_SESSION_REFUSED' -and $null -eq $parsed.binding_sha256) 'NON_WINDOWS_NO_INVENTORY'
}
Write-Output ('GUEST_OBSERVATION_POLICY PASS checks='+$checks+' fixtures=OWNED Windows_inventory=NOT_RUN original_code=NOT_RUN hardware=NOT_RUN')
