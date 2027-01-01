"""Offline proof. Only the temporary test copy links the two experiments."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import stat
import subprocess
import sys
import tempfile
import tomllib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
BROKER = HERE.parent / "task153-broker"
PRODUCT = ROOT / "poc/product-download"
LOCK = "68dfbcf5abfb4f8d3a751102e68bdc5aa96605bc50e82e48bc4feb6837eee2e0"


# git show de571a6a582c87a0af8386c7431968037e8d1ba5:experiments/task020-guard/<name>
PROPERTY_SOURCES = {
    "guard.rs": "9207a71a8a490b7155f44999ebd947439744bec401573005390bbd9f6744f4e4",
    "dispatcher.rs": "44f3ebc689741e0899d9211c598c846883b636321471cfa618ab87965b65a160",
    "dispatcher_tests.rs": "8bdd0d7f0f693c0416ef57e6f1e29fc1f31e2aca7617fa17e4b23b088c467b01",
}


def pinned_packages(path):
    return {(p["name"], p["version"], p.get("source"), p.get("checksum"))
            for p in tomllib.loads(path.read_text())["package"]}


def copy_review_source(name, target):
    path = HERE / name
    if path.is_symlink() or not path.is_file() or path.stat().st_size > 65536:
        raise ValueError("Invalid replacement browser source")
    shutil.copyfile(path, target)


def stage_update(broker):
    for name in ("update_host.rs", "update_host_tests.rs", "update_host_main.rs"):
        copy_review_source(name, broker / "src" / name)
    with (broker / "src/lib.rs").open("a") as source:
        source.write("\npub mod update_host;\n")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task224-update-host"\npath = "src/update_host_main.rs"\n')


def check_update_refusals(command, empty):
    if os.geteuid() == 0 or not command.is_absolute():
        raise ValueError("Unprivileged local tests required")
    pins = ["a" * 64, "b" * 40]
    cases = [([], "arguments"), (["--approve", *pins], "arguments")]
    for action in ("--activate-reviewed-host", "--restore-reviewed-host"):
        cases.extend([([action, *pins], "installation"),
                      ([action, *pins, "extra"], "arguments"),
                      ([action, "0" * 64, pins[1]], "arguments")])
    empty.mkdir()
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                not result.stderr.startswith(f"replacement_update.{reason}: ".encode())):
            raise ValueError("Unexpected host update command result")
    print(f"HOST_UPDATE refusals={len(cases)}", flush=True)


def stage_placement(broker, journal):
    for name in ("placement.rs", "placement_tests.rs", "placement_source.rs",
                 "placement_store.rs", "placement_store_tests.rs", "archive.rs",
                 "archive_evidence.rs", "archive_socket.rs", "archive_socket_tests.rs", "archive_tests.rs"):
        copy_review_source(name, journal / name)
    with (journal / "preparation.rs").open("a") as source:
        source.write('\n#[path = "placement.rs"] pub(crate) mod placement;\n')
    copy_review_source("placement_identity.rs", broker / "src/macos_service/placement_identity.rs")
    with (broker / "src/macos_service/replacement_host.rs").open("a") as source:
        source.write('\n#[path = "placement_identity.rs"] pub(crate) mod placement_identity;\n')
    with (broker / "src/root_passkey.rs").open("a") as source:
        source.write("\npub use replacement::successor::preparation::placement::{"
                     "Failure as PlacementFailure, run as run_placement, Receipt as PlacementReceipt};\n")
        source.write("pub use replacement::successor::preparation::placement::archive::{"
                     "run as run_diagnostic_archive, Receipt as DiagnosticArchiveReceipt};\n")
    with (journal.parent / "tests.rs").open("a") as source:
        source.write('\ninclude!("replacement/placement_tests.rs");\n')
        source.write('include!("replacement/archive_tests.rs");\n')
    copy_review_source("placement_main.rs", broker / "src/placement_main.rs")
    copy_review_source("archive_main.rs", broker / "src/archive_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task198-place-review"\npath = "src/placement_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task199-preserve-diagnostic"\npath = "src/archive_main.rs"\n')


def stage_failed_diagnostic(broker, journal):
    # The unprivileged reader and the incident-specific offline command
    # share this comparison. Neither is part of the connected host.
    for name in ("failed_diagnostic.rs", "failed_diagnostic_tests.rs"):
        copy_review_source(name, journal / name)
    with (journal / "placement.rs").open("a") as source:
        source.write('\n#[path = "failed_diagnostic.rs"] pub(crate) mod failed_diagnostic;\n')
    with (broker / "src/root_passkey.rs").open("a") as source:
        source.write("pub use replacement::successor::preparation::placement::failed_diagnostic::{"
                     "run as run_failed_diagnostic, Receipt as FailedDiagnosticReceipt};\n")
    with (journal.parent / "tests.rs").open("a") as source:
        source.write('include!("replacement/failed_diagnostic_tests.rs");\n')
    copy_review_source("failed_diagnostic_main.rs", broker / "src/failed_diagnostic_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task209-check-failed-diagnostic"\n'
                       'path = "src/failed_diagnostic_main.rs"\n')


def stage_failed_archive(broker, journal):
    for name in ("failed_preservation.rs", "failed_preservation_tests.rs",
                 "failed_store.rs", "failed_store_tests.rs", "stopped_store_tests.rs", "restart_store_tests.rs", "refused_restart_store_tests.rs", "restart_timeout_store_tests.rs"):
        copy_review_source(name, journal / name)
    with (journal / "archive.rs").open("a") as source:
        source.write('\n#[path = "failed_store.rs"] pub(super) mod failed_store;\n')
    with (journal / "failed_diagnostic.rs").open("a") as source:
        source.write('\n#[path = "failed_preservation.rs"] pub(crate) mod preservation;\n')
    with (broker / "src/root_passkey.rs").open("a") as source:
        source.write("pub use replacement::successor::preparation::placement::failed_diagnostic::preservation::{"
                     "run as run_failed_preservation, Receipt as FailedArchiveReceipt};\n")
    with (journal.parent / "tests.rs").open("a") as source:
        source.write('include!("replacement/failed_preservation_tests.rs");\n')
    copy_review_source("failed_preservation_main.rs", broker / "src/failed_preservation_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task210-preserve-failed-diagnostic"\n'
                       'path = "src/failed_preservation_main.rs"\n')


def stage_expired_pair(broker, journal):
    # Proof-only staging: neither packaged helpers nor connected builds change.
    for name in ("expired_pair.rs", "expired_pair_tests.rs",
                 "checked_preservation.rs", "checked_preservation_tests.rs",
                 "unused_preservation.rs", "unused_preservation_tests.rs"):
        copy_review_source(name, journal / name)
    with (journal / "archive.rs").open("a") as source:
        source.write('\n#[path = "expired_pair.rs"] pub(crate) mod expired_pair;\n')
    with (broker / "src/root_passkey.rs").open("a") as source:
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::{"
                     "run as run_expired_pair, Receipt as ExpiredPairReceipt};\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "preservation::run as run_checked_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "unused::run as run_unused_preservation;\n")
    with (journal.parent / "tests.rs").open("a") as source:
        source.write('include!("replacement/expired_pair_tests.rs");\n')
        source.write('include!("replacement/checked_preservation_tests.rs");\n')
        source.write('include!("replacement/unused_preservation_tests.rs");\n')
    copy_review_source("expired_pair_main.rs", broker / "src/expired_pair_main.rs")
    copy_review_source("checked_preservation_main.rs", broker / "src/checked_preservation_main.rs")
    copy_review_source("unused_main.rs", broker / "src/unused_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task213-check-expired-pair"\n'
                       'path = "src/expired_pair_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task214-preserve-expired-pair"\n'
                       'path = "src/checked_preservation_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task231-preserve-unused"\n'
                       'path = "src/unused_main.rs"\n')


def stage_stopped(broker, journal):
    for name in ("stopped_preservation.rs", "stopped_preservation_tests.rs", "interrupted.rs", "refused_control.rs", "restart_uncertain.rs", "restart_preservation_tests.rs", "refused_restart.rs", "refused_restart_tests.rs", "restart_timeout.rs", "restart_timeout_tests.rs"):
        copy_review_source(name, journal / name)
    with (journal / "expired_pair.rs").open("a") as source:
        source.write('\n#[path = "stopped_preservation.rs"] pub(crate) mod stopped;\n')
    with (broker / "src/root_passkey.rs").open("a") as source:
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run as run_stopped_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run_interrupted as run_interrupted_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run_refused_control as run_refused_control_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run_restart_uncertain as run_restart_uncertain_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run_refused_restart as run_refused_restart_preservation;\n")
        source.write("pub use replacement::successor::preparation::placement::archive::expired_pair::"
                     "stopped::run_restart_timeout as run_restart_timeout_preservation;\n")
    with (journal.parent / "tests.rs").open("a") as source:
        source.write('include!("replacement/stopped_preservation_tests.rs");\n')
        source.write('include!("replacement/restart_preservation_tests.rs");\n')
        source.write('include!("replacement/refused_restart_tests.rs");\n')
        source.write('include!("replacement/restart_timeout_tests.rs");\n')
    copy_review_source("stopped_preservation_main.rs", broker / "src/stopped_preservation_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task218-preserve-stopped"\n'
                       'path = "src/stopped_preservation_main.rs"\n')
        manifest.write('\n[[bin]]\nname = "task221-preserve-interrupted"\n'
                       'path = "src/interrupted_main.rs"\n')
    copy_review_source("interrupted_main.rs", broker / "src/interrupted_main.rs")
    copy_review_source("refused_control_main.rs", broker / "src/refused_control_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task229-preserve-refused-control"\n'
                       'path = "src/refused_control_main.rs"\n')
    copy_review_source("restart_uncertain_main.rs", broker / "src/restart_uncertain_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task234-preserve-restart-uncertain"\n'
                       'path = "src/restart_uncertain_main.rs"\n')

    copy_review_source("refused_restart_main.rs", broker / "src/refused_restart_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task237-preserve-refused-restart"\n'
                       'path = "src/refused_restart_main.rs"\n')
    copy_review_source("restart_timeout_main.rs", broker / "src/restart_timeout_main.rs")
    with (broker / "Cargo.toml").open("a") as manifest:
        manifest.write('\n[[bin]]\nname = "task239-preserve-restart-timeout"\n'
                       'path = "src/restart_timeout_main.rs"\n')


def check_expired_pair_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task213-check-expired-pair"
    empty = base / "expired-pair-empty"
    empty.mkdir(mode=0o700)
    action, pin, original = "--check-expired-pair", "1" * 64, "1700000000123456789"
    valid = [action, pin, original]
    cases = [([], "Arguments"), (["--help"], "Arguments"),
             (valid[:-1], "Arguments"), (valid + ["extra"], "Arguments"),
             (["--check-diagnostic", pin, original], "Arguments"),
             (["--preserve-diagnostic", pin, original], "Arguments"),
             (["--serve-connection-check", pin, original], "Arguments"),
             (["--approve", pin, original], "Arguments"),
             ([action, "0" * 64, original], "Arguments"),
             ([action, "A" * 64, original], "Arguments"),
             (valid, "Source")]
    cases.extend(([action, pin, bad], "Arguments") for bad in
                 ("", "0" * 19, "0" + original[1:], original[:-1], original + "0",
                  "+" + original, "-" + original, original + "\n", "1.700000000123456789", "a" * 19))
    message = "expired_pair.refused: The expired diagnostic pair could not be verified."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected expired pair command result")
    print(f"EXPIRED_PAIR refusals={len(cases)}", flush=True)
    command = target / "debug/task214-preserve-expired-pair"
    files = "a3b0807db4343555923855f4a5d138995a38211a0587eb5edece7103534d91ba"
    recorded = "79d31f1a0f4ce2d1fa40f329828d45cffbb1aeabadbca533ed24b25bbe56d534"
    preserve = ["--preserve-expired-pair", files, original, recorded, "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (valid, "Arguments"), (preserve[:-1], "Arguments"),
             (preserve + ["extra"], "Arguments"), (preserve, "RootRequired")]
    for index, bad_values in enumerate((
        ("--approve", "--check-expired-pair", "--preserve-failed-diagnostic",
         "--serve-connection-check", "--serve-reviewed-replacement"),
        (recorded, "1" * 64, files.upper()), (original[:-1], "+" + original, "0" * 19),
        (files, "1" * 64, recorded.upper()), (files, recorded, "A" * 64, "0" * 64),
        ("A" * 40, "0" * 40, "1" * 39),
    )):
        for bad in bad_values:
            args = preserve.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    message = "checked_archive.refused: The expired review could not be preserved."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected checked archive command result")
    print(f"CHECKED_ARCHIVE refusals={len(cases)}", flush=True)


    command = target / "debug/task218-preserve-stopped"
    stopped = ["--preserve-stopped-review",
               "96b634f35b45cea8a8f31fcbb812a192690b7e445c6395b6a9819b0928dcc9ff", original,
               "8deca113e435618dca56b1451da9ab7d6b62793ed90e6d6821101a73cbce43a4",
               "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (preserve, "Arguments"), (stopped[:-1], "Arguments"),
             (stopped + ["extra"], "Arguments"), (stopped, "RootRequired")]
    for index, invalid in enumerate((("--serve-reviewed-replacement", "--preserve-expired-pair"),
                                     (files, "1" * 64), (original[:-1], "0" * 19),
                                     (recorded, "1" * 64), (stopped[1], "0" * 64),
                                     ("A" * 40, "0" * 40))):
        for bad in invalid:
            args = stopped.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        message = "stopped_archive.refused: The stopped review could not be preserved."
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected stopped archive command result")
    print(f"STOPPED_ARCHIVE refusals={len(cases)}", flush=True)

    command = target / "debug/task221-preserve-interrupted"
    interrupted = ["--preserve-interrupted-review",
               "8276b4fadccb997c25d78d958e13ce6619c915d5ce5ce9ad197d5e4b773247e1", original,
               "3efd57ac16ed8e2a1f191abced62a1ab358465cacb4e2b3caf63f635987c73bf",
               "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (stopped, "Arguments"), (interrupted[:-1], "Arguments"),
             (interrupted + ["extra"], "Arguments"), (interrupted, "RootRequired")]
    for index, invalid in enumerate((("--serve-reviewed-replacement", "--preserve-expired-pair"),
                                     (files, "1" * 64), (original[:-1], "0" * 19),
                                     (recorded, "1" * 64), (interrupted[1], "0" * 64),
                                     ("A" * 40, "0" * 40))):
        for bad in invalid:
            args = interrupted.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        message = "interrupted_archive.refused: The interrupted review could not be preserved."
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected interrupted archive command result")
    print(f"INTERRUPTED_ARCHIVE refusals={len(cases)}", flush=True)


    command = target / "debug/task229-preserve-refused-control"
    refused_control = ["--preserve-refused-control-review",
                      "3ab2eb0122f93cb50567f8302ae6296b2547c0579e61611edfa449a6868a9b13", original,
                      "3b3aa20ff66968f3cc6671364bf0c252e75a21472f4c4187c7c8ab541ea5a721",
                      "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (stopped, "Arguments"), (interrupted, "Arguments"),
             (preserve, "Arguments"), (refused_control[:-1], "Arguments"),
             (refused_control + ["extra"], "Arguments"), (refused_control, "RootRequired")]
    for index, invalid in enumerate((
            ("--serve-reviewed-replacement", "--approve", "--preserve-stopped-review", "--preserve-interrupted-review"),
            (files, stopped[1], interrupted[1], "1" * 64, refused_control[1].upper()),
            (original[:-1], "+" + original, "0" * 19),
            (recorded, stopped[3], interrupted[3], "1" * 64, refused_control[3].upper()),
            (refused_control[1], refused_control[3],
             "409ca9a7581c72e37c9f53e5831e441477078cf551524bdd21c10ba475678c90",
             "3fdafd5817c0d8e872daffa3efd6a8e0e6ce0a6cb4da24c9bc0a6959fe8ba10b",
             "c2e3a58b7692887c47f59e8b2bc54df9b40e5c3f23b3fb050b3d99043dce27b8", "A" * 64, "0" * 64),
            ("A" * 40, "0" * 40, "1" * 39))):
        for bad in invalid:
            args = refused_control.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        message = "refused_control_archive.refused: The refused Device Control review could not be preserved."
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected refused Device Control archive command result")
    print(f"REFUSED_CONTROL_ARCHIVE refusals={len(cases)}", flush=True)
    # A new incident must never widen one of the already-installed profiles.
    for name, message in (
            ("task218-preserve-stopped", "stopped_archive.refused: The stopped review could not be preserved."),
            ("task221-preserve-interrupted", "interrupted_archive.refused: The interrupted review could not be preserved."),
            ("task214-preserve-expired-pair", "checked_archive.refused: The expired review could not be preserved.")):
        result = subprocess.run([target / "debug" / name, *refused_control], cwd=empty,
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} (Arguments)\n".encode()):
            raise ValueError("An earlier archive command accepted the new profile")


def check_restart_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task234-preserve-restart-uncertain"
    empty = base / "restart-empty"
    empty.mkdir(mode=0o700)
    files = "bd1e4449998cebaa3c378bfde027f267b83e4c91bb752e81f2721028e6f06084"
    metadata = "afd87bed073968c45707797d36a1e2f8bb20d5765befcfe4f7c9cf252acafbff"
    diagnostic = "85003c10b6bca5cad1b6ed997a9563b291d54a564fc14cf56a5d25d2f6456ca9"
    spent = "b1ee12d5e6e8cf6f2877903ccc39da72b5af3713dc594300d496e6d34c61f391"
    journal = "a979658dd7c8663a8c05ec0b0a36b9ec254899f1a539c2551fb2e0fd598941d5"
    original = "1700000000123456789"
    valid = ["--preserve-restart-uncertain-review", files, original, metadata, "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (valid[:-1], "Arguments"),
             (valid + ["extra"], "Arguments"), (valid, "RootRequired")]
    for index, invalid in enumerate((
            ("--approve", "--preserve-stopped-review", "--preserve-interrupted-review",
             "--preserve-refused-control-review", "--preserve-unused-review"),
            (files.upper(), "1" * 64, "3ab2eb0122f93cb50567f8302ae6296b2547c0579e61611edfa449a6868a9b13"),
            (original[:-1], "+" + original, "0" * 19),
            (metadata.upper(), "1" * 64, "3b3aa20ff66968f3cc6671364bf0c252e75a21472f4c4187c7c8ab541ea5a721"),
            (files, metadata, diagnostic, spent, journal, "0" * 64, "A" * 64),
            ("A" * 40, "0" * 40, "1" * 39))):
        for bad in invalid:
            args = valid.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    message = "restart_uncertain_archive.refused: The uncertain restart review could not be preserved."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected restart archive command result")
    print(f"RESTART_UNCERTAIN_ARCHIVE refusals={len(cases)}", flush=True)
    for name, message in (
            ("task214-preserve-expired-pair", "checked_archive.refused: The expired review could not be preserved."),
            ("task218-preserve-stopped", "stopped_archive.refused: The stopped review could not be preserved."),
            ("task221-preserve-interrupted", "interrupted_archive.refused: The interrupted review could not be preserved."),
            ("task229-preserve-refused-control", "refused_control_archive.refused: The refused Device Control review could not be preserved."),
            ("task231-preserve-unused", "unused_archive.refused: The expired review could not be preserved.")):
        result = subprocess.run([target / "debug" / name, *valid], cwd=empty,
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} (Arguments)\n".encode()):
            raise ValueError("An earlier archive command accepted the restart profile")


def check_refused_restart_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task237-preserve-refused-restart"
    empty = base / "refused-restart-empty"
    empty.mkdir(mode=0o700)
    files = "6b46c18de59447db9aae828b06e542092656d75abf74c5335d36399ee850f8f9"
    metadata = "e57e6b207cb2fe7dd443e8cb790d94412f676647c66cfefe03329e637429ee52"
    diagnostic = "adc297ad9d8aa34b58a082b4a15e38e0e7d1ea8b1ce582b5e1a5c550944ed45d"
    spent = "cb5b360737f0384dae823f3d5ed7e7fd6c6bb9b0c9926cd2a9e3eb8f6ecfc6a8"
    journal = "81a06a0c0ed43dfa6714a95bdffadc4a803b75671c15e0dfba4a3298dfd3995f"
    original = "1700000000123456789"
    valid = ["--preserve-refused-restart-review", files, original, metadata, "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (valid[:-1], "Arguments"),
             (valid + ["extra"], "Arguments"), (valid, "RootRequired")]
    for index, invalid in enumerate((
            ("--approve", "--preserve-stopped-review", "--preserve-interrupted-review",
             "--preserve-refused-control-review", "--preserve-unused-review", "--preserve-restart-uncertain-review"),
            (files.upper(), "1" * 64, "bd1e4449998cebaa3c378bfde027f267b83e4c91bb752e81f2721028e6f06084", "3ab2eb0122f93cb50567f8302ae6296b2547c0579e61611edfa449a6868a9b13"),
            (original[:-1], "+" + original, "0" * 19),
            (metadata.upper(), "1" * 64, "afd87bed073968c45707797d36a1e2f8bb20d5765befcfe4f7c9cf252acafbff", "3b3aa20ff66968f3cc6671364bf0c252e75a21472f4c4187c7c8ab541ea5a721"),
            (files, metadata, diagnostic, spent, journal, "0" * 64, "A" * 64),
            ("A" * 40, "0" * 40, "1" * 39))):
        for bad in invalid:
            args = valid.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    message = "refused_restart_archive.refused: The refused restart diagnostic review could not be preserved."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected refused restart archive command result")
    print(f"REFUSED_RESTART_ARCHIVE refusals={len(cases)}", flush=True)
    for name, message in (
            ("task214-preserve-expired-pair", "checked_archive.refused: The expired review could not be preserved."),
            ("task218-preserve-stopped", "stopped_archive.refused: The stopped review could not be preserved."),
            ("task221-preserve-interrupted", "interrupted_archive.refused: The interrupted review could not be preserved."),
            ("task229-preserve-refused-control", "refused_control_archive.refused: The refused Device Control review could not be preserved."),
            ("task231-preserve-unused", "unused_archive.refused: The expired review could not be preserved."),
            ("task234-preserve-restart-uncertain", "restart_uncertain_archive.refused: The uncertain restart review could not be preserved.")):
        result = subprocess.run([target / "debug" / name, *valid], cwd=empty,
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} (Arguments)\n".encode()):
            raise ValueError("An earlier archive command accepted the refused restart profile")


def check_restart_timeout_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task239-preserve-restart-timeout"
    empty = base / "restart-timeout-empty"
    empty.mkdir(mode=0o700)
    files = "52373a4cd710ce4f9d595559a356c409b081e35717666290a879bb7de028ef3a"
    metadata = "4145d5d505621084790a4c0549e9198dc28f1e89d0210afb3131c2dbe1970a9d"
    diagnostic = "2eccb79eca0dbbc43c3aacd47ace7105e61e9c487773cebea4f7c08e7428ca45"
    spent = "a34e94afd8bc838863d192c596ce65eafa0324febeacd8b7f04ec34c731cfa19"
    journal = "67e3315967b9da9174d398ba6aa7bdd64b09b862303a5c3aa1d565a076886dc6"
    original = "1798751100758515621"
    valid = ["--preserve-restart-timeout-review", files, original, metadata, "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (valid[:-1], "Arguments"),
             (valid + ["extra"], "Arguments"), (valid, "RootRequired")]
    for index, invalid in enumerate((
            ("--approve", "--preserve-stopped-review", "--preserve-interrupted-review",
             "--preserve-refused-control-review", "--preserve-unused-review", "--preserve-restart-uncertain-review", "--preserve-refused-restart-review"),
            (files.upper(), "1" * 64, "bd1e4449998cebaa3c378bfde027f267b83e4c91bb752e81f2721028e6f06084", "3ab2eb0122f93cb50567f8302ae6296b2547c0579e61611edfa449a6868a9b13"),
            (original[:-1], "+" + original, "0" * 19),
            (metadata.upper(), "1" * 64, "afd87bed073968c45707797d36a1e2f8bb20d5765befcfe4f7c9cf252acafbff", "3b3aa20ff66968f3cc6671364bf0c252e75a21472f4c4187c7c8ab541ea5a721"),
            (files, metadata, diagnostic, spent, journal, "0" * 64, "A" * 64),
            ("A" * 40, "0" * 40, "1" * 39))):
        for bad in invalid:
            args = valid.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    message = "restart_timeout_archive.refused: The restart target acknowledgement timeout review could not be preserved."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected restart timeout archive command result")
    print(f"RESTART_TIMEOUT_ARCHIVE refusals={len(cases)}", flush=True)
    for name, message in (
            ("task237-preserve-refused-restart", "refused_restart_archive.refused: The refused restart diagnostic review could not be preserved."),
            ("task214-preserve-expired-pair", "checked_archive.refused: The expired review could not be preserved."),
            ("task218-preserve-stopped", "stopped_archive.refused: The stopped review could not be preserved."),
            ("task221-preserve-interrupted", "interrupted_archive.refused: The interrupted review could not be preserved."),
            ("task229-preserve-refused-control", "refused_control_archive.refused: The refused Device Control review could not be preserved."),
            ("task231-preserve-unused", "unused_archive.refused: The expired review could not be preserved."),
            ("task234-preserve-restart-uncertain", "restart_uncertain_archive.refused: The uncertain restart review could not be preserved.")):
        result = subprocess.run([target / "debug" / name, *valid], cwd=empty,
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} (Arguments)\n".encode()):
            raise ValueError("An earlier archive command accepted the restart timeout profile")


def check_unused_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task231-preserve-unused"
    empty = base / "unused-empty"
    empty.mkdir(mode=0o700)
    files = "2ca98c15d5d15e3628002c8d9c2ab0b60e3cc47b7c45a9531c02f945eae053b1"
    original = "1798725291179232018"
    recorded = "107c9ba125a143da338d0d66d54630d6a7446b80b73cfdce84e3d167d7ae06f9"
    valid = ["--preserve-unused-review", files, original, recorded, "3" * 64, "4" * 40]
    cases = [([], "Arguments"), (valid[:-1], "Arguments"),
             (valid + ["extra"], "Arguments"), (valid, "RootRequired")]
    for index, bad_values in enumerate((
        ("--approve", "--preserve-expired-pair", "--preserve-refused-control-review",
         "--serve-connection-check"),
        ("1" * 64, files.upper()), ("1798725291179232017", "0" * 19),
        ("1" * 64, recorded.upper()), (files, recorded, "0" * 64, "A" * 64),
        ("0" * 40, "A" * 40, "1" * 39),
    )):
        for bad in bad_values:
            args = valid.copy()
            args[index] = bad
            cases.append((args, "Arguments"))
    message = "unused_archive.refused: The expired review could not be preserved."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected unused archive command result")
    for name, key, description in (
        ("task214-preserve-expired-pair", "checked_archive", "The expired review could not be preserved."),
        ("task218-preserve-stopped", "stopped_archive", "The stopped review could not be preserved."),
        ("task221-preserve-interrupted", "interrupted_archive", "The interrupted review could not be preserved."),
        ("task229-preserve-refused-control", "refused_control_archive", "The refused Device Control review could not be preserved."),
    ):
        result = subprocess.run([target / "debug" / name, *valid], cwd=empty,
                                stdin=subprocess.DEVNULL, capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{key}.refused: {description} (Arguments)\n".encode()):
            raise ValueError("An earlier archive command accepted the unused profile")
    print(f"UNUSED_ARCHIVE refusals={len(cases)} earlier_profiles=4", flush=True)


def check_placement_command(base, broker):
    target = Path(os.environ.get("CARGO_TARGET_DIR", broker / "target"))
    if not target.is_absolute():
        target = broker / target
    command = target / "debug/task198-place-review"
    publish = ["--publish-review-files", "1" * 64, "2" * 64, "3" * 40]
    empty = base / "empty"
    empty.mkdir(mode=0o700)
    cases = [
        ([], "Arguments"), (["--help"], "Arguments"),
        (["--check-review-files", "extra"], "Arguments"),
        (["--check-review-files"], "Source"),
        (["--approve"], "Arguments"), (["--prepare-review"], "Arguments"),
        (publish[:-1], "Arguments"), (publish + ["extra"], "Arguments"),
        ([*publish[:-1], "A" * 40], "Arguments"),
        ([*publish[:-1], "0" * 40], "Arguments"),
        ([publish[0], publish[1], publish[1], publish[3]], "Arguments"),
        (publish, "RootRequired"),
    ]
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"review_files.refused: The review file check was refused. ({reason})\n".encode()):
            raise ValueError("Unexpected placement command result")
    print(f"PLACEMENT refusals={len(cases)}", flush=True)
    command = target / "debug/task199-preserve-diagnostic"
    preserve = ["--preserve-diagnostic", "1" * 64, "2" * 64, "3" * 64, "4" * 40]
    cases = [
        ([], "Arguments"), (["--help"], "Arguments"), (["--check-diagnostic"], "Arguments"),
        (["--check-diagnostic", preserve[1]], "Source"),
        (["--check-diagnostic", preserve[1], "extra"], "Arguments"),
        (["--publish-review-files", *publish[1:]], "Arguments"),
        (["--serve-connection-check"], "Arguments"), (["--approve"], "Arguments"),
        (preserve[:-1], "Arguments"), (preserve + ["extra"], "Arguments"),
        ([*preserve[:-1], "F" * 40], "Arguments"),
        ([*preserve[:-1], "0" * 40], "Arguments"),
        ([preserve[0], preserve[1], preserve[1], *preserve[3:]], "Arguments"),
        (preserve, "RootRequired"),
    ]
    message = "diagnostic_archive.refused: The diagnostic record or requested operation was refused."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected diagnostic preservation result")
    print(f"ARCHIVE refusals={len(cases)}", flush=True)
    command = target / "debug/task209-check-failed-diagnostic"
    action = "--check-expired-diagnostic"
    cases = [
        ([], "Arguments"), (["--help"], "Arguments"), ([action], "Arguments"),
        ([action, "1" * 64], "Source"), ([action, "1" * 64, "extra"], "Arguments"),
        ([action, "A" * 64], "Arguments"), ([action, "0" * 64], "Arguments"),
        ([action, "9" * 63], "Arguments"), ([action, "a" * 65], "Arguments"),
        (["--check-diagnostic", "1" * 64], "Arguments"), (preserve, "Arguments"),
        (publish, "Arguments"), (["--serve-connection-check"], "Arguments"),
        (["--approve"], "Arguments"), (["--clock", "1" * 64], "Arguments"),
    ]
    message = "failed_diagnostic.refused: The failed diagnostic records could not be verified."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected failed diagnostic check result")
    print(f"FAILED_DIAGNOSTIC refusals={len(cases)}", flush=True)
    command = target / "debug/task210-preserve-failed-diagnostic"
    archive = ["--preserve-failed-diagnostic", "1" * 64, "2" * 64, "3" * 64, "4" * 40]
    cases = [
        ([], "Arguments"), (["--help"], "Arguments"), (preserve, "Arguments"),
        (publish, "Arguments"), (["--check-expired-diagnostic", archive[1]], "Arguments"),
        (["--serve-connection-check"], "Arguments"), (["--approve"], "Arguments"),
        (archive[:-1], "Arguments"), (archive + ["extra"], "Arguments"),
        ([*archive[:-1], "A" * 40], "Arguments"), ([*archive[:-1], "0" * 40], "Arguments"),
        ([archive[0], "0" * 64, *archive[2:]], "Arguments"),
        ([archive[0], archive[1], archive[1], *archive[3:]], "Arguments"),
        ([*archive[:3], archive[2], archive[4]], "Arguments"),
        (archive, "RootRequired"),
    ]
    message = "failed_archive.refused: The expired diagnostic archive was refused."
    for args, reason in cases:
        result = subprocess.run([command, *args], cwd=empty, stdin=subprocess.DEVNULL,
                                capture_output=True, timeout=15)
        if (result.returncode != 1 or result.stdout or any(empty.iterdir()) or
                result.stderr != f"{message} ({reason})\n".encode()):
            raise ValueError("Unexpected failed archive command result")
    print(f"FAILED_ARCHIVE refusals={len(cases)}", flush=True)


def run(connected=False, *, terminal_only=False, device_only=False, after_reader=None,
        connection_only=False, transfer_only=False, build_foreground=False, placement_only=False, archive_only=False,
        build_administration=False, failed_diagnostic_only=False, failed_archive_only=False,
        build_retirement=False, expired_pair_only=False, checked_archive_only=False, unused_archive_only=False, restart_archive_only=False, refused_restart_archive_only=False, restart_timeout_archive_only=False, build_checked=False,
        update_only=False, build_update=False, build_stopped=False, build_interrupted=False, build_refused_control=False, build_unused=False, build_restart_uncertain=False, build_refused_restart=False, build_restart_timeout=False):
    offline_proofs = sum((placement_only, archive_only, failed_diagnostic_only, failed_archive_only,
                          expired_pair_only, checked_archive_only, unused_archive_only, restart_archive_only, refused_restart_archive_only, restart_timeout_archive_only, update_only))
    offline_builds = sum((build_administration, build_retirement, build_checked, build_update, build_stopped, build_interrupted, build_refused_control, build_unused, build_restart_uncertain, build_refused_restart, build_restart_timeout))
    offline_build = offline_builds != 0
    if offline_build and (connected or terminal_only or device_only or after_reader is not None or
                          connection_only or transfer_only or build_foreground or offline_proofs or
                          offline_builds != 1):
        raise ValueError("The offline administration build cannot run a proof.")
    if offline_proofs and (connected or offline_proofs != 1):
        raise ValueError("Choose one offline proof.")
    if build_foreground and (not connected or terminal_only or device_only or
                             connection_only or transfer_only or after_reader is not None):
        raise ValueError("The foreground build cannot run a proof.")
    if transfer_only and (not connected or terminal_only or device_only or connection_only or after_reader is not None):
        raise ValueError("The journal transfer requires its own connected proof.")
    if connection_only and (not connected or terminal_only or device_only or after_reader is not None):
        raise ValueError("The connection suite requires a separate connected proof.")
    if after_reader is not None and (not connected or terminal_only or device_only):
        raise ValueError("Unexpected independent reader mode")
    if device_only and (terminal_only or not connected):
        raise ValueError("The device suite requires the local connected proof.")
    if sys.platform != "darwin" or os.geteuid() == 0:
        raise SystemExit("Run unprivileged on macOS.")
    if terminal_only and not connected:
        raise ValueError("The terminal module belongs to the connected host.")
    if not (terminal_only or build_foreground or offline_build) and not os.environ.get("KNXPROD_GLASS_LITE_FIXTURE"):
        raise SystemExit("The registered private archive is required.")
    with tempfile.TemporaryDirectory(prefix="task166-") as work:
        base = Path(work)
        for package in (BROKER, HERE.parent / "task152-passkey", PRODUCT):
            target = base / package.relative_to(ROOT)
            for path in [package / "Cargo.toml", package / "Cargo.lock",
                         *(package / "src").rglob("*")]:
                if path.is_symlink():
                    raise ValueError("Unexpected link in proof sources")
                if path.is_dir():
                    continue
                if not path.is_file() or path.stat().st_size > 512 * 1024:
                    raise ValueError("Invalid proof input")
                dst = target / path.relative_to(package)
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(path, dst)
        guard = base / "experiments/task020-guard"
        guard.mkdir()
        for path in (HERE.parent / "task020-guard").glob("*.rs"):
            if path.is_symlink() or not path.is_file():
                raise ValueError("Invalid guard source")
            shutil.copyfile(path, guard / path.name)
        broker = base / BROKER.relative_to(ROOT)
        # Keep the current plan types and the optional archived test writer
        # in separate modules. Never compile this fixture into the service.
        fixture = broker / "src/guard"
        fixture.mkdir()
        archived = None if build_foreground or offline_build else os.environ.get("TASK027_PROPERTY_SOURCE")
        for name, expected in PROPERTY_SOURCES.items():
            path = Path(archived or guard) / name
            if path.is_symlink() or not path.is_file() or path.stat().st_size > 128 * 1024:
                raise ValueError("Invalid property writer source")
            data = path.read_bytes()
            if archived and hashlib.sha256(data).hexdigest() != expected:
                raise ValueError("Unexpected Task-153 property writer")
            (fixture / name).write_bytes(data)
        shutil.copyfile(HERE / "property_fixture.rs", fixture / "property_fixture.rs")
        with (fixture / "guard.rs").open("a") as source:
            source.write('\n#[cfg(test)] include!("property_fixture.rs");\n')
        with (broker / "src/lib.rs").open("a") as source:
            source.write('\n#[cfg(test)] #[allow(dead_code)] #[path="guard/guard.rs"] mod guard;\n')

        with (broker / "Cargo.toml").open("a") as manifest:
            manifest.write('\n[[bin]]\nname = "task169-replacement-review"\n'
                           'path = "src/review_main.rs"\n')
            manifest.write('\n[[bin]]\nname = "task172-replacement-check"\n'
                           'path = "src/host_main.rs"\n')
            manifest.write('\n[[bin]]\nname = "task176-prepare-review"\npath = "src/prepare_main.rs"\n')
            manifest.write('\n[dependencies.knx-selected-product-parser]\n'
                           'path = "../../poc/product-download"\n'
                           'default-features = false\n')
            if not connected:
                product = tomllib.loads((PRODUCT / "Cargo.toml").read_text())
                dep = product["dependencies"]["knust"]
                manifest.write(f'[dependencies.knust]\ngit = "{dep["git"]}"\n'
                               f'rev = "{dep["rev"]}"\ndefault-features = false\n'
                               'features = ["dpt"]\n')
        verifier = broker / "src/root_passkey"
        for source in ("replacement.rs", "replacement_tests.rs"):
            shutil.copyfile(HERE / source, verifier / source)
        journal = verifier / "replacement"
        journal.mkdir()
        for source in ("step_journal.rs", "step_journal_tests.rs", "execution_binding.rs", "execution_binding_tests.rs",
                       "successor.rs", "successor_tests.rs", "property_history.rs",
                       "presentation.rs", "review_tests.rs", "material.rs", "material_tests.rs",
                       "host_binding.rs", "host_tests.rs", "preparation.rs", "preparation_tests.rs",
                       "preview.rs", "preview.html", "preview_tests.rs"):
            copy_review_source(source, journal / source)
        browser = broker / "src/operator_browser"
        for name in ("review_bridge.rs", "review_client.rs", "review_browser.rs", "review.html", "review.js", "review_test.mjs"):
            copy_review_source(name, browser / name)
        with (broker / "src/operator_browser.rs").open("a") as source:
            source.write("\n#[allow(dead_code)]\npub(crate) mod review_bridge;\n"
                         "pub(crate) mod review_client;\nmod review_browser;\n"
                         "pub fn run_replacement_review(arguments: Vec<OsString>) -> Result<(), Error> {\n"
                         "    review_browser::run(arguments)\n}\n")
        copy_review_source("review_main.rs", broker / "src/review_main.rs")
        copy_review_source("host_main.rs", broker / "src/host_main.rs")
        copy_review_source("prepare_main.rs", broker / "src/prepare_main.rs")
        copy_review_source("replacement_host.rs", broker / "src/macos_service/replacement_host.rs")
        with (broker / "src/macos_service.rs").open("a") as source:
            source.write("\npub mod replacement_host;\n")
        with (broker / "src/root_passkey.rs").open("a") as source:
            source.write("\n#[allow(dead_code)]\npub(crate) mod replacement;\n"
                         "pub use replacement::successor::preparation::{Error as PreparationError, run as run_prepare_review, run_preview as run_device_preview};\n")
        with (verifier / "tests.rs").open("a") as source:
            source.write('\ninclude!("replacement/material_tests.rs");\ninclude!("replacement/preparation_tests.rs");\ninclude!("replacement/preview_tests.rs");\n')
            source.write('\ninclude!("replacement/host_tests.rs");\n')
            source.write('\ninclude!("replacement/execution_binding_tests.rs");\n')
            source.write('\ninclude!("replacement_tests.rs");\ninclude!("replacement/step_journal_tests.rs");\ninclude!("replacement/successor_tests.rs");\ninclude!("replacement/review_tests.rs");\n')

        allowed = pinned_packages(BROKER / "Cargo.lock") | pinned_packages(PRODUCT / "Cargo.lock")
        lock = LOCK
        if not connected:
            stage_placement(broker, journal)
            if update_only or build_update:
                stage_update(broker)
            if not (build_administration or build_update):
                stage_failed_diagnostic(broker, journal)
                stage_failed_archive(broker, journal)
                if not offline_build or build_checked or build_stopped or build_interrupted or build_refused_control or build_unused or build_restart_uncertain or build_refused_restart or build_restart_timeout:
                    stage_expired_pair(broker, journal)
                    if not offline_build or build_stopped or build_interrupted or build_refused_control or build_restart_uncertain or build_refused_restart or build_restart_timeout:
                        stage_stopped(broker, journal)
        if connected:
            import verify_connected
            allowed |= pinned_packages(verify_connected.configure(
                base, broker, journal, terminal_only=terminal_only))
            lock = verify_connected.LOCK
        if after_reader is not None:
            # Supplied only by the independent temporary build, never via
            # an argument or environment variable of the operator service.
            if after_reader.name != "task180-image-readback":
                raise ValueError("Unexpected independent reader")
            flags = os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK
            with os.fdopen(os.open(after_reader, flags), "rb") as source:
                meta = os.fstat(source.fileno())
                if (not stat.S_ISREG(meta.st_mode) or meta.st_uid != os.geteuid()
                        or not 0 < meta.st_size <= 134217728):
                    raise ValueError("Unexpected independent reader")
                binary = source.read(meta.st_size + 1)
                if len(binary) != meta.st_size:
                    raise ValueError("Independent reader changed")
            selected = broker / "checked-after-reader"
            with selected.open("xb+") as target:
                target.write(binary)
                target.seek(0)
                if target.read(len(binary) + 1) != binary:
                    raise ValueError("Independent reader copy failed")
                os.fchmod(target.fileno(), 0o700)
            del binary
            copy_review_source("writer_handoff_tests.rs", journal / "writer_handoff_tests.rs")
            with (journal.parent / "tests.rs").open("a") as src:
                src.write('include!("replacement/writer_handoff_tests.rs");\n')

        def cargo(*args, capture=False):
            return subprocess.run(["cargo", *args], cwd=broker, check=True, timeout=360,
                                  stdout=subprocess.PIPE if capture else None, text=capture)

        result = subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                        "--filter-platform", "aarch64-apple-darwin"], cwd=broker,
                       check=True, timeout=120, stdout=subprocess.PIPE)
        lockfile = broker / "Cargo.lock"
        digest = hashlib.sha256(lockfile.read_bytes()).hexdigest()
        if pinned_packages(lockfile) - allowed:
            raise ValueError("Unpinned dependency")
        if digest != lock:
            raise ValueError(f"Unexpected combined lock digest {digest}")
        if offline_build:
            import foreground_build
            foreground_build.build(base, json.loads(result.stdout), cargo,
                                   administration=build_administration, retirement=build_retirement,
                                   checked=build_checked, update=build_update, stopped=build_stopped,
                                   interrupted=build_interrupted,
                                   refused_control=build_refused_control, unused=build_unused, restart_uncertain=build_restart_uncertain,
                                   refused_restart=build_refused_restart, restart_timeout=build_restart_timeout)
            return
        if update_only:
            args = ("--locked", "--offline")
            cargo("clippy", *args, "--lib", "--tests", "--", "-D", "warnings")
            cargo("test", *args, "--lib", "update_host::")
            for name in ("task153-install-preflight", "task224-update-host"):
                cargo("test", *args, "--bin", name)
            cargo("build", *args, "--bin", "task224-update-host")
            debug = Path(json.loads(result.stdout)["target_directory"]) / "debug"
            check_update_refusals(debug / "task224-update-host", base / "empty")
            return
        if connected:
            metadata = json.loads(result.stdout)
            verify_connected.check_metadata(metadata)
            verify_connected.stage_input(broker, terminal_only=terminal_only)
            if build_foreground:
                import foreground_build
                foreground_build.build(base, metadata, cargo)
                return
            if not terminal_only:
                verify_connected.compile_peer(base)
        if terminal_only:
            cargo("clippy", "--locked", "--offline", "--lib", "--tests", "--", "-D", "warnings")
            cargo("test", "--locked", "--offline", "--lib", verify_connected.INPUT_TESTS)
            return
        clients = ["--bin", "task169-replacement-review", "--bin", "task172-replacement-check", "--bin", "task176-prepare-review"]
        if connected:
            clients.extend(["--bin", "task192-replacement-host", "--bin", "task194-collect-review",
                            "--bin", "task196-replacement-session"])
        else:
            clients.extend(["--bin", "task198-place-review", "--bin", "task199-preserve-diagnostic",
                            "--bin", "task209-check-failed-diagnostic", "--bin", "task210-preserve-failed-diagnostic",
                            "--bin", "task213-check-expired-pair", "--bin", "task214-preserve-expired-pair",
                            "--bin", "task218-preserve-stopped", "--bin", "task221-preserve-interrupted",
                            "--bin", "task229-preserve-refused-control", "--bin", "task231-preserve-unused",
                            "--bin", "task234-preserve-restart-uncertain",
                            "--bin", "task237-preserve-refused-restart",
                            "--bin", "task239-preserve-restart-timeout"])
        cargo("build", "--locked", "--offline", "--lib", *clients)
        cargo("clippy", "--locked", "--offline", "--lib", "--tests", *clients, "--", "-D", "warnings")
        if not connected:
            check_placement_command(base, broker)
            check_expired_pair_command(base, broker)
            check_unused_command(base, broker)
            check_restart_command(base, broker)
            check_refused_restart_command(base, broker)
            check_restart_timeout_command(base, broker)
            if restart_timeout_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::restart_timeout_review_",
                      "root_passkey::tests::refused_restart_review_",
                      "root_passkey::tests::refused_control_review_",
                      "root_passkey::tests::restart_uncertain_review_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::")
                return
            if refused_restart_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::refused_restart_review_",
                      "root_passkey::tests::refused_control_review_",
                      "root_passkey::tests::restart_uncertain_review_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::")
                return
            if restart_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::restart_uncertain_review_",
                      "root_passkey::tests::refused_control_review_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::")
                return
            if unused_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::unused_review_",
                      "root_passkey::tests::checked_preservation_",
                      "root_passkey::tests::expired_pair_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::")
                return
            if checked_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::checked_preservation_", "root_passkey::tests::stopped_review_", "root_passkey::tests::interrupted_review_", "root_passkey::tests::refused_control_review_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::")
                return
            if expired_pair_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::expired_pair_")
                return
            if failed_archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::failed_preservation_",
                      "root_passkey::replacement::successor::preparation::placement::archive::failed_store::",
                      "root_passkey::replacement::successor::preparation::placement::failed_diagnostic::preservation::")
                return
            if failed_diagnostic_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::failed_diagnostic_",
                      "root_passkey::replacement::successor::preparation::placement::failed_diagnostic::")
                return
            if placement_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::placement_",
                      "root_passkey::replacement::successor::preparation::placement::store::")
                return
            if archive_only:
                cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                      "root_passkey::tests::archive_",
                      "root_passkey::replacement::successor::preparation::placement::archive::")
                return
        if connected and not (after_reader or connection_only or device_only):
            verify_connected.check_foreground_commands()
            cargo("test", "--locked", "--offline", "--test", "foreground-signals")
            cargo("test", "--locked", "--offline", "--lib", "macos_service::foreground::tests::")
        if after_reader is not None:
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "--test-threads=1", "protected_writer_handoff")
            return
        if connection_only:
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "--test-threads=1", "replacement_connection_", "replacement_endpoint_")
            return
        if transfer_only:
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "--test-threads=1", "journal_transfer_", "journal_destination_")
            return
        if device_only:
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "--test-threads=1", "device_before", "device_review", "device_dispatch")
            return
        full_filters = ("root_passkey::tests::", "assertion_store::tests::",
              "macos_service::review_endpoint::timing_tests::",
              "macos_service::review_endpoint::delivery::tests::",
              "operator_browser::review_client::capture::",
              "macos_service::connection_check::tests::", "operator_browser::review_client::connection_probe::tests::",
              "root_passkey::replacement::successor::preparation::preview::tests::",
              "root_passkey::replacement::successor::preparation::placement::",
              "root_passkey::replacement::step_journal::tests::",
              "root_passkey::replacement::step_journal::connected::sampling_tests::",
              "root_passkey::replacement::step_journal::connected::device_dispatch::tests::",
              "operator_connection::review_channel::device_before::device_review::tests::")
        if connected:
            verify_connected.run_full_test_groups(cargo, full_filters)
        else:
            # Keep the existing per-invocation timeout and partition the
            # additional archive fixtures away from the original group.
            checked_store = "root_passkey::replacement::successor::preparation::placement::archive::failed_store::tests::checked_store_"
            interrupted_review = "root_passkey::tests::interrupted_review_"
            refused_control_review = "root_passkey::tests::refused_control_review_"
            checked_review = "root_passkey::tests::checked_preservation_"
            unused_review = "root_passkey::tests::unused_review_"
            restart_review = "root_passkey::tests::restart_uncertain_review_"
            refused_restart_review = "root_passkey::tests::refused_restart_review_"
            restart_timeout_review = "root_passkey::tests::restart_timeout_review_"
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "--skip", "root_passkey::tests::expired_pair_",
                  "--skip", restart_timeout_review, "--skip", refused_restart_review, "--skip", restart_review, "--skip", unused_review, "--skip", interrupted_review, "--skip", refused_control_review, "--skip", checked_review, "--skip", checked_store, *full_filters)
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  "root_passkey::tests::expired_pair_")
            cargo("test", "--locked", "--offline", "--lib", "--", "--show-output",
                  checked_review, checked_store, interrupted_review, refused_control_review, unused_review, restart_review, refused_restart_review, restart_timeout_review)
        cargo("test", "--locked", "--offline", "--lib", "operator_browser::review_browser::", "--", "--show-output")
        if connected:
            cargo("test", "--locked", "--offline", "--lib", verify_connected.INPUT_TESTS)


if __name__ == "__main__":
    options = sys.argv[1:]
    if options not in ([], ["--placement-only"], ["--archive-only"], ["--failed-diagnostic-only"],
                       ["--failed-archive-only"], ["--expired-pair-only"], ["--checked-archive-only"], ["--unused-archive-only"], ["--restart-archive-only"], ["--refused-restart-archive-only"], ["--restart-timeout-archive-only"],
                       ["--build-administration"], ["--build-retirement"], ["--build-checked"],
                       ["--build-stopped"], ["--build-interrupted"], ["--build-refused-control"], ["--build-unused"], ["--build-restart-uncertain"], ["--build-refused-restart"], ["--build-restart-timeout"], ["--build-update"], ["--update-only"]):
        raise SystemExit("Expected no argument, --placement-only, --archive-only, "
                         "--failed-diagnostic-only, --failed-archive-only, --expired-pair-only, "
                         "--checked-archive-only, --unused-archive-only, --restart-archive-only, --refused-restart-archive-only, --restart-timeout-archive-only, --build-administration, --build-retirement, --build-checked, --build-stopped, --build-interrupted, --build-refused-control, --build-unused, --build-restart-uncertain, --build-refused-restart, --build-restart-timeout, --build-update or --update-only.")
    run(placement_only=options == ["--placement-only"], archive_only=options == ["--archive-only"],
        failed_diagnostic_only=options == ["--failed-diagnostic-only"],
        failed_archive_only=options == ["--failed-archive-only"],
        expired_pair_only=options == ["--expired-pair-only"],
        checked_archive_only=options == ["--checked-archive-only"],
        unused_archive_only=options == ["--unused-archive-only"],
        restart_archive_only=options == ["--restart-archive-only"],
        refused_restart_archive_only=options == ["--refused-restart-archive-only"],
        restart_timeout_archive_only=options == ["--restart-timeout-archive-only"],
        build_administration=options == ["--build-administration"],
        build_retirement=options == ["--build-retirement"],
        build_refused_restart=options == ["--build-refused-restart"],
        build_restart_timeout=options == ["--build-restart-timeout"],
        build_restart_uncertain=options == ["--build-restart-uncertain"],
        build_unused=options == ["--build-unused"],
        build_refused_control=options == ["--build-refused-control"],
        build_interrupted=options == ["--build-interrupted"],
        build_stopped=options == ["--build-stopped"],
        build_checked=options == ["--build-checked"],
        update_only=options == ["--update-only"], build_update=options == ["--build-update"])
