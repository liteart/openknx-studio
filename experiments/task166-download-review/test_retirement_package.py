# SPDX-License-Identifier: Apache-2.0
"""Unprivileged Task-211 tests. No package installer or helper is launched."""

import copy
import os
from pathlib import Path
import runpy
import sys
import tempfile
import unittest
from unittest import mock

M = runpy.run_path(str(Path(__file__).with_name("retirement_package.py")))
C, F, SHA, LEAF = M["C"], M["F"], M["sha"], M["LEAF"]
STAGE, CHECK = "--stage-retirement", "--check-retirement"
PIN = "a" * 64
LOG = ("retirement_graph_sha256=" + M["A"]["GRAPH"] + "\n").encode()


def programs():
    return {
        leaf: {"input_sha256": a * 64, "sha256": b * 64, "cdhash": c * 40}
        for leaf, a, b, c in [(LEAF, "a", "b", "c"), ("preflight", "d", "e", "f")]
    }


class RetirementTests(unittest.TestCase):
    def test_staging_never_accepts_a_pin_and_reopening_requires_one(self):
        parse = M["parse"]
        self.assertEqual(parse([STAGE, "one"]), ("one", None))
        self.assertEqual(parse([CHECK, "one", PIN]), ("one", PIN))
        for bad in (
            [],
            [STAGE],
            [STAGE, "a" * 41],
            [STAGE, "../first"],
            [STAGE, "-x"],
            [STAGE, "first", PIN],
            [CHECK, "first"],
            [CHECK, "first", "0" * 64],
            [CHECK, "first", "A" * 64],
            [CHECK, "first", PIN, "extra"],
            ["--check-administration", "first", PIN],
        ):
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                parse(bad)

    def test_refuses_occupied_or_aliased_paths_without_replacing_anything(self):
        with tempfile.TemporaryDirectory() as temp:
            parent = Path(temp).resolve()
            root = M["reserve"](parent, "one")
            file = root / M["PRODUCT"]
            C["publish"](file, b"prior", 0o600)
            with self.assertRaises(FileExistsError):
                M["reserve"](parent, "one")
            with self.assertRaises(FileExistsError):
                C["publish"](file, b"wrong", 0o600)
            link = parent / "alias"
            link.symlink_to(root)
            with self.assertRaises(ValueError):
                M["reserve"](link, "other")
            self.assertEqual(file.read_bytes(), b"prior")

    def test_rejects_a_foreign_build_graph_and_all_other_scripts(self):
        self.assertEqual(M["check_log"](LOG), SHA(LOG))
        for altered in (
            b"",
            LOG + LOG,
            LOG.replace(b"retirement", b"administration"),
            LOG + LOG.replace(b"retirement", b"foreground"),
            LOG[:-2] + b"0\n",
        ):
            with self.assertRaises(ValueError):
                M["check_log"](altered)
        script = M["preinstall"]()
        self.assertEqual(script.count(b"--replacement-retire"), 1)
        self.assertNotIn(b"@COMPONENT@", script)
        self.assertTrue(
            script.endswith(b'exec "$script_dir/preflight" --replacement-retire\n')
        )
        with (
            mock.patch.object(
                M["P"], "read_snapshot", return_value=script + b"exit 0\n"
            ),
            self.assertRaises(ValueError),
        ):
            M["preinstall"]()

    def test_no_service_device_or_approval_claims_in_canonical_inventory(self):
        inv = M["inventory"]
        doc = inv(programs(), SHA(LOG), PIN)
        self.assertEqual(doc["payload"], ["org.openknxstudio.replacement-retire"])
        self.assertEqual(doc["build"], ["verify.py", "--build-retirement"])
        self.assertEqual(doc["scripts"], ["preflight", "preinstall"])
        self.assertIs(doc["authorization"], False)
        self.assertIs(doc["overwrite_permissions"], False)
        for field in ("archive", "installation", "service_started", "hardware"):
            self.assertEqual(doc[field], "NOT RUN")
        for field in ("input_sha256", "sha256", "cdhash"):
            for wrong in (
                "",
                "0" * 40,
                "f" * 43,
                "F" * 64,
                programs()["preflight"][field],
            ):
                rows = programs()
                rows[LEAF][field] = wrong
                with self.subTest(field=field), self.assertRaises(ValueError):
                    inv(rows, SHA(LOG), PIN)
        rows = programs()
        rows["org.openknxstudio.replacement"] = rows.pop(LEAF)
        with self.assertRaises(ValueError):
            inv(rows, SHA(LOG), PIN)

    def test_untrusted_bytes_never_reach_native_decoders(self):
        # A matching outer inventory pin cannot introduce new claims.
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            data = b"synthetic package"
            original = M["inventory"](programs(), SHA(LOG), SHA(data))
            record = C["encode"](original)
            file = root / M["RECORD"]
            C["publish"](file, record, 0o600)
            C["publish"](root / M["LOG"], LOG, 0o600)
            C["publish"](root / M["PRODUCT"], data, 0o600)
            check = M["verify"]
            inspection = mock.Mock()
            with mock.patch.dict(check.__globals__, {"inspect_product": inspection}):
                for field in (
                    "authorization",
                    "installation",
                    "archive",
                    "editor_commit",
                    "retirement_graph_sha256",
                    "package_sha256",
                    "payload",
                    "extra",
                ):
                    doc = copy.deepcopy(original)
                    doc[field] = True
                    wrong = C["encode"](doc)
                    file.write_bytes(wrong)
                    with self.subTest(field=field), self.assertRaises(ValueError):
                        check(root, SHA(wrong))
                for wrong in (b'{"schema":1,' + record[1:], record + b"\n"):
                    file.write_bytes(wrong)
                    with self.assertRaises(ValueError):
                        check(root, SHA(wrong))
                file.write_bytes(record)
                with self.assertRaises(ValueError):
                    check(root, "1" * 64)
                inspection.assert_not_called()
                self.assertEqual(check(root, SHA(record)), original)
                inspection.assert_called_once()
                inspection.side_effect = lambda *_: (root / M["LOG"]).write_bytes(
                    LOG + b"changed"
                )
                with self.assertRaises(ValueError):
                    check(root, SHA(record))


def real_copies(args):
    name, digest = M["parse"]([CHECK, *args])
    os.umask(0o077)
    os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
    parent = M["ROOT"] / "private/evidence"
    original = parent / (M["PREFIX"] + name)
    verify = M["verify"]
    doc = verify(original, digest)
    log = C["read"](original / M["LOG"], 0o600, F["LOG_LIMIT"])
    package = C["read"](original / M["PRODUCT"], 0o600, M["LIMIT"])
    refused = 0
    for case in (
        "extra",
        "log",
        "truncated",
        "one_byte",
        "missing",
        "symlink",
        "mode",
        "role",
        "cdhash",
        "content",
        "authorization",
        "destination",
        "hidden",
        "hardlink",
    ):
        with tempfile.TemporaryDirectory(
            dir="/private/tmp", prefix="task211-bad-"
        ) as temp:
            root = Path(temp)
            text, product = log, package
            altered = copy.deepcopy(doc)
            rows = altered["programs"]
            match case:
                case "extra":
                    altered["scripts"].append("postinstall")
                case "log":
                    text += b"changed\n"
                case "truncated":
                    product = product[:-1]
                case "one_byte":
                    product = bytes([product[0] ^ 1]) + product[1:]
                case "role":
                    rows[LEAF], rows["preflight"] = rows["preflight"], rows[LEAF]
                case "cdhash":
                    rows[LEAF]["cdhash"] = "9" * 40
                case "content":
                    rows["preflight"]["sha256"] = "8" * 64
                case "authorization":
                    altered["authorization"] = True
                case "destination":
                    altered["location"] = "/Library/LaunchDaemons"
                case "hidden":
                    C["publish"](root / ".extra", b"extra", 0o600)
            # Even a consistent pin for altered claims cannot change the
            # permitted component or the signed identities in its payload.
            raw = C["encode"](altered)
            C["publish"](root / M["RECORD"], raw, 0o600)
            C["publish"](root / M["LOG"], text, 0o600)
            file = root / M["PRODUCT"]
            if case == "symlink":
                file.symlink_to(original / M["PRODUCT"])
            elif case != "missing":
                C["publish"](file, product, 0o644 if case == "mode" else 0o600)
            if case == "hardlink":
                # Keep both links private and outside the original directory.
                folder = root / "candidate"
                folder.mkdir(mode=0o700)
                for entry in (M["PRODUCT"], M["LOG"], M["RECORD"]):
                    (root / entry).rename(folder / entry)
                (root / "alias").hardlink_to(folder / M["PRODUCT"])
                root = folder
            try:
                verify(root, SHA(raw))
            except (ValueError, OSError):
                refused += 1
            else:
                raise AssertionError(case)
    if verify(original, digest) != doc:
        raise AssertionError("Original candidate changed")
    print(f"PASS {refused} modified copies rejected, original reopened")


if __name__ == "__main__":
    if sys.argv[1:2] == ["--with-candidate"]:
        real_copies(sys.argv[2:])
    else:
        unittest.main()
