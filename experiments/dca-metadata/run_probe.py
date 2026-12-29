#!/usr/bin/env python3
"""Task-140 macOS research harness; not a general sandbox or production parser.

Requires the provisioned PowerShell 7.6.7 and the selected private inputs.
The parent reads filesystem attributes only; vendor bytes reach only the restricted
child. The exact deny-default policy must pass owned write/network negative probes
before metadata reading. A failed nested sandbox blocks this route; do not relax it.
Raw output is private. --output must be a new basename inside the private stage.
"""

import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import selectors
import signal
import stat
import subprocess
import sys
import tempfile
import time

PROFILE = "(version 1)(deny default)(allow file-read*)(allow process*)(allow sysctl-read)(allow mach-lookup)"
LIMIT = 2 * 1024 * 1024
DEADLINE = 30.0
EXPERIMENTS = (
    "reference-map",
    "member-map",
    "entrypoint-map",
    "project-context",
    "project-construction",
    "project-services",
    "project-providers",
    "project-constructors",
    "project-id",
    "project-undo-manager",
    "project-undo-store-provider",
    "project-stream-store",
    "project-collection",
    "project-context-parent",
    "sdk-static-factories",
    "project-online-catalog-references",
    "project-trace-encryptor",
    "project-trace-encryptor-construction",
    "project-trace-encryptor-parameter",
    "group-availability",
    "group-query",
    "view-selection",
    "dialog-startup",
    "sdk-address",
)
PINS = (
    ("MDT-DaliDcaPlus.dll", 452608, "4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d"),
    ("Knx.Ets.Sdk.AddIns.AddInViews.dll", 72704, "5a59b733cbbecb8afe67f54e3b354045a61e092470a13129971f4f99e0b6d87d"),
    ("Knx.Ets.Sdk.dll", 6979024, "7d28a8d549dd25b08fe798b8e0ee072eb5d5916713808f7ceffa1c35eaf7d989"),
)
GROUP_IDENTITY = "MDT-DaliDcaPlus, Version=4.0.0.0, Culture=neutral, PublicKeyToken=1a3211b0275a5581"
OBJECT_MODEL_PIN = ("Knx.Ets.ObjectModel.dll", 14204880, "73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a")
OBJECT_MODEL_IDENTITY = "Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_ID_PIN = ("Knx.Ets.Ids.dll", 318928, "43b41d5e3a1eda83079c7f96d34ab94daa3d8823ce291efc262bd340d6c7d877")
PROJECT_ID_IDENTITY = "Knx.Ets.Ids, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_UNDO_MANAGER_PIN = ("Knx.Ets.ObjectModel.dll", 14204880, "73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a")
PROJECT_UNDO_MANAGER_IDENTITY = "Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_UNDO_STORE_PROVIDER_PIN = ("Knx.Ets.ObjectModel.dll", 14204880, "73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a")
PROJECT_UNDO_STORE_PROVIDER_IDENTITY = "Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_STREAM_STORE_PIN = ("Knx.Ets.ObjectModel.dll", 14204880, "73ffaaa97640a4207819c182101d23d3da73d4c983056f5bca5881c0f02eda8a")
PROJECT_ONLINE_CATALOG_REFERENCES_PIN = OBJECT_MODEL_PIN
PROJECT_ONLINE_CATALOG_REFERENCES_IDENTITY = OBJECT_MODEL_IDENTITY
PROJECT_ONLINE_CATALOG_REFERENCE = "Knx.Ets.OnlineCatalog.Download, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_COLLECTION_PIN = OBJECT_MODEL_PIN
PROJECT_COLLECTION_IDENTITY = OBJECT_MODEL_IDENTITY
SDK_STATIC_FACTORIES_PIN = ("Knx.Ets.Sdk.dll", 6979024, "7d28a8d549dd25b08fe798b8e0ee072eb5d5916713808f7ceffa1c35eaf7d989")
SDK_STATIC_FACTORIES_IDENTITY = "Knx.Ets.Sdk, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
SDK_STATIC_FACTORY_TARGETS = ["Knx.Ets.Sdk.Project.Project", "Knx.Ets.Sdk.Root", "Knx.Ets.Sdk.Project.ProjectCollection"]
PROJECT_CONTEXT_PARENT_PIN = OBJECT_MODEL_PIN
PROJECT_CONTEXT_PARENT_IDENTITY = OBJECT_MODEL_IDENTITY
PROJECT_STREAM_STORE_IDENTITY = "Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROJECT_TRACE_ENCRYPTOR_PIN = ("Knx.Ets.Common.dll", 503248, "4d4fcd3b0aed672979aa45b4642a5af772e6dcf0b0388062a96d8ee992f86ecd")
PROJECT_TRACE_ENCRYPTOR_IDENTITY = "Knx.Ets.Common, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
PROBE_COMMAND = r"""
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAPROBE_RUNTIME' }
$writeDenied = $false
try { [IO.File]::WriteAllText($env:DCAMETA_WRITE_PROBE, 'owned denial probe') }
catch [UnauthorizedAccessException] { $writeDenied = $true }
$networkDenied = $false
$socket = [Net.Sockets.Socket]::new([Net.Sockets.AddressFamily]::InterNetwork, [Net.Sockets.SocketType]::Stream, [Net.Sockets.ProtocolType]::Tcp)
try { $socket.Connect([Net.IPAddress]::Loopback, 9) }
catch [Net.Sockets.SocketException] { $networkDenied = $_.Exception.SocketErrorCode -eq [Net.Sockets.SocketError]::AccessDenied }
finally { $socket.Dispose() }
if (-not ($writeDenied -and $networkDenied)) { throw 'DCAPROBE_RESTRICTION' }
[ordered]@{powershell_version='7.6.7'; write_denied=$writeDenied; network_denied=$networkDenied} | ConvertTo-Json -Compress
"""
METADATA_COMMAND = r"""
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAPROBE_RUNTIME' }
$pins = @($env:DCAMETA_INPUTS_JSON | ConvertFrom-Json)
if ($pins.Count -ne 3) { throw 'DCAPROBE_INPUT_COUNT' }
foreach ($pin in $pins) { if ([IO.FileInfo]::new($pin.path).Length -ne $pin.bytes) { throw 'DCAPROBE_INPUT_SIZE' } }
& $env:DCAMETA_WORKER -DcaPath $pins[0].path -DcaSha256 $pins[0].sha256 -ReferencePath @($pins[1].path,$pins[2].path) -ReferenceSha256 @($pins[1].sha256,$pins[2].sha256)
"""
PROJECT_COMMAND = METADATA_COMMAND.rstrip() + " -ProjectContext\n"
CONSTRUCTION_COMMAND = r"""
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAPROBE_RUNTIME' }
$pins = @($env:DCAMETA_INPUTS_JSON | ConvertFrom-Json)
if ($pins.Count -ne 4) { throw 'DCAPROBE_INPUT_COUNT' }
foreach ($pin in $pins) { if ([IO.FileInfo]::new($pin.path).Length -ne $pin.bytes) { throw 'DCAPROBE_INPUT_SIZE' } }
& $env:DCAMETA_WORKER -DcaPath $pins[0].path -DcaSha256 $pins[0].sha256 -ReferencePath @($pins[1].path,$pins[2].path,$pins[3].path) -ReferenceSha256 @($pins[1].sha256,$pins[2].sha256,$pins[3].sha256) -ProjectConstruction
"""
SERVICES_COMMAND = CONSTRUCTION_COMMAND.replace(" -ProjectConstruction\n", " -ProjectServices\n")
PROVIDERS_COMMAND = CONSTRUCTION_COMMAND.replace(" -ProjectConstruction\n", " -ProjectProviders\n")
CONSTRUCTORS_COMMAND = CONSTRUCTION_COMMAND.replace(" -ProjectConstruction\n", " -ProjectConstructors\n")
PROJECT_ID_COMMAND = r"""
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAPROBE_RUNTIME' }
$pins = @($env:DCAMETA_INPUTS_JSON | ConvertFrom-Json)
if ($pins.Count -ne 1) { throw 'DCAPROBE_INPUT_COUNT' }
if ([IO.FileInfo]::new($pins[0].path).Length -ne $pins[0].bytes) { throw 'DCAPROBE_INPUT_SIZE' }
& $env:DCAMETA_WORKER -InputPath $pins[0].path -InputSha256 $pins[0].sha256
"""

SDK_ADDRESS_COMMAND = r"""
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
if ($PSVersionTable.PSVersion.ToString() -ne '7.6.7') { throw 'DCAPROBE_RUNTIME' }
$pins = @($env:DCAMETA_INPUTS_JSON | ConvertFrom-Json)
if ($pins.Count -ne 2) { throw 'DCAPROBE_INPUT_COUNT' }
foreach ($pin in $pins) { if ([IO.FileInfo]::new($pin.path).Length -ne $pin.bytes) { throw 'DCAPROBE_INPUT_SIZE' } }
& $env:DCAMETA_WORKER -InputPath @($pins[0].path,$pins[1].path) -InputSha256 @($pins[0].sha256,$pins[1].sha256)
"""
SDK_ADDRESS_REPORT_SHA256 = "12268cabbb438bc64038a1cb261e61e49f86e8a105807e1b4dcbec7d5b5ff750"

SDK_ADDRESS_ERRORS = frozenset({
    "INPUT_HASH_ARGUMENT", "LOCAL_PATH", "INPUT_FILE", "INPUT_SIZE", "INPUT_HASH",
    "STRING_LIMIT", "SIGNATURE_LIMIT", "TYPE_DEPTH", "TYPE_SCOPE", "TYPE_KIND",
    "FUNCTION_POINTER", "SIGNATURE_SHAPE", "MEMBER_KIND", "IL_LIMIT",
    "INSTRUCTION_LIMIT", "IL_TRUNCATED", "OPCODE", "SWITCH_LIMIT", "OPERAND",
    "RELATIONSHIP_LIMIT", "PARAMETER_AMBIGUITY", "EXCEPTION_LIMIT", "TYPE_IDENTITY",
    "GETTER_AMBIGUITY", "INPUT_IDENTITY", "METHOD_IDENTITY", "INPUT_COUNT",
    "MANAGED_IMAGE", "ROW_LIMIT", "OUTPUT_LIMIT", "RUNTIME", "IO_OR_METADATA", "HARDWARE_BACKING",
})

SDK_ADDRESS_LIMITATIONS = [
    "Only selected declarations and direct member relationships are inspected.",
    "Call order, argument forwarding, address values and runtime results are not established.",
    "No original execution, device address assignment, UI query or isolation result is established.",
]


class ProbeError(Exception):
    """Static, path-free failure code suitable for public logs."""


def kill_group(process):
    """Only the process group created by this invocation is signaled."""
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait(timeout=2)


def bounded_child(argv, env, *, timeout=DEADLINE, limit=LIMIT):
    """No shell; total stdout+stderr is bounded, including descendants' pipes."""
    process = subprocess.Popen(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, env=env, start_new_session=True)
    output = {"stdout": bytearray(), "stderr": bytearray()}
    used = 0
    end = time.monotonic() + timeout
    try:
        with selectors.DefaultSelector() as selector:
            for stream, name in ((process.stdout, "stdout"), (process.stderr, "stderr")):
                os.set_blocking(stream.fileno(), False)
                selector.register(stream, selectors.EVENT_READ, name)
            while selector.get_map():
                remaining = end - time.monotonic()
                if remaining <= 0:
                    raise ProbeError("DCAPROBE_TIMEOUT")
                for key, _ in selector.select(min(remaining, 0.1)):
                    chunk = os.read(key.fd, min(65536, limit - used + 1))
                    if not chunk:
                        selector.unregister(key.fileobj)
                        continue
                    used += len(chunk)
                    if used > limit:
                        raise ProbeError("DCAPROBE_OUTPUT_LIMIT")
                    output[key.data].extend(chunk)
            remaining = end - time.monotonic()
            if remaining <= 0:
                raise ProbeError("DCAPROBE_TIMEOUT")
            try:
                code = process.wait(timeout=remaining)
            except subprocess.TimeoutExpired as error:
                raise ProbeError("DCAPROBE_TIMEOUT") from error
        # No background descendants may survive a completed research child.
        kill_group(process)
        return code, bytes(output["stdout"]), bytes(output["stderr"])
    except BaseException:
        kill_group(process)
        raise
    finally:
        process.stdout.close()
        process.stderr.close()


def checked_path(value):
    """Reject links in explicit absolute paths, without reading file contents."""
    path = Path(value)
    if not path.is_absolute() or ".." in path.parts:
        raise ProbeError("DCAPROBE_ABSOLUTE_PATH")
    for component in (path, *path.parents):
        if stat.S_ISLNK(component.lstat().st_mode):
            raise ProbeError("DCAPROBE_LINK_PATH")
    return path


def child_environment():
    env = {key: os.environ[key] for key in ("HOME", "TMPDIR", "LANG", "LC_ALL") if key in os.environ}
    env.update(PATH="/usr/bin:/bin", POWERSHELL_TELEMETRY_OPTOUT="1",
               POWERSHELL_UPDATECHECK="Off", DOTNET_EnableDiagnostics="0",
               COMPlus_EnableDiagnostics="0", DOTNET_CLI_TELEMETRY_OPTOUT="1",
               DOTNET_SKIP_FIRST_TIME_EXPERIENCE="1")
    return env


def sandbox_command(pwsh, script):
    encoded = base64.b64encode(script.encode("utf-16le")).decode("ascii")
    return ["/usr/bin/sandbox-exec", "-p", PROFILE, str(pwsh), "-NoLogo", "-NoProfile",
            "-NonInteractive", "-EncodedCommand", encoded]


def parse_child(result, code):
    return_code, stdout, stderr = result
    if return_code != 0 or stderr:
        raise ProbeError(code)
    def unique_keys(pairs):
        obj = {}
        for key, value in pairs:
            if key in obj:
                raise ValueError("Duplicate JSON key")
            obj[key] = value
        return obj
    try:
        return json.loads(stdout.decode("utf-8-sig"), object_pairs_hook=unique_keys)
    except (ValueError, UnicodeError, RecursionError) as error:
        raise ProbeError("DCAPROBE_INVALID_JSON") from error


def negative_probes(pwsh, env):
    # This parent-created directory is private and proven writable by the parent.
    with tempfile.TemporaryDirectory(prefix="task140-denial-", dir="/private/tmp") as directory:
        baseline = Path(directory) / "parent-writable"
        baseline.write_bytes(b"owned baseline")
        if baseline.read_bytes() != b"owned baseline":
            raise ProbeError("DCAPROBE_PARENT_WRITE")
        baseline.unlink()
        probe_path = Path(directory) / "child-write-denied"
        probe_env = dict(env, DCAMETA_WRITE_PROBE=str(probe_path))
        result = parse_child(bounded_child(sandbox_command(pwsh, PROBE_COMMAND), probe_env), "DCAPROBE_RESTRICTION")
        if (not isinstance(result, dict)
                or result.keys() != {"powershell_version", "write_denied", "network_denied"}
                or result["powershell_version"] != "7.6.7"
                or result["write_denied"] is not True or result["network_denied"] is not True
                or probe_path.exists()):
            raise ProbeError("DCAPROBE_RESTRICTION")
        return result


def private_output(path, data):
    descriptor = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600)
    try:
        with os.fdopen(descriptor, "wb") as output:
            output.write(data)
            output.flush()
            os.fsync(output.fileno())
    except BaseException:
        path.unlink()
        raise


# One previously identified compatibility candidate. Validate every reported
# relationship, including the limits, before retaining the private observation.
GROUP_QUERY_DIGEST = "45150ebebd5dd3a4622a8174af640e4a66f61c62ff850fc26bb410adb3210cd0"
GROUP_OBSERVATIONS = {
    "control": {
        "owner": "Dali.DcaApp.CommissioningView",
        "field": "treeViewGroups",
        "field_token": "04000167",
        "control_type": "System.Windows.Controls.TreeView",
        "connection_id": 8,
    },
    "menu": {
        "resource": "ui/commissioningview.baml",
        "key": "groupContextMenu",
        "bytes": 14582,
        "sha256": "58e766744a6f072d579939cf90c7d18818351e28c737a28715db369079af850e",
        "command_references": [
            {"field": "CmdSwitchGroup", "field_token": "0400015B", "count": 3, "can_execute_token": "0600035F"},
            {"field": "CmdBroadcast", "field_token": "04000159", "count": 4, "can_execute_token": "06000361"},
            {"field": "CmdConverterInhibit", "field_token": "0400015E", "count": 1, "can_execute_token": "06000367"},
        ],
    },
    "registration": {
        "loaded_token": "0600033A",
        "register_bindings_token": "060002EB",
        "get_delegate_token": "060002EA",
        "handler_suffix": "_CanExecute",
    },
    "availability": {
        "property_token": "17000039",
        "getter_token": "06000131",
        "sdk_member": "Knx.Ets.Sdk.Root.IsConnectionAvailable",
        "preconditions": [
            "ChannelManager data context", "IsBusy false", "availability cache false", "HasIndividualAddress true"
        ],
    },
    "limitations": [
        "These are static relationships. Original UI routing and timing are NOT RUN.",
        "Opening a menu may query several commands. The callback count is not established.",
        "The selected getter skips the SDK request when HasIndividualAddress is false.",
        "No SDK implementation, host callback, denial, isolation or hardware result is established.",
    ],
}


def check_group_availability(report, *, query=False):
    filename, size, digest = PINS[0]
    expected = {
        "schema_version": 1,
        "operation": "static_dca_group_availability",
        "runtime_execution": "NOT_RUN",
        "rights": "UNRESOLVED",
        "inputs": [{"filename": filename, "bytes": size, "sha256": digest, "identity": GROUP_IDENTITY}],
        "observations": GROUP_OBSERVATIONS,
    }
    # Boolean true, integer 1 and floating point 1.0 are distinct here.
    try:
        if query:
            observations = report.get("observations")
            details = observations.get("query") if isinstance(observations, dict) else None
            if type(details) is not dict or typed_digest(details) != GROUP_QUERY_DIGEST:
                raise ProbeError("DCAPROBE_REPORT_SHAPE")
            expected["operation"] = "static_dca_group_query"
            expected["observations"] = {**GROUP_OBSERVATIONS, "query": details}
        if json.dumps(report, sort_keys=True, allow_nan=False) != json.dumps(expected, sort_keys=True):
            raise ProbeError("DCAPROBE_REPORT_SHAPE")
    except (ValueError, RecursionError) as error:
        raise ProbeError("DCAPROBE_INVALID_JSON") from error


def typed_digest(report):
    """Hash a typed report without storing private member names in owned source."""
    canonical = json.dumps(report, sort_keys=True, separators=(",", ":"), ensure_ascii=True, allow_nan=False)
    return hashlib.sha256(canonical.encode("ascii")).hexdigest()


VIEW_SELECTION_LIMITATIONS = [
    "Only the toolbar handler and its selected getter and setter bodies are inventoried.",
    "Call order and metadata references do not establish runtime effects or reachable branches.",
    "Called constructors and methods are not followed. Static initializers and event effects remain unexamined.",
    "View display, WPF routing, commissioning actions, bus isolation and runtime values are NOT RUN.",
    "The reader does not resolve or report string literal values from these three method bodies.",
]


VIEW_SELECTION_DIGEST = "9565493261d8781815d62481e349ed626b1e67f7b5c9abaa438a76969c65cf30"


def check_view_selection(report):
    """Validate the selected identities and the independently observed typed digest."""
    def need(value):
        if not value:
            raise ProbeError("DCAPROBE_REPORT_SHAPE")

    def text(value, maximum=2048):
        return type(value) is str and len(value) <= maximum and not any(ord(c) < 32 for c in value)

    def integer(value, minimum=0, maximum=32768):
        return type(value) is int and minimum <= value <= maximum

    def token(value):
        return type(value) is str and len(value) == 8 and all(c in "0123456789ABCDEF" for c in value)

    filename, size, digest = PINS[0]
    expected_input = [{"filename": filename, "bytes": size, "sha256": digest, "identity": GROUP_IDENTITY}]
    need(type(report) is dict and report.keys() == {
        "schema_version", "operation", "runtime_execution", "rights", "inputs", "observations",
    })
    need(type(report["schema_version"]) is int and report["schema_version"] == 1)
    need(report["operation"] == "static_dca_view_selection"
         and report["runtime_execution"] == "NOT_RUN" and report["rights"] == "UNRESOLVED")
    need(json.dumps(report["inputs"], sort_keys=True) == json.dumps(expected_input, sort_keys=True))
    observations = report["observations"]
    need(type(observations) is dict and observations.keys() == {
        "types", "methods", "unsupported_patterns", "limitations",
    })
    need(observations["limitations"] == VIEW_SELECTION_LIMITATIONS)
    types = observations["types"]
    need(type(types) is list and len(types) == 2)
    for value, role, selected, name in zip(types, ("main_dialog", "commissioning_view"),
                                         ("02000046", "0200003E"),
                                         ("Dali.DcaApp.MainDialog", "Dali.DcaApp.CommissioningView"), strict=True):
        need(type(value) is dict and value.keys() == {"role", "token", "name", "attributes", "base"})
        need((value["role"], value["token"], value["name"]) == (role, selected, name))
        need(integer(value["attributes"], 0, 0xFFFFFFFF) and (value["base"] is None or text(value["base"])))
    methods = observations["methods"]
    need(type(methods) is list and len(methods) == 3)
    for value, role, selected, name in zip(methods, ("toolbar", "getter", "setter"),
                                         ("06000447", "06000442", "06000441"),
                                         ("ToolStripButtonCommissioning_Click", "get_CommissioningView", "set_ContentView"),
                                         strict=True):
        need(type(value) is dict and value.keys() == {
            "role", "token", "owner", "name", "attributes", "impl_attributes", "return_type",
            "parameter_types", "body_bytes", "selected_call_offset", "calls", "fields", "exception_regions",
        })
        need((value["role"], value["token"], value["owner"], value["name"])
             == (role, selected, "Dali.DcaApp.MainDialog", name))
        need(integer(value["attributes"], 0, 65535) and integer(value["impl_attributes"], 0, 65535)
             and text(value["return_type"]) and integer(value["body_bytes"], 1)
             and integer(value["selected_call_offset"], -1, value["body_bytes"] - 1))
        need(type(value["parameter_types"]) is list and len(value["parameter_types"]) <= 32
             and all(text(item) for item in value["parameter_types"]))
        for key in ("calls", "fields"):
            members = value[key]
            need(type(members) is list and len(members) <= 16)
            for member in members:
                field = key == "fields"
                need(type(member) is dict and member.keys() == {
                    "token", "owner", "name", "attributes", "offset",
                    "type" if field else "signature", "access" if field else "kind",
                })
                need(token(member["token"]) and text(member["owner"], 1024) and text(member["name"], 256)
                     and integer(member["attributes"], -1, 65535)
                     and integer(member["offset"], 0, value["body_bytes"] - 1)
                     and text(member["type" if field else "signature"]))
                need(member["access" if field else "kind"] in
                     (("read", "write", "address") if field else ("call", "virtual", "constructor", "jump")))
        regions = value["exception_regions"]
        need(type(regions) is list and len(regions) <= 8)
        for region in regions:
            need(type(region) is dict and region.keys() == {
                "kind", "try_offset", "try_length", "handler_offset", "handler_length",
                "catch_type", "filter_offset", "covers_selected_call",
            })
            need(region["kind"] in ("Catch", "Filter", "Finally", "Fault")
                 and type(region["covers_selected_call"]) is bool
                 and (region["catch_type"] is None or text(region["catch_type"])))
            for key in ("try_offset", "try_length", "handler_offset", "handler_length", "filter_offset"):
                need(integer(region[key], -1 if key == "filter_offset" else 0))
    flags = observations["unsupported_patterns"]
    need(type(flags) is list and len(flags) <= 16 and all(text(flag, 128) for flag in flags)
         and flags == sorted(set(flags)))
    if typed_digest(observations) != VIEW_SELECTION_DIGEST:
        raise ProbeError("DCAPROBE_REPORT_DRIFT")


DIALOG_STARTUP_LIMITATIONS = [
    "Only declared method bodies of the selected main dialog are inspected.",
    "Sites cover direct references to the selected accessors and field plus constructor calls and method pointers to methods on the same type.",
    "Previous calls record immediate instruction adjacency only. They do not establish argument flow or a selected view.",
    "Indirect targets, string literal values, event delivery and branch reachability remain unexamined.",
    "Original execution, active content, UI navigation, bus mediation and isolation are NOT RUN.",
    "Startup entries cover direct references to the two selected handlers, contiguous constructor references "
    "and following call sites, same-type calls and method pointers in the loaded handler, and simple "
    "BackgroundWorker member references. They do not establish event registration, delivery or effects.",
]
DIALOG_STARTUP_DIGEST = "190bc9d7e5e9fdcb2991e22d17bd904bdd5eb0f3a7bce1aa6e7669ed65a14ea2"


def check_dialog_startup(report):
    """Bind direct sites and their order to one previously examined type."""
    def need(value):
        if not value:
            raise ProbeError("DCAPROBE_REPORT_SHAPE")

    def method(token, prefix="06"):
        return (type(token) is str and len(token) == 8 and token.startswith(prefix)
                and all(c in "0123456789ABCDEF" for c in token)
                and 0 < int(token[2:], 16) <= 32768)

    def name(value):
        return type(value) is str and 0 < len(value) <= 256 and value.isprintable()

    filename, size, pin = PINS[0]
    expected = [{"filename": filename, "bytes": size, "sha256": pin, "identity": GROUP_IDENTITY}]
    need(type(report) is dict and report.keys() == {
        "schema_version", "operation", "runtime_execution", "rights", "inputs", "observations",
    })
    need(type(report["schema_version"]) is int and report["schema_version"] == 1)
    need(report["operation"] == "static_dca_dialog_startup" and report["runtime_execution"] == "NOT_RUN"
         and report["rights"] == "UNRESOLVED")
    need(json.dumps(report["inputs"], sort_keys=True) == json.dumps(expected, sort_keys=True))
    obs = report["observations"]
    need(type(obs) is dict and obs.keys() == {
        "type", "owner", "constructor", "method_count", "body_count", "sites", "startup", "limitations",
    })
    need(obs["type"] == "02000046" and obs["owner"] == "Dali.DcaApp.MainDialog"
         and obs["constructor"] == "0600042B" and obs["limitations"] == DIALOG_STARTUP_LIMITATIONS)
    need(type(obs["method_count"]) is int and type(obs["body_count"]) is int
         and 1 <= obs["body_count"] <= obs["method_count"] <= 128)
    sites = obs["sites"]
    need(type(sites) is list and 1 <= len(sites) <= 64)
    prior = ("", -1)
    definitions = {"0600042B": ".ctor", "06000447": "ToolStripButtonCommissioning_Click",
                   "0600042D": "MainDialog_Loaded", "06000434": "BackgroundWorker_LoadDataCompleted",
                   "06000442": "get_CommissioningView", "06000441": "set_ContentView"}
    lengths = {}
    toolbar = []
    for site in sites:
        need(type(site) is dict and site.keys() == {
            "method", "name", "body_bytes", "offset", "kind", "target", "target_name",
            "previous", "previous_name",
        })
        caller, target, kind = site["method"], site["target"], site["kind"]
        offset, length = site["offset"], site["body_bytes"]
        need(method(caller) and name(site["name"]) and name(site["target_name"]))
        need(type(length) is int and 1 <= length <= 32768 and type(offset) is int and 0 <= offset < length)
        need((caller, offset) > prior and lengths.setdefault(caller, length) == length)
        prior = (caller, offset)
        need(definitions.setdefault(caller, site["name"]) == site["name"])
        if target == "040001A5":
            need(kind in ("ldfld", "stfld", "ldflda", "ldtoken"))
        else:
            need(method(target) and kind in ("call", "callvirt", "newobj", "ldftn", "ldvirtftn", "ldtoken"))
            need(caller == obs["constructor"] or target in ("06000441", "06000442"))
        need(definitions.setdefault(target, site["target_name"]) == site["target_name"])
        previous, previous_name = site["previous"], site["previous_name"]
        if previous is None:
            need(previous_name is None)
        else:
            need(target in ("06000441", "06000442") and kind in ("call", "callvirt")
                 and method(previous) and name(previous_name) and offset >= 5)
            need(definitions.setdefault(previous, previous_name) == previous_name)
        if caller == "06000447":
            toolbar.append((offset, target, previous))
    need(len(lengths) <= obs["body_count"] and sum(lengths.values()) <= 65536)
    need(toolbar == [(2, "06000442", None), (7, "06000441", "06000442")])
    startup = obs["startup"]
    need(type(startup) is list and 1 <= len(startup) <= 24)
    prior = ("", -1)
    for site in startup:
        need(type(site) is dict and site.keys() == {
            "method", "name", "offset", "kind", "target", "target_owner", "target_name",
        })
        caller, offset, target = site["method"], site["offset"], site["target"]
        need(method(caller) and name(site["name"]) and name(site["target_owner"]) and name(site["target_name"]))
        need(type(offset) is int and 0 <= offset < lengths.get(caller, 32768) and (caller, offset) > prior)
        prior = (caller, offset)
        need(definitions.setdefault(caller, site["name"]) == site["name"])
        need(site["kind"] in ("ldftn", "ldvirtftn", "call", "callvirt", "newobj", "ldtoken"))
        if method(target):
            need(site["target_owner"] == obs["owner"])
            need(definitions.setdefault(target, site["target_name"]) == site["target_name"])
        else:
            need(method(target, "0A") and site["kind"] in ("call", "callvirt", "newobj"))
    if typed_digest(obs) != DIALOG_STARTUP_DIGEST:
        raise ProbeError("DCAPROBE_REPORT_DRIFT")


def check_sdk_address(report):
    """Validate the fixed schema and the independently observed typed report."""
    def need(value):
        if not value:
            raise ProbeError("DCAPROBE_REPORT_SHAPE")

    def text(value):
        return type(value) is str and len(value) <= 2048 and not any(ord(c) < 32 for c in value)

    def token(value, prefix=None):
        return (type(value) is str and len(value) == 8
                and all(c in "0123456789ABCDEF" for c in value)
                and (prefix is None or value.startswith(prefix)))

    need(type(report) is dict and report.keys() == {
        "schema_version", "operation", "runtime_execution", "rights", "inputs",
        "methods", "unresolved", "limitations",
    })
    need(type(report["schema_version"]) is int and report["schema_version"] == 1)
    need(report["operation"] == "static_dca_sdk_address")
    need(report["runtime_execution"] == "NOT_RUN" and report["rights"] == "UNRESOLVED")
    pins = (SDK_STATIC_FACTORIES_PIN, OBJECT_MODEL_PIN)
    identities = (SDK_STATIC_FACTORIES_IDENTITY, OBJECT_MODEL_IDENTITY)
    expected = [{"filename": p[0], "bytes": p[1], "sha256": p[2], "identity": identity}
                for p, identity in zip(pins, identities, strict=True)]
    need(json.dumps(report["inputs"], sort_keys=True) == json.dumps(expected, sort_keys=True))
    need(report["limitations"] == SDK_ADDRESS_LIMITATIONS)
    methods = report["methods"]
    need(type(methods) is list and 3 <= len(methods) <= 5)
    roles = {
        "sdk_getter": ("Knx.Ets.Sdk", "Knx.Ets.Sdk.Project.Device", "get_HasIndividualAddress", None),
        "object_model_getter": ("Knx.Ets.ObjectModel", "Knx.Ets.ObjectModel.Project.Device", "get_HasIndividualAddress", None),
        "hardware_capability": ("Knx.Ets.ObjectModel", "Knx.Ets.ObjectModel.Caching.HardwareInfo", "get_HasIndividualAddress", "060090B1"),
        "fixture_factory": ("Knx.Ets.ObjectModel", "Knx.Ets.ObjectModel.Factory", "CreateDevice", "0600014F"),
        "device_constructor": ("Knx.Ets.ObjectModel", "Knx.Ets.ObjectModel.Project.Device", ".ctor", "06001A68"),
    }
    seen = []
    for method in methods:
        need(type(method) is dict and method.keys() == {
            "role", "assembly", "token", "owner", "name", "return_type", "parameters", "body",
        })
        role = method["role"]
        need(type(role) is str and role in roles and role not in seen)
        seen.append(role)
        assembly, owner, name, selected = roles[role]
        need((method["assembly"], method["owner"], method["name"]) == (assembly, owner, name))
        need(token(method["token"], "06") and (selected is None or method["token"] == selected))
        need(text(method["return_type"]) and method["return_type"] != "")
        params = method["parameters"]
        need(type(params) is list and len(params) <= 16)
        for index, param in enumerate(params, 1):
            need(type(param) is dict and param.keys() == {"sequence", "name", "type"})
            need(type(param["sequence"]) is int and param["sequence"] == index)
            need(text(param["name"]) and text(param["type"]))
        body = method["body"]
        need(type(body) is dict and body.keys() == {
            "disposition", "calls", "fields", "conditional_branches", "constants",
        })
        need(body["disposition"] in ("NOT_SELECTED", "STATIC_SELECTED_RELATIONSHIPS"))
        need(type(body["conditional_branches"]) is int and 0 <= body["conditional_branches"] <= 4096)
        need(type(body["constants"]) is list and all(type(c) is str for c in body["constants"])
             and body["constants"] == sorted(set(body["constants"]))
             and all(c in ("NULL", "INT32_ZERO", "INT32_ONE") for c in body["constants"]))
        for kind in ("calls", "fields"):
            members = body[kind]
            need(type(members) is list and len(members) <= 32)
            tokens = []
            for member in members:
                need(type(member) is dict and member.keys() == {"token", "owner", "name", "signature"})
                need(token(member["token"]) and all(text(member[k]) for k in ("owner", "name", "signature")))
                tokens.append(member["token"])
            need(tokens == sorted(set(tokens)))
    need("fixture_factory" in seen and "device_constructor" in seen and "hardware_capability" in seen)
    need(seen == [role for role in roles if role in seen])
    unresolved = report["unresolved"]
    need(type(unresolved) is list and unresolved == [
        roles[role][0] + ": declared HasIndividualAddress getter absent. Inherited or external paths are unexamined."
        for role in ("sdk_getter", "object_model_getter") if role not in seen
    ])
    if typed_digest(report) != SDK_ADDRESS_REPORT_SHA256:
        raise ProbeError("DCAPROBE_REPORT_DRIFT")


def run(stage_value, pwsh_value, output_value=None, *, experiment="reference-map"):
    if experiment not in EXPERIMENTS:
        raise ProbeError("DCAPROBE_EXPERIMENT")
    if sys.platform != "darwin":
        raise ProbeError("DCAPROBE_MACOS_REQUIRED")
    group = experiment in ("group-availability", "group-query", "view-selection", "dialog-startup")
    if (group or experiment == "sdk-address") and output_value is None:
        raise ProbeError("DCAPROBE_OUTPUT_PATH")
    stage = checked_path(stage_value)
    attributes = stage.stat()
    if (not stat.S_ISDIR(attributes.st_mode) or attributes.st_uid != os.getuid()
            or stat.S_IMODE(attributes.st_mode) != 0o700):
        raise ProbeError("DCAPROBE_PRIVATE_STAGE")
    if any((parent / ".git").exists() for parent in (stage, *stage.parents)):
        raise ProbeError("DCAPROBE_STAGE_IN_GIT")
    pwsh = checked_path(pwsh_value)
    if not pwsh.is_file() or not os.access(pwsh, os.X_OK):
        raise ProbeError("DCAPROBE_RUNTIME_PATH")
    worker_base = Path(__file__).absolute().parent
    worker_path = {
        "sdk-address": worker_base.parent / "dca-integration" / "Read-SdkAddressMetadata.ps1",
        "group-availability": worker_base.parent / "dca-integration" / "Read-GroupAvailabilityMetadata.ps1",
        "group-query": worker_base.parent / "dca-integration" / "Read-GroupAvailabilityMetadata.ps1",
        "view-selection": worker_base.parent / "dca-integration" / "Read-GroupAvailabilityMetadata.ps1",
        "dialog-startup": worker_base.parent / "dca-integration" / "Read-GroupAvailabilityMetadata.ps1",
        "reference-map": worker_base / "Read-ReferenceMetadata.ps1",
        "member-map": worker_base.parent / "dca-member-map" / "Read-MemberMetadata.ps1",
        "entrypoint-map": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-context": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-construction": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-services": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-providers": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-constructors": worker_base.parent / "dca-integration" / "Read-EntrypointMetadata.ps1",
        "project-id": worker_base.parent / "dca-integration" / "Read-ProjectIdMetadata.ps1",
        "project-undo-manager": worker_base.parent / "dca-integration" / "Read-ProjectUndoManagerMetadata.ps1",
        "project-undo-store-provider": worker_base.parent / "dca-integration" / "Read-ProjectUndoStoreProviderMetadata.ps1",
        "project-stream-store": worker_base.parent / "dca-integration" / "Read-ProjectStreamStoreMetadata.ps1",
        "project-collection": worker_base.parent / "dca-integration" / "Read-ProjectCollectionMetadata.ps1",
        "project-context-parent": worker_base.parent / "dca-integration" / "Read-ProjectContextParentMetadata.ps1",
        "sdk-static-factories": worker_base.parent / "dca-integration" / "Read-SdkStaticFactoriesMetadata.ps1",
        "project-online-catalog-references": worker_base.parent / "dca-integration" / "Read-ProjectOnlineCatalogReferences.ps1",
        "project-trace-encryptor": worker_base.parent / "dca-integration" / "Read-ProjectTraceEncryptorMetadata.ps1",
        "project-trace-encryptor-construction": worker_base.parent / "dca-integration" / "Read-ProjectTraceEncryptorConstructionMetadata.ps1",
        "project-trace-encryptor-parameter": worker_base.parent / "dca-integration" / "Read-ProjectTraceEncryptorParameterMetadata.ps1",
    }[experiment]
    # Only fixed repository-owned experiments are selectable; never an arbitrary worker.
    worker = checked_path(worker_path)
    selected_pins = PINS + (OBJECT_MODEL_PIN,) if experiment in ("project-construction", "project-services", "project-providers", "project-constructors") else PINS
    if experiment == "sdk-address":
        selected_pins = (SDK_STATIC_FACTORIES_PIN, OBJECT_MODEL_PIN)
    if group:
        selected_pins = PINS[:1]
    if experiment == "project-id":
        selected_pins = (PROJECT_ID_PIN,)
    if experiment == "project-undo-manager":
        selected_pins = (PROJECT_UNDO_MANAGER_PIN,)
    if experiment == "project-undo-store-provider":
        selected_pins = (PROJECT_UNDO_STORE_PROVIDER_PIN,)
    if experiment == "project-stream-store":
        selected_pins = (PROJECT_STREAM_STORE_PIN,)
    if experiment == "project-collection":
        selected_pins = (PROJECT_COLLECTION_PIN,)
    if experiment == "project-context-parent":
        selected_pins = (PROJECT_CONTEXT_PARENT_PIN,)
    if experiment == "sdk-static-factories":
        selected_pins = (SDK_STATIC_FACTORIES_PIN,)
    if experiment == "project-online-catalog-references":
        selected_pins = (PROJECT_ONLINE_CATALOG_REFERENCES_PIN,)
    if experiment == "project-trace-encryptor":
        selected_pins = (PROJECT_TRACE_ENCRYPTOR_PIN,)
    if experiment == "project-trace-encryptor-construction":
        selected_pins = (PROJECT_TRACE_ENCRYPTOR_PIN,)
    if experiment == "project-trace-encryptor-parameter":
        selected_pins = (PROJECT_TRACE_ENCRYPTOR_PIN,)
    pins = []
    for filename, size, digest in selected_pins:
        path = checked_path(stage / filename)
        info = path.stat()
        if (not stat.S_ISREG(info.st_mode) or info.st_size != size or info.st_uid != os.getuid()
                or ((group or experiment == "sdk-address") and info.st_nlink != 1)
                or stat.S_IMODE(info.st_mode) != 0o600):
            raise ProbeError("DCAPROBE_INPUT_ATTRIBUTES")
        pins.append({"filename": filename, "path": str(path), "bytes": size, "sha256": digest})
    output_path = None
    if output_value is not None:
        output_path = Path(output_value)
        if not output_path.is_absolute() or output_path.parent != stage or output_path.name in {pin[0] for pin in selected_pins}:
            raise ProbeError("DCAPROBE_OUTPUT_PATH")
        if output_path.exists() or output_path.is_symlink():
            raise ProbeError("DCAPROBE_OUTPUT_EXISTS")
    env = child_environment()
    probes = negative_probes(pwsh, env)
    env.update(DCAMETA_INPUTS_JSON=json.dumps(pins), DCAMETA_WORKER=str(worker))
    command = CONSTRUCTORS_COMMAND if experiment == "project-constructors" else PROVIDERS_COMMAND if experiment == "project-providers" else SERVICES_COMMAND if experiment == "project-services" else CONSTRUCTION_COMMAND if experiment == "project-construction" else PROJECT_COMMAND if experiment == "project-context" else METADATA_COMMAND
    if experiment in ("project-id", "group-availability"):
        command = PROJECT_ID_COMMAND
    if experiment == "group-query":
        command = PROJECT_ID_COMMAND.rstrip() + " -Query\n"
    if experiment == "view-selection":
        command = PROJECT_ID_COMMAND.rstrip() + " -ViewSelection\n"
    if experiment == "dialog-startup":
        command = PROJECT_ID_COMMAND.rstrip() + " -DialogStartup\n"
    if experiment == "project-undo-manager":
        command = PROJECT_ID_COMMAND
    if experiment == "project-undo-store-provider":
        command = PROJECT_ID_COMMAND
    if experiment == "project-stream-store":
        command = PROJECT_ID_COMMAND
    if experiment == "project-collection":
        command = PROJECT_ID_COMMAND
    if experiment == "project-context-parent":
        command = PROJECT_ID_COMMAND
    if experiment == "sdk-static-factories":
        command = PROJECT_ID_COMMAND
    if experiment == "project-online-catalog-references":
        command = PROJECT_ID_COMMAND
    if experiment == "project-trace-encryptor":
        command = PROJECT_ID_COMMAND
    if experiment == "project-trace-encryptor-construction":
        command = PROJECT_ID_COMMAND
    if experiment == "project-trace-encryptor-parameter":
        command = PROJECT_ID_COMMAND
    if experiment == "sdk-address":
        command = SDK_ADDRESS_COMMAND
    raw = bounded_child(sandbox_command(pwsh, command), env)
    if group:
        # Count opening delimiters even inside strings before decoding.
        output = raw[1]
        containers = 96 if experiment in ("group-query", "view-selection", "dialog-startup") else 24
        if len(output) > 16384 or output.count(b"{") + output.count(b"[") > containers:
            raise ProbeError("DCAPROBE_OUTPUT_LIMIT")
    if experiment == "sdk-address":
        output = raw[1]
        if len(output) > 32768 or output.count(b"{") + output.count(b"[") > 512:
            raise ProbeError("DCAPROBE_OUTPUT_LIMIT")
    if experiment == "sdk-address" and (raw[0] != 0 or raw[2]):
        codes = [code for code in SDK_ADDRESS_ERRORS
                 if ("DCAADDRESS_" + code + ":").encode() in raw[2]]
        if len(codes) == 1:
            raise ProbeError("DCAPROBE_SDK_ADDRESS_" + codes[0])
    report = parse_child(raw, "DCAPROBE_METADATA_FAILED")
    if (not isinstance(report, dict) or type(report.get("schema_version")) is not int
            or report["schema_version"] != 1 or report.get("operation") != {
                "sdk-address": "static_dca_sdk_address",
                "group-availability": "static_dca_group_availability",
                "group-query": "static_dca_group_query",
                "view-selection": "static_dca_view_selection",
                "dialog-startup": "static_dca_dialog_startup",
                "reference-map": "static_candidate_contract_map",
                "member-map": "static_candidate_member_map",
                "entrypoint-map": "static_dca_entrypoint_map",
                "project-context": "static_dca_project_context",
                "project-construction": "static_dca_project_construction",
                "project-services": "static_dca_project_services",
                "project-providers": "static_dca_project_providers",
                "project-constructors": "static_dca_project_constructors",
                "project-id": "static_dca_project_id",
                "project-undo-manager": "static_dca_project_undo_manager",
                "project-undo-store-provider": "static_dca_project_undo_store_provider",
                "project-stream-store": "static_dca_project_stream_store",
                "project-collection": "static_dca_project_collection",
                "project-context-parent": "static_dca_project_context_parent",
                "sdk-static-factories": "static_dca_sdk_static_factories",
                "project-online-catalog-references": "static_dca_project_online_catalog_references",
                "project-trace-encryptor": "static_dca_project_trace_encryptor",
                "project-trace-encryptor-construction": "static_dca_project_trace_encryptor_construction",
                "project-trace-encryptor-parameter": "static_dca_project_trace_encryptor_parameter",
            }[experiment]
            or report.get("runtime_execution") != "NOT_RUN" or report.get("rights") != "UNRESOLVED"):
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    observed = report.get("inputs", [])
    expected = [(name, size, digest) for name, size, digest in selected_pins]
    if (not isinstance(observed, list) or not all(isinstance(item, dict) for item in observed)
            or [(item.get("filename"), item.get("bytes"), item.get("sha256")) for item in observed] != expected):
        raise ProbeError("DCAPROBE_REPORT_PINS")
    if experiment == "sdk-address":
        check_sdk_address(report)
    if experiment == "view-selection":
        check_view_selection(report)
    elif experiment == "dialog-startup":
        check_dialog_startup(report)
    elif group:
        check_group_availability(report, query=experiment == "group-query")
    if experiment in ("project-construction", "project-services", "project-providers", "project-constructors") and observed[3].get("identity") != OBJECT_MODEL_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-id" and observed[0].get("identity") != PROJECT_ID_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-id" and report.get("selected_root") != "Knx.Ets.Ids.Project.ProjectId":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-undo-manager" and observed[0].get("identity") != PROJECT_UNDO_MANAGER_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-undo-manager" and report.get("selected_root") != "Knx.Ets.ObjectModel.UndoRedo.UndoManager":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-undo-store-provider" and observed[0].get("identity") != PROJECT_UNDO_STORE_PROVIDER_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-undo-store-provider" and report.get("selected_root") != "Knx.Ets.ObjectModel.UndoRedo.IUndoManagerStoreProvider":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-online-catalog-references" and observed[0].get("identity") != PROJECT_ONLINE_CATALOG_REFERENCES_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-online-catalog-references" and report.get("selected_assembly_reference") != PROJECT_ONLINE_CATALOG_REFERENCE:
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "sdk-static-factories" and observed[0].get("identity") != SDK_STATIC_FACTORIES_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "sdk-static-factories" and report.get("selected_targets") != SDK_STATIC_FACTORY_TARGETS:
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-context-parent" and observed[0].get("identity") != PROJECT_CONTEXT_PARENT_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-context-parent" and report.get("selected_root") != "Knx.Ets.ObjectModel.Interfaces.INamedDomObject":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-collection" and observed[0].get("identity") != PROJECT_COLLECTION_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-collection" and report.get("selected_root") != "Knx.Ets.ObjectModel.Project.ProjectCollection":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-stream-store" and observed[0].get("identity") != PROJECT_STREAM_STORE_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-stream-store" and report.get("selected_root") != "Knx.Ets.ObjectModel.IStreamStore":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-trace-encryptor" and observed[0].get("identity") != PROJECT_TRACE_ENCRYPTOR_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-trace-encryptor" and report.get("selected_root") != "Knx.Ets.Common.Security.IProjectTraceEncryptor":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-trace-encryptor-construction" and observed[0].get("identity") != PROJECT_TRACE_ENCRYPTOR_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-trace-encryptor-construction" and report.get("selected_root") != "Knx.Ets.Common.Security.ProjectTraceEncryptor":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    if experiment == "project-trace-encryptor-parameter" and observed[0].get("identity") != PROJECT_TRACE_ENCRYPTOR_IDENTITY:
        raise ProbeError("DCAPROBE_REPORT_IDENTITY")
    if experiment == "project-trace-encryptor-parameter" and report.get("selected_root") != "Knx.Ets.Common.Security.ProjectTraceEncryptor":
        raise ProbeError("DCAPROBE_REPORT_SHAPE")
    result = {"restriction_probes": probes, "metadata": report}
    payload = (json.dumps(result, ensure_ascii=True, separators=(",", ":")) + "\n").encode("utf-8")
    if len(payload) > LIMIT:
        raise ProbeError("DCAPROBE_OUTPUT_LIMIT")
    if output_path is not None:
        private_output(output_path, payload)
    else:
        sys.stdout.buffer.write(payload)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", required=True)
    parser.add_argument("--pwsh", required=True)
    parser.add_argument("--output", help="New private report path immediately inside stage")
    parser.add_argument("--experiment", choices=EXPERIMENTS, default="reference-map",
                        help="Fixed owned experiment; Task-140 default is unchanged")
    args = parser.parse_args()
    try:
        run(args.stage, args.pwsh, args.output, experiment=args.experiment)
    except KeyboardInterrupt:
        print("DCAPROBE_CANCELLED", file=sys.stderr)
        return 130
    except ProbeError as error:
        print(str(error), file=sys.stderr)
        return 1
    except (OSError, ValueError, TypeError):
        print("DCAPROBE_IO_OR_REPORT", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
