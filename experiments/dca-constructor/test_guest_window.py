"""Synthetic Task-010 guest and firewall receipts. No launch or system inspection."""

import contextlib
from datetime import datetime, timedelta
import io
import json
import os
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import audit_guest_run as audit
from test_guest_run import EXAMPLE_PINS, RUN, STAMP, records, with_cleanup


def selected(before, after):
    with_cleanup(before, after)
    for entry in before, after:
        entry.update(windows_build=26300, netfx_release=534296)


def example(case, extra=0):
    # Shift the end of the run and the final host events together. No sleeps.
    def at(seconds):
        start = datetime.fromisoformat(STAMP.format(0))
        return (start + timedelta(seconds=seconds)).strftime("%Y-%m-%dT%H:%M:%S.0000000Z")

    def change(before, after):
        selected(before, after)
        after.update(started_utc=at(45 + extra), finished_utc=at(46 + extra))

    def adjust(data):
        lines = data["original"].splitlines(keepends=True)
        for i, line in enumerate(lines):
            time, content = line.split(b" ", 1)
            second = int(time[17:19])
            shifted = 10 + (second - 10) // 5 if extra < 0 else second + (extra if i else 0)
            lines[i] = at(shifted).encode() + b" " + content
        return data | {"original": b"".join(lines)}

    captures = records(case, change=change, edit=adjust)
    network = dict(
        count=1, status="Disconnected", media="Disconnected", index=12, operational="Down"
    )
    profiles = ["Domain", "Private", "Public"]
    directions = ["Inbound", "Outbound"]
    prefix = "DcaObservation-" + RUN
    exit_code, seconds, option = (
        (0, 660, "--ui-state-edit 600")
        if case == "edit"
        else (2, 45, "--runtime-dependency-negative cvnext")
    )
    selection = dict(
        utc=STAMP.format(0),
        network=network,
        binding="CONSOLE_DEV_NONADMIN",
        build="81fdd4da412eacfccf5d773d88a5381d88be6dba",
        collector="5eb216ce9043fe27d89e70258ede76403236269b",
        report="18D7A53DDD3CFD5C6C84795EAD9151839A2D5D16D8E246505EE2D39AAC168643",
        reference="ACB27092FF23DEAED14A7D8FB2C2328EA0C410008F9F77C1F6C69A8172543CFD",
        observer="bd80ca46a83ffd211ac3554c079a3d0d7e21ae0c3a0c10a9d86f77bd87692ff3",
        helper="5633ef4da78a7f7a0951e6575d92d36e3757c836d13656a4e28ec7172fef2f33",
        session=2,
        bus="DENIED",
        hardware="NOT_RUN",
    )
    control = {
        "selection": selection,
        "active": dict(
            utc=STAMP.format(4),
            network=network,
            directions=directions,
            rules=prefix,
            state="Enforced",
            profiles=profiles,
        ),
        "process": dict(
            started=STAMP.format(8),
            finished=at(44 + extra),
            seconds=seconds,
            option=option,
            pid=42,
            exit=exit_code,
            stdout=len(captures["launcher"]),
            stderr=0,
            link_checks=max(1, 30 + extra),
        ),
        "end": dict(utc=at(48 + extra), network=network, process_exit=exit_code, enforced=True),
        "status": dict(
            utc=at(52 + extra),
            worker_s=52.001 + extra,
            result="COLLECTED_REQUIRES_OFFLINE_AUDIT",
            failure="",
            line=0,
            quiet=True,
            helper_started=True,
            confirmed_restored=True,
            error_signal=False,
            child=exit_code,
        ),
    }
    events = [
        (
            1,
            "BASELINE",
            dict(
                network=network,
                profiles=profiles,
                log=r"%systemroot%\system32\LogFiles\Firewall\pfirewall.log",
                allowed=False,
                blocked=False,
                max_kb=4096,
                rules=0,
                historical_task=0,
                task_count=174,
                worker=41,
                session=2,
                window_seconds=900,
            ),
        ),
        (
            3,
            "ENFORCED",
            dict(
                network=network,
                rules=[prefix + "-" + d for d in directions],
                direction=directions,
                profile="Any",
                action="Block",
                enforcement="Enforced",
                addresses="Any",
                ports="Any",
                interfaces="Any",
                protocol="Any",
                program="Any",
                service="Any",
                allowed_log=True,
                blocked_log=True,
                expiry="2026-01-02T13:29:01.0000000Z",
            ),
        ),
        *((t, "MONITOR", network) for t in range(31, 49 + extra, 30)),
        (49 + extra, "WORKER_FINISH", dict(complete=True, exited=False)),
        (50 + extra, "END_ENFORCED", network),
        (
            51 + extra,
            "CLEANUP",
            dict(
                worker_exited=False,
                worker_finished=True,
                processes_quiet=True,
                restored_in_window=True,
                failure=False,
                rule_count=2,
                profiles_touched=3,
            ),
        ),
    ]

    def encode(row):
        return (json.dumps(dict(row, case=case, run=RUN)) + "\n").encode()

    return (
        captures
        | {k: encode(v) for k, v in control.items()}
        | {
            "stderr": b"",
            "events": b"".join(
                encode(dict(event=name, utc=at(t), ms=(t - 1) * 1000, detail=detail))
                for t, name, detail in events
            ),
        }
    )


def mutate(data, key, path, value):
    # Change a single field in an independent serialized copy.
    decoded = [json.loads(line) for line in data[key].splitlines()]
    at = decoded if key == "events" else decoded[0]
    for component in path[:-1]:
        at = at[component]
    if path[-1] not in at:
        raise AssertionError(path)
    at[path[-1]] = value
    return data | {key: b"".join((json.dumps(row) + "\n").encode() for row in decoded)}


class GuestWindowTests(unittest.TestCase):
    def setUp(self):
        pins = audit.digest(("\n".join(EXAMPLE_PINS) + "\n").encode())
        replacement = mock.patch.object(audit, "WINDOWS_26300_PINS", pins)
        replacement.start()
        self.addCleanup(replacement.stop)

    def test_both_profiles_keep_local_and_external_observations_separate(self):
        for case in ("edit", "cvnext"):
            data = example(case)
            result = audit.compare(data, RUN, case, window=True)
            self.assertEqual(result["guest_controls"], "LOCAL_RECORDS_ONLY")
            self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
            self.assertEqual(result["traffic_observation"], "NOT_ESTABLISHED")
            self.assertFalse(result["runtime_authorized"])
            self.assertEqual(
                result["receipt_sha256"], {k: audit.digest(v) for k, v in data.items()}
            )
            legacy = audit.compare(data, RUN, case)
            self.assertNotIn("guest_controls", legacy)
            self.assertEqual(set(legacy["receipt_sha256"]), set(audit.FILES))

    def test_fresh_negative_helper_requires_its_exact_run_and_case(self):
        retry_helper = "1dbf06be6655e0c833a79a93a944426748cd0853ad7aced83fb3ffcf39f1e7f5"
        denial = example("cvnext")
        retry = mutate(denial, "selection", ["helper"], retry_helper)
        with self.assertRaises(audit.Invalid):
            audit.compare(retry, RUN, "cvnext", window=True)
        with mock.patch.object(audit, "CVNEXT_RETRY_RUN_SHA256", audit.digest(RUN.encode())):
            result = audit.compare(retry, RUN, "cvnext", window=True)
            self.assertFalse(result["runtime_authorized"])
            self.assertEqual(result["guest_controls"], "LOCAL_RECORDS_ONLY")
            alternate = mutate(retry, "selection", ["helper"], "3" * 64)
            for bad in (denial, alternate):
                with self.assertRaises(audit.Invalid):
                    audit.compare(bad, RUN, "cvnext", window=True)
            ui = example("edit")
            for bad in (ui, mutate(ui, "selection", ["helper"], retry_helper)):
                with self.assertRaises(audit.Invalid):
                    audit.compare(bad, RUN, "edit", window=True)
            with self.assertRaisesRegex(audit.Invalid, "negative_window"):
                audit.compare(retry | {"wfp": b"{}"}, RUN, "cvnext", window=True, wfp=True)
        audit.compare(denial, RUN, "cvnext", window=True)

    def test_admission_draft_pins_are_exact(self):
        self.assertEqual(
            audit.CVNEXT_ADMISSION_RUN_SHA256,
            "e12fc759591b6b83da738657afe4af4c5162d4f06c4d9d3596cd59939ea3be29",
        )
        self.assertEqual(
            audit.CVNEXT_ADMISSION_HELPER,
            "17e22a62c229b0a3cfccea7e710d7e694777d7f8f883fbaa2cf5c3c882f32efb",
        )

    def test_three_helpers_are_exclusive_and_unknown_selector_keeps_original(self):
        helpers = (
            "5633ef4da78a7f7a0951e6575d92d36e3757c836d13656a4e28ec7172fef2f33",
            "1dbf06be6655e0c833a79a93a944426748cd0853ad7aced83fb3ffcf39f1e7f5",
            "17e22a62c229b0a3cfccea7e710d7e694777d7f8f883fbaa2cf5c3c882f32efb",
            "3" * 64,
        )
        supplied = audit.digest(RUN.encode("ascii"))
        # These digests represent independent caller selections, not guest claims.
        selectors = (("1" * 64, "2" * 64), (supplied, "2" * 64), ("1" * 64, supplied))
        for profile, (retry, admission) in enumerate(selectors):
            with (
                mock.patch.object(audit, "CVNEXT_RETRY_RUN_SHA256", retry),
                mock.patch.object(audit, "CVNEXT_ADMISSION_RUN_SHA256", admission),
            ):
                for case in ("cvnext", "edit"):
                    original = example(case)
                    for candidate, helper in enumerate(helpers):
                        data = mutate(original, "selection", ["helper"], helper)
                        with self.subTest(profile=profile, case=case, helper=candidate):
                            # The third run is closed. Its window must reject this
                            # predicted sequence even with the matching helper.
                            if profile == 2 and case == "cvnext":
                                with self.assertRaisesRegex(
                                    audit.Invalid, "observed_conversion_receipts"
                                ):
                                    audit.compare(data, RUN, case, window=True)
                            elif candidate == profile and (profile == 0 or case == "cvnext"):
                                result = audit.compare(data, RUN, case, window=True)
                                self.assertEqual(result["guest_controls"], "LOCAL_RECORDS_ONLY")
                                self.assertEqual(result["external_isolation"], "NOT_ESTABLISHED")
                                self.assertEqual(result["traffic_observation"], "NOT_ESTABLISHED")
                                self.assertFalse(result["runtime_authorized"])
                            else:
                                with self.assertRaises(audit.Invalid):
                                    audit.compare(data, RUN, case, window=True)
                            # Four-file mode retains its separate, limited contract.
                            legacy = audit.compare(data, RUN, case)
                            self.assertNotIn("guest_controls", legacy)
                            self.assertEqual(set(legacy["receipt_sha256"]), set(audit.FILES))
                            self.assertFalse(legacy["runtime_authorized"])
                            if profile:
                                with self.assertRaisesRegex(audit.Invalid, "negative_window"):
                                    audit.compare(
                                        data | {"wfp": b"{}"}, RUN, case, window=True, wfp=True
                                    )
                denial = mutate(example("cvnext"), "selection", ["helper"], helpers[profile])
                for key, field, value in (
                    ("status", "confirmed_restored", False),
                    ("status", "quiet", False),
                    ("process", "exit", 0),
                    ("end", "enforced", False),
                    ("selection", "run", "a" * 32),
                ):
                    with (
                        self.subTest(profile=profile, field=field),
                        self.assertRaises(audit.Invalid),
                    ):
                        audit.compare(
                            mutate(denial, key, [field], value), RUN, "cvnext", window=True
                        )

    def test_no_implicit_fallback_or_partial_receipts(self):
        data = example("edit")
        for key in data:
            with self.subTest(missing=key), self.assertRaises(audit.Invalid):
                audit.compare({k: v for k, v in data.items() if k != key}, RUN, "edit", window=True)
        events = data["events"].splitlines(keepends=True)
        for altered in [
            events[1:],
            events[:-1],
            events + events[-1:],
            events[:2] + events[3:],
            events[:3] + events[2:],
            events[:2] + events[1:],
            events[:2] + events[3:4] + events[2:3] + events[4:],
            [b"\n", *events],
            [events[0] * 5000],
            [data["events"].rstrip()],
        ]:
            with self.assertRaises(audit.Invalid):
                audit.compare(data | {"events": b"".join(altered)}, RUN, "edit", window=True)

    def test_short_denial_and_full_ui_interval(self):
        for case, extra, samples in [("cvnext", -24, 0), ("edit", 570, 20)]:
            data = example(case, extra)
            self.assertEqual(data["events"].count(b'"MONITOR"'), samples)
            audit.compare(data, RUN, case, window=True)
        rows = data["events"].splitlines(keepends=True)
        with self.assertRaises(audit.Invalid):
            audit.compare(
                data | {"events": b"".join(rows[:10] + rows[11:])}, RUN, case, window=True
            )

    def test_mixed_runs_network_and_cleanup_fail_closed(self):
        data = example("cvnext")
        for key, path, replacement in [
            ("selection", ["helper"], "e" * 64),
            ("selection", ["session"], True),
            ("selection", ["network", "count"], True),
            ("selection", ["binding"], "RDP"),
            ("active", ["rules"], "DcaObservation-" + "0" * 32),
            ("active", ["utc"], STAMP.format(7)),
            ("active", ["state"], "Inactive"),
            ("process", ["pid"], 41),
            ("process", ["pid"], 43),
            ("process", ["option"], "--ui-state-edit 600"),
            ("process", ["exit"], 0),
            ("process", ["stdout"], 0),
            ("process", ["link_checks"], 0),
            ("process", ["link_checks"], 50),
            ("process", ["started"], STAMP.format(11)),
            ("process", ["finished"], STAMP.format(46)),
            ("end", ["run"], "1" * 32),
            ("end", ["enforced"], 1),
            ("end", ["utc"], STAMP.format(45)),
            ("status", ["child"], 0),
            ("status", ["confirmed_restored"], 1),
            ("status", ["quiet"], False),
            ("status", ["worker_s"], 930.0),
            ("status", ["worker_s"], 1.5),
            ("status", ["failure"], "CONTROLLER_FAILURE"),
            ("events", [0, "detail", "historical_task"], 1),
            ("events", [0, "detail", "session"], 4),
            ("events", [1, "detail", "rules"], ["Inbound", "Outbound"]),
            ("events", [1, "detail", "ports"], "80"),
            ("events", [1, "detail", "expiry"], STAMP.format(51)),
            ("events", [1, "detail", "blocked_log"], False),
            ("events", [1, "detail", "allowed_log"], 1),
            ("events", [1, "case"], "edit"),
            ("events", [2, "detail", "operational"], "Up"),
            ("events", [2, "detail", "index"], 13),
            ("events", [2, "ms"], 2999),
            ("events", [2, "run"], "a" * 32),
            ("events", [2, "utc"], STAMP.format(2)),
            ("events", [3, "detail", "exited"], True),
            ("events", [4, "detail", "media"], "Connected"),
            ("events", [5, "ms"], 900000),
            ("events", [5, "detail", "failure"], True),
            ("events", [5, "detail", "restored_in_window"], False),
            ("events", [5, "detail", "profiles_touched"], 2),
        ]:
            with self.subTest(file=key, path=path), self.assertRaises(audit.Invalid):
                audit.compare(mutate(data, key, path, replacement), RUN, "cvnext", window=True)

    def test_corrupt_inputs_and_raw_log_substitution(self):
        data = example("edit")
        for key, value in [
            (
                "events",
                data["events"].replace(b'"complete": true', b'"complete": false, "complete": true'),
            ),
            ("selection", data["selection"] + b"{}"),
            ("status", data["status"].replace(b"52.001", b"NaN")),
            ("status", data["status"].replace(b"52.001", b"5e10000000")),
            ("status", data["status"].replace(b'"line": 0', b'"line": 0.0')),
            ("stderr", b"\n"),
            ("launcher", data["launcher"] + b"extra"),
            ("original", data["original"][:-1]),
        ]:
            with self.subTest(file=key), self.assertRaises(audit.Invalid):
                audit.compare(data | {key: value}, RUN, "edit", window=True)

    def test_opt_in_cli_requires_all_files_including_empty_stderr(self):
        data = example("edit")

        def invoke(code):
            output, errors = io.StringIO(), io.StringIO()
            with (
                mock.patch("sys.argv", ["audit", "edit", RUN, "--window"]),
                contextlib.redirect_stdout(output),
                contextlib.redirect_stderr(errors),
            ):
                self.assertEqual(audit.main(), code)
            if code:
                self.assertEqual(errors.getvalue(), "guest_audit.inconclusive\n")
                self.assertEqual(output.getvalue(), "")
            else:
                self.assertEqual(
                    json.loads(output.getvalue())["guest_controls"], "LOCAL_RECORDS_ONLY"
                )

        with tempfile.TemporaryDirectory() as directory:
            previous = Path.cwd()
            try:
                os.chdir(directory)
                for key, (file, _) in (audit.FILES | audit.WINDOW_FILES).items():
                    Path(file).write_bytes(data[key])
                invoke(0)
                stderr = Path("launcher.stderr")
                stderr.unlink()
                invoke(2)
                stderr.symlink_to("selection.json")
                invoke(2)
                stderr.unlink()
                stderr.touch()
                Path("events.jsonl").write_bytes(b"x" * 80000)
                invoke(2)
            finally:
                os.chdir(previous)
