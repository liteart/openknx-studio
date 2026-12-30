"""Owned synthetic evidence and opt-in local historical log checks. No Windows invocation or vendor execution."""

import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import audit_guest_run as audit


RUN = "1234" * 8
STAMP = "2026-01-02T13:14:{:02}.0000000Z"
MODE = "original-sdk-product-store-fixture"
EXAMPLE_PINS = [f"PIN name=fixture{i}.dll bytes=23 sha256={'f' * 64}" for i in range(45)]


FINAL_AUDITS = [
    "PROJECT_GUID_AUDIT phase=PROCESS_FINAL get-attempts=0 set-attempts=1 read-commits=0 write-commits=1 fault=False shared-fault=False fixture-only=True values=NOT_LOGGED",
    "CONTENT_EXISTS_AUDIT phase=PROCESS_FINAL aggregate-entries=20 attempts=1 replies=1 fault=False shared-fault=False bound=True lifetime=2 value=False fixture-only=True",
    "PROJECT_CONTENT_AUDIT phase=PROCESS_FINAL attempts=2 replies=2 fault=False denied=0 deny-fault=False lifetime=2 kind=CONTROLLED_DENIAL_REFERENCE",
]


def snapshot(phase):
    inventories = {
        name: {"status": "OBSERVED", "indicators": 0, "examined": 100}
        for name in ("registry", "install_roots", "processes", "services")
    }
    inventories["adapters"] = {
        "status": "OBSERVED",
        "examined": 2,
        "indicators": 0,
        "up": 0,
        "non_loopback": 1,
    }
    start = 5 if phase == "before" else 45
    return {
        "schema": "openknx.guest-observation.v1",
        "phase": phase,
        "run_id": RUN,
        "windows_build": 26200,
        "netfx_release": 533509,
        "started_utc": STAMP.format(start),
        "finished_utc": STAMP.format(start + 1),
        "binding_sha256": "1" * 64,
        "package": {"sha256": audit.PACKAGE, "bytes": 1730085},
        "assembly": {"sha256": audit.ASSEMBLY, "bytes": 452608},
        "inventory": inventories,
        "indicator_total": 0,
        "error_codes": [],
        "captures": None,
        "result": "EVIDENCE_ONLY",
        "scope": "LOCAL_READ_ONLY_NO_ISOLATION_OR_DCA_READINESS_CLAIM",
    }


def with_cleanup(*observations):
    for entry in observations:
        entry.update(schema="openknx.guest-observation.v2", indicator_total=1)
        entry["inventory"]["install_roots"].update(
            indicators=1,
            owned_cleanup={
                "location": "CommonApplicationData/OpenKNX-Temporary-Isolation-20261103/rollback.ps1",
                "sha256": "5afb2a11ede0bbded19fa1687888af193eec5d853c2260e1ac38a04f2b1fe37a",
                "bytes": 282,
                "entries": 1,
                "file_streams": 1,
                "matching_tasks": 0,
                "task_inventory_count": 173,
            },
        )


def fixture(kind):
    lines = [
        f"PROJECT_START mode={MODE} original-constructor-ready=True qualification=NOT_ESTABLISHED",
        *EXAMPLE_PINS,
        "PRODUCT_IMPORT_TEMP_ROOT source=EXACT_LAUNCHER_OWNED_SHORT_ROOT quota=COMBINED_WITH_PRODUCT_SCRATCH cleanup=LAUNCHER_AFTER_EXIT",
    ]
    if kind == "edit":
        lines.extend(
            [
                "PRODUCT_IMPORT_DEPENDENCY_AUDIT allowed=True identity="
                + audit.CVNEXT
                + " held-pin="
                + audit.CONVERTER
                + " detection=after-load prevention=NOT_ESTABLISHED",
                "PRODUCT_IMPORT_DEPENDENCY_RESOLVED identity="
                + audit.CVNEXT
                + " held-pin="
                + audit.CONVERTER
                + " purpose=ORIGINAL_LOCAL_SCHEMA_VERSION_CONVERTER",
                "DCA_UI_BEGIN token=0600001E devices=1 genuine=True application-match=NOT_QUALIFIED bus-capability=NONE",
                "DCA_UI_RETURNED genuine-original-view=True view-type=Dali.DcaApp.MainDialog device-qualified=NOT_ASSERTED",
                "DCA_UI_VISIBLE original-control=True rendered=True hold-seconds=600 close=USER_OR_DEADLINE hardware=NOT_RUN application-match=NOT_QUALIFIED",
                "DCA_STATE_UI_EDIT_BEGIN operation=OWNED_WPF_AUTOMATION target=EXACT_OBSERVED_DESCRIPTION before= requested=T3BlbktOWCBvZmZsaW5lIGZpeHR1cmU= encoding=UTF8_BASE64 SDK-write-checks=ORIGINAL bus-capability=NONE capture=NOT_RUN",
                "DCA_STATE_UI_EDIT_INPUT text-is-requested=True binding-status=Active dirty=True values=SEE_EDIT_BEGIN",
                "DCA_STATE_UI_EDIT_END began=True cell-commit=True row-commit=True valid=True SDK-after=T3BlbktOWCBvZmZsaW5lIGZpeHR1cmU= encoding=UTF8_BASE64 changed=True path=ORIGINAL_WPF_TEXTBOX_ENTER_AND_TAB SDK-read=060013CC direct-SDK-setter=NOT_CALLED capture=NOT_RUN persistence=NOT_ESTABLISHED restart=NOT_RUN hardware=NOT_RUN",
                "DCA_UI_CLOSED visible=True reason=USER_OR_ORIGINAL_CLOSE original-ui=True configuration-acceptance=NOT_ESTABLISHED",
                *FINAL_AUDITS,
                "PROJECT_RESULT exit=0 metadata-only=False qualification=NOT_ESTABLISHED ui=RENDERED_CLOSED state=UI_EDIT_OBSERVED_NOT_CAPTURED hardware=NOT_RUN",
                "SDK_UI_FINAL_REVALIDATION exit=0 checks=EXECUTED healthy-repeat-logs=OMITTED fault-logs=UNCHANGED",
            ]
        )
    else:
        lines.extend(
            [
                "PRODUCT_RUNTIME_DEPENDENCY_DENIED identity="
                + audit.CVNEXT
                + " loader=EXPLICIT_IMPORT_LOADER assembly-load=NOT_RUN ui=NOT_STARTED",
                "PRODUCT_IMPORT_FAILURE stage=CONVERSION type=System.IO.FileNotFoundException hresult=80070002",
                "SDK_WRAPPER_FAILED type=System.IO.FileNotFoundException message=PRODUCT_RUNTIME_DEPENDENCY_DENIED ui=NOT_RUN",
                "PROJECT_EXCEPTION depth=0 type=System.IO.FileNotFoundException hresult=80070002 message=PRODUCT_RUNTIME_DEPENDENCY_DENIED",
                "PROJECT_EXCEPTION depth=0 type=System.IO.IOException hresult=80131620 message=SDK_WRAPPER_FINAL_DENIAL",
                *FINAL_AUDITS,
            ]
        )
    log = "".join(f"{STAMP.format(10 + i // 2)} {line}\n" for i, line in enumerate(lines))
    code = 0 if kind == "edit" else 2
    failure = (
        ""
        if kind == "edit"
        else "PROJECT_FAILURE System.IO.IOException SDK_WRAPPER_FINAL_DENIAL ui=NOT_RUN\r\n"
    )
    deadline = 660 if kind == "edit" else 45
    launch = (
        "LAUNCH_PRODUCT_TEMP created=True root=C:\\SYNTHETIC\\kc-123456789abc owner-marker=EXACT_PER_RUN cleanup=AFTER_CONFIRMED_CHILD_EXIT\n"
        f"LAUNCH_START pid=43 mode={MODE} deadline-seconds={deadline} capture-bytes=65536 descendants=DENIED_BY_JOB_LIMIT active-process-limit=2\n"
        f"{failure}LAUNCH_RESULT reason=EXIT child-exit={code} child-exit-confirmed=true captured-bytes={len(failure)} descendants=DENIED_BY_JOB_LIMIT job-empty-except-launcher=true\n"
        "LAUNCH_PRODUCT_TEMP removed=True files=1 directories=1 bytes=32 evidence=conversion-temp-evidence.txt descendants=DENIED_BY_JOB_LIMIT\n"
    )
    return log, launch


def records(kind, *, edit=lambda data: data, change=lambda before, after: None):
    before, after = snapshot("before"), snapshot("after")
    original, launcher = fixture(kind)
    data = edit({"original": original.encode(), "launcher": launcher.encode()})
    change(before, after)
    data["before"] = json.dumps(before).encode()
    after["captures"] = {k + "_sha256": audit.digest(b) for k, b in data.items()}
    return data | {"after": json.dumps(after).encode()}


class EvidenceTests(unittest.TestCase):
    def audited(self, kind="edit", **kw):
        return audit.compare(records(kind, **kw), RUN, kind)

    def setUp(self):
        selected = audit.digest(("\n".join(EXAMPLE_PINS) + "\n").encode())
        pins = mock.patch.object(audit, "PIN_SET", selected)
        pins.start()
        self.addCleanup(pins.stop)

    def test_pair_never_proves_approval_or_external_isolation(self):
        for kind in ("edit", "cvnext"):
            result = self.audited(kind)
            self.assertEqual(result["assessment"], "LOCAL_CORRESPONDENCE_ONLY")
            self.assertFalse(result["runtime_authorized"])
            self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
            self.assertNotIn("SYNTHETIC", json.dumps(result))

    def test_one_measured_cleanup_is_reported_only_as_local_correspondence(self):
        def empty(before, after):
            for entry in (before, after):
                entry.update(schema="openknx.guest-observation.v2")
                entry["inventory"]["install_roots"]["owned_cleanup"] = None

        for kind in ("cvnext", "edit"):
            for update, count in ((with_cleanup, 1), (empty, 0)):
                result = self.audited(kind, change=update)
                self.assertEqual(result["historical_cleanup_matches"], count)
                self.assertEqual(result["assessment"], "LOCAL_CORRESPONDENCE_ONLY")
                self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
                self.assertFalse(result["runtime_authorized"])

    def test_rejects_other_content_incomplete_inspection_and_ambiguous_numbers(self):
        for field, value in [
            ("location", "LocalApplicationData/OpenKNX-Temporary-Isolation-20261103/rollback.ps1"),
            ("sha256", "a" * 64),
            ("bytes", 281),
            ("entries", 2),
            ("entries", True),
            ("file_streams", 2),
            ("file_streams", True),
            ("matching_tasks", False),
            ("matching_tasks", 1),
            ("task_inventory_count", 0),
            ("task_inventory_count", 4097),
            ("task_inventory_count", True),
            ("approved", True),
            ("matching_tasks", None),
        ]:

            def change(a, b):
                with_cleanup(a, b)
                for entry in (a, b):
                    entry["inventory"]["install_roots"]["owned_cleanup"][field] = value

            with self.subTest(field=field, value=value), self.assertRaises(audit.Invalid):
                self.audited(change=change)

    def test_each_indicator_and_both_observations_have_to_reconcile(self):
        for mutate in [
            lambda row: row.update(schema="openknx.guest-observation.v1"),
            lambda row: row.update(indicator_total=0),
            lambda row: row.update(indicator_total=True),
            lambda row: row["inventory"]["services"].update(indicators=1),
            lambda row: row["inventory"]["install_roots"].update(examined=7),
            lambda row: row["inventory"]["install_roots"].update(indicators=2),
            lambda row: row["inventory"]["install_roots"].update(indicators=0),
            lambda row: row["inventory"]["install_roots"].update(owned_cleanup=None),
            lambda row: row["inventory"]["install_roots"].pop("owned_cleanup"),
            lambda row: row["inventory"]["install_roots"]["owned_cleanup"].pop("entries"),
            lambda row: row["inventory"]["install_roots"]["owned_cleanup"].update(
                task_inventory_count=172
            ),
            lambda row: row["inventory"]["adapters"].update(up=1),
        ]:
            for index in range(2):

                def change(a, b):
                    with_cleanup(a, b)
                    mutate((a, b)[index])

                with self.subTest(side=index, mutate=mutate), self.assertRaises(audit.Invalid):
                    self.audited(change=change)

        def v1_hit(a, b):
            for entry in (a, b):
                entry.update(indicator_total=1)
                entry["inventory"]["install_roots"].update(indicators=1)

        def mixed(a, b):
            a.update(schema="openknx.guest-observation.v2")
            a["inventory"]["install_roots"]["owned_cleanup"] = None

        for change in (v1_hit, mixed, lambda a, b: with_cleanup(a)):
            with self.assertRaises(audit.Invalid):
                self.audited(change=change)

    def test_build_and_framework_select_both_os_pins_together(self):
        def profile(build, release):
            def change(before, after):
                for item in (before, after):
                    item.update(windows_build=build, netfx_release=release)

            return change

        def pins(count):
            def edit(data):
                for i in range(45 - count, 45):
                    data["original"] = data["original"].replace(
                        f"fixture{i}.".encode(), f"changed{i}.".encode()
                    )
                return data

            return edit

        current = profile(26300, 534296)
        old = profile(26200, 533509)
        for change in (
            current,
            profile(26200, 534296),
            profile(26300, 533509),
            profile(26301, 534296),
        ):
            with self.assertRaises(audit.Invalid):
                self.audited(change=change)
        updated = [
            s.replace("fixture", "changed") if i >= 43 else s for i, s in enumerate(EXAMPLE_PINS)
        ]
        expected = audit.digest(("\n".join(updated) + "\n").encode())
        with mock.patch.object(audit, "WINDOWS_26300_PINS", expected):
            for kind in ("edit", "cvnext"):
                result = self.audited(kind, change=current, edit=pins(2))
                self.assertEqual(result["host_pin_sha256"], expected)
                for change, count in [
                    (old, 2),
                    (current, 1),
                    (current, 3),
                    (profile(26300, 533509), 2),
                ]:
                    with self.subTest(kind=kind, count=count), self.assertRaises(audit.Invalid):
                        self.audited(kind, change=change, edit=pins(count))

    def test_scope_and_inventory_changes(self):
        for change in [
            lambda a, b: b.update(run_id="3" * 32),
            lambda a, b: a.update(phase="after"),
            lambda a, b: a["package"].update(sha256="1" * 64),
            lambda a, b: b["assembly"].update(bytes=0),
            lambda a, b: b.update(binding_sha256="3" * 64),
            lambda a, b: b.update(windows_build=27000),
            lambda a, b: a.update(error_codes=["INCOMPLETE"]),
            lambda a, b: a.update(finished_utc=STAMP.format(23)),
            lambda a, b: b.update(started_utc="2026-02-30T00:00:00.0000000Z"),
            lambda a, b: b.update(finished_utc="2026-01-02T13:44:00.0000000Z"),
            lambda a, b: a["inventory"]["registry"].update(status="INCONCLUSIVE"),
            lambda a, b: a["inventory"]["services"].update(indicators=1),
            lambda a, b: a["inventory"]["processes"].update(examined=False),
            lambda a, b: b["inventory"].pop("install_roots"),
            lambda a, b: b["inventory"]["adapters"].update(up=1),
            lambda a, b: a.update(authorization=True),
        ]:
            with self.subTest(change=change), self.assertRaises(audit.Invalid):
                self.audited(change=change)

    def test_converter_evidence_excludes_second_loading_routes(self):
        def insert(messages, after):
            def change(data):
                lines = data["original"].splitlines(keepends=True)
                index = next(i for i, line in enumerate(lines) if audit.CVNEXT.encode() in line)
                prefix = lines[index].partition(b" ")[0] + b" "
                extra = [prefix + message.encode() + b"\n" for message in messages]
                at = index + int(after)
                data["original"] = b"".join(lines[:at] + extra + lines[at:])
                return data

            return change

        # Both call sites in the pinned Windows build share ResolveProductDependency.
        # The CLR path logs a separate request before it can reach the denial.
        request = f"PROJECT_RESOLVE requested={audit.CVNEXT}"
        binding = f"CONTAINER_BINDING_RESOLVE requested={audit.CVNEXT} post-policy={audit.CVNEXT}"
        for kind in ("cvnext", "edit"):
            for after in (True, False):
                for messages in (
                    [request],
                    [binding],
                    [request, binding],
                    [request.lower()],
                    ["PROJECT_RESOLVE requested=Knx.Ets.CvNext"],
                    [f"PROJECT_ASSEMBLY allowed=True identity={audit.CVNEXT}"],
                    [
                        f"PRODUCT_IMPORT_DEPENDENCY_RESOLVED identity=Other held-pin={audit.CONVERTER}"
                    ],
                ):
                    with self.subTest(kind=kind, after=after, messages=messages):
                        with self.assertRaises(audit.Invalid):
                            self.audited(kind, edit=insert(messages, after))
                # Other dependencies still go through the normal resolver.
                result = self.audited(
                    kind, edit=insert(["PROJECT_RESOLVE requested=Other.Assembly"], after)
                )
                self.assertFalse(result["runtime_authorized"])

    def test_corrupt_capture_and_invalid_json(self):
        for key in ("original", "launcher", "before", "after"):
            data = records("edit")
            data[key] += b"\n" if key != "after" else b"{}"
            with self.subTest(key=key), self.assertRaises(audit.Invalid):
                audit.compare(data, RUN, "edit")
        for raw in [b'{"schema":1,"schema":2}', b"[" * 5000, b"123", b"\xff", b'{"a":NaN}']:
            with self.assertRaises(audit.Invalid):
                audit.document(raw)

    def test_false_positives_and_mixed_runs(self):
        for kind, key, old, new in [
            ("edit", "original", b"13:14:10.", b"13:14:50."),
            ("edit", "original", b"fixture42", b"fixture41"),
            ("edit", "original", b"rendered=True", b"rendered=False"),
            ("edit", "launcher", b"reason=EXIT", "reason=EXIT\u2028".encode()),
            ("edit", "launcher", b"LAUNCH_RESULT", b"PROJECT_FAILURE fault\nLAUNCH_RESULT"),
            ("edit", "launcher", b"captured-bytes=0", b"captured-bytes=3"),
            ("edit", "launcher", b"seconds=660", b"seconds=45"),
            ("edit", "original", b"SDK-after=T", b"SDK-after=K"),
            ("edit", "original", b"requested=T", b"requested=K"),
            ("edit", "original", b"EDIT_BEGIN", b"EDIT_BEGONE"),
            ("edit", "original", b"\n", "\u2028".encode()),
            ("edit", "original", b"\n", b"\r"),
            ("cvnext", "launcher", b"PROJECT_FAILURE", b"PROJECT_REFUSAL"),
            ("cvnext", "launcher", b"System.IO.IOException", b"System.NotSupportedException"),
            ("edit", "original", b"genuine-original-view=True", b"genuine-original-view=False"),
            ("edit", "original", b"binding-status=Active", b"binding-status=Unknown"),
            ("edit", "original", b"allowed=True", b"allowed=False"),
            ("cvnext", "original", b"SDK_WRAPPER_FAILED", b"OTHER"),
            ("cvnext", "original", b"CONVERSION type=", b"OTHER type="),
            ("cvnext", "original", b"deny-fault=False", b"deny-fault=True"),
            ("cvnext", "original", b"deny-fault=False ", b""),
            ("cvnext", "original", b"denied=0", b"denied=1"),
            ("cvnext", "original", b"bound=True", b"bound=False"),
            ("cvnext", "original", b"lifetime=2", b"lifetime=0"),
            ("cvnext", "original", b"read-commits=0", b"read-commits=1"),
            ("cvnext", "original", b"aggregate-entries=20", b"aggregate-entries=81"),
            ("cvnext", "original", b"attempts=2 replies=2", b"attempts=2 replies=3"),
            ("cvnext", "original", b"attempts=2 replies=2", b"attempts=17 replies=2"),
            ("cvnext", "original", b"fixture-only=True", b"fixture-only=False"),
            ("edit", "original", b"denied=0", b"denied=1"),
            ("edit", "original", b"replies=1 ", b"replies=2 "),
            ("edit", "original", b"kind=CONTROLLED_DENIAL_REFERENCE", b"kind=OTHER"),
            (
                "cvnext",
                "original",
                b"PRODUCT_RUNTIME_DEPENDENCY_DENIED identity=",
                b"PRODUCT_IMPORT_DEPENDENCY_AUDIT allowed=True identity=Knx.Ets.CvNext,\n2026-01-02T13:14:33.0000000Z PRODUCT_RUNTIME_DEPENDENCY_DENIED identity=",
            ),
            ("cvnext", "original", b"80131620", b"00000000"),
            ("edit", "original", b"row-commit=True", b"row-commit=False"),
            ("edit", "original", b"DCA_UI_CLOSED", b"OTHER"),
            (
                "edit",
                "original",
                b"SDK_UI_FINAL_REVALIDATION exit=0",
                b"SDK_UI_FINAL_REVALIDATION exit=2",
            ),
            ("edit", "launcher", b"reason=EXIT", b"reason=TIMEOUT"),
            (
                "edit",
                "launcher",
                b"job-empty-except-launcher=true",
                b"job-empty-except-launcher=false",
            ),
            ("edit", "launcher", b"removed=True", b"removed=False"),
            ("edit", "launcher", b"kc-123", b"bad123"),
            ("edit", "launcher", b"files=1", b"files=0"),
            ("edit", "launcher", b"directories=1", b"directories=129"),
            ("edit", "launcher", b"bytes=32", b"bytes=31"),
            ("cvnext", "original", b"Knx.Ets.CvNext", b"Knx.Ets.Other"),
            ("cvnext", "original", b"EXPLICIT_IMPORT_LOADER", b"ADMISSION"),
            ("cvnext", "original", b"PROJECT_EXCEPTION depth=0", b"DCA_UI_BEGIN"),
            ("cvnext", "original", b"NOT_STARTED", b"STARTED"),
            ("cvnext", "launcher", b"child-exit=2", b"child-exit=0"),
        ]:

            def corrupt(data):
                self.assertIn(old, data[key])
                data[key] = data[key].replace(old, new, 1)
                return data

            with self.subTest(old=old), self.assertRaises(audit.Invalid):
                self.audited(kind, edit=corrupt)
        with self.assertRaises(audit.Invalid):
            audit.compare(records("edit"), RUN, "cvnext")

    def test_no_follow_and_capped_private_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for key, data in records("edit").items():
                (root / audit.FILES[key][0]).write_bytes(data)
            with mock.patch.object(Path, "cwd", return_value=root):
                self.assertEqual(audit.read_inputs(), records("edit"))
                (root / "after.json").write_bytes(b"x" * 16385)
                with self.assertRaises(audit.Invalid):
                    audit.read_inputs()
                (root / "after.json").unlink()
                (root / "after.json").symlink_to(root / "before.json")
                with self.assertRaises(audit.Invalid):
                    audit.read_inputs()


@unittest.skipUnless(os.environ.get("TASK010_UI_EVIDENCE"), "private historical logs absent")
class HistoricalTests(unittest.TestCase):
    def test_original_edit_and_restore_without_job_containment(self):
        root = Path(os.environ["TASK010_UI_EVIDENCE"])
        for run, original_hash, launcher_hash in [
            (
                "dca012e12701",
                "ea1cdf8b1d0624c7348c48c40edb17d604c26c3a611c5218cf2cf5075350e71c",
                "b446083b516709c55ce66be44b2adbfc4f263126b5842ac9f95098a988d5753e",
            ),
            (
                "dca012a13301",
                "f00fb9605f0ebef5ec04626a5dd47c73f3f176b5319714d17ea316eef572ac03",
                "7e331db55f85a06f7ae44b376c0a5b4bd488367fa760eb4271941332c0474994",
            ),
        ]:
            with self.subTest(run=run):
                local = root / ("run-" + run)
                with (local / "original.log").open("rb") as stream:
                    original = stream.read(65537)
                with (local / "original-driver.stdout.txt").open("rb") as stream:
                    launcher = stream.read(131073)
                self.assertEqual(audit.digest(original), original_hash)
                self.assertEqual(audit.digest(launcher), launcher_hash)
                if run == "dca012e12701":
                    audit.check_host(original, "edit", expected_pins=audit.PIN_SET)
                else:
                    with self.assertRaises(audit.Invalid):
                        audit.check_host(original, "edit", expected_pins=audit.PIN_SET)
                self.assertIn(b"descendants=NOT_CONTAINED", launcher)
                with self.assertRaises(audit.Invalid):
                    audit.check_launcher(launcher, "edit")
