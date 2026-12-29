# SPDX-License-Identifier: Apache-2.0
"""Pure checks for the one additive arm64 replacement package. No extraction."""

import hashlib
import re
import xml.etree.ElementTree as ET
import zlib

PAYLOAD = frozenset(
    {
        "org.openknxstudio.replacement",
        "org.openknxstudio.replacement-place",
        "org.openknxstudio.replacement-archive",
    }
)
SCRIPTS = frozenset({"preflight", "preinstall"})
IDENTIFIER = "org.openknxstudio.operator.development.replacement"
TOTAL_LIMIT = 64 * 1024 * 1024
PAYLOAD_LIMIT = 48 * 1024 * 1024
SCRIPTS_LIMIT = 2 * 1024 * 1024


def _require(condition):
    if not condition:
        raise ValueError("Unexpected replacement package contents")


def _xml(blob):
    _require(isinstance(blob, bytes) and 0 < len(blob) <= 16_384)
    _require(all(byte in (9, 10, 13) or 32 <= byte <= 126 for byte in blob))
    remainder = blob
    if blob.startswith(b"<?xml"):
        declaration, marker, remainder = blob.partition(b"?>")
        _require(
            marker
            and declaration + marker
            in (
                b'<?xml version="1.0" encoding="utf-8" standalone="yes"?>',
                b"<?xml version='1.0' encoding='utf-8'?>",
            )
        )
    _require(b"<!" not in remainder and b"<?" not in remainder)
    try:
        return ET.fromstring(blob)
    except ET.ParseError as error:
        raise ValueError("Invalid replacement XML") from error


def _node(node, tag, attributes, children=(), text=None):
    _require(
        node.tag == tag and node.attrib == attributes and len(node) == len(children)
    )
    _require(node.text == text if text is not None else not (node.text or "").strip())
    _require(not (node.tail or "").strip())
    for actual, expected in zip(node, children, strict=True):
        _node(actual, *expected)


def check_xml(distribution: bytes, package_info: bytes):
    """Require only the observed package policy and consistent bounded sizes."""
    dist, info = _xml(distribution), _xml(package_info)
    _require(len(info) > 0)
    size = info[0].attrib.get("installKBytes", "")
    _require(
        re.fullmatch(r"[1-9][0-9]{0,4}", size) is not None
        and int(size) <= TOTAL_LIMIT // 1024
    )
    reference = {"id": IDENTIFIER}
    _node(
        dist,
        "installer-gui-script",
        {"minSpecVersion": "1"},
        (
            ("pkg-ref", reference, (("bundle-version", {}),)),
            (
                "options",
                {
                    "customize": "never",
                    "require-scripts": "false",
                    "hostArchitectures": "arm64",
                },
            ),
            (
                "choices-outline",
                {},
                (("line", {"choice": "default"}, (("line", {"choice": IDENTIFIER}),)),),
            ),
            ("choice", {"id": "default"}),
            (
                "choice",
                {"id": IDENTIFIER, "visible": "false"},
                (("pkg-ref", reference),),
            ),
            (
                "pkg-ref",
                {
                    "id": IDENTIFIER,
                    "version": "0.0.0",
                    "onConclusion": "none",
                    "installKBytes": size,
                    "updateKBytes": "0",
                },
                (),
                "#replacement.pkg",
            ),
        ),
    )
    _node(
        info,
        "pkg-info",
        {
            "overwrite-permissions": "false",
            "relocatable": "false",
            "identifier": IDENTIFIER,
            "postinstall-action": "none",
            "version": "0.0.0",
            "format-version": "2",
            "generator-version": "InstallCmds-883 (26B131)",
            "install-location": "/Library/PrivilegedHelperTools",
            "auth": "root",
        },
        (
            ("payload", {"numberOfFiles": "4", "installKBytes": size}),
            *(
                (tag, {})
                for tag in (
                    "bundle-version",
                    "upgrade-bundle",
                    "update-bundle",
                    "atomic-update-bundle",
                    "strict-identifier",
                    "relocate",
                )
            ),
            (
                "scripts",
                {},
                (("preinstall", {"file": "./preinstall", "timeout": "600"}),),
            ),
        ),
    )


def check_bom(text: str):
    """lsbom -p fmug output, with exactly one row per fixed payload object."""
    _require(
        isinstance(text, str)
        and len(text) <= 4096
        and text.isascii()
        and "\r" not in text
        and text.endswith("\n")
    )
    expected = {".\t41755\t0\t0", *(f"./{name}\t100755\t0\t0" for name in PAYLOAD)}
    rows = text[:-1].split("\n")
    _require(len(rows) == len(expected) and set(rows) == expected)


def check_archive(blob: bytes, expected: dict[str, str], *, scripts: bool):
    """Verify one bounded gzip/odc stream entirely in memory, never extract."""
    _require(type(scripts) is bool and isinstance(expected, dict))
    names = SCRIPTS if scripts else PAYLOAD
    _require(
        set(expected) == names
        and all(
            isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value)
            for value in expected.values()
        )
    )
    _require(isinstance(blob, bytes) and 0 < len(blob) < TOTAL_LIMIT)
    cap = min(SCRIPTS_LIMIT if scripts else PAYLOAD_LIMIT, TOTAL_LIMIT - len(blob))
    try:
        decoder = zlib.decompressobj(31)
        raw = decoder.decompress(blob, cap + 1)
        _require(
            len(raw) <= cap
            and decoder.eof
            and not decoder.unconsumed_tail
            and not decoder.unused_data
        )
    except zlib.error as error:
        raise ValueError("Invalid replacement archive compression") from error
    cursor, seen, identities = 0, set(), set()
    widths = (6, 6, 6, 6, 6, 6, 6, 11, 6, 11)
    for _ in range(len(names) + (1 if scripts else 2)):
        header = raw[cursor : cursor + 76]
        _require(len(header) == 76 and header[:6] == b"070707")
        fields, offset = [], 6
        for width in widths:
            field = header[offset : offset + width]
            _require(all(48 <= byte <= 55 for byte in field))
            fields.append(int(field, 8))
            offset += width
        dev, ino, mode, uid, gid, links, rdev, _mtime, name_size, size = fields
        cursor += 76
        _require(1 <= name_size <= 128 and cursor + name_size + size <= len(raw))
        encoded = raw[cursor : cursor + name_size]
        _require(
            encoded[-1:] == b"\0"
            and b"\0" not in encoded[:-1]
            and encoded[:-1].isascii()
        )
        name = encoded[:-1].decode("ascii")
        cursor += name_size
        if name == "TRAILER!!!":
            _require(
                fields == [0, 0, 0, 0, 0, 1, 0, 0, 11, 0]
                and cursor == len(raw)
                and seen == set(names) | (set() if scripts else {"."})
            )
            return
        _require(
            name not in seen
            and dev == 0o777777
            and ino > 0
            and (dev, ino) not in identities
            and uid == gid == rdev == 0
        )
        if name == ".":
            _require(
                not scripts
                and not seen
                and mode == 0o41755
                and size == 0
                and links == 5
            )
        else:
            _require(name in names and mode == 0o100755 and links == 1 and size > 0)
            _require(
                hashlib.sha256(raw[cursor : cursor + size]).hexdigest()
                == expected[name]
            )
        seen.add(name)
        identities.add((dev, ino))
        cursor += size
    raise ValueError("Missing replacement archive trailer")
