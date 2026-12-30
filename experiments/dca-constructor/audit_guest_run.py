"""Offline Task-010/013 comparison for one private run. Never authorizes a launch."""

import argparse
import base64
from datetime import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import sys

PACKAGE = "cd5bbe33e8b13ba92d7575d33b3ca8f895589f5ec5d87706f847f997cddc3ec9"
ASSEMBLY = "4507e7b0e1eb10fea9556f19dd8d34c5f9fcf3cd8efa79e891b13f2585d7cf8d"
V1 = "openknx.guest-observation.v1"
V2 = "openknx.guest-observation.v2"
CLEANUP_LOCATION = "CommonApplicationData/OpenKNX-Temporary-Isolation-20261103/rollback.ps1"
CLEANUP_SHA256 = "5afb2a11ede0bbded19fa1687888af193eec5d853c2260e1ac38a04f2b1fe37a"
# Exact 45 pin events common to Task-012 runs dca012e12701 and dca012a13301.
PIN_SET = "2168947963beb57d7cf739e3e67324c094b5ee596f7d21cf4ca4873a66f4be08"
# Task-195 retains the first 43 events, including the private netstandard
# input. Only the last two events refer to the updated Windows files.
WINDOWS_26300_PINS = "e5329a5c0aec1c4f9686a2d7d7772999bfb59270201f03ce31efcf225104fbbb"
CVNEXT = "Knx.Ets.CvNext, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159"
CONVERTER = "8714bd0ce0bb698c2e99de9b6b78b70b05a2ee8affdbad0f5ae01c8a4f8fac3f"
MODE = "original-sdk-product-store-fixture"
FILES = {
    "before": ("before.json", 16384),
    "after": ("after.json", 16384),
    "original": ("original.log", 65536),
    "launcher": ("launcher.log", 131072),
}
WINDOW_FILES = {
    "selection": ("selection.json", 16384),
    "active": ("active.json", 16384),
    "process": ("process.json", 16384),
    "end": ("end.json", 16384),
    "status": ("status.json", 16384),
    "events": ("events.jsonl", 73728),
    "stderr": ("launcher.stderr", 0),
}
# One measured guest build and its separately reviewed observer and policy helper.
WINDOW_PINS = {
    "build": "81fdd4da412eacfccf5d773d88a5381d88be6dba",
    "collector": "5eb216ce9043fe27d89e70258ede76403236269b",
    "report": "18D7A53DDD3CFD5C6C84795EAD9151839A2D5D16D8E246505EE2D39AAC168643",
    "reference": "ACB27092FF23DEAED14A7D8FB2C2328EA0C410008F9F77C1F6C69A8172543CFD",
    "observer": "bd80ca46a83ffd211ac3554c079a3d0d7e21ae0c3a0c10a9d86f77bd87692ff3",
    "helper": "5633ef4da78a7f7a0951e6575d92d36e3757c836d13656a4e28ec7172fef2f33",
}
# The second, denial-only stage has a separate identifier and immutable policy helper.
# Choose the profile from the independently supplied run, never from selection.json.
CVNEXT_RETRY_RUN_SHA256 = "c9dbe976a3dcc6581085035acc0adcc1df76a5f2b821baa56a6cc3a289d59174"
CVNEXT_RETRY_HELPER = "1dbf06be6655e0c833a79a93a944426748cd0853ad7aced83fb3ffcf39f1e7f5"
# The third denial-only draft adds one-use worker admission before helper updates.
# Its ledger format and post-admission safety checks remain unchanged.
CVNEXT_ADMISSION_RUN_SHA256 = "e12fc759591b6b83da738657afe4af4c5162d4f06c4d9d3596cd59939ea3be29"
CVNEXT_ADMISSION_HELPER = "17e22a62c229b0a3cfccea7e710d7e694777d7f8f883fbaa2cf5c3c882f32efb"
# Exact retrieved 03c negative, frozen producer 81fdd4da. These pins select an
# observed failure profile, never healthy startup or an execution capability.
OBSERVED_CONVERSION_PINS = {
    "before": "143345dd3377c7da437f42c905c5dab8dd75eabdeb911e0b70404fd5fb080861",
    "after": "5a71f0666302e1766be6ddad6c2dc2364a7b0c80686ed1e2b0bcc811cfaa5a96",
    "original": "df2684b870c2d2ae219119a2751091fae7d9ce58a29a94f9a28ce5f5e5424404",
    "launcher": "81ceb55f4ac6e6a5476833aa79136f73ef5c9d2f6e5a25a0aa0589d1ce10f376",
    "selection": "724ea361d55dab406efbfc77bcfb22a7f16f0658d8336ffaf24fc00c6c90a380",
    "active": "4e0698739994f449c004c79730f994290939953aec75e23faa9a0dbb11f3f6d7",
    "process": "57cf11e0338c3657c155e3e0a556cb32cf78ebda80ad9809e33920ab523f8885",
    "end": "7595b0eb111c3dd04378fc329d41a642c1195889f0383e9dc02e6cb370df9502",
    "status": "6f4f742b6cae1580572ca1fcfb5d3c9a0ceb740a6f5caf138f8d7c52aff97255",
    "events": "77ab08e53704fc320a1058dfa595c2772c9337ea64f6d4a41bacbbde3300239e",
    "stderr": "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
}
# The image selectors and idle response were measured separately on the same build.
WFP_FILE = ("wfp.json", 180224)
WFP_COLLECTOR = "f2202a23846a92eaf8237c7dcc8bf03a3711d52f22fb5c384bc0f5b0b686926e"
WFP_TOOL = "b4fe2ea236ed6d360614a1502dc024adc9400d8ad2d1507e2b874e95629e73eb"
WFP_EMPTY = "6b73aad5e89faa8083c1b8243864e33dc9e9413dd08e4e8d970d496c5692551c"
WFP_IMAGES = (
    ("ProbeLauncher.exe", "89a4a536021fb993d0aa12767e7530340b67dcf27200e44f5134379663977b47"),
    (
        "ProjectConstructorProbe.exe",
        "327841f5a2e6525786cbb7012ebc65c5b69564ec0abc15377aecd85f4311f876",
    ),
)
LIMITS = {
    "registry": (40, 40000),
    "install_roots": (7, 30000),
    "services": (1, 4096),
    "processes": (1, 4096),
    "adapters": (1, 256),
}


class Invalid(ValueError):
    """The supplied evidence cannot establish the selected correspondence."""


def require(condition, code):
    if not condition:
        raise Invalid(code)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def selected_files(window, wfp):
    require(not wfp or window, "window_required")
    selected = FILES | WINDOW_FILES if window else FILES
    return selected | {"wfp": WFP_FILE} if wfp else selected


def read_inputs(*, window=False, wfp=False):
    """Read only regular, single-link files in the current local evidence directory."""
    result = {}
    directory = os.open(Path.cwd(), os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        selected = selected_files(window, wfp)
        for key, (name, limit) in selected.items():
            try:
                flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
                info = os.stat(name, dir_fd=directory, follow_symlinks=False)
                require(
                    stat.S_ISREG(info.st_mode)
                    and info.st_nlink == 1
                    and (info.st_size == 0 if key == "stderr" else 0 < info.st_size <= limit),
                    "storage",
                )
                with os.fdopen(os.open(name, flags, dir_fd=directory), "rb") as stream:
                    require(os.path.samestat(info, os.fstat(stream.fileno())), "changed")
                    data = stream.read(limit + 1)
                    end = os.stat(name, dir_fd=directory, follow_symlinks=False)
                    require(
                        os.path.samestat(info, end)
                        and end.st_nlink == 1
                        and len(data) == info.st_size == end.st_size
                        and info.st_mtime_ns == end.st_mtime_ns
                        and info.st_ctime_ns == end.st_ctime_ns,
                        "changed",
                    )
                result[key] = data
            except OSError:
                raise Invalid("storage") from None
    finally:
        os.close(directory)
    return result


def document(data, *, status=False, limit=16384):
    def unique(pairs):
        result = dict(pairs)
        require(len(pairs) == len(result), "duplicate")
        return result

    def invalid_number(_text):
        raise Invalid("number")

    def elapsed(text):
        require(re.fullmatch(r"[0-9]{1,3}\.[0-9]{1,16}", text), "seconds")
        return float(text)

    try:
        require(0 < len(data) <= limit, "length")
        value = json.loads(
            data.decode("utf-8-sig"),
            object_pairs_hook=unique,
            parse_constant=invalid_number,
            parse_float=elapsed if status else invalid_number,
        )
        require(isinstance(value, dict), "object")
        return value
    except (ValueError, RecursionError):
        raise Invalid("json") from None


def fields(value, expected):
    require(type(value) is dict and value.keys() == set(expected.split()), "structure")


def number(value, low=0, high=2**31 - 1):
    require(type(value) is int and low <= value <= high, "range")
    return value


def ticks(text):
    require(
        isinstance(text, str)
        and re.fullmatch(r"[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}\.[0-9]{7}Z", text),
        "utc",
    )
    try:
        dt = datetime.fromisoformat(text[:19])
    except ValueError:
        raise Invalid("utc") from None
    seconds = dt.toordinal() * 86400 + dt.hour * 3600 + dt.minute * 60 + dt.second
    return seconds * 10000000 + int(text[20:27])


def check_owned_cleanup(evidence):
    """Account for one reviewed root hit. No other inventory may use this profile."""
    fields(
        evidence, "location sha256 bytes entries file_streams matching_tasks task_inventory_count"
    )
    require(
        evidence["location"] == CLEANUP_LOCATION and evidence["sha256"] == CLEANUP_SHA256,
        "cleanup_identity",
    )
    number(evidence["bytes"], 282, 282)
    number(evidence["entries"], 1, 1)
    number(evidence["file_streams"], 1, 1)
    number(evidence["matching_tasks"], 0, 0)
    number(evidence["task_inventory_count"], 1, 4096)


def observation(data, run_id, phase):
    value = document(data)
    fields(
        value,
        "schema run_id phase started_utc finished_utc binding_sha256 windows_build netfx_release package assembly inventory indicator_total error_codes captures result scope",
    )
    require(
        value["schema"] in (V1, V2)
        and value["scope"] == "LOCAL_READ_ONLY_NO_ISOLATION_OR_DCA_READINESS_CLAIM"
        and value["result"] == "EVIDENCE_ONLY"
        and value["phase"] == phase
        and value["error_codes"] == []
        and value["run_id"] == run_id,
        "selection",
    )
    binding = value["binding_sha256"]
    require(
        isinstance(binding, str) and re.fullmatch("[a-f0-9]{64}", binding) and int(binding, 16),
        "binding",
    )
    number(value["windows_build"], 1, 1000000)
    number(value["netfx_release"], 1)
    require(
        value["package"] == {"bytes": 1730085, "sha256": PACKAGE}
        and value["assembly"] == {"bytes": 452608, "sha256": ASSEMBLY},
        "profile",
    )
    inventory = value["inventory"]
    fields(inventory, " ".join(LIMITS))
    accounted = 0
    for name, limits in LIMITS.items():
        row = inventory[name]
        keys = "status examined indicators"
        if name == "adapters":
            keys += " non_loopback up"
        if name == "install_roots" and value["schema"] == V2:
            keys += " owned_cleanup"
        fields(row, keys)
        require(row["status"] == "OBSERVED", "incomplete")
        examined = number(row["examined"], *limits)
        matches = 0
        if name == "install_roots" and row.get("owned_cleanup") is not None:
            check_owned_cleanup(row["owned_cleanup"])
            # The seven roots themselves never count as positive indicators.
            require(examined > limits[0], "root_count")
            matches = 1
        if name == "adapters":
            number(row["non_loopback"], 0, examined)
            number(row["up"], 0, 0)
        accounted += number(row["indicators"], matches, matches)
    number(value["indicator_total"], accounted, accounted)
    return value


def physical_lines(data):
    try:
        text = data.decode("utf-8-sig").replace("\r\n", "\n")
    except UnicodeError:
        raise Invalid("encoding") from None
    require(not re.search(r"[\x00-\x09\x0b-\x1f\x7f-\x9f\u2028\u2029\ufeff]", text), "line_break")
    return text[:-1].split("\n")


def events(data):
    require(data.endswith(b"\n") and 0 < len(data) <= 65536, "host_log")
    items = []
    for line in physical_lines(data):
        stamp, _, body = line.partition(" ")
        when = ticks(stamp)
        require(body and (not items or when >= items[-1][0]), "chronology")
        items.append((when, body))
    require(items, "empty")
    return items


def check_cleanup(body):
    # CheckContentStore emits these in order. A failed wrapper can cause
    # several sets. Check each complete terminal set against the host limits.
    names = ("PROJECT_GUID_AUDIT", "CONTENT_EXISTS_AUDIT", "PROJECT_CONTENT_AUDIT")
    selected = [
        i
        for i, line in enumerate(body)
        if line.partition(" ")[0] in names and "phase=PROCESS_FINAL" in line
    ]
    require(selected and len(selected) % 3 == 0, "cleanup_audit")
    for offset in range(0, len(selected), 3):
        i, j, k = selected[offset : offset + 3]
        require(j == i + 1 and k == j + 1, "audit_order")
        guid = re.fullmatch(
            r"PROJECT_GUID_AUDIT phase=PROCESS_FINAL get-attempts=(0|[1-9][0-9]?) set-attempts=(0|[1-9][0-9]?) read-commits=(0|[1-9][0-9]?) write-commits=(0|[1-9][0-9]?) fault=False shared-fault=False fixture-only=True values=NOT_LOGGED",
            body[i],
        )
        exists = re.fullmatch(
            r"CONTENT_EXISTS_AUDIT phase=PROCESS_FINAL aggregate-entries=(0|[1-9][0-9]?) attempts=([01]) replies=([01]) fault=False shared-fault=False bound=True lifetime=2 value=False fixture-only=True",
            body[j],
        )
        content = re.fullmatch(
            r"PROJECT_CONTENT_AUDIT phase=PROCESS_FINAL attempts=(0|[1-9][0-9]?) replies=(0|[1-9][0-9]?) fault=False denied=0 deny-fault=False lifetime=2 kind=CONTROLLED_DENIAL_REFERENCE",
            body[k],
        )
        require(guid and exists and content, "cleanup_audit")
        gets, sets, reads, writes = map(int, guid.groups())
        total, attempts, replies = map(int, exists.groups())
        calls, commits = map(int, content.groups())
        require(
            reads <= gets <= 80
            and writes <= sets <= 80
            and total <= 80
            and replies <= attempts
            and commits <= calls <= 16,
            "cleanup_counts",
        )
    return selected[-3]


def host_pins(build, release):
    if (build, release) == (26200, 533509):
        return PIN_SET
    if (build, release) == (26300, 534296):
        return WINDOWS_26300_PINS
    raise Invalid("host_profile")


def check_conversion_failure(body, pins):
    """One source-reviewed failed conversion/cleanup cascade, not arbitrary faults.

    Frozen producer: BeforeLoad -> ConvertArchive failure -> Dispose -> SDK
    catch; WithContentLifetime and Main finally retain the secondary faults.
    No receipt hash substitutes for these semantic checks.
    """
    denied = f"PRODUCT_RUNTIME_DEPENDENCY_DENIED identity={CVNEXT} loader=EXPLICIT_IMPORT_LOADER assembly-load=NOT_RUN ui=NOT_STARTED"
    initial = "PROJECT_EXCEPTION depth=0 type=System.IO.FileNotFoundException hresult=80070002 message=PRODUCT_RUNTIME_DEPENDENCY_DENIED"
    content_error = "PROJECT_EXCEPTION depth=0 type=System.NotSupportedException hresult=80131515 message=CONTENT_EXISTS_FINAL_DENIAL"
    master_error = "PROJECT_EXCEPTION depth=0 type=System.IO.IOException hresult=80131620 message=PRODUCT_MASTER_FINAL_DENIAL"
    cleanup = "PRODUCT_IMPORT_CLEANUP completed=False fault=True cache-replies=0 created-directories=0 quota=BOUNDARY_CHECKED_NOT_OS_CONTAINED"
    expected = [
        denied,
        "PRODUCT_IMPORT_FAILURE stage=CONVERSION type=System.IO.FileNotFoundException hresult=80070002",
        *(
            f"PRODUCT_IMPORT_EXCEPTION_FRAME index={i} owner={owner} token={token} name={name}"
            for i, (owner, token, name) in enumerate(
                (
                    ("ProductRuntimeDependencyNegative", "06000002", "BeforeLoad"),
                    ("ProjectConstructorProbe", "060001D0", "ResolveProductDependency"),
                    ("ProjectConstructorProbe", "060001CF", "LoadProductImportConverter"),
                    ("OriginalProductImportProbe", "0600032D", "ConvertArchive"),
                )
            )
        ),
        cleanup,
        "SDK_WRAPPER_FAILED type=System.IO.FileNotFoundException message=PRODUCT_RUNTIME_DEPENDENCY_DENIED ui=NOT_RUN",
        initial,
        "SDK_EXCEPTION_SITE depth=0 owner=ProductRuntimeDependencyNegative token=06000002 name=BeforeLoad",
        "CONTEXT_PROJECT_DISPOSE_BEGIN attempts=1",
        "CONTEXT_PROJECT_DISPOSE_END attempts=1",
        "TRACE_DISPOSE_END returned=True attempts=1",
        "TRACE_LIFETIME_AUDIT passed=False after-managed-disposal=true explicit-dispose-attempted=True",
        "CACHE_FINAL_AUDIT after-all-managed-disposal=True entries=6 attempts=0 replies=0 faulted=True stream-denied=0 values=NOT_PROVIDED",
    ]
    for index, phase in enumerate(("AFTER_ALL_MANAGED_CLEANUP", "PROCESS_FINAL", "PROCESS_FINAL")):
        if index in (0, 2):
            expected.append(
                f"PRODUCT_MASTER_REFERENCE_AUDIT phase={phase} bound=False entries=0 replies=0 fault=False ownership=EXTERNAL"
            )
        if index == 2:
            expected.append(master_error)
        expected.extend(
            (
                f"PROJECT_GUID_AUDIT phase={phase} get-attempts=0 set-attempts=1 read-commits=0 write-commits=1 fault=False shared-fault=True fixture-only=True values=NOT_LOGGED",
                f"CONTENT_EXISTS_AUDIT phase={phase} aggregate-entries=6 attempts=1 replies=1 fault=False shared-fault=True bound=True lifetime=2 value=False fixture-only=True",
                f"PROJECT_CONTENT_AUDIT phase={phase} attempts=1 replies=1 fault=False denied=0 deny-fault=False lifetime=2 kind=CONTROLLED_DENIAL_REFERENCE",
                content_error,
            )
        )
    # The recorded disposal refusal is separate from the original loader denial.
    diagnostic = "STORE_REQUEST_DIAGNOSTIC phase=MESSAGE_SHAPE entry=6 category=FOREIGN_OWNER qualification=UNVERIFIED_CONTRACT_MEMBER declaring-type=Knx.Ets.ObjectModel.IProductStore generic-instantiation=NOT_INSPECTED declaring-type-token=02000052 module-scope=Knx.Ets.ObjectModel.dll module-assembly=Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159 token=060002E4 name=get_FilePath values=NOT_INSPECTED product-ui-active=False thread=1 caller-origin=UNKNOWN"
    expected.insert(11, diagnostic)
    phase_markers = [
        "CONTEXT_ADAPTER_AUDIT",
        "SDK_WRITE_FIXTURE_AUDIT",
        "DCA_INITIALIZE_CONTEXT_AUDIT",
        "SDK_MAPPING_AUDIT",
        "SDK_HOST_AUDIT",
        "SDK_HOST_AUDIT",
        "SDK_KIM_AUDIT",
        "PRODUCT_MASTER_REFERENCE_AUDIT",
        "CONTEXT_FINAL_AUDIT",
    ]
    content_markers = [
        "PROJECT_GUID_AUDIT",
        "CONTENT_EXISTS_AUDIT",
        "PROJECT_CONTENT_AUDIT",
        "PROJECT_EXCEPTION",
    ]
    tail_markers = [
        *(line.partition(" ")[0] for line in expected[:11]),
        "GUID_EXTRA_AUDIT",
        "CONTEXT_ADAPTER_REPLY",
        "CONTEXT_ADAPTER_REPLY",
        "SDK_WRITE_FIXTURE_REPLY",
        *(["CONTEXT_ADAPTER_REPLY", "SDK_WRITE_FIXTURE_REPLY"] * 3),
        "STORE_REQUEST_DIAGNOSTIC",
        "SDK_WRITE_SCOPE_RELEASE",
        "CONTEXT_PROJECT_DISPOSE_END",
        "EMPTY_CONTAINER_DISPOSE_BEGIN",
        "EMPTY_CONTAINER_DISPOSE_END",
        "TRACE_DISPOSE_BEGIN",
        "TRACE_DISPOSE_END",
        "TRACE_LIFETIME_AUDIT",
        "UNDO_FACTORY_FINAL_AUDIT",
        "UNDO_PROVIDER_FINAL_AUDIT",
        "UNDO_FACTORY_OTHER_FINAL_AUDIT",
        "PROJECT_RESOURCE_BUDGET_END",
        "CACHE_FINAL_AUDIT",
        *phase_markers,
        *content_markers,
        *content_markers,
        *phase_markers,
        "PROJECT_EXCEPTION",
        *content_markers,
    ]
    require(body.count(denied) == 1, "observed_conversion_denial")
    require(
        [line.partition(" ")[0] for line in body[body.index(denied) :]] == tail_markers,
        "observed_conversion_tail",
    )
    markers = {line.partition(" ")[0] for line in expected}
    # Include unknown exception/frame variants; none may be silently omitted.
    selected = [
        line
        for line in body
        if line.partition(" ")[0] in markers
        or line.startswith(("PROJECT_EXCEPTION", "SDK_EXCEPTION_", "PRODUCT_IMPORT_EXCEPTION_"))
    ]
    require(selected == expected, "observed_conversion_cascade")
    require(body[-1] == content_error, "observed_conversion_terminal")
    temp = "PRODUCT_IMPORT_TEMP_ROOT source=EXACT_LAUNCHER_OWNED_SHORT_ROOT quota=COMBINED_WITH_PRODUCT_SCRATCH cleanup=LAUNCHER_AFTER_EXIT"
    require(body.count(temp) == 1 and pins[-1] < body.index(temp) < body.index(denied), "temp")
    converter_events = [
        line
        for i, line in enumerate(body)
        if not pins[0] <= i <= pins[-1]
        and (CVNEXT.partition(",")[0].casefold() in line.casefold() or CONVERTER in line.casefold())
    ]
    require(converter_events == [denied], "observed_conversion_loader")
    # Preserve the observed callback accounting across setup and disposal.
    for marker, count in (("CONTEXT_ADAPTER_REPLY", 14), ("SDK_WRITE_FIXTURE_REPLY", 6)):
        require(
            sum(line.partition(" ")[0] == marker for line in body) == count,
            "observed_conversion_callbacks",
        )
    require(
        not any(
            (("fault=True" in line or "faulted=True" in line) and line not in expected)
            or (
                any(
                    word in line.partition(" ")[0] for word in ("DENIED", "DENIAL", "FAIL", "REFUS")
                )
                and line not in expected
            )
            or "allowed=False" in line
            or line.startswith(
                (
                    "DCA_UI_",
                    "DCA_STATE_",
                    "DCA_BUS_",
                    "PROJECT_RESULT",
                    "SDK_UI_FINAL_",
                    "PRODUCT_IMPORT_BEGIN",
                    "PRODUCT_IMPORT_END",
                    "PRODUCT_IMPORT_CONVERSION_",
                    "PRODUCT_IMPORT_CONVERTED_",
                    "UNEXPECTED_ASSEMBLY",
                    "DEPENDENCY_REJECT",
                    "PROJECT_FAILURE",
                )
            )
            or "NEGATIVE_NOT_REACHED" in line
            for line in body
        ),
        "observed_conversion_execution",
    )


def check_host(data, case, *, expected_pins, observed_conversion=False):
    items = events(data)
    body = [value for _, value in items]
    require(
        body[0]
        == f"PROJECT_START mode={MODE} original-constructor-ready=True qualification=NOT_ESTABLISHED"
        and sum(line.startswith("PROJECT_START") for line in body) == 1,
        "start",
    )
    pins = [i for i, x in enumerate(body) if x.partition(" ")[0].endswith("PIN")]
    require(
        len(pins) == 45
        and pins == list(range(pins[0], pins[0] + 45))
        and digest("".join(body[i] + "\n" for i in pins).encode()) == expected_pins,
        "input_pins",
    )
    if observed_conversion:
        require(case == "cvnext", "observed_conversion_case")
        check_conversion_failure(body, pins)
        return items[0][0], items[-1][0]
    require(
        not any(
            line.startswith(
                (
                    "PROJECT_EXCEPTION_CHAIN_TRUNCATED",
                    "PROJECT_FAILURE",
                    "UNEXPECTED_ASSEMBLY",
                    "PRODUCT_IMPORT_CONSTRUCTOR_CLEANUP_FAILURE",
                    "PRODUCT_RUNTIME_DEPENDENCY_NEGATIVE_NOT_REACHED",
                    "DCA_BUS_",
                    "DEPENDENCY_REJECT",
                    "DCA_STATE_UI_EDIT_FAILED",
                )
            )
            or "allowed=False" in line
            or "fault=True" in line
            for line in body
        ),
        "host_fault",
    )

    def one(marker):
        matches = [i for i, line in enumerate(body) if line.partition(" ")[0] == marker]
        require(len(matches) == 1, "marker")
        return matches[0]

    # The pinned probe shares its denial site between the explicit loader and
    # AssemblyResolve. Only the latter first logs PROJECT_RESOLVE requested=...
    # Exclude the independently verified input inventory from runtime evidence.
    converter_name = CVNEXT.partition(",")[0].casefold()
    converter_events = [
        line
        for i, line in enumerate(body)
        if not pins[0] <= i <= pins[-1]
        and (converter_name in line.casefold() or CONVERTER in line.casefold())
    ]
    last_cleanup = check_cleanup(body)
    temp = one("PRODUCT_IMPORT_TEMP_ROOT")
    require(
        pins[-1] < temp
        and body[temp]
        == "PRODUCT_IMPORT_TEMP_ROOT source=EXACT_LAUNCHER_OWNED_SHORT_ROOT quota=COMBINED_WITH_PRODUCT_SCRATCH cleanup=LAUNCHER_AFTER_EXIT",
        "temp",
    )
    if case == "edit":
        names = (
            "DCA_UI_BEGIN",
            "DCA_UI_RETURNED",
            "DCA_UI_VISIBLE",
            "DCA_STATE_UI_EDIT_BEGIN",
            "DCA_STATE_UI_EDIT_INPUT",
            "DCA_STATE_UI_EDIT_END",
            "DCA_UI_CLOSED",
            "PROJECT_RESULT",
            "SDK_UI_FINAL_REVALIDATION",
        )
        indices = list(map(one, names))
        require(indices == sorted(indices) and indices[-1] == len(body) - 1, "order")
        require(indices[-3] < last_cleanup < indices[-2], "final_audit_order")
        loaded = f"PRODUCT_IMPORT_DEPENDENCY_AUDIT allowed=True identity={CVNEXT} held-pin={CONVERTER} detection=after-load prevention=NOT_ESTABLISHED"
        resolved = f"PRODUCT_IMPORT_DEPENDENCY_RESOLVED identity={CVNEXT} held-pin={CONVERTER} purpose=ORIGINAL_LOCAL_SCHEMA_VERSION_CONVERTER"
        require(
            converter_events == [loaded, resolved]
            and temp < body.index(loaded) < body.index(resolved) < indices[0]
            and not any(
                line.startswith(
                    (
                        "PROJECT_EXCEPTION",
                        "PRODUCT_IMPORT_FAILURE",
                        "SDK_WRAPPER_FAILED",
                        "PRODUCT_RUNTIME_DEPENDENCY_DENIED",
                    )
                )
                for line in body
            ),
            "import",
        )
        begin, returned, visible, requested, entered, edit, closed, result, final = (
            body[i] for i in indices
        )
        require(
            begin
            == "DCA_UI_BEGIN token=0600001E devices=1 genuine=True application-match=NOT_QUALIFIED bus-capability=NONE"
            and returned
            == "DCA_UI_RETURNED genuine-original-view=True view-type=Dali.DcaApp.MainDialog device-qualified=NOT_ASSERTED"
            and re.fullmatch(
                r"DCA_UI_VISIBLE original-control=True rendered=True hold-seconds=600 close=USER_OR_DEADLINE hardware=NOT_RUN application-match=NOT_QUALIFIED",
                visible,
            )
            and requested
            == "DCA_STATE_UI_EDIT_BEGIN operation=OWNED_WPF_AUTOMATION target=EXACT_OBSERVED_DESCRIPTION before= requested=T3BlbktOWCBvZmZsaW5lIGZpeHR1cmU= encoding=UTF8_BASE64 SDK-write-checks=ORIGINAL bus-capability=NONE capture=NOT_RUN"
            and entered
            == "DCA_STATE_UI_EDIT_INPUT text-is-requested=True binding-status=Active dirty=True values=SEE_EDIT_BEGIN"
            and edit
            == "DCA_STATE_UI_EDIT_END began=True cell-commit=True row-commit=True valid=True SDK-after=T3BlbktOWCBvZmZsaW5lIGZpeHR1cmU= encoding=UTF8_BASE64 changed=True path=ORIGINAL_WPF_TEXTBOX_ENTER_AND_TAB SDK-read=060013CC direct-SDK-setter=NOT_CALLED capture=NOT_RUN persistence=NOT_ESTABLISHED restart=NOT_RUN hardware=NOT_RUN"
            and re.fullmatch(
                r"DCA_UI_CLOSED visible=True reason=(USER_OR_ORIGINAL_CLOSE|HOLD_DEADLINE) original-ui=True configuration-acceptance=NOT_ESTABLISHED",
                closed,
            )
            and result
            == "PROJECT_RESULT exit=0 metadata-only=False qualification=NOT_ESTABLISHED ui=RENDERED_CLOSED state=UI_EDIT_OBSERVED_NOT_CAPTURED hardware=NOT_RUN"
            and final
            == "SDK_UI_FINAL_REVALIDATION exit=0 checks=EXECUTED healthy-repeat-logs=OMITTED fault-logs=UNCHANGED",
            "interaction",
        )
    elif case == "cvnext":
        denied = one("PRODUCT_RUNTIME_DEPENDENCY_DENIED")
        require(
            denied > temp
            and converter_events == [body[denied]]
            and body[denied]
            == f"PRODUCT_RUNTIME_DEPENDENCY_DENIED identity={CVNEXT} loader=EXPLICIT_IMPORT_LOADER assembly-load=NOT_RUN ui=NOT_STARTED",
            "denial",
        )
        require(
            not any(
                x.startswith(
                    (
                        "DCA_UI_",
                        "DCA_STATE_",
                        "PROJECT_RESULT",
                        "SDK_UI_FINAL_REVALIDATION",
                        "PRODUCT_IMPORT_BEGIN",
                        "PRODUCT_IMPORT_END",
                    )
                )
                or "NEGATIVE_NOT_REACHED" in x
                for x in body
            ),
            "unexpected_execution",
        )
        failed = one("PRODUCT_IMPORT_FAILURE")
        wrapper = one("SDK_WRAPPER_FAILED")
        require(
            denied < failed < wrapper
            and body[failed]
            == "PRODUCT_IMPORT_FAILURE stage=CONVERSION type=System.IO.FileNotFoundException hresult=80070002"
            and body[wrapper]
            == "SDK_WRAPPER_FAILED type=System.IO.FileNotFoundException message=PRODUCT_RUNTIME_DEPENDENCY_DENIED ui=NOT_RUN",
            "conversion",
        )
        # ProbeSdkProject latches sdkProbeFault. Repeated final checks can
        # report that sticky failure before the generic dependency guard.
        errors = [(i, x) for i, x in enumerate(body) if x.startswith("PROJECT_EXCEPTION ")]
        final_fault = "PROJECT_EXCEPTION depth=0 type=System.IO.IOException hresult=80131620 message=SDK_WRAPPER_FINAL_DENIAL"
        require(
            len(errors) >= 2
            and errors[0]
            == (
                wrapper + 1,
                "PROJECT_EXCEPTION depth=0 type=System.IO.FileNotFoundException hresult=80070002 message=PRODUCT_RUNTIME_DEPENDENCY_DENIED",
            )
            and all(x == final_fault for _, x in errors[1:]),
            "missing_cause",
        )
        require(errors[-1][0] == len(body) - 4, "final_denial")
        require(last_cleanup == len(body) - 3, "cleanup_audit")
    else:
        raise Invalid("case")
    return items[0][0], items[-1][0]


def check_launcher(data, case, *, observed_conversion=False):
    require(0 < len(data) <= 131072 and data.endswith(b"\n"), "launcher")
    lines = physical_lines(data)
    require(
        case in ("edit", "cvnext") and len(lines) == (4 if case == "edit" else 5), "launcher_events"
    )
    setup, start, *captured, end, removed = lines
    failure = "PROJECT_FAILURE System.IO.IOException SDK_WRAPPER_FINAL_DENIAL ui=NOT_RUN"
    if observed_conversion:
        require(case == "cvnext", "observed_conversion_case")
        failure = (
            "PROJECT_FAILURE System.NotSupportedException CONTENT_EXISTS_FINAL_DENIAL ui=NOT_RUN"
        )
    require(captured == ([] if case == "edit" else [failure]), "child_output")
    # The Windows child emits one ASCII Console.WriteLine for the selected rejection.
    size = 0 if case == "edit" else len(failure) + 2
    match = re.fullmatch(
        r"LAUNCH_START pid=(?P<child>[1-9][0-9]{0,9}) mode="
        + MODE
        + r" deadline-seconds=([1-9][0-9]{0,2}) capture-bytes=65536 descendants=DENIED_BY_JOB_LIMIT active-process-limit=2",
        start,
    )
    require(match and int(match[2]) == (660 if case == "edit" else 45), "job")
    result = re.fullmatch(
        r"LAUNCH_RESULT reason=EXIT child-exit=([0-9]+) child-exit-confirmed=true captured-bytes=([0-9]{1,5}) descendants=DENIED_BY_JOB_LIMIT job-empty-except-launcher=true",
        end,
    )
    require(
        result and result[1] == ("0" if case == "edit" else "2") and result[2] == str(size),
        "exit",
    )
    cleanup = re.fullmatch(
        r"LAUNCH_PRODUCT_TEMP removed=True files=([1-9][0-9]{0,2}) directories=([1-9][0-9]{0,2}) bytes=([1-9][0-9]{0,7}) evidence=conversion-temp-evidence\.txt descendants=DENIED_BY_JOB_LIMIT",
        removed,
    )
    require(
        re.fullmatch(
            r"LAUNCH_PRODUCT_TEMP created=True root=[A-Za-z]:\\(?:[^\\/:*?<>|\x22]+\\)+kc-[0-9a-f]{12} owner-marker=EXACT_PER_RUN cleanup=AFTER_CONFIRMED_CHILD_EXIT",
            setup,
        )
        and cleanup
        and int(cleanup[1]) <= 128
        and int(cleanup[2]) <= 128
        and 32 <= int(cleanup[3]) <= 64 * 1024 * 1024,
        "cleanup",
    )
    return int(match[2]), number(int(match["child"]), 1)


TICKS = 10_000_000


def exact(actual, **expected):
    # Plain dict equality in Python equates true with 1, and false with 0.
    require(json.dumps(actual, sort_keys=True) == json.dumps(expected, sort_keys=True), "control")


def policy_events(data, common, network, profiles, directions, prefix, session):
    require(data.endswith(b"\n") and data.count(b"\n") <= 36, "events")
    rows = data[:-1].split(b"\n")
    require(5 <= len(rows) <= 36, "event_count")
    expected = ["BASELINE", "ENFORCED"] + ["MONITOR"] * (len(rows) - 5)
    expected += ["WORKER_FINISH", "END_ENFORCED", "CLEANUP"]
    times, details, milliseconds = [], [], []
    for line, kind in zip(rows, expected):
        require(0 < len(line) < 8192, "event_limit")
        row = document(line)
        times.append(ticks(row.pop("utc", None)))
        milliseconds.append(number(row.pop("ms", None), 0, 899999))
        details.append(row.pop("detail", None))
        require(type(details[-1]) is dict, "detail")
        exact(row, **common, event=kind)

    require(times == sorted(times) and milliseconds == sorted(milliseconds), "chronology")
    origin = times[0] - milliseconds[0] * 10000
    # Independently sampled clocks may differ. Flag a discrepancy over one
    # second for manual inspection. Neither clock may exceed the actual window.
    for utc, ms in zip(times, milliseconds):
        require(abs(utc - origin - ms * 10000) <= TICKS, "clock")
    baseline, enforced, *checks, finish, final, cleanup = details
    worker = number(baseline.pop("worker", None), 1)
    number(baseline.pop("task_count", None), 1, 4096)
    exact(
        baseline,
        network=network,
        profiles=profiles,
        log=r"%systemroot%\system32\LogFiles\Firewall\pfirewall.log",
        allowed=False,
        blocked=False,
        max_kb=4096,
        rules=0,
        historical_task=0,
        session=session,
        window_seconds=900,
    )
    expiry = ticks(enforced.pop("expiry", None))
    require(
        abs(expiry - origin - 900 * TICKS) <= TICKS
        and times[-1] < min(expiry, origin + 900 * TICKS),
        "expiry",
    )
    exact(
        enforced,
        network=network,
        rules=[prefix + "-" + direction for direction in directions],
        direction=directions,
        profile="Any",
        action="Block",
        enforcement="Enforced",
        addresses="Any",
        ports="Any",
        interfaces="Any",
        protocol="Any",
        program="Any",
        service="Any",
        allowed_log=True,
        blocked_log=True,
    )
    # First poll at 30 s. The next poll is scheduled 30 seconds after
    # rounding the current clock to a whole second. Replays can otherwise
    # look like extra coverage. Flag gaps spanning two polling periods.
    samples = milliseconds[2:-3]
    require(milliseconds[1] < 75_000, "activation")
    previous = 0
    for sample in samples:
        require(sample >= 30_000 and sample - previous >= 29_500, "monitor_order")
        require(sample - max(previous, milliseconds[1]) < 60_000, "monitor_gap")
        previous = sample
    # The completion signal can arrive during the one-second wait.
    require(milliseconds[-3] <= max(previous + 31_500, milliseconds[1] + 1000), "monitor_missing")
    for check in [*checks, final]:
        exact(check, **network)
    exact(finish, complete=True, exited=False)
    exact(
        cleanup,
        worker_exited=False,
        worker_finished=True,
        processes_quiet=True,
        restored_in_window=True,
        failure=False,
        rule_count=2,
        profiles_touched=3,
    )
    return times, worker


def check_window(data, run_id, case, before, after, start, finish, deadline, child, *, wfp):
    """Compare two local reporters. Neither establishes the external link or traffic."""
    for observation_data in (before, after):
        require(
            observation_data["schema"] == V2
            and observation_data["windows_build"] == 26300
            and observation_data["netfx_release"] == 534296
            and observation_data["indicator_total"] == 1
            and observation_data["inventory"]["adapters"]["non_loopback"] == 1,
            "window_guest",
        )
    require(data["stderr"] == b"", "stderr")
    common = dict(run=run_id, case=case)
    selected, active, process, end, status = (
        document(data[name], status=name == "status")
        for name in ("selection", "active", "process", "end", "status")
    )
    opened, ready, closed, recorded = (
        ticks(item.pop("utc", None)) for item in (selected, active, end, status)
    )
    profiles = ["Domain", "Private", "Public"]
    directions = ["Inbound", "Outbound"]
    prefix = "DcaObservation-" + run_id
    network = selected.pop("network", None)
    require(type(network) is dict, "network")
    index = number(network.get("index"), 1)
    exact(
        network,
        count=1,
        status="Disconnected",
        media="Disconnected",
        index=index,
        operational="Down",
    )
    session = number(selected.pop("session", None), 1)
    pins = WINDOW_PINS
    helper = {
        CVNEXT_RETRY_RUN_SHA256: CVNEXT_RETRY_HELPER,
        CVNEXT_ADMISSION_RUN_SHA256: CVNEXT_ADMISSION_HELPER,
    }.get(digest(run_id.encode("ascii")))
    if helper is not None:
        # The event collector is tied to the original stage. No cross-stage joins.
        require(case == "cvnext" and not wfp, "negative_window")
        pins = pins | {"helper": helper}
    exact(
        selected,
        **common,
        **pins,
        binding="CONSOLE_DEV_NONADMIN",
        bus="DENIED",
        hardware="NOT_RUN",
    )
    exact(
        active,
        **common,
        network=network,
        directions=directions,
        rules=prefix,
        state="Enforced",
        profiles=profiles,
    )
    times, worker = policy_events(
        data["events"], common, network, profiles, directions, prefix, session
    )

    code, option = (
        (0, "--ui-state-edit 600")
        if case == "edit"
        else (2, "--runtime-dependency-negative cvnext")
    )
    started = ticks(process.pop("started", None))
    finished = ticks(process.pop("finished", None))
    launcher = number(process.pop("pid", None), 1)
    require(len({worker, launcher, child}) == 3, "process_ids")
    checks = number(process.pop("link_checks", None), 0, deadline + 14)
    runtime = finished - started
    require(
        runtime <= (deadline + 14) * TICKS
        and (runtime <= 3 * TICKS or checks > 0)
        and checks * TICKS <= runtime,
        "runtime",
    )
    exact(
        process,
        **common,
        seconds=deadline,
        option=option,
        exit=code,
        stdout=len(data["launcher"]),
        stderr=0,
    )
    exact(end, **common, network=network, process_exit=code, enforced=True)
    seconds = status.pop("worker_s", None)
    require(
        type(seconds) in (int, float)
        and 0 < seconds < 900
        and abs(seconds * TICKS - (recorded - opened)) <= TICKS,
        "worker_duration",
    )
    exact(
        status,
        **common,
        result="COLLECTED_REQUIRES_OFFLINE_AUDIT",
        failure="",
        line=0,
        quiet=True,
        helper_started=True,
        confirmed_restored=True,
        error_signal=False,
        child=code,
    )
    require(
        opened
        <= times[0]
        <= times[1]
        <= ready
        <= ticks(before["started_utc"])
        <= ticks(before["finished_utc"])
        <= started
        <= start
        <= finish
        <= finished
        <= ticks(after["started_utc"])
        <= ticks(after["finished_utc"])
        <= closed
        <= times[-3]
        <= times[-2]
        <= times[-1]
        <= recorded
        < opened + 900 * TICKS,
        "control_interval",
    )
    return started, recorded


def check_wfp(data, case, process_started, recorded):
    """Check the requested lookback, never assume actual retention or attribution."""
    report = document(data["wfp"], limit=WFP_FILE[1])
    queries = report.pop("queries", None)
    exact(
        report,
        schema="openknx.guest-wfp.v1",
        case=case,
        collector_sha256=WFP_COLLECTOR,
        netsh_sha256=WFP_TOOL,
        report_sha256=WINDOW_PINS["report"].lower(),
        selection_sha256=digest(data["selection"]),
        process_sha256=digest(data["process"]),
        status_sha256=digest(data["status"]),
    )
    require(type(queries) is list and len(queries) == len(WFP_IMAGES), "queries")
    review = []
    previous = recorded
    for query, (image, image_pin) in zip(queries, WFP_IMAGES):
        fields(query, "image image_sha256 started finished seconds length sha256 data")
        require(query["image"] == image and query["image_sha256"] == image_pin, "image")
        start, finish = ticks(query["started"]), ticks(query["finished"])
        seconds = number(query["seconds"], 900, 900)
        require(
            previous <= start <= finish <= start + 10 * TICKS
            and finish - seconds * TICKS <= process_started,
            "query_interval",
        )
        previous = finish
        length = number(query["length"], 1, 65536)
        encoded = query["data"]
        require(type(encoded) is str and len(encoded) == 4 * ((length + 2) // 3), "encoding")
        try:
            raw = base64.b64decode(encoded, validate=True)
        except ValueError:
            raise Invalid("encoding") from None
        require(
            len(raw) == length
            and base64.b64encode(raw).decode("ascii") == encoded
            and digest(raw) == query["sha256"],
            "payload",
        )
        # Keep any other response opaque. It may be an error or an unrelated instance.
        if length != 73 or query["sha256"] != WFP_EMPTY:
            review.append(image)
    return review


def compare(data, run_id, case, *, window=False, wfp=False):
    files = selected_files(window, wfp)
    for key, (_, maximum) in files.items():
        require(key in data and type(data[key]) is bytes and len(data[key]) <= maximum, "missing")
    require(
        isinstance(run_id, str) and re.fullmatch("[a-f0-9]{32}", run_id) and int(run_id, 16),
        "run_id",
    )
    # The independently supplied ID selects the closed window. A different
    # host log must never switch that window back to the earlier prediction.
    observed_conversion = (
        window
        and case == "cvnext"
        and digest(run_id.encode("ascii")) == CVNEXT_ADMISSION_RUN_SHA256
    )
    if observed_conversion:
        require(not wfp, "negative_window")
        require(
            {key: digest(data[key]) for key in FILES | WINDOW_FILES} == OBSERVED_CONVERSION_PINS,
            "observed_conversion_receipts",
        )
    before, after = (observation(data[phase], run_id, phase) for phase in ("before", "after"))
    require(
        before["captures"] is None
        and after["captures"]
        == {key + "_sha256": digest(data[key]) for key in ("before", "original", "launcher")},
        "captures",
    )
    require(
        all(
            before[k] == after[k]
            for k in ("schema", "binding_sha256", "windows_build", "netfx_release")
        ),
        "different_guest",
    )
    require(
        before["inventory"]["install_roots"].get("owned_cleanup")
        == after["inventory"]["install_roots"].get("owned_cleanup"),
        "changed_cleanup",
    )
    expected_pins = host_pins(before["windows_build"], before["netfx_release"])
    start, finish = check_host(
        data["original"], case, expected_pins=expected_pins, observed_conversion=observed_conversion
    )
    deadline, child = check_launcher(
        data["launcher"], case, observed_conversion=observed_conversion
    )
    first, last = ticks(before["started_utc"]), ticks(after["finished_utc"])
    require(
        first
        <= ticks(before["finished_utc"])
        <= start
        <= finish
        <= ticks(after["started_utc"])
        <= last
        and last - first <= 900 * 10000000
        and finish - start <= deadline * 10000000,
        "interval",
    )
    result = {
        "assessment": "LOCAL_CORRESPONDENCE_ONLY",
        "case": case,
        "run_id": run_id,
        "host_pin_sha256": expected_pins,
        "historical_cleanup_matches": before["indicator_total"],
        "external_isolation": "NOT_ESTABLISHED",
        "runtime_authorized": False,
        "receipt_sha256": {k: digest(data[k]) for k in files},
    }
    if observed_conversion:
        result.update(
            negative_observation="CVNEXT_DENIED_WITH_SECONDARY_AUDIT_FAILURES",
            conversion_completed=False,
            startup_healthy=False,
            trace_dispose_returned=True,
            trace_lifetime_passed=False,
            cache_faulted=True,
            secondary_audit_failures=["CONTENT_EXISTS_FINAL_DENIAL", "PRODUCT_MASTER_FINAL_DENIAL"],
        )
    if window:
        started, recorded = check_window(
            data, run_id, case, before, after, start, finish, deadline, child, wfp=wfp
        )
        result.update(guest_controls="LOCAL_RECORDS_ONLY", traffic_observation="NOT_ESTABLISHED")
        if wfp:
            review = check_wfp(data, case, started, recorded)
            result.update(
                wfp_review_images=review,
                wfp_observation=(
                    "POTENTIAL_DIRECT_ACCESS_REVIEW_REQUIRED" if review else "INCONCLUSIVE"
                ),
            )
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("case", choices=["edit", "cvnext"])
    parser.add_argument("run_id")
    parser.add_argument(
        "--window", action="store_true", help="also check both guest control records"
    )
    parser.add_argument(
        "--wfp", action="store_true", help="compare optional WFP observations with --window"
    )
    args = parser.parse_args()
    try:
        data = read_inputs(window=args.window, wfp=args.wfp)
        result = compare(data, args.run_id, args.case, window=args.window, wfp=args.wfp)
    except (OSError, ValueError, OverflowError, RecursionError):
        print("guest_audit.inconclusive", file=sys.stderr)
        return 2
    print(json.dumps(result, sort_keys=True, separators=(",", ":")))
    if args.wfp:
        return 3 if result["wfp_review_images"] else 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
