#requires -Version 5.1
# SPDX-License-Identifier: Apache-2.0
# Owned WPF routing only. No product input, SDK, UI window or bus.
[CmdletBinding(DefaultParameterSetName='Policy')]
param(
    [Parameter(ParameterSetName='Policy',Mandatory)][switch]$SelfTest,
    [Parameter(ParameterSetName='Windows',Mandatory)][string]$Compiler,
    [Parameter(ParameterSetName='Windows',Mandatory)][string]$ReferenceDirectory,
    [Parameter(ParameterSetName='Windows',Mandatory)][string]$OutputDirectory
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

function Assert-RouteResult([int]$Code, [string]$Text, [string]$Errors, [bool]$Invalid) {
    if ($Invalid) {
        if ($Code -ne 2 -or $Text.Length -ne 0 -or
            $Errors -cne ('OWNED_AVAILABILITY_FAILURE code=ARGUMENTS' + [Environment]::NewLine)) {
            throw 'OWNED_ROUTE_ARGUMENT_REFUSAL'
        }
        return
    }
    if ($Code -ne 0 -or $Errors.Length -ne 0 -or
        -not [string]::Equals($Text, $expected, [StringComparison]::Ordinal)) {
        throw 'OWNED_ROUTE_RECEIPT'
    }
}

$expectedLines = @(
    'OWNED_AVAILABILITY_WITNESS route=parent-preview,child-preview,child-can-execute,parent-can-execute denial=availability handlers=1 records=1 value-returned=False executed=0 entries=1 lifetime=2 in-flight=0 faulted=True broken=False wrapper-hops=1 model-conversions=1 typed-member=True exception-identity=True caller-sequence=True command-kind=RoutedCommand match-limit=96'
    'OWNED_AVAILABILITY_CASE PASS name=routed-denial'
    'OWNED_AVAILABILITY_CASE PASS name=direct-callback-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=busy-skip-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=cache-skip-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=absence-skip-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=unexpected-member-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=multiple-calls-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=late-call-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=wrong-target-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=wrong-parameter-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=altered-witness-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=missing-query-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=substituted-denial-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=swallowed-denial-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=wrong-typed-member-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=alternate-handler-rejected'
    'OWNED_AVAILABILITY_CASE PASS name=wrapper-bypass-rejected'
    'OWNED_AVAILABILITY_WITNESS route=parent-preview,child-preview,child-can-execute,parent-can-execute denial=availability handlers=1 records=1 value-returned=False executed=0 entries=1 lifetime=2 in-flight=0 faulted=True broken=False wrapper-hops=1 model-conversions=1 typed-member=True exception-identity=True caller-sequence=True command-kind=OwnedInheritedCommand match-limit=96'
    'OWNED_AVAILABILITY_CASE PASS name=inherited-command-routed-denial'
    'OWNED_AVAILABILITY_CASE PASS name=deep-stack-rejected'
    'OWNED_AVAILABILITY_SUITE PASS cases=19 original-runtime=NOT_RUN window=NOT_CREATED execution=NOT_CALLED'
)
$newline = [Environment]::NewLine
$expected = [string]::Join($newline,$expectedLines) + $newline
if ($PSCmdlet.ParameterSetName -ceq 'Policy') {
    if (-not $SelfTest) {throw 'OWNED_ROUTE_MODE'}
    Assert-RouteResult 0 $expected '' $false
    Assert-RouteResult 2 '' ('OWNED_AVAILABILITY_FAILURE code=ARGUMENTS' + $newline) $true
    $tests = @(
        @{code=0; text=$expected.Substring($expected.IndexOf($newline)+$newline.Length); err=''; bad=$false},
        @{code=0; text=$expected.Replace('executed=0', 'executed=1'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('exception-identity=True', 'exception-identity=False'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('typed-member=True', 'typed-member=False'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('wrapper-hops=1', 'wrapper-hops=0'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('caller-sequence=True', 'caller-sequence=False'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('match-limit=96', 'match-limit=97'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('command-kind=OwnedInheritedCommand match-limit=96', 'command-kind=RoutedCommand match-limit=96'); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_AVAILABILITY_CASE PASS name=substituted-denial-rejected'+$newline), ''); err=''; bad=$false},
        @{code=0; text=$expected+$newline; err=''; bad=$false},
        @{code=0; text=$expected+$expected; err=''; bad=$false},
        @{code=0; text=$expected.TrimEnd(); err=''; bad=$false},
        @{code=0; text=$expected; err='extra'; bad=$false},
        @{code=1; text=$expected; err=''; bad=$false},
        @{code=0; text=''; err=('OWNED_AVAILABILITY_FAILURE code=ARGUMENTS'+$newline); bad=$true},
        @{code=2; text=$expected; err=('OWNED_AVAILABILITY_FAILURE code=ARGUMENTS'+$newline); bad=$true}
    )
    foreach ($test in $tests) {
        $rejected = $false
        try { Assert-RouteResult $test.code $test.text $test.err $test.bad }
        catch {
            if ($_.Exception.Message -cnotin @('OWNED_ROUTE_RECEIPT','OWNED_ROUTE_ARGUMENT_REFUSAL')) {throw}
            $rejected = $true
        }
        if (-not $rejected) {throw 'OWNED_ROUTE_UNEXPECTED_ACCEPTANCE'}
    }
    Write-Output ('OWNED_ROUTE_POLICY PASS accepted=2 rejected='+$tests.Count+' WPF=NOT_RUN')
    return
}

# Reuse the pinned compiler, OS checks, references and fresh output policy.
# Run this in a new process with an audited, unchanged source tree.
. (Join-Path $PSScriptRoot 'Build-ConstructorProbe.ps1') -Compiler $Compiler -ReferenceDirectory $ReferenceDirectory -OutputDirectory $OutputDirectory
$fixtureSource = Local (Join-Path $PSScriptRoot 'OwnedAvailabilityRoute.cs')
$tool = Join-Path $output 'OwnedAvailabilityRoute.exe'
$compileInputs = @($sources[0],$sources[3],$sources[5],$sources[7],$sources[2],$sources[4],$sources[6],$fixtureSource)
$before = @($compileInputs | ForEach-Object { Hash $_ })
Compile ($common + @('/target:exe','/main:OwnedAvailabilityRoute',('/out:'+$tool)) + $compileInputs)
$tool = Local $tool
$toolHash = Hash $tool

function Invoke-OwnedRoute([bool]$Invalid) {
    $process = [Diagnostics.Process]::new()
    $info = $process.StartInfo
    $info.FileName = $tool
    $info.WorkingDirectory = $output
    $info.UseShellExecute = $false
    $info.CreateNoWindow = $true
    $info.RedirectStandardOutput = $true
    $info.RedirectStandardError = $true
    if ($Invalid) {$info.Arguments = '--unexpected'}
    foreach ($key in @('COR_ENABLE_PROFILING','COR_PROFILER','COR_PROFILER_PATH','COR_PROFILER_PATH_64',
                        'APPDOMAIN_MANAGER_ASM','APPDOMAIN_MANAGER_TYPE','DEVPATH','COMPLUS_Version','DOTNET_STARTUP_HOOKS')) {
        $info.EnvironmentVariables.Remove($key)
    }
    $started = $false
    try {
        if ((Hash $tool) -cne $toolHash -or -not $process.Start()) {throw 'OWNED_ROUTE_START'}
        $started = $true
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $streams = @(
            @{pipe=$process.StandardOutput.BaseStream; bytes=[byte[]]::new(4097); offset=0; done=$false},
            @{pipe=$process.StandardError.BaseStream; bytes=[byte[]]::new(513); offset=0; done=$false}
        )
        foreach ($s in $streams) { $s.pending = $s.pipe.ReadAsync($s.bytes,0,$s.bytes.Length) }
        while (-not ($process.HasExited -and $streams[0].done -and $streams[1].done)) {
            if ($clock.ElapsedMilliseconds -ge 20000) {throw 'OWNED_ROUTE_TIMEOUT'}
            foreach ($s in $streams) {
                if ($s.done -or -not $s.pending.IsCompleted) {continue}
                $count = $s.pending.GetAwaiter().GetResult()
                if ($count -eq 0) {$s.done = $true; continue}
                $s.offset += $count
                if ($s.offset -ge $s.bytes.Length) {throw 'OWNED_ROUTE_OUTPUT_LIMIT'}
                $s.pending = $s.pipe.ReadAsync($s.bytes,$s.offset,$s.bytes.Length-$s.offset)
            }
            [Threading.Thread]::Sleep(10)
        }
        $decode = [Text.UTF8Encoding]::new($false,$true)
        $text = $decode.GetString($streams[0].bytes,0,$streams[0].offset)
        $errors = $decode.GetString($streams[1].bytes,0,$streams[1].offset)
        if ($process.ExitCode -ne 0 -and -not $Invalid -and $errors -cmatch '\AOWNED_AVAILABILITY_FAILURE code=[A-Z0-9_]{1,72}\r?\n\z') {
            Write-Output $errors.TrimEnd()
        }
        Assert-RouteResult $process.ExitCode $text $errors $Invalid
        if (-not $Invalid) {Write-Output $text.TrimEnd()}
    }
    finally {
        try {
            if ($started -and -not $process.HasExited) {
                $process.Kill()
                if (-not $process.WaitForExit(2000)) {throw 'OWNED_ROUTE_EXIT_UNCONFIRMED'}
            }
        }
        finally {$process.Dispose()}
    }
}

Invoke-OwnedRoute $true
Invoke-OwnedRoute $false
Assert-ConstructorOsProfile $compilerProfile
for ($i=0; $i -lt $compileInputs.Count; $i++) {
    if ((Hash $compileInputs[$i]) -cne $before[$i]) {throw 'OWNED_ROUTE_SOURCE_CHANGED'}
}
if ((Hash $tool) -cne $toolHash) {throw 'OWNED_ROUTE_IMAGE_CHANGED'}
Write-Output ('OWNED_ROUTE_WINDOWS PASS arguments=REFUSED compiler='+$compilerProfile.Name+' sha256='+$toolHash)
