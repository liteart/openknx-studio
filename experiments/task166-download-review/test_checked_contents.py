# SPDX-License-Identifier: Apache-2.0
"""Task-215 package policy tests with generated records only."""

import gzip
import hashlib
from pathlib import Path
import runpy
import unittest
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
M = runpy.run_path(str(HERE / "checked_contents.py"))
FIXTURE = runpy.run_path(str(HERE / "test_administration_contents.py"))
TABLE = runpy.run_path(str(HERE / "test_administration_package.py"))["table"]
LEAF = "org.openknxstudio.replacement-checked"
IDENT = b"org.openknxstudio.operator.development.replacement-checked"
RECORD = FIXTURE["record"]


def metadata():
    original = FIXTURE["IDENT"].encode("ascii")
    dist = (
        FIXTURE["DISTRIBUTION"]
        .replace(original, IDENT)
        .replace(b"#replacement.pkg", b"#replacement-checked.pkg")
    )
    info = (
        FIXTURE["PACKAGE"]
        .replace(original, IDENT)
        .replace(b'numberOfFiles="4"', b'numberOfFiles="2"')
    )
    return dist, info


class CheckedContentsTests(unittest.TestCase):
    def test_fixed_install_location_architecture_and_no_postinstall(self):
        dist, info = metadata()
        check = M["check_xml"]
        check(dist, info)
        for original, old, new in (
            (dist, IDENT, IDENT + b"-other"),
            (dist, b"arm64", b"x86_64"),
            (dist, b"#replacement-checked.pkg", b"#replacement.pkg"),
            (dist, b'installKBytes="100"', b'installKBytes="500"'),
            (dist, b"<options ", b"<script>launch()</script><options "),
            (info, b'overwrite-permissions="false"', b'overwrite-permissions="true"'),
            (info, b'numberOfFiles="2"', b'numberOfFiles="4"'),
            (info, b"PrivilegedHelperTools", b"LaunchDaemons"),
            (info, b"./preinstall", b"../preinstall"),
            (info, b"</scripts>", b'<postinstall file="./postinstall"/></scripts>'),
            (info, b"<pkg-info", b"<!DOCTYPE pkg-info><pkg-info"),
        ):
            other = original.replace(old, new, 1)
            self.assertNotEqual(other, original)
            with self.subTest(field=old), self.assertRaises(ValueError):
                check(other, info) if original is dist else check(dist, other)
        with self.assertRaises(ValueError):
            check(FIXTURE["DISTRIBUTION"], FIXTURE["PACKAGE"])

    def test_two_exact_bom_rows(self):
        check = M["check_bom"]
        text = f".\t41755\t0\t0\n./{LEAF}\t100755\t0\t0\n"
        check(text)
        for bad in (
            text + text,
            text[:-1],
            text.replace("0\t0", "0\t1"),
            text.replace("41755", "40755"),
            text.replace("100755", "100775"),
            text.replace(LEAF, LEAF + "-other"),
            text.replace("./", "../"),
        ):
            with self.assertRaises(ValueError):
                check(bad)

    def test_only_one_bounded_component_and_no_ambiguous_archive_names(self):
        xml = ET.tostring(TABLE()).replace(
            b"replacement.pkg", b"replacement-checked.pkg"
        )
        check = M["check_table"]
        check(xml)
        for old, new in (
            (b"replacement-checked.pkg", b"replacement.pkg"),
            (b"Bom", b"../Bom"),
            (b"Scripts", b"Payload"),
            (b"file</type>", b"symlink</type>"),
            (b"<size>30", b"<size>100000000"),
            (b"<length>5", b"<length>0"),
            (b"</data>", b"</data><link>4</link>"),
            (b"</data>", b"</data><file/>"),
            (b"<xar>", b"<!DOCTYPE xar><xar>"),
        ):
            bad = xml.replace(old, new, 1)
            self.assertNotEqual(bad, xml)
            with self.subTest(old=old), self.assertRaises(ValueError):
                check(bad)

    def test_only_the_reviewed_executable_and_exact_directory(self):
        root = RECORD(".", mode=0o41755, links=3)
        data = b"one local command"
        leaf = RECORD(LEAF, data, ino=2)
        end = FIXTURE["trailer"]()
        pin = hashlib.sha256(data).hexdigest()
        raw = root + leaf + end
        check = M["check_payload"]
        check(gzip.compress(raw), pin)
        for entry in (
            RECORD(LEAF, data, ino=1),
            RECORD(LEAF, data, ino=2, uid=1),
            RECORD(LEAF, data, ino=2, gid=1),
            RECORD(LEAF, data, ino=2, mode=0o120755),
            RECORD(LEAF, data, ino=2, mode=0o104755),
            RECORD(LEAF, data, ino=2, links=2),
            RECORD(LEAF, data, ino=2, rdev=10),
            RECORD(LEAF, b"other", ino=2),
            RECORD("../" + LEAF, data, ino=2),
            RECORD(LEAF + "\0", data, ino=2),
            RECORD(LEAF, data, ino=2, size=2**32),
            leaf + leaf,
            b"",
            end + leaf,
        ):
            with self.assertRaises(ValueError):
                check(gzip.compress(root + entry + end), pin)
        for bad in (
            gzip.compress(raw) + gzip.compress(raw),
            gzip.compress(raw)[:-1],
            b"malformed",
            gzip.compress(raw[:-1]),
            gzip.compress(raw + b"x"),
            gzip.compress(leaf + end),
            gzip.compress(RECORD(".", mode=0o40755, links=3) + leaf + end),
            gzip.compress(RECORD(".", mode=0o41755, links=5) + leaf + end),
            gzip.compress(raw.replace(b"070707", b"070701", 1)),
        ):
            with self.assertRaises(ValueError):
                check(bad, pin)
        with self.assertRaises(ValueError):
            check(gzip.compress(raw), "b" * 64)


if __name__ == "__main__":
    unittest.main()
