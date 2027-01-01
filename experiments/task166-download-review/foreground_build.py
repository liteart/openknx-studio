# SPDX-License-Identifier: Apache-2.0
"""Restrict each disposable assembly to a fixed set of non-test targets."""

import hashlib
import os
from pathlib import Path
import subprocess
import tempfile
from typing import NamedTuple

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
OFFLINE_KNUST = "287bd5c94644688ac2eb93bf09f10a37bc509e0c"


class Profile(NamedTuple):
    name: str
    commands: dict[str, str]
    local: dict[str, str]
    graph: str


FOREGROUND = Profile("foreground", COMMANDS, LOCAL, GRAPH)
ADMINISTRATION = Profile(
    "administration",
    {
        "task198-place-review": "placement_main.rs",
        "task199-preserve-diagnostic": "archive_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    {name: path for name, path in LOCAL.items() if name != "knust"},
    "e9e672ea36d4130107d563a39db7a30182ff260576a7e20d828f5f8d741c33fb",
)
RETIREMENT = Profile(
    "retirement",
    {
        "task210-preserve-failed-diagnostic": "failed_preservation_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)
CHECKED = Profile(
    "checked",
    {
        "task214-preserve-expired-pair": "checked_preservation_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

STOPPED = Profile(
    "stopped",
    {
        "task218-preserve-stopped": "stopped_preservation_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

INTERRUPTED = Profile(
    "interrupted",
    {
        "task221-preserve-interrupted": "interrupted_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

REFUSED_CONTROL = Profile(
    "refused_control",
    {
        "task229-preserve-refused-control": "refused_control_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

UNUSED = Profile(
    "unused",
    {
        "task231-preserve-unused": "unused_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

RESTART_UNCERTAIN = Profile(
    "restart_uncertain",
    {
        "task234-preserve-restart-uncertain": "restart_uncertain_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

REFUSED_RESTART = Profile(
    "refused_restart",
    {
        "task237-preserve-refused-restart": "refused_restart_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)
RESTART_TIMEOUT = Profile(
    "restart_timeout",
    {
        "task239-preserve-restart-timeout": "restart_timeout_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)

UPDATE = Profile(
    "update",
    {
        "task224-update-host": "update_host_main.rs",
        "task153-install-preflight": "install_preflight.rs",
    },
    ADMINISTRATION.local,
    ADMINISTRATION.graph,
)


def check_commands(base, metadata, profile=FOREGROUND):
    packages = [p for p in metadata["packages"] if p["source"] is None]
    if (
        len(packages) != len(profile.local)
        or {p["name"] for p in packages} != profile.local.keys()
    ):
        raise ValueError("Unexpected local dependency")
    for package in packages:
        if (
            Path(package["manifest_path"])
            != base / profile.local[package["name"]] / "Cargo.toml"
        ):
            raise ValueError("Unexpected local manifest")
    if profile in (ADMINISTRATION, RETIREMENT, CHECKED, STOPPED, INTERRUPTED, REFUSED_CONTROL, UNUSED, RESTART_UNCERTAIN, REFUSED_RESTART, RESTART_TIMEOUT, UPDATE):
        (knust,) = [p for p in metadata["packages"] if p["name"] == "knust"]
        (node,) = [n for n in metadata["resolve"]["nodes"] if n["id"] == knust["id"]]
        if (
            knust["source"]
            != f"git+https://github.com/dphi/knust.git?rev={OFFLINE_KNUST}#{OFFLINE_KNUST}"
            or node["features"] != ["dpt"]
        ):
            raise ValueError("Unexpected offline protocol dependency")
    (broker,) = [p for p in packages if p["name"] == BROKER]
    if broker["id"] != metadata["resolve"]["root"]:
        raise ValueError(f"Unexpected {profile.name} graph root")
    for name, source in profile.commands.items():
        selected = [target for target in broker["targets"] if target["name"] == name]
        if (
            len(selected) != 1
            or selected[0]["kind"] != ["bin"]
            or Path(selected[0]["src_path"]) != base / LOCAL[BROKER] / "src" / source
        ):
            raise ValueError(f"Unexpected {profile.name} command")


def graph_digest(base, raw, profile=FOREGROUND):
    # Only the private build prefix varies. Keep each local suffix, the
    # edge depth, names, versions, source annotations and Cargo features.
    prefix = b" (" + os.fsencode(base) + b"/"
    if (
        not 0 < len(raw) <= LIMIT
        or b" (ROOT/" in raw
        or any(
            prefix + path.encode() + b")" not in raw for path in profile.local.values()
        )
    ):
        raise ValueError(f"Unexpected {profile.name} dependency paths")
    return hashlib.sha256(raw.replace(prefix, b" (ROOT/")).hexdigest()


def check_graph(base, profile=FOREGROUND):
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
        digest = graph_digest(base, output.read(LIMIT + 1), profile)
    if digest != profile.graph:
        raise ValueError(f"Unrecognized {profile.name} dependency graph")


def build(
    base,
    metadata,
    cargo,
    *,
    administration=False,
    retirement=False,
    checked=False,
    stopped=False,
    interrupted=False,
    refused_control=False,
    unused=False,
    restart_uncertain=False,
    refused_restart=False,
    restart_timeout=False,
    update=False,
):
    base = base.resolve(strict=True)
    if sum((administration, retirement, checked, stopped, interrupted, refused_control, unused, restart_uncertain, refused_restart, restart_timeout, update)) > 1:
        raise ValueError("Select only one offline build")
    profile = ADMINISTRATION if administration else FOREGROUND
    if retirement:
        profile = RETIREMENT
    if checked:
        profile = CHECKED
    if stopped:
        profile = STOPPED
    if interrupted:
        profile = INTERRUPTED
    if refused_control:
        profile = REFUSED_CONTROL
    if unused:
        profile = UNUSED
    if restart_uncertain:
        profile = RESTART_UNCERTAIN
    if refused_restart:
        profile = REFUSED_RESTART
    if restart_timeout:
        profile = RESTART_TIMEOUT
    if update:
        profile = UPDATE
    if os.uname().machine != "arm64" or "CARGO_BUILD_TARGET" in os.environ:
        raise ValueError("Expected a native arm64 build")
    check_commands(base, metadata, profile)
    check_graph(base, profile)
    args = [arg for name in profile.commands for arg in ("--bin", name)]
    cargo("build", "--locked", "--offline", *args)
    cargo("clippy", "--locked", "--offline", *args, "--", "-D", "warnings")
    print(profile.name + "_graph_sha256=" + profile.graph, flush=True)
