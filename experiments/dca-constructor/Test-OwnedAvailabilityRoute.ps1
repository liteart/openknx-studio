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
    'OWNED_DISABLED_AVAILABILITY_WITNESS route=parent-preview,child-preview,child-can-execute,parent-can-execute denial=availability handlers=1 records=1 value-returned=False executed=0 entries=1 lifetime=2 in-flight=0 faulted=True broken=False wrapper-hops=1 model-conversions=1 typed-member=True exception-identity=True caller-sequence=True command-kind=OwnedInheritedCommand match-limit=96 host=Border host-enabled=False parent-enabled=False target-enabled=False before=1 during=5 after=1 ancestry=EXACT window=NOT_CREATED'
    'OWNED_DISABLED_AVAILABILITY_CASE PASS name=inherited-command-disabled-host-denial'
    'OWNED_DISABLED_AVAILABILITY_CASE PASS name=detached-disabled-host-rejected'
    'OWNED_DISABLED_AVAILABILITY_CASE PASS name=missing-disabled-property-rejected'
    'OWNED_DISABLED_AVAILABILITY_SUITE PASS cases=3 host=Border effective-disabled=CHECKED ancestry=CHECKED stages=BEFORE_DURING_AFTER original-runtime=NOT_RUN window=NOT_CREATED execution=NOT_CALLED'
    'OWNED_LATER_TREE_SUITE PASS cases=5 insertion=OWNED_UNSHOWN once=True cancellation=True bounds=True original-runtime=NOT_RUN'
    'OWNED_LATER_REENTRANCY PASS cases=6 cancellation-detach-hide=SUPPRESSED active-error=RETHROWN original-runtime=NOT_RUN'
    'OWNED_PRESENT_TREE_SUITE PASS cases=17 real-tree=UNSHOWN visibility=HIDDEN navigation=NOT_CALLED original-runtime=NOT_RUN'
    'OWNED_PRESENT_BINDING_WITNESS group-binding=1,1,NAME_OWNER_CANDIDATE field=UNKNOWN visibility=SIMULATED static-field=NOT_READ handler=UNKNOWN route=NOT_QUERIED'
    'OWNED_PRESENT_BINDING_SUITE PASS cases=25 absent-duplicate-type-name-owner=CHECKED enabled-detached-partial-lifetime=CHECKED wrong-instance=CANDIDATE_ONLY original-runtime=NOT_RUN'
    'OWNED_RETAINED_QUERY_WITNESS calls=1 events=view-preview,tree-preview,tree-bubble target=RETAINED parameter=NULL denial=ATTRIBUTED execution=NOT_CALLED visibility=SIMULATED'
    'OWNED_RETAINED_QUERY_SUITE PASS cases=23 missing-false-attribution=INCONCLUSIVE stale-duplicate-reentry=REFUSED original-runtime=NOT_RUN'
    'OWNED_AVAILABILITY_SUITE PASS cases=19 original-runtime=NOT_RUN window=NOT_CREATED execution=NOT_CALLED'
)
$newline = [Environment]::NewLine
$expected = [string]::Join($newline,$expectedLines) + $newline
$stdoutLimit = 4096
$windowsReceipt = [string]::Join("`r`n",$expectedLines) + "`r`n"
if ([Text.Encoding]::UTF8.GetByteCount($windowsReceipt) -gt $stdoutLimit) {throw 'OWNED_ROUTE_EXPECTED_OUTPUT_LIMIT'}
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
        @{code=0; text=$expected.Replace('OWNED_DISABLED_AVAILABILITY_WITNESS route=', 'OWNED_AVAILABILITY_WITNESS route='); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_DISABLED_AVAILABILITY_WITNESS route=parent-preview,child-preview,child-can-execute,parent-can-execute', 'OWNED_DISABLED_AVAILABILITY_WITNESS route='); err=''; bad=$false},
        @{code=0; text=$expected.Replace('host-enabled=False', 'host-enabled=True'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('parent-enabled=False', 'parent-enabled=True'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('target-enabled=False', 'target-enabled=True'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('before=1', 'before=0'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('during=5', 'during=0'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('after=1', 'after=0'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('ancestry=EXACT', 'ancestry=UNKNOWN'); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_DISABLED_AVAILABILITY_CASE PASS name=detached-disabled-host-rejected'+$newline), ''); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_DISABLED_AVAILABILITY_CASE PASS name=missing-disabled-property-rejected'+$newline), ''); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_DISABLED_AVAILABILITY_SUITE PASS cases=3', 'OWNED_DISABLED_AVAILABILITY_SUITE PASS cases=2'); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_AVAILABILITY_CASE PASS name=substituted-denial-rejected'+$newline), ''); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_PRESENT_TREE_SUITE PASS cases=17', 'OWNED_PRESENT_TREE_SUITE PASS cases=16'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_LATER_TREE_SUITE PASS cases=5', 'OWNED_LATER_TREE_SUITE PASS cases=4'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('cancellation-detach-hide=SUPPRESSED', 'cancellation-detach-hide=REPORTED'); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_PRESENT_BINDING_WITNESS group-binding=1,1,NAME_OWNER_CANDIDATE field=UNKNOWN visibility=SIMULATED static-field=NOT_READ handler=UNKNOWN route=NOT_QUERIED'+$newline), ''); err=''; bad=$false},
        @{code=0; text=$expected.Replace('NAME_OWNER_CANDIDATE field=UNKNOWN', 'MATCH field=EXACT'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('static-field=NOT_READ', 'static-field=READ'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('wrong-instance=CANDIDATE_ONLY', 'wrong-instance=MATCH'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_PRESENT_BINDING_SUITE PASS cases=25', 'OWNED_PRESENT_BINDING_SUITE PASS cases=22'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('target=RETAINED parameter=NULL', 'target=OTHER parameter=NULL'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('missing-false-attribution=INCONCLUSIVE', 'missing-false-attribution=PASS'); err=''; bad=$false},
        @{code=0; text=$expected.Replace('OWNED_RETAINED_QUERY_SUITE PASS cases=23', 'OWNED_RETAINED_QUERY_SUITE PASS cases=20'); err=''; bad=$false},
        @{code=0; text=$expected.Replace(('OWNED_RETAINED_QUERY_WITNESS calls=1 events=view-preview,tree-preview,tree-bubble target=RETAINED parameter=NULL denial=ATTRIBUTED execution=NOT_CALLED visibility=SIMULATED'+$newline), ''); err=''; bad=$false},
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
    $source=[IO.File]::ReadAllText((Join-Path $PSScriptRoot 'ProjectConstructorProbe.cs'))
    # This preparation is deliberately absent from every production build and entry mode.
    $withoutOwned=[regex]::Replace($source,'(?ms)^#if OWNED_PRESENT_TREE_TEST\r?\n.*?^#endif\r?\n','')
    foreach($banned in @('ReferenceDcaRetainedQuery','PrepareOwnedQuery','command.CanExecute(null,tree)')) {
        if($withoutOwned.Contains($banned)){throw ('RETAINED_QUERY_PRODUCTION '+$banned)}
    }
    foreach($required in @('internal sealed class ReferenceDcaRetainedQuery','Interlocked.CompareExchange(ref attempted,1,0)',
                          'command.CanExecute(null,tree);Returned=true;','if(ownedQueryPrepared||!nameOwnerCandidate||snapshot==null',
                          'Object.ReferenceEquals(bindingSnapshot[i],retainedBinding)',
                          'Object.ReferenceEquals(snapshot[i],retainedCommand)',
                          'stages>=3&&stages<=4&&attributed','Outcome="INCONCLUSIVE"',
                          'nodes[i].AddHandler(kinds[i],handlers[i],true)','nodes[i].RemoveHandler(kinds[i],handlers[i])',
                          'if(Current()&&denial!=null&&!Returned&&attributedDenial!=null)')) {
        if(-not $source.Contains($required)){throw ('RETAINED_QUERY_REQUIRED '+$required)}
    }
    if(([regex]::Matches($source,'command\.CanExecute\(null,tree\)')).Count -ne 1){throw 'RETAINED_QUERY_ONE_CALL_SITE'}
    $addressStart=$source.IndexOf('internal sealed class ReferenceDcaFixtureAddressObservation',[StringComparison]::Ordinal)
    $addressEnd=$source.IndexOf('// A single owner-thread observation opportunity.',$addressStart+1,[StringComparison]::Ordinal)
    if($addressStart -lt 0 -or $addressEnd -le $addressStart){throw 'FIXTURE_ADDRESS_IMPLEMENTATION_REQUIRED'}
    $addressProof=@'
public static class FixtureAddressProof {
 static void Require(bool value,string name){if(!value)throw new Exception("FIXTURE_ADDRESS_"+name);}
 public static int Run(){
  int cases=0;
  foreach(bool value in new[]{false,true}){
   int prepared=0,reads=0,checks=0;var observation=new ReferenceDcaFixtureAddressObservation();
   Func<bool> current=delegate{checks++;return true;};
   Func<Func<object>> prepare=delegate{prepared++;return delegate{reads++;return value;};};
   Require(observation.Observe(false,current,prepare)==String.Empty&&prepared==0&&reads==0&&checks==0,"CANDIDATE_GATE");cases++;
   Require(observation.Observe(true,current,prepare)==" fixture-sdk-has-individual-address="+(value?"True":"False")&&prepared==1&&reads==1&&checks==3,"BOOLEAN");cases++;
   Require(observation.Observe(true,current,prepare)==String.Empty&&prepared==1&&reads==1&&checks==3,"DUPLICATE");cases++;
  }
  for(int stale=1;stale<=3;stale++){
   int stage=stale,checks=0,prepared=0,reads=0;var observation=new ReferenceDcaFixtureAddressObservation();
   Func<Func<object>> prepare=delegate{prepared++;return delegate{reads++;return false;};};
   Require(observation.Observe(true,delegate{return ++checks!=stage;},prepare)==String.Empty&&prepared==(stage==1?0:1)&&reads==(stage==3?1:0),"STALE");
   Require(observation.Observe(true,delegate{return true;},prepare)==String.Empty&&prepared==(stage==1?0:1)&&reads==(stage==3?1:0),"STALE_NO_RETRY");cases++;
  }
  for(int fault=1;fault<=5;fault++){
   int stage=fault,checks=0,prepared=0,reads=0;var observation=new ReferenceDcaFixtureAddressObservation();var expected=new InvalidOperationException("OWNED");bool denied=false;
   Func<Func<object>> prepare=delegate{prepared++;if(stage==2)throw expected;return delegate{reads++;if(stage==4)throw expected;return true;};};
   try{observation.Observe(true,delegate{checks++;if(stage==1&&checks==1||stage==3&&checks==2||stage==5&&checks==3)throw expected;return true;},prepare);}
   catch(InvalidOperationException error){denied=Object.ReferenceEquals(error,expected);}
   int before=prepared+reads;
   Require(denied&&observation.Observe(true,delegate{return true;},prepare)==String.Empty&&prepared+reads==before,"FAULT_NO_RETRY");cases++;
  }
  foreach(object value in new object[]{null,0,"True"}){
   var observation=new ReferenceDcaFixtureAddressObservation();bool denied=false;
   try{observation.Observe(true,delegate{return true;},delegate{return delegate{return value;};});}
   catch(System.IO.InvalidDataException error){denied=error.Message=="FIXTURE_ADDRESS_BOOLEAN_REQUIRED";}
   Require(denied,"NON_BOOLEAN");cases++;
  }
  var missing=new ReferenceDcaFixtureAddressObservation();bool absent=false;
  try{missing.Observe(true,delegate{return true;},delegate{return null;});}
  catch(System.IO.InvalidDataException error){absent=error.Message=="FIXTURE_ADDRESS_GETTER_REQUIRED";}
  Require(absent,"MISSING_GETTER");cases++;
  return cases;
 }
}
'@
    Add-Type -TypeDefinition ('using System;using System.IO;using System.Threading;'+$source.Substring($addressStart,$addressEnd-$addressStart)+$addressProof) -Language CSharp
    $addressCases=[FixtureAddressProof]::Run()
    foreach($required in @('internal bool NameOwnerCandidate{get{return nameOwnerCandidate;}}',
                          'bindingSnapshot=null;snapshot=null;nameOwnerCandidate=false;',
                          'nameOwnerCandidate=state=="NAME_OWNER_CANDIDATE";',
                          'string capability=fixtureAddress.Observe(observation.NameOwnerCandidate,',
                          'return continuation()&&observation.BindingsCurrent();',
                          'delegate{return PrepareFixtureAddressGetter(device,deviceType);}',
                          'Object.ReferenceEquals(device,sdkDeviceRetained[6])',
                          'device.GetType()==deviceType&&deviceType.Assembly.FullName==Identities[1]',
                          'deviceType.FullName=="Knx.Ets.Sdk.Project.Device"&&deviceType.MetadataToken==0x020001a0',
                          'MethodInfo getter=SdkDeviceMethod(deviceType,0x0600110d);',
                          'getter.Name=="get_HasIndividualAddress"&&getter.ReturnType==typeof(bool)&&getter.GetParameters().Length==0',
                          'return delegate{return getter.Invoke(device,new object[0]);};')){
        if(-not $source.Contains($required)){throw ('FIXTURE_ADDRESS_WIRING '+$required)}
    }
    $startRead=$source.IndexOf('ReferenceDcaLaterTree.Observe(view,observation,continuation',[StringComparison]::Ordinal)
    $endRead=$source.IndexOf('laterTree.CloseRecorded(',$startRead,[StringComparison]::Ordinal)
    $callback=$source.Substring($startRead,$endRead-$startRead)
    if ($callback -cnotmatch '(?s)fixtureAddress\.Observe.+if\(observation\.NameOwnerCandidate&&capability\.Length==0\)return;\s+receipt\+=capability;\s+lock\(LogLock\)' -or
        $callback.IndexOf('lock(LogLock)') -lt $callback.IndexOf('fixtureAddress.Observe')) {throw 'FIXTURE_ADDRESS_RECORD_ORDER'}
    Write-Output ('OWNED_FIXTURE_ADDRESS_POLICY PASS cases='+$addressCases+' original-getter=NOT_RUN WPF=NOT_RUN')
    if(-not $source.Contains('internal sealed class ReferenceDcaTreeOpportunity')){throw 'DELAYED_TREE_IMPLEMENTATION_REQUIRED'}
    $laterStart=$source.IndexOf('internal sealed class ReferenceDcaTreeOpportunity',[StringComparison]::Ordinal)
    $laterEnd=$source.IndexOf('// A later bounded visual snapshot and passive command identity only.',$laterStart,[StringComparison]::Ordinal)
    $proof=@'
public static class LaterTreeProof {
 public static int Run(){
  int count=0;
  foreach(bool editors in new[]{false,true})foreach(bool edit in new[]{false,true})
  foreach(bool capture in new[]{false,true})foreach(bool reload in new[]{false,true})foreach(int seconds in new[]{599,600}){
   if(ReferenceDcaTreeOpportunity.Profile(editors,edit,capture,reload,seconds)!=(editors&&!edit&&!capture&&!reload&&seconds==600))throw new Exception("LATER_PROFILE");count++;
  }
  var first=new ReferenceDcaTreeOpportunity();if(first.Take())throw new Exception("LATER_EARLY");count++;
  first.Arm();if(first.Current()||!first.Take()||!first.Current()||first.Take())throw new Exception("LATER_ONCE");count++;
  bool denied=false;try{first.Arm();}catch(InvalidOperationException){denied=true;}if(!denied)throw new Exception("LATER_REARM");count++;
  var cancelled=new ReferenceDcaTreeOpportunity();cancelled.Arm();cancelled.Cancel();if(cancelled.Current()||cancelled.Take())throw new Exception("LATER_CANCEL");count++;
  var foreign=new ReferenceDcaTreeOpportunity();foreign.Arm();bool result=true;
  var thread=new Thread(delegate(){result=foreign.Take();});thread.Start();thread.Join();
  if(result||foreign.Take())throw new Exception("LATER_FOREIGN");count++;
  var done=new ReferenceDcaTreeOpportunity();int closes=0;
  Action close=delegate{if(done.Current())throw new Exception("LATER_STILL_CURRENT");closes++;};
  done.Arm();done.CloseRecorded(true,close);if(closes!=0||!done.Take())throw new Exception("LATER_PREMATURE");count++;
  done.CloseRecorded(false,close);if(closes!=0||!done.Current())throw new Exception("LATER_UNWRITTEN");count++;
  done.CloseRecorded(true,close);done.CloseRecorded(true,close);if(closes!=1||done.Current())throw new Exception("LATER_CLOSE_ONCE");count++;
  var stale=new ReferenceDcaTreeOpportunity();stale.Arm();stale.Take();stale.Cancel();stale.CloseRecorded(true,close);
  if(closes!=1)throw new Exception("LATER_STALE_CLOSE");count++;
  var other=new ReferenceDcaTreeOpportunity();other.Arm();other.Take();
  var worker=new Thread(delegate(){other.CloseRecorded(true,delegate{closes++;});});worker.Start();worker.Join();
  if(closes!=1||other.Current())throw new Exception("LATER_FOREIGN_CLOSE");count++;
  var fault=new ReferenceDcaTreeOpportunity();fault.Arm();fault.Take();bool failed=false;
  try{fault.CloseRecorded(true,delegate{throw new InvalidOperationException();});}catch(InvalidOperationException){failed=true;}
  if(!failed||fault.Current())throw new Exception("LATER_CLOSE_FAULT");count++;
  return count;
 }
}
'@
    Add-Type -TypeDefinition ('using System;using System.Threading;'+$source.Substring($laterStart,$laterEnd-$laterStart)+$proof) -Language CSharp
    $laterCases=[LaterTreeProof]::Run()
    foreach($required in @('TimeSpan.FromSeconds(5)','DispatcherPriority.Background,view.Dispatcher',
                          'laterTreeTimer.Stop();laterTreeTimer.Tick-=laterTreeTick;',
                          'if(!laterTree.Take()||!continuation())return;','if(laterTree!=null)laterTree.Cancel();',
                          'closeAfterScan?"RECORD_USER_OR_DEADLINE":"USER_OR_DEADLINE"',
                          'if(closeAfterScan&&!expired&&!closed&&!sdkUiWindowClosed&&ReferenceDcaTreeOpportunity.Profile(',
                          'laterTree.Current()&&!expired&&!closed&&!sdkUiWindowClosed',
                          'ReferenceDcaLaterTree.Observe(view,observation,continuation',
                          'int before=logBytes;Record(receipt);written=logBytes>before;',
                          'laterTree.CloseRecorded(written&&continuation()&&observation.BindingsCurrent(),delegate{',
                          'window.Close();inspectionClosed=closed;',
                          'inspectionClosed?"INSPECTION_RECORDED"',
                          'Object.ReferenceEquals(window.Content,inspectionHost)','Object.ReferenceEquals(inspectionHost.Child,view)',
                          'inspectionHost.IsEnabled','worker=UNKNOWN timing=OPPORTUNITY',
                          'if(!continuation())return false;','if(continuation()&&observation.BindingsCurrent())record(receipt);',
                          '}catch{if(continuation())throw;}',
                          'lock(LogLock){if(!continuation())return;Record("DCA_GROUP_TREE_LATER_ERROR outcome=FAILED");}',
                          'finally{laterTree.Cancel();}')){
        if(-not $source.Contains($required)){throw ('LATER_TREE_WIRING '+$required)}
    }
    Write-Output ('OWNED_LATER_TREE_POLICY PASS cases='+$laterCases+' WPF=NOT_RUN')

    $begin=$source.IndexOf('internal sealed class ReferenceDcaPresentTree',[StringComparison]::Ordinal)
    $end=$source.IndexOf('// A required original parameter-reference',$begin,[StringComparison]::Ordinal)
    if($begin -lt 0 -or $end -le $begin){throw 'PRESENT_TREE_SOURCE'}
    $helper=$source.Substring($begin,$end-$begin)
    $production=[regex]::Replace($helper,'(?ms)^#if OWNED_PRESENT_TREE_TEST\r?\n.*?^#endif\r?\n','')
    foreach($banned in @('ForOwned','ownedMain','ownedView','ownedCommand','ownedUnshown','FindName','GetChildrenCount','GetChild(','.DataContext',
                        'GetField(','.GetValue(','.Invoke(','.UpdateLayout(','.RaiseEvent(','.Execute(','.CanExecute(','RunClassConstructor','NonPublic')) {
        if($production.Contains($banned)){throw ('PRESENT_TREE_PASSIVE_PRODUCTION '+$banned)}
    }
    foreach($required in @('receipt+=observation.BindingSuffix(limited,continuation);','original.ResolveField(0x0400015b)',
                          'field.DeclaringType==observedView.GetType()','field.IsPublic&&field.IsStatic&&field.IsInitOnly',
                          'type.MetadataToken==0x02000030','Dali.DcaApp.Command','type.BaseType==typeof(System.Windows.Input.RoutedUICommand)',
                          'command.Name,"CmdSwitchGroup",StringComparison.Ordinal','!Object.ReferenceEquals(command.OwnerType,command.GetType())',
                          'NAME_OWNER_CANDIDATE','field=UNKNOWN','count>128','bindings.Count!=count',
                          'Object.ReferenceEquals(bindings[i],bindingSnapshot[i])',
                          'Object.ReferenceEquals(bindings[i].Command,snapshot[i])','if(limited||!BindingReady(continuation))',
                          '!host.IsEnabled&&!root.IsEnabled&&!view.IsEnabled&&!tree.IsEnabled',
                          'Object.Equals(host.ReadLocalValue(UIElement.IsEnabledProperty),false)')) {
        if(-not $source.Contains($required)){throw ('PRESENT_BINDING_REQUIRED '+$required)}
    }
    foreach($required in @('Object.ReferenceEquals(type.Module,original)','0x02000046','0x0200003e',
                          'Dali.DcaApp.MainDialog','Dali.DcaApp.CommissioningView','type==typeof(System.Windows.Controls.TreeView)',
                          '"treeViewGroups",StringComparison.Ordinal','depth<=64','if(depth==64)',
                          'dispatcher.CheckAccess()','Object.ReferenceEquals(ancestor,observedView)','if(views<2)','if(trees<2)','HIDDEN_CANDIDATE','_PARTIAL')) {
        if(-not $production.Contains($required)){throw ('PRESENT_TREE_REQUIRED '+$required)}
    }
    $begin=$source.IndexOf('    static void InspectOriginalStateBindings(',[StringComparison]::Ordinal)
    $end=$source.IndexOf('    static int sdkUiBoundaryEntries;',$begin,[StringComparison]::Ordinal)
    $inspection=$source.Substring($begin,$end-$begin)
    foreach($required in @('!sdkStateEdit&&!sdkStateCapture&&!sdkStateReload',
                          'if(presentTree!=null)presentTree.Observe(node,visible);',
                          'if(presentTree==null)Record(inspectionEnd);','presentTree.Suffix(limited)',
                          'lock(LogLock)','ReferenceDcaPresentTree.CanAppend(logBytes,Encoding.UTF8.GetByteCount(inspectionEnd),suffix.Length)')) {
        if(-not $inspection.Contains($required)){throw ('PRESENT_TREE_WIRING '+$required)}
    }
    if(([regex]::Matches($inspection,'presentTree\.Observe\(')).Count -ne 1){throw 'PRESENT_TREE_ONE_EXISTING_VISIT'}
    $begin=$helper.IndexOf('    internal static bool CanAppend(',[StringComparison]::Ordinal)
    $policy=$helper.Substring($begin).Trim()
    $policy=$policy.Substring(0,$policy.LastIndexOf('}')).Replace('internal static','public static')
    Add-Type -TypeDefinition ('public static class PresentTreeLogPolicy {'+$policy+'}') -Language CSharp
    $logCases=@(@(64846,600,50,$true),@(64847,600,50,$false),@(65513,600,50,$false),
                @(-1,600,50,$false),@(0,1537,50,$false),@(0,600,65,$false),
                @(0,-1,50,$false),@(0,600,-1,$false),@(0,600,50,$true))
    foreach($case in $logCases){
        if([PresentTreeLogPolicy]::CanAppend([long]$case[0],[int]$case[1],[int]$case[2]) -ne [bool]$case[3]){
            throw 'PRESENT_TREE_OPTIONAL_LOG_BOUND'
        }
    }
    Write-Output ('OWNED_PRESENT_TREE_POLICY PASS log-cases='+$logCases.Count+' traversal=EXISTING_ONLY WPF=NOT_RUN test-identity=CONDITIONAL_ONLY')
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
$ownedCommon=@($common | ForEach-Object {
    if($_.StartsWith('/define:',[StringComparison]::OrdinalIgnoreCase)){$_+',OWNED_PRESENT_TREE_TEST'}else{$_}
})
if(-not ($common | Where-Object { $_.StartsWith('/define:',[StringComparison]::OrdinalIgnoreCase) })) {
    $ownedCommon+='/define:OWNED_PRESENT_TREE_TEST'
}
Compile ($ownedCommon + @('/target:exe','/main:OwnedAvailabilityRoute',('/out:'+$tool)) + $compileInputs)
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
            @{pipe=$process.StandardOutput.BaseStream; bytes=[byte[]]::new($stdoutLimit+1); offset=0; done=$false},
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
