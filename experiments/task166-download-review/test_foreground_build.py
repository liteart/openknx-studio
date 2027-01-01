# SPDX-License-Identifier: Apache-2.0
"""Exercise the build policies without running the resulting tools."""

import importlib.util
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest import mock


def load(name):
    spec = importlib.util.spec_from_file_location(
        name, Path(__file__).with_name(name + ".py")
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


BUILD = load("foreground_build")
VERIFY = load("verify")
TARGETS = (
    "task176-prepare-review",
    "task192-replacement-host",
    "task194-collect-review",
    "task196-replacement-session",
)


def metadata(base, profile=BUILD.FOREGROUND):
    packages = [
        {
            "name": name,
            "id": name,
            "source": None,
            "manifest_path": str(base / folder / "Cargo.toml"),
        }
        for name, folder in profile.local.items()
    ]
    packages[0]["targets"] = [
        {
            "name": name,
            "kind": ["bin"],
            "src_path": str(base / BUILD.LOCAL[BUILD.BROKER] / "src" / source),
        }
        for name, source in profile.commands.items()
    ]
    resolve = {"root": BUILD.BROKER}
    if profile in (BUILD.ADMINISTRATION, BUILD.RETIREMENT, BUILD.CHECKED, BUILD.STOPPED, BUILD.INTERRUPTED, BUILD.REFUSED_CONTROL, BUILD.UNUSED, BUILD.RESTART_UNCERTAIN, BUILD.REFUSED_RESTART, BUILD.RESTART_TIMEOUT, BUILD.UPDATE):
        rev = "287bd5c94644688ac2eb93bf09f10a37bc509e0c"
        packages.append(
            {
                "name": "knust",
                "id": "dpt-only",
                "source": f"git+https://github.com/dphi/knust.git?rev={rev}#{rev}",
            }
        )
        resolve["nodes"] = [{"id": "dpt-only", "features": ["dpt"]}]
    return {"packages": packages, "resolve": resolve}


def tree(base):
    return "".join(
        f"{i}{name} v0 ({base / folder})|features\n"
        for i, (name, folder) in enumerate(BUILD.LOCAL.items())
    ).encode()


class ForegroundBuildTests(unittest.TestCase):
    def test_forbid_any_mixed_or_disconnected_mode(self):
        for extra in (
            {"connected": False},
            {"terminal_only": True},
            {"after_reader": Path("untrusted")},
            {"transfer_only": True},
            {"device_only": True},
            {"connection_only": True},
        ):
            with (
                self.subTest(extra=extra),
                self.assertRaisesRegex(ValueError, "cannot run a proof"),
            ):
                VERIFY.run(**({"connected": True, "build_foreground": True} | extra))
        for bad in ("--device-only", "--transfer-only", "--build-foreground", "path"):
            result = subprocess.run(
                [
                    sys.executable,
                    "-EsB",
                    str(VERIFY.HERE / "verify_connected.py"),
                    "--build-foreground",
                    bad,
                ],
                capture_output=True,
                stdin=subprocess.DEVNULL,
                timeout=5,
                check=False,
            )
            self.assertEqual((result.returncode, result.stdout), (1, b""))
            self.assertIn(b"at most one supported", result.stderr)

    def test_manifest_and_binary_origins_are_checked(self):
        base = Path("/example")
        BUILD.check_commands(base, metadata(base))
        for mistake in (
            "extra",
            "alias",
            "renamed",
            "missing",
            "duplicate",
            "root",
            "test",
        ):
            doc = metadata(base)
            targets = doc["packages"][0]["targets"]
            match mistake:
                case "extra":
                    doc["packages"].append({"name": "knx-sim", "source": None})
                case "alias":
                    doc["packages"][-1]["manifest_path"] = str(
                        base / "alt" / "Cargo.toml"
                    )
                case "renamed":
                    targets[0]["src_path"] = targets[-1]["src_path"]
                case "missing":
                    targets.pop()
                case "duplicate":
                    targets.append(targets[-1])
                case "root":
                    doc["resolve"]["root"] = "knust"
                case "test":
                    targets[-1]["kind"] = ["test"]
            with self.subTest(mistake=mistake), self.assertRaises(ValueError):
                BUILD.check_commands(base, doc)

    def test_graph_keeps_package_features_depth_and_paths(self):
        a, b = Path("/one"), Path("/other-private-root")
        sample = tree(a)
        pinned = BUILD.graph_digest(a, sample)
        self.assertEqual(pinned, BUILD.graph_digest(b, tree(b)))
        for data in (
            sample + b"1knx-sim v0|\n",
            sample.replace(b"|features", b"|features,secure"),
            sample.replace(b"1task", b"2task"),
            sample.replace(b"v0", b"v1"),
        ):
            self.assertNotEqual(pinned, BUILD.graph_digest(a, data))
        for data in (
            b"",
            tree(b),
            tree(a).replace(b"/fork", b"/other"),
            sample + b" (ROOT/fork)",
            sample + b"x" * BUILD.LIMIT,
        ):
            with self.assertRaises(ValueError):
                BUILD.graph_digest(a, data)

    def test_graph_failure_stops_before_build_and_clippy(self):
        def fake_tree(*args, stdout, **kwargs):
            stdout.write(tree(base) + b"1webauthn-authenticator-rs v0|softpasskey\n")

        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            cargo = mock.Mock()
            with (
                mock.patch.object(BUILD.subprocess, "run", fake_tree),
                self.assertRaisesRegex(ValueError, "Unrecognized foreground"),
            ):
                BUILD.build(base, metadata(base), cargo)
            cargo.assert_not_called()

    def test_explicit_bin_targets_without_test_or_peer(self):
        with (
            tempfile.TemporaryDirectory() as directory,
            mock.patch.object(BUILD, "check_graph"),
        ):
            base = Path(directory).resolve()
            cargo = mock.Mock()
            with (
                mock.patch.dict(os.environ, {"CARGO_BUILD_TARGET": "other"}),
                self.assertRaises(ValueError),
            ):
                BUILD.build(base, metadata(base), cargo)
            cargo.assert_not_called()
            with mock.patch("builtins.print"):
                BUILD.build(base, metadata(base), cargo)
            targets = [arg for name in TARGETS for arg in ("--bin", name)]
            self.assertEqual(
                cargo.call_args_list,
                [
                    mock.call("build", "--locked", "--offline", *targets),
                    mock.call(
                        "clippy",
                        "--locked",
                        "--offline",
                        *targets,
                        "--",
                        "-D",
                        "warnings",
                    ),
                ],
            )


class AdministrationBuildTests(unittest.TestCase):
    def test_offline_build_is_exclusive_before_staging(self):
        for name in (
            "connected",
            "device_only",
            "terminal_only",
            "after_reader",
            "connection_only",
            "transfer_only",
            "build_foreground",
            "placement_only",
            "archive_only",
            "failed_diagnostic_only",
            "failed_archive_only",
        ):
            with (
                self.subTest(name=name),
                self.assertRaisesRegex(ValueError, "administration"),
            ):
                VERIFY.run(build_administration=True, **{name: True})
        for bad in (
            "--placement-only",
            "--archive-only",
            "--failed-diagnostic-only",
            "--failed-archive-only",
            "--build-administration",
            "path",
        ):
            result = subprocess.run(
                [
                    sys.executable,
                    "-EsB",
                    str(VERIFY.HERE / "verify.py"),
                    "--build-administration",
                    bad,
                ],
                capture_output=True,
                stdin=subprocess.DEVNULL,
                timeout=5,
                check=False,
            )
            self.assertEqual((result.returncode, result.stdout), (1, b""))
            self.assertIn(b"Expected no argument", result.stderr)

    def test_retirement_excludes_proofs_and_other_candidates(self):
        for mode in (
            "connected",
            "terminal_only",
            "device_only",
            "after_reader",
            "connection_only",
            "transfer_only",
            "build_foreground",
            "placement_only",
            "archive_only",
            "failed_diagnostic_only",
            "failed_archive_only",
            "build_administration",
        ):
            with (
                self.subTest(mode=mode),
                self.assertRaisesRegex(ValueError, "administration"),
            ):
                VERIFY.run(build_retirement=True, **{mode: True})
        for extra in (
            "--build-administration",
            "--build-retirement",
            "--failed-archive-only",
            "path",
        ):
            result = subprocess.run(
                [
                    sys.executable,
                    "-EsB",
                    str(VERIFY.HERE / "verify.py"),
                    "--build-retirement",
                    extra,
                ],
                capture_output=True,
                stdin=subprocess.DEVNULL,
                timeout=5,
                check=False,
            )
            self.assertEqual((result.returncode, result.stdout), (1, b""))
            self.assertIn(b"Expected no argument", result.stderr)

    def test_retirement_rejects_foreground_graph_features_and_swapped_targets(self):
        base, profile = Path("/example"), BUILD.RETIREMENT
        BUILD.check_commands(base, metadata(base, profile), profile)
        for field in (
            "helper",
            "checker",
            "dependency",
            "feature",
            "command",
            "duplicate",
        ):
            doc = metadata(base, profile)
            targets = doc["packages"][0]["targets"]
            match field:
                case "helper":
                    targets[0]["src_path"] = targets[1]["src_path"]
                case "checker":
                    targets[1]["kind"] = ["test"]
                case "dependency":
                    doc["packages"][-1]["source"] += "1"
                case "feature":
                    doc["resolve"]["nodes"][0]["features"].append("secure")
                case "command":
                    targets[0]["name"] = "task199-preserve-diagnostic"
                case "duplicate":
                    targets.append(targets[0].copy())
            with self.subTest(field=field), self.assertRaises(ValueError):
                BUILD.check_commands(base, doc, profile)

        def wrong_graph(*args, stdout, **kwargs):
            stdout.write(tree(base))

        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            doc, cargo = metadata(base, profile), mock.Mock()
            with self.assertRaises(ValueError):
                BUILD.build(base, doc, cargo, retirement=True, administration=True)
            with (
                mock.patch.object(BUILD.subprocess, "run", wrong_graph),
                self.assertRaisesRegex(ValueError, "Unrecognized retirement"),
            ):
                BUILD.build(base, doc, cargo, retirement=True)
            cargo.assert_not_called()
            with (
                mock.patch.object(BUILD, "check_graph") as graph,
                mock.patch("builtins.print") as printed,
            ):
                BUILD.build(base, doc, cargo, retirement=True)
                graph.assert_called_once_with(base, profile)
                printed.assert_called_once_with(
                    "retirement_graph_sha256=" + BUILD.ADMINISTRATION.graph,
                    flush=True,
                )
            targets = [
                "--bin",
                "task210-preserve-failed-diagnostic",
                "--bin",
                "task153-install-preflight",
            ]
            self.assertEqual(
                cargo.call_args_list,
                [
                    mock.call("build", "--locked", "--offline", *targets),
                    mock.call(
                        "clippy",
                        "--locked",
                        "--offline",
                        *targets,
                        "--",
                        "-D",
                        "warnings",
                    ),
                ],
            )

    def test_failure_comparison_stays_separate_from_other_proofs(self):
        for mode in ("connected", "placement_only", "archive_only"):
            with (
                self.subTest(mode=mode),
                self.assertRaisesRegex(ValueError, "one offline proof"),
            ):
                VERIFY.run(failed_diagnostic_only=True, **{mode: True})

    def test_failed_archive_has_a_separate_offline_suite(self):
        for mode in (
            "connected",
            "placement_only",
            "archive_only",
            "failed_diagnostic_only",
        ):
            with (
                self.subTest(mode=mode),
                self.assertRaisesRegex(ValueError, "one offline proof"),
            ):
                VERIFY.run(failed_archive_only=True, **{mode: True})

    def test_requires_only_the_pinned_dpt_dependency_and_exact_origins(self):
        base, profile = Path("/example"), BUILD.ADMINISTRATION
        BUILD.check_commands(base, metadata(base, profile), profile)
        with self.assertRaises(ValueError):
            BUILD.check_commands(base, metadata(base), profile)
        for mistake in (
            "service",
            "source",
            "features",
            "address",
            "duplicate",
            "missing",
            "dev",
        ):
            doc = metadata(base, profile)
            targets = doc["packages"][0]["targets"]
            match mistake:
                case "service":
                    targets[1]["name"] = "task196-replacement-session"
                case "source":
                    targets[0]["src_path"] = targets[-1]["src_path"]
                case "features":
                    doc["resolve"]["nodes"][0]["features"].append("secure")
                case "address":
                    doc["packages"][-1]["source"] += "0"
                case "duplicate":
                    doc["packages"].append(doc["packages"][-1])
                case "missing":
                    del doc["packages"][-1]
                case "dev":
                    targets[-1]["kind"] = ["test"]
            with self.subTest(mistake=mistake), self.assertRaises(ValueError):
                BUILD.check_commands(base, doc, profile)

    def test_administration_graph_and_three_explicit_targets(self):
        def wrong_graph(*args, stdout, **kwargs):
            stdout.write(tree(base))

        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            doc, cargo = metadata(base, BUILD.ADMINISTRATION), mock.Mock()
            with (
                mock.patch.object(BUILD.subprocess, "run", wrong_graph),
                self.assertRaisesRegex(ValueError, "Unrecognized administration"),
            ):
                BUILD.build(base, doc, cargo, administration=True)
            cargo.assert_not_called()
            with (
                mock.patch.object(BUILD, "check_graph") as graph,
                mock.patch("builtins.print") as printed,
            ):
                BUILD.build(base, doc, cargo, administration=True)
                graph.assert_called_once_with(base, BUILD.ADMINISTRATION)
                printed.assert_called_once_with(
                    "administration_graph_sha256=" + BUILD.ADMINISTRATION.graph,
                    flush=True,
                )
            targets = [
                "--bin",
                "task198-place-review",
                "--bin",
                "task199-preserve-diagnostic",
                "--bin",
                "task153-install-preflight",
            ]
            self.assertEqual(
                cargo.call_args_list,
                [
                    mock.call("build", "--locked", "--offline", *targets),
                    mock.call(
                        "clippy",
                        "--locked",
                        "--offline",
                        *targets,
                        "--",
                        "-D",
                        "warnings",
                    ),
                ],
            )


class UpdateBuildTests(unittest.TestCase):
    def test_pinned_update_commands(self):
        self.assertEqual(
            BUILD.UPDATE.commands,
            {
                "task224-update-host": "update_host_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.UPDATE.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.UPDATE.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_retirement",
            "build_administration",
            "update_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_update=True, **{mode: True})


class StoppedBuildTests(unittest.TestCase):
    def test_pinned_stopped_commands(self):
        self.assertEqual(
            BUILD.STOPPED.commands,
            {
                "task218-preserve-stopped": "stopped_preservation_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.STOPPED.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.STOPPED.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_stopped=True, **{mode: True})


class InterruptedBuildTests(unittest.TestCase):
    def test_pinned_interrupted_commands(self):
        self.assertEqual(
            BUILD.INTERRUPTED.commands,
            {
                "task221-preserve-interrupted": "interrupted_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.INTERRUPTED.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.INTERRUPTED.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_interrupted=True, **{mode: True})


class RefusedControlBuildTests(unittest.TestCase):
    def test_pinned_refused_control_commands(self):
        self.assertEqual(
            BUILD.REFUSED_CONTROL.commands,
            {
                "task229-preserve-refused-control": "refused_control_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.REFUSED_CONTROL.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.REFUSED_CONTROL.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_interrupted",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_refused_control=True, **{mode: True})


class UnusedBuildTests(unittest.TestCase):
    def test_pinned_unused_commands(self):
        self.assertEqual(
            BUILD.UNUSED.commands,
            {
                "task231-preserve-unused": "unused_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.UNUSED.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.UNUSED.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_refused_control",
            "unused_archive_only",
            "build_interrupted",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_unused=True, **{mode: True})


class RestartUncertainBuildTests(unittest.TestCase):
    def test_pinned_restart_uncertain_commands(self):
        self.assertEqual(
            BUILD.RESTART_UNCERTAIN.commands,
            {
                "task234-preserve-restart-uncertain": "restart_uncertain_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.RESTART_UNCERTAIN.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.RESTART_UNCERTAIN.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_refused_control",
            "restart_archive_only",
            "unused_archive_only",
            "build_unused",
            "build_interrupted",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_restart_uncertain=True, **{mode: True})


class RefusedRestartBuildTests(unittest.TestCase):
    def test_pinned_refused_restart_commands(self):
        self.assertEqual(
            BUILD.REFUSED_RESTART.commands,
            {
                "task237-preserve-refused-restart": "refused_restart_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.REFUSED_RESTART.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.REFUSED_RESTART.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_refused_control",
            "restart_archive_only",
            "refused_restart_archive_only",
            "build_restart_uncertain",
            "unused_archive_only",
            "build_unused",
            "build_interrupted",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_refused_restart=True, **{mode: True})


class RestartTimeoutBuildTests(unittest.TestCase):
    def test_pinned_restart_timeout_commands(self):
        self.assertEqual(
            BUILD.RESTART_TIMEOUT.commands,
            {
                "task239-preserve-restart-timeout": "restart_timeout_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )
        self.assertEqual(BUILD.RESTART_TIMEOUT.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(BUILD.RESTART_TIMEOUT.local, BUILD.ADMINISTRATION.local)
        for mode in (
            "connected",
            "build_checked",
            "build_stopped",
            "build_refused_control",
            "restart_archive_only",
            "restart_timeout_archive_only",
            "refused_restart_archive_only",
            "build_restart_uncertain",
            "build_refused_restart",
            "unused_archive_only",
            "build_unused",
            "build_interrupted",
            "build_retirement",
            "build_administration",
            "update_only",
            "build_update",
            "checked_archive_only",
            "placement_only",
        ):
            with self.subTest(mode=mode), self.assertRaises(ValueError):
                VERIFY.run(build_restart_timeout=True, **{mode: True})


class CheckedBuildTests(unittest.TestCase):
    def test_checked_profile_selects_only_the_new_helper_and_preflight(self):
        profile = BUILD.CHECKED
        self.assertEqual(profile.name, "checked")
        self.assertEqual(profile.local, BUILD.ADMINISTRATION.local)
        self.assertEqual(profile.graph, BUILD.ADMINISTRATION.graph)
        self.assertEqual(
            profile.commands,
            {
                "task214-preserve-expired-pair": "checked_preservation_main.rs",
                "task153-install-preflight": "install_preflight.rs",
            },
        )

    def test_checked_build_excludes_every_proof_and_other_build(self):
        for mode in (
            "connected",
            "terminal_only",
            "device_only",
            "after_reader",
            "connection_only",
            "transfer_only",
            "build_foreground",
            "placement_only",
            "archive_only",
            "failed_diagnostic_only",
            "failed_archive_only",
            "expired_pair_only",
            "checked_archive_only",
            "build_administration",
            "build_retirement",
        ):
            with (
                self.subTest(mode=mode),
                self.assertRaisesRegex(ValueError, "cannot run a proof"),
            ):
                VERIFY.run(build_checked=True, **{mode: True})
        for mode in ("build_administration", "build_retirement"):
            for proof in ("expired_pair_only", "checked_archive_only"):
                with (
                    self.subTest(mode=mode, proof=proof),
                    self.assertRaisesRegex(ValueError, "cannot run a proof"),
                ):
                    VERIFY.run(**{mode: True, proof: True})
        for extra in (
            "--build-checked",
            "--build-retirement",
            "--build-administration",
            "--checked-archive-only",
            "--expired-pair-only",
            "--placement-only",
            "--archive-only",
            "--failed-archive-only",
            "--failed-diagnostic-only",
            "--build-foreground",
            "path",
            "--build-checked=",
            "--Build-checked",
            "--build-checked ",
        ):
            for arguments in (("--build-checked", extra), (extra, "--build-checked")):
                with self.subTest(arguments=arguments):
                    result = subprocess.run(
                        [
                            sys.executable,
                            "-EsB",
                            str(VERIFY.HERE / "verify.py"),
                            *arguments,
                        ],
                        capture_output=True,
                        stdin=subprocess.DEVNULL,
                        timeout=5,
                        check=False,
                    )
                    self.assertEqual((result.returncode, result.stdout), (1, b""))
                    self.assertIn(b"Expected no argument", result.stderr)

    def test_checked_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.CHECKED, "task214-preserve-expired-pair")

    def test_stopped_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.STOPPED, "task218-preserve-stopped")

    def test_interrupted_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.INTERRUPTED, "task221-preserve-interrupted")

    def test_refused_control_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.REFUSED_CONTROL, "task229-preserve-refused-control")

    def test_unused_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.UNUSED, "task231-preserve-unused")

    def test_restart_uncertain_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.RESTART_UNCERTAIN, "task234-preserve-restart-uncertain")

    def test_refused_restart_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.REFUSED_RESTART, "task237-preserve-refused-restart")

    def test_restart_timeout_build_rejects_changed_origins_features_and_graph(self):
        self.check_archive_build(BUILD.RESTART_TIMEOUT, "task239-preserve-restart-timeout")

    def check_archive_build(self, profile, helper):
        base = Path("/example")
        BUILD.check_commands(base, metadata(base, profile), profile)
        for field in (
            "helper",
            "preflight",
            "dependency",
            "feature",
            "command",
            "duplicate",
            "root",
            "local",
        ):
            doc = metadata(base, profile)
            targets = doc["packages"][0]["targets"]
            match field:
                case "helper":
                    targets[0]["src_path"] = targets[1]["src_path"]
                case "preflight":
                    targets[1]["kind"] = ["test"]
                case "dependency":
                    doc["packages"][-1]["source"] += "1"
                case "feature":
                    doc["resolve"]["nodes"][0]["features"].append("secure")
                case "command":
                    targets[0]["name"] = "task210-preserve-failed-diagnostic"
                case "duplicate":
                    targets.append(targets[0].copy())
                case "root":
                    doc["resolve"]["root"] = "knust"
                case "local":
                    doc["packages"][0]["manifest_path"] += "/alternate"
            with self.subTest(field=field), self.assertRaises(ValueError):
                BUILD.check_commands(base, doc, profile)

        def wrong_graph(*args, stdout, **kwargs):
            stdout.write(tree(base))

        with tempfile.TemporaryDirectory() as directory:
            base = Path(directory).resolve()
            doc, cargo = metadata(base, profile), mock.Mock()
            for other in ("administration", "retirement", "update", "checked", "stopped", "interrupted", "refused_control", "unused", "restart_uncertain", "refused_restart", "restart_timeout"):
                if other == profile.name:
                    continue
                with (
                    self.subTest(other=other),
                    self.assertRaisesRegex(ValueError, "one offline build"),
                ):
                    BUILD.build(base, doc, cargo, **{profile.name: True, other: True})
            with (
                mock.patch.object(BUILD.subprocess, "run", wrong_graph),
                self.assertRaisesRegex(ValueError, f"Unrecognized {profile.name}"),
            ):
                BUILD.build(base, doc, cargo, **{profile.name: True})
            cargo.assert_not_called()
            with (
                mock.patch.object(BUILD, "check_graph") as graph,
                mock.patch("builtins.print") as printed,
            ):
                BUILD.build(base, doc, cargo, **{profile.name: True})
                graph.assert_called_once_with(base, profile)
                printed.assert_called_once_with(
                    profile.name + "_graph_sha256=" + profile.graph, flush=True
                )
            targets = [
                "--bin",
                helper,
                "--bin",
                "task153-install-preflight",
            ]
            self.assertEqual(
                cargo.call_args_list,
                [
                    mock.call("build", "--locked", "--offline", *targets),
                    mock.call(
                        "clippy",
                        "--locked",
                        "--offline",
                        *targets,
                        "--",
                        "-D",
                        "warnings",
                    ),
                ],
            )


if __name__ == "__main__":
    unittest.main()
