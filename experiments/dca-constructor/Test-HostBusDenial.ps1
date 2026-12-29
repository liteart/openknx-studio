# Task013: owned denial tests only. This script never selects an original/vendor mode.
[CmdletBinding(DefaultParameterSetName='SelfTest')]
param(
 [Parameter(ParameterSetName='SelfTest')][switch]$SelfTest,
 [Parameter(Mandatory,ParameterSetName='Windows')][string]$Launcher,
 [Parameter(Mandatory,ParameterSetName='Windows')][string]$InputDirectory,
 [Parameter(Mandatory,ParameterSetName='Windows')][string]$EvidenceDirectory
)
$ErrorActionPreference='Stop'
function Test-OwnedBusDenialReceipt([string[]]$Lines) {
 # Match the ordered callback/denial pairs from OwnedHostBusDenial. An
 # aggregate case count cannot establish that the unknown member was logged.
 $cases = 'start-download','query-device','query-segment','query-address','availability','unregistered'
 $members = 'StartDownload','QueryFalconConnection','QueryFalconConnection','QueryFalconConnection','IsConnectionAvailable','UnregisteredCallback'
 $events = @(
  foreach ($line in $Lines) {
   if ($line -cnotmatch '\b(DCA_BUS_OFFLINE_DENIED|OWNED_HOST_BUS_DENIAL_CASE_PASS|OWNED_HOST_BUS_DENIAL_SUITE_PASS|PROJECT_RESULT)\b') { continue }
   $line -creplace '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,7})?Z ', ''
  }
 )
 if ($events.Count -ne 14) { return $false }
 for ($i = 0; $i -lt $cases.Count; $i++) {
  $pattern = '^DCA_BUS_OFFLINE_DENIED category=TRUSTED_CONTENT_MEMBER owner=Owned\.Task013\.IHostBusContextFixture token=06[0-9A-Fa-f]{6} name=' +
   $members[$i] + ' value=NOT_PROVIDED arguments=NOT_INSPECTED driver=NOT_CREATED$'
  if ($events[2*$i] -cnotmatch $pattern) { return $false }
  if ($events[2*$i+1] -cne "OWNED_HOST_BUS_DENIAL_CASE_PASS case=$($cases[$i]) typed-CLR=True returned-value=NONE sticky-denial=True") { return $false }
 }
 return ($events[12] -ceq 'OWNED_HOST_BUS_DENIAL_SUITE_PASS typed-cases=6 synthetic-cases=3 vendor-runtime=NOT_RUN driver=NOT_CREATED network-isolation=NOT_PROVEN' -and
         $events[13] -ceq 'PROJECT_RESULT exit=0 metadata-only=False qualification=NOT_ESTABLISHED ui=NOT_RUN state=NOT_RUN hardware=NOT_RUN')
}
if($PSCmdlet.ParameterSetName -eq 'SelfTest'){
 $fixture = @(
  foreach ($pair in 'StartDownload start-download','QueryFalconConnection query-device','QueryFalconConnection query-segment','QueryFalconConnection query-address','IsConnectionAvailable availability','UnregisteredCallback unregistered') {
   $member,$caseName = $pair.Split(' ')
   "2026-01-01T00:00:00Z DCA_BUS_OFFLINE_DENIED category=TRUSTED_CONTENT_MEMBER owner=Owned.Task013.IHostBusContextFixture token=06000001 name=$member value=NOT_PROVIDED arguments=NOT_INSPECTED driver=NOT_CREATED"
   "2026-01-01T00:00:00Z OWNED_HOST_BUS_DENIAL_CASE_PASS case=$caseName typed-CLR=True returned-value=NONE sticky-denial=True"
  }
  '2026-01-01T00:00:00Z OWNED_HOST_BUS_DENIAL_SUITE_PASS typed-cases=6 synthetic-cases=3 vendor-runtime=NOT_RUN driver=NOT_CREATED network-isolation=NOT_PROVEN'
  '2026-01-01T00:00:00Z PROJECT_RESULT exit=0 metadata-only=False qualification=NOT_ESTABLISHED ui=NOT_RUN state=NOT_RUN hardware=NOT_RUN'
 )
 if (-not (Test-OwnedBusDenialReceipt $fixture)) { throw 'BUS_DENIAL_VALID_RECEIPT_REFUSED' }
 if ((Test-OwnedBusDenialReceipt ($fixture -cnotmatch 'name=UnregisteredCallback')) -or
     (Test-OwnedBusDenialReceipt ($fixture -creplace 'case=unregistered','case=availability')) -or
     (Test-OwnedBusDenialReceipt ($fixture -creplace 'name=UnregisteredCallback','name=IsConnectionAvailable')) -or
     (Test-OwnedBusDenialReceipt ($fixture -creplace 'exit=0','exit=01')) -or
     (Test-OwnedBusDenialReceipt ($fixture + $fixture[13])) -or
     (Test-OwnedBusDenialReceipt ($fixture + 'PROJECT_RESULT exit=2'))) { throw 'BUS_DENIAL_INVALID_RECEIPT_ACCEPTED' }
 Write-Output 'HOST_BUS_DENIAL_RECEIPT PASS positive=1 negatives=6'
 $source=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'ProjectConstructorProbe.cs'))
 $shared=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'ConstructorProbe.cs'));$launcherSource=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'ProbeLauncher.cs'))
 $begin=$shared.IndexOf('    internal static bool OriginalBusProbeBlocked(');$finish=$shared.IndexOf('    internal const string ConfigText',$begin)
 if($begin -lt 0 -or $finish -le $begin){throw 'BUS_ORIGINAL_ISOLATION_GUARD_SOURCE'}
 Add-Type -TypeDefinition ('using System;public static class OriginalBusIsolationProof {'+$shared.Substring($begin,$finish-$begin).Replace('internal static','public static')+'}') -Language CSharp
 foreach($case in @(@([string[]]@('--mode','original-sdk-product-store-fixture','--offline-host-bus-denial','probe'),$true),@([string[]]@('--offline-host-bus-denial'),$true),@([string[]]@('--offline-host-bus-denial','probe','--isolated','true'),$true),@([string[]]@('--offline-host-bus-denial','probe','proof-isolated.json'),$true),@([string[]]@('--mode','owned-sdk-project-fixture','--owned-host-bus-denial','check'),$false),@([string[]]@('--mode','original-sdk-product-store-fixture'),$false),@([string[]]::new(17),$true))){if([OriginalBusIsolationProof]::OriginalBusProbeBlocked([string[]]$case[0]) -ne [bool]$case[1]){throw 'BUS_ORIGINAL_ISOLATION_ENTRY_DENIAL'}}
 foreach($item in @(@($source,'int outcome = 2;'),@($launcherSource,'Process child = null;'))){$main=$item[0].Substring($item[0].IndexOf('    internal static int Main(string[] args)'));$guard=$main.IndexOf('if(ProbeFiles.OriginalBusProbeBlocked(args))');if($guard -lt 0 -or $guard -gt $main.IndexOf($item[1]) -or -not $main.Contains('OFFLINE_BUS_ISOLATION_CAPABILITY_REQUIRED')){throw 'BUS_ORIGINAL_ISOLATION_BEFORE_ALL_EFFECTS'}}
 Write-Output 'HOST_BUS_ORIGINAL_ENTRY_DENIAL_POLICY PASS cases=7 launcher-before-child=True direct-before-MainCore=True synthetic-attestations=NOT_ACCEPTED owned-profile=UNCHANGED original-SDK=NOT_RUN'

 $a=$source.IndexOf('internal sealed class OfflineBusDenialState');$b=$source.IndexOf('internal sealed class ProjectDenyProxy',$a)
 if($a -lt 0 -or $b -le $a){throw 'BUS_DENIAL_STATE_SOURCE'}
 $proof=@'
public static class BusDenialProof {
 static void Require(bool b,string name){if(!b)throw new Exception(name);}
 static bool Failed(Action a){try{a();return false;}catch(InvalidOperationException){return true;}}
 public static void Run(){
  var healthy=new OfflineBusDenialState();healthy.Begin();bool inspect;bool tracked=healthy.Deny(out inspect);Require(inspect&&tracked&&healthy.Faulted&&healthy.Entries==1&&healthy.Inflight==1,"LATCH_BEFORE_MESSAGE");healthy.Exit(tracked);healthy.Close();healthy.Verify(1,true);Require(healthy.Faulted,"NO_LATCH_RESET");
  var repeated=new OfflineBusDenialState();repeated.Begin();for(int i=1;i<=16;i++){tracked=repeated.Deny(out inspect);Require(inspect==(i==1),"FIRST_METADATA_ONLY");repeated.Exit(tracked);}repeated.Close();repeated.Verify(16,true);
  var cap=new OfflineBusDenialState();cap.Begin();for(int i=0;i<24;i++){tracked=cap.Deny(out inspect);cap.Exit(tracked);}cap.Close();Require(cap.Entries==17&&cap.Broken&&Failed(delegate{cap.Verify(17,true);}),"SATURATED_CAP_FATAL");
  var late=new OfflineBusDenialState();late.Begin();late.Close();tracked=late.Deny(out inspect);Require(!inspect,"CLOSED_NO_MESSAGE_INSPECTION");late.Exit(tracked);Require(late.Broken&&Failed(delegate{late.Verify(1,true);}),"LATE_FATAL");
  var queued=new OfflineBusDenialState();queued.Begin();tracked=queued.Deny(out inspect);queued.Close();Require(queued.Inflight==1&&queued.Broken&&Failed(delegate{queued.Verify(1,true);}),"CLOSE_WITH_INFLIGHT_FAILS");queued.Exit(tracked);Require(queued.Broken,"CLOSE_FAULT_STICKY");
  var recorder=new OfflineBusDenialState();recorder.Begin();tracked=recorder.Deny(out inspect);recorder.Break();recorder.Exit(tracked);recorder.Close();Require(Failed(delegate{recorder.Verify(1,true);}),"RECORDER_FAULT_FATAL");
  var worker=new OfflineBusDenialState();worker.Begin();Exception failure=null;var thread=new System.Threading.Thread(delegate(){try{bool first;bool entered=worker.Deny(out first);worker.Exit(entered);}catch(Exception e){failure=e;}});thread.IsBackground=true;thread.Start();Require(thread.Join(2000)&&failure==null,"WORKER_DENIAL_COMPLETES");worker.Close();worker.Verify(1,true);
  var unopened=new OfflineBusDenialState();tracked=unopened.Deny(out inspect);unopened.Exit(tracked);Require(!inspect&&unopened.Broken,"NOT_BEGUN_NO_METADATA");
 }
}
'@
 Add-Type -TypeDefinition ('using System;'+$source.Substring($a,$b-$a)+$proof) -Language CSharp
 [BusDenialProof]::Run()
 $identityBegin=$source.IndexOf('internal sealed class OfflineBusDenialIdentity')
 $identityEnd=$source.IndexOf('// Accounting for an always-denied interface',$identityBegin)
 if($identityBegin -lt 0 -or $identityEnd -le $identityBegin){throw 'BUS_DENIAL_IDENTITY_SOURCE'}
 $identityProof=@'
public sealed class IdentityModel {}
public interface IdentityHost { bool IsConnectionAvailable(IdentityModel model); object Other(IdentityModel model); }
public interface IdentityForeign { bool IsConnectionAvailable(IdentityModel model); }
public sealed class IdentityHostileException : NotSupportedException {
 public int Reads;public override string Message{get{Reads++;throw new Exception("UNTRUSTED_MESSAGE_READ");}}
}
public static class CallerFrames {public static void R(){}public static void H(){}public static void Q(){}public static void Other(){}}
public static class CallerForeignFrames {public static void R(){}}
public static class BusIdentityProof {
 static void Require(bool b,string name){if(!b)throw new Exception(name);}
 static bool Invalid(Action action){try{action();return false;}catch(InvalidOperationException){return true;}}
 public static void Run(){
  var owner=typeof(IdentityHost);var method=owner.GetMethod("IsConnectionAvailable");
  var proof=new OfflineBusDenialIdentity(owner,method,typeof(IdentityModel));
  var denial=new NotSupportedException("DCA_BUS_OFFLINE_UNSUPPORTED");
  Require(!proof.Matches(denial),"UNCAPTURED_DENIAL");proof.Capture(method,denial);
  Require(proof.Matches(denial),"EXACT_EXCEPTION");
  Require(!proof.Matches(new NotSupportedException("DCA_BUS_OFFLINE_UNSUPPORTED")),"MATCHING_TEXT_NOT_IDENTITY");
  var hostile=new IdentityHostileException();Require(!proof.Matches(hostile)&&hostile.Reads==0,"NO_UNTRUSTED_EXCEPTION_READ");
  var wrong=new OfflineBusDenialIdentity(owner,method,typeof(IdentityModel));wrong.Capture(owner.GetMethod("Other"),denial);
  Require(!wrong.Matches(denial),"WRONG_TYPED_MEMBER");
  var foreign=new OfflineBusDenialIdentity(owner,method,typeof(IdentityModel));foreign.Capture(typeof(IdentityForeign).GetMethod("IsConnectionAvailable"),denial);
  Require(!foreign.Matches(denial),"SAME_NAME_FOREIGN_OWNER");
  Require(Invalid(delegate{new OfflineBusDenialIdentity(owner,method,typeof(object));}),"EXACT_PARAMETER_ABI");
  Require(Invalid(delegate{new OfflineBusDenialIdentity(typeof(IdentityForeign),method,typeof(IdentityModel));}),"EXACT_DECLARING_OWNER");
  var state=new OfflineBusDenialState();state.Begin();bool inspect;bool tracked=state.Deny(out inspect);state.Exit(tracked);
  Require(state.SingleSettledDenial&&proof.Matches(denial),"SINGLE_SETTLED_MATCH");
  tracked=state.Deny(out inspect);state.Exit(tracked);Require(!state.SingleSettledDenial,"DUPLICATE_CANNOT_BORROW");state.Close();
  var late=new OfflineBusDenialState();late.Begin();tracked=late.Deny(out inspect);late.Exit(tracked);late.Close();
  Require(late.SingleSettledDenial,"CLOSED_SINGLE_MATCH");tracked=late.Deny(out inspect);late.Exit(tracked);
  Require(!late.SingleSettledDenial&&late.Broken,"LATE_CANNOT_BORROW");
  proof.Capture(method,denial);Require(!proof.Matches(denial),"CAPTURE_CANNOT_RESET");
  MethodInfo r=typeof(CallerFrames).GetMethod("R"),h=typeof(CallerFrames).GetMethod("H"),q=typeof(CallerFrames).GetMethod("Q");
  var expected=new MethodInfo[]{r,h,q};int thread=System.Threading.Thread.CurrentThread.ManagedThreadId;
  var callers=new OfflineBusCallerObservation(expected);callers.ObserveOwned(new MethodInfo[]{null,r,h,q,method},thread);
  Require(callers.Matched,"CALLER_ORDERED_IDENTITY");callers.ObserveOwned(expected,thread);Require(!callers.Matched,"CALLER_FIRST_ONLY");
  var directCaller=new OfflineBusCallerObservation(new MethodInfo[]{r,q});directCaller.ObserveOwned(new MethodInfo[]{r,h,q},thread);Require(directCaller.Matched,"CALLER_DIRECT_PAIR");
  var missing=new OfflineBusCallerObservation(expected);missing.ObserveOwned(new MethodInfo[]{r,q},thread);Require(!missing.Matched,"CALLER_MISSING");
  var reordered=new OfflineBusCallerObservation(expected);reordered.ObserveOwned(new MethodInfo[]{h,r,q},thread);Require(!reordered.Matched,"CALLER_ORDER");
  var duplicate=new OfflineBusCallerObservation(expected);duplicate.ObserveOwned(new MethodInfo[]{r,h,h,q},thread);Require(!duplicate.Matched,"CALLER_DUPLICATE");
  var nested=new OfflineBusCallerObservation(expected);nested.ObserveOwned(new MethodInfo[]{r,h,q,r,h,q},thread);Require(!nested.Matched,"CALLER_NESTED");
  var foreignCaller=new OfflineBusCallerObservation(expected);foreignCaller.ObserveOwned(new MethodInfo[]{typeof(CallerForeignFrames).GetMethod("R"),h,q},thread);Require(!foreignCaller.Matched,"CALLER_EXACT_DECLARING_TYPE");
  var wrongThread=new OfflineBusCallerObservation(expected);Exception callerFailure=null;
  var callerWorker=new System.Threading.Thread(delegate(){try{wrongThread.ObserveOwned(expected,System.Threading.Thread.CurrentThread.ManagedThreadId);}catch(Exception error){callerFailure=error;}});
  callerWorker.IsBackground=true;callerWorker.Start();Require(callerWorker.Join(2000)&&callerFailure==null&&!wrongThread.Matched,"CALLER_THREAD");
  var atBound=new MethodInfo[96];atBound[0]=r;atBound[47]=h;atBound[95]=q;
  var bound=new OfflineBusCallerObservation(expected);bound.ObserveOwned(atBound,thread);Require(bound.Matched&&!bound.MatchLimitExceeded,"CALLER_BOUNDARY");
  var tooMany=new MethodInfo[97];tooMany[0]=r;tooMany[1]=h;tooMany[2]=q;
  var overBound=new OfflineBusCallerObservation(expected);overBound.ObserveOwned(tooMany,thread);Require(!overBound.Matched&&overBound.MatchLimitExceeded,"CALLER_OVER_BOUND");
  var absent=new OfflineBusCallerObservation(expected);absent.ObserveOwned(null,thread);Require(!absent.Matched,"CALLER_ABSENT");
  Require(Invalid(delegate{new OfflineBusCallerObservation(new MethodInfo[]{r,r});}),"CALLER_EXPECTED_UNIQUE");
  Require(Invalid(delegate{new OfflineBusCallerObservation(new MethodInfo[4]);}),"CALLER_EXPECTED_BOUND");
  Require(Invalid(delegate{new OfflineBusCallerObservation(new MethodInfo[0]);}),"CALLER_EXPECTED_EMPTY");
  Require(Invalid(delegate{new OfflineBusCallerObservation(new MethodInfo[]{r});}),"CALLER_EXPECTED_TOO_SHORT");
 }
}
'@
 # Compile unchanged owned state and identity sources in an isolated test namespace. No Remoting or WPF is used.
 Add-Type -TypeDefinition ("#define OWNED_CALLER_POLICY_TEST`n"+'using System;using System.Reflection;namespace OwnedIdentityModelProof {'+
  $source.Substring($a,$b-$a)+$source.Substring($identityBegin,$identityEnd-$identityBegin)+$identityProof+'}') -Language CSharp
 [OwnedIdentityModelProof.BusIdentityProof]::Run()
 Write-Output 'HOST_BUS_DENIAL_IDENTITY PASS exact-member=True exact-exception=True matching-text=NOT_CREDITED duplicate-and-late=REJECTED proof=OWNED_MODEL typed-Net48=NOT_RUN'
 Write-Output 'HOST_BUS_CALLER_POLICY PASS exact-methods=True ordered-unique=True match-limit=96 same-thread=True missing-nested-reordered-duplicate=REJECTED proof=OWNED_MODEL stack-capture=NOT_RUN'
 $a=$source.IndexOf('internal sealed class OfflineHostContextProxy');$b=$source.IndexOf('internal sealed class SdkWriteContextProxy',$a);$proxy=$source.Substring($a,$b-$a)
 if($proxy.IndexOf('State.Deny(out inspect)') -ge $proxy.IndexOf('ContentMessageDescriptor(') -or $proxy.Contains('.Args') -or $proxy.Contains('.MethodName') -or $proxy.Contains('new ReturnMessage') -or -not $proxy.Contains('var denial=new NotSupportedException("DCA_BUS_OFFLINE_UNSUPPORTED")') -or -not $proxy.Contains('throw denial;') -or -not $proxy.Contains('catch{State.Break();throw;}') -or -not $proxy.Contains('finally{State.Exit(tracked);}')){throw 'BUS_DENIAL_PROXY_ZERO_RETURN_AND_ARGUMENT_READ'}
 if($proxy.IndexOf('try{var denial=') -lt $proxy.IndexOf('State.Deny(out inspect)') -or
    -not $proxy.Contains('!Object.ReferenceEquals(method,null)&&!System.Runtime.Remoting.RemotingServices.IsTransparentProxy(method)') -or
    -not $proxy.Contains('identity.Capture(') -or -not $proxy.Contains('identity.Matches(candidate)&&State.SingleSettledDenial')){throw 'BUS_DENIAL_IDENTITY_BOUNDARY'}
 $probeBegin=$source.IndexOf('    static void ProbeOriginalOfflineBus(');$probeEnd=$source.IndexOf('    static void CheckOfflineBusDenial(',$probeBegin)
 $probe=$source.Substring($probeBegin,$probeEnd-$probeBegin)
 if(-not $probe.Contains('sdkOfflineHost.MatchesDenial(error.InnerException)') -or $probe.Contains('.Message') -or
    -not $source.Contains('modelContract.Module==project.GetType().Module') -or
    -not $source.Contains('availability.GetParameters()[0].ParameterType==modelContract')){throw 'BUS_DENIAL_ORIGINAL_IDENTITY_CORRELATION'}
 if(-not $probe.Contains('!sdkOfflineHost.MatchesCallers') -or
    -not $source.Contains('new MethodInfo[]{sdkQuery,probeAnchor}') -or
    -not $source.Contains('SdkDeviceMethod(api.Root,0x060002af)') -or
    -not $proxy.Contains('if(caller!=null)caller.Capture();')){throw 'BUS_DENIAL_CALLER_BOUNDARY'}
 $callerBegin=$source.IndexOf('internal sealed class OfflineBusCallerObservation')
 $callerEnd=$source.IndexOf('// Accounting for an always-denied interface',$callerBegin)
 $callerSource=$source.Substring($callerBegin,$callerEnd-$callerBegin)
 if(-not $callerSource.Contains('new System.Diagnostics.StackTrace(false)') -or
    -not $callerSource.Contains('count>96') -or $callerSource.Contains('.Name') -or
    $callerSource.Contains('GetFile') -or $callerSource.Contains('Console.') -or
    $callerSource.Contains('Record(')){throw 'BUS_DENIAL_CALLER_PASSIVE_SOURCE'}
 foreach($pin in @('0x0200001c','0x06000178','0x0600017f','0x06000180','0x06000181','0x06000182','constructor.MetadataToken==0x06000013','Object.ReferenceEquals(host.Invoke(execution,new object[0]),reference)')){if(-not $source.Contains($pin)){throw ('BUS_DENIAL_ORIGINAL_ABI_PIN '+$pin)}}
 if(-not $source.Contains('if(sdkOfflineHost!=null)sdkOfflineHost.State.Close();') -or -not $source.Contains('ProbeFiles.Require(denied,"BUS_DENIAL_NO_SUCCESS_RETURN")') -or -not $source.Contains('original-DCA-UI-trigger=NOT_RUN network-observation=NOT_PROVIDED')){throw 'BUS_DENIAL_LIFETIME_AND_CLAIM'}
 Write-Output 'HOST_BUS_DENIAL_POLICY PASS latch-before-metadata=True first-only=True cap16-saturated17=True late-unbegun-recorder-inflight=FAIL_CLOSED worker-denial=True arguments-read=0 success-return=NONE driver=NOT_CREATED proof=OWNED_STATE_AND_SOURCE typed-Net48=NOT_RUN vendor-and-network-isolation=NOT_RUN'
 return
}
if($env:OS -cne 'Windows_NT'){throw 'BUS_DENIAL_WINDOWS_REQUIRED'}
$Launcher=[IO.Path]::GetFullPath($Launcher);$InputDirectory=[IO.Path]::GetFullPath($InputDirectory);$EvidenceDirectory=[IO.Path]::GetFullPath($EvidenceDirectory)
if(-not [IO.File]::Exists($Launcher) -or -not [IO.Directory]::Exists($InputDirectory) -or -not [IO.Directory]::Exists($EvidenceDirectory)){throw 'BUS_DENIAL_EXISTING_INPUTS_REQUIRED'}
foreach($path in @($Launcher,$InputDirectory,$EvidenceDirectory)){if(([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint) -ne 0){throw 'BUS_DENIAL_REPARSE_INPUT'}}
$log=Join-Path $EvidenceDirectory 'owned-host-bus.log';$stdout=Join-Path $EvidenceDirectory 'owned-host-bus.stdout.txt';$stderr=Join-Path $EvidenceDirectory 'owned-host-bus.stderr.txt'
foreach($path in @($log,$stdout,$stderr)){if(Test-Path -LiteralPath $path){throw 'BUS_DENIAL_FRESH_OUTPUT_REQUIRED'}}
& $Launcher --seconds 15 --mode owned-sdk-project-fixture --input $InputDirectory --log $log --owned-host-bus-denial check > $stdout 2> $stderr
if($LASTEXITCODE -ne 0){throw ('BUS_DENIAL_OWNED_CHILD_EXIT '+$LASTEXITCODE)}
if (([IO.FileInfo]$log).Length -gt 1MB -or -not (Test-OwnedBusDenialReceipt ([IO.File]::ReadAllLines($log)))) { throw 'BUS_DENIAL_OWNED_RECEIPT' }
Write-Output 'HOST_BUS_DENIAL_WINDOWS_PASS typed-denials=6 synthetic-negative-cases=3 unregistered-callback=DENIED SDK-runtime=NOT_RUN network-isolation=NOT_PROVEN'

# This is an owned entry rejection, not an original SDK/connection test.
$missing=Join-Path $EvidenceDirectory 'must-not-exist-original-inputs';$blockedLog=Join-Path $EvidenceDirectory 'isolation-blocked.log';$blockedOut=Join-Path $EvidenceDirectory 'isolation-blocked.stdout.txt';$blockedError=Join-Path $EvidenceDirectory 'isolation-blocked.stderr.txt'
foreach($path in @($missing,$blockedLog,$blockedOut,$blockedError)){if(Test-Path -LiteralPath $path){throw 'BUS_DENIAL_FRESH_ISOLATION_NEGATIVE_REQUIRED'}}
& $Launcher --seconds 45 --mode original-sdk-product-store-fixture --input $missing --log $blockedLog --offline-host-bus-denial probe > $blockedOut 2> $blockedError
if($LASTEXITCODE -ne 2 -or -not [IO.File]::ReadAllText($blockedOut).Contains('OFFLINE_BUS_ISOLATION_CAPABILITY_REQUIRED child-started=False vendor-runtime=NOT_RUN') -or (Test-Path -LiteralPath $missing) -or (Test-Path -LiteralPath $blockedLog)){throw 'BUS_ORIGINAL_ISOLATION_ENTRY_NEGATIVE'}
Write-Output 'HOST_BUS_ORIGINAL_ENTRY_DENIAL_WINDOWS_PASS launcher-exit=2 child-started=False original-inputs-missing=True original-log-not-created=True vendor-SDK-and-driver=NOT_RUN'
