# SPDX-License-Identifier: Apache-2.0
"""Check fixed routing with owned bytes. Never invoke a metadata worker."""

import base64
import copy
import json
import os
from pathlib import Path
import stat
import sys
import tempfile
import unittest
from unittest import mock

import run_probe as probe


DENIAL = {"powershell_version": "7.6.7", "write_denied": True, "network_denied": True}
MODE = "group-availability"
CANDIDATE = (
    Path(probe.__file__).resolve().parent.parent
    / "dca-integration"
    / "Read-GroupAvailabilityMetadata.ps1"
)


def reply(value):
    return 0, json.dumps(value).encode("ascii"), b""


class GroupAvailabilityTests(unittest.TestCase):
    def setUp(self):
        work = self.enterContext(tempfile.TemporaryDirectory())
        self.stage = Path(work).resolve()
        self.stage.chmod(0o700)
        self.pwsh = self.stage / "owned-worker"
        self.pwsh.write_bytes(b"never executed")
        self.pwsh.chmod(0o700)
        self.target = self.stage / "owned-reference.dll"
        self.target.write_bytes(b"x")
        self.target.chmod(0o600)
        self.pin = (self.target.name, 1, "b" * 64)
        self.output = self.stage / "report.json"
        self.enterContext(mock.patch.object(sys, "platform", "darwin"))
        self.enterContext(mock.patch.object(probe, "PINS", (self.pin, *probe.PINS[1:])))
        self.child = self.enterContext(mock.patch.object(probe, "bounded_child"))

    def invoke(self):
        probe.run(self.stage, self.pwsh, self.output, experiment=MODE)

    def report(self):
        return {
            "schema_version": 1,
            "operation": "static_dca_group_availability",
            "runtime_execution": "NOT_RUN",
            "rights": "UNRESOLVED",
            "inputs": [
                {
                    "filename": self.pin[0],
                    "bytes": 1,
                    "sha256": self.pin[2],
                    "identity": probe.GROUP_IDENTITY,
                }
            ],
            "observations": copy.deepcopy(probe.GROUP_OBSERVATIONS),
        }

    def query(self):
        report = self.report()
        report["operation"] = "static_dca_group_query"
        report["observations"]["query"] = {"observed": 1, "masked": False}
        return report

    def test_query_is_distinct_and_compares_every_field(self):
        fixture = self.query()
        expected = probe.typed_digest(fixture["observations"]["query"])
        with mock.patch.object(probe, "GROUP_QUERY_DIGEST", expected):
            self.child.side_effect = [reply(DENIAL), reply(fixture)]
            probe.run(self.stage, self.pwsh, self.output, experiment="group-query")
            self.assertEqual(json.loads(self.output.read_bytes())["metadata"], fixture)
            self.assertEqual(stat.S_IMODE(self.output.stat().st_mode), 0o600)
            args, env = self.child.call_args_list[1].args
            self.assertEqual(Path(env["DCAMETA_WORKER"]), CANDIDATE)
            self.assertEqual(len(json.loads(env["DCAMETA_INPUTS_JSON"])), 1)
            self.assertEqual(
                base64.b64decode(args[-1]).decode("utf-16le"),
                probe.PROJECT_ID_COMMAND.rstrip() + " -Query\n",
            )
            self.assertIn("::ReadQuery($InputPath,$InputSha256)", CANDIDATE.read_text())
            self.output.unlink()
            for changed in [
                {"observed": True, "masked": False},
                {"observed": 1, "masked": 0},
                {"observed": 1.0, "masked": False},
                {"observed": 1, "masked": True},
                {"observed": 1, "masked": False, "dispatch": True},
                {},
                [],
                None,
            ]:
                item = self.query()
                item["observations"]["query"] = changed
                self.deny_query(reply(item), "REPORT_SHAPE")
            drift = self.query()
            drift["observations"]["availability"]["getter_token"] = "changed"
            self.deny_query(reply(drift), "REPORT_SHAPE")
            self.deny_query(reply(self.report()), "REPORT_SHAPE")
            self.deny(fixture)
        self.deny_query(reply(fixture), "REPORT_SHAPE")

    def deny_query(self, raw, code):
        self.child.side_effect = [reply(DENIAL), raw]
        with self.assertRaisesRegex(probe.ProbeError, code):
            probe.run(self.stage, self.pwsh, self.output, experiment="group-query")
        self.assertFalse(self.output.exists())

    def test_query_refuses_before_worker_or_output(self):
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
            probe.run(self.stage, self.pwsh, experiment="group-query")
        link = self.stage / "extra"
        os.link(self.target, link)
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            probe.run(self.stage, self.pwsh, self.output, experiment="group-query")
        link.unlink()
        self.child.assert_not_called()
        self.child.side_effect = [reply({**DENIAL, "network_denied": 1})]
        with self.assertRaisesRegex(probe.ProbeError, "RESTRICTION"):
            probe.run(self.stage, self.pwsh, self.output, experiment="group-query")
        self.child.assert_called_once()
        for malformed, code in [
            (b"[" * 97, "OUTPUT_LIMIT"),
            (b" " * 16385, "OUTPUT_LIMIT"),
            (b'{"query":{},"query":{}}', "INVALID_JSON"),
        ]:
            self.deny_query((0, malformed, b""), code)

    def test_restrictions_require_true_booleans(self):
        for key in ("write_denied", "network_denied"):
            for value in (1, 1.0, "true", False, None):
                self.child.return_value = reply({**DENIAL, key: value})
                with (
                    self.subTest(key=key, value=value),
                    self.assertRaisesRegex(probe.ProbeError, "^DCAPROBE_RESTRICTION$"),
                ):
                    probe.negative_probes(self.pwsh, {})

    def test_one_pinned_input_two_restricted_calls_private_output(self):
        self.assertIn("::Read($InputPath,$InputSha256)", CANDIDATE.read_text())
        self.child.side_effect = [reply(DENIAL), reply(self.report())]
        self.invoke()
        first, second = self.child.call_args_list
        for call in (first, second):
            self.assertEqual(
                call.args[0][:4],
                ["/usr/bin/sandbox-exec", "-p", probe.PROFILE, str(self.pwsh)],
            )
        self.assertNotIn("DCAMETA_INPUTS_JSON", first.args[1])
        self.assertNotIn("DCAMETA_WORKER", first.args[1])
        self.assertEqual(
            base64.b64decode(first.args[0][-1]).decode("utf-16le"), probe.PROBE_COMMAND
        )
        self.assertEqual(
            base64.b64decode(second.args[0][-1]).decode("utf-16le"),
            probe.PROJECT_ID_COMMAND,
        )
        env = second.args[1]
        self.assertEqual(Path(env["DCAMETA_WORKER"]), CANDIDATE)
        self.assertEqual(
            json.loads(env["DCAMETA_INPUTS_JSON"]),
            [
                {
                    "filename": self.target.name,
                    "bytes": 1,
                    "sha256": self.pin[2],
                    "path": str(self.target),
                }
            ],
        )
        self.assertEqual(
            json.loads(self.output.read_bytes()),
            {"restriction_probes": DENIAL, "metadata": self.report()},
        )
        self.assertEqual(stat.S_IMODE(self.output.stat().st_mode), 0o600)

    def test_no_probe_runs_for_invalid_input_or_output(self):
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
            probe.run(self.stage, self.pwsh, experiment=MODE)
        for bad in (self.target, self.stage.parent / "other", Path("relative.json")):
            with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
                probe.run(self.stage, self.pwsh, bad, experiment=MODE)
        self.output.write_bytes(b"keep")
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_EXISTS"):
            self.invoke()
        self.assertEqual(self.output.read_bytes(), b"keep")
        self.output.unlink()
        self.target.chmod(0o644)
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.target.chmod(0o600)
        self.target.write_bytes(b"too long")
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.target.unlink()
        with self.assertRaises(FileNotFoundError):
            self.invoke()
        self.target.symlink_to(self.pwsh)
        with self.assertRaisesRegex(probe.ProbeError, "LINK_PATH"):
            self.invoke()
        self.target.unlink()
        source = self.stage / "alias"
        source.write_bytes(b"x")
        source.chmod(0o600)
        os.link(source, self.target)
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.child.assert_not_called()

    def test_restriction_failure_stops_before_metadata(self):
        self.child.side_effect = [reply({**DENIAL, "write_denied": False})]
        with self.assertRaisesRegex(probe.ProbeError, "RESTRICTION"):
            self.invoke()
        self.child.assert_called_once()
        self.assertFalse(self.output.exists())

    def test_reject_changed_or_expanded_claims(self):
        for key, value in (
            ("operation", "static_dca_project_id"),
            ("rights", "APPROVED"),
            ("runtime_execution", "PASS"),
            ("extra", {}),
            ("inputs", []),
            ("observations", {}),
        ):
            self.deny({**self.report(), key: value})
        for key, value in (
            ("bytes", True),
            ("sha256", "f" * 64),
            ("identity", "fake"),
            ("filename", "other.dll"),
        ):
            report = self.report()
            report["inputs"][0][key] = value
            self.deny(report)
        for key in list(probe.GROUP_OBSERVATIONS):
            report = self.report()
            del report["observations"][key]
            self.deny(report)
        report = self.report()
        report["observations"]["control"]["connection_id"] = 8.0
        self.deny(report)
        report = self.report()
        report["observations"]["menu"]["command_references"][0]["count"] += 1
        self.deny(report)
        report = self.report()
        report["observations"]["menu"]["command_references"][-1]["count"] = True
        self.deny(report)
        report = self.report()
        report["observations"]["availability"]["preconditions"] = []
        self.deny(report)

    def test_reject_oversized_malformed_or_duplicate_reports(self):
        for payload, code in (
            (b"x" * 16385, "OUTPUT_LIMIT"),
            (b"[" * 2048 + b"]" * 2048, "OUTPUT_LIMIT"),
            (b'{"inputs":[],"inputs":[]}', "INVALID_JSON"),
            (b'{"observations":{"control":1,"control":2}}', "INVALID_JSON"),
        ):
            self.child.side_effect = [reply(DENIAL), (0, payload, b"")]
            with (
                self.subTest(code=code),
                self.assertRaisesRegex(probe.ProbeError, code),
            ):
                self.invoke()
            self.assertFalse(self.output.exists())

    def test_exclusive_output_even_when_another_writer_arrives_during_probe(self):
        def other_writer(argv, env):
            if "DCAMETA_WORKER" not in env:
                return reply(DENIAL)
            self.output.write_bytes(b"retained")
            return reply(self.report())

        self.child.side_effect = other_writer
        with self.assertRaises(FileExistsError):
            self.invoke()
        self.assertEqual(self.output.read_bytes(), b"retained")

    def deny(self, report):
        self.child.side_effect = [reply(DENIAL), reply(report)]
        with self.assertRaises(probe.ProbeError):
            self.invoke()
        self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
