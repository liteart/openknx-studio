# SPDX-License-Identifier: Apache-2.0
"""Restrict the disposable connected assembly to four non-test targets."""

import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

COMMANDS = {
    "task176-prepare-review": "prepare_main.rs",
    "task192-replacement-host": "connection_main.rs",
    "task194-collect-review": "capture_main.rs",
    "task196-replacement-session": "foreground_main.rs",
}
BROKER = "task153-broker-core"
LOCAL = {
    BROKER: "experiments/task153-broker",
    "task152-passkey-prototype": "experiments/task152-passkey",
    "knx-selected-product-parser": "poc/product-download",
    "knust": "fork",
}
GRAPH = "9899284afbd236a8f65905d8cbe26437247d55de5dc6a05b71963dba9d8543f0"
LIMIT = 128 * 1024


def check_commands(base, metadata):
    packages = [p for p in metadata["packages"] if p["source"] is None]
    if len(packages) != len(LOCAL) or {p["name"] for p in packages} != LOCAL.keys():
        raise ValueError("Unexpected local dependency")
    for package in packages:
        if (
            Path(package["manifest_path"])
            != base / LOCAL[package["name"]] / "Cargo.toml"
        ):
            raise ValueError("Unexpected local manifest")
    (broker,) = [p for p in packages if p["name"] == BROKER]
    if broker["id"] != metadata["resolve"]["root"]:
        raise ValueError("Unexpected foreground graph root")
    for name, source in COMMANDS.items():
        selected = [target for target in broker["targets"] if target["name"] == name]
        if (
            len(selected) != 1
            or selected[0]["kind"] != ["bin"]
            or Path(selected[0]["src_path"]) != base / LOCAL[BROKER] / "src" / source
        ):
            raise ValueError("Unexpected foreground command")


def graph_digest(base, raw):
    # Only the private build prefix varies. Keep each local suffix, the
    # edge depth, names, versions, source annotations and Cargo features.
    prefix = b" (" + os.fsencode(base) + b"/"
    if (
        not 0 < len(raw) <= LIMIT
        or b" (ROOT/" in raw
        or any(prefix + path.encode() + b")" not in raw for path in LOCAL.values())
    ):
        raise ValueError("Unexpected foreground dependency paths")
    return hashlib.sha256(raw.replace(prefix, b" (ROOT/")).hexdigest()


def check_graph(base):
    # Cargo metadata can unify features with development dependencies.
    # Inspect the separate normal and build tree for this exact host.
    with tempfile.TemporaryFile() as output:
        subprocess.run(
            [
                "cargo",
                "tree",
                "--offline",
                "--locked",
                "--target",
                "aarch64-apple-darwin",
                "--edges",
                "normal,build",
                "--prefix",
                "depth",
                "--charset",
                "ascii",
                "--color",
                "never",
                "-f",
                "{p}|{f}",
            ],
            cwd=base / LOCAL[BROKER],
            stdout=output,
            check=True,
            timeout=120,
        )
        output.seek(0)
        digest = graph_digest(base, output.read(LIMIT + 1))
    if digest != GRAPH:
        raise ValueError("Unrecognized foreground dependency graph")


def build(base, metadata, cargo):
    base = base.resolve(strict=True)
    if os.uname().machine != "arm64" or "CARGO_BUILD_TARGET" in os.environ:
        raise ValueError("Expected a native arm64 build")
    check_commands(base, metadata)
    check_graph(base)
    args = [arg for name in COMMANDS for arg in ("--bin", name)]
    cargo("build", "--locked", "--offline", *args)
    cargo("clippy", "--locked", "--offline", *args, "--", "-D", "warnings")
    print("foreground_graph_sha256=" + GRAPH, flush=True)
