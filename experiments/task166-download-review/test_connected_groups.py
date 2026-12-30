# SPDX-License-Identifier: Apache-2.0
"""Check test inventory and serial grouping without running Cargo or peers."""
import contextlib
import io
import subprocess
from types import SimpleNamespace
import unittest
from unittest import mock

import verify_connected as connected

ROOT = "root_passkey::tests::"
FILTERS = (ROOT, "assertion_store::tests::")
NAMES = (
    ROOT + "connected_peer_runs_only_on_loopback",
    ROOT + "device_dispatch_host_releases_only_a_complete_closed_journal_digest",
    ROOT + "device_before_matches_pinned_proposal_without_challenge_and_retains_lock",
    ROOT + "journal_transfer_http_expiry_never_submits_records_approval_or_requests_input",
    ROOT + "successor_carries_public_credential_and_holds_lock_until_journal_drop",
    "assertion_store::tests::creates_one_record",
)


def inventory(names=NAMES, *, summary=True):
    lines = [name + ": test" for name in names]
    if summary:
        lines.extend(("", f"{len(names)} tests, 0 benchmarks"))
    return "\n".join(lines) + "\n"


class ConnectedGroupsTests(unittest.TestCase):
    def test_exact_partition_preserves_broad_remaining_coverage(self):
        extra = (
            ROOT + "device_review_checks_expiry",
            ROOT + "device_purpose_is_bound",
            ROOT + "selected_page_submits_its_own_assertion_once",
            ROOT + "new_unknown_case_is_still_admitted",
            "assertion_store::tests::future_case",
        )
        names = (*NAMES, *extra)
        groups = connected.full_test_groups(inventory(reversed(names), summary=False), FILTERS)
        self.assertEqual(tuple(label for label, _ in groups), (
            "connected-peer", "device-dispatch", "device-review", "journal-transfer",
            "remaining-root", "remaining-library"))
        flattened = [name for _, members in groups for name in members]
        self.assertCountEqual(flattened, names)
        self.assertEqual(len(flattened), len(set(flattened)))
        self.assertIn(extra[3], dict(groups)["remaining-root"])
        self.assertIn(extra[4], dict(groups)["remaining-library"])
        self.assertEqual(len(dict(groups)["device-review"]), 4)

    def test_inventory_accepts_terse_list_with_or_without_summary(self):
        self.assertEqual(connected.full_test_groups(inventory(), FILTERS),
                         connected.full_test_groups(inventory(summary=False), FILTERS))

    def test_inventory_rejects_malformed_repeated_or_missing_tests(self):
        valid = inventory()
        for invalid in (
            "", b"not text", "x" * 262145,
            inventory((*NAMES, NAMES[0])),
            inventory(NAMES[:-1]),  # A required group disappeared.
            valid.replace("6 tests", "7 tests"),
            valid.replace("0 benchmarks", "1 benchmark"),
            valid + "6 tests, 0 benchmarks\n",
            valid + NAMES[0] + ": test\n",
            valid.replace(": test", ": benchmark", 1),
            valid.replace(NAMES[0], "outside::tests::unexpected"),
            valid.replace(NAMES[0], ROOT + "bad-name"),
            valid.replace(NAMES[0], ROOT + "x" * 257),
            valid.replace(NAMES[0], ROOT + "non_ascii_ä"),
            valid + "unexpected output\n",
        ):
            with self.subTest(invalid=repr(invalid)[:100]), self.assertRaises(ValueError):
                connected.full_test_groups(invalid, FILTERS)

    def test_runner_lists_once_then_executes_each_exact_serial_group(self):
        cargo = mock.Mock(return_value=SimpleNamespace(stdout=inventory()))
        with contextlib.redirect_stdout(io.StringIO()) as output:
            connected.run_full_test_groups(cargo, FILTERS)
        self.assertEqual(cargo.call_args_list[0], mock.call(
            "test", "--locked", "--offline", "--lib", "--", "--list", "--format=terse",
            *FILTERS, capture=True))
        calls = cargo.call_args_list[1:]
        self.assertEqual(len(calls), 6)
        self.assertEqual([call.args[-1] for call in calls], list(NAMES))
        for call in calls:
            self.assertEqual(call.args[:-1], (
                "test", "--locked", "--offline", "--lib", "--", "--show-output",
                "--test-threads=1", "--exact"))
            self.assertFalse(call.kwargs)
        self.assertIn("CONNECTED_GROUPS tests=6 groups=6", output.getvalue())

    def test_runner_refuses_inventory_before_executing_any_group(self):
        cargo = mock.Mock(return_value=SimpleNamespace(stdout="unexpected"))
        with self.assertRaises(ValueError):
            connected.run_full_test_groups(cargo, FILTERS)
        self.assertEqual(cargo.call_count, 1)

    def test_runner_propagates_listing_and_group_failures_without_continuing(self):
        for failure_at in (0, 2):
            for failure in (subprocess.CalledProcessError(101, ["cargo"]),
                            subprocess.TimeoutExpired(["cargo"], 360)):
                cargo = mock.Mock(side_effect=[SimpleNamespace(stdout=inventory())] * failure_at
                                 + [failure])
                with (self.subTest(failure_at=failure_at, failure=type(failure).__name__),
                      contextlib.redirect_stdout(io.StringIO()), self.assertRaises(type(failure))):
                    connected.run_full_test_groups(cargo, FILTERS)
                self.assertEqual(cargo.call_count, failure_at + 1)


if __name__ == "__main__":
    unittest.main()
