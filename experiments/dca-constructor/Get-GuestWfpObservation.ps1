# SPDX-License-Identifier: Apache-2.0
# Optional post-run supplementary evidence only. Never authorizes a run or proves isolation.
# The responsible operator must first verify that the selected run is closed and quiet.
param([switch]$Idle,[string]$Case='')
Set-StrictMode -Version 2.0
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'

function Assert-Gwf([bool]$Condition) {
    if(-not $Condition){throw [IO.InvalidDataException]::new('GUEST_WFP_REFUSED')}
}
function Get-GwfPins {
    return @{
        report='18d7a53ddd3cfd5c6c84795ead9151839a2d5d16d8e246505ee2d39aac168643'
        netsh='b4fe2ea236ed6d360614a1502dc024adc9400d8ad2d1507e2b874e95629e73eb'
        empty='6b73aad5e89faa8083c1b8243864e33dc9e9413dd08e4e8d970d496c5692551c'
        images=@(
            @('ProbeLauncher.exe','89a4a536021fb993d0aa12767e7530340b67dcf27200e44f5134379663977b47'),
            @('ProjectConstructorProbe.exe','327841f5a2e6525786cbb7012ebc65c5b69564ec0abc15377aecd85f4311f876')
        )
    }
}
function Get-GwfParts([string]$Path) {
    Assert-Gwf ($Path.Length -ge 4 -and $Path.Length -le 512 -and $Path -cmatch '\A[A-Za-z]:\\')
    $parts=$Path.Substring(3).Split([char]'\')
    Assert-Gwf ($parts.Count -le 16)
    foreach($part in $parts){
        Assert-Gwf ($part -cmatch '\A[A-Za-z0-9_-][A-Za-z0-9_.-]{0,63}\z' -and -not $part.EndsWith('.'))
        Assert-Gwf ($part.Split([char]'.')[0] -notmatch '\A(?:CON|PRN|AUX|NUL|CLOCK\$|CONIN\$|CONOUT\$|COM[1-9]|LPT[1-9])\z')
    }
    return ,$parts
}
function Get-GwfLocal([string]$Path,[bool]$Directory) {
    $parts=Get-GwfParts $Path
    $root=$Path.Substring(0,3)
    $drive=[IO.DriveInfo]::new($root)
    Assert-Gwf ($drive.DriveType -eq [IO.DriveType]::Fixed)
    Assert-Gwf $drive.IsReady
    $current=$root
    for($i=-1;$i -lt $parts.Count;$i++){
        if($i -ge 0){$current=[IO.Path]::Combine($current,$parts[$i])}
        $attributes=[IO.File]::GetAttributes($current)
        Assert-Gwf (($attributes -band [IO.FileAttributes]::ReparsePoint) -eq 0)
        Assert-Gwf ((($attributes -band [IO.FileAttributes]::Directory) -ne 0) -eq ($Directory -or $i -lt $parts.Count-1))
    }
    return $Path
}
function Get-GwfHash([IO.Stream]$Stream) {
    $position=$Stream.Position
    $sha=[Security.Cryptography.SHA256]::Create()
    try{$Stream.Position=0;return [BitConverter]::ToString($sha.ComputeHash($Stream)).Replace('-','').ToLowerInvariant()}
    finally{$Stream.Position=$position;$sha.Dispose()}
}
function Get-GwfBytesHash([byte[]]$Bytes) {
    $stream=[IO.MemoryStream]::new($Bytes,$false)
    try{return Get-GwfHash $stream}finally{$stream.Dispose()}
}
function Open-Gwf([string]$Path,[long]$Maximum,[string]$Expected='') {
    $null=Get-GwfLocal $Path $false
    $stream=[IO.File]::Open($Path,[IO.FileMode]::Open,[IO.FileAccess]::Read,[IO.FileShare]::Read)
    try{
        Assert-Gwf ($stream.Length -ge 1 -and $stream.Length -le $Maximum)
        $hash=Get-GwfHash $stream
        Assert-Gwf ($Expected.Length -eq 0 -or $hash -ceq $Expected)
        return @{path=$Path;stream=$stream;length=$stream.Length;sha256=$hash}
    }catch{$stream.Dispose();throw}
}
function Assert-GwfStable($Pin) {
    $null=Get-GwfLocal $Pin.path $false
    Assert-Gwf ($Pin.stream.Length -eq $Pin.length -and ([IO.FileInfo]::new($Pin.path)).Length -eq $Pin.length)
    Assert-Gwf ((Get-GwfHash $Pin.stream) -ceq $Pin.sha256)
}
function Assert-GwfInactive {
    foreach($name in @('ProbeLauncher','ProjectConstructorProbe')){
        $processes=[Diagnostics.Process]::GetProcessesByName($name)
        try{Assert-Gwf ($processes.Length -eq 0)}finally{foreach($process in $processes){$process.Dispose()}}
    }
}
function Get-GwfArguments([string]$Image,[int]$Seconds) {
    $null=Get-GwfParts $Image
    Assert-Gwf ($Seconds -eq 1 -or $Seconds -eq 900)
    return 'wfp show netevents file=- appid='+$Image+' timewindow='+$Seconds.ToString([Globalization.CultureInfo]::InvariantCulture)
}
function Read-GwfStreams([IO.Stream]$Output,[IO.Stream]$Errors,$Process) {
    $channels=@(
        @{stream=$Output;buffer=[byte[]]::new(4096);task=$null;done=$false},
        @{stream=$Errors;buffer=[byte[]]::new(4096);task=$null;done=$false}
    )
    $memory=[IO.MemoryStream]::new()
    $watch=[Diagnostics.Stopwatch]::StartNew()
    try{
        foreach($channel in $channels){$channel.task=$channel.stream.ReadAsync($channel.buffer,0,4096)}
        while(-not $channels[0].done -or -not $channels[1].done -or -not $Process.HasExited){
            Assert-Gwf ($watch.ElapsedMilliseconds -lt 8000)
            for($i=0;$i -lt 2;$i++){
                $channel=$channels[$i]
                if(-not $channel.done -and $channel.task.IsCompleted){
                    $count=$channel.task.GetAwaiter().GetResult()
                    if($count -eq 0){$channel.done=$true;continue}
                    Assert-Gwf ($i -eq 0 -and $count -ge 1 -and $count -le 4096 -and $memory.Length -le 65536-$count)
                    $memory.Write($channel.buffer,0,$count)
                    $channel.task=$channel.stream.ReadAsync($channel.buffer,0,4096)
                }
            }
            if(-not $channels[0].done -or -not $channels[1].done -or -not $Process.HasExited){[Threading.Thread]::Sleep(5)}
        }
        Assert-Gwf ($Process.ExitCode -eq 0 -and $memory.Length -ge 1 -and $memory.Length -le 65536)
        return ,$memory.ToArray()
    }finally{$watch.Stop();$memory.Dispose()}
}
function New-GwfQuery([int]$Index,[DateTime]$Started,[DateTime]$Finished,[int]$Seconds,[byte[]]$Data) {
    Assert-Gwf ($Index -ge 0 -and $Index -le 1 -and ($Seconds -eq 1 -or $Seconds -eq 900))
    Assert-Gwf ($Started.Kind -eq [DateTimeKind]::Utc -and $Finished.Kind -eq [DateTimeKind]::Utc -and
        $Finished -ge $Started -and ($Finished-$Started).TotalSeconds -le 10)
    Assert-Gwf ($Data.Length -ge 1 -and $Data.Length -le 65536)
    $image=(Get-GwfPins).images[$Index]
    $format="yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'"
    return [ordered]@{
        image=$image[0];image_sha256=$image[1]
        started=$Started.ToString($format,[Globalization.CultureInfo]::InvariantCulture)
        finished=$Finished.ToString($format,[Globalization.CultureInfo]::InvariantCulture)
        seconds=$Seconds;length=$Data.Length;sha256=(Get-GwfBytesHash $Data);data=[Convert]::ToBase64String($Data)
    }
}
function Invoke-GwfQuery([string]$Netsh,[string]$Image,[int]$Index,[int]$Seconds) {
    Assert-GwfInactive
    $process=[Diagnostics.Process]::new();$launched=$false
    try{
        $process.StartInfo.FileName=$Netsh
        $process.StartInfo.WorkingDirectory=[Environment]::SystemDirectory
        $process.StartInfo.Arguments=Get-GwfArguments $Image $Seconds
        $process.StartInfo.UseShellExecute=$false
        $process.StartInfo.CreateNoWindow=$true
        $process.StartInfo.RedirectStandardOutput=$true
        $process.StartInfo.RedirectStandardError=$true
        $started=[DateTime]::UtcNow
        $launched=$process.Start();Assert-Gwf $launched
        $data=Read-GwfStreams $process.StandardOutput.BaseStream $process.StandardError.BaseStream $process
        $finished=[DateTime]::UtcNow
        Assert-GwfInactive
        return New-GwfQuery $Index $started $finished $Seconds $data
    }finally{
        try{if($launched -and -not $process.HasExited){$process.Kill();Assert-Gwf ($process.WaitForExit(1000))}}
        finally{$process.Dispose()}
    }
}
function Get-GwfDisposition([object[]]$Queries) {
    Assert-Gwf ($Queries.Count -eq 2)
    foreach($query in $Queries){if($query.length -ne 73 -or $query.sha256 -cne (Get-GwfPins).empty){return 'REVIEW_REQUIRED'}}
    return 'INCONCLUSIVE'
}
function New-GwfDocument([string]$Selected,[string]$Collector,[string]$Selection,[string]$Process,[string]$Status,[object[]]$Queries) {
    Assert-Gwf ($Selected -ceq 'edit' -or $Selected -ceq 'cvnext')
    foreach($hash in @($Collector,$Selection,$Process,$Status)){Assert-Gwf ($hash -cmatch '\A[0-9a-f]{64}\z')}
    Assert-Gwf ($Queries.Count -eq 2)
    $pins=Get-GwfPins
    $previous=$null
    for($i=0;$i -lt 2;$i++){
        $q=$Queries[$i]
        Assert-Gwf ($q -is [Collections.IDictionary] -and ([string]::Join(',',@($q.Keys))) -ceq 'image,image_sha256,started,finished,seconds,length,sha256,data')
        Assert-Gwf ($q.image -ceq $pins.images[$i][0] -and $q.image_sha256 -ceq $pins.images[$i][1])
        Assert-Gwf ($q.seconds -is [int] -and $q.seconds -eq 900 -and $q.length -is [int] -and $q.length -ge 1 -and $q.length -le 65536)
        Assert-Gwf ($q.sha256 -is [string] -and $q.sha256 -cmatch '\A[0-9a-f]{64}\z' -and $q.data -is [string] -and $q.data.Length -le 87384)
        $data=[Convert]::FromBase64String($q.data)
        Assert-Gwf ($data.Length -eq $q.length -and [Convert]::ToBase64String($data) -ceq $q.data -and (Get-GwfBytesHash $data) -ceq $q.sha256)
        foreach($key in @('started','finished')){Assert-Gwf ($q[$key] -is [string] -and $q[$key] -cmatch '\A[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{7}Z\z')}
        $style=[Globalization.DateTimeStyles]::AssumeUniversal -bor [Globalization.DateTimeStyles]::AdjustToUniversal
        $start=[DateTime]::ParseExact($q.started,"yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'",[Globalization.CultureInfo]::InvariantCulture,$style)
        $finish=[DateTime]::ParseExact($q.finished,"yyyy-MM-dd'T'HH:mm:ss.fffffff'Z'",[Globalization.CultureInfo]::InvariantCulture,$style)
        Assert-Gwf ($finish -ge $start -and ($finish-$start).TotalSeconds -le 10 -and ($null -eq $previous -or $start -ge $previous))
        $previous=$finish
    }
    $record=[ordered]@{
        schema='openknx.guest-wfp.v1';case=$Selected;collector_sha256=$Collector;netsh_sha256=$pins.netsh
        report_sha256=$pins.report;selection_sha256=$Selection;process_sha256=$Process;status_sha256=$Status;queries=$Queries
    }
    $bytes=[Text.UTF8Encoding]::new($false,$true).GetBytes(($record | ConvertTo-Json -Depth 5 -Compress))
    Assert-Gwf ($bytes.Length -ge 1 -and $bytes.Length -le 180224)
    return ,$bytes
}

$held=@();$line='GUEST_WFP REFUSED';$outcome=2
try{
    Assert-Gwf ($args.Count -eq 0 -and $PSBoundParameters.Count -eq 1)
    Assert-Gwf (($Idle.IsPresent -and $PSBoundParameters.ContainsKey('Idle')) -or
        (-not $Idle.IsPresent -and $PSBoundParameters.ContainsKey('Case') -and ($Case -ceq 'edit' -or $Case -ceq 'cvnext')))
    Assert-Gwf ([Environment]::OSVersion.Platform -eq [PlatformID]::Win32NT -and [Environment]::Is64BitProcess -and
        [Environment]::Is64BitOperatingSystem -and $PSVersionTable.PSVersion.Major -eq 5 -and $PSVersionTable.PSVersion.Minor -eq 1)
    $scriptFile=Get-GwfLocal $PSCommandPath $false
    Assert-Gwf ([IO.Path]::GetFileName($scriptFile) -ceq 'Get-GuestWfpObservation.ps1')
    $directory=[IO.Path]::GetDirectoryName($scriptFile)
    Assert-Gwf ([IO.Path]::GetFileName($directory) -ceq 'wfp01')
    $root=Get-GwfLocal ([IO.Path]::GetDirectoryName($directory)) $true
    $pins=Get-GwfPins
    $collector=Open-Gwf $scriptFile 65536;$held+=,$collector
    $report=Open-Gwf ([IO.Path]::Combine($root,'build01\build-report.json')) 1048576 $pins.report;$held+=,$report
    $system=Get-GwfLocal ([Environment]::SystemDirectory) $true
    Assert-Gwf ([String]::Equals([IO.Path]::GetFileName($system),'System32',[StringComparison]::OrdinalIgnoreCase))
    $netsh=Open-Gwf ([IO.Path]::Combine($system,'netsh.exe')) 16777216 $pins.netsh;$held+=,$netsh
    $images=@()
    foreach($image in $pins.images){$pin=Open-Gwf ([IO.Path]::Combine($root,('build01\bin\'+$image[0]))) 16777216 $image[1];$held+=,$pin;$images+=,$pin}
    if(-not $Idle){
        $caseDirectory=Get-GwfLocal ([IO.Path]::Combine($root,('isolation01\'+$Case))) $true
        $outputPath=[IO.Path]::Combine($caseDirectory,'wfp.json')
        try{$null=[IO.File]::GetAttributes($outputPath);Assert-Gwf $false}catch [IO.FileNotFoundException]{}
        $bindings=@()
        foreach($name in @('selection.json','process.json','status.json')){$pin=Open-Gwf ([IO.Path]::Combine($caseDirectory,$name)) 16384;$held+=,$pin;$bindings+=,$pin}
    }
    $seconds=900;if($Idle){$seconds=1}
    $queries=@()
    for($i=0;$i -lt 2;$i++){$queries+=,(Invoke-GwfQuery $netsh.path $images[$i].path $i $seconds)}
    Assert-GwfInactive
    foreach($pin in $held){Assert-GwfStable $pin}
    $disposition=Get-GwfDisposition $queries
    if($Idle){
        Assert-Gwf ($disposition -ceq 'INCONCLUSIVE')
        $line='GUEST_WFP_IDLE EMPTY_FINGERPRINT_ONLY';$outcome=0
    }else{
        $bytes=New-GwfDocument $Case $collector.sha256 $bindings[0].sha256 $bindings[1].sha256 $bindings[2].sha256 $queries
        $null=Get-GwfLocal $caseDirectory $true
        $file=[IO.File]::Open($outputPath,[IO.FileMode]::CreateNew,[IO.FileAccess]::Write,[IO.FileShare]::None)
        try{$file.Write($bytes,0,$bytes.Length);$file.Flush($true)}finally{$file.Dispose()}
        $line='GUEST_WFP '+$disposition;$outcome=2;if($disposition -ceq 'REVIEW_REQUIRED'){$outcome=3}
    }
}catch{$line='GUEST_WFP REFUSED';$outcome=2}
finally{foreach($pin in $held){$pin.stream.Dispose()}}
[Console]::Out.WriteLine($line)
exit $outcome
