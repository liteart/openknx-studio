# SPDX-License-Identifier: Apache-2.0
"""Owned schema and routing tests. No original inputs or worker execution."""

import base64
import copy
import json
import os
from pathlib import Path
import sys
import tempfile
import unittest
from unittest import mock

import run_probe as probe


DENIAL = {"powershell_version": "7.6.7", "write_denied": True, "network_denied": True}


def reply(report):
    return 0, json.dumps(report).encode(), b""


def method(role, token, owner, name):
    return {
        "role": role,
        "assembly": "Knx.Ets.ObjectModel",
        "token": token,
        "owner": owner,
        "name": name,
        "return_type": "Void",
        "parameters": [],
        "body": {
            "disposition": "NOT_SELECTED",
            "calls": [],
            "fields": [],
            "conditional_branches": 0,
            "constants": [],
        },
    }


class SdkAddressTests(unittest.TestCase):
    def setUp(self):
        self.stage = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.stage.chmod(0o700)
        self.pwsh = self.stage / "owned-worker"
        self.pwsh.write_bytes(b"never executed")
        self.pwsh.chmod(0o700)
        self.pins = []
        for name in ("sdk.dll", "model.dll"):
            path = self.stage / name
            path.write_bytes(b"x")
            path.chmod(0o600)
            self.pins.append((name, 1, "b" * 64))
        self.enterContext(
            mock.patch.object(probe, "SDK_STATIC_FACTORIES_PIN", self.pins[0])
        )
        self.enterContext(mock.patch.object(probe, "OBJECT_MODEL_PIN", self.pins[1]))
        self.enterContext(mock.patch.object(sys, "platform", "darwin"))
        self.child = self.enterContext(mock.patch.object(probe, "bounded_child"))
        self.output = self.stage / "result.json"
        self.enterContext(
            mock.patch.object(
                probe,
                "SDK_ADDRESS_REPORT_SHA256",
                probe.sdk_address_digest(self.report()),
            )
        )

    def report(self):
        identities = (probe.SDK_STATIC_FACTORIES_IDENTITY, probe.OBJECT_MODEL_IDENTITY)
        return {
            "schema_version": 1,
            "operation": "static_dca_sdk_address",
            "runtime_execution": "NOT_RUN",
            "rights": "UNRESOLVED",
            "inputs": [
                {"filename": p[0], "bytes": p[1], "sha256": p[2], "identity": i}
                for p, i in zip(self.pins, identities, strict=True)
            ],
            "methods": [
                method(
                    "hardware_capability",
                    "060090B1",
                    "Knx.Ets.ObjectModel.Caching.HardwareInfo",
                    "get_HasIndividualAddress",
                ),
                method(
                    "fixture_factory",
                    "0600014F",
                    "Knx.Ets.ObjectModel.Factory",
                    "CreateDevice",
                ),
                method(
                    "device_constructor",
                    "06001A68",
                    "Knx.Ets.ObjectModel.Project.Device",
                    ".ctor",
                ),
            ],
            "unresolved": [
                a
                + ": declared HasIndividualAddress getter absent. Inherited or external paths are unexamined."
                for a in ("Knx.Ets.Sdk", "Knx.Ets.ObjectModel")
            ],
            "limitations": copy.deepcopy(probe.SDK_ADDRESS_LIMITATIONS),
        }

    def invoke(self):
        probe.run(self.stage, self.pwsh, self.output, experiment="sdk-address")

    def test_owned_positive_is_two_restricted_calls_with_fixed_pair(self):
        report = self.report()
        self.child.side_effect = [reply(DENIAL), reply(report)]
        self.invoke()
        self.assertEqual(self.child.call_count, 2)
        first, second = self.child.call_args_list
        for call in (first, second):
            self.assertEqual(
                call.args[0][:4],
                ["/usr/bin/sandbox-exec", "-p", probe.PROFILE, str(self.pwsh)],
            )
        self.assertEqual(
            base64.b64decode(second.args[0][-1]).decode("utf-16le"),
            probe.SDK_ADDRESS_COMMAND,
        )
        env = second.args[1]
        self.assertTrue(
            env["DCAMETA_WORKER"].endswith(
                "/dca-integration/Read-SdkAddressMetadata.ps1"
            )
        )
        self.assertEqual(
            [p["filename"] for p in json.loads(env["DCAMETA_INPUTS_JSON"])],
            [p[0] for p in self.pins],
        )
        self.assertEqual(
            json.loads(self.output.read_bytes()),
            {"restriction_probes": DENIAL, "metadata": report},
        )
        self.assertEqual(self.output.stat().st_mode & 0o777, 0o600)

    def test_presence_declaration_is_an_observation_not_runtime_success(self):
        report = self.report()
        selected = method(
            "sdk_getter",
            "06000001",
            "Knx.Ets.Sdk.Project.Device",
            "get_HasIndividualAddress",
        )
        selected["assembly"] = "Knx.Ets.Sdk"
        selected["return_type"] = "Boolean"
        report["methods"].insert(0, selected)
        report["unresolved"].pop(0)
        with mock.patch.object(
            probe, "SDK_ADDRESS_REPORT_SHA256", probe.sdk_address_digest(report)
        ):
            probe.check_sdk_address(report)
        report["runtime_execution"] = "PASS"
        with self.assertRaises(probe.ProbeError):
            probe.check_sdk_address(report)

    def test_valid_shape_changes_still_refuse_report_drift(self):
        report = self.report()
        report["methods"][0]["return_type"] = "Boolean"
        with self.assertRaisesRegex(probe.ProbeError, "REPORT_DRIFT"):
            probe.check_sdk_address(report)

    def test_restriction_failure_stops_before_metadata(self):
        self.child.return_value = reply({**DENIAL, "write_denied": False})
        with self.assertRaisesRegex(probe.ProbeError, "RESTRICTION"):
            self.invoke()
        self.child.assert_called_once()
        self.assertFalse(self.output.exists())

    def test_inputs_output_and_hardlinks_rejected_before_children(self):
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_PATH"):
            probe.run(self.stage, self.pwsh, experiment="sdk-address")
        target = self.stage / self.pins[1][0]
        target.chmod(0o644)
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        target.chmod(0o600)
        self.output.write_bytes(b"retain")
        with self.assertRaisesRegex(probe.ProbeError, "OUTPUT_EXISTS"):
            self.invoke()
        self.output.unlink()
        os.link(target, self.stage / "alias")
        with self.assertRaisesRegex(probe.ProbeError, "INPUT_ATTRIBUTES"):
            self.invoke()
        self.child.assert_not_called()

    def test_only_owned_allowlisted_error_codes_are_exposed(self):
        for stderr, expected in (
            (
                b"DCAADDRESS_TYPE_DEPTH: Static address observation failed.",
                "SDK_ADDRESS_TYPE_DEPTH",
            ),
            (b"some private diagnostic", "METADATA_FAILED"),
            (b"DCAADDRESS_ARBITRARY: other text", "METADATA_FAILED"),
        ):
            self.child.side_effect = [reply(DENIAL), (1, b"", stderr)]
            with (
                self.subTest(stderr=stderr),
                self.assertRaisesRegex(probe.ProbeError, expected),
            ):
                self.invoke()
            self.assertFalse(self.output.exists())

    def test_strict_schema_and_bounded_relationships(self):
        report = self.report()
        mutants = []
        for key, value in (
            ("schema_version", True),
            ("rights", "APPROVED"),
            ("unresolved", []),
            ("methods", []),
            ("extra", 1),
            ("limitations", []),
        ):
            mutants.append({**report, key: value})
        for key, value in (("token", "06000150"), ("owner", "Other"), ("extra", [])):
            changed = copy.deepcopy(report)
            changed["methods"][1][key] = value
            mutants.append(changed)
        for key, value in (
            ("conditional_branches", True),
            ("calls", [{}]),
            ("constants", [{}]),
            ("constants", ["OTHER_INT32"]),
            ("extra", 0),
        ):
            changed = copy.deepcopy(report)
            changed["methods"][0]["body"][key] = value
            mutants.append(changed)
        for changed in mutants:
            with self.subTest(changed=changed), self.assertRaises(probe.ProbeError):
                probe.check_sdk_address(changed)

    def test_malformed_duplicate_or_oversized_reports(self):
        for payload, code in (
            (b"x" * 32769, "OUTPUT_LIMIT"),
            (b"[" * 513, "OUTPUT_LIMIT"),
            (b'{"methods":[],"methods":[]}', "INVALID_JSON"),
        ):
            self.child.side_effect = [reply(DENIAL), (0, payload, b"")]
            with (
                self.subTest(code=code),
                self.assertRaisesRegex(probe.ProbeError, code),
            ):
                self.invoke()
            self.assertFalse(self.output.exists())


if __name__ == "__main__":
    unittest.main()
