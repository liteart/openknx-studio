# SPDX-License-Identifier: Apache-2.0
"""Task-200 negative cases use generated data or disposable private copies."""

import json
import os
from pathlib import Path
import runpy
import sys
import tempfile
import unittest
from unittest import mock
import xml.etree.ElementTree as ET


M = runpy.run_path(str(Path(__file__).with_name("administration_package.py")))
C, F = M["C"], M["F"]
SHA = M["sha"]
PIN = "a" * 64
STAGE = "--stage-administration"
CHECK = "--check-administration"
LOG = ("administration_graph_sha256=" + M["GRAPH"] + "\n").encode()


def table():
    doc = ET.fromstring("<xar><toc><checksum/><creation-time/></toc></xar>")

    def entry(parent, name, kind="file"):
        node = ET.SubElement(parent, "file")
        ET.SubElement(node, "name").text = name
        ET.SubElement(node, "type").text = kind
        if kind == "file":
            data = ET.SubElement(node, "data")
            ET.SubElement(data, "length").text = "5"
            ET.SubElement(data, "size").text = "30"
        return node

    component = entry(doc[0], "replacement.pkg", "directory")
    for name in ("Bom", "PackageInfo", "Payload", "Scripts"):
        node = entry(component, name)
        ET.SubElement(node, "name").text = name
    entry(doc[0], "Distribution")
    return doc


class AdministrationTests(unittest.TestCase):
    def test_cli_requires_both_pins_when_reopening(self):
        parse = M["parse"]
        self.assertEqual(parse([STAGE, "test", "one", PIN]), ("test", "one", PIN, None))
        self.assertEqual(
            parse([CHECK, "test", "one", PIN, PIN]), ("test", "one", PIN, PIN)
        )
        for args in (
            [],
            [STAGE, "name", "one"],
            [CHECK, "test", "one", PIN],
            [STAGE, "test", "one", PIN, PIN],
            [STAGE, "../", "one", PIN],
            [STAGE, "test", "/", PIN],
            [STAGE, "a" * 41, "one", PIN],
            [CHECK, "test", "one", PIN.upper(), PIN],
            [CHECK, "test", "one", PIN, "0" * 64],
            ["--install", "test", "one", PIN],
        ):
            with self.subTest(args=args), self.assertRaises(ValueError):
                parse(args)

    def test_fresh_output_and_parent_only(self):
        with tempfile.TemporaryDirectory() as temp:
            parent = Path(temp).resolve()
            root = M["reserve"](parent, "one")
            marker = root / M["PRODUCT"]
            C["publish"](marker, b"retained", 0o600)
            with self.assertRaises(FileExistsError):
                M["reserve"](parent, "one")
            link = parent / "alias"
            link.symlink_to(root)
            with self.assertRaises(ValueError):
                M["reserve"](link, "new")
            root.chmod(0o770)
            with self.assertRaises(ValueError):
                M["reserve"](root, "new")
            self.assertEqual(marker.read_bytes(), b"retained")

    def test_build_marker_and_template(self):
        self.assertEqual(M["check_log"](LOG), SHA(LOG))
        for data in (
            b"",
            LOG * 2,
            LOG[:-5],
            b"x" + LOG,
            LOG.replace(b"administration", b"foreground"),
        ):
            with self.assertRaises(ValueError):
                M["check_log"](data)
        self.assertTrue(
            M["preinstall"]().endswith(b'"$script_dir/preflight" --replacement\n')
        )
        with (
            mock.patch.object(M["P"], "read_snapshot", return_value=b"@COMPONENT@"),
            self.assertRaises(ValueError),
        ):
            M["preinstall"]()

    def test_outer_archive_has_only_unambiguous_ordinary_members(self):
        check = M["check_table"]
        check(ET.tostring(table()))
        for case in (
            "link",
            "duplicate",
            "alias",
            "distribution",
            "size",
            "unknown_ea",
            "add",
            "script",
        ):
            doc = table()
            node = doc.find("toc/file/file")
            match case:
                case "link":
                    node.find("type").text = "symlink"
                case "duplicate":
                    node.find("name").text = node.findall("name")[1].text = "Scripts"
                case "alias":
                    node.findall("name")[1].text = "../Bom"
                case "distribution":
                    doc.find("toc/file[2]/name").text = "replacement.pkg"
                case "size":
                    node.find("data/size").text = "500000000"
                case "unknown_ea":
                    ET.SubElement(ET.SubElement(node, "ea"), "name").text = "unknown"
                case "add":
                    ET.SubElement(doc[0], "file")
                case "script":
                    ET.SubElement(doc[0], "script")
            with self.subTest(case=case), self.assertRaises(ValueError):
                check(ET.tostring(doc))
        for bad in (b"<!DOCTYPE name>" + ET.tostring(table()), b"x" * 131073):
            with self.assertRaises(ValueError):
                check(bad)

    def test_canonical_claims_checked_before_expansion(self):
        products = {
            leaf: {
                "sha256": str(index) * 64,
                "cdhash": str(index) * 40,
                "input_sha256": str(index) * 64,
            }
            for index, leaf in enumerate(M["PROGRAMS"].values(), start=1)
        }
        host = {key: products[M["HOST"]][key] for key in ("sha256", "cdhash")}
        pkg = b"synthetic placeholder"
        record = M["inventory"](PIN, host, products, SHA(LOG), SHA(pkg))
        encoded = C["encode"](record)
        verify = M["verify"]
        with (
            tempfile.TemporaryDirectory() as temp,
            mock.patch.dict(
                verify.__globals__, {"inspect_product": mock.Mock()}
            ) as scope,
        ):
            root = Path(temp).resolve()
            for leaf, data in (
                (M["LOG"], LOG),
                (M["RECORD"], encoded),
                (M["PRODUCT"], pkg),
            ):
                C["publish"](root / leaf, data, 0o600)
            for case in (
                "missing",
                "authority",
                "product",
                "extra",
                "source",
                "host",
                "duplicate",
                "link",
                "mode",
                "pin",
                "log",
                "foreground",
            ):
                with self.subTest(case=case):
                    doc = json.loads(encoded)
                    expected = SHA(encoded)
                    foreground = PIN
                    name = root / M["RECORD"]
                    extra = root / "extra"
                    match case:
                        case "missing":
                            del doc["programs"]["preflight"]
                        case "authority":
                            doc["authorization"] = True
                        case "product":
                            (root / M["PRODUCT"]).write_bytes(pkg + b"x")
                        case "extra":
                            extra.touch()
                        case "source":
                            doc["editor_tree"] = "c" * 40
                        case "host":
                            doc["programs"][M["HOST"]]["cdhash"] = "c" * 40
                        case "link":
                            os.link(root / M["LOG"], extra)
                            # Isolate the link count from the directory membership check.
                            (root / M["PRODUCT"]).unlink()
                            extra.replace(root / M["PRODUCT"])
                        case "mode":
                            name.chmod(0o644)
                        case "pin":
                            expected = "e" * 64
                        case "foreground":
                            foreground = "f" * 64
                        case "log":
                            (root / M["LOG"]).write_bytes(LOG * 2)
                    data = C["encode"](doc)
                    if case == "duplicate":
                        data = b'{"schema":1,' + data[1:]
                    if data != encoded:
                        name.write_bytes(data)
                        expected = SHA(data)
                    with self.assertRaises((OSError, ValueError, KeyError)):
                        verify(root, expected, foreground, host)
                    scope["inspect_product"].assert_not_called()
                    extra.unlink(missing_ok=True)
                    name.chmod(0o600)
                    name.write_bytes(encoded)
                    (root / M["PRODUCT"]).unlink()
                    C["publish"](root / M["PRODUCT"], pkg, 0o600)
                    (root / M["LOG"]).write_bytes(LOG)


def real_copies(args):
    name, candidate, pin, digest = M["parse"]([CHECK, *args])
    parent = M["ROOT"] / "private/evidence"
    original = parent / ("task200-administration-" + name)
    foreground = parent / ("task197-foreground-" + candidate)
    host = M["host_identity"](
        F["verify"](foreground, pin)["task196-replacement-session"]
    )
    doc = M["verify"](original, digest, pin, host)
    log = C["read"](original / M["LOG"], 0o600, F["LOG_LIMIT"])
    product = C["read"](original / M["PRODUCT"], 0o600, M["LIMIT"])
    refused = 0
    for case in (
        "inventory",
        "log",
        "truncated",
        "one_byte",
        "missing",
        "symlink",
        "role",
        "mode",
        "cdhash",
        "content",
    ):
        with tempfile.TemporaryDirectory(
            dir="/private/tmp", prefix="task200-test-"
        ) as temp:
            root = Path(temp)
            expected = digest
            record = json.loads(C["encode"](doc))
            altered = product
            graph = log
            match case:
                case "inventory":
                    record["authorization"] = True
                case "log":
                    graph += b"x"
                case "truncated":
                    altered = product[:-1]
                case "one_byte":
                    altered = bytes([product[0] ^ 1]) + product[1:]
                case "role":
                    programs = record["programs"]
                    a, b = M["HOST"] + "-archive", M["HOST"] + "-place"
                    programs[a], programs[b] = programs[b], programs[a]
                case "cdhash":
                    record["programs"]["preflight"]["cdhash"] = "7" * 40
                case "content":
                    record["programs"]["preflight"]["sha256"] = "9" * 64
            raw = C["encode"](record)
            if case in {"role", "cdhash", "content"}:
                # Even a consistent inventory digest cannot replace the
                # independent checks against the actual embedded commands.
                expected = SHA(raw)
            C["publish"](root / M["RECORD"], raw, 0o600)
            C["publish"](root / M["LOG"], graph, 0o600)
            if case == "symlink":
                (root / M["PRODUCT"]).symlink_to(original / M["PRODUCT"])
            elif case != "missing":
                C["publish"](
                    root / M["PRODUCT"], altered, 0o644 if case == "mode" else 0o600
                )
            try:
                M["verify"](root, expected, pin, host)
            except (ValueError, OSError):
                refused += 1
            else:
                raise AssertionError(case)
    if M["verify"](original, digest, pin, host) != doc:
        raise AssertionError("original candidate changed")
    print(
        f"PASS {refused} altered or incomplete copies refused and original package reopened"
    )


if __name__ == "__main__":
    if sys.argv[1:2] == ["--with-candidate"]:
        os.umask(0o077)
        os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
        real_copies(sys.argv[2:])
    else:
        unittest.main()
