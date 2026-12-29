# SPDX-License-Identifier: Apache-2.0
"""Build the editor policy against the pinned passive receiver and its test peer."""
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
REVISION = "7c444cb48a1960e967adb744180db5b35d0ea2ee"
LOCK = "b616b2a878eda527d603d8cc33f183b52ce47fa1eb10d8285d43952d0038b993"
FLAGS = ["--locked", "--offline", "--no-default-features", "--features", "dpt"]


def verify(loopback):
    tools = runpy.run_path(str(ROOT / "experiments/task020-guard/run_adapter_check.py"))
    git = tools["git_bytes"]
    fork = Path(os.environ["OBS_FORK"]).resolve(strict=True)
    if (Path(os.fsdecode(git(fork, "rev-parse", "--show-toplevel")).strip()).resolve() != fork
            or git(fork, "rev-parse", "HEAD").decode().strip() != REVISION
            or git(fork, "status", "--porcelain", "--untracked-files=all")):
        raise ValueError("A clean checkout of the Task-173 observation pin is required")
    with tempfile.TemporaryDirectory(prefix="switch-feedback-") as tmp:
        work = Path(tmp).resolve()
        env = tools["isolated_build_env"](work)
        source = work / "fork"
        pins = tools["export_pinned_tree"](fork, source, REVISION)
        if pins["Cargo.lock"]["sha256"] != LOCK:
            raise ValueError("Unexpected observation lockfile")
        # The test owns its UDP peer. Reuse the fork's handshake, transport
        # assertions and strict close fixture without implementing them here.
        tests = source / "tests"
        target = tests / "test_passive_group.rs"
        directory = tests / "test_passive_group"
        directory.mkdir()
        for name in ("assessment", "peer"):
            path = HERE / (name + ".rs")
            if path.is_symlink() or not path.is_file() or path.stat().st_size > 65536:
                raise ValueError("Unexpected test input")
            (directory / path.name).write_bytes(path.read_bytes())
        with target.open("a") as out:
            for name in ("assessment", "peer"):
                out.write(f'\n#[path = "test_passive_group/{name}.rs"]\nmod {name};\n')

        def run(*args):
            output = subprocess.check_output(args, cwd=source, env=env, timeout=240)
            return output.decode()

        run("rustfmt", "--edition", "2024", "--check",
            str(directory / "assessment.rs"), str(directory / "peer.rs"))
        host, = [line.removeprefix("host: ") for line in run("rustc", "-vV").splitlines()
                 if line.startswith("host: ")]
        info = json.loads(run("cargo", "metadata", "--format-version", "1",
                              "--filter-platform", host, *FLAGS))
        resolve = info["resolve"]
        active = [node["features"] for node in resolve["nodes"] if node["id"] == resolve["root"]]
        if active != [["dpt"]]:
            raise ValueError("Unexpected protocol features")
        test = ["--test", "test_passive_group"]
        run("cargo", "clippy", *FLAGS, *test, "--", "-D", "warnings")
        for group in (["assessment::", "peer::"] if loopback else ["assessment::"]):
            result = run("cargo", "test", *FLAGS, *test, "--", group, "--test-threads=1")
            print(result, end="")
            if not re.search(r"test result: ok\. [1-9]\d* passed; 0 failed; 0 ignored;", result):
                raise ValueError("Missing required tests")
        if tools["digest"](source / "Cargo.lock") != LOCK:
            raise ValueError("Observation dependencies changed")


if __name__ == "__main__":
    if sys.argv[1:] not in ([], ["--loopback"]):
        raise SystemExit("Expected no arguments or --loopback")
    verify(bool(sys.argv[1:]))
