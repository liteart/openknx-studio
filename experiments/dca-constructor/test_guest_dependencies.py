"""Supplemental, test-only retained product dependency records; no launch authority."""

import os
from pathlib import Path
import stat
import unittest
from unittest import mock

import audit_guest_run as audit
from test_guest_run import EXAMPLE_PINS, fixture

PRODUCER_REVISION = "81fdd4da412eacfccf5d773d88a5381d88be6dba"
HISTORICAL_SHA256 = "a00adec2a5036acc45e682b3845ab493ce23ecccbe49eefced484fe6406bb24a"
# Public constants in OriginalProductImportProbe.cs at PRODUCER_REVISION.
# Indexes retain the producer's dependency order; CryptoXml (7) has no retained load.
DEPENDENCIES = (
    (
        "DotNetZip, Version=1.17.0.0, Culture=neutral, PublicKeyToken=6583c7c814667745",
        "b0f7707b0b0d83ea11d9b683f00a3e05ecd1836e5463408b937e1d87e5ecdf60",
    ),
    (
        "System.Text.Encoding.CodePages, Version=9.0.0.0, Culture=neutral, PublicKeyToken=b03f5f7f11d50a3a",
        "a01c215594d3a98d11bc4a776d4767536e004aac1f2c3d16e943b12d19540680",
    ),
    (
        "Knx.Ets.OnlineCatalog.Download, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159",
        "55f6675ca3c441da326bcfa0c5c47907dc94f81bb0583fe323e294f366abcdc1",
    ),
    (
        "Knx.Ets.Xml.ObjectModel, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159",
        "db6f21679d046eaef4909121a553af52fa377fa582552faca6ec0fed5f7f51e1",
    ),
    (
        "Knx.Ets.CvNext, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159",
        "8714bd0ce0bb698c2e99de9b6b78b70b05a2ee8affdbad0f5ae01c8a4f8fac3f",
    ),
    (
        "Knx.Ets.InformationExtract, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159",
        "2b182e9de42899fe4e749e461d4e77d76522d71fdec0a7a7bdb95e1824706c00",
    ),
    (
        "Knx.Ets.XmlSigning, Version=6.4.8718.0, Culture=neutral, PublicKeyToken=61439873ec5e1159",
        "2a9e240f12635f43b57030152a9ea143a9fc5fe2b70dd2e4c528708d972eb350",
    ),
    (
        "System.Security.Cryptography.Xml, Version=9.0.0.0, Culture=neutral, PublicKeyToken=cc7b13ffcd2ddd51",
        "86499f4fe918cb3b20757b44115b6d5545dec4162a01f5acadb3aa9daebd04c1",
    ),
    (
        "Microsoft.Extensions.Logging.Abstractions, Version=9.0.0.0, Culture=neutral, PublicKeyToken=adb9793829ddae60",
        "c071f7bb1dac06185232727d8b43412537d856a7ee23b8d128f45d5774b70270",
    ),
)


def expected_records():
    """Construct bodies from public producer formats and this one retained profile."""

    def loaded(index):
        identity, pin = DEPENDENCIES[index]
        return (
            f"PRODUCT_IMPORT_DEPENDENCY_AUDIT allowed=True identity={identity} held-pin={pin} "
            "detection=after-load prevention=NOT_ESTABLISHED"
        )

    converter, converter_pin = DEPENDENCIES[4]
    logging, logging_pin = DEPENDENCIES[8]
    legacy = logging.replace("Version=9.0.0.0", "Version=2.1.1.0")
    return [
        *(loaded(i) for i in (2, 0, 1, 4)),
        f"PRODUCT_IMPORT_DEPENDENCY_RESOLVED identity={converter} held-pin={converter_pin} "
        "purpose=ORIGINAL_LOCAL_SCHEMA_VERSION_CONVERTER",
        loaded(3),
        loaded(5),
        f"PRODUCT_IMPORT_BINDING_ALIAS requested={legacy} clr-post-policy={legacy} "
        f"source-policy-target={logging} requester=NULL_UNKNOWN "
        "policy-source=ORIGINAL_ETS6C_AND_ETS6N_CONFIG "
        "strategy=EXACT_PRODUCT_ASSEMBLYRESOLVE_ALIAS",
        loaded(8),
        f"PRODUCT_IMPORT_LOGGING_ALIAS_RETURN identity={logging} held-pin={logging_pin}",
        loaded(6),
        "SDK_UI_ASSEMBLY_SUMMARY phase=PROCESS_FINAL checked-load-events=59 "
        "compacted-healthy-nondynamic-logs=42 admission-checks=UNCHANGED "
        "dynamic-and-rejected=FULL_LOGS dedicated-provenance=UNCHANGED prevention=NOT_ESTABLISHED",
    ]


def check_dependencies(data):
    """Check retained claims, not loaded bytes, execution provenance or clean-machine status."""
    audit.require(type(data) is bytes, "dependency_input")
    audit.check_host(data, "edit", expected_pins=audit.WINDOWS_26300_PINS)
    body = [value for _, value in audit.events(data)]
    prefixes = (
        "PRODUCT_IMPORT_DEPENDENCY_",
        "PRODUCT_IMPORT_BINDING_ALIAS",
        "PRODUCT_IMPORT_LOGGING_ALIAS_RETURN",
        "SDK_UI_ASSEMBLY_SUMMARY",
    )
    retained = [line for line in body if line.startswith(prefixes)]
    audit.require(retained == expected_records(), "dependency_records")
    first = body.index(retained[0])
    last_load = body.index(retained[-2])
    ui = next(i for i, line in enumerate(body) if line.startswith("DCA_UI_BEGIN "))
    result = next(i for i, line in enumerate(body) if line.startswith("PROJECT_RESULT "))
    audit.require(first < last_load < ui < body.index(retained[-1]) < result, "dependency_order")
    return {
        "assessment": "RETAINED_PRODUCT_DEPENDENCY_RECORDS_ONLY",
        "original_sha256": audit.digest(data),
        "producer_revision": PRODUCER_REVISION,
        "product_load_records": 8,
        "compacted_load_records": 42,
        "source_authentication": "NOT_ESTABLISHED",
        "clean_machine": "NOT_ESTABLISHED",
        "service_access": "NOT_ESTABLISHED",
        "load_prevention": "NOT_ESTABLISHED",
        "runtime_authorized": False,
    }


def synthetic():
    body = [value for _, value in audit.events(fixture("edit")[0].encode())]
    body = [line for line in body if not line.startswith("PRODUCT_IMPORT_DEPENDENCY_")]
    records = expected_records()
    ui = next(i for i, line in enumerate(body) if line.startswith("DCA_UI_BEGIN "))
    body[ui:ui] = records[:-1]
    result = next(i for i, line in enumerate(body) if line.startswith("PROJECT_RESULT "))
    body.insert(result, records[-1])
    # Intentionally synthetic timestamps, unrelated to the retained private window.
    return encode(body)


def encode(body):
    return "".join("2026-01-02T13:14:10.0000000Z " + line + "\n" for line in body).encode()


class DependencyRecordTests(unittest.TestCase):
    def setUp(self):
        pins = audit.digest(("\n".join(EXAMPLE_PINS) + "\n").encode())
        replacement = mock.patch.object(audit, "WINDOWS_26300_PINS", pins)
        replacement.start()
        self.addCleanup(replacement.stop)

    def test_supplement_never_establishes_authority_or_omitted_loads(self):
        result = check_dependencies(synthetic())
        self.assertEqual(result["assessment"], "RETAINED_PRODUCT_DEPENDENCY_RECORDS_ONLY")
        self.assertEqual(result["product_load_records"], 8)
        self.assertEqual(result["compacted_load_records"], 42)
        self.assertFalse(result["runtime_authorized"])
        for field in (
            "source_authentication",
            "clean_machine",
            "service_access",
            "load_prevention",
        ):
            self.assertEqual(result[field], "NOT_ESTABLISHED")

    def test_changed_non_converter_hash_is_a_supplemental_regression(self):
        changed = synthetic().replace(DEPENDENCIES[0][1].encode(), b"0" * 64)
        with self.assertRaises(audit.Invalid):
            check_dependencies(changed)

    def test_each_identity_and_held_hash_rejects_changes_and_cross_swaps(self):
        for index in (0, 1, 2, 3, 4, 5, 6, 8):
            identity, pin = DEPENDENCIES[index]
            other_identity, other_pin = DEPENDENCIES[(index + 1) % len(DEPENDENCIES)]
            for old, new in (
                (identity, identity.replace("Version=", "Version=0")),
                (identity, other_identity),
                (pin, "0" * 64),
                (pin, other_pin),
            ):
                with self.subTest(index=index, replacement=new), self.assertRaises(audit.Invalid):
                    check_dependencies(synthetic().replace(old.encode(), new.encode()))

    def test_each_retained_record_is_required_once_and_in_order(self):
        body = [value for _, value in audit.events(synthetic())]
        for record in expected_records():
            index = body.index(record)
            for changed in (
                body[:index] + body[index + 1 :],
                body[:index] + [record] + body[index:],
            ):
                with (
                    self.subTest(marker=record.partition(" ")[0]),
                    self.assertRaises(audit.Invalid),
                ):
                    check_dependencies(encode(changed))
        left, right = body.index(expected_records()[0]), body.index(expected_records()[1])
        body[left], body[right] = body[right], body[left]
        with self.assertRaises(audit.Invalid):
            check_dependencies(encode(body))

    def test_forbidden_origin_claims_alias_changes_and_contradictions(self):
        for old, new in (
            ("allowed=True", "allowed=False"),
            ("allowed=True", "allowed=True gac=True"),
            ("allowed=True", "allowed=True reflection-only=True"),
            ("allowed=True", "allowed=True origin=GAC"),
            ("requester=NULL_UNKNOWN", "requester=FOREIGN_ASSEMBLY"),
            ("requester=NULL_UNKNOWN", "requester=PINNED_FLUENTRESULTS"),
            ("Version=2.1.1.0", "Version=2.1.2.0"),
            ("prevention=NOT_ESTABLISHED", "prevention=ESTABLISHED"),
            ("compacted-healthy-nondynamic-logs=42", "compacted-healthy-nondynamic-logs=0"),
            ("checked-load-events=59", "checked-load-events=96"),
            ("PRODUCT_IMPORT_DEPENDENCY_AUDIT", "PRODUCT_IMPORT_DEPENDENCY_UNKNOWN"),
        ):
            with self.subTest(replacement=new), self.assertRaises(audit.Invalid):
                check_dependencies(synthetic().replace(old.encode(), new.encode()))

    def test_independent_input_pins_and_bounded_parser_are_required(self):
        original = synthetic()
        for changed in (
            original.replace(b"fixture0.dll", b"different.dll"),
            original + b"x" * 65536,
            original[:-1],
            original.replace(b"allowed=True", b"allowed=Tr\x00ue"),
            original.replace(b"2026-01-02T13:14:10", b"invalid-timestamp"),
            "not bytes",
        ):
            with self.subTest(kind=type(changed).__name__), self.assertRaises(audit.Invalid):
                check_dependencies(changed)


@unittest.skipUnless(os.environ.get("TASK010_DEPENDENCY_LOG"), "approved historical file absent")
class HistoricalDependencyTests(unittest.TestCase):
    def test_exact_approved_original_log(self):
        path = Path(os.environ["TASK010_DEPENDENCY_LOG"])
        self.assertTrue(path.is_absolute())
        with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as source:
            before = os.fstat(source.fileno())
            self.assertTrue(stat.S_ISREG(before.st_mode) and before.st_nlink == 1)
            self.assertTrue(0 < before.st_size <= 65536)
            data = source.read(65537)
            after = os.fstat(source.fileno())
            for field in (
                "st_dev",
                "st_ino",
                "st_mode",
                "st_nlink",
                "st_size",
                "st_mtime_ns",
                "st_ctime_ns",
            ):
                self.assertEqual(getattr(before, field), getattr(after, field))
        self.assertEqual(audit.digest(data), HISTORICAL_SHA256)
        result = check_dependencies(data)
        self.assertEqual(result["original_sha256"], HISTORICAL_SHA256)
        self.assertFalse(result["runtime_authorized"])


if __name__ == "__main__":
    unittest.main()
