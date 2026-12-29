# SPDX-License-Identifier: Apache-2.0
# Offline synthetic data only. No Windows tool, process inventory or private input is invoked.
$ErrorActionPreference='Stop'
Set-StrictMode -Version 2.0
$path=Join-Path $PSScriptRoot 'Get-GuestWfpObservation.ps1'
$source=[IO.File]::ReadAllText($path)
$tokens=$null;$errors=$null
$ast=[Management.Automation.Language.Parser]::ParseInput($source,[ref]$tokens,[ref]$errors)
if($errors.Count -ne 0){throw 'WFP_SOURCE_SYNTAX'}
$selected=@('Assert-Gwf','Get-GwfPins','Get-GwfParts','Get-GwfHash','Get-GwfBytesHash',
            'Get-GwfArguments','Read-GwfStreams','New-GwfQuery','Get-GwfDisposition','New-GwfDocument')
$functions=@($ast.FindAll({param($node)$node -is [Management.Automation.Language.FunctionDefinitionAst]},$false) |
    Where-Object {$_.Name -cin $selected})
if($functions.Count -ne $selected.Count){throw 'WFP_OWNED_HELPER_SELECTION'}
. ([scriptblock]::Create(($functions.Extent.Text -join [Environment]::NewLine)))
$script:count=0
function Check([bool]$Condition){if(-not $Condition){throw ('WFP_TEST_ASSERTION_'+$script:count)};$script:count++}
function Refuse([scriptblock]$Action){
    $denied=$false
    try{$null=& $Action}catch{$denied=$true}
    Check $denied
}
function Read-Owned([byte[]]$Output,[byte[]]$Errors,[int]$Code=0){
    $stdout=[IO.MemoryStream]::new($Output,$false);$stderr=[IO.MemoryStream]::new($Errors,$false)
    try{return ,(Read-GwfStreams $stdout $stderr ([pscustomobject]@{HasExited=$true;ExitCode=$Code}))}
    finally{$stdout.Dispose();$stderr.Dispose()}
}
$pins=Get-GwfPins
$empty=[Text.Encoding]::ASCII.GetBytes("`r`n<?xml version=`"1.0`" encoding=`"UTF-8`" standalone=`"yes`"?>`r`n<netEvents/>`r`n")
Check ($empty.Length -eq 73 -and (Get-GwfBytesHash $empty) -ceq $pins.empty)
foreach($good in @('C:\owned\wfp01\Get-GuestWfpObservation.ps1','D:\a-b_0.1\build01\bin\ProbeLauncher.exe')){
    Check ((Get-GwfParts $good).Count -gt 0)
}
foreach($bad in @('', 'relative','\\server\share\x','C:\x y\a','C:\x&a','C:\x|a','C:\x"a','C:\x\..\a',
                  'C:\x\.\a','C:\x\a.','C:\x\a:stream','C:\x\CON.txt','C:\x\COM1','C:\x\a/b','C:\x\é',
                  ('C:\'+('a'*65)),('C:\'+(('a\'*17)+'b')))){
    Refuse {Get-GwfParts $bad}
}
Check ((Get-GwfArguments 'C:\owned\build01\bin\ProbeLauncher.exe' 900) -ceq
    'wfp show netevents file=- appid=C:\owned\build01\bin\ProbeLauncher.exe timewindow=900')
Refuse {Get-GwfArguments 'C:\x y\ProbeLauncher.exe' 900}
Refuse {Get-GwfArguments 'C:\owned\ProbeLauncher.exe' 899}
Check ((Read-Owned $empty ([byte[]]@())).Length -eq 73)
Check ((Read-Owned ([byte[]]::new(65536)) ([byte[]]@())).Length -eq 65536)
Refuse {Read-Owned ([byte[]]::new(65537)) ([byte[]]@())}
Refuse {Read-Owned ([byte[]]@()) ([byte[]]@())}
Refuse {Read-Owned $empty ([byte[]]@(1))}
Refuse {Read-Owned $empty ([byte[]]@()) 1}
$start=[DateTime]::SpecifyKind([DateTime]::ParseExact('2026-12-29T23:00:00','yyyy-MM-ddTHH:mm:ss',[Globalization.CultureInfo]::InvariantCulture),[DateTimeKind]::Utc)
$queries=@((New-GwfQuery 0 $start ($start.AddSeconds(1)) 900 $empty),
           (New-GwfQuery 1 ($start.AddSeconds(2)) ($start.AddSeconds(3)) 900 $empty))
Check ((Get-GwfDisposition $queries) -ceq 'INCONCLUSIVE')
$hash='a'*64
$bytes=New-GwfDocument 'edit' $hash $hash $hash $hash $queries
$record=[Text.Encoding]::UTF8.GetString($bytes) | ConvertFrom-Json
Check (($record.PSObject.Properties.Name -join ',') -ceq 'schema,case,collector_sha256,netsh_sha256,report_sha256,selection_sha256,process_sha256,status_sha256,queries')
Check ($record.schema -ceq 'openknx.guest-wfp.v1' -and $record.case -ceq 'edit' -and $bytes.Length -le 180224)
Check (($record.queries[0].PSObject.Properties.Name -join ',') -ceq 'image,image_sha256,started,finished,seconds,length,sha256,data')
$json=[Text.Encoding]::UTF8.GetString($bytes)
Check ($json.Contains('"started":"2026-12-29T23:00:00.0000000Z"') -and $json.Contains('"finished":"2026-12-29T23:00:01.0000000Z"'))
Check ($record.queries[0].image -ceq 'ProbeLauncher.exe' -and $record.queries[1].image -ceq 'ProjectConstructorProbe.exe')
Check ([Convert]::ToBase64String($empty) -ceq $record.queries[0].data)
$maximum=[byte[]]::new(65536)
$large=@((New-GwfQuery 0 $start $start 900 $maximum),(New-GwfQuery 1 $start $start 900 $maximum))
Check ((New-GwfDocument 'cvnext' $hash $hash $hash $hash $large).Length -le 180224)
Check ((Get-GwfDisposition $large) -ceq 'REVIEW_REQUIRED')
Refuse {New-GwfQuery -1 $start $start 900 $empty}
Refuse {New-GwfQuery 0 $start ($start.AddSeconds(-1)) 900 $empty}
Refuse {New-GwfQuery 0 $start ($start.AddSeconds(11)) 900 $empty}
Refuse {New-GwfQuery 0 ([DateTime]::SpecifyKind($start,[DateTimeKind]::Unspecified)) $start 900 $empty}
Refuse {New-GwfDocument 'other' $hash $hash $hash $hash $queries}
Refuse {New-GwfDocument 'edit' ('A'*64) $hash $hash $hash $queries}
Refuse {New-GwfDocument 'edit' $hash $hash $hash $hash @($queries[1],$queries[0])}
foreach($change in @('length','seconds','base64','digest','time','extra','role')){
    $q=[ordered]@{};foreach($key in $queries[0].Keys){$q[$key]=$queries[0][$key]}
    switch($change){
        'length'{$q.length=$true}
        'seconds'{$q.seconds=1}
        'base64'{$q.data+="`n"}
        'digest'{$q.sha256='b'*64}
        'time'{$q.started='2026-12-29T23:00:00Z'}
        'extra'{$q.extra=1}
        'role'{$q.image='owned.exe'}
    }
    Refuse {New-GwfDocument 'edit' $hash $hash $hash $hash @($q,$queries[1])}
}
foreach($forbidden in @('Start-Process','Invoke-Expression','netsh wfp capture','auditpol','Set-Net','New-Net',
                        'ReadToEnd','[xml]','XmlReader','XDocument','Get-Credential','WriteAllText','WriteAllBytes')){
    Check (-not $source.Contains($forbidden))
}
foreach($required in @('[Environment]::SystemDirectory','[IO.FileShare]::Read','[IO.FileMode]::CreateNew',
                       '.Flush($true)','UseShellExecute=$false','RedirectStandardOutput=$true','RedirectStandardError=$true',
                       '$watch.ElapsedMilliseconds -lt 8000','$process.WaitForExit(1000)',
                       '$launched=$process.Start()','finally{$process.Dispose()}','timewindow=',"'isolation01\'+`$Case")){
    Check ($source.Contains($required))
}
Write-Output ('GUEST_WFP_TEST PASS cases='+$count+' native-query=NOT_RUN filesystem-inputs=NOT_READ configuration=UNCHANGED')
