# SPDX-License-Identifier: Apache-2.0
"""Build the independent observer offline. Only --loopback starts owned UDP tests."""

import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
POLICY = runpy.run_path(str(HERE / "verify.py"))
LOCK = "11b89d1b57eace8609456c1ef4fc6ce8156be8ca4e7ed2a649b500c50dfc81e4"
# This path dependency exists only in the fresh pinned proof directory.
MANIFEST = """[package]
name = "task179-switch-observer"
version = "0.0.0"
edition = "2024"
publish = false
[workspace]
[dependencies]
knust = { path = "../fork", default-features = false, features = ["dpt"] }
tokio = { version = "=1.53.1", default-features = false, features = ["rt", "macros", "time", "net", "signal"] }
serde = { version = "=1.0.229", features = ["derive"] }
serde_json = "=1.0.154"
sha2 = { version = "=0.11.0", default-features = false }
nix = { version = "=0.31.3", default-features = false, features = ["user", "fs", "signal", "process"] }
exacl = { path = "../exacl", default-features = false }
[dev-dependencies]
tempfile = "=3.24.0"
"""


def packages(path):
    return {
        (p["name"], p["version"], p["source"], p.get("checksum"))
        for p in tomllib.loads(path.read_text())["package"]
        if "source" in p
    }


def main(args, readback=None):
    name = readback.NAME if readback else "task179-switch-observer"
    build_mode = "--build-readback" if readback else "--build-observer"
    expected_lock = readback.LOCK if readback else LOCK
    if args not in ([], ["--loopback"], [build_mode]) and not (readback and args == ["--handoff"]):
        raise ValueError("unexpected mode")
    if os.geteuid() == 0 or sys.platform != "darwin" or os.uname().machine != "arm64":
        raise ValueError("unprivileged macOS arm64 required")
    tools = runpy.run_path(str(ROOT / "experiments/task020-guard/run_adapter_check.py"))
    git = tools["git_bytes"]
    fork = Path(os.environ["PLAN_FORK" if readback else "OBS_FORK"]).resolve(strict=True)
    revision = readback.REVISION if readback else POLICY["REVISION"]
    if (
        Path(os.fsdecode(git(fork, "rev-parse", "--show-toplevel")).strip()).resolve() != fork
        or git(fork, "rev-parse", "HEAD").decode().strip() != revision
        or git(fork, "status", "--porcelain", "--untracked-files=all")
    ):
        raise ValueError("clean observation fork required")
    with tempfile.TemporaryDirectory(prefix=name + "-") as tmp:
        work = Path(tmp).resolve()
        env = tools["isolated_build_env"](work)
        source = work / "fork"
        pins = tools["export_pinned_tree"](fork, source, revision)
        if pins["Cargo.lock"]["sha256"] != POLICY["LOCK"]:
            raise ValueError("unexpected fork lock")
        acl_revision = "18275aa1a82aae9a786b108b0db0992a4d06e6e2"
        acl_tree = "8a283b273ca09aa8b1b0eac9dbfc71a94895c1b6"
        cache = Path(os.environ["CARGO_HOME"]) / "git/checkouts"
        checkouts = list(cache.glob("exacl-*/18275aa"))
        if (
            len(checkouts) != 1
            or git(checkouts[0], "rev-parse", acl_revision + "^{tree}").decode().strip() != acl_tree
        ):
            raise ValueError("pinned Task-153 ACL checkout required")
        tools["export_pinned_tree"](checkouts[0], work / "exacl", acl_revision)
        project = work / "observer"
        src = project / "src"
        src.mkdir(parents=True)
        lock = project / "Cargo.lock"
        lock.write_bytes((source / "Cargo.lock").read_bytes())

        def copy(name, dest):
            path = HERE / name
            if path.is_symlink() or not path.is_file() or path.stat().st_size > 65536:
                raise ValueError("unexpected observer source")
            dest.write_bytes(path.read_bytes())

        copy("evidence.rs", src / "evidence.rs")
        tests = project / "tests"
        tests.mkdir()
        if readback:
            manifest = readback.prepare(work, src, tests, copy, MANIFEST)
            test_file = tests / "command.rs"
        else:
            manifest = MANIFEST
            copy("observer.rs", src / "main.rs")
            for module in (
                "assessment.rs",
                "observer_tests.rs",
                "observation_link.rs",
                "observation_link_tests.rs",
            ):
                copy(module, src / module)
            # Reuse the fork fixture without duplicating a protocol codec.
            peer = (source / "tests/test_passive_group.rs").read_text()
            (tests / "command.rs").write_text(peer + "\nmod observer_peer;\n")
            test_file = tests / "observer_peer.rs"
            copy("observer_peer.rs", test_file)
        # Avoid Cargo auto-discovering the included test module as a target.
        (project / "Cargo.toml").write_text(
            manifest.replace("[package]", "[package]\nautotests = false")
            + '\n[[test]]\nname="command"\npath="tests/command.rs"\n'
        )

        def run(*command):
            result = subprocess.run(
                command,
                cwd=project,
                env=env,
                stdin=subprocess.DEVNULL,
                timeout=240,
                stdout=subprocess.PIPE,
            )
            if result.returncode:
                sys.stderr.write(result.stdout[-8192:].decode(errors="replace"))
                result.check_returncode()
            return result.stdout.decode()

        run(
            "rustfmt",
            "--edition",
            "2024",
            "--check",
            "--config",
            "skip_children=true",
            *sorted(src.glob("*.rs")),
            test_file,
        )
        info = json.loads(
            run(
                "cargo",
                "metadata",
                "--offline",
                "--format-version",
                "1",
                "--filter-platform",
                "aarch64-apple-darwin",
            )
        )
        allowed = (
            packages(source / "Cargo.lock")
            | packages(ROOT / "experiments/task153-broker/Cargo.lock")
            | packages(ROOT / "poc/product-download/Cargo.lock")
        )
        if packages(lock) - allowed or tools["digest"](lock) != expected_lock:
            raise ValueError("unexpected combined observer lock " + tools["digest"](lock))
        ids = [p["id"] for p in info["packages"] if p["name"] == "knust"]
        if len(ids) != 1 or [n["features"] for n in info["resolve"]["nodes"] if n["id"] in ids] != [
            ["dpt"]
        ]:
            raise ValueError("unexpected fork features")
        flags = ["--locked", "--offline"]
        run("cargo", "clippy", *flags, "--all-targets", "--", "-D", "warnings")
        run("cargo", "build", *flags, "--bin", name)
        groups = [["--bin", name, "--"]]
        if args == ["--loopback"]:
            if readback:
                readback.peer(work, env, tools)
            groups.append(["--test", "command", "--", "" if readback else "observer_peer::"])
        for group in groups:
            result = run("cargo", "test", *flags, *group, "--test-threads=1")
            print(result, end="")
            if not re.search(r"test result: ok\. [1-9]\d* passed; 0 failed; 0 ignored;", result):
                raise ValueError("missing required observer tests")
        if (
            tools["digest"](lock) != expected_lock
            or tools["digest"](source / "Cargo.lock") != POLICY["LOCK"]
        ):
            raise ValueError("lock changed")
        if not readback:
            # Run the fixed offline comparison on the checked binary before export.
            runpy.run_path(str(HERE / "test_observation_link.py"))["verify"](
                work / "target/debug" / name, env
            )
        if readback and args == ["--handoff"]:
            # Use the just-checked read-only binary while it remains
            # private to this isolated build. No exported binary or path.
            readback.handoff(work / "target/debug" / name)
        if args == [build_mode]:
            # No endpoint or observation arguments reach the binary here.
            binary = work / "target/debug" / name
            parent = ROOT / "private/evidence"
            if parent.is_symlink() or not parent.is_dir() or parent.stat().st_uid != os.geteuid():
                raise ValueError("private evidence directory required")
            directory = Path(
                tempfile.mkdtemp(prefix=name + "-" if readback else "task179-observer-", dir=parent)
            )
            output = directory / binary.name
            if binary.is_symlink() or not binary.is_file() or binary.stat().st_size > 134217728:
                raise ValueError("unexpected observer binary")
            with output.open("xb") as stream:
                stream.write(binary.read_bytes())
                stream.flush()
                os.fchmod(stream.fileno(), 0o700)
                os.fsync(stream.fileno())
            if tools["digest"](output) != tools["digest"](binary):
                raise ValueError("observer binary changed")
            print("Build:", output.relative_to(ROOT), tools["digest"](output))


if __name__ == "__main__":
    main(sys.argv[1:])
