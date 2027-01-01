# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Offline failure and publication tests for the area-tier refresh tool."""

import copy
import http.client
import json
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import refresh_location_area_tier as refresh


class RefreshTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.root = Path(self.temporary.name)
        self.cache = self.root / "cache"
        self.old = b"last good area tier"
        self.previous = {
            "sha256": refresh.digest(self.old),
            "version": "previous-inputs",
            "inputs": {},
            "input_bytes": {},
            "stats": {
                "towns": 225397,
                "admin1": 3777,
                "countries": 252,
                "bytes": 7776080,
            },
        }
        self.files = {
            refresh.GEO / "area-tier.bin": self.old,
            refresh.GEO / "sources.json": json.dumps(self.previous).encode(),
            refresh.ASSET: f'const DIGEST = "{self.previous["sha256"]}";'.encode(),
            refresh.NOTICES: self.previous["sha256"].encode(),
            refresh.COMPONENT: b'let ver = "previous-inputs".to_string();\n',
        }
        for path, data in self.files.items():
            refresh.atomic_write(self.root / path, data)
        self.inputs = {name: f"download: {name}".encode() for name in refresh.INPUTS}
        self.ne = {
            name: refresh.digest(self.inputs[name]) for name in refresh.NE_DIGESTS
        }
        self.stack = self.enterContext(mock.patch.dict(refresh.NE_DIGESTS, self.ne))
        self.downloader = self.enterContext(
            mock.patch.object(
                refresh,
                "download",
                side_effect=lambda url: self.inputs[url.rsplit("/", 1)[1]],
            )
        )

    def tearDown(self):
        self.temporary.cleanup()

    def assert_untouched(self):
        for path, data in self.files.items():
            self.assertEqual((self.root / path).read_bytes(), data, str(path))

    def run_refresh(self, output, stats=None, apply=True):
        with (
            mock.patch.object(refresh, "validate_geonames"),
            mock.patch.object(
                refresh, "build", return_value=(output, stats or self.previous["stats"])
            ),
        ):
            return refresh.refresh(self.root, self.cache, apply)

    def test_download_failure_retains_every_file(self):
        self.downloader.side_effect = OSError("upstream unavailable")
        result = refresh.refresh(self.root, self.cache, True)
        self.assertEqual(result["status"], "retained")
        self.assertIn("upstream unavailable", result["reason"])
        self.assert_untouched()

    def test_malformed_http_response_retains_every_file(self):
        self.downloader.side_effect = http.client.BadStatusLine("broken HTTP")
        result = refresh.refresh(self.root, self.cache, True)
        self.assertEqual(result["status"], "retained")
        self.assertIn("BadStatusLine", result["reason"])
        self.assert_untouched()

    def test_schema_failure_and_shrunken_output_retain_every_file(self):
        with mock.patch.object(
            refresh, "validate_geonames", side_effect=ValueError("schema")
        ):
            self.assertEqual(
                refresh.refresh(self.root, self.cache, True)["status"], "retained"
            )
        stats = copy.deepcopy(self.previous["stats"])
        stats["towns"] //= 2
        self.assertEqual(self.run_refresh(b"bad output", stats)["status"], "retained")
        self.assert_untouched()

    def test_identical_output_does_not_repin_for_changed_zip_metadata(self):
        result = self.run_refresh(self.old)
        self.assertEqual(result["status"], "unchanged")
        self.assertFalse(result["sources_unchanged"])
        self.assert_untouched()

    def test_shrunken_input_retains_every_file_before_build(self):
        self.previous["input_bytes"] = {"cities500.zip": 100_000}
        self.files[refresh.GEO / "sources.json"] = json.dumps(self.previous).encode()
        (self.root / refresh.GEO / "sources.json").write_bytes(
            self.files[refresh.GEO / "sources.json"]
        )
        with mock.patch.object(refresh, "build") as builder:
            result = refresh.refresh(self.root, self.cache, True)
        self.assertEqual(result["status"], "retained")
        self.assertIn("shrunken input", result["reason"])
        builder.assert_not_called()
        self.assert_untouched()

    def record_review(self):
        self.previous["input_bytes"] = {
            "admin1CodesASCII.txt": 1000,
            "cities500.zip": 1000,
        }
        self.previous["stats"]["admin1"] = 3900
        self.previous["reviewed"] = {
            "input_bytes": {"admin1CodesASCII.txt": 900},
            "stats": {"admin1": 3800},
        }
        path = refresh.GEO / "sources.json"
        self.files[path] = json.dumps(self.previous).encode()
        (self.root / path).write_bytes(self.files[path])
        self.inputs["admin1CodesASCII.txt"] = b"a" * 900
        self.inputs["cities500.zip"] = b"c" * 1000

    def test_reviewed_shrink_refreshes_and_is_not_carried_forward(self):
        self.record_review()
        stats = {**self.previous["stats"], "admin1": 3800}
        result = self.run_refresh(b"new area tier", stats)
        self.assertEqual(result["status"], "refreshed")
        current = json.loads((self.root / refresh.GEO / "sources.json").read_text())
        self.assertNotIn("reviewed", current)
        self.assertEqual(current["stats"]["admin1"], 3800)

    def test_reviewed_shrink_admits_no_further_or_unrelated_loss(self):
        self.record_review()
        reviewed = {**self.previous["stats"], "admin1": 3800}
        good = dict(self.inputs)
        for name, size in (("admin1CodesASCII.txt", 890), ("cities500.zip", 980)):
            with self.subTest(input=name):
                self.inputs[name] = good[name][:size]
                result = self.run_refresh(b"must not publish", reviewed)
                self.assertIn(f"shrunken input: {name}", result["reason"])
                self.inputs[name] = good[name]
        for key, value in (("admin1", 3750), ("towns", 222_000)):
            with self.subTest(count=key):
                result = self.run_refresh(
                    b"must not publish", {**reviewed, key: value}
                )
                self.assertIn(f"shrunken area tier: {key}", result["reason"])
        self.assert_untouched()

    def test_unknown_country_schema_is_rejected_by_the_real_parser(self):
        self.inputs["countryInfo.txt"] = b"unexpected upstream schema\n"
        with mock.patch.object(refresh, "build") as builder:
            result = refresh.refresh(self.root, self.cache, True)
        self.assertEqual(result["status"], "retained")
        self.assertIn("countryInfo.txt: unexpected row schema", result["reason"])
        builder.assert_not_called()
        self.assert_untouched()

    def test_no_cut_checks_without_updating_the_checkout(self):
        result = self.run_refresh(b"new area tier", apply=False)
        self.assertEqual(result["status"], "available")
        self.assertFalse(result["applied"])
        self.assert_untouched()

    def test_changed_output_updates_all_pins_and_manifest(self):
        output = b"new area tier"
        result = self.run_refresh(output)
        self.assertEqual(result["status"], "refreshed")
        self.assertEqual(
            (self.root / refresh.GEO / "area-tier.bin").read_bytes(), output
        )
        for path in (refresh.ASSET, refresh.NOTICES):
            self.assertIn(refresh.digest(output), (self.root / path).read_text())
        component_text = (self.root / refresh.COMPONENT).read_text()
        self.assertEqual(component_text.count(result["version"]), 1)
        self.assertNotIn(self.previous["version"], component_text)
        current = json.loads((self.root / refresh.GEO / "sources.json").read_text())
        self.assertEqual(current["sha256"], result["sha256"])
        self.assertEqual(current["inputs"], result["inputs"])

    def test_natural_earth_cache_is_digest_checked_and_reused(self):
        self.run_refresh(self.old)
        self.downloader.reset_mock()
        self.run_refresh(self.old)
        self.assertEqual(self.downloader.call_count, 3)
        cached = self.cache / f"{self.ne[refresh.INPUTS[3]]}-{refresh.INPUTS[3]}"
        cached.write_bytes(b"truncated")
        self.downloader.reset_mock()
        self.run_refresh(self.old)
        self.assertEqual(self.downloader.call_count, 4)
        self.assertEqual(
            refresh.digest(cached.read_bytes()), self.ne[refresh.INPUTS[3]]
        )

    def test_bad_pinned_natural_earth_retains_old_file(self):
        self.inputs[refresh.INPUTS[3]] = b"changed upstream pinned bytes"
        result = self.run_refresh(b"must not publish")
        self.assertEqual(result["status"], "retained")
        self.assertIn("digest mismatch", result["reason"])
        self.assert_untouched()

    def test_local_pin_drift_is_fatal(self):
        (self.root / refresh.ASSET).write_text("wrong local digest")
        with self.assertRaisesRegex(ValueError, "expected one occurrence"):
            self.run_refresh(self.old)
        self.downloader.assert_not_called()

    def test_missing_component_version_declaration_fails_before_writes(self):
        body = b"// no area-tier version here\n"
        self.files[refresh.COMPONENT] = body
        (self.root / refresh.COMPONENT).write_bytes(body)
        with self.assertRaisesRegex(ValueError, "expected one occurrence"):
            self.run_refresh(b"new area tier", apply=True)
        self.downloader.assert_not_called()
        self.assert_untouched()

    def test_duplicate_component_version_declaration_fails_before_writes(self):
        body = b'let ver = "previous-inputs".to_string();\n' * 2
        self.files[refresh.COMPONENT] = body
        (self.root / refresh.COMPONENT).write_bytes(body)
        with self.assertRaisesRegex(ValueError, "expected one occurrence"):
            self.run_refresh(b"new area tier", apply=True)
        self.downloader.assert_not_called()
        self.assert_untouched()


if __name__ == "__main__":
    unittest.main()
