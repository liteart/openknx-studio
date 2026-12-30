# SPDX-License-Identifier: Apache-2.0
"""Build or reopen one local archive helper. No installation or execution."""

import hashlib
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
SOURCE = "1f34b158731a448e62833d8ee8d596148d9f28f3"
TREE = "1d87e66d18a868458a85a0351fa9e30556c2d9ca"
TOOLS_HASH = "bddb7996d844d8602595ba386e6fb04a96423118766be72add274bff31ab22e3"
POLICY_HASH = "99273659dc6eaf80da35adb7ca343d15cbea2ccb0ee342b3a9fcce427a317afc"
BUILD = ("verify.py", "--build-retirement")
RECORD = "retirement-inventory.json"
LOG = "build.log"
PRODUCT = "OpenKNX-Studio-Expired-Diagnostic.pkg"
RECORD_LIMIT = 16384
PREFIX = "task211-retirement-"


def require(ok):
    if not ok:
        raise ValueError("Retirement package rejected")


def sha(data):
    return hashlib.sha256(data).hexdigest()


# Keep the previous three-helper package checker unchanged. Reuse its
# authenticated tool sources and offline dependency inspection only.
tools = HERE / "administration_package.py"
require(not tools.is_symlink() and tools.is_file() and tools.stat().st_size < 131072)
require(sha(tools.read_bytes()) == TOOLS_HASH)
A = runpy.run_path(str(tools))
C, F, P = A["C"], A["F"], A["P"]
policy = HERE / "retirement_contents.py"
C["helper"](policy, POLICY_HASH)
CHECK = runpy.run_path(str(policy))
COMPONENT, LEAF, LIMIT = CHECK["COMPONENT"], CHECK["LEAF"], CHECK["LIMIT"]
PAYLOAD = {"task210-preserve-failed-diagnostic": LEAF}
PROGRAMS = {**PAYLOAD, A["PREFLIGHT"]: "preflight"}


def parse(args):
    match args:
        case ["--stage-retirement", name]:
            digest = None
        case ["--check-retirement", name, digest] if C["digest"](digest):
            pass
        case _:
            raise ValueError("Invalid candidate arguments")
    require(re.fullmatch("[a-z0-9][a-z0-9-]{0,39}", name))
    return name, digest


def reserve(parent, name):
    parse(["--stage-retirement", name])
    C["directory"](parent)
    root = parent / (PREFIX + name)
    root.mkdir(mode=0o700)
    C["directory"](root, 0o700)
    return root


def stamp(root):
    C["directory"](root, 0o700)
    leaves = (LOG, RECORD, PRODUCT)
    result = [A["members"](root, leaves)]
    for name in leaves:
        info = (root / name).lstat()
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1)
        result.append(
            (info.st_dev, info.st_ino, info.st_size, info.st_ctime_ns, info.st_mtime_ns)
        )
    return result


def preinstall():
    template = P.read_snapshot(C["PROVISION"] / "preinstall", 4096)
    require(sha(template) == A["TEMPLATE"] and template.count(b"@COMPONENT@") == 1)
    return template.replace(b"@COMPONENT@", CHECK["NAME"].encode("ascii"))


def check_log(log):
    markers = [line for line in log.splitlines() if b"_graph_sha256=" in line]
    require(markers == [("retirement_graph_sha256=" + A["GRAPH"]).encode("ascii")])
    return sha(log)


def build(work, root):
    git = runpy.run_path(str(C["EXPORTER"]))
    F["check_revision"](git["git_bytes"], ROOT, SOURCE, TREE)
    source, home, target = work / "source", work / "home", work / "target"
    git["export_pinned_tree"](ROOT, source, SOURCE)
    _, env = C["TOOLS"]["build_environment"]()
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
    sources = A["offline_sources"](git, Path(env["CARGO_HOME"]) / "git/checkouts", work)
    for checkout in sources:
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
            cwd=source,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=stream,
            stderr=subprocess.STDOUT,
            timeout=900,
            check=False,
        )
    data = P.read_snapshot(log, F["LOG_LIMIT"])
    C["publish"](root / LOG, data, 0o600)
    require(result.returncode == 0)
    for checkout in sources:
        F["check_acl"](*checkout)
    return target / "debug", check_log(data)


def program(path):
    row = A["program"](path)
    # The two local tools need no entitlement, keychain access or exceptions.
    entitlements = subprocess.run(
        ["/usr/bin/codesign", "--display", "--entitlements", "-", str(path)],
        capture_output=True,
        stdin=subprocess.DEVNULL,
        check=True,
        timeout=15,
    )
    require(
        not entitlements.stdout and sha(C["read"](path, 0o755, LIMIT)) == row["sha256"]
    )
    return row


def make_product(work, debug):
    binaries = work / "binaries"
    binaries.mkdir(mode=0o700)
    inputs = {}
    for name in PROGRAMS:
        path = debug / name
        info = P.checked_input(path)
        data = P.read_snapshot(path, LIMIT)
        require(sha(data) == info["sha256"] and P.checked_input(path) == info)
        inputs[name] = info
        C["publish"](binaries / name, data, 0o755)
    inventory = {"components": {}}
    component = P.build_component(
        CHECK["NAME"],
        binaries,
        work,
        inventory,
        service_evidence={"helper_artifacts": inputs},
        component_specification=(CHECK["LOCATION"], 0o1755, PAYLOAD),
    )
    require(
        component == work / COMPONENT
        and P.product_architectures(inventory["components"]) == ["arm64"]
    )
    staged = work / CHECK["NAME"]
    require(P.read_snapshot(staged / "staged-scripts/preinstall", 4096) == preinstall())
    rows = {}
    for name, leaf in PROGRAMS.items():
        folder = "staged-scripts" if name == A["PREFLIGHT"] else "staged-payload"
        rows[leaf] = {
            "input_sha256": inputs[name]["sha256"],
            **program(staged / folder / leaf),
        }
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
    product = work / PRODUCT
    P.run(
        [
            "/usr/bin/productbuild",
            "--distribution",
            str(distribution),
            "--package-path",
            str(work),
            str(product),
        ]
    )
    return P.read_snapshot(product, LIMIT), rows


def inspect_product(work, package, rows):
    # Only freshly built bytes or a snapshot matching the retained pin
    # may reach any of the native format tools.
    path = work / PRODUCT
    C["publish"](path, package, 0o600)
    table = work / "table.xml"
    P.run(["/usr/bin/xar", "--dump-toc=" + str(table), "-f", str(path)])
    CHECK["check_table"](P.read_snapshot(table, 131072))
    children = {"PackageInfo", "Bom", "Payload", "Scripts"}
    roots = {"Distribution", COMPONENT}
    listing = P.run(["/usr/bin/xar", "-tf", str(path)]).splitlines()
    require(
        sorted(listing)
        == sorted([*roots, *(COMPONENT + "/" + name for name in children)])
    )
    raw = work / "flat"
    raw.mkdir()
    P.run(["/usr/bin/xar", "--keep-existing", "-xf", str(path)], cwd=raw)
    component = raw / COMPONENT
    A["members"](raw, roots)
    A["members"](component, children)

    def read(folder, name):
        return C["read"](folder / name, 0o600, CHECK["BOUNDS"][name])

    dist, info, bom = (
        read(raw, "Distribution"),
        read(component, "PackageInfo"),
        read(component, "Bom"),
    )
    CHECK["check_xml"](dist, info)
    CHECK["check_bom"](P.run(["/usr/bin/lsbom", "-p", "fmug", str(component / "Bom")]))
    CHECK["check_payload"](read(component, "Payload"), rows[LEAF]["sha256"])
    script = preinstall()
    scripts = {"preflight": rows["preflight"]["sha256"], "preinstall": sha(script)}
    CHECK["BASE"]["check_archive"](read(component, "Scripts"), scripts, scripts=True)
    expanded = work / "expanded"
    P.run(["/usr/sbin/pkgutil", "--expand-full", str(path), str(expanded)])
    full = expanded / COMPONENT
    A["members"](expanded, roots)
    A["members"](full, children)
    require(
        read(expanded, "Distribution") == dist
        and read(full, "PackageInfo") == info
        and read(full, "Bom") == bom
    )
    A["members"](full / "Payload", {LEAF})
    A["members"](full / "Scripts", scripts)
    require(C["read"](full / "Scripts/preinstall", 0o755, 4096) == script)
    for folder, leaf in (("Payload", LEAF), ("Scripts", "preflight")):
        require(
            rows[leaf]
            == {
                "input_sha256": rows[leaf]["input_sha256"],
                **program(full / folder / leaf),
            }
        )
    require(C["read"](path, 0o600, LIMIT) == package)


def inventory(rows, log_pin, package_pin):
    require(C["digest"](log_pin) and C["digest"](package_pin))
    require(isinstance(rows, dict) and rows.keys() == {LEAF, "preflight"})
    for row in rows.values():
        require(
            isinstance(row, dict) and row.keys() == {"input_sha256", "sha256", "cdhash"}
        )
        require(C["digest"](row["input_sha256"]) and C["digest"](row["sha256"]))
        cd = row["cdhash"]
        require(
            isinstance(cd, str) and re.fullmatch("[0-9a-f]{40}", cd) and cd != "0" * 40
        )
    for key in ("input_sha256", "sha256", "cdhash"):
        require(rows[LEAF][key] != rows["preflight"][key])
    return {
        "schema": 1,
        "purpose": "expired_diagnostic_archive_installation_review",
        "authorization": False,
        "installation": "NOT RUN",
        "archive": "NOT RUN",
        "service_started": "NOT RUN",
        "hardware": "NOT RUN",
        "installer_signature": "unsigned",
        "executable_signature": "adhoc_runtime",
        "editor_commit": SOURCE,
        "editor_tree": TREE,
        "knust_commit": A["KNUST"],
        "knust_tree": A["KNUST_TREE"],
        "exacl_commit": P.PINNED_EXACL_REVISION,
        "exacl_tree": P.PINNED_EXACL_TREE,
        "toolchain": "1.99.1",
        "tool_commits": F["TOOLCHAIN"],
        "profile": "dev",
        "target": "aarch64-apple-darwin",
        "build": list(BUILD),
        "combined_lock_sha256": C["LOCK"],
        "retirement_graph_sha256": A["GRAPH"],
        "build_log_sha256": log_pin,
        "preparer_sha256": sha(P.read_snapshot(Path(__file__).resolve(), 131072)),
        "tools_sha256": TOOLS_HASH,
        "contents_checker_sha256": POLICY_HASH,
        "product": PRODUCT,
        "package_sha256": package_pin,
        "component": CHECK["IDENTIFIER"],
        "location": CHECK["LOCATION"],
        "overwrite_permissions": False,
        "required_root_mode": "01755",
        "payload": [LEAF],
        "scripts": ["preflight", "preinstall"],
        "preinstall_sha256": sha(preinstall()),
        "programs": rows,
    }


def verify(root, pin):
    require(C["digest"](pin))
    before = stamp(root)
    raw = C["read"](root / RECORD, 0o600, RECORD_LIMIT)
    require(sha(raw) == pin)
    document = json.loads(raw, object_pairs_hook=P.unique_object)
    require(isinstance(document, dict))
    log = C["read"](root / LOG, 0o600, F["LOG_LIMIT"])
    package = C["read"](root / PRODUCT, 0o600, LIMIT)
    actual = inventory(document["programs"], check_log(log), sha(package))
    require(C["encode"](actual) == raw)
    with tempfile.TemporaryDirectory(
        dir="/private/tmp", prefix="task211-check-"
    ) as scratch:
        inspect_product(Path(scratch), package, actual["programs"])
    require(stamp(root) == before)
    return actual


def assemble(work, root):
    debug, log_pin = build(work, root)
    package, rows = make_product(work, debug)
    encoded = C["encode"](inventory(rows, log_pin, sha(package)))
    require(len(encoded) <= RECORD_LIMIT)
    review = work / "review"
    review.mkdir()
    inspect_product(review, package, rows)
    C["publish"](root / PRODUCT, package, 0o600)
    C["publish"](root / RECORD, encoded, 0o600)
    return sha(encoded)


def main(args):
    require(
        sys.platform == "darwin" and os.uname().machine == "arm64" and os.geteuid() != 0
    )
    name, pin = parse(args)
    os.umask(0o077)
    os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
    C["directory"](ROOT / "private")
    parent = ROOT / "private/evidence"
    C["directory"](parent)
    if pin is None:
        root = reserve(parent, name)
        with tempfile.TemporaryDirectory(
            dir="/private/tmp", prefix="task211-build-"
        ) as scratch:
            pin = assemble(Path(scratch), root)
    else:
        root = parent / (PREFIX + name)
    result = verify(root, pin)
    print(
        json.dumps(
            {
                "inventory_sha256": pin,
                "package_sha256": result["package_sha256"],
                "programs": result["programs"],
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
            "retirement_package.rejected: Package unavailable. No installation or authorization occurred."
        )
