# SPDX-License-Identifier: Apache-2.0
"""Synthetic package-format checks only. No vendor files or tool execution."""

import gzip
import hashlib
from pathlib import Path
import sys
import unittest
import xml.etree.ElementTree as ET

sys.path.insert(0, str(Path(__file__).resolve().parent))
import administration_contents as contents  # noqa: E402

IDENT = contents.IDENTIFIER
DISTRIBUTION = f'''<?xml version="1.0" encoding="utf-8" standalone="yes"?>
<installer-gui-script minSpecVersion="1">
<pkg-ref id="{IDENT}"><bundle-version/></pkg-ref>
<options customize="never" require-scripts="false" hostArchitectures="arm64"/>
<choices-outline><line choice="default"><line choice="{IDENT}"/></line></choices-outline>
<choice id="default"/><choice id="{IDENT}" visible="false"><pkg-ref id="{IDENT}"/></choice>
<pkg-ref id="{IDENT}" version="0.0.0" onConclusion="none" installKBytes="100" updateKBytes="0">#replacement.pkg</pkg-ref>
</installer-gui-script>'''.encode()
PACKAGE = f'''<?xml version='1.0' encoding='utf-8'?>
<pkg-info overwrite-permissions="false" relocatable="false" identifier="{IDENT}" postinstall-action="none" version="0.0.0" format-version="2" generator-version="InstallCmds-883 (26B131)" install-location="/Library/PrivilegedHelperTools" auth="root">
<payload numberOfFiles="4" installKBytes="100"/>
<bundle-version/><upgrade-bundle/><update-bundle/><atomic-update-bundle/><strict-identifier/><relocate/>
<scripts><preinstall file="./preinstall" timeout="600"/></scripts></pkg-info>'''.encode()


def record(name, data=b"", **changes):
    name = name.encode("utf-8") + b"\0"
    fields = dict(
        dev=0o777777,
        ino=1,
        mode=0o100755,
        uid=0,
        gid=0,
        links=1,
        rdev=0,
        mtime=1,
        namesize=len(name),
        size=len(data),
    )
    fields.update(changes)
    widths = (6, 6, 6, 6, 6, 6, 6, 11, 6, 11)
    header = b"070707" + b"".join(
        f"{value:0{width}o}".encode()
        for value, width in zip(fields.values(), widths, strict=True)
    )
    assert len(header) == 76
    return header + name + data


def trailer():
    return record("TRAILER!!!", dev=0, ino=0, mode=0, mtime=0)


def fixture(scripts):
    names = sorted(contents.SCRIPTS if scripts else contents.PAYLOAD)
    data = {name: ("synthetic-" + name).encode() for name in names}
    parts = [] if scripts else [record(".", mode=0o41755, links=5)]
    parts.extend(
        record(name, data[name], ino=index + (1 if scripts else 2))
        for index, name in enumerate(names)
    )
    pins = {name: hashlib.sha256(value).hexdigest() for name, value in data.items()}
    return parts, pins


class XmlTests(unittest.TestCase):
    def test_exact_tree_and_consistent_size(self):
        self.assertIsNone(contents.check_xml(DISTRIBUTION, PACKAGE))
        contents.check_xml(
            DISTRIBUTION.replace(b'"100"', b'"65536"'),
            PACKAGE.replace(b'"100"', b'"65536"'),
        )

    def test_each_attribute_and_node_is_checked(self):
        for which, blob in enumerate((DISTRIBUTION, PACKAGE)):
            original = ET.fromstring(blob)
            for index, node in enumerate(original.iter()):
                for attribute in (*node.attrib, "unexpected"):
                    root = ET.fromstring(blob)
                    list(root.iter())[index].set(attribute, "unexpected")
                    pair = [DISTRIBUTION, PACKAGE]
                    pair[which] = ET.tostring(root)
                    with (
                        self.subTest(which=which, index=index, attribute=attribute),
                        self.assertRaises(ValueError),
                    ):
                        contents.check_xml(*pair)
                for field in ("tag", "text", "tail"):
                    root = ET.fromstring(blob)
                    setattr(list(root.iter())[index], field, "unexpected")
                    pair = [DISTRIBUTION, PACKAGE]
                    pair[which] = ET.tostring(root)
                    with (
                        self.subTest(which=which, index=index, field=field),
                        self.assertRaises(ValueError),
                    ):
                        contents.check_xml(*pair)

    def test_no_hidden_markup_missing_children_or_invalid_sizes(self):
        for bad in [
            DISTRIBUTION + b"<!--hidden-->",
            b'<!DOCTYPE x [<!ENTITY x "data">]>' + DISTRIBUTION,
            DISTRIBUTION.replace(b"<options", b"<?hidden script?><options"),
            DISTRIBUTION.replace(b"<options", b"<script>run()</script><options"),
            DISTRIBUTION.replace(b"<bundle-version/>", b""),
            DISTRIBUTION.replace(
                b"#replacement.pkg", b"https://example.invalid/payload"
            ),
            b"<" + b"x" * 16_384,
        ]:
            with self.subTest(bad=bad[:20]), self.assertRaises(ValueError):
                contents.check_xml(bad, PACKAGE)
        for size in (b"0", b"001", b"65537", b"-1", b"1.0"):
            with self.subTest(size=size), self.assertRaises(ValueError):
                contents.check_xml(
                    DISTRIBUTION.replace(b'"100"', b'"' + size + b'"'),
                    PACKAGE.replace(b'"100"', b'"' + size + b'"'),
                )
        with self.assertRaises(ValueError):
            contents.check_xml(DISTRIBUTION, PACKAGE.replace(b'"100"', b'"101"'))


class BomTests(unittest.TestCase):
    def test_exact_rows_any_order_and_mutations(self):
        rows = [
            ".\t41755\t0\t0",
            *(f"./{name}\t100755\t0\t0" for name in sorted(contents.PAYLOAD)),
        ]
        for ordered in (rows, rows[::-1]):
            self.assertIsNone(contents.check_bom("\n".join(ordered) + "\n"))
        good = "\n".join(rows) + "\n"
        for bad in [
            good[:-1],
            good + rows[0] + "\n",
            "\n".join(rows[1:]) + "\n",
            good.replace("41755", "41777"),
            good.replace("\t0\t0", "\t1\t0", 1),
            good.replace("\t0\t0", "\t0\t1", 1),
            good.replace("\n", "\r\n"),
            good + "\n",
            good.replace("./", "../", 1),
            good + "é",
        ]:
            with self.subTest(bad=bad[:20]), self.assertRaises(ValueError):
                contents.check_bom(bad)


class ArchiveTests(unittest.TestCase):
    def test_exact_payload_and_scripts(self):
        for scripts in (False, True):
            parts, pins = fixture(scripts)
            self.assertIsNone(
                contents.check_archive(
                    gzip.compress(b"".join(parts) + trailer()), pins, scripts=scripts
                )
            )

    def test_metadata_names_links_and_digest_mutations(self):
        parts, pins = fixture(True)
        first = sorted(pins)[0]
        data = ("synthetic-" + first).encode()
        changes = [
            dict(uid=1),
            dict(gid=1),
            dict(links=2),
            dict(mode=0o120755),
            dict(mode=0o100644),
            dict(dev=0),
            dict(ino=0),
            dict(rdev=1),
        ]
        variants = [
            record(first, data, **change) + parts[1] + trailer() for change in changes
        ]
        variants += [
            record(name, data) + parts[1] + trailer()
            for name in (
                "../preflight",
                "./preflight",
                "/preflight",
                "extra",
                "préflight",
            )
        ]
        variants += [
            parts[0] + parts[0] + trailer(),
            parts[0]
            + record(sorted(pins)[1], ("synthetic-" + sorted(pins)[1]).encode(), ino=1)
            + trailer(),
            b"".join(parts) + record("extra", b"x", ino=3) + trailer(),
            b"".join(parts),
            b"".join(parts) + trailer() + b"\0",
            b"".join(parts) + record("TRAILER!!!", b"x", dev=0, ino=0, mode=0, mtime=0),
            b"07070A" + b"".join(parts)[6:] + trailer(),
        ]
        for raw in variants:
            with self.subTest(raw=raw[:10]), self.assertRaises(ValueError):
                contents.check_archive(gzip.compress(raw), pins, scripts=True)
        for bad in (
            {**pins, "extra": "a" * 64},
            {**pins, first: "0" * 64},
            {**pins, first: "A" * 64},
            {**pins, first: None},
        ):
            with self.assertRaises(ValueError):
                contents.check_archive(
                    gzip.compress(b"".join(parts) + trailer()), bad, scripts=True
                )

    def test_directory_and_trailer_are_specific(self):
        parts, pins = fixture(False)
        for raw in [
            b"".join(parts[1:]) + trailer(),
            record(".", mode=0o40755, links=5) + b"".join(parts[1:]) + trailer(),
            record(".", mode=0o41755, links=2) + b"".join(parts[1:]) + trailer(),
            b"".join(parts)
            + record("TRAILER!!!", dev=0, ino=0, mode=0, mtime=0, links=2),
        ]:
            with self.assertRaises(ValueError):
                contents.check_archive(gzip.compress(raw), pins, scripts=False)
        parts, pins = fixture(True)
        with self.assertRaises(ValueError):
            contents.check_archive(
                gzip.compress(
                    record(".", mode=0o41755, links=5) + b"".join(parts) + trailer()
                ),
                pins,
                scripts=True,
            )

    def test_compression_is_bounded_complete_and_single_member(self):
        parts, pins = fixture(True)
        good = gzip.compress(b"".join(parts) + trailer())
        corrupt = bytearray(good)
        corrupt[-5] ^= 1
        for bad in [
            good[:-1],
            good + b"\0",
            good + good,
            bytes(corrupt),
            b"not gzip",
            gzip.compress(b"x" * (contents.SCRIPTS_LIMIT + 1)),
        ]:
            with self.assertRaises(ValueError):
                contents.check_archive(bad, pins, scripts=True)


if __name__ == "__main__":
    unittest.main()
