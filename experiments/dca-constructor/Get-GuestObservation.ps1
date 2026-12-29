# Private local observation only. Never starts or loads an original assembly.
# Windows PowerShell 5.1+; run without elevation in the interactive test session.
[CmdletBinding(PositionalBinding=$false)]
param([string]$RunId='', [string]$Phase='', [string]$Package='', [string]$Assembly='')
Set-StrictMode -Version 2.0
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$WarningPreference='SilentlyContinue'
$InformationPreference='SilentlyContinue'
$VerbosePreference='SilentlyContinue'
$DebugPreference='SilentlyContinue'

function Assert-GOPolicy([bool]$Condition, [string]$Code) {
    if (-not $Condition) { throw [IO.InvalidDataException]::new($Code) }
}
function Assert-GORun([string]$Id, [string]$Moment) {
    Assert-GOPolicy ($Id -cmatch '\A[0-9a-f]{32}\z' -and $Id -cne ('0' * 32)) 'RUN_ID'
    Assert-GOPolicy ($Moment -ceq 'before' -or $Moment -ceq 'after') 'PHASE'
}
function Get-GOPathParts([string]$Path) {
    Assert-GOPolicy ($Path.Length -ge 4 -and $Path.Length -le 1024 -and $Path -cmatch '^[A-Za-z]:\\') 'LOCAL_PATH'
    Assert-GOPolicy ($Path.IndexOfAny([char[]]'"*?<>|/') -lt 0 -and $Path.IndexOf(':',2) -lt 0) 'LOCAL_PATH'
    $parts=$Path.Substring(3).Split([char]'\')
    foreach ($part in $parts) {
        Assert-GOPolicy ($part.Length -gt 0 -and $part -ne '.' -and $part -ne '..' -and -not $part.EndsWith('.') -and -not $part.EndsWith(' ')) 'LOCAL_PATH'
        foreach ($character in $part.ToCharArray()) { Assert-GOPolicy ([int]$character -ge 32) 'LOCAL_PATH' }
        # Win32 device names remain special with extensions and in ancestors.
        $stem=$part.Split([char]'.')[0].TrimEnd([char]' ')
        $reserved=[regex]::IsMatch($stem,'\A(?:CON|PRN|AUX|NUL|CLOCK\$|CONIN\$|CONOUT\$|COM[1-9\u00b9\u00b2\u00b3]|LPT[1-9\u00b9\u00b2\u00b3])\z',([Text.RegularExpressions.RegexOptions]::IgnoreCase -bor [Text.RegularExpressions.RegexOptions]::CultureInvariant))
        Assert-GOPolicy (-not $reserved) 'RESERVED_PATH'
    }
    return ,$parts
}
function Assert-GOAttributes([IO.FileAttributes]$Attributes, [bool]$Directory) {
    Assert-GOPolicy (($Attributes -band [IO.FileAttributes]::ReparsePoint) -eq 0) 'REPARSE_PATH'
    Assert-GOPolicy ((($Attributes -band [IO.FileAttributes]::Directory) -ne 0) -eq $Directory) 'PATH_KIND'
}
function Get-GOLocalPath([string]$Path, [bool]$Directory) {
    $parts=Get-GOPathParts $Path
    $root=$Path.Substring(0,3)
    $drive=[IO.DriveInfo]::new($root)
    # Classify first: never query readiness for a mapped/network drive.
    Assert-GOPolicy ($drive.DriveType -eq [IO.DriveType]::Fixed) 'LOCAL_DRIVE'
    Assert-GOPolicy $drive.IsReady 'LOCAL_DRIVE'
    Assert-GOAttributes ([IO.File]::GetAttributes($root)) $true
    $current=$root
    for ($i=0; $i -lt $parts.Count; $i++) {
        $current=[IO.Path]::Combine($current,$parts[$i])
        Assert-GOAttributes ([IO.File]::GetAttributes($current)) ($Directory -or $i -lt $parts.Count-1)
    }
    return $current
}
function Get-GOHash([IO.Stream]$Stream) {
    $sha=[Security.Cryptography.SHA256]::Create()
    try { return [BitConverter]::ToString($sha.ComputeHash($Stream)).Replace('-','').ToLowerInvariant() }
    finally { $sha.Dispose() }
}
function Get-GOBinding([string[]]$Fields) {
    # Length framing prevents field-boundary collisions. RunId is the per-run salt,
    # not an authentication secret. Raw host/user/boot/session values never leave.
    $memory=[IO.MemoryStream]::new()
    $writer=[IO.BinaryWriter]::new($memory,[Text.UTF8Encoding]::new($false,$true),$true)
    try {
        $writer.Write([int]$Fields.Count)
        foreach ($field in $Fields) {
            Assert-GOPolicy ($null -ne $field -and $field.Length -gt 0 -and $field.Length -le 1024) 'BINDING_FIELD'
            $bytes=[Text.Encoding]::UTF8.GetBytes($field)
            $writer.Write([int]$bytes.Length); $writer.Write([byte[]]$bytes)
        }
        $writer.Flush(); $memory.Position=0
        return Get-GOHash $memory
    } finally { $writer.Dispose(); $memory.Dispose() }
}
function Test-GOIndicator([string]$Text) {
    Assert-GOPolicy ($null -ne $Text -and $Text.Length -le 8192) 'INVENTORY_TEXT_BOUND'
    return [regex]::IsMatch($Text,'(?i)(?:^|[^a-z0-9])(?:ets[0-9]*|knx|eiba|falcon)(?:$|[^a-z0-9])|knx[._-]')
}
function Add-GOExamined($Counter, [bool]$Indicator=$false, [int]$Limit=40000) {
    Assert-GOPolicy ($Counter.examined -lt $Limit -and $script:GOWatch.Elapsed.TotalSeconds -le 30) 'INVENTORY_BOUND'
    $Counter.examined++
    if ($Indicator) { $Counter.indicators++ }
}
function Read-GORegistryText($Key, [string]$Name) {
    $value=$Key.GetValue($Name,'',[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
    Assert-GOPolicy ($value -is [string] -and $value.Length -le 8192) 'REGISTRY_TEXT'
    return $value
}
function Get-GORegistryInventory($Counter) {
    foreach ($hive in @([Microsoft.Win32.RegistryHive]::LocalMachine,[Microsoft.Win32.RegistryHive]::CurrentUser)) {
        foreach ($view in @([Microsoft.Win32.RegistryView]::Registry32,[Microsoft.Win32.RegistryView]::Registry64)) {
            $base=[Microsoft.Win32.RegistryKey]::OpenBaseKey($hive,$view)
            try {
                foreach ($location in @('SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall','SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths')) {
                    Add-GOExamined $Counter
                    $root=$base.OpenSubKey($location,$false)
                    if ($null -eq $root) { continue }
                    try {
                        $names=$root.GetSubKeyNames(); Assert-GOPolicy ($names.Count -le 4096) 'REGISTRY_BOUND'
                        foreach ($name in $names) {
                            $key=$root.OpenSubKey($name,$false)
                            Assert-GOPolicy ($null -ne $key) 'REGISTRY_UNSTABLE'
                            try {
                                $found=Test-GOIndicator $name
                                foreach ($property in @('DisplayName','Publisher','InstallLocation','DisplayIcon','')) {
                                    if (Test-GOIndicator (Read-GORegistryText $key $property)) { $found=$true }
                                }
                                Add-GOExamined $Counter $found
                            } finally { $key.Dispose() }
                        }
                    } finally { $root.Dispose() }
                }
                foreach ($name in @('KNX','KNX Association','EIBA','ETS3','ETS4','ETS5','ETS6','Falcon')) {
                    $key=$base.OpenSubKey(('SOFTWARE\'+$name),$false)
                    try { Add-GOExamined $Counter ($null -ne $key) }
                    finally { if ($null -ne $key) { $key.Dispose() } }
                }
            } finally { $base.Dispose() }
        }
    }
}
function Test-GOOwnedCleanupHit([string]$Folder,[string]$Root,[string]$Hit) {
    return [string]::Equals($Folder,'CommonApplicationData',[StringComparison]::Ordinal) -and [string]::Equals($Hit,[IO.Path]::Combine($Root,'OpenKNX-Temporary-Isolation-20261103'),[StringComparison]::Ordinal)
}
function Get-GOCleanupEntry([string]$Directory) {
    $null=Get-GOLocalPath $Directory $true
    $iterator=[IO.Directory]::EnumerateFileSystemEntries($Directory).GetEnumerator()
    $count=0; $entry=$null
    try {
        while ($iterator.MoveNext()) {
            $count++; Assert-GOPolicy ($count -eq 1) 'OWNED_CLEANUP_ENTRIES'
            $entry=$iterator.Current
        }
    } finally { $iterator.Dispose() }
    Assert-GOPolicy ($count -eq 1) 'OWNED_CLEANUP_ENTRIES'
    Assert-GOPolicy ([string]::Equals([IO.Path]::GetFileName($entry),'rollback.ps1',[StringComparison]::Ordinal)) 'OWNED_CLEANUP_ENTRY_NAME'
    $null=Get-GOLocalPath $entry $false
    return $entry
}
function Assert-GOCleanupFileStreams([string]$Path) {
    $count=0
    # Windows PowerShell 5.1 supports -Stream on files, not directories. This
    # inspection makes no claim about directory streams or an atomic snapshot.
    Get-Item -LiteralPath $Path -Stream '*' -Force -ErrorAction Stop | ForEach-Object {
        $count++; Assert-GOPolicy ($count -le 1 -and $script:GOWatch.Elapsed.TotalSeconds -le 30) 'OWNED_CLEANUP_STREAMS'
        Assert-GOPolicy ([string]::Equals($_.Stream,':$DATA',[StringComparison]::Ordinal) -and $_.Length -eq 282) 'OWNED_CLEANUP_STREAMS'
    }
    Assert-GOPolicy ($count -eq 1) 'OWNED_CLEANUP_STREAMS'
}
function Get-GOCleanupTaskCount {
    $count=0; $matching=0
    # Local visible inventory only. Missing module, access failure or an empty
    # result is inconclusive. Hidden or otherwise inaccessible tasks are unknown.
    Get-ScheduledTask -ErrorAction Stop | ForEach-Object {
        $count++; Assert-GOPolicy ($count -le 4096 -and $script:GOWatch.Elapsed.TotalSeconds -le 30) 'OWNED_CLEANUP_TASK_BOUND'
        Assert-GOPolicy ($_.TaskName -is [string] -and $_.TaskName.Length -gt 0 -and $_.TaskName.Length -le 8192) 'OWNED_CLEANUP_TASK_NAME'
        if ([string]::Equals($_.TaskName,'OpenKNX-Temporary-Isolation-20261103',[StringComparison]::OrdinalIgnoreCase)) { $matching++ }
    }
    Assert-GOPolicy ($count -gt 0 -and $matching -eq 0) 'OWNED_CLEANUP_TASKS'
    return $count
}
function Get-GOOwnedCleanup([string]$Directory) {
    # Called only for the exact counted hit, with no caller-supplied policy.
    $directory=Get-GOLocalPath $Directory $true
    $stamp=[IO.DirectoryInfo]::new($directory)
    $created=$stamp.CreationTimeUtc.Ticks; $written=$stamp.LastWriteTimeUtc.Ticks
    $entry=Get-GOCleanupEntry $directory
    $pin=Open-GOBoundedFile $entry 'rollback.ps1' 282 282 '5afb2a11ede0bbded19fa1687888af193eec5d853c2260e1ac38a04f2b1fe37a'
    try {
        Assert-GOCleanupFileStreams $entry
        $tasks=Get-GOCleanupTaskCount
        Assert-GOPolicy ([string]::Equals((Get-GOCleanupEntry $directory),$entry,[StringComparison]::Ordinal)) 'OWNED_CLEANUP_UNSTABLE'
        Assert-GOCleanupFileStreams $entry
        Assert-GOPinnedFile $pin
        $stamp=[IO.DirectoryInfo]::new($directory)
        Assert-GOPolicy ($stamp.CreationTimeUtc.Ticks -eq $created -and $stamp.LastWriteTimeUtc.Ticks -eq $written) 'OWNED_CLEANUP_UNSTABLE'
        return [ordered]@{location='CommonApplicationData/OpenKNX-Temporary-Isolation-20261103/rollback.ps1';bytes=282;sha256=$pin.sha256;entries=1;file_streams=1;matching_tasks=0;task_inventory_count=$tasks}
    } finally { $pin.stream.Dispose() }
}
function Get-GORootInventory($Counter) {
    # Immediate child names only; no recursive absence proof or link traversal.
    foreach ($folder in @('ProgramFiles','ProgramFilesX86','CommonProgramFiles','CommonProgramFilesX86','CommonApplicationData','LocalApplicationData','ApplicationData')) {
        $root=Get-GOLocalPath ([Environment]::GetFolderPath([Environment+SpecialFolder]::$folder)) $true
        Add-GOExamined $Counter $false 30000
        $iterator=[IO.Directory]::EnumerateFileSystemEntries($root).GetEnumerator()
        try {
            $count=0
            while ($iterator.MoveNext()) {
                $count++; Assert-GOPolicy ($count -le 4096) 'ROOT_BOUND'
                $hit=$iterator.Current
                $indicator=Test-GOIndicator ([IO.Path]::GetFileName($hit))
                Add-GOExamined $Counter $indicator 30000
                if ($indicator -and (Test-GOOwnedCleanupHit $folder $root $hit)) {
                    Assert-GOPolicy ($null -eq $Counter.owned_cleanup) 'OWNED_CLEANUP_DUPLICATE'
                    $Counter.owned_cleanup=Get-GOOwnedCleanup $hit
                }
            }
        } finally { $iterator.Dispose() }
        $null=Get-GOLocalPath $root $true
    }
}
function Get-GOProcessInventory($Counter) {
    # Process names only, not protected modules or executable-path inspection.
    $processes=[Diagnostics.Process]::GetProcesses()
    try {
        Assert-GOPolicy ($processes.Count -ge 1 -and $processes.Count -le 4096) 'PROCESS_BOUND'
        foreach ($process in $processes) { Add-GOExamined $Counter (Test-GOIndicator $process.ProcessName) 4096 }
    } finally { foreach ($process in $processes) { $process.Dispose() } }
}
function Get-GOServiceInventory($Counter) {
    # Registry includes stopped services and drivers; strings are inspected only.
    $base=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine,[Microsoft.Win32.RegistryView]::Registry64)
    try {
        $root=$base.OpenSubKey('SYSTEM\CurrentControlSet\Services',$false)
        Assert-GOPolicy ($null -ne $root) 'SERVICES_MISSING'
        try {
            $names=$root.GetSubKeyNames(); Assert-GOPolicy ($names.Count -ge 1 -and $names.Count -le 4096) 'SERVICE_BOUND'
            foreach ($name in $names) {
                $key=$root.OpenSubKey($name,$false); Assert-GOPolicy ($null -ne $key) 'SERVICE_UNSTABLE'
                try {
                    $found=Test-GOIndicator $name
                    foreach ($property in @('DisplayName','ImagePath')) { if (Test-GOIndicator (Read-GORegistryText $key $property)) { $found=$true } }
                    Add-GOExamined $Counter $found 4096
                } finally { $key.Dispose() }
            }
        } finally { $root.Dispose() }
    } finally { $base.Dispose() }
}
function Get-GOAdapterInventory($Counter) {
    $adapters=[Net.NetworkInformation.NetworkInterface]::GetAllNetworkInterfaces()
    Assert-GOPolicy ($adapters.Count -ge 1 -and $adapters.Count -le 256) 'ADAPTER_BOUND'
    foreach ($adapter in $adapters) {
        Add-GOExamined $Counter $false 256
        if ($adapter.NetworkInterfaceType -ne [Net.NetworkInformation.NetworkInterfaceType]::Loopback) {
            $Counter.non_loopback++
            if ($adapter.OperationalStatus -eq [Net.NetworkInformation.OperationalStatus]::Up) { $Counter.up++ }
        }
    }
}
function Open-GOBoundedFile([string]$Path, [string]$Name, [long]$Minimum, [long]$Maximum, [string]$Hash='') {
    $full=Get-GOLocalPath $Path $false
    Assert-GOPolicy ([IO.Path]::GetFileName($full) -ceq $Name) 'INPUT_NAME'
    $info=[IO.FileInfo]::new($full)
    $stamp=@($info.Length,$info.CreationTimeUtc.Ticks,$info.LastWriteTimeUtc.Ticks)
    $stream=[IO.File]::Open($full,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
    try {
        Assert-GOPolicy ($stream.Length -ge $Minimum -and $stream.Length -le $Maximum) 'INPUT_LENGTH'
        $actual=Get-GOHash $stream
        Assert-GOPolicy ($Hash.Length -eq 0 -or $actual -ceq $Hash) 'INPUT_PIN'
        return @{path=$full;stream=$stream;stamp=$stamp;bytes=$stream.Length;sha256=$actual}
    } catch { $stream.Dispose(); throw }
}
function Assert-GOPinnedFile($Pin) {
    $null=Get-GOLocalPath $Pin.path $false
    $info=[IO.FileInfo]::new($Pin.path)
    Assert-GOPolicy ($info.Length -eq $Pin.stamp[0] -and $info.CreationTimeUtc.Ticks -eq $Pin.stamp[1] -and $info.LastWriteTimeUtc.Ticks -eq $Pin.stamp[2]) 'INPUT_UNSTABLE'
    $Pin.stream.Position=0
    Assert-GOPolicy ($Pin.stream.Length -eq $Pin.bytes -and (Get-GOHash $Pin.stream) -ceq $Pin.sha256) 'INPUT_UNSTABLE'
}
function Get-GONetFxRelease {
    $releases=@()
    foreach ($view in @([Microsoft.Win32.RegistryView]::Registry32,[Microsoft.Win32.RegistryView]::Registry64)) {
        $base=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine,$view)
        try {
            $key=$base.OpenSubKey('SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full',$false)
            if ($null -eq $key) { continue }
            try {
                $value=$key.GetValue('Release',$null)
                Assert-GOPolicy ($value -is [int] -and $value -gt 0) 'NETFX_RELEASE'
                $releases+=,$value
            } finally { $key.Dispose() }
        } finally { $base.Dispose() }
    }
    Assert-GOPolicy ($releases.Count -ge 1 -and @($releases | Select-Object -Unique).Count -eq 1) 'NETFX_RELEASE'
    return $releases[0]
}
function New-GORecord([string]$Id,[string]$Moment) {
    $inventory=[ordered]@{}
    foreach ($name in @('registry','install_roots','processes','services','adapters')) {
        $inventory[$name]=[ordered]@{status='NOT_RUN';examined=0;indicators=0}
    }
    $inventory.adapters['up']=0; $inventory.adapters['non_loopback']=0
    $inventory.install_roots['owned_cleanup']=$null
    return [ordered]@{
        schema='openknx.guest-observation.v2';run_id=$Id;phase=$Moment
        started_utc=[DateTime]::UtcNow.ToString('o',[Globalization.CultureInfo]::InvariantCulture)
        finished_utc=$null;binding_sha256=$null;windows_build=$null;netfx_release=$null
        package=[ordered]@{sha256='cd5bbe33e8b13ba92d7575d33b3ca8f895589f5ec5d87706f847f997cddc3ec9';bytes=1730085}
        # DLL hash agrees with ConstructorProbe.cs and ProjectConstructorProbe.cs.
        assembly=[ordered]@{sha256='4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d';bytes=452608}
        captures=$null;inventory=$inventory;indicator_total=0;error_codes=@();result='EVIDENCE_ONLY'
        scope='LOCAL_READ_ONLY_NO_ISOLATION_OR_DCA_READINESS_CLAIM'
    }
}

$record=New-GORecord '' ''
$script:GOWatch=[Diagnostics.Stopwatch]::StartNew()
$stage='ARGUMENTS'; $pins=@(); $exitCode=2
try {
    Assert-GORun $RunId $Phase
    $record.run_id=$RunId; $record.phase=$Phase
    $stage='WINDOWS_SESSION'
    Assert-GOPolicy ($env:OS -ceq 'Windows_NT' -and $PSVersionTable.PSVersion -ge [version]'5.1' -and [Environment]::UserInteractive) 'WINDOWS_INTERACTIVE_REQUIRED'
    $identity=[Security.Principal.WindowsIdentity]::GetCurrent()
    try {
        $principal=[Security.Principal.WindowsPrincipal]::new($identity)
        Assert-GOPolicy (-not $identity.IsSystem -and -not $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) 'NON_ELEVATED_REQUIRED'
        $userSid=$identity.User.Value
    } finally { $identity.Dispose() }
    $current=[Diagnostics.Process]::GetCurrentProcess()
    try { $session=$current.SessionId; Assert-GOPolicy ($session -gt 0) 'INTERACTIVE_SESSION_REQUIRED' }
    finally { $current.Dispose() }
    $stage='INPUTS'
    $pins+=,(Open-GOBoundedFile $Package 'SCN-DA64x-04_MDT_DCA_v4_0_0_0.etsapp' $record.package.bytes $record.package.bytes $record.package.sha256)
    $pins+=,(Open-GOBoundedFile $Assembly 'MDT-DaliDcaPlus.dll' $record.assembly.bytes $record.assembly.bytes $record.assembly.sha256)
    if ($Phase -ceq 'after') {
        $stage='CAPTURES'
        $working=Get-Location
        Assert-GOPolicy ($working.Provider.Name -ceq 'FileSystem') 'LOCAL_WORKING_DIRECTORY'
        $directory=Get-GOLocalPath $working.ProviderPath $true
        $record.captures=[ordered]@{}
        foreach ($capture in @(@('before_sha256','before.json',16384),@('original_sha256','original.log',65536),@('launcher_sha256','launcher.log',131072))) {
            $pin=Open-GOBoundedFile ([IO.Path]::Combine($directory,$capture[1])) $capture[1] 1 $capture[2]
            $pins+=,$pin; $record.captures[$capture[0]]=$pin.sha256
        }
    }
    $stage='BINDING'
    # Exactly one local CIM query. No ComputerName, session, or remote endpoint.
    $boot=@(Get-CimInstance -ClassName Win32_OperatingSystem -Property LastBootUpTime,BuildNumber -OperationTimeoutSec 5 -ErrorAction Stop)
    Assert-GOPolicy ($boot.Count -eq 1 -and $boot[0].LastBootUpTime -is [DateTime]) 'BOOT_IDENTITY'
    $bootUtc=$boot[0].LastBootUpTime.ToUniversalTime()
    Assert-GOPolicy ($bootUtc -lt [DateTime]::UtcNow -and $bootUtc.Year -ge 2000) 'BOOT_IDENTITY'
    $build=0
    Assert-GOPolicy ([int]::TryParse([string]$boot[0].BuildNumber,[ref]$build) -and $build -gt 0 -and $build -le 1000000) 'WINDOWS_BUILD'
    $record.windows_build=$build
    $record.netfx_release=Get-GONetFxRelease
    $base=[Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine,[Microsoft.Win32.RegistryView]::Registry64)
    try {
        $key=$base.OpenSubKey('SOFTWARE\Microsoft\Cryptography',$false)
        Assert-GOPolicy ($null -ne $key) 'HOST_IDENTITY'
        try { $machine=Read-GORegistryText $key 'MachineGuid'; Assert-GOPolicy ($machine -match '\A[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}\z') 'HOST_IDENTITY' }
        finally { $key.Dispose() }
    } finally { $base.Dispose() }
    $record.binding_sha256=Get-GOBinding @('openknx.guest-observation.binding.v1',$RunId,$machine,$bootUtc.Ticks.ToString([Globalization.CultureInfo]::InvariantCulture),$userSid,$session.ToString([Globalization.CultureInfo]::InvariantCulture),$record.package.sha256,$record.assembly.sha256)
    foreach ($category in @('registry','install_roots','processes','services','adapters')) {
        $stage=$category.ToUpperInvariant()
        try {
            switch ($category) {
                'registry' { Get-GORegistryInventory $record.inventory[$category] }
                'install_roots' { Get-GORootInventory $record.inventory[$category] }
                'processes' { Get-GOProcessInventory $record.inventory[$category] }
                'services' { Get-GOServiceInventory $record.inventory[$category] }
                'adapters' { Get-GOAdapterInventory $record.inventory[$category] }
            }
            $minimum=1
            if ($category -eq 'registry') { $minimum=40 }
            if ($category -eq 'install_roots') { $minimum=7 }
            Assert-GOPolicy ($record.inventory[$category].examined -ge $minimum) 'INVENTORY_MINIMUM'
            $record.inventory[$category].status='OBSERVED'
        } catch {
            $record.inventory[$category].status='INCONCLUSIVE'
            $record.error_codes+=,($stage+'_INCONCLUSIVE')
        }
    }
    $stage='INPUT_STABILITY'
    foreach ($pin in $pins) { Assert-GOPinnedFile $pin }
    if ($record.error_codes.Count -eq 0) { $exitCode=0 }
} catch { $record.error_codes+=,($stage+'_REFUSED') }
finally {
    foreach ($pin in $pins) { $pin.stream.Dispose() }
    foreach ($category in @('registry','install_roots','processes','services','adapters')) { $record.indicator_total+=$record.inventory[$category].indicators }
    $record.finished_utc=[DateTime]::UtcNow.ToString('o',[Globalization.CultureInfo]::InvariantCulture)
    # One compact private JSON record on stdout, fixed error codes only.
    [Console]::Out.WriteLine(($record | ConvertTo-Json -Depth 5 -Compress))
}
exit $exitCode
