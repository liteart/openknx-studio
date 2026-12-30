# SPDX-License-Identifier: Apache-2.0
"""Exercise the built observer on synthetic files without starting a peer."""

import copy
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import time


def encode(obj):
    return json.dumps(obj, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def sha(data):
    return hashlib.sha256(data).hexdigest()


def fixture(now):
    # A closed readback with an expired read window and a fresh observer.
    after = dict(
        schema=4,
        gateway="172.31.193.9:3671",
        individual=[1, 1, 1],
        group=[1, 2, 3],
        mask=0x0705,
        serial=[0, 131, 1, 2, 3, 4],
        application=[0, 131, 0, 144, 19],
        secure_required=False,
        writer_retired=True,
        exclusive_commissioning_confirmed=True,
        direct_line_confirmed=True,
        plan_sha256=sha(b"plan"),
        proposal_sha256=sha(b"proposal"),
        download_receipt_sha256=sha(b"journal"),
        before_image_sha256=sha(b"before"),
        expires_at_utc_seconds=now - 30,
    )
    scope = {k: v for k, v in after.items() if k.endswith("_sha256")}
    scope.update(
        schema=4,
        purpose="sectional_after",
        input_sha256=sha(encode(after)),
        expires_at_utc_seconds=after["expires_at_utc_seconds"],
        writer_image_sha256=sha(b"matched image"),
        writer_kind="device_writer_terminal.v1",
        assertion_sha256=sha(b"assertion reference"),
        locked_before_ns=12_533_000_000,
        dispatch_reserve_seconds=96,
    )
    intent = dict(event="intent", scope=scope, started_utc_seconds=now - 230)
    sections = []
    for base, size in [
        (0x4000, 1),
        (0x4003, 2),
        (0x4201, 3),
        (0x4400, 364),
        (0x456C, 498),
    ]:
        for offset in range(0, size, 96):
            n = min(96, size - offset)
            sections.append(
                dict(
                    base=base + offset,
                    length=n,
                    actual_length=n,
                    device_close=True,
                    gateway_close=True,
                    error=None,
                )
            )
    terminal = dict(
        event="terminal",
        scope=copy.deepcopy(scope),
        outcome="matching_after",
        finished_utc_seconds=now - 210,
        stable_inputs=True,
        cancelled=False,
        within_deadline=True,
        verified_match=True,
        physical_success=False,
        download_verified=False,
        observed_image_sha256=scope["writer_image_sha256"],
        planned_image_sha256=scope["writer_image_sha256"],
        plan_sha256=after["plan_sha256"],
        sections=sections,
    )
    proposal = dict(
        schema=1,
        gateway=after["gateway"],
        command_group=after["group"],
        feedback_group=[1, 2, 4],
        command_source=after["individual"],
        feedback_source=[1, 1, 2],
        command_dpt="1.001",
        feedback_dpt="1.001",
        command_secure_required=False,
        feedback_secure_required=False,
        starting_state=False,
        route_sha256=sha(b"independent routing"),
        expires_at_utc_seconds=now + 180,
        window_ms=1000,
    )
    return after, intent, terminal, proposal


def verify(binary, env):
    if not __debug__ or os.geteuid() == 0 or binary.name != "task179-switch-observer":
        raise ValueError("observer test environment")
    now = int(time.time())
    checks = 0

    def trial(label, ok=False, *, selection=None, read=None, result=None, file_case=None):
        nonlocal checks
        after, intent, terminal, proposal = fixture(now)
        proposal.update(selection or {})
        after.update(read or {})
        terminal.update(result or {})
        if file_case == "replaced":
            after["serial"][-1] = 5
        raw = encode(after)
        if file_case == "duplicate":
            raw = b'{"schema":4,' + raw[1:]
        if file_case != "replaced":
            for row in [intent, terminal]:
                row["scope"]["input_sha256"] = sha(raw)
        if file_case == "scope":
            intent["scope"]["plan_sha256"] = sha(b"unrelated")
        if file_case == "closure":
            terminal["sections"][-1]["gateway_close"] = False
        if file_case == "truncated":
            terminal["sections"].pop()
        report = encode(intent) + b"\n" + encode(terminal) + b"\n"
        if file_case == "duplicate_report":
            # Re-pin the malformed line to test the parser independently.
            field = b'"stable_inputs":true'
            if report.count(field) != 1:
                raise AssertionError("fixture shape")
            report = report.replace(field, field + b"," + field)
        if file_case == "oversized":
            report += b" " * 32769
        if file_case == "extra":
            report += b"{}\n"
        if file_case == "torn":
            report = report[:-1]
        proposal["readback_sha256"] = sha(report)
        released = sha(report)
        if file_case == "release":
            released = sha(b"another release")
        if file_case == "candidate":
            proposal["readback_sha256"] = sha(b"another selection")
        data = encode(proposal)
        args = ["--check-observation-link", sha(data), released]
        if file_case == "wrong_selection":
            args[1] = sha(b"other candidate")
        if file_case == "altered":
            # Both scopes still agree but the original release covers different bytes.
            for row in [intent, terminal]:
                row["scope"]["assertion_sha256"] = sha(b"another assertion")
            report = encode(intent) + b"\n" + encode(terminal) + b"\n"
        if file_case == "extra_arg":
            args.append("refuse")
        if file_case == "omitted":
            args.pop()
        if file_case == "reversed":
            args[1:] = args[2], args[1]
        with tempfile.TemporaryDirectory(prefix="switch-link-") as temp:
            folder = Path(temp)
            files = {
                "switch-observation.json": data,
                "switch-readback.json": raw,
                "switch-readback.jsonl": report,
            }
            for name, body in files.items():
                path = folder / name
                with path.open("xb") as stream:
                    os.fchmod(stream.fileno(), 0o600)
                    stream.write(body)
            record = folder / "switch-readback.jsonl"
            if file_case == "permissions":
                record.chmod(0o644)
            if file_case == "hardlink":
                os.link(record, folder / "other")
            if file_case == "symlink":
                record.rename(folder / "other")
                record.symlink_to("other")
            if file_case == "missing":
                record.unlink()

            def state():
                return {
                    f.name: (f.lstat().st_ino, f.lstat().st_mode, f.lstat().st_ctime_ns)
                    for f in folder.iterdir()
                }

            original = state()
            created = folder.stat().st_mtime_ns
            answer = subprocess.run(
                [binary, *args],
                cwd=folder,
                env=env,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                timeout=5,
            )
            if (
                answer.returncode != (0 if ok else 1)
                or state() != original
                or folder.stat().st_mtime_ns != created
            ):
                raise AssertionError(label)
            if ok:
                if answer.stderr or not answer.stdout.startswith(b"switch_observation.linked:"):
                    raise AssertionError(label)
            elif answer.stdout or not answer.stderr.startswith(b"switch_observation.inconclusive:"):
                raise AssertionError(label)
            output = answer.stdout + answer.stderr
            if len(output) > 512 or any(
                value in output for value in (b"172.31.", sha(raw).encode(), sha(report).encode())
            ):
                raise AssertionError(label)
            checks += 1

    trial("complete", True)
    trial("other starting state", True, selection=dict(starting_state=True))
    for field, value in [
        ("command_group", [1, 2, 5]),
        ("command_source", [1, 1, 3]),
        ("gateway", "172.31.193.10:3671"),
        ("expires_at_utc_seconds", now),
    ]:
        trial(field, selection={field: value})
    for field, value in [
        ("writer_retired", False),
        ("schema", 3),
        ("secure_required", True),
    ]:
        trial(field, read={field: value})
    for field, value in [
        ("observed_image_sha256", sha(b"different")),
        ("verified_match", False),
        ("finished_utc_seconds", now + 1),
    ]:
        trial(field, result={field: value})
    for case in (
        "duplicate",
        "duplicate_report",
        "oversized",
        "altered",
        "wrong_selection",
        "replaced",
        "scope",
        "closure",
        "truncated",
        "extra",
        "torn",
        "release",
        "candidate",
        "extra_arg",
        "omitted",
        "reversed",
        "permissions",
        "hardlink",
        "symlink",
        "missing",
    ):
        trial(case, file_case=case)
    print(f"PASS {checks} offline observation link cases with synthetic inputs. No receipt.")
