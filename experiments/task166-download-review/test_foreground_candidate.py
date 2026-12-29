# SPDX-License-Identifier: Apache-2.0
"""Offline staging checks. Modify only disposable copies, never execute a candidate."""

import json
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
import unittest

STAGE = runpy.run_path(str(Path(__file__).with_name("foreground_candidate.py")))
C = STAGE["C"]
FILES = STAGE["FILES"]
RECORD = STAGE["RECORD"]
LOG = STAGE["LOG"]
MARKER = ("foreground_graph_sha256=" + STAGE["GRAPH"] + "\n").encode()


class CandidateTests(unittest.TestCase):
    def test_explicit_private_commands_only(self):
        parse = STAGE["parse"]
        self.assertEqual(parse(["--stage-foreground", "a1"]), ("a1", None))
        self.assertEqual(
            parse(["--check-foreground", "a1", "a" * 64]), ("a1", "a" * 64)
        )
        for args in (
            [],
            ["--stage-checker", "a"],
            ["--check-foreground", "a"],
            ["--stage-foreground", "a", "extra"],
            ["--serve-reviewed-replacement"],
            ["--check-foreground", "a", "a" * 64, "extra"],
        ):
            with self.subTest(args=args), self.assertRaises(ValueError):
                parse(args)
        for name in ("", "/", "../x", "-flag", "a/b", "é", "A", "0" * 41):
            with self.subTest(name=name), self.assertRaises(ValueError):
                parse(["--stage-foreground", name])
        for pin in ("", "0" * 64, "a" * 63, "A" * 64, "a" * 65, "a" * 64 + "\n"):
            with self.subTest(pin=pin), self.assertRaises(ValueError):
                parse(["--check-foreground", "a", pin])

    def test_parent_permission_link_collision_and_no_overwrite(self):
        with tempfile.TemporaryDirectory() as temp:
            parent = Path(temp).resolve()
            root = STAGE["reserve"](parent, "set")
            with self.assertRaises(FileExistsError):
                STAGE["reserve"](parent, "set")
            link = parent / "alias"
            link.symlink_to(root)
            with self.assertRaises(ValueError):
                STAGE["reserve"](link, "other")
            root.chmod(0o770)
            with self.assertRaises(ValueError):
                STAGE["reserve"](root, "other")
            marker = parent / "evidence"
            C["publish"](marker, b"first", 0o600)
            with self.assertRaises(FileExistsError):
                C["publish"](marker, b"other", 0o600)
            self.assertEqual(marker.read_bytes(), b"first")

    def test_exactly_one_graph_marker(self):
        checked = STAGE["checked_log"]
        self.assertEqual(checked(MARKER), STAGE["sha"](MARKER))
        for log in (
            b"",
            MARKER[:-3],
            MARKER * 2,
            b"extra" + MARKER,
            MARKER.replace(b"sha", b"SHA"),
        ):
            with self.assertRaises(ValueError):
                checked(log)

    def test_reject_cache_drift_and_links(self):
        with tempfile.TemporaryDirectory() as temp:
            src = Path(temp).resolve()
            (src / ".git").mkdir()
            (src / ".cargo-ok").touch()
            (src / "src").mkdir()
            item = src / "src/lib.rs"
            item.write_bytes(b"original")
            pins = {"src/lib.rs": {"sha256": STAGE["sha"](b"original")}}
            check = STAGE["check_acl"]
            check(src, pins)
            extra = src / "src/extra"
            extra.touch()
            with self.assertRaises(ValueError):
                check(src, pins)
            extra.unlink()
            item.write_bytes(b"modified")
            with self.assertRaises(ValueError):
                check(src, pins)
            item.unlink()
            item.symlink_to(src / ".cargo-ok")
            with self.assertRaises((ValueError, OSError)):
                check(src, pins)

    def test_wrong_claims_fail_before_code_inspection(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp).resolve()
            for name in FILES.values():
                C["publish"](root / name, b"not code", 0o755)
            C["publish"](root / LOG, MARKER, 0o600)
            for raw in (
                b"[]",
                b"{}",
                b'{"artifacts":{},"artifacts":{}}',
                b'{"artifacts":[]}',
            ):
                (root / RECORD).write_bytes(raw)
                (root / RECORD).chmod(0o600)
                with self.assertRaises(ValueError):
                    STAGE["verify"](root, STAGE["sha"](raw))


def exercise(name, expected):
    STAGE["parse"](["--check-foreground", name, expected])
    source = STAGE["ROOT"] / "private/evidence" / ("task197-foreground-" + name)
    check = STAGE["verify"]
    pins = check(source, expected)
    refused = 0

    def denied(digest=expected):
        nonlocal refused
        try:
            check(copy, digest)
        except (ValueError, OSError, subprocess.SubprocessError):
            refused += 1
            return
        raise AssertionError("altered foreground set accepted")

    with tempfile.TemporaryDirectory() as temp:
        parent = Path(temp).resolve()
        copy = STAGE["reserve"](parent, "copy")
        record, log = copy / RECORD, copy / LOG
        original = C["read"](source / RECORD, 0o600, STAGE["RECORD_LIMIT"])
        build_log = C["read"](source / LOG, 0o600, STAGE["LOG_LIMIT"])
        C["publish"](record, original, 0o600)
        C["publish"](log, build_log, 0o600)
        for leaf in FILES.values():
            C["publish"](
                copy / leaf, C["read"](source / leaf, 0o755, C["LIMIT"]), 0o755
            )
        if check(copy, expected) != pins:
            raise AssertionError("clean private copy differs")
        wrong = ("1" if expected[0] != "1" else "2") + expected[1:]
        denied(wrong)
        extra = copy / "extra"
        extra.touch()
        denied()
        extra.unlink()
        copy.chmod(0o755)
        denied()
        copy.chmod(0o700)
        log.write_bytes(build_log + b"extra\n")
        denied()
        log.write_bytes(build_log)
        record.chmod(0o644)
        denied()
        record.chmod(0o600)
        # Unknown metadata must fail even when the artifact bytes, mode,
        # signature and previously retained inventory digest still match.
        collector = copy / FILES["task194-collect-review"]
        attribute = "org.openknxstudio.test-foreground-copy"
        subprocess.run(
            ["/usr/bin/xattr", "-w", attribute, "unexpected", collector],
            check=True,
            timeout=5,
        )
        denied()
        subprocess.run(
            ["/usr/bin/xattr", "-d", attribute, collector], check=True, timeout=5
        )
        # Even a separately recomputed pin cannot authorize a changed
        # schema, layout, source, build graph or executable identity.
        for key, value in (
            ("authorization", True),
            ("editor_commit", "a" * 40),
            ("foreground_graph_sha256", "1" * 64),
            ("extra", []),
        ):
            doc = json.loads(original)
            doc[key] = value
            raw = C["encode"](doc)
            record.write_bytes(raw)
            denied(STAGE["sha"](raw))
        doc = json.loads(original)
        host = "task196-replacement-session"
        doc["artifacts"][host]["executable_cdhash"] = "0" * 40
        raw = C["encode"](doc)
        record.write_bytes(raw)
        denied(STAGE["sha"](raw))
        record.write_bytes(original)
        for leaf in FILES.values():
            item, moved = copy / leaf, parent / "moved"
            item.rename(moved)
            denied()
            item.symlink_to(moved)
            denied()
            item.unlink()
            item.hardlink_to(moved)
            denied()
            item.unlink()
            moved.rename(item)
            item.chmod(0o777)
            denied()
            item.chmod(0o755)
        first, second = copy / FILES[host], copy / FILES["task192-replacement-host"]
        first.rename(moved)
        second.rename(first)
        moved.rename(second)
        denied()
        second.rename(moved)
        first.rename(second)
        moved.rename(first)
        saved = first.read_bytes()
        first.write_bytes(saved[:-1])
        denied()
        first.write_bytes(saved)
        if check(copy, expected) != pins or check(source, expected) != pins:
            raise AssertionError("restored copy or original differs")
    print(f"PASS {refused} rejected changes and both clean checks")


if __name__ == "__main__":
    if len(sys.argv) == 4 and sys.argv[1] == "--with-candidate":
        exercise(*sys.argv[2:])
    else:
        unittest.main()
