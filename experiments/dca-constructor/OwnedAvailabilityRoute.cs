// SPDX-License-Identifier: Apache-2.0
// An owned route observation only. No original DCA, SDK, driver or window is created.
using System;
using System.Collections.Generic;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using Owned.Task013;

internal static class OwnedAvailabilityRoute
{
    sealed class Failure : Exception
    {
        internal readonly string Code;
        internal Failure(string code) { Code = code; }
    }

    static void Require(bool condition, string code)
    {
        if (!condition) throw new Failure(code);
    }

    enum Behavior { Availability, UnexpectedMember, MultipleCalls, SubstituteDenial, SwallowDenial,
        WrongTypedMember, AlternateHandler, WrapperBypass, DeepFrames }

    sealed class OwnedInheritedCommand : RoutedUICommand
    {
        internal OwnedInheritedCommand()
            : base("Owned availability", "OwnedInheritedAvailability", typeof(OwnedAvailabilityRoute)) { }
    }

    sealed class OwnedSdkDevice
    {
        internal readonly HostDeviceFixture Model = new HostDeviceFixture();
    }

    // A deliberately owned wrapper hop. It has no SDK dependency and cannot supply a connection.
    sealed class OwnedSdkRoot
    {
        readonly IHostBusContextFixture host;
        readonly OwnedSdkDevice expected;
        readonly Behavior behavior;
        internal int Calls, Conversions;
        internal int ExtraFrames, ExtraUnwinds;
        internal NotSupportedException FirstCaught;
        internal OwnedSdkRoot(IHostBusContextFixture context, OwnedSdkDevice device, Behavior selected)
        { host = context; expected = device; behavior = selected; }
        internal bool IsConnectionAvailable(OwnedSdkDevice device)
        {
            Require(++Calls <= 2 && Object.ReferenceEquals(device, expected), "WRAPPER_DEVICE");
            HostDeviceFixture model = device.Model;
            Conversions++;
            try
            {
                if (behavior == Behavior.DeepFrames) return WithFixedFrames(model, 105);
                if (behavior == Behavior.WrongTypedMember)
                {
                    host.QueryFalconConnection(model);
                    throw new Failure("WRAPPER_UNEXPECTED_RETURN");
                }
                return host.IsConnectionAvailable(model);
            }
            catch (NotSupportedException error)
            {
                if (FirstCaught == null) FirstCaught = error;
                if (behavior == Behavior.SubstituteDenial)
                    throw new NotSupportedException("DCA_BUS_OFFLINE_UNSUPPORTED");
                if (behavior == Behavior.SwallowDenial) return false;
                throw;
            }
        }

        // The fixed decrement and ceiling bound this owned negative to 106 calls.
        // NoInlining plus the finally makes each recursive call non-tail and preserves active frames.
        [MethodImpl(MethodImplOptions.NoInlining)]
        bool WithFixedFrames(HostDeviceFixture model, int remaining)
        {
            Require(remaining >= 0 && remaining <= 105 && ++ExtraFrames <= 106, "WRAPPER_FRAME_BOUND");
            try
            {
                if (remaining == 0) return host.IsConnectionAvailable(model);
                return WithFixedFrames(model, remaining - 1);
            }
            finally
            {
                ExtraUnwinds++;
                GC.KeepAlive(model);
            }
        }
    }

    // All references and counters come from the same in-memory query. This is not an authorization token.
    sealed class Observation
    {
        internal readonly object Target, Parameter;
        internal readonly int Preview, ChildPreview, ChildBubble, Handlers, Executed, Records;
        internal readonly int WrapperHops, Conversions;
        internal readonly bool Denied, QueryReturned, ValueReturned, Broken, Closed;
        internal readonly string Route;
        internal Observation(Harness h, bool alter)
        {
            Target = h.observedTarget;
            Parameter = h.observedParameter;
            Preview = h.parentPreview;
            ChildPreview = h.childPreview;
            ChildBubble = h.childBubble;
            Handlers = alter ? 0 : h.handlers;
            Executed = h.executed;
            Records = h.records;
            WrapperHops = h.sdk.Calls;
            Conversions = h.sdk.Conversions;
            Denied = h.denied;
            QueryReturned = h.queryReturned;
            ValueReturned = h.valueReturned;
            Broken = h.broken;
            Closed = h.closed;
            Route = String.Join(",", h.route.ToArray());
        }
    }

    sealed class Harness : IDisposable
    {
        internal readonly Grid parent = new Grid();
        internal readonly TreeView child = new TreeView();
        internal readonly Border inspectionHost;
        internal readonly object parameter = new object();
        internal readonly List<string> route = new List<string>();
        readonly RoutedCommand command;
        readonly CommandBinding binding;
        readonly int owner = Thread.CurrentThread.ManagedThreadId;
        readonly Dispatcher dispatcher = Dispatcher.CurrentDispatcher;
        readonly OfflineHostContextProxy proxy;
        readonly IHostBusContextFixture context;
        internal readonly OwnedSdkRoot sdk;
        readonly OwnedSdkDevice sdkDevice = new OwnedSdkDevice();
        readonly string expectedDescriptor;
        readonly Behavior behavior;
        readonly bool busy, cached, absent;
        internal int parentPreview, childPreview, childBubble, handlers, executed, records;
        internal bool denied, queryReturned, valueReturned, broken, closed;
        internal object observedTarget, observedParameter;
        Exception observedDenial;
        bool queryActive, insideHandler, queried;
        int disabledBefore, disabledDuring, disabledAfter;

        internal Harness(bool isBusy, bool isCached, bool isAbsent, Behavior selected)
            : this(isBusy, isCached, isAbsent, selected, false) { }

        internal Harness(bool isBusy, bool isCached, bool isAbsent, Behavior selected, bool inherited)
            : this(isBusy, isCached, isAbsent, selected, inherited, false) { }

        internal Harness(bool isBusy, bool isCached, bool isAbsent, Behavior selected, bool inherited,
            bool disabledHost)
        {
            Require(!disabledHost || inherited, "DISABLED_INHERITED_COMMAND");
            command = inherited ? (RoutedCommand)new OwnedInheritedCommand()
                : new RoutedCommand("OwnedAvailability", typeof(OwnedAvailabilityRoute));
            busy = isBusy;
            cached = isCached;
            absent = isAbsent;
            behavior = selected;
            Type contract = typeof(IHostBusContextFixture);
            MethodInfo method = contract.GetMethod("IsConnectionAvailable", new Type[] { typeof(HostDeviceFixture) });
            Require(method != null && method.DeclaringType == contract && method.ReturnType == typeof(bool)
                && !method.IsStatic && method.IsPublic, "CONTRACT");
            expectedDescriptor = "DCA_BUS_OFFLINE_DENIED category=TRUSTED_CONTENT_MEMBER owner="
                + contract.FullName + " token=" + method.MetadataToken.ToString("X8")
                + " name=" + method.Name
                + " value=NOT_PROVIDED arguments=NOT_INSPECTED driver=NOT_CREATED";
            MethodInfo wrapper = typeof(OwnedSdkRoot).GetMethod("IsConnectionAvailable",
                BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.DeclaredOnly);
            MethodInfo handler = typeof(Harness).GetMethod("ParentCanExecute",
                BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.DeclaredOnly);
            MethodInfo anchor = typeof(Harness).GetMethod("Query",
                BindingFlags.NonPublic | BindingFlags.Instance | BindingFlags.DeclaredOnly);
            proxy = new OfflineHostContextProxy(contract, method, typeof(HostDeviceFixture),
                new MethodInfo[] { wrapper, handler, anchor }, OnDenial);
            context = (IHostBusContextFixture)proxy.GetTransparentProxy();
            sdk = new OwnedSdkRoot(context, sdkDevice, selected);
            proxy.State.Begin();

            parent.Children.Add(child);
            Require(Object.ReferenceEquals(VisualTreeHelper.GetParent(child), parent), "CHILD_PARENT");
            if (disabledHost)
            {
                inspectionHost = new Border { Child = parent, IsEnabled = false };
                CheckDisabledTree();
            }
            binding = new CommandBinding(command);
            binding.PreviewCanExecute += ParentPreview;
            if (selected == Behavior.AlternateHandler) binding.CanExecute += AlternateCanExecute;
            else binding.CanExecute += ParentCanExecute;
            binding.PreviewExecuted += UnexpectedExecution;
            binding.Executed += UnexpectedExecution;
            parent.CommandBindings.Add(binding);
            child.AddHandler(CommandManager.PreviewCanExecuteEvent,
                new CanExecuteRoutedEventHandler(ChildPreview), true);
            child.AddHandler(CommandManager.CanExecuteEvent,
                new CanExecuteRoutedEventHandler(ChildBubble), true);
            proxy.State.Verify(0, false);
        }

        internal Harness() : this(false, false, false, Behavior.Availability) { }

        void CheckThread()
        {
            if (Thread.CurrentThread.ManagedThreadId != owner || !dispatcher.CheckAccess())
            {
                broken = true;
                throw new Failure("THREAD");
            }
        }

        // Inspect the same owned instances at every query stage; a disabled flag alone is insufficient.
        void CheckDisabledTree()
        {
            if (inspectionHost == null) return;
            CheckThread();
            Require(Object.ReferenceEquals(inspectionHost.Child, parent)
                && Object.ReferenceEquals(VisualTreeHelper.GetParent(parent), inspectionHost)
                && Object.ReferenceEquals(parent.Parent, inspectionHost)
                && Object.ReferenceEquals(VisualTreeHelper.GetParent(child), parent)
                && Object.ReferenceEquals(child.Parent, parent), "DISABLED_ANCESTRY");
            Require(Object.Equals(inspectionHost.ReadLocalValue(UIElement.IsEnabledProperty), false)
                && !inspectionHost.IsEnabled && !parent.IsEnabled && !child.IsEnabled,
                "DISABLED_STATE");
            Require(Object.ReferenceEquals(inspectionHost.Dispatcher, dispatcher)
                && Object.ReferenceEquals(parent.Dispatcher, dispatcher)
                && Object.ReferenceEquals(child.Dispatcher, dispatcher)
                && inspectionHost.Parent == null && VisualTreeHelper.GetParent(inspectionHost) == null
                && Window.GetWindow(inspectionHost) == null
                && !inspectionHost.IsVisible && !parent.IsVisible && !child.IsVisible,
                "DISABLED_UNSHOWN");
        }

        void CheckEvent(object sender, CanExecuteRoutedEventArgs e, object expectedSender, RoutedEvent kind)
        {
            CheckThread();
            CheckDisabledTree();
            if (inspectionHost != null) disabledDuring++;
            if (!queryActive || closed || !Object.ReferenceEquals(sender, expectedSender)
                || !Object.ReferenceEquals(e.Command, command) || !Object.ReferenceEquals(e.Parameter, parameter)
                || !Object.ReferenceEquals(e.OriginalSource, child) || !Object.ReferenceEquals(e.Source, child)
                || !Object.ReferenceEquals(e.RoutedEvent, kind) || e.Handled)
            {
                broken = true;
                throw new Failure("EVENT_METADATA");
            }
        }

        void Stage(string name)
        {
            Require(route.Count < 4, "ROUTE_LIMIT");
            route.Add(name);
        }

        void ParentPreview(object sender, CanExecuteRoutedEventArgs e)
        {
            CheckEvent(sender, e, parent, CommandManager.PreviewCanExecuteEvent);
            Require(++parentPreview == 1 && route.Count == 0, "PARENT_PREVIEW");
            Stage("parent-preview");
        }

        void ChildPreview(object sender, CanExecuteRoutedEventArgs e)
        {
            CheckEvent(sender, e, child, CommandManager.PreviewCanExecuteEvent);
            Require(++childPreview == 1 && parentPreview == 1 && route.Count == 1, "CHILD_PREVIEW");
            Stage("child-preview");
        }

        void ChildBubble(object sender, CanExecuteRoutedEventArgs e)
        {
            CheckEvent(sender, e, child, CommandManager.CanExecuteEvent);
            Require(++childBubble == 1 && childPreview == 1 && route.Count == 2, "CHILD_BUBBLE");
            Stage("child-can-execute");
        }

        void ParentCanExecute(object sender, CanExecuteRoutedEventArgs e)
        {
            CheckEvent(sender, e, parent, CommandManager.CanExecuteEvent);
            Require(++handlers == 1 && childBubble == 1 && route.Count == 3 && !insideHandler, "HANDLER");
            observedTarget = e.OriginalSource;
            observedParameter = e.Parameter;
            Stage("parent-can-execute");
            if (busy || cached || absent)
            {
                e.CanExecute = false;
                e.Handled = true;
                return;
            }
            insideHandler = true;
            try
            {
                if (behavior == Behavior.UnexpectedMember)
                {
                    context.UnregisteredCallback();
                    throw new Failure("UNEXPECTED_RETURN");
                }
                if (behavior == Behavior.MultipleCalls)
                {
                    ExpectProxyDenial(delegate { sdk.IsConnectionAvailable(sdkDevice); });
                }
                bool result = behavior == Behavior.WrapperBypass
                    ? context.IsConnectionAvailable(sdkDevice.Model) : sdk.IsConnectionAvailable(sdkDevice);
                valueReturned = true;
                // Any Boolean result is forbidden. The value itself has no interpretation here.
                GC.KeepAlive(result);
                throw new Failure("VALUE_RETURNED");
            }
            finally { insideHandler = false; }
        }

        // The same event markers cannot stand in for the exact selected handler frame.
        void AlternateCanExecute(object sender, CanExecuteRoutedEventArgs e)
        {
            CheckEvent(sender, e, parent, CommandManager.CanExecuteEvent);
            Require(++handlers == 1 && childBubble == 1 && route.Count == 3 && !insideHandler, "HANDLER");
            observedTarget = e.OriginalSource;
            observedParameter = e.Parameter;
            Stage("parent-can-execute");
            insideHandler = true;
            try
            {
                bool result = sdk.IsConnectionAvailable(sdkDevice);
                valueReturned = true;
                GC.KeepAlive(result);
                throw new Failure("VALUE_RETURNED");
            }
            finally { insideHandler = false; }
        }

        void UnexpectedExecution(object sender, ExecutedRoutedEventArgs e)
        {
            executed++;
            broken = true;
            throw new Failure("EXECUTION");
        }

        void OnDenial(string descriptor)
        {
            CheckThread();
            CheckDisabledTree();
            if (inspectionHost != null) disabledDuring++;
            if (records < 2) records++;
            if (!queryActive || !insideHandler || closed || handlers != 1 || route.Count != 4)
            {
                broken = true;
                throw new Failure("OUTSIDE_HANDLER");
            }
            // Let a wrong typed callback reach its genuine proxy exception in this negative fixture only.
            // The query must reject it through member and exception identity, regardless of message text.
            if (behavior == Behavior.WrongTypedMember)
            {
                Require(records == 1 && proxy.State.Entries == 1 && proxy.State.Inflight == 1,
                    "WRONG_MEMBER_STATE");
                return;
            }
            if (records != 1 || descriptor == null || descriptor.Length > 512
                || !String.Equals(descriptor, expectedDescriptor, StringComparison.Ordinal))
            {
                broken = true;
                throw new Failure("CALLBACK_METADATA");
            }
            Require(proxy.State.Entries == 1 && proxy.State.Inflight == 1 && proxy.State.Lifetime == 1
                && proxy.State.Faulted && !proxy.State.Broken, "CALLBACK_STATE");
        }

        internal void Query(bool wrongTarget, bool wrongParameter)
        {
            CheckThread();
            Require(!queried && !closed && !queryActive, "QUERY_ONCE");
            CheckDisabledTree();
            if (inspectionHost != null) disabledBefore++;
            queried = true;
            queryActive = true;
            try
            {
                bool result = command.CanExecute(wrongParameter ? new object() : parameter,
                    wrongTarget ? (IInputElement)parent : child);
                queryReturned = true;
                GC.KeepAlive(result);
            }
            catch (NotSupportedException error)
            {
                Require(proxy.MatchesDenial(error), "DENIAL_IDENTITY");
                observedDenial = error;
                Require(proxy.MatchesCallers, "DENIAL_CALLER");
                denied = true;
            }
            finally
            {
                queryActive = false;
                CheckDisabledTree();
                if (inspectionHost != null) disabledAfter++;
            }
        }

        internal void DirectCallback()
        {
            context.IsConnectionAvailable(null);
            throw new Failure("DIRECT_RETURN");
        }

        void ExpectProxyDenial(Action action)
        {
            bool rejected = false;
            try { action(); }
            catch (NotSupportedException error) { Require(proxy.MatchesDenial(error), "DENIAL_IDENTITY"); rejected = true; }
            Require(rejected, "DENIAL_REQUIRED");
        }

        internal void ExpectUncorrelatedDenial(Action action)
        {
            bool rejected = false;
            try { action(); }
            catch (NotSupportedException error) { Require(!proxy.MatchesDenial(error), "LATE_IDENTITY"); rejected = true; }
            Require(rejected, "DENIAL_REQUIRED");
        }

        internal void AuditCaughtDenial(bool expected)
        {
            Require(sdk.FirstCaught != null && proxy.MatchesDenial(sdk.FirstCaught) == expected,
                "WRAPPER_CAUGHT_IDENTITY");
        }

        internal void AuditWithheldCaller()
        {
            Require(proxy.MatchesDenial(observedDenial) && !proxy.MatchesCallers,
                "CALLER_CREDIT_WITHHELD");
        }

        internal void AuditMatchLimit()
        {
            AuditWithheldCaller();
            Require(proxy.CallerMatchLimitExceeded && sdk.Calls == 1 && sdk.Conversions == 1
                && sdk.ExtraFrames == 106 && sdk.ExtraUnwinds == 106, "CALLER_MATCH_LIMIT");
        }

        internal Observation Capture(bool alter)
        {
            return new Observation(this, alter);
        }

        internal void Close()
        {
            CheckThread();
            Require(!closed && !queryActive && !insideHandler, "CLOSE");
            CheckDisabledTree();
            proxy.State.Close();
            closed = true;
        }

        internal void Audit(Observation value)
        {
            CheckThread();
            CheckDisabledTree();
            Require(Object.ReferenceEquals(value.Target, child) && Object.ReferenceEquals(value.Parameter, parameter)
                && value.Preview == 1 && value.ChildPreview == 1 && value.ChildBubble == 1 && value.Handlers == 1
                && value.Executed == 0 && value.Records == 1 && value.Denied && !value.QueryReturned
                && value.WrapperHops == 1 && value.Conversions == 1
                && !value.ValueReturned && !value.Broken && value.Closed
                && value.Route == "parent-preview,child-preview,child-can-execute,parent-can-execute",
                "WITNESS");
            Require(queried && !queryActive && !insideHandler && closed && !broken, "FINAL_SCOPE");
            proxy.State.Verify(1, true);
            Require(proxy.MatchesDenial(observedDenial), "DENIAL_IDENTITY");
            Require(proxy.MatchesCallers, "DENIAL_CALLER");
            Require(proxy.State.Faulted && !proxy.State.Broken && proxy.State.Lifetime == 2, "FINAL_LATCH");
            if (inspectionHost != null)
                Require(disabledBefore == 1 && disabledDuring == 5 && disabledAfter == 1,
                    "DISABLED_CHECK_COUNT");
        }

        internal void AuditDisabledPreflightRejection()
        {
            CheckDisabledTree();
            Require(inspectionHost != null && !queried && disabledBefore == 0 && disabledDuring == 0
                && disabledAfter == 0 && route.Count == 0 && records == 0 && handlers == 0
                && sdk.Calls == 0 && sdk.Conversions == 0, "DISABLED_PREFLIGHT_REJECTION");
            AuditNegativeState(0, false, false);
        }

        internal void AuditNegativeState(int entries, bool fault, bool stateBroken)
        {
            Require(closed && !queryActive && !insideHandler && executed == 0
                && proxy.State.Entries == entries && proxy.State.Inflight == 0 && proxy.State.Lifetime == 2
                && proxy.State.Faulted == fault && proxy.State.Broken == stateBroken, "NEGATIVE_STATE");
            if (!stateBroken) proxy.State.Verify(entries, true);
            else ExpectAuditFailure(delegate { proxy.State.Verify(entries, true); });
        }

        internal string WitnessLine(Observation value)
        {
            Audit(value);
            return (inspectionHost == null ? "OWNED_AVAILABILITY_WITNESS" : "OWNED_DISABLED_AVAILABILITY_WITNESS")
                + " route=" + value.Route
                + " denial=availability handlers=" + value.Handlers + " records=" + value.Records
                + " value-returned=" + value.ValueReturned + " executed=" + value.Executed
                + " entries=" + proxy.State.Entries + " lifetime=" + proxy.State.Lifetime
                + " in-flight=" + proxy.State.Inflight + " faulted=" + proxy.State.Faulted
                + " broken=" + proxy.State.Broken + " wrapper-hops=" + value.WrapperHops
                + " model-conversions=" + value.Conversions + " typed-member=" + proxy.MatchesDenial(observedDenial)
                + " exception-identity=" + proxy.MatchesDenial(observedDenial)
                + " caller-sequence=" + proxy.MatchesCallers
                + " command-kind=" + (command.GetType() == typeof(OwnedInheritedCommand)
                    ? "OwnedInheritedCommand" : "RoutedCommand") + " match-limit=96"
                + (inspectionHost == null ? "" : " host=Border host-enabled=" + inspectionHost.IsEnabled
                    + " parent-enabled=" + parent.IsEnabled + " target-enabled=" + child.IsEnabled
                    + " before=" + disabledBefore + " during=" + disabledDuring + " after=" + disabledAfter
                    + " ancestry=EXACT window=NOT_CREATED");
        }

        public void Dispose()
        {
            if (!closed) Close();
            parent.CommandBindings.Remove(binding);
            if (inspectionHost != null) inspectionHost.Child = null;
            parent.Children.Remove(child);
            GC.KeepAlive(proxy);
        }
    }

    static void ExpectAuditFailure(Action action)
    {
        bool rejected = false;
        try { action(); }
        catch (InvalidOperationException error)
        {
            if (error.Message != "BUS_DENIAL_FINAL_AUDIT") throw;
            rejected = true;
        }
        Require(rejected, "AUDIT_REJECTION_REQUIRED");
    }

    static void Reject(Action action, string code)
    {
        bool rejected = false;
        try { action(); }
        catch (Failure error)
        {
            if (error.Code != code) throw;
            rejected = true;
        }
        Require(rejected, "REJECTION_REQUIRED");
    }

    static int cases;
    static void Pass(string name)
    {
        Require(++cases <= 19, "CASE_LIMIT");
        Console.WriteLine("OWNED_AVAILABILITY_CASE PASS name=" + name);
    }

    static void Run()
    {
        using (var h = new Harness())
        {
            h.Query(false, false);
            h.Close();
            Console.WriteLine(h.WitnessLine(h.Capture(false)));
        }
        Pass("routed-denial");
        using (var h = new Harness())
        {
            Reject(h.DirectCallback, "OUTSIDE_HANDLER");
            h.Close();
            Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
            h.AuditNegativeState(1, true, true);
        }
        Pass("direct-callback-rejected");
        string[] skipped = { "busy-skip-rejected", "cache-skip-rejected", "absence-skip-rejected" };
        for (int i = 0; i < skipped.Length; i++)
        {
            using (var h = new Harness(i == 0, i == 1, i == 2, Behavior.Availability))
            {
                h.Query(false, false);
                h.Close();
                Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
                h.AuditNegativeState(0, false, false);
            }
            Pass(skipped[i]);
        }
        using (var h = new Harness(false, false, false, Behavior.UnexpectedMember))
        {
            Reject(delegate { h.Query(false, false); }, "CALLBACK_METADATA");
            h.Close();
            Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
            h.AuditNegativeState(1, true, true);
        }
        Pass("unexpected-member-rejected");
        using (var h = new Harness(false, false, false, Behavior.MultipleCalls))
        {
            Reject(delegate { h.Query(false, false); }, "DENIAL_IDENTITY");
            h.Close();
            Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
            h.AuditNegativeState(2, true, false);
        }
        Pass("multiple-calls-rejected");
        using (var h = new Harness())
        {
            h.Query(false, false);
            h.Close();
            h.ExpectUncorrelatedDenial(h.DirectCallback);
            ExpectAuditFailure(delegate { h.Audit(h.Capture(false)); });
            h.AuditNegativeState(2, true, true);
        }
        Pass("late-call-rejected");
        for (int i = 0; i < 2; i++)
        {
            using (var h = new Harness())
            {
                bool wrongTarget = i == 0;
                Reject(delegate { h.Query(wrongTarget, !wrongTarget); }, "EVENT_METADATA");
                h.Close();
                Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
                h.AuditNegativeState(0, false, false);
            }
            Pass(i == 0 ? "wrong-target-rejected" : "wrong-parameter-rejected");
        }
        using (var h = new Harness())
        {
            h.Query(false, false);
            h.Close();
            Reject(delegate { h.Audit(h.Capture(true)); }, "WITNESS");
            h.Audit(h.Capture(false));
        }
        Pass("altered-witness-rejected");
        using (var h = new Harness())
        {
            h.Close();
            Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
            h.AuditNegativeState(0, false, false);
        }
        Pass("missing-query-rejected");
        for (int i = 0; i < 3; i++)
        {
            Behavior selected = i == 0 ? Behavior.SubstituteDenial
                : i == 1 ? Behavior.SwallowDenial : Behavior.WrongTypedMember;
            using (var h = new Harness(false, false, false, selected))
            {
                Reject(delegate { h.Query(false, false); }, i == 1 ? "VALUE_RETURNED" : "DENIAL_IDENTITY");
                h.AuditCaughtDenial(i != 2);
                h.Close();
                Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
                h.AuditNegativeState(1, true, false);
            }
            Pass(i == 0 ? "substituted-denial-rejected"
                : i == 1 ? "swallowed-denial-rejected" : "wrong-typed-member-rejected");
        }
        for (int i = 0; i < 2; i++)
        {
            using (var h = new Harness(false, false, false,
                i == 0 ? Behavior.AlternateHandler : Behavior.WrapperBypass))
            {
                Reject(delegate { h.Query(false, false); }, "DENIAL_CALLER");
                h.AuditWithheldCaller();
                h.Close();
                Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
                h.AuditNegativeState(1, true, false);
            }
            Pass(i == 0 ? "alternate-handler-rejected" : "wrapper-bypass-rejected");
        }
        using (var h = new Harness(false, false, false, Behavior.Availability, true))
        {
            h.Query(false, false);
            h.Close();
            Console.WriteLine(h.WitnessLine(h.Capture(false)));
        }
        Pass("inherited-command-routed-denial");
        using (var h = new Harness(false, false, false, Behavior.DeepFrames))
        {
            Reject(delegate { h.Query(false, false); }, "DENIAL_CALLER");
            h.AuditCaughtDenial(true);
            h.AuditMatchLimit();
            h.Close();
            Reject(delegate { h.Audit(h.Capture(false)); }, "WITNESS");
            h.AuditNegativeState(1, true, false);
        }
        Pass("deep-stack-rejected");
        Require(cases == 19, "CASE_COUNT");
    }

    static void RunDisabledHost()
    {
        using (var h = new Harness(false, false, false, Behavior.Availability, true, true))
        {
            h.Query(false, false);
            h.Close();
            Console.WriteLine(h.WitnessLine(h.Capture(false)));
        }
        Console.WriteLine("OWNED_DISABLED_AVAILABILITY_CASE PASS name=inherited-command-disabled-host-denial");
        using (var h = new Harness(false, false, false, Behavior.Availability, true, true))
        {
            h.inspectionHost.Child = null;
            Reject(delegate { h.Query(false, false); }, "DISABLED_ANCESTRY");
            h.inspectionHost.Child = h.parent;
            h.Close();
            h.AuditDisabledPreflightRejection();
        }
        Console.WriteLine("OWNED_DISABLED_AVAILABILITY_CASE PASS name=detached-disabled-host-rejected");
        using (var h = new Harness(false, false, false, Behavior.Availability, true, true))
        {
            h.inspectionHost.ClearValue(UIElement.IsEnabledProperty);
            Reject(delegate { h.Query(false, false); }, "DISABLED_STATE");
            h.inspectionHost.IsEnabled = false;
            h.Close();
            h.AuditDisabledPreflightRejection();
        }
        Console.WriteLine("OWNED_DISABLED_AVAILABILITY_CASE PASS name=missing-disabled-property-rejected");
        Console.WriteLine("OWNED_DISABLED_AVAILABILITY_SUITE PASS cases=3 host=Border effective-disabled=CHECKED ancestry=CHECKED stages=BEFORE_DURING_AFTER original-runtime=NOT_RUN window=NOT_CREATED execution=NOT_CALLED");
    }

#if OWNED_PRESENT_TREE_TEST
    sealed class PresentMain : Grid { }
    sealed class PresentView : Grid
    {
        // Metadata only: the observer must never read this value or initialize the type.
        public static readonly OwnedBindingCommand CmdSwitchGroup = null;
    }
    sealed class OwnedBindingCommand : RoutedUICommand
    {
        internal OwnedBindingCommand(string name, Type owner) : base(String.Empty, name, owner) { }
    }
    sealed class PresentOther : Grid { }
    sealed class PresentDerivedTree : TreeView { }

    sealed class PresentFixture
    {
        internal readonly PresentMain Main = new PresentMain();
        internal readonly PresentView View = new PresentView();
        internal readonly TreeView Tree = new TreeView { Name = "treeViewGroups" };
        internal PresentFixture(int extra)
        {
            Require(extra >= 0 && extra <= 64, "PRESENT_FIXTURE_BOUND");
            Main.Children.Add(View);
            Grid parent = View;
            for (int i = 0; i < extra; i++)
            {
                var next = new Grid(); parent.Children.Add(next); parent = next;
            }
            parent.Children.Add(Tree);
            Require(!Main.IsVisible && !View.IsVisible && !Tree.IsVisible, "PRESENT_FIXTURE_UNSHOWN");
        }
        internal ReferenceDcaPresentTree Observer()
        {
            return ReferenceDcaPresentTree.ForOwned(Main, typeof(PresentMain).Module,
                typeof(PresentMain), typeof(PresentView));
        }
        internal void Observe(ReferenceDcaPresentTree observer)
        {
            observer.Observe(Main, Main.IsVisible);
            observer.Observe(View, View.IsVisible);
            observer.Observe(Tree, Tree.IsVisible);
        }
    }

    sealed class PresentReentrantVisual : FrameworkElement
    {
        readonly DrawingVisual child = new DrawingVisual();
        internal Action OnCount, OnChild;
        internal PresentReentrantVisual() { AddVisualChild(child); }
        protected override int VisualChildrenCount
        {
            get { var action = OnCount; OnCount = null; if (action != null) action(); return 1; }
        }
        protected override Visual GetVisualChild(int index)
        {
            Require(index == 0, "LATER_CHILD_INDEX");
            var action = OnChild; OnChild = null; if (action != null) action(); return child;
        }
    }

    static void RunLaterReentrancy()
    {
        for (int mode = 0; mode < 6; mode++)
        {
            var fixture = new PresentFixture(0);
            var host = new Border { Child = fixture.Main, IsEnabled = false };
            var hook = new PresentReentrantVisual(); fixture.Main.Children.Add(hook);
            var opportunity = new ReferenceDcaTreeOpportunity(); opportunity.Arm();
            Require(opportunity.Take(), "LATER_REENTRY_TAKE");
            Func<bool> continuation = delegate { return opportunity.Current()
                && Object.ReferenceEquals(host.Child, fixture.Main) && fixture.Main.Visibility == Visibility.Visible; };
            int records = 0;
            Action action = delegate {
                if (mode == 0 || mode == 1 || mode == 4) opportunity.Cancel();
                if (mode == 2) host.Child = null;
                if (mode == 3) fixture.Main.Visibility = Visibility.Collapsed;
                if (mode == 4 || mode == 5) throw new InvalidOperationException("OWNED_ENUMERATION");
            };
            if (mode == 1 || mode == 3) hook.OnChild = action; else hook.OnCount = action;
            bool threw = false;
            try { ReferenceDcaLaterTree.Observe(fixture.Main, fixture.Observer(), continuation,
                delegate(string receipt) { records++; }); }
            catch (InvalidOperationException error) { Require(error.Message == "OWNED_ENUMERATION", "LATER_REENTRY_ERROR"); threw = true; }
            Require(records == 0 && threw == (mode == 5), "LATER_REENTRY_SUPPRESSION");
            opportunity.Cancel(); host.Child = null;
        }
        Console.WriteLine("OWNED_LATER_REENTRANCY PASS cases=6 cancellation-detach-hide=SUPPRESSED active-error=RETHROWN original-runtime=NOT_RUN");
    }

    // Uses the scanner's retained objects. Visibility admission is simulated on an unshown tree.
    sealed class RetainedQueryHarness : IDisposable
    {
        internal readonly PresentFixture Fixture = new PresentFixture(0);
        internal readonly Border Host;
        internal readonly OwnedBindingCommand Command = new OwnedBindingCommand("CmdSwitchGroup", typeof(OwnedBindingCommand));
        internal readonly ReferenceDcaPresentTree Observer;
        internal readonly ReferenceDcaRetainedQuery Query;
        internal readonly OfflineHostContextProxy Proxy;
        readonly OwnedSdkRoot sdk;
        readonly OwnedSdkDevice device = new OwnedSdkDevice();
        readonly int mode;
        internal bool Alive = true;
        internal int Handlers, Records, Executed;
        internal RetainedQueryHarness(int mode)
        {
            this.mode=mode;Host=new Border{Child=Fixture.Main,IsEnabled=false};
            var contract=typeof(IHostBusContextFixture);
            var method=contract.GetMethod("IsConnectionAvailable",new Type[]{typeof(HostDeviceFixture)});
            Proxy=new OfflineHostContextProxy(contract,method,typeof(HostDeviceFixture),new MethodInfo[]{
                typeof(OwnedSdkRoot).GetMethod("IsConnectionAvailable",BindingFlags.NonPublic|BindingFlags.Instance),
                typeof(RetainedQueryHarness).GetMethod("Handler",BindingFlags.NonPublic|BindingFlags.Instance),
                typeof(ReferenceDcaRetainedQuery).GetMethod("Run",BindingFlags.NonPublic|BindingFlags.Instance)},
                delegate(string line){Records++;});
            Proxy.State.Begin();sdk=new OwnedSdkRoot((IHostBusContextFixture)Proxy.GetTransparentProxy(),device,Behavior.Availability);
            var binding=new CommandBinding(Command);
            // Keep WPF's default Executed-handler fallback out of this owned availability test.
            binding.PreviewCanExecute+=delegate{};
            if(mode==11)binding.CanExecute+=AlternateHandler;else binding.CanExecute+=Handler;
            if(mode==16)binding.PreviewCanExecute+=delegate(object sender,CanExecuteRoutedEventArgs e){e.Handled=true;e.CanExecute=false;};
            binding.PreviewExecuted+=delegate{Executed++;};binding.Executed+=delegate{Executed++;};
            Fixture.View.CommandBindings.Add(binding);
            if(mode==21)Fixture.View.AddHandler(CommandManager.PreviewCanExecuteEvent,
                new CanExecuteRoutedEventHandler(delegate(object sender,CanExecuteRoutedEventArgs e){e.Source=Host;}),true);
            if(mode==20)Fixture.View.CommandBindings.Add(new CommandBinding(Command));
            Observer=Fixture.Observer();Observer.OwnedBindingIdentity(typeof(OwnedBindingCommand),typeof(PresentView).GetField("CmdSwitchGroup"));
            Observer.Observe(Fixture.Main,true);Observer.Observe(Fixture.View,true);Observer.Observe(Fixture.Tree,true);
            if(mode!=19)Observer.BindingSuffix(false,delegate{return Alive;});
            Query=Observer.PrepareOwnedQuery(delegate{return Alive;});
        }
        [MethodImpl(MethodImplOptions.NoInlining)]
        void Handler(object sender,CanExecuteRoutedEventArgs e)
        {
            Handlers++;
            Require(Object.ReferenceEquals(sender,Fixture.View)&&Object.ReferenceEquals(e.Command,Command)
                &&Object.ReferenceEquals(e.OriginalSource,Fixture.Tree)&&e.Parameter==null,"RETAINED_HANDLER_INPUT");
            if(mode==3||mode==4){e.CanExecute=mode==4;return;}
            if(mode==14)Alive=false;
            if(mode==15)Require(Query.Run(null)=="INCONCLUSIVE","RETAINED_REENTRY");
            if(mode==17){Fixture.View.CommandBindings.Clear();Fixture.View.CommandBindings.Add(new CommandBinding(Command));}
            try{e.CanExecute=sdk.IsConnectionAvailable(device);}
            catch(NotSupportedException error){
                if(mode==10)throw new NotSupportedException(error.Message);
                if(mode==12){e.CanExecute=false;return;}throw;
            }
        }
        [MethodImpl(MethodImplOptions.NoInlining)]
        void AlternateHandler(object sender,CanExecuteRoutedEventArgs e)
        {Handlers++;e.CanExecute=sdk.IsConnectionAvailable(device);}
        internal bool Attribute(Exception denial)
        {return Handlers==1&&Records==1&&Proxy.MatchesDenial(denial)&&Proxy.MatchesCallers;}
        public void Dispose(){Alive=false;Proxy.State.Close();Proxy.State.Verify(Records,true);GC.KeepAlive(Host);}
    }

    static void RunRetainedQuery()
    {
        for(int mode=0;mode<23;mode++)using(var h=new RetainedQueryHarness(mode)){
            if(mode==19||mode==20){Require(h.Query==null&&h.Records==0,"RETAINED_NO_CANDIDATE");continue;}
            Require(h.Query!=null&&h.Observer.PrepareOwnedQuery(delegate{return true;})==null,"RETAINED_PREPARE_ONCE");
            if(mode==5){h.Fixture.View.CommandBindings.Clear();h.Fixture.View.CommandBindings.Add(new CommandBinding(h.Command));}
            if(mode==6)h.Host.Child=null;
            if(mode==7)h.Host.IsEnabled=true;
            if(mode==8)h.Fixture.View.CommandBindings[0].Command=new OwnedBindingCommand("CmdSwitchGroup",typeof(OwnedBindingCommand));
            Func<Exception,bool> attribute=h.Attribute;
            if(mode==1)attribute=delegate{return false;};
            if(mode==2)attribute=null;
            if(mode==18)attribute=delegate{throw new InvalidOperationException("OWNED_ATTRIBUTION");};
            if(mode==22)attribute=delegate(Exception denial){h.Alive=false;return h.Attribute(denial);};
            string result=null;
            if(mode==13){var worker=new Thread(delegate(){result=h.Query.Run(attribute);});worker.Start();worker.Join();}
            else result=h.Query.Run(attribute);
            bool credited=mode==0||mode==9;
            Require(result==(credited?"ATTRIBUTED_DENIAL":"INCONCLUSIVE"),"RETAINED_OUTCOME_"+mode);
            bool skipped=mode>=5&&mode<=8||mode==13;
            Require(h.Query.Calls==(skipped?0:1)&&h.Executed==0,"RETAINED_CALLS_"+mode);
            if(credited)Require(h.Query.Events==3&&!h.Query.Returned&&h.Records==1,"RETAINED_WITNESS");
            if(mode==9)Require(h.Query.Run(attribute)=="INCONCLUSIVE"&&h.Query.Calls==1&&h.Records==1,"RETAINED_ONCE");
            if(mode==0)Console.WriteLine("OWNED_RETAINED_QUERY_WITNESS calls=1 events=view-preview,tree-preview,tree-bubble target=RETAINED parameter=NULL denial=ATTRIBUTED execution=NOT_CALLED visibility=SIMULATED");
        }
        Console.WriteLine("OWNED_RETAINED_QUERY_SUITE PASS cases=23 missing-false-attribution=INCONCLUSIVE stale-duplicate-reentry=REFUSED original-runtime=NOT_RUN");
    }

    static int presentCases;
    static void RunPresentBinding()
    {
        const string candidate = " group-binding=1,1,NAME_OWNER_CANDIDATE field=UNKNOWN";
        for (int mode = 0; mode < 25; mode++)
        {
            var f = new PresentFixture(0);
            var host = new Border { Child = f.Main, IsEnabled = false };
            var command = new OwnedBindingCommand("CmdSwitchGroup", typeof(OwnedBindingCommand));
            f.View.CommandBindings.Add(new CommandBinding(command));
            string expected = candidate;
            if (mode == 1) { f.View.CommandBindings.Clear(); expected = " group-binding=0,0,NAME_ABSENT field=UNKNOWN"; }
            if (mode == 2) { f.View.CommandBindings.Add(new CommandBinding(command)); expected = " group-binding=2,2,AMBIGUOUS field=UNKNOWN"; }
            if (mode == 3) { f.View.CommandBindings[0].Command = new RoutedUICommand(String.Empty, "CmdSwitchGroup", typeof(PresentView)); expected = " group-binding=1,0,TYPE_MISMATCH field=UNKNOWN"; }
            if (mode == 4) { f.View.CommandBindings[0].Command = new OwnedBindingCommand("Other", typeof(OwnedBindingCommand)); expected = " group-binding=1,0,NAME_ABSENT field=UNKNOWN"; }
            if (mode == 5) { f.View.CommandBindings[0].Command = new OwnedBindingCommand("CmdSwitchGroup", typeof(PresentMain)); expected = " group-binding=1,0,OWNER_MISMATCH field=UNKNOWN"; }
            // The declaring view is not the command owner in the original factory.
            if (mode == 22) { f.View.CommandBindings[0].Command = new OwnedBindingCommand("CmdSwitchGroup", typeof(PresentView)); expected = " group-binding=1,0,OWNER_MISMATCH field=UNKNOWN"; }
            if (mode == 12) { for (int i = 0; i < 128; i++) f.View.CommandBindings.Add(new CommandBinding(command)); expected = " group-binding=128,0,LIMIT field=UNKNOWN"; }
            var observer = f.Observer();
            observer.OwnedBindingIdentity(typeof(OwnedBindingCommand), mode == 15 ? null
                : typeof(PresentView).GetField("CmdSwitchGroup", BindingFlags.Public | BindingFlags.Static));
            // The fixture simulates visibility admission; all controls remain unshown.
            observer.Observe(f.Main, true); observer.Observe(f.View, true); observer.Observe(f.Tree, true);
            if (mode == 6) host.IsEnabled = true;
            if (mode == 7) host.Child = null;
            if (mode == 8) f.Main.Children.Remove(f.View);
            if (mode == 9) f.View.Children.Remove(f.Tree);
            if (mode == 11) { var other = new PresentView(); f.Main.Children.Add(other); observer.Observe(other, true); }
            if (mode == 15) expected = " group-binding=1,1,FIELD_UNQUALIFIED field=UNKNOWN";
            if (mode == 16) f.View.Visibility = Visibility.Hidden;
            if (mode == 17) { var other = new PresentView(); f.View.Children.Remove(f.Tree); f.View.Children.Add(other); other.Children.Add(f.Tree); }
            int checks = 0;
            Func<bool> continuation = delegate {
                checks++;
                if (mode == 23 && checks == 8)
                {
                    f.View.CommandBindings.Clear();
                    f.View.CommandBindings.Add(new CommandBinding(command));
                }
                if (mode == 21 && checks == 8) host.IsEnabled = true;
                if ((mode == 18 && checks == 5) || (mode == 19 && checks == 8)) f.View.CommandBindings[0].Command = new OwnedBindingCommand("CmdSwitchGroup", typeof(OwnedBindingCommand));
                return mode != 13 && (mode != 14 || checks < 3);
            };
            if (mode >= 6 && mode <= 11 || mode == 13 || mode == 14 || (mode >= 16 && mode <= 19) || mode == 21 || mode == 23) expected = String.Empty;
            string actual = observer.BindingSuffix(mode == 10, continuation);
            Require(actual == expected, "PRESENT_BINDING_CASE_" + mode);
            if (mode == 24)
            {
                Require(observer.BindingsCurrent(), "PRESENT_BINDING_BEFORE_REPLACEMENT");
                f.View.CommandBindings.Clear();
                f.View.CommandBindings.Add(new CommandBinding(command));
                Require(!observer.BindingsCurrent(), "PRESENT_BINDING_REPLACED_SAME_COMMAND");
            }
            if (mode == 20)
            {
                Require(observer.BindingsCurrent(), "PRESENT_BINDING_INITIAL");
                f.View.CommandBindings[0].Command = new OwnedBindingCommand("CmdSwitchGroup", typeof(OwnedBindingCommand));
                Require(!observer.BindingsCurrent(), "PRESENT_BINDING_CHANGED_BEFORE_RECORD");
            }
            Require(!f.Main.IsVisible && !f.View.IsVisible && !f.Tree.IsVisible, "PRESENT_BINDING_UNSHOWN");
            if (mode == 0) Console.WriteLine("OWNED_PRESENT_BINDING_WITNESS" + actual
                + " visibility=SIMULATED static-field=NOT_READ handler=UNKNOWN route=NOT_QUERIED");
            GC.KeepAlive(host);
        }
        Console.WriteLine("OWNED_PRESENT_BINDING_SUITE PASS cases=25 absent-duplicate-type-name-owner=CHECKED enabled-detached-partial-lifetime=CHECKED wrong-instance=CANDIDATE_ONLY original-runtime=NOT_RUN");
    }

    static void PresentCase(ReferenceDcaPresentTree observer, bool limited, string expected)
    {
        Require(observer.Suffix(limited) == " group-tree=" + expected, "PRESENT_TREE_RESULT");
        Require(++presentCases <= 17, "PRESENT_TREE_CASE_LIMIT");
    }

    static void RunPresentTree()
    {
        var f = new PresentFixture(0);
        var observer = f.Observer(); f.Observe(observer);
        PresentCase(observer, false, "1,1,HIDDEN_CANDIDATE");
        PresentCase(observer, true, "1,1,HIDDEN_CANDIDATE_PARTIAL");

        f.Tree.Name = "treeviewGroups";
        observer = f.Observer(); f.Observe(observer);
        PresentCase(observer, false, "1,0,UNOBSERVED");
        f.Tree.Name = "treeViewGroups";
        var derived = new PresentDerivedTree { Name = "treeViewGroups" };
        f.View.Children.Add(derived);
        observer = f.Observer(); observer.Observe(f.View, f.View.IsVisible); observer.Observe(derived, derived.IsVisible);
        PresentCase(observer, false, "1,0,UNOBSERVED");

        f = new PresentFixture(0); f.View.Children.Remove(f.Tree); f.Main.Children.Add(f.Tree);
        observer = f.Observer(); observer.Observe(f.Tree, f.Tree.IsVisible);
        PresentCase(observer, false, "0,0,UNOBSERVED");
        f = new PresentFixture(0);
        var foreign = new PresentMain(); f.Main.Children.Remove(f.View); foreign.Children.Add(f.View);
        observer = f.Observer(); f.Observe(observer);
        PresentCase(observer, false, "0,0,UNOBSERVED");

        f = new PresentFixture(0);
        observer = ReferenceDcaPresentTree.ForOwned(f.Main, typeof(string).Module,
            typeof(PresentMain), typeof(PresentView)); f.Observe(observer);
        PresentCase(observer, false, "0,0,UNQUALIFIED");
        observer = ReferenceDcaPresentTree.ForOwned(f.Main, typeof(PresentMain).Module,
            typeof(PresentOther), typeof(PresentView)); f.Observe(observer);
        PresentCase(observer, false, "0,0,UNQUALIFIED");
        observer = ReferenceDcaPresentTree.ForOwned(f.Main, typeof(PresentMain).Module,
            typeof(PresentMain), typeof(PresentOther)); f.Observe(observer);
        PresentCase(observer, false, "0,0,UNOBSERVED");

        var secondView = new PresentView(); f.Main.Children.Add(secondView);
        observer = f.Observer(); f.Observe(observer); observer.Observe(secondView, secondView.IsVisible);
        PresentCase(observer, false, "2,1,AMBIGUOUS");
        f.Main.Children.Remove(secondView);
        var secondTree = new TreeView { Name = "treeViewGroups" }; f.View.Children.Add(secondTree);
        observer = f.Observer(); f.Observe(observer); observer.Observe(secondTree, secondTree.IsVisible);
        PresentCase(observer, false, "1,2,AMBIGUOUS");

        f = new PresentFixture(62); observer = f.Observer(); f.Observe(observer);
        PresentCase(observer, false, "1,1,HIDDEN_CANDIDATE");
        f = new PresentFixture(63); observer = f.Observer(); f.Observe(observer);
        PresentCase(observer, false, "1,0,UNOBSERVED_PARTIAL");

        f = new PresentFixture(0);
        var stray = new TreeView { Name = "treeViewGroups" }; f.Main.Children.Add(stray);
        observer = f.Observer(); observer.Observe(stray, stray.IsVisible); f.Observe(observer);
        PresentCase(observer, false, "1,1,HIDDEN_CANDIDATE");
        observer = new ReferenceDcaPresentTree(f.Main, typeof(PresentMain).Module); f.Observe(observer);
        PresentCase(observer, false, "0,0,UNQUALIFIED");

        var unobservedView = new PresentView();
        var unobservedTree = new TreeView { Name = "treeViewGroups" };
        f.Main.Children.Add(unobservedView); unobservedView.Children.Add(unobservedTree);
        observer = f.Observer(); observer.Observe(f.View, f.View.IsVisible);
        observer.Observe(unobservedTree, unobservedTree.IsVisible);
        PresentCase(observer, false, "1,0,UNOBSERVED");

        f.Main.Children.Remove(unobservedView); f.View.Children.Add(unobservedView);
        observer = f.Observer(); observer.Observe(f.View, f.View.IsVisible);
        observer.Observe(unobservedTree, unobservedTree.IsVisible);
        PresentCase(observer, false, "1,0,UNOBSERVED");
        var delayed = new PresentFixture(0); delayed.Main.Children.Remove(delayed.View);
        int nodes; bool truncated;
        var before = delayed.Observer();
        ReferenceDcaLaterTree.Scan(delayed.Main, before, delegate { return true; }, out nodes, out truncated);
        Require(nodes == 1 && !truncated && before.Suffix(false) == " group-tree=0,0,UNOBSERVED", "LATER_TREE_BEFORE");
        var opportunity = new ReferenceDcaTreeOpportunity(); opportunity.Arm();
        delayed.Main.Children.Add(delayed.View);
        Require(opportunity.Take(), "LATER_TREE_OPPORTUNITY");
        var after = delayed.Observer();
        ReferenceDcaLaterTree.Scan(delayed.Main, after, delegate { return true; }, out nodes, out truncated);
        Require(nodes == 3 && !truncated && after.Suffix(false) == " group-tree=1,1,HIDDEN_CANDIDATE"
            && !opportunity.Take(), "LATER_TREE_INSERTION_ONCE");
        opportunity = new ReferenceDcaTreeOpportunity(); opportunity.Arm(); opportunity.Cancel();
        Require(!opportunity.Take(), "LATER_TREE_CANCELLED");
        delayed = new PresentFixture(63); after = delayed.Observer();
        ReferenceDcaLaterTree.Scan(delayed.Main, after, delegate { return true; }, out nodes, out truncated);
        Require(truncated && nodes <= 8192 && after.Suffix(truncated).EndsWith("_PARTIAL", StringComparison.Ordinal),
            "LATER_TREE_DEPTH");
        delayed = new PresentFixture(0);
        for (int i = 0; i < 8193; i++) delayed.Main.Children.Add(new Grid());
        after = delayed.Observer(); ReferenceDcaLaterTree.Scan(delayed.Main, after, delegate { return true; }, out nodes, out truncated);
        Require(truncated && nodes == 1, "LATER_TREE_PENDING");
        Console.WriteLine("OWNED_LATER_TREE_SUITE PASS cases=5 insertion=OWNED_UNSHOWN once=True cancellation=True bounds=True original-runtime=NOT_RUN");
        RunLaterReentrancy();
        Require(presentCases == 17, "PRESENT_TREE_CASE_COUNT");
        Console.WriteLine("OWNED_PRESENT_TREE_SUITE PASS cases=" + presentCases
            + " real-tree=UNSHOWN visibility=HIDDEN navigation=NOT_CALLED original-runtime=NOT_RUN");
    }
#endif

    [STAThread]
    internal static int Main()
    {
        try
        {
            Require(Environment.GetCommandLineArgs().Length == 1, "ARGUMENTS");
            Require(Environment.OSVersion.Platform == PlatformID.Win32NT && IntPtr.Size == 8,
                "WINDOWS_X64_REQUIRED");
            Require(Thread.CurrentThread.GetApartmentState() == ApartmentState.STA, "STA_REQUIRED");
            Run();
            RunDisabledHost();
#if OWNED_PRESENT_TREE_TEST
            RunPresentTree();
            RunPresentBinding();
            RunRetainedQuery();
#endif
            Console.WriteLine("OWNED_AVAILABILITY_SUITE PASS cases=" + cases
                + " original-runtime=NOT_RUN window=NOT_CREATED execution=NOT_CALLED");
            return 0;
        }
        catch (Failure error)
        {
            Console.Error.WriteLine("OWNED_AVAILABILITY_FAILURE code=" + error.Code);
            return 2;
        }
        catch (Exception)
        {
            Console.Error.WriteLine("OWNED_AVAILABILITY_FAILURE code=UNEXPECTED");
            return 3;
        }
    }
}
