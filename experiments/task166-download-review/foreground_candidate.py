# SPDX-License-Identifier: Apache-2.0
"""Build and identify four local foreground tools. Never install or launch them."""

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

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
SOURCE = "0c4f4b13fd46f06e66ca767ee6a8e393886f0312"
TREE = "8083bc36a8970161b2895dda4e23f08a23bbf79a"
FORK = "a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0"
FORK_TREE = "a7466a8e87d5c1abfce986d05bb22acb98135157"
LOCK = "ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07"
GRAPH = "9899284afbd236a8f65905d8cbe26437247d55de5dc6a05b71963dba9d8543f0"
TOOLCHAIN = {
    "rustc": "58cf8f9c35b355199727627d07ae34a4e2846d67",
    "cargo": "5f94df4789f005f9a352888e8355ffc645b7ed0e",
}
FILES = {
    "task176-prepare-review": "task176-prepare-review",
    "task192-replacement-host": "task192-replacement-host",
    "task194-collect-review": "task194-collect-review",
    "task196-replacement-session": "org.openknxstudio.replacement",
}
RECORD = "foreground-inventory.json"
LOG = "build.log"
LOG_LIMIT = 8 * 1024 * 1024
RECORD_LIMIT = 16384


def require(condition):
    if not condition:
        raise ValueError("foreground candidate rejected")


def sha(data):
    return hashlib.sha256(data).hexdigest()


# Reuse the reviewed Task-177 primitives. That file pins the Git exporter
# and both Task-153 packaging helpers before loading them. No CLI entry runs.
helper = HERE / "checker_candidate.py"
require(
    not helper.is_symlink() and helper.is_file() and helper.stat().st_size <= 131072
)
require(
    sha(helper.read_bytes())
    == "9fcc7e7288e20efc50a6ad500666bc6c07c3c5dee647e3d8cea3c56b8e613a2d"
)
C = runpy.run_path(str(helper))
PACKAGE = C["PACKAGE"]
require(C["LEAF"] == FILES["task196-replacement-session"])


def parse(args):
    match args:
        case ["--stage-foreground", name]:
            expected = None
        case ["--check-foreground", name, expected] if C["digest"](expected):
            pass
        case _:
            raise ValueError("invalid arguments")
    require(re.fullmatch("[a-z0-9][a-z0-9-]{0,39}", name))
    return name, expected


def reserve(parent, name):
    parse(["--stage-foreground", name])
    C["directory"](parent)
    root = parent / ("task197-foreground-" + name)
    root.mkdir(mode=0o700)
    C["directory"](root, 0o700)
    return root


def checked_log(log):
    require(log.splitlines().count(("foreground_graph_sha256=" + GRAPH).encode()) == 1)
    return sha(log)


def inventory(log, artifacts):
    require(set(artifacts) == FILES.keys() and C["digest"](log))
    require(all(C["digest"](row["build_input_sha256"]) for row in artifacts.values()))
    require(len({row["executable_cdhash"] for row in artifacts.values()}) == len(FILES))
    return {
        "schema": 1,
        "purpose": "foreground_replacement_candidate",
        "authorization": False,
        "editor_commit": SOURCE,
        "editor_tree": TREE,
        "fork_commit": FORK,
        "fork_tree": FORK_TREE,
        "exacl_commit": PACKAGE.PINNED_EXACL_REVISION,
        "exacl_tree": PACKAGE.PINNED_EXACL_TREE,
        "combined_lock_sha256": LOCK,
        "foreground_graph_sha256": GRAPH,
        "target": "aarch64-apple-darwin",
        "profile": "dev",
        "toolchain": "1.99.1",
        "tool_commits": TOOLCHAIN,
        "build_log_sha256": log,
        "artifacts": artifacts,
    }


def members(root):
    # The whole set must still be the one observed before signature
    # validation. A directory rename or replacement must invalidate it.
    ident = C["directory"](root, 0o700)
    allowed = {RECORD, LOG, *FILES.values()}
    with os.scandir(root) as entries:
        require({p.name for p in islice(entries, len(allowed) + 1)} == allowed)
    stamps = []
    for leaf in sorted(allowed):
        info = (root / leaf).lstat()
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1)
        stamps.append(
            (info.st_dev, info.st_ino, info.st_size, info.st_mtime_ns, info.st_ctime_ns)
        )
    return ident, stamps


def verify(root, expected):
    require(C["digest"](expected))
    before = members(root)
    raw = C["read"](root / RECORD, 0o600, RECORD_LIMIT)
    require(sha(raw) == expected)
    doc = json.loads(raw, object_pairs_hook=PACKAGE.unique_object)
    require(isinstance(doc, dict) and isinstance(doc.get("artifacts"), dict))
    artifacts = doc["artifacts"]
    require(artifacts.keys() == FILES.keys())
    log = C["read"](root / LOG, 0o600, LOG_LIMIT)
    require(checked_log(log) == doc.get("build_log_sha256"))
    checked = {}
    for target, leaf in FILES.items():
        row = artifacts[target]
        require(isinstance(row, dict) and C["digest"](row.get("build_input_sha256")))
        checked[target] = {
            "filename": leaf,
            "build_input_sha256": row["build_input_sha256"],
            **C["inspect"](root / leaf),
        }
    require(raw == C["encode"](inventory(sha(log), checked)))
    require(members(root) == before)
    return checked


def check_tools(env):
    for tool, commit in TOOLCHAIN.items():
        version = (
            subprocess.check_output(
                [tool, "-Vv"], env=env, stdin=subprocess.DEVNULL, timeout=30
            )
            .decode()
            .splitlines()
        )
        for line in (
            "release: 1.99.1",
            "host: aarch64-apple-darwin",
            "commit-hash: " + commit,
        ):
            require(version.count(line) == 1)


def check_revision(git, root, commit, tree):
    require(git(root, "rev-parse", "--show-toplevel").decode().strip() == str(root))
    require(git(root, "rev-parse", commit + "^{tree}").decode().strip() == tree)


def acl_sources(git, cache, out):
    # The combined lock selects one Git dependency in addition to the
    # exported local fork. Check Cargo's existing checkout, without repair.
    entries = cache.glob("exacl-*/18275aa")
    (checkout,) = list(islice(entries, 2))
    require(checkout.resolve(strict=True) == checkout)
    commit = PACKAGE.PINNED_EXACL_REVISION
    check_revision(git["git_bytes"], checkout, commit, PACKAGE.PINNED_EXACL_TREE)
    pins = git["export_pinned_tree"](checkout, out, commit)
    return checkout, pins


def check_acl(checkout, pins):
    files = set(pins)
    directories = {
        str(p) for name in files for p in Path(name).parents if p != Path(".")
    }
    for folder in [".", *sorted(directories)]:
        directory = checkout / folder
        require(not directory.is_symlink() and directory.is_dir())
        expected = {
            Path(name).name
            for name in files | directories
            if Path(name).parent == Path(folder)
        }
        if folder == ".":
            expected.update({".git", ".cargo-ok"})
        with os.scandir(directory) as entries:
            require({e.name for e in islice(entries, len(expected) + 1)} == expected)
    require(PACKAGE.read_snapshot(checkout / ".cargo-ok", 1) == b"")
    for name, pin in pins.items():
        require(sha(PACKAGE.read_snapshot(checkout / name, 4194304)) == pin["sha256"])


def assemble(work, root, fork):
    exported = work / "source"
    target = work / "target"
    git = runpy.run_path(str(C["EXPORTER"]))
    check_revision(git["git_bytes"], ROOT, SOURCE, TREE)
    check_revision(git["git_bytes"], fork, FORK, FORK_TREE)
    git["export_pinned_tree"](ROOT, exported, SOURCE)
    proof = exported / HERE.relative_to(ROOT)
    # The exported connected script also checks fork HEAD, clean state,
    # combined lock and exact features before compiling the selected targets.
    _, env = C["TOOLS"]["build_environment"]()
    home = work / "home"
    home.mkdir(mode=0o700)
    env.update(
        CARGO_TARGET_DIR=str(target),
        CARGO_INCREMENTAL="0",
        CARGO_BUILD_JOBS="3",
        HOME=str(home),
        TMPDIR=str(work),
        PLAN_FORK=str(fork),
    )
    for directory in [work, *work.parents]:
        for name in ("config", "config.toml"):
            require(not os.path.lexists(directory / ".cargo" / name))
    check_tools(env)
    acl = acl_sources(git, Path(env["CARGO_HOME"]) / "git/checkouts", work / "acl")
    check_acl(*acl)
    build_log = work / LOG
    with build_log.open("xb") as out:
        result = subprocess.run(
            [
                sys.executable,
                "-EsB",
                str(proof / "verify_connected.py"),
                "--build-foreground",
            ],
            cwd=exported,
            env=env,
            stdin=subprocess.DEVNULL,
            stdout=out,
            stderr=subprocess.STDOUT,
            timeout=900,
            check=False,
        )
    log = PACKAGE.read_snapshot(build_log, LOG_LIMIT)
    C["publish"](root / LOG, log, 0o600)
    require(result.returncode == 0)
    log_pin = checked_log(log)
    check_acl(*acl)
    artifacts = {}
    for name, leaf in FILES.items():
        signed = work / leaf
        info = PACKAGE.copy_binary(target / "debug" / name, signed)
        pins = C["inspect"](signed)
        require(info["cdhash"] == pins["executable_cdhash"])
        data = C["read"](signed, 0o755, C["LIMIT"])
        require(sha(data) == info["sha256"] == bytes(pins["executable_sha256"]).hex())
        C["publish"](root / leaf, data, 0o755)
        artifacts[name] = {
            "filename": leaf,
            "build_input_sha256": info["input"]["sha256"],
            **pins,
        }
    record = C["encode"](inventory(log_pin, artifacts))
    require(len(record) <= RECORD_LIMIT)
    C["publish"](root / RECORD, record, 0o600)
    return sha(record)


def main(args):
    require(
        sys.platform == "darwin" and os.uname().machine == "arm64" and os.geteuid() != 0
    )
    name, expected = parse(args)
    os.umask(0o077)
    os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
    C["directory"](ROOT / "private")
    parent = ROOT / "private/evidence"
    C["directory"](parent)
    if expected is None:
        fork = Path(os.environ["PLAN_FORK"]).resolve(strict=True)
        root = reserve(parent, name)
        with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="task197-") as tmp:
            expected = assemble(Path(tmp), root, fork)
    else:
        root = parent / ("task197-foreground-" + name)
    verify(root, expected)
    print(
        json.dumps(
            {"inventory_sha256": expected, "authorization": False}, sort_keys=True
        )
    )


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (ValueError, KeyError, OSError, RecursionError, subprocess.SubprocessError):
        sys.exit(
            "foreground_candidate.rejected: Candidate unavailable. No installation or authorization occurred."
        )
