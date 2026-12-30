# SPDX-License-Identifier: Apache-2.0
"""Read-only checks for the one-helper component. No extraction or execution."""

import hashlib
from pathlib import Path
import re
import runpy
import xml.etree.ElementTree as ET
import zlib

NAME = "replacement-retire"
COMPONENT = NAME + ".pkg"
IDENTIFIER = "org.openknxstudio.operator.development." + NAME
LOCATION = "/Library/PrivilegedHelperTools"
LEAF = "org.openknxstudio." + NAME
LIMIT = 32 * 1024 * 1024
BOUNDS = {
    "Distribution": 16384,
    "PackageInfo": 16384,
    "Bom": 262144,
    "Payload": LIMIT,
    "Scripts": 2 * 1024 * 1024,
}


def require(ok):
    if not ok:
        raise ValueError("Unexpected retirement component")


# Reuse the exact Task-200 XML reader and script archive policy. Its
# immutable three-helper payload and its installer remain independently usable.
prior = Path(__file__).resolve().with_name("administration_contents.py")
require(not prior.is_symlink() and prior.is_file() and prior.stat().st_size < 131072)
require(
    hashlib.sha256(prior.read_bytes()).hexdigest()
    == "34cb9c8774ce7b7cf6a19a7a96936462e042496a1c45d565d5599735b8eb1d70"
)
BASE = runpy.run_path(str(prior))


def check_xml(distribution, package_info):
    dist, info = (BASE["_xml"](blob) for blob in (distribution, package_info))
    size = info.find("payload")
    require(size is not None)
    size = size.get("installKBytes", "")
    require(re.fullmatch("[1-9][0-9]{0,4}", size) and int(size) <= LIMIT // 1024)
    ref = {"id": IDENTIFIER}
    BASE["_node"](
        dist,
        "installer-gui-script",
        {"minSpecVersion": "1"},
        (
            ("pkg-ref", ref, (("bundle-version", {}),)),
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
            ("choice", {**ref, "visible": "false"}, (("pkg-ref", ref),)),
            (
                "pkg-ref",
                {
                    **ref,
                    "version": "0.0.0",
                    "onConclusion": "none",
                    "installKBytes": size,
                    "updateKBytes": "0",
                },
                (),
                "#" + COMPONENT,
            ),
        ),
    )
    BASE["_node"](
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
            "install-location": LOCATION,
            "auth": "root",
        },
        (
            ("payload", {"numberOfFiles": "2", "installKBytes": size}),
            *(
                (name, {})
                for name in (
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


def check_bom(text):
    expected = {".\t41755\t0\t0", f"./{LEAF}\t100755\t0\t0"}
    require(
        type(text) is str and len(text) < 512 and text.isascii() and text.endswith("\n")
    )
    lines = text[:-1].split("\n")
    require(len(lines) == len(expected) and set(lines) == expected)


def check_table(blob):
    # Only a newly built or independently pinned product reaches xar.
    require(0 < len(blob) <= 131072 and b"<!" not in blob)
    doc = ET.fromstring(blob)
    (toc,) = list(doc)
    require(doc.tag == "xar" and toc.tag == "toc")
    require([item.tag for item in toc] == ["checksum", "creation-time", "file", "file"])
    require(len(list(toc.iter("file"))) == 6)
    roots = toc.findall("file")
    (directory,) = [entry for entry in roots if entry.findtext("name") == COMPONENT]
    leaves = directory.findall("file")
    require(
        len(leaves) == 4
        and {e.findtext("name") for e in leaves} == BOUNDS.keys() - {"Distribution"}
    )
    for entry in roots + leaves:
        names = entry.findall("name")
        name = entry.findtext("name")
        require(
            len(names) in (1, 2)
            and all(
                element.text == name and not element.attrib and not len(element)
                for element in names
            )
        )
        (kind,) = entry.findall("type")
        require(not kind.attrib and not len(kind) and entry.find("link") is None)
        attrs = entry.findall("ea")
        require(
            len(attrs) <= 1
            and all(item.findtext("name") == "com.apple.provenance" for item in attrs)
        )
        parts = [(item, 4096) for item in attrs]
        if entry is directory:
            require(kind.text == "directory" and not entry.findall("data"))
        else:
            require(name in BOUNDS and (name == "Distribution") == (entry in roots))
            require(kind.text == "file" and not entry.findall("file"))
            (data,) = entry.findall("data")
            parts.append((data, BOUNDS[name]))
        for item, limit in parts:
            for field in ("size", "length"):
                (value,) = item.findall(field)
                require(
                    re.fullmatch("[1-9][0-9]{0,8}", value.text or "")
                    and int(value.text) <= limit
                )


def check_payload(blob, digest):
    """Require exactly one directory, its single program and the odc trailer."""
    require(isinstance(blob, bytes) and 0 < len(blob) < LIMIT)
    require(isinstance(digest, str) and re.fullmatch("[0-9a-f]{64}", digest))
    try:
        decoder = zlib.decompressobj(31)
        raw = decoder.decompress(blob, LIMIT + 1)
    except zlib.error as exc:
        raise ValueError("Invalid retirement compression") from exc
    require(
        len(raw) <= LIMIT
        and decoder.eof
        and not decoder.unconsumed_tail
        and not decoder.unused_data
    )
    cursor = 0
    inodes = set()
    for name in (".", LEAF, "TRAILER!!!"):
        header = raw[cursor : cursor + 76]
        require(
            len(header) == 76
            and header[:6] == b"070707"
            and re.fullmatch(b"[0-7]+", header[6:])
        )
        cursor += 76
        fields = [int(header[pos : pos + 6], 8) for pos in range(6, 48, 6)]
        dev, ino, mode, uid, gid, links, rdev = fields
        mtime, namesize, size = (
            int(header[48:59], 8),
            int(header[59:65], 8),
            int(header[65:76], 8),
        )
        require(
            namesize == len(name) + 1
            and raw[cursor : cursor + namesize] == name.encode("ascii") + b"\0"
        )
        cursor += namesize
        require(cursor + size <= len(raw))
        if name == "TRAILER!!!":
            require(
                fields == [0, 0, 0, 0, 0, 1, 0]
                and mtime == size == 0
                and cursor == len(raw)
            )
            return
        require(
            dev == 0o777777
            and ino > 0
            and ino not in inodes
            and uid == gid == rdev == 0
        )
        inodes.add(ino)
        if name == ".":
            require(mode == 0o41755 and links == 3 and size == 0)
        else:
            require(mode == 0o100755 and links == 1 and size > 0)
            require(hashlib.sha256(raw[cursor : cursor + size]).hexdigest() == digest)
        cursor += size
    raise ValueError("Missing payload trailer")
