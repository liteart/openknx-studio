"""Run the selected connected dispatcher against the pinned loopback peer only."""
import hashlib
import os
from pathlib import Path
import runpy
import shutil
import subprocess

import verify

FORK = "a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0"
SIM = "2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138"
EXTENDED = "c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf"
LOCK = "87418e0fdd733df28ae19df3a870a7fa50c01f0a8a2dc5258c1cb0d15449fd22"


def compile_peer(base):
    archive = Path(os.environ["KNXPROD_GLASS_LITE_FIXTURE"])
    if archive.is_symlink() or not archive.is_file() or archive.stat().st_size > 2_097_152:
        raise ValueError("Invalid archive")
    data = archive.read_bytes()
    if hashlib.sha256(data).hexdigest() != "c8feaa000ca891df90b455a4ae27de9e1c0e3d3e5cf53e63cf944807f755c7e9":
        raise ValueError("Unexpected archive digest")
    fixture = base / "registered.knxprod"
    fixture.write_bytes(data)
    os.environ["KNXPROD_GLASS_LITE_FIXTURE"] = str(fixture)
    for key, digest in [("PLAN_SIM", SIM), ("PLAN_SIM_EXTENDED", EXTENDED)]:
        os.environ["TASK027_" + key] = str(build_peer(base, key, digest))


def build_peer(base, key, digest):
    sim = Path(os.environ[key]).resolve(strict=True)
    files = sorted((sim / "src").rglob("*.rs")) + [sim / "Cargo.toml", sim / "Cargo.lock"]
    copied = base / key
    lines = bytearray()
    for source in files:
        name = source.relative_to(sim)
        if source.is_symlink() or not source.is_file() or source.stat().st_size > 4_194_304:
            raise ValueError("Unexpected peer input")
        data = source.read_bytes()
        lines.extend(f"{hashlib.sha256(data).hexdigest()}  {name}\n".encode())
        dst = copied / name
        dst.parent.mkdir(exist_ok=True, parents=True)
        dst.write_bytes(data)
    if hashlib.sha256(lines).hexdigest() != digest:
        raise ValueError("Unexpected simulator sources")
    notice = (sim.parent if key == "PLAN_SIM" else sim) / "LICENSE"
    if notice.is_symlink() or not notice.is_file() or notice.stat().st_size > 8192:
        raise ValueError("Missing simulator license")
    text = notice.read_bytes()
    if hashlib.sha256(text).hexdigest() != "b3cbddc1ab72768ea9e9e9e111b7510c452bd4876f8f47f652ee7adfaebe1f2b":
        raise ValueError("Unexpected simulator license")
    (copied / "LICENSE").write_bytes(text)
    target = Path(os.environ["CARGO_TARGET_DIR"]).resolve(strict=True) / "peer"
    subprocess.run(["cargo", "build", "--lib", "--locked", "--offline", "--target-dir", target],
                   cwd=copied, check=True, timeout=360)
    output = base / ("loopback-peer-" + key)
    subprocess.run(["rustc", "--edition", "2024", "-Dwarnings", verify.HERE / "loopback_peer.rs",
                    "--extern", f"knx_sim={target}/debug/libknx_sim.rlib",
                    "-L", f"dependency={target}/debug/deps", "-o", output],
                   cwd=base, check=True, timeout=60)
    return output


def configure(base, broker, journal):
    fork = Path(os.environ["PLAN_FORK"]).resolve(strict=True)
    helper = runpy.run_path(str(verify.HERE.parent / "task020-guard/run_adapter_check.py"))
    git = helper["git_bytes"]
    if git(fork, "rev-parse", "HEAD").decode().strip() != FORK or git(
            fork, "status", "--porcelain", "--untracked-files=all"):
        raise ValueError("A clean Task-165 checkout is required")
    pinned = base / "fork"
    helper["export_pinned_tree"](fork, pinned, FORK)
    # Only the temporary copies use a path dependency, with one knust type
    # identity for both the editor and its test broker.
    product = base / verify.PRODUCT.relative_to(verify.ROOT) / "Cargo.toml"
    lines = product.read_text().splitlines()
    indices = [n for n, line in enumerate(lines) if line.startswith("knust = ")]
    index, = indices
    lines[index] = 'knust = { path = "../../fork", default-features = false, features = ["dpt"] }'
    product.write_text("\n".join(lines) + "\n")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write("""
[dependencies.knust]
path = "../../fork"
default-features = false
features = ["dpt", "experimental-management-writes"]
[dependencies.tokio]
version = "=1.54.1"
default-features = false
features = ["rt", "net", "time"]
""")
    verify.copy_review_source("review_channel.rs", broker / "src/operator_connection/review_channel.rs")
    with (broker / "src/operator_connection.rs").open("a") as target:
        target.write("\n#[allow(dead_code)]\npub(crate) mod review_channel;\n")
    verify.copy_review_source("review_endpoint.rs", broker / "src/macos_service/review_endpoint.rs")
    with (broker / "src/macos_service.rs").open("a") as target:
        target.write("\n#[cfg(test)]\npub(crate) mod review_endpoint;\n")
    # Only the explicitly connected rehearsal includes tests that bind real
    # ephemeral loopback TCP or create UnixStream software pairs.
    browser = broker / "src/operator_browser"
    verify.copy_review_source("review_browser_tests.rs", browser / "review_browser_tests.rs")
    with (browser / "review_client.rs").open("a") as source:
        source.write('\n#[cfg(test)]\nimpl Client {\n'
                     '    pub(crate) fn synthetic(stream: UnixStream) -> Result<(Self, Vec<u8>), Error> {\n'
                     '        Self::start(stream, Instant::now() + super::LIFETIME)\n    }\n'
                     '    pub(super) fn synthetic_until(stream: UnixStream, deadline: Instant) -> Result<(Self, Vec<u8>), Error> {\n'
                     '        Self::start(stream, deadline)\n    }\n}\n')
    with (browser / "review_client.rs").open("a") as source:
        source.write("""
#[cfg(test)]
impl Client {
    pub(crate) fn fixture_connect(directory: &Path, deadline: Instant, require_root: bool) -> Result<(Self, Vec<u8>), Error> {
        use std::os::unix::fs::MetadataExt;
        let metadata = std::fs::symlink_metadata(directory).map_err(|_| Error::ServiceUnavailable)?;
        if !metadata.is_dir() || metadata.uid() != geteuid().as_raw() || metadata.mode() & 0o7777 != 0o700 {
            return Err(Error::ServiceUnavailable);
        }
        let file = std::fs::File::open(directory).map_err(|_| Error::ServiceUnavailable)?;
        crate::macos_config::no_granting_acl(&file).map_err(|_| Error::ServiceUnavailable)?;
        let leaf = Path::new(REPLACEMENT_SOCKET).file_name().ok_or(Error::ServiceUnavailable)?;
        let path = directory.join(leaf);
        Self::connect_at(&path, deadline, |stream| {
            if require_root { trusted_service(stream) } else {
                crate::macos_peer::inspect_peer(stream).is_ok_and(|peer|
                    peer.uid() == geteuid().as_raw() && peer.gid() == nix::unistd::getegid().as_raw())
            }
        })
    }
}
""")
    with (browser / "review_browser.rs").open("a") as source:
        source.write('\n#[cfg(test)]\n#[path = "review_browser_tests.rs"]\nmod transport_tests;\n')
    bootstrap = browser / "bootstrap.rs"
    source = bootstrap.read_text()
    marker = "#[cfg(test)]\nmod tests {"
    if source.count(marker) != 1:
        raise ValueError("Unexpected bootstrap test module")
    accessor = ('#[cfg(test)]\nimpl Bootstrap {\n'
                '    pub(crate) fn fixture_path(&self) -> PathBuf {\n'
                '        self.directory.join("bootstrap.html")\n    }\n}\n')
    bootstrap.write_text(source.replace(marker, accessor + marker))
    module = journal / "step_journal"
    module.mkdir()
    shutil.copyfile(verify.HERE / "connected.rs", module / "connected.rs")
    (module / "connected").mkdir()
    shutil.copyfile(verify.PRODUCT / "plan-proof/selections.rs", module / "connected/selections.rs")
    with (journal / "step_journal.rs").open("a") as src:
        src.write("\npub(crate) mod connected;\n")
    shutil.copyfile(verify.HERE / "connected_tests.rs", journal / "connected_tests.rs")
    verify.copy_review_source("endpoint_tests.rs", journal / "endpoint_tests.rs")
    with (journal.parent / "tests.rs").open("a") as src:
        src.write('\ninclude!("replacement/connected_tests.rs");\ninclude!("replacement/endpoint_tests.rs");\n')
    return pinned / "Cargo.lock"


def check_metadata(metadata):
    packages = [p for p in metadata["packages"] if p["name"] == "knust"]
    if len(packages) != 1 or packages[0]["source"] is not None:
        raise ValueError("Expected only the exported local fork")
    ids = [n["features"] for n in metadata["resolve"]["nodes"] if n["id"] == packages[0]["id"]]
    if ids != [["dpt", "experimental-management-writes"]]:
        raise ValueError("Unexpected fork features")


if __name__ == "__main__":
    verify.run(connected=True)
