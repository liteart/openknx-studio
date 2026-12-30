"""Synthetic conversion/secondary-fault checks and opt-in exact historical comparison."""

import contextlib
import json
import os
from pathlib import Path
import re
import unittest
from unittest import mock

import audit_guest_run as audit
from test_guest_run import EXAMPLE_PINS, RUN
from test_guest_window import example, mutate


def cascade():
    # Construct synthetic source-format events; no private transcript or identities.
    rows = [
        f"PRODUCT_RUNTIME_DEPENDENCY_DENIED identity={audit.CVNEXT} loader=EXPLICIT_IMPORT_LOADER assembly-load=NOT_RUN ui=NOT_STARTED",
        "PRODUCT_IMPORT_FAILURE stage=CONVERSION type=System.IO.FileNotFoundException hresult=80070002",
    ]
    for i, (owner, token, name) in enumerate(
        (
            ("ProductRuntimeDependencyNegative", "06000002", "BeforeLoad"),
            ("ProjectConstructorProbe", "060001D0", "ResolveProductDependency"),
            ("ProjectConstructorProbe", "060001CF", "LoadProductImportConverter"),
            ("OriginalProductImportProbe", "0600032D", "ConvertArchive"),
        )
    ):
        rows.append(
            f"PRODUCT_IMPORT_EXCEPTION_FRAME index={i} owner={owner} token={token} name={name}"
        )
    rows += [
        "PRODUCT_IMPORT_CLEANUP completed=False fault=True cache-replies=0 created-directories=0 quota=BOUNDARY_CHECKED_NOT_OS_CONTAINED",
        "SDK_WRAPPER_FAILED type=System.IO.FileNotFoundException message=PRODUCT_RUNTIME_DEPENDENCY_DENIED ui=NOT_RUN",
        "PROJECT_EXCEPTION depth=0 type=System.IO.FileNotFoundException hresult=80070002 message=PRODUCT_RUNTIME_DEPENDENCY_DENIED",
        "SDK_EXCEPTION_SITE depth=0 owner=ProductRuntimeDependencyNegative token=06000002 name=BeforeLoad",
        "CONTEXT_PROJECT_DISPOSE_BEGIN attempts=1",
        "GUID_EXTRA_AUDIT allowed=True",
        "CONTEXT_ADAPTER_REPLY fixture=True",
        "CONTEXT_ADAPTER_REPLY fixture=True",
        "SDK_WRITE_FIXTURE_REPLY fixture=True",
        *(["CONTEXT_ADAPTER_REPLY fixture=True", "SDK_WRITE_FIXTURE_REPLY fixture=True"] * 3),
        "STORE_REQUEST_DIAGNOSTIC phase=MESSAGE_SHAPE entry=6 category=FOREIGN_OWNER qualification=UNVERIFIED_CONTRACT_MEMBER declaring-type=Knx.Ets.ObjectModel.IProductStore generic-instantiation=NOT_INSPECTED declaring-type-token=02000052 module-scope=Knx.Ets.ObjectModel.dll module-assembly=Knx.Ets.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159 token=060002E4 name=get_FilePath values=NOT_INSPECTED product-ui-active=False thread=1 caller-origin=UNKNOWN",
    ]
    rows += [
        name + " fixture=True"
        for name in (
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
        )
    ]
    rows[rows.index("CONTEXT_PROJECT_DISPOSE_END fixture=True")] = (
        "CONTEXT_PROJECT_DISPOSE_END attempts=1"
    )
    rows[rows.index("TRACE_DISPOSE_END fixture=True")] = (
        "TRACE_DISPOSE_END returned=True attempts=1"
    )
    rows[rows.index("TRACE_LIFETIME_AUDIT fixture=True")] = (
        "TRACE_LIFETIME_AUDIT passed=False after-managed-disposal=true explicit-dispose-attempted=True"
    )
    rows[rows.index("CACHE_FINAL_AUDIT fixture=True")] = (
        "CACHE_FINAL_AUDIT after-all-managed-disposal=True entries=6 attempts=0 replies=0 faulted=True stream-denied=0 values=NOT_PROVIDED"
    )
    for i, phase in enumerate(("AFTER_ALL_MANAGED_CLEANUP", "PROCESS_FINAL", "PROCESS_FINAL")):
        if i in (0, 2):
            rows += [
                name + f" phase={phase} fault=False"
                for name in (
                    "CONTEXT_ADAPTER_AUDIT",
                    "SDK_WRITE_FIXTURE_AUDIT",
                    "DCA_INITIALIZE_CONTEXT_AUDIT",
                    "SDK_MAPPING_AUDIT",
                    "SDK_HOST_AUDIT",
                    "SDK_HOST_AUDIT",
                    "SDK_KIM_AUDIT",
                )
            ]
            rows += [
                f"PRODUCT_MASTER_REFERENCE_AUDIT phase={phase} bound=False entries=0 replies=0 fault=False ownership=EXTERNAL",
                f"CONTEXT_FINAL_AUDIT phase={phase} fault=False",
            ]
        if i == 2:
            rows.append(
                "PROJECT_EXCEPTION depth=0 type=System.IO.IOException hresult=80131620 message=PRODUCT_MASTER_FINAL_DENIAL"
            )
        rows += [
            f"PROJECT_GUID_AUDIT phase={phase} get-attempts=0 set-attempts=1 read-commits=0 write-commits=1 fault=False shared-fault=True fixture-only=True values=NOT_LOGGED",
            f"CONTENT_EXISTS_AUDIT phase={phase} aggregate-entries=6 attempts=1 replies=1 fault=False shared-fault=True bound=True lifetime=2 value=False fixture-only=True",
            f"PROJECT_CONTENT_AUDIT phase={phase} attempts=1 replies=1 fault=False denied=0 deny-fault=False lifetime=2 kind=CONTROLLED_DENIAL_REFERENCE",
            "PROJECT_EXCEPTION depth=0 type=System.NotSupportedException hresult=80131515 message=CONTENT_EXISTS_FINAL_DENIAL",
        ]
    return rows


def rebind(data):
    data = mutate(data, "process", ["stdout"], len(data["launcher"]))
    return mutate(
        data,
        "after",
        ["captures"],
        {key + "_sha256": audit.digest(data[key]) for key in ("before", "original", "launcher")},
    )


def synthetic():
    data = example("cvnext", -24)
    body = [value for _, value in audit.events(data["original"])]
    body = (
        body[:47]
        + ["CONTEXT_ADAPTER_REPLY fixture=True"] * 9
        + ["SDK_WRITE_FIXTURE_REPLY fixture=True"] * 2
        + cascade()
    )
    data["original"] = "".join(
        "2026-01-02T13:14:10.0000000Z " + row + "\n" for row in body
    ).encode()
    data = mutate(data, "selection", ["helper"], audit.CVNEXT_ADMISSION_HELPER)
    old = b"PROJECT_FAILURE System.IO.IOException SDK_WRAPPER_FINAL_DENIAL ui=NOT_RUN"
    new = b"PROJECT_FAILURE System.NotSupportedException CONTENT_EXISTS_FINAL_DENIAL ui=NOT_RUN"
    data["launcher"] = re.sub(
        rb"captured-bytes=[0-9]+",
        b"captured-bytes=" + str(len(new) + 2).encode(),
        data["launcher"].replace(old, new),
    )
    return rebind(data)


@contextlib.contextmanager
def profile(data):
    with (
        mock.patch.object(audit, "CVNEXT_ADMISSION_RUN_SHA256", audit.digest(RUN.encode())),
        mock.patch.object(
            audit, "OBSERVED_CONVERSION_PINS", {k: audit.digest(v) for k, v in data.items()}
        ),
        mock.patch.object(
            audit, "WINDOWS_26300_PINS", audit.digest(("\n".join(EXAMPLE_PINS) + "\n").encode())
        ),
    ):
        yield


class ConversionTests(unittest.TestCase):
    def test_an_earlier_prediction_cannot_replace_the_closed_window(self):
        predicted = mutate(
            example("cvnext"), "selection", ["helper"], audit.CVNEXT_ADMISSION_HELPER
        )
        with (
            profile(synthetic()),
            self.assertRaisesRegex(audit.Invalid, "observed_conversion_receipts"),
        ):
            audit.compare(predicted, RUN, "cvnext", window=True)

    def test_exact_observation_reports_failures_without_authority(self):
        data = synthetic()
        with profile(data):
            result = audit.compare(data, RUN, "cvnext", window=True)
            self.assertFalse(result["startup_healthy"])
            self.assertTrue(result["trace_dispose_returned"])
            self.assertFalse(result["trace_lifetime_passed"])
            self.assertTrue(result["cache_faulted"])
            self.assertFalse(result["conversion_completed"])
            self.assertFalse(result["runtime_authorized"])
            self.assertEqual(result["guest_controls"], "LOCAL_RECORDS_ONLY")
            self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
            self.assertEqual(
                result["secondary_audit_failures"],
                ["CONTENT_EXISTS_FINAL_DENIAL", "PRODUCT_MASTER_FINAL_DENIAL"],
            )
            for kwargs in ({}, {"window": True, "wfp": True}):
                with self.assertRaises(audit.Invalid):
                    audit.compare(data, RUN, "cvnext", **kwargs)
            with mock.patch.object(audit, "CVNEXT_ADMISSION_RUN_SHA256", "0" * 64):
                with self.assertRaises(audit.Invalid):
                    audit.compare(data, RUN, "cvnext", window=True)

    def test_all_eleven_identities_are_required(self):
        data = synthetic()
        with profile(data):
            for key in data:
                with self.subTest(file=key), self.assertRaises(audit.Invalid):
                    audit.compare(data | {key: data[key] + b" "}, RUN, "cvnext", window=True)

    def test_semantics_reject_mutations_even_with_fresh_fixture_pins(self):
        data = synthetic()
        for old, new in (
            (b"loader=EXPLICIT_IMPORT_LOADER", b"loader=UNKNOWN"),
            (b"stage=CONVERSION", b"stage=IMPORT"),
            (b"name=BeforeLoad", b"name=OtherMethod"),
            (b"completed=False fault=True", b"completed=True fault=False"),
            (b"returned=True attempts=1", b"returned=False attempts=1"),
            (b"passed=False", b"passed=True"),
            (b"faulted=True", b"faulted=False"),
            (b"stream-denied=0", b"stream-denied=1"),
            (b"shared-fault=True", b"shared-fault=False"),
            (b"bound=False entries=0", b"bound=True entries=1"),
            (b"message=PRODUCT_MASTER_FINAL_DENIAL", b"message=SDK_WRAPPER_FINAL_DENIAL"),
            (b"category=FOREIGN_OWNER", b"category=UNKNOWN"),
            (b"fault=False", b"fault=True"),
            (b"PROJECT_EXCEPTION depth=0", b"PROJECT_EXCEPTION depth=1"),
            (
                b"CONTEXT_ADAPTER_REPLY fixture=True\n",
                b"CONTEXT_ADAPTER_REPLY fixture=True\n2026-01-02T13:14:10.0000000Z CONTEXT_ADAPTER_REPLY unexpected=True\n",
            ),
            (b"CONTEXT_PROJECT_DISPOSE_BEGIN", b"UNRELATED_REFUSAL"),
        ):
            changed = rebind(data | {"original": data["original"].replace(old, new)})
            with self.subTest(mutation=old), profile(changed), self.assertRaises(audit.Invalid):
                audit.compare(changed, RUN, "cvnext", window=True)
        rows = data["original"].splitlines(keepends=True)
        for i, row in enumerate(rows):
            if any(
                marker in row
                for marker in (
                    b"PROJECT_EXCEPTION ",
                    b"PRODUCT_IMPORT_FAILURE ",
                    b"PRODUCT_IMPORT_CLEANUP ",
                )
            ):
                changed = rebind(data | {"original": b"".join(rows[:i] + rows[i + 1 :])})
                with self.subTest(missing=i), profile(changed), self.assertRaises(audit.Invalid):
                    audit.compare(changed, RUN, "cvnext", window=True)

    def test_extra_refusals_callbacks_and_exception_duplicates_reject_after_repin(self):
        data = synthetic()
        rows = data["original"].splitlines(keepends=True)
        for extra in (
            b"UNRELATED_REFUSAL unexpected=True",
            b"CONTEXT_ADAPTER_REPLY unexpected=True",
            b"SDK_WRITE_FIXTURE_REPLY unexpected=True",
            b"PROJECT_RESOLVE requested=" + audit.CVNEXT.encode("ascii"),
            b"PRODUCT_IMPORT_DEPENDENCY_AUDIT identity=" + audit.CVNEXT.encode("ascii"),
            b"DCA_UI_BEGIN",
            b"PROJECT_RESULT success=True",
            b"PRODUCT_IMPORT_CONSTRUCTOR_CLEANUP_FAILURE",
            b"EXTRA_AUDIT faulted=True",
        ):
            changed = rebind(
                data
                | {
                    "original": rows[0]
                    + b"2026-01-02T13:14:10.0000000Z "
                    + extra
                    + b"\n"
                    + b"".join(rows[1:])
                }
            )
            with self.subTest(extra=extra), profile(changed), self.assertRaises(audit.Invalid):
                audit.compare(changed, RUN, "cvnext", window=True)
        for i, row in enumerate(rows):
            if b"PROJECT_EXCEPTION " in row:
                changed = rebind(data | {"original": b"".join(rows[:i] + [row] + rows[i:])})
                with self.subTest(duplicate=i), profile(changed), self.assertRaises(audit.Invalid):
                    audit.compare(changed, RUN, "cvnext", window=True)

    def test_guest_window_and_launcher_remain_semantically_required(self):
        data = synthetic()
        for key, field, value in (
            ("status", "confirmed_restored", False),
            ("end", "enforced", False),
            ("process", "link_checks", 0),
            ("selection", "helper", "0" * 64),
        ):
            changed = mutate(data, key, [field], value)
            with self.subTest(field=field), profile(changed), self.assertRaises(audit.Invalid):
                audit.compare(changed, RUN, "cvnext", window=True)
        for old, new in (
            (b"captured-bytes=85", b"captured-bytes=84"),
            (b"CONTENT_EXISTS_FINAL_DENIAL", b"SDK_WRAPPER_FINAL_DENIAL"),
        ):
            changed = rebind(data | {"launcher": data["launcher"].replace(old, new)})
            with self.subTest(launcher=old), profile(changed), self.assertRaises(audit.Invalid):
                audit.compare(changed, RUN, "cvnext", window=True)


@unittest.skipUnless(
    os.environ.get("TASK010_CONVERSION_EVIDENCE"), "approved private window absent"
)
class HistoricalConversionTests(unittest.TestCase):
    def test_exact_eleven_file_negative(self):
        previous = Path.cwd()
        try:
            os.chdir(os.environ["TASK010_CONVERSION_EVIDENCE"])
            data = audit.read_inputs(window=True)
        finally:
            os.chdir(previous)
        run = json.loads(data["selection"])["run"]
        self.assertEqual(audit.digest(run.encode("ascii")), audit.CVNEXT_ADMISSION_RUN_SHA256)
        result = audit.compare(data, run, "cvnext", window=True)
        self.assertEqual(result["receipt_sha256"], audit.OBSERVED_CONVERSION_PINS)
        self.assertFalse(result["runtime_authorized"])
        self.assertFalse(result["startup_healthy"])
        with self.assertRaises(audit.Invalid):
            audit.compare(data, run, "cvnext")
