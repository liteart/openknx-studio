# SPDX-License-Identifier: Apache-2.0
"""Owned-only view-selection wrapper checks. No metadata worker is executed."""

import base64
import copy
import json
import os
import stat
from pathlib import Path
import unittest
from unittest import mock

import run_probe as probe
import test_group_availability as group_tests

DENIAL = group_tests.DENIAL
reply = group_tests.reply


class ViewSelectionTests(unittest.TestCase):
    setUp = group_tests.GroupAvailabilityTests.setUp

    def report(self):
        methods = []
        for role, token, name in zip(
            ("toolbar", "getter", "setter"),
            ("06000447", "06000442", "06000441"),
            (
                "ToolStripButtonCommissioning_Click",
                "get_CommissioningView",
                "set_ContentView",
            ),
            strict=True,
        ):
            methods.append(
                {
                    "role": role,
                    "token": token,
                    "owner": "Dali.DcaApp.MainDialog",
                    "name": name,
                    "attributes": 1,
                    "impl_attributes": 0,
                    "return_type": "Void",
                    "parameter_types": [],
                    "body_bytes": 1,
                    "selected_call_offset": -1,
                    "calls": [],
                    "fields": [],
                    "exception_regions": [],
                }
            )
        return {
            "schema_version": 1,
            "operation": "static_dca_view_selection",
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
            "observations": {
                "types": [
                    {
                        "role": role,
                        "token": token,
                        "name": name,
                        "attributes": 1,
                        "base": None,
                    }
                    for role, token, name in zip(
                        ("main_dialog", "commissioning_view"),
                        ("02000046", "0200003E"),
                        ("Dali.DcaApp.MainDialog", "Dali.DcaApp.CommissioningView"),
                        strict=True,
                    )
                ],
                "methods": methods,
                "unsupported_patterns": [],
                "limitations": list(probe.VIEW_SELECTION_LIMITATIONS),
            },
        }

    def invoke(self):
        probe.run(self.stage, self.pwsh, self.output, experiment="view-selection")

    def deny(self, raw, code="REPORT_SHAPE"):
        self.child.side_effect = [reply(DENIAL), raw]
        with self.assertRaisesRegex(probe.ProbeError, code):
            self.invoke()
        self.assertFalse(self.output.exists())

    def test_owned_success_uses_fixed_worker_and_retains_only_private_report(self):
        fixture = self.report()
        self.child.side_effect = [reply(DENIAL), reply(fixture)]
        with mock.patch.object(
            probe, "VIEW_SELECTION_DIGEST", probe.typed_digest(fixture["observations"])
        ):
            self.invoke()
        retained = json.loads(self.output.read_bytes())
        self.assertEqual(retained["metadata"], fixture)
        self.assertEqual(stat.S_IMODE(self.output.stat().st_mode), 0o600)
        args, env = self.child.call_args_list[1].args
        self.assertEqual(len(json.loads(env["DCAMETA_INPUTS_JSON"])), 1)
        self.assertEqual(
            Path(env["DCAMETA_WORKER"]).name, "Read-GroupAvailabilityMetadata.ps1"
        )
        self.assertEqual(
            base64.b64decode(args[-1]).decode("utf-16le"),
            probe.PROJECT_ID_COMMAND.rstrip() + " -ViewSelection\n",
        )

    def test_owned_digest_drift_refuses_without_diagnostics(self):
        fixture = self.report()
        self.child.side_effect = [reply(DENIAL), reply(fixture)]
        with self.assertRaisesRegex(
            probe.ProbeError, "^DCAPROBE_REPORT_DRIFT$"
        ) as caught:
            self.invoke()
        self.assertFalse(hasattr(caught.exception, "measurement"))
        self.assertFalse(self.output.exists())
        expected = probe.typed_digest(fixture["observations"])
        for key, value in (
            ("return_type", "Boolean"),
            ("attributes", 2),
            ("body_bytes", 2),
        ):
            changed = copy.deepcopy(fixture)
            changed["observations"]["methods"][1][key] = value
            with mock.patch.object(probe, "VIEW_SELECTION_DIGEST", expected):
                self.deny(reply(changed), "REPORT_DRIFT")
        worker = Path(probe.__file__).read_text()
        self.assertNotIn("UnqualifiedViewSelection", worker)
        self.assertNotIn("measurement", worker)

    def test_bad_restrictions_prevent_worker(self):
        for key in ("write_denied", "network_denied"):
            self.child.reset_mock()
            self.child.side_effect = [reply({**DENIAL, key: 1})]
            with self.assertRaisesRegex(probe.ProbeError, "RESTRICTION"):
                self.invoke()
            self.child.assert_called_once()
            self.assertFalse(self.output.exists())

    def test_requires_private_output_before_child(self):
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
            probe.run(self.stage, self.pwsh, experiment="view-selection")
        self.child.assert_not_called()
        link = self.stage / "extra-link"
        os.link(self.target, link)
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.child.assert_not_called()
        self.assertFalse(self.output.exists())

    def test_wrong_image_identity_and_old_profiles_are_rejected(self):
        for key, value in (
            ("identity", "Owned.Other"),
            ("sha256", "0" * 64),
            ("bytes", True),
        ):
            fixture = self.report()
            fixture["inputs"][0][key] = value
            self.deny(reply(fixture), "REPORT_(SHAPE|PINS)")
        for operation in ("static_dca_group_query", "static_dca_group_availability"):
            fixture = self.report()
            fixture["operation"] = operation
            self.deny(reply(fixture))

    def test_fixed_types_methods_and_typed_values(self):
        for section, index, key, value in (
            ("types", 0, "token", "0200003E"),
            ("types", 1, "name", "Owned.Other"),
            ("types", 0, "attributes", True),
            ("methods", 0, "token", "0600035F"),
            ("methods", 1, "name", "Changed"),
            ("methods", 2, "owner", "Owned.Other"),
            ("methods", 1, "body_bytes", 1.0),
            ("methods", 2, "parameter_types", [False]),
            ("methods", 0, "selected_call_offset", 1),
            ("methods", 0, "extra", "unexpected"),
        ):
            fixture = self.report()
            fixture["observations"][section][index][key] = value
            self.deny(reply(fixture))
        for key, value in (
            ("types", []),
            ("methods", []),
            ("unsupported_patterns", ["x", "x"]),
            ("limitations", []),
        ):
            fixture = self.report()
            fixture["observations"][key] = value
            self.deny(reply(fixture))

    def test_member_region_and_output_bounds(self):
        field = {
            "token": "04000001",
            "owner": "Owned.View",
            "name": "Value",
            "attributes": 1,
            "offset": 0,
            "type": "Boolean",
            "access": "write",
        }
        for fields in (
            [field] * 17,
            [{**field, "token": "0400000a"}],
            [{**field, "offset": -1}],
            [{**field, "type": "x" * 2049}],
            [{**field, "access": "execute"}],
        ):
            fixture = self.report()
            fixture["observations"]["methods"][0]["fields"] = copy.deepcopy(fields)
            self.deny(reply(fixture))
        fixture = self.report()
        fixture["observations"]["methods"][0]["exception_regions"] = [{}] * 9
        self.deny(reply(fixture))
        self.deny((0, b"[" * 97, b""), "OUTPUT_LIMIT")
        self.deny((0, b" " * 16385, b""), "OUTPUT_LIMIT")
        self.deny((0, b'{"observations":{},"observations":{}}', b""), "INVALID_JSON")
        self.deny((1, b"private body", b"private diagnostic"), "METADATA_FAILED")


if __name__ == "__main__":
    unittest.main()
