# SPDX-License-Identifier: Apache-2.0
"""Offline selected readback build. Only --loopback exercises the owned test peer."""

import os
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
REVISION = "a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0"
LOCK = "6c2dd526f961373f59a941e577bc1aecc7f844036d788fb5e246c2d7f4010297"
NAME = "task180-image-readback"


def prepare(work, src, tests, copy, manifest):
    product = work / "product"
    product.mkdir()
    parent = HERE.parent
    for source in [parent / "Cargo.toml", *sorted((parent / "src").rglob("*.rs"))]:
        if source.is_symlink() or not source.is_file() or source.stat().st_size > 1048576:
            raise ValueError("unexpected product source")
        destination = product / source.relative_to(parent)
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination.write_bytes(source.read_bytes())
    path = product / "Cargo.toml"
    lines = path.read_text().splitlines()
    (index,) = [n for n, line in enumerate(lines) if line.startswith("knust = ")]
    lines[index] = 'knust = { path = "../fork", default-features = false, features = ["dpt"] }'
    path.write_text("\n".join(lines) + "\n")
    copy("postcheck.rs", src / "main.rs")
    copy("acquire.rs", src / "acquire.rs")
    copy("writer.rs", src / "writer.rs")
    copy("postcheck_peer.rs", tests / "command.rs")
    return manifest.replace("task179-switch-observer", NAME).replace(
        "[dev-dependencies]",
        'knx-selected-product-parser = { path = "../product", default-features = false }\n[dev-dependencies]',
    )


def peer(work, env, tools):
    sys.path.insert(0, str(HERE.parents[2] / "experiments/task166-download-review"))
    import verify_connected

    archive = Path(os.environ["KNXPROD_GLASS_LITE_FIXTURE"])
    if (
        archive.is_symlink()
        or not archive.is_file()
        or archive.stat().st_size != 601604
        or tools["digest"](archive)
        != "c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9"
    ):
        raise ValueError("registered private archive required")
    fixture = work / "registered.knxprod"
    fixture.write_bytes(archive.read_bytes())
    env["KNXPROD_GLASS_LITE_FIXTURE"] = str(fixture)
    os.environ["CARGO_TARGET_DIR"] = str(work)
    env["TASK180_PEER"] = str(verify_connected.build_peer(work, "PLAN_SIM", verify_connected.SIM))


def handoff(binary):
    sys.path.insert(0, str(HERE.parents[2] / "experiments/task166-download-review"))
    import verify

    verify.run(connected=True, after_reader=binary)


if __name__ == "__main__":
    runpy.run_path(str(HERE / "observer_check.py"))["main"](sys.argv[1:], sys.modules[__name__])
