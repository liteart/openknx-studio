# SPDX-License-Identifier: Apache-2.0
"""Task-207 wrapper tests with owned reports and a mocked child."""

import base64
import copy
import json
import os
from pathlib import Path
import stat
import unittest
from unittest import mock

import run_probe as probe
import test_group_availability as group
from test_group_availability import DENIAL, reply


def site(caller, name, offset, target, target_name):
    return dict(
        method=caller,
        name=name,
        body_bytes=32,
        offset=offset,
        kind="call",
        target=target,
        target_name=target_name,
        previous=None,
        previous_name=None,
    )


class DialogStartupTests(unittest.TestCase):
    setUp = group.GroupAvailabilityTests.setUp

    def report(self):
        expected = group.GroupAvailabilityTests.report(self)
        expected["operation"] = "static_dca_dialog_startup"
        handler = "ToolStripButtonCommissioning_Click"
        expected["observations"] = {
            "type": "02000046",
            "owner": "Dali.DcaApp.MainDialog",
            "constructor": "0600042B",
            "method_count": 8,
            "body_count": 8,
            "sites": [
                site("0600042B", ".ctor", 1, "0600042C", "OwnedSetup"),
                site("0600042B", ".ctor", 9, "0600042D", "MainDialog_Loaded")
                | dict(kind="ldftn"),
                site("06000447", handler, 2, "06000442", "get_CommissioningView"),
                site("06000447", handler, 7, "06000441", "set_ContentView")
                | dict(previous="06000442", previous_name="get_CommissioningView"),
            ],
            "startup": [
                dict(
                    method="0600042B",
                    name=".ctor",
                    offset=9,
                    kind="ldftn",
                    target="0600042D",
                    target_owner="Dali.DcaApp.MainDialog",
                    target_name="MainDialog_Loaded",
                ),
                dict(
                    method="0600042B",
                    name=".ctor",
                    offset=15,
                    kind="newobj",
                    target="0A000012",
                    target_owner="Owned.Delegate",
                    target_name=".ctor",
                ),
            ],
            "limitations": list(probe.DIALOG_STARTUP_LIMITATIONS),
        }
        return expected

    def invoke(self):
        probe.run(self.stage, self.pwsh, self.output, experiment="dialog-startup")

    def denied(self, result, code="REPORT_SHAPE"):
        self.child.side_effect = [reply(DENIAL), result]
        with self.assertRaisesRegex(probe.ProbeError, code):
            self.invoke()
        self.assertFalse(self.output.exists())

    def test_owned_fixed_profile_reads_one_input_and_keeps_report_private(self):
        data = self.report()
        self.child.side_effect = [reply(DENIAL), reply(data)]
        with mock.patch.object(
            probe, "DIALOG_STARTUP_DIGEST", probe.typed_digest(data["observations"])
        ):
            self.invoke()
        self.assertEqual(json.loads(self.output.read_bytes())["metadata"], data)
        self.assertEqual(stat.S_IMODE(self.output.stat().st_mode), 0o600)
        args, env = self.child.call_args_list[1].args
        self.assertEqual(len(json.loads(env["DCAMETA_INPUTS_JSON"])), 1)
        self.assertEqual(
            Path(env["DCAMETA_WORKER"]).name, "Read-GroupAvailabilityMetadata.ps1"
        )
        self.assertEqual(
            base64.b64decode(args[-1]).decode("utf-16le"),
            probe.PROJECT_ID_COMMAND.rstrip() + " -DialogStartup\n",
        )

    def test_both_denials_required_before_metadata(self):
        for key in ("network_denied", "write_denied"):
            self.child.reset_mock()
            self.child.side_effect = [reply(DENIAL | {key: 1})]
            with self.assertRaisesRegex(probe.ProbeError, "RESTRICTION"):
                self.invoke()
            self.child.assert_called_once()
            self.assertFalse(self.output.exists())

    def test_limits_and_fixed_surface(self):
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
            probe.run(self.stage, self.pwsh, experiment="dialog-startup")
        self.child.assert_not_called()
        self.denied((0, b" " * 16385, b""), "OUTPUT_LIMIT")
        self.denied((0, b"[" * 97, b""), "OUTPUT_LIMIT")
        self.denied((0, b'{"k":1,"k":2}', b""), "INVALID_JSON")
        for other in ("view_selection", "group_query", "group_availability"):
            self.denied(reply(self.report() | {"operation": "static_dca_" + other}))
        bad = self.report()
        bad["inputs"][0]["identity"] = "Owned.Other"
        self.denied(reply(bad))
        os.link(self.target, self.stage / "second")
        self.child.reset_mock()
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.child.assert_not_called()

    def test_wrong_site_or_type_and_ambiguous_order(self):
        for name, value in (
            ("type", "0200003E"),
            ("constructor", "0600042C"),
            ("method_count", True),
            ("method_count", 129),
            ("body_count", 9),
            ("sites", []),
            ("limitations", []),
            ("other", False),
        ):
            record = self.report()
            record["observations"][name] = value
            self.denied(reply(record))
        for key, value in (
            ("method", "04000447"),
            ("body_bytes", True),
            ("offset", 32),
            ("offset", 2),
            ("name", "Owned\nbad"),
            ("kind", "ldstr"),
            ("previous", None),
            ("previous_name", 0),
            ("target", "06000422"),
            ("target_name", "other"),
            ("extra", None),
        ):
            record = self.report()
            record["observations"]["sites"][-1][key] = value
            self.denied(reply(record))
        record = self.report()
        record["observations"]["sites"].reverse()
        self.denied(reply(record))

    def test_startup_sites_require_bounded_ordered_member_identities(self):
        for key, value in (
            ("method", "0A000004"),
            ("name", ".ctor2"),
            ("offset", 9),
            ("kind", "ldstr"),
            ("target", "0A000000"),
            ("target_owner", None),
            ("target_name", ""),
            ("extra", False),
        ):
            record = self.report()
            record["observations"]["startup"][1][key] = value
            self.denied(reply(record))
        record = self.report()
        record["observations"]["startup"] *= 13
        self.denied(reply(record))

    def test_unrecognized_digest_and_each_typed_change_are_refused(self):
        original = self.report()
        self.denied(reply(original), "REPORT_DRIFT")
        digest = probe.typed_digest(original["observations"])
        for key, value in (
            ("target", "0600042E"),
            ("target_name", "OwnedOther"),
            ("offset", 8),
        ):
            record = copy.deepcopy(original)
            record["observations"]["sites"][0][key] = value
            with mock.patch.object(probe, "DIALOG_STARTUP_DIGEST", digest):
                self.denied(reply(record), "REPORT_DRIFT")
