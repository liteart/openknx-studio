"""Build only the selected commands or exercise the pinned loopback proof."""
import hashlib
import os
from pathlib import Path
import re
import runpy
import shutil
import subprocess
import sys

import verify

FORK = "a494c9e1d3c4fcf6ca27aa04cdf2f898380061f0"
SIM = "2721cfe39a74a844e13b8a7d9b246f42233a2f24b11ceceaffe15ed8e1a45138"
EXTENDED = "c77317c599ab0cfa91d37e34284e8e6af42702bc8bb196de8ca14fc07f6feecf"
LOCK = "ed7acc4621f4af076a131c9429fc6356577178507dbb20d9b303edee13473f07"
INPUT_TESTS = "operator_connection::review_channel::device_input::"


def full_test_groups(inventory, filters):
    """Partition the unchanged full selector; reject an unexpected libtest list."""
    if not isinstance(inventory, str) or len(inventory) > 262144:
        raise ValueError("Invalid connected test inventory")
    tests = []
    summary = None
    for line in inventory.splitlines():
        if not line:
            continue
        if match := re.fullmatch(r"(\d+) tests?, (\d+) benchmarks?", line):
            if summary is not None or int(match[2]) != 0:
                raise ValueError("Unexpected connected test summary")
            summary = int(match[1])
            continue
        if summary is not None or not line.endswith(": test"):
            raise ValueError("Unexpected connected test listing")
        name = line.removesuffix(": test")
        if (len(name) > 256 or not re.fullmatch(r"[A-Za-z_]\w*(?:::[A-Za-z_]\w*)+", name, re.ASCII)
                or not any(selected in name for selected in filters)):
            raise ValueError("Unexpected connected test name")
        tests.append(name)
    if (not tests or len(tests) > 2048 or len(tests) != len(set(tests))
            or summary is not None and summary != len(tests)):
        raise ValueError("Incomplete or repeated connected test inventory")

    # Each libtest process is serial. The macOS reproduction observes transient
    # Busy results during concurrent process creation even for private stores.
    # Keep immediate reacquisition assertions independent of other test spawns.
    # Split the long connected work while retaining the 360 s command limit.
    labels = ("connected-peer", "device-dispatch", "device-review", "journal-transfer",
              "remaining-root", "remaining-library")
    groups = [[] for _ in labels]
    root = "root_passkey::tests::"
    for name in sorted(tests):
        if name == root + "connected_peer_runs_only_on_loopback":
            index = 0
        elif name.startswith(root + "device_dispatch_"):
            index = 1
        elif (name.startswith(tuple(root + prefix for prefix in
                                   ("device_before_", "device_review_", "device_purpose_")))
              or name == root + "selected_page_submits_its_own_assertion_once"):
            index = 2
        elif name.startswith(root + "journal_transfer_"):
            index = 3
        elif name.startswith(root):
            index = 4
        else:
            index = 5
        groups[index].append(name)
    flattened = [name for group in groups for name in group]
    if (any(not group for group in groups) or len(flattened) != len(set(flattened))
            or set(flattened) != set(tests)):
        raise ValueError("Incomplete or repeated connected test groups")
    return tuple((label, tuple(group)) for label, group in zip(labels, groups, strict=True))


def run_full_test_groups(cargo, filters):
    # --list does not execute tests. Exact names then preserve the original
    # coverage without fragile overlapping positive/negative substring filters.
    result = cargo("test", "--locked", "--offline", "--lib", "--", "--list", "--format=terse",
                   *filters, capture=True)
    groups = full_test_groups(result.stdout, filters)
    print(f"CONNECTED_GROUPS tests={sum(len(names) for _, names in groups)} groups={len(groups)}",
          flush=True)
    for label, names in groups:
        print(f"CONNECTED_GROUP {label} tests={len(names)} threads=1", flush=True)
        cargo("test", "--locked", "--offline", "--lib", "--", "--show-output", "--test-threads=1",
              "--exact", *names)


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


def configure_input_dependencies(broker):
    # Only the private staging tree gets a terminal source and these features.
    manifest = broker / "Cargo.toml"
    text = manifest.read_text()
    original = 'nix = { version = "=0.31.3", default-features = false, features = ["socket", "user", "fs"] }'
    if text.splitlines().count(original) != 1:
        raise ValueError("Unexpected broker terminal dependencies")
    manifest.write_text(text.replace(original,
        'nix = { version = "=0.31.3", default-features = false, '
        'features = ["socket", "user", "fs", "term", "process", "signal"] }\n'
        'zeroize = { version = "=1.9.1", default-features = false }'))


def stage_input(broker, *, terminal_only):
    channel = broker / "src/operator_connection/review_channel"
    channel.mkdir()
    if not terminal_only:
        for name in ("device_before.rs", "device_review.rs"):
            verify.copy_review_source(name, channel / name)
    for name in ("device_input.rs", "device_input_tests.rs"):
        verify.copy_review_source(name, channel / name)
    with channel.with_suffix(".rs").open("a") as source:
        source.write("\nmod device_input;\n")


def configure(base, broker, journal, *, terminal_only=False):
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
    configure_input_dependencies(broker)
    with (broker / "src/operator_connection.rs").open("a") as target:
        target.write("\n#[allow(dead_code)]\npub(crate) mod review_channel;\n")
    if terminal_only:
        # Only stage_input supplies the terminal module. No endpoint, network
        # driver or executable path for either peer is needed in this build.
        return pinned / "Cargo.lock"
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task192-replacement-host"\npath = "src/connection_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task194-collect-review"\npath = "src/capture_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task196-replacement-session"\npath = "src/foreground_main.rs"\n')
        manifest.write('\n[[test]]\nname = "foreground-signals"\npath = "src/signal_process_test.rs"\nharness = false\n')
    for name in ("foreground_main.rs", "signal_process_test.rs"):
        verify.copy_review_source(name, broker / "src" / name)
    for name in ("foreground.rs", "foreground_signals.rs"):
        verify.copy_review_source(name, broker / "src/macos_service" / name)
    verify.copy_review_source("capture_main.rs", broker / "src/capture_main.rs")
    delivery = broker / "src/macos_service/review_endpoint"
    delivery.mkdir()
    verify.copy_review_source("journal_delivery.rs", delivery / "delivery.rs")
    verify.copy_review_source("connection_main.rs", broker / "src/connection_main.rs")
    verify.copy_review_source("connection_check.rs", broker / "src/macos_service/connection_check.rs")
    verify.copy_review_source("review_channel.rs", broker / "src/operator_connection/review_channel.rs")
    verify.copy_review_source("review_endpoint.rs", broker / "src/macos_service/review_endpoint.rs")
    with delivery.with_suffix(".rs").open("a") as target:
        target.write("\n#[allow(dead_code)]\npub(crate) mod delivery;\n")
    with (broker / "src/operator_browser.rs").open("a") as target:
        target.write("\npub use review_client::capture::run as run_journal_capture;\n")
    with (broker / "src/macos_service.rs").open("a") as target:
        target.write("\npub(crate) mod review_endpoint;\npub mod connection_check;\n")
        target.write("#[cfg(not(test))]\nmod foreground_signals;\npub mod foreground;\n")
    # Only the explicitly connected rehearsal includes tests that bind real
    # ephemeral loopback TCP or create UnixStream software pairs.
    browser = broker / "src/operator_browser"
    client = browser / "review_client"
    (client / "connection_probe").mkdir(parents=True)
    (client / "capture").mkdir()
    verify.copy_review_source("journal_capture.rs", client / "capture.rs")
    verify.copy_review_source("journal_destination.rs", client / "capture/destination.rs")
    verify.copy_review_source("journal_capture_tests.rs", client / "capture/tests.rs")
    verify.copy_review_source("connection_probe.rs", client / "connection_probe.rs")
    verify.copy_review_source("connection_probe_tests.rs", client / "connection_probe/tests.rs")
    with (browser / "review_client.rs").open("a") as source:
        source.write("\npub(crate) mod connection_probe;\npub(crate) mod capture;\n")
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
        source.write('\n#[cfg(test)]\n#[path = "review_browser_tests.rs"]\npub(crate) mod transport_tests;\n')
    with (broker / "src/operator_browser.rs").open("a") as source:
        source.write('\n#[cfg(test)]\npub(crate) use review_browser::transport_tests::Fixture as CaptureHttp;\n')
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
    verify.copy_review_source("device_dispatch.rs", module / "connected/device_dispatch.rs")
    shutil.copyfile(verify.PRODUCT / "plan-proof/selections.rs", module / "connected/selections.rs")
    with (journal / "step_journal.rs").open("a") as src:
        src.write("\npub(crate) mod connected;\n")
    shutil.copyfile(verify.HERE / "connected_tests.rs", journal / "connected_tests.rs")
    verify.copy_review_source("endpoint_tests.rs", journal / "endpoint_tests.rs")
    for name in ("journal_delivery_tests.rs", "connection_tests.rs", "device_before_tests.rs", "device_review_tests.rs", "device_dispatch_tests.rs", "host_dispatch_tests.rs"):
        verify.copy_review_source(name, journal / name)
    with (journal.parent / "tests.rs").open("a") as src:
        src.write('\ninclude!("replacement/connected_tests.rs");\ninclude!("replacement/endpoint_tests.rs");\n')
        src.write('include!("replacement/device_before_tests.rs");\n')
        src.write('include!("replacement/journal_delivery_tests.rs");\n')
        src.write('include!("replacement/connection_tests.rs");\n')
        src.write('include!("replacement/device_review_tests.rs");\n')
        src.write('include!("replacement/device_dispatch_tests.rs");\n')
        src.write('include!("replacement/host_dispatch_tests.rs");\n')
    return pinned / "Cargo.lock"


def check_foreground_commands():
    """Use the newly built temporary binaries only, never an installed command."""
    if os.geteuid() == 0:
        raise ValueError("The foreground CLI refusal proof requires an ordinary account.")
    folder = Path(os.environ["CARGO_TARGET_DIR"]).resolve(strict=True) / "debug"
    active = "--serve-reviewed-replacement"
    cases = [
        ([], "arguments"),
        (["--check-operator-connection"], "arguments"),
        ([active + "=extra"], "arguments"),
        ([active, "path"], "arguments"),
        (["--check-replacement", active], "arguments"),
        ([b"\xff"], "arguments"),
        (["--check-replacement"], "diagnostic"),
        (["--serve-connection-check"], "diagnostic"),
        ([active], "foreground"),
    ]
    for args, code in cases:
        binary = folder / "task196-replacement-session"
        result = subprocess.run([binary, *args], stdin=subprocess.DEVNULL, capture_output=True,
                                timeout=5, check=False)
        if (result.returncode != 1 or result.stdout or len(result.stderr) > 256
                or not result.stderr.startswith(f"replacement_session.{code}: ".encode())):
            raise ValueError("Unexpected foreground command result")
    for name in ("task172-replacement-check", "task192-replacement-host"):
        result = subprocess.run([folder / name, active], stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=5, check=False)
        if result.returncode != 1 or result.stdout or b"Arguments" not in result.stderr:
            raise ValueError("A diagnostic command did not reject the device mode.")
    print("PASS 9 foreground refusals and 2 diagnostic mode refusals", flush=True)


def check_metadata(metadata):
    packages = [p for p in metadata["packages"] if p["name"] == "knust"]
    if len(packages) != 1 or packages[0]["source"] is not None:
        raise ValueError("Expected only the exported local fork")
    ids = [n["features"] for n in metadata["resolve"]["nodes"] if n["id"] == packages[0]["id"]]
    if ids != [["dpt", "experimental-management-writes"]]:
        raise ValueError("Unexpected fork features")
    for name, version, expected in (
        ("nix", "0.31.3", ["feature", "fs", "memoffset", "process", "signal", "socket", "term", "user"]),
        ("zeroize", "1.9.1", ["alloc", "default", "serde", "zeroize_derive"]),
    ):
        selected = [p for p in metadata["packages"] if p["name"] == name and p["version"] == version]
        if len(selected) != 1 or [
            node["features"] for node in metadata["resolve"]["nodes"]
            if node["id"] == selected[0]["id"]
        ] != [expected]:
            raise ValueError("Unexpected terminal dependency features")


if __name__ == "__main__":
    options = sys.argv[1:]
    if options not in ([], ["--terminal-only"], ["--device-only"], ["--connection-only"],
                       ["--transfer-only"], ["--build-foreground"]):
        raise SystemExit("Expected at most one supported proof or foreground build mode.")
    verify.run(connected=True, terminal_only=options == ["--terminal-only"],
               device_only=options == ["--device-only"], connection_only=options == ["--connection-only"],
               transfer_only=options == ["--transfer-only"], build_foreground=options == ["--build-foreground"])
