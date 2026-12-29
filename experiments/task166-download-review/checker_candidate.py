# SPDX-License-Identifier: Apache-2.0
"""Prepare one private check-only binary from the reviewed offline proof."""

import hashlib
import json
from itertools import islice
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
SOURCE = "53e184baea86a1017fe5f72b431752e27d544dd5"
TREE = "6cc9b27e4b8e5afac119e0c7bbafe05e328f7f5d"
LOCK = "68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0"
NODE = "37b13b63da3c59714eeabc9422575c7a7a44f0af45762d51e8094f6c94e60ff9"
LEAF = "org.openknxstudio.replacement"
RECORD = "checker-inventory.json"
LIMIT = 128 * 1024 * 1024
PROVISION = HERE.parent / "task153-broker/provisioning"
EXPORTER = HERE.parent / "task020-guard/run_adapter_check.py"


def require(condition):
    if not condition:
        raise ValueError("checker candidate rejected")


def sha(data):
    return hashlib.sha256(data).hexdigest()


def digest(value):
    return isinstance(value, str) and re.fullmatch("[a-f0-9]{64}", value) and value != "0" * 64


def helper(path, expected):
    require(not path.is_symlink() and path.is_file() and path.stat().st_size <= 131072)
    require(sha(path.read_bytes()) == expected)


# Reuse the project's bounded Git export, isolated toolchain settings and
# ad-hoc signing procedure. No installation or package builder entry runs.
helper(EXPORTER, "448292ab8d95661fcde99b5357655fd4cae38689433bd1c33dccf0c851398c50")
helper(
    PROVISION / "prepare_package.py",
    "20151ee9b78f19685903def3b55583926606659a4ecc4e9e6491eeb6c72b8f7e",
)
helper(
    PROVISION / "prepare_provisioner_package.py",
    "9d802a4fb645ed49f14d43435451a2048972605e1c9f7cef58759c89521899f7",
)
TOOLS = runpy.run_path(str(PROVISION / "prepare_provisioner_package.py"))
PACKAGE = TOOLS["PACKAGE"]


def parse(args):
    match args:
        case ["--stage-checker", name]:
            expected = None
        case ["--check-inventory", name, expected] if digest(expected):
            pass
        case _:
            raise ValueError("invalid arguments")
    require(re.fullmatch("[a-z0-9][a-z0-9-]{0,39}", name))
    return name, expected


def metadata(path):
    info = path.lstat()
    require(info.st_uid == os.geteuid() and not stat.S_ISLNK(info.st_mode))
    # Access beyond POSIX owner permissions needs separate review.
    listing = PACKAGE.run(["/bin/ls", "-ldne", str(path)]).splitlines()
    require(len(listing) == 1 and "+" not in listing[0].split()[0])
    return info


def directory(path, mode=None):
    info = metadata(path)
    require(stat.S_ISDIR(info.st_mode) and not (info.st_mode & 0o022))
    if mode is not None:
        require(stat.S_IMODE(info.st_mode) == mode)
    return info.st_dev, info.st_ino


def reserve(parent, name):
    directory(parent)
    path = parent / ("task177-checker-" + name)
    path.mkdir(mode=0o700)
    directory(path, 0o700)
    return path


def publish(path, data, mode):
    fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW | os.O_WRONLY, 0o600)
    with os.fdopen(fd, "wb") as output:
        output.write(data)
        output.flush()
        os.fchmod(fd, mode)
        os.fsync(fd)
    parent = os.open(path.parent, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
    try:
        os.fsync(parent)
    finally:
        os.close(parent)


def read(path, mode, limit):
    def stamp():
        info = metadata(path)
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1)
        require(stat.S_IMODE(info.st_mode) == mode and 0 < info.st_size <= limit)
        require(
            set(PACKAGE.run(["/usr/bin/xattr", "-s", str(path)]).splitlines())
            <= PACKAGE.ALLOWED_INPUT_ATTRIBUTES
        )
        return (info.st_dev, info.st_ino, info.st_mtime_ns, info.st_ctime_ns, info.st_size)

    before = stamp()
    data = PACKAGE.read_snapshot(path, limit)
    require(stamp() == before and len(data) == before[-1])
    return data


def cdhash(detail):
    hashes = re.findall(r"^CDHash=([0-9a-f]{40})$", detail, re.MULTILINE)
    require(len(hashes) == 1 and hashes[0] != "0" * 40)
    require("Signature=adhoc" in detail.splitlines())
    require(re.search(r"^CodeDirectory .*flags=0x[0-9a-f]+\(adhoc,runtime\)", detail, re.MULTILINE))
    return hashes[0]


def inspect(path):
    original = sha(read(path, 0o755, LIMIT))
    require(PACKAGE.run(["/usr/bin/lipo", "-archs", str(path)]).split() == ["arm64"])
    PACKAGE.run(["/usr/bin/codesign", "--verify", "--strict", str(path)])
    detail = PACKAGE.run(["/usr/bin/codesign", "--display", "--verbose=4", str(path)])
    libraries = PACKAGE.run(["/usr/bin/otool", "-L", str(path)]).splitlines()[1:]
    require(
        libraries
        and all(
            line.strip().startswith(("/usr/lib/", "/System/Library/Frameworks/"))
            for line in libraries
        )
    )
    require(sha(read(path, 0o755, LIMIT)) == original)
    return {"executable_sha256": list(bytes.fromhex(original)), "executable_cdhash": cdhash(detail)}


def inventory(pins, raw_hash, log_hash):
    require(digest(raw_hash) and digest(log_hash))
    return {
        "schema": 1,
        "purpose": "offline_replacement_check_only",
        "authorization": False,
        "editor_commit": SOURCE,
        "editor_tree": TREE,
        "combined_lock_sha256": LOCK,
        "toolchain": "1.99.1",
        "node_launcher_sha256": NODE,
        "architecture": "arm64",
        "binary": LEAF,
        "build_input_sha256": raw_hash,
        "build_log_sha256": log_hash,
        **pins,
    }


def encode(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":")).encode()


def verify(root, expected):
    require(digest(expected))
    identity = directory(root, 0o700)

    def complete():
        require(directory(root, 0o700) == identity)
        with os.scandir(root) as entries:
            require({entry.name for entry in islice(entries, 3)} == {RECORD, LEAF})
        raw = read(root / RECORD, 0o600, 16384)
        require(sha(raw) == expected)
        return raw

    raw = complete()
    doc = json.loads(raw, object_pairs_hook=PACKAGE.unique_object)
    require(isinstance(doc, dict) and digest(doc.get("build_input_sha256")))
    pins = inspect(root / LEAF)
    require(raw == encode(inventory(pins, doc["build_input_sha256"], doc.get("build_log_sha256"))))
    require(complete() == raw)
    return pins


def build(root):
    git = runpy.run_path(str(EXPORTER))
    fixture = Path(os.environ["KNXPROD_GLASS_LITE_FIXTURE"]).resolve(strict=True)
    require(
        sha(PACKAGE.read_snapshot(fixture, 601604))
        == "c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9"
    )
    _, env = TOOLS["build_environment"]()
    with tempfile.TemporaryDirectory(dir="/private/tmp", prefix="task177-") as tmp:
        work = Path(tmp)
        source = work / "source"
        target = work / "target"
        # The operator-page round trip requires the pinned Node launcher.
        # Do not import the caller's PATH, NODE_OPTIONS or global module path.
        node = Path("/opt/homebrew/bin/node").resolve(strict=True)
        require(sha(PACKAGE.read_snapshot(node, 131072)) == NODE)
        tools = work / "tools"
        tools.mkdir()
        (tools / "node").symlink_to(node)
        env["PATH"] += ":" + str(tools)
        version = subprocess.check_output(["node", "--version"], env=env, timeout=10)
        require(version.strip() == b"v25.6.1")
        env.update(
            CARGO_TARGET_DIR=str(target), TMPDIR=tmp, KNXPROD_GLASS_LITE_FIXTURE=str(fixture)
        )
        for parent in [work, *work.parents]:
            for name in ("config", "config.toml"):
                require(not os.path.lexists(parent / ".cargo" / name))
        require(git["git_bytes"](ROOT, "rev-parse", SOURCE + "^{tree}").decode().strip() == TREE)
        git["export_pinned_tree"](ROOT, source, SOURCE)
        proof = source / HERE.relative_to(ROOT) / "verify.py"
        require(runpy.run_path(str(proof))["LOCK"] == LOCK)
        log = work / "build.log"
        with log.open("xb") as out:
            result = subprocess.run(
                [sys.executable, "-IB", str(proof)],
                cwd=source,
                env=env,
                stdin=subprocess.DEVNULL,
                stdout=out,
                stderr=subprocess.STDOUT,
                timeout=600,
                check=False,
            )
        output = PACKAGE.read_snapshot(log, 8 * 1024 * 1024)
        publish(root.with_suffix(".log"), output, 0o600)
        require(result.returncode == 0)
        require(re.findall(rb"test result: ok\. (\d+) passed; 0 failed;", output) == [b"53", b"1"])
        binary = target / "debug/task172-replacement-check"
        signed = work / LEAF
        info = PACKAGE.copy_binary(binary, signed)
        pins = inspect(signed)
        require(pins["executable_cdhash"] == info["cdhash"])
        data = read(signed, 0o755, LIMIT)
        require(sha(data) == info["sha256"])
        record = encode(inventory(pins, info["input"]["sha256"], sha(output)))
        publish(root / LEAF, data, 0o755)
        publish(root / RECORD, record, 0o600)
        return sha(record)


def main(args):
    require(sys.platform == "darwin" and os.geteuid() != 0 and os.uname().machine == "arm64")
    name, expected = parse(args)
    os.umask(0o077)
    os.environ["PATH"] = "/usr/bin:/bin:/usr/sbin:/sbin"
    directory(ROOT / "private")
    parent = ROOT / "private/evidence"
    directory(parent)
    if expected is None:
        root = reserve(parent, name)
        expected = build(root)
    else:
        root = parent / ("task177-checker-" + name)
    pins = verify(root, expected)
    print(
        json.dumps({"inventory_sha256": expected, "authorization": False, **pins}, sort_keys=True)
    )


if __name__ == "__main__":
    try:
        main(sys.argv[1:])
    except (ValueError, OSError, KeyError, RecursionError, subprocess.SubprocessError):
        sys.exit(
            "checker_candidate.rejected: Candidate unavailable. No installation or authorization occurred."
        )
