"""Synthetic Task-013 diagnostics. The empty response matches the idle Windows tool."""

import base64
import contextlib
from datetime import datetime, timedelta
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import audit_guest_run as audit
from test_guest_run import EXAMPLE_PINS, RUN, STAMP
from test_guest_window import example, mutate

EMPTY = b'\r\n<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\r\n<netEvents/>\r\n'


def at(seconds):
    start = datetime.fromisoformat(STAMP.format(0))
    return (start + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%S.0000000Z")


def supplement(case="edit", *, extra=0, payloads=(EMPTY, EMPTY), delay=53):
    data = example(case, extra)
    queries = []
    for i, ((image, image_sha256), payload) in enumerate(zip(audit.WFP_IMAGES, payloads)):
        start = delay + extra + i * 2
        queries.append(
            dict(
                image=image,
                image_sha256=image_sha256,
                started=at(start),
                finished=at(start + 1),
                seconds=900,
                length=len(payload),
                sha256=audit.digest(payload),
                data=base64.b64encode(payload).decode("ascii"),
            )
        )
    report = dict(
        schema="openknx.guest-wfp.v1",
        case=case,
        collector_sha256=audit.WFP_COLLECTOR,
        netsh_sha256=audit.WFP_TOOL,
        report_sha256=audit.WINDOW_PINS["report"].lower(),
        selection_sha256=audit.digest(data["selection"]),
        process_sha256=audit.digest(data["process"]),
        status_sha256=audit.digest(data["status"]),
        queries=queries,
    )
    return data | {"wfp": (json.dumps(report) + "\n").encode()}


class WfpTests(unittest.TestCase):
    def setUp(self):
        pins = audit.digest(("\n".join(EXAMPLE_PINS) + "\n").encode())
        replacement = mock.patch.object(audit, "WINDOWS_26300_PINS", pins)
        replacement.start()
        self.addCleanup(replacement.stop)

    def assess(self, data, case="edit"):
        return audit.compare(data, RUN, case, window=True, wfp=True)

    def test_collector_is_the_reviewed_source(self):
        source = Path(__file__).with_name("Get-GuestWfpObservation.ps1")
        self.assertEqual(audit.WFP_COLLECTOR, audit.digest(source.read_bytes()))

    def test_idle_fingerprint_establishes_no_traffic_or_authority(self):
        for case, extra in (("cvnext", -24), ("edit", 570)):
            data = supplement(case, extra=extra)
            result = self.assess(data, case)
            self.assertEqual(result["wfp_observation"], "INCONCLUSIVE")
            self.assertEqual(result["wfp_review_images"], [])
            self.assertEqual(result["traffic_observation"], "NOT_ESTABLISHED")
            self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
            self.assertFalse(result["runtime_authorized"])
            self.assertEqual(
                result["receipt_sha256"], {k: audit.digest(v) for k, v in data.items()}
            )
            self.assertNotIn("wfp_observation", audit.compare(data, RUN, case, window=True))
            with self.assertRaises(audit.Invalid):
                audit.compare(data, RUN, case, wfp=True)

    def test_other_bytes_are_private_and_always_block_for_review(self):
        marker = b"private-test-marker"
        for payloads, indices in [
            ((marker, EMPTY), [0]),
            ((EMPTY, EMPTY.replace(b"\r", b"")), [1]),
            ((b"\xff" * 65536, b"\x00" * 65536), [0, 1]),
        ]:
            result = self.assess(supplement(payloads=payloads))
            self.assertEqual(result["wfp_observation"], "POTENTIAL_DIRECT_ACCESS_REVIEW_REQUIRED")
            self.assertEqual(result["wfp_review_images"], [audit.WFP_IMAGES[i][0] for i in indices])
            self.assertEqual(result["traffic_observation"], "NOT_ESTABLISHED")
            self.assertFalse(result["runtime_authorized"])
            for payload in payloads:
                self.assertNotIn(base64.b64encode(payload).decode(), json.dumps(result))
            self.assertNotIn(marker.decode(), json.dumps(result))

    def test_each_window_record_and_source_digest_must_match(self):
        data = supplement()
        for field in ("collector", "netsh", "report", "selection", "process", "status"):
            with self.subTest(field=field), self.assertRaises(audit.Invalid):
                self.assess(mutate(data, "wfp", [field + "_sha256"], "1" * 64))
        for name in ("selection", "process", "status"):
            with self.subTest(name=name), self.assertRaises(audit.Invalid):
                self.assess(data | {name: data[name] + b" "})
        for key in data:
            with self.subTest(removed=key), self.assertRaises(audit.Invalid):
                self.assess({k: v for k, v in data.items() if k != key})
        altered = mutate(data, "status", ["quiet"], False)
        with self.assertRaises(audit.Invalid):
            self.assess(mutate(altered, "wfp", ["status_sha256"], audit.digest(altered["status"])))

    def test_closed_interval_both_lookbacks_and_serial_order(self):
        data = supplement()
        self.assess(supplement(delay=52))
        self.assess(supplement(delay=905))
        for index, item, value in [
            (0, "started", at(51)),
            (0, "finished", at(52)),
            (1, "started", at(53)),
            (1, "finished", at(66)),
            (1, "finished", at(56)[:-1] + "+00:00"),
            (0, "seconds", 1),
            (1, "seconds", 901),
        ]:
            with self.subTest(item=item, value=value), self.assertRaises(audit.Invalid):
                self.assess(mutate(data, "wfp", ["queries", index, item], value))
        # The first application selector still covers the beginning. The second misses one tick.
        data = supplement(delay=905)
        with self.assertRaises(audit.Invalid):
            self.assess(mutate(data, "wfp", ["queries", 1, "finished"], at(908)[:-2] + "1Z"))

    def test_strict_order_types_schema_length_and_canonical_encoding(self):
        data = supplement()
        queries = json.loads(data["wfp"])["queries"]
        for key, value in [
            ("case", "cvnext"),
            ("schema", "other"),
            ("queries", queries[:1]),
            ("queries", queries[::-1]),
            ("queries", queries * 2),
            ("queries", [queries[0], queries[0]]),
            ("queries", [None, queries[1]]),
        ]:
            with self.subTest(key=key), self.assertRaises(audit.Invalid):
                self.assess(mutate(data, "wfp", [key], value))
        for item, value in [
            ("image_sha256", "2" * 64),
            ("length", True),
            ("length", 72),
            ("sha256", "3" * 64),
            ("data", ["x"]),
            ("data", "!!"),
            ("data", queries[0]["data"][:-3] + "h=="),
            ("data", queries[0]["data"] + "\n"),
        ]:
            with self.subTest(item=item), self.assertRaises(audit.Invalid):
                self.assess(mutate(data, "wfp", ["queries", 0, item], value))
        for invalid in [
            b"",
            b" " * 180225,
            b'{"extra":true,' + data["wfp"][1:],
            b'{"case":"edit",' + data["wfp"][1:],
            supplement(payloads=(EMPTY, b""))["wfp"],
            supplement(payloads=(b"x" * 65537, EMPTY))["wfp"],
        ]:
            with self.subTest(length=len(invalid)), self.assertRaises(audit.Invalid):
                self.assess(data | {"wfp": invalid})

    def test_cli_cannot_silently_fall_back_or_disclose_contents(self):
        def invoke(options, code, valid):
            out, err = io.StringIO(), io.StringIO()
            with (
                mock.patch("sys.argv", ["audit", "edit", RUN, *options]),
                contextlib.redirect_stdout(out),
                contextlib.redirect_stderr(err),
            ):
                self.assertEqual(audit.main(), code)
            if valid:
                self.assertFalse(json.loads(out.getvalue())["runtime_authorized"])
                self.assertEqual(err.getvalue(), "")
            else:
                self.assertEqual(err.getvalue(), "guest_audit.inconclusive\n")
                self.assertEqual(out.getvalue(), "")

        with tempfile.TemporaryDirectory() as directory, contextlib.chdir(directory):
            data = supplement()
            for key, (name, _) in (audit.FILES | audit.WINDOW_FILES).items():
                Path(name).write_bytes(data[key])
            both = ["--window", "--wfp"]
            invoke(both, 2, False)
            path = Path("wfp.json")
            path.symlink_to("process.json")
            invoke(both, 2, False)
            path.unlink()
            path.write_bytes(data["wfp"])
            invoke(["--wfp"], 2, False)
            invoke(both, 2, True)
            path.write_bytes(supplement(payloads=(EMPTY, b"sample"))["wfp"])
            invoke(both, 3, True)
            path.write_bytes(b" " * 180225)
            invoke(both, 2, False)
