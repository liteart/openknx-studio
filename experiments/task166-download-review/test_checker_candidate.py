# SPDX-License-Identifier: Apache-2.0
"""Local staging tests. No installation, authenticator or device."""

import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

C = runpy.run_path(str(Path(__file__).with_name("checker_candidate.py")))


class CandidateTests(unittest.TestCase):
    def test_explicit_offline_commands_only(self):
        for args in (
            [],
            ["--check-replacement"],
            ["--stage-checker", "../escape"],
            ["--stage-checker", "trial", "more"],
            ["--check-inventory", "trial"],
            ["--check-inventory", "trial", "0" * 64],
        ):
            with self.subTest(args=args), self.assertRaises(ValueError):
                C["parse"](args)

    def test_directory_conflict_and_symlink(self):
        with tempfile.TemporaryDirectory() as tmp:
            parent = Path(tmp).resolve()
            directory = C["reserve"](parent, "local")
            self.assertEqual(directory.stat().st_mode & 0o7777, 0o700)
            with self.assertRaises(FileExistsError):
                C["reserve"](parent, "local")
            alias = parent / "alias"
            alias.symlink_to(directory)
            with self.assertRaises(ValueError):
                C["directory"](alias, 0o700)

    def test_no_follow_links_mode_bound_and_no_overwrite(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp).resolve() / "record"
            C["publish"](path, b"test", 0o600)
            with self.assertRaises(FileExistsError):
                C["publish"](path, b"changed", 0o600)
            self.assertEqual(C["read"](path, 0o600, 4), b"test")
            for mode, size in [(0o600, 3), (0o755, 4)]:
                with self.assertRaises(ValueError):
                    C["read"](path, mode, size)
            os.link(path, path.with_name("hardlink"))
            with self.assertRaises(ValueError):
                C["read"](path, 0o600, 4)
            link = path.with_name("link")
            link.symlink_to(path)
            with self.assertRaises(ValueError):
                C["read"](link, 0o600, 4)

    def test_wrong_digest_unqualified_artifact_and_extra_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp).resolve()
            payload = b"{}"
            C["publish"](root / C["RECORD"], payload, 0o600)
            C["publish"](root / C["LEAF"], b"fake", 0o755)
            digest = hashlib.sha256(payload).hexdigest()
            with self.assertRaises(ValueError):
                C["verify"](root, "f" * 64)
            with self.assertRaises(ValueError):
                C["verify"](root, digest)
            (root / "extra").touch()
            with self.assertRaises(ValueError):
                C["verify"](root, digest)

    def test_signature_requires_runtime_ad_hoc_and_one_cdhash(self):
        valid = (
            "Signature=adhoc\nCodeDirectory v=20500 flags=0x10002(adhoc,runtime)\nCDHash="
            + "c" * 40
        )
        self.assertEqual(C["cdhash"](valid), "c" * 40)
        for invalid in (
            valid.replace("runtime", "linker-signed"),
            valid.replace("adhoc", "other"),
            valid + "\n" + valid,
            valid[:-1],
        ):
            with self.assertRaises(ValueError):
                C["cdhash"](invalid)


def exercise(name, expected):
    # The installed name is never used as an input path. All mutations
    # apply only to our own temporary copies of the two reviewed files.
    C["parse"](["--check-inventory", name, expected])
    original = C["ROOT"] / "private/evidence" / ("task177-checker-" + name)
    pins = C["verify"](original, expected)

    def denied(root, digest):
        try:
            C["verify"](root, digest)
        except (ValueError, OSError, subprocess.SubprocessError):
            return
        raise AssertionError("altered candidate accepted")

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        artifact, record = root / C["LEAF"], root / C["RECORD"]
        C["publish"](artifact, C["read"](original / C["LEAF"], 0o755, C["LIMIT"]), 0o755)
        raw = C["read"](original / C["RECORD"], 0o600, 16384)
        C["publish"](record, raw, 0o600)
        if C["verify"](root, expected) != pins:
            raise AssertionError("clean copy mismatch")
        denied(root, "f" * 64)
        extra = root / "extra"
        extra.write_bytes(b"")
        denied(root, expected)
        extra.unlink()
        artifact.chmod(0o777)
        denied(root, expected)
        artifact.chmod(0o755)
        record.write_bytes(raw + b"\n")
        denied(root, expected)
        denied(root, C["sha"](raw + b"\n"))
        doc = json.loads(raw)
        for field, value in (
            ("editor_commit", "0" * 40),
            ("combined_lock_sha256", "f" * 64),
            ("executable_cdhash", "f" * 40),
            ("authorization", True),
        ):
            changed = C["encode"]({**doc, field: value})
            record.write_bytes(changed)
            denied(root, C["sha"](changed))
        record.write_bytes(raw)
        with artifact.open("r+b") as file:
            file.seek(16384)
            byte = file.read(1)[0]
            file.seek(16384)
            file.write(bytes([byte ^ 1]))
        denied(root, expected)
    if C["verify"](original, expected) != pins:
        raise AssertionError("candidate changed")
    print("PASS: staged copy, ten refusals and unchanged original")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--with-candidate":
        exercise(*sys.argv[2:])
    else:
        unittest.main()
