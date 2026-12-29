# SPDX-License-Identifier: Apache-2.0
"""Prepare or reopen a private Task-200 installer. Never install or start it."""

import hashlib
from itertools import islice
import json
import os
from pathlib import Path
import re
import runpy
import stat
import subprocess
import sys
import tempfile
import xml.etree.ElementTree as ET

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = "8637fe9728e57cdfb09d5319b78784662c225c2d"
TREE = "24f01bded243a7b37cd94d1510a0aac6946915e6"
KNUST = "287bd5c94644688ac2eb93bf09f10a37bc509e0c"
KNUST_TREE = "7f39daf90e4353b2ce45a80facc4c9408fe815a4"
GRAPH = "e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb"
FOREGROUND = "eb4e7f934f995e48477fc9255007911e90185bb0ddff9dbd7e28b5b5fc0c571c"
TEMPLATE = "46c60cc22cd2f651ba45cf51695fd43d6a8cc8ac1946624b144e922597e07dc7"
CONTENTS = "34cb9c8774ce7b7cf6a19a7a96936462e042496a1c45d565d5599735b8eb1d70"
RECORD = "administration-inventory.json"
PRODUCT = "OpenKNX-Studio-Replacement-Review.pkg"
LOG = "build.log"
COMPONENT = "replacement.pkg"
DESTINATION = "/Library/PrivilegedHelperTools"
HOST = "org.openknxstudio.replacement"
PREFLIGHT = "task153-install-preflight"
PAYLOAD = {
    HOST: HOST,
    "task198-place-review": HOST + "-place",
    "task199-preserve-diagnostic": HOST + "-archive",
}
PROGRAMS = {**PAYLOAD, PREFLIGHT: "preflight"}
BUILD = ("verify.py", "--build-administration")
LIMIT = 64 * 1024 * 1024
RECORD_LIMIT = 16384


def require(condition):
    if not condition:
        raise ValueError("administration package rejected")


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


# The foreground checker pins the exporter, toolchain preparation and
# component builder before importing them. None of their CLIs run here.
checker = HERE / "foreground_candidate.py"
require(
    not checker.is_symlink() and checker.is_file() and checker.stat().st_size <= 131072
)
require(sha(checker.read_bytes()) == FOREGROUND)
F = runpy.run_path(str(checker))
C = F["C"]
P = F["PACKAGE"]
require(C["LEAF"] == HOST)
policy = HERE / "administration_contents.py"
C["helper"](policy, CONTENTS)
CHECK = runpy.run_path(str(policy))


def parse(args):
    match args:
        case ["--stage-administration", name, candidate, digest]:
            expected = None
        case ["--check-administration", name, candidate, digest, expected] if C[
            "digest"
        ](expected):
            pass
        case _:
            raise ValueError("unexpected arguments")
    F["parse"](["--check-foreground", candidate, digest])
    F["parse"](["--stage-foreground", name])
    return name, candidate, digest, expected


def members(folder, allowed):
    ident = C["directory"](folder)
    with os.scandir(folder) as entries:
        require({e.name for e in islice(entries, len(allowed) + 1)} == set(allowed))
    return ident


def stamp(folder):
    C["directory"](folder, 0o700)
    names = [RECORD, LOG, PRODUCT]
    identities = [members(folder, names)]
    for leaf in names:
        info = (folder / leaf).lstat()
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1)
        identities.append(
            (info.st_dev, info.st_ino, info.st_size, info.st_ctime_ns, info.st_mtime_ns)
        )
    return identities


def reserve(parent, name):
    F["parse"](["--stage-foreground", name])
    C["directory"](parent)
    folder = parent / ("task200-administration-" + name)
    folder.mkdir(mode=0o700)
    C["directory"](folder, 0o700)
    return folder


def preinstall():
    path = C["PROVISION"] / "preinstall"
    data = P.read_snapshot(path, 4096)
    require(sha(data) == TEMPLATE and data.count(b"@COMPONENT@") == 1)
    return data.replace(b"@COMPONENT@", b"replacement")


def offline_sources(git, cache, work):
    acl = F["acl_sources"](git, cache, work / "acl")
    (checkout,) = list(islice(cache.glob("knust-*/" + KNUST[:7]), 2))
    require(checkout.resolve(strict=True) == checkout)
    F["check_revision"](git["git_bytes"], checkout, KNUST, KNUST_TREE)
    pins = git["export_pinned_tree"](checkout, work / "knust", KNUST)
    return (acl, (checkout, pins))


def check_log(data):
    require(
        data.splitlines().count(("administration_graph_sha256=" + GRAPH).encode()) == 1
    )
    return sha(data)


def build(work, root):
    git = runpy.run_path(str(C["EXPORTER"]))
    F["check_revision"](git["git_bytes"], ROOT, SOURCE, TREE)
    source = work / "source"
    git["export_pinned_tree"](ROOT, source, SOURCE)
    _, env = C["TOOLS"]["build_environment"]()
    home, target = work / "home", work / "target"
    home.mkdir(mode=0o700)
    env.update(
        HOME=str(home),
        TMPDIR=str(work),
        CARGO_TARGET_DIR=str(target),
        CARGO_INCREMENTAL="0",
        CARGO_BUILD_JOBS="3",
    )
    for directory in [work, *work.parents]:
        for name in ("config", "config.toml"):
            require(not os.path.lexists(directory / ".cargo" / name))
    F["check_tools"](env)
    checkouts = offline_sources(git, Path(env["CARGO_HOME"]) / "git/checkouts", work)
    for checkout in checkouts:
        F["check_acl"](*checkout)
    log = work / LOG
    with log.open("xb") as stream:
        result = subprocess.run(
            [
                sys.executable,
                "-EsB",
                str(source / HERE.relative_to(ROOT) / BUILD[0]),
                BUILD[1],
            ],
            env=env,
            cwd=source,
            stdin=subprocess.DEVNULL,
            stdout=stream,
            stderr=subprocess.STDOUT,
            timeout=900,
            check=False,
        )
    data = P.read_snapshot(log, F["LOG_LIMIT"])
    C["publish"](root / LOG, data, 0o600)
    require(result.returncode == 0)
    for checkout in checkouts:
        F["check_acl"](*checkout)
    return target / "debug", check_log(data)


def program(path):
    identity = C["inspect"](path)
    return {
        "sha256": bytes(identity["executable_sha256"]).hex(),
        "cdhash": identity["executable_cdhash"],
    }


def host_identity(record):
    require(record["filename"] == HOST)
    return {
        "sha256": bytes(record["executable_sha256"]).hex(),
        "cdhash": record["executable_cdhash"],
    }


def make_product(work, debug, foreground, host):
    binaries = work / "binaries"
    binaries.mkdir()
    inputs = {}
    for name in PROGRAMS:
        path = foreground / HOST if name == HOST else debug / name
        info = P.checked_input(path)
        data = P.read_snapshot(path, LIMIT)
        require(sha(data) == info["sha256"])
        inputs[name] = info
        C["publish"](binaries / name, data, 0o755)
    require(inputs[HOST]["sha256"] == host["sha256"])
    # The component builder ad-hoc signs the copies. Even the already
    # signed host must emerge byte-identical to the reviewed foreground image.
    expected_script = preinstall()
    inventory = {"components": {}}
    component = P.build_component(
        "replacement",
        binaries,
        work,
        inventory,
        service_evidence={"helper_artifacts": inputs},
        component_specification=(DESTINATION, 0o1755, PAYLOAD),
    )
    require(P.product_architectures(inventory["components"]) == ["arm64"])
    staged = work / "replacement"
    require(
        P.read_snapshot(staged / "staged-scripts/preinstall", 4096) == expected_script
    )
    rows = {}
    for name, leaf in PROGRAMS.items():
        folder = "staged-scripts" if name == PREFLIGHT else "staged-payload"
        rows[leaf] = {
            "input_sha256": inputs[name]["sha256"],
            **program(staged / folder / leaf),
        }
    require(rows[HOST] == {"input_sha256": host["sha256"], **host})
    distribution = work / "Distribution"
    P.run(
        [
            "/usr/bin/productbuild",
            "--synthesize",
            "--package",
            str(component),
            str(distribution),
        ]
    )
    raw = P.read_snapshot(distribution, 16384)
    require(b"<!" not in raw)
    tree = ET.ElementTree(ET.fromstring(raw))
    (options,) = tree.getroot().findall("options")
    options.set("hostArchitectures", "arm64")
    tree.write(distribution, encoding="utf-8", xml_declaration=True)
    final = work / PRODUCT
    P.run(
        [
            "/usr/bin/productbuild",
            "--distribution",
            str(distribution),
            "--package-path",
            str(work),
            str(final),
        ]
    )
    return P.read_snapshot(final, LIMIT), rows


def check_table(raw):
    # Accept only the flat product emitted by this recipe. Apple's product
    # builder may repeat an identical component file name in the table.
    require(0 < len(raw) <= 131072 and b"<!" not in raw)
    doc = ET.fromstring(raw)
    (toc,) = list(doc)
    require(doc.tag == "xar" and toc.tag == "toc")
    require([e.tag for e in toc] == ["checksum", "creation-time", "file", "file"])
    require(len(list(doc.iter("file"))) == 6)
    sizes = {
        "Distribution": 16384,
        "Bom": 262144,
        "PackageInfo": 16384,
        "Payload": 48 * 1024 * 1024,
        "Scripts": 2 * 1024 * 1024,
    }
    directories = toc.findall("file")
    (component,) = [e for e in directories if e.findtext("name") == COMPONENT]
    leaves = component.findall("file")
    require(
        len(leaves) == 4
        and {e.findtext("name") for e in leaves} == sizes.keys() - {"Distribution"}
    )
    for node in [*directories, *leaves]:
        name = node.findtext("name")
        names = node.findall("name")
        require(
            len(names) in (1, 2)
            and all(n.text == name and not n.attrib and not len(n) for n in names)
        )
        (kind,) = node.findall("type")
        require(not kind.attrib and not len(kind) and node.find("link") is None)
        attributes = node.findall("ea")
        require(
            len(attributes) <= 1
            and all(e.findtext("name") == "com.apple.provenance" for e in attributes)
        )
        if node is component:
            require(kind.text == "directory" and not node.findall("data"))
            continue
        require(kind.text == "file" and not node.findall("file"))
        require(name in sizes and ((name == "Distribution") == (node in directories)))
        (data,) = node.findall("data")
        for entry in (data, *attributes):
            for field in ("size", "length"):
                (value,) = entry.findall(field)
                require(re.fullmatch(r"[1-9][0-9]{0,8}", value.text or ""))
                require(int(value.text) <= (sizes[name] if entry is data else 4096))


def inspect_product(work, package, rows):
    # Operate only on the fresh generated bytes or on a private snapshot
    # whose digest matches the previously retained inventory.
    path = work / PRODUCT
    C["publish"](path, package, 0o600)
    table = work / "table.xml"
    P.run(["/usr/bin/xar", "--dump-toc=" + str(table), "-f", str(path)])
    check_table(P.read_snapshot(table, 131072))
    entries = {"Bom", "PackageInfo", "Payload", "Scripts"}
    listing = P.run(["/usr/bin/xar", "-tf", str(path)]).splitlines()
    require(
        sorted(listing)
        == sorted(["Distribution", COMPONENT, *(COMPONENT + "/" + f for f in entries)])
    )
    raw = work / "flat"
    raw.mkdir()
    P.run(["/usr/bin/xar", "--keep-existing", "-xf", str(path)], cwd=raw)
    members(raw, {"Distribution", COMPONENT})
    component = raw / COMPONENT
    members(component, entries)
    distribution = C["read"](raw / "Distribution", 0o600, 16384)
    info = C["read"](component / "PackageInfo", 0o600, 16384)
    CHECK["check_xml"](distribution, info)
    bom = C["read"](component / "Bom", 0o600, 262144)
    CHECK["check_bom"](P.run(["/usr/bin/lsbom", "-p", "fmug", str(component / "Bom")]))
    template = preinstall()
    payload = {leaf: rows[leaf]["sha256"] for leaf in PAYLOAD.values()}
    scripts = {"preflight": rows["preflight"]["sha256"], "preinstall": sha(template)}
    for folder, pins in (("Payload", payload), ("Scripts", scripts)):
        CHECK["check_archive"](
            C["read"](component / folder, 0o600, LIMIT),
            pins,
            scripts=folder == "Scripts",
        )

    expanded = work / "expanded"
    P.run(["/usr/sbin/pkgutil", "--expand-full", str(path), str(expanded)])
    members(expanded, {"Distribution", COMPONENT})
    tree = expanded / COMPONENT
    members(tree, entries)
    for actual, expected in [
        (expanded / "Distribution", distribution),
        (tree / "PackageInfo", info),
        (tree / "Bom", bom),
    ]:
        require(C["read"](actual, 0o600, len(expected)) == expected)
    members(tree / "Payload", payload)
    members(tree / "Scripts", scripts)
    require(C["read"](tree / "Scripts/preinstall", 0o755, 4096) == template)
    for name, leaf in PROGRAMS.items():
        folder = "Scripts" if name == PREFLIGHT else "Payload"
        require(
            rows[leaf]
            == {
                "input_sha256": rows[leaf]["input_sha256"],
                **program(tree / folder / leaf),
            }
        )
    require(C["read"](path, 0o600, LIMIT) == package)


def inventory(foreground_pin, host, rows, log_pin, package_pin):
    require(all(C["digest"](pin) for pin in (foreground_pin, log_pin, package_pin)))
    require(isinstance(rows, dict) and rows.keys() == set(PROGRAMS.values()))
    require(rows[HOST] == {"input_sha256": host["sha256"], **host})
    for row in rows.values():
        require(
            isinstance(row, dict) and row.keys() == {"input_sha256", "sha256", "cdhash"}
        )
        require(C["digest"](row["input_sha256"]) and C["digest"](row["sha256"]))
        value = row["cdhash"]
        require(
            isinstance(value, str)
            and re.fullmatch("[a-f0-9]{40}", value)
            and value != "0" * 40
        )
    for key in ("sha256", "cdhash"):
        require(len({row[key] for row in rows.values()}) == len(rows))
    return {
        "schema": 1,
        "purpose": "replacement_local_installation_review",
        "authorization": False,
        "installation": "NOT RUN",
        "service_started": "NOT RUN",
        "hardware": "NOT RUN",
        "installer_signature": "unsigned",
        "executable_signature": "adhoc_runtime",
        "editor_commit": SOURCE,
        "editor_tree": TREE,
        "knust_commit": KNUST,
        "knust_tree": KNUST_TREE,
        "exacl_commit": P.PINNED_EXACL_REVISION,
        "exacl_tree": P.PINNED_EXACL_TREE,
        "toolchain": "1.99.1",
        "tool_commits": F["TOOLCHAIN"],
        "profile": "dev",
        "target": "aarch64-apple-darwin",
        "build": list(BUILD),
        "combined_lock_sha256": C["LOCK"],
        "administration_graph_sha256": GRAPH,
        "build_log_sha256": log_pin,
        "foreground_inventory_sha256": foreground_pin,
        "preparer_sha256": sha(P.read_snapshot(Path(__file__).resolve(), 131072)),
        "foreground_checker_sha256": FOREGROUND,
        "contents_checker_sha256": CONTENTS,
        "product": PRODUCT,
        "package_sha256": package_pin,
        "location": DESTINATION,
        "overwrite_permissions": False,
        "required_root_mode": "01755",
        "payload": sorted(PAYLOAD.values()),
        "scripts": ["preflight", "preinstall"],
        "preinstall_sha256": sha(preinstall()),
        "programs": rows,
    }


def verify(root, expected, foreground_pin, host):
    require(C["digest"](expected))
    before = stamp(root)
    raw = C["read"](root / RECORD, 0o600, RECORD_LIMIT)
    require(sha(raw) == expected)
    document = json.loads(raw, object_pairs_hook=P.unique_object)
    require(isinstance(document, dict))
    log = C["read"](root / LOG, 0o600, F["LOG_LIMIT"])
    package = C["read"](root / PRODUCT, 0o600, LIMIT)
    actual = inventory(
        foreground_pin, host, document["programs"], check_log(log), sha(package)
    )
    require(raw == C["encode"](actual))
    with tempfile.TemporaryDirectory(
        dir="/private/tmp", prefix="task200-check-"
    ) as scratch:
        inspect_product(Path(scratch), package, actual["programs"])
    require(stamp(root) == before)
    return actual


def assemble(work, root, foreground, foreground_pin, host):
    debug, log_pin = build(work, root)
    package, rows = make_product(work, debug, foreground, host)
    record = C["encode"](inventory(foreground_pin, host, rows, log_pin, sha(package)))
    require(len(record) <= RECORD_LIMIT)
    review = work / "review"
    review.mkdir()
    inspect_product(review, package, rows)
    C["publish"](root / PRODUCT, package, 0o600)
    C["publish"](root / RECORD, record, 0o600)
    return sha(record)


def main(args):
    require(
        sys.platform == "darwin" and os.uname().machine == "arm64" and os.geteuid() != 0
    )
    name, candidate, pin, expected = parse(args)
    os.umask(0o077)
    os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
    C["directory"](ROOT / "private")
    parent = ROOT / "private/evidence"
    C["directory"](parent)
    foreground = parent / ("task197-foreground-" + candidate)
    before = F["members"](foreground)
    tools = F["verify"](foreground, pin)
    host = host_identity(tools["task196-replacement-session"])
    if expected is None:
        root = reserve(parent, name)
        with tempfile.TemporaryDirectory(
            dir="/private/tmp", prefix="task200-build-"
        ) as scratch:
            expected = assemble(Path(scratch), root, foreground, pin, host)
    else:
        root = parent / ("task200-administration-" + name)
    record = verify(root, expected, pin, host)
    require(
        F["verify"](foreground, pin) == tools and F["members"](foreground) == before
    )
    print(
        json.dumps(
            {
                "inventory_sha256": expected,
                "package_sha256": record["package_sha256"],
                "programs": record["programs"],
                "authorization": False,
            },
            sort_keys=True,
        )
    )


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (
        ValueError,
        KeyError,
        TypeError,
        OSError,
        RecursionError,
        ET.ParseError,
        subprocess.SubprocessError,
    ):
        sys.exit(
            "administration_package.rejected: Package unavailable. No installation or authorization occurred."
        )
