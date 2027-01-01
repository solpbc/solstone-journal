#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Offline publisher integration checks; run directly, outside the routine unit gate."""

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CAP = 300 * 1024 * 1024

FAKE = r"""import json, os, sys
from pathlib import Path
args = sys.argv[1:]
def value(flag):
    return args[args.index(flag) + 1]
root = Path(os.environ["FAKE_ORIGIN"])
state_path = root / "state.json"
state = json.loads(state_path.read_text())
s3 = Path(sys.argv[0]).name == "aws"
if s3:
    assert args[0] == "s3api"
    assert value("--endpoint-url") == "https://test.r2.cloudflarestorage.com"
    key = value("--key")
    action = args[1]
else:
    assert args[:2] == ["r2", "object"]
    action = args[2]
    key = args[3].split("/", 1)[1]
with (root / "calls.jsonl").open("a") as f:
    f.write(json.dumps({"s3": s3, "action": action, "key": key, "args": args}) + "\n")
if s3:
    if action == "create-multipart-upload":
        print(json.dumps({"UploadId":"ours"}))
        sys.exit(0)
    assert value("--upload-id") == "ours"
    if action == "abort-multipart-upload":
        sys.exit(0)
    if action == "upload-part":
        n = value("--part-number")
        if n == "2" and os.environ.get("FAKE_FAIL") == "error":
            sys.exit(1)
        path = Path(value("--body"))
        with path.open("rb") as f:
            (root / ("part" + n)).write_text(json.dumps({"head":f.read(32).hex(), "size":path.stat().st_size}))
        print(json.dumps({"ETag":"tag" + n}))
        sys.exit(0)
    assert action == "complete-multipart-upload"
    parts = json.loads(value("--multipart-upload"))["Parts"]
    rows = []
    for n, part in enumerate(parts, 1):
        assert part == {"PartNumber":n, "ETag":"tag" + str(n)}
        rows.append(json.loads((root / ("part" + str(n))).read_text()))
    if os.environ.get("FAKE_FAIL") == "race":
        state[key] = {"head": b"competitor".hex(), "size": CAP + 1}
        state_path.write_text(json.dumps(state))
    if "--if-none-match" in args and key in state:
        sys.exit(1)
    state[key] = {"head":rows[0]["head"],"size":sum(row["size"] for row in rows)}
    state_path.write_text(json.dumps(state))
    print(json.dumps({"ETag":"  " if os.environ.get("FAKE_FAIL") == "receipt" else "completed"}))
elif action == "get":
    if key not in state:
        print("The specified key does not exist", file=sys.stderr)
        sys.exit(1)
    row = state[key]
    with Path(value("--file")).open("wb") as f:
        f.write(bytes.fromhex(row["head"]))
        f.truncate(row["size"])
else:
    path = Path(value("--file"))
    size = path.stat().st_size
    if not s3 and size > CAP:
        print("Wrangler upload limit exceeded", file=sys.stderr)
        sys.exit(1)
    with path.open("rb") as f:
        head = f.read(1024 * 1024)
    state[key] = {"head": head.hex(), "size": size}
    state_path.write_text(json.dumps(state))
""".replace("CAP", str(CAP))


class Upload(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.bin = self.root / "bin"
        self.bin.mkdir()
        for name in ("aws", "wrangler"):
            path = self.bin / name
            path.write_text(f"#!{sys.executable}\n" + FAKE)
            path.chmod(0o755)
        self.stage = self.root / "stage"
        self.lane = self.stage / "solstone-journal/release"
        self.object = self.lane / "9.9.9/payload.tar.gz"
        self.object.parent.mkdir(parents=True)
        (self.lane / "latest").write_text("version=9.9.9\n")
        self.changelog = self.root / "CHANGELOG.md"
        self.changelog.write_text("release notes\n")
        self.state = self.root / "state.json"
        self.state.write_text("{}")
        self.env = dict(
            os.environ,
            PATH=f"{self.bin}:{os.environ['PATH']}",
            FAKE_ORIGIN=str(self.root),
            SOLSTONE_ORIGIN_BUCKET="test-bucket",
            SOLSTONE_R2_ENDPOINT="https://test.r2.cloudflarestorage.com",
            AWS_ACCESS_KEY_ID="test",
            AWS_SECRET_ACCESS_KEY="test",
        )
        self.env.pop("SOLSTONE_ORIGIN_FAIL_AFTER", None)
        self.env.pop("FAKE_FAIL", None)

    def resize(self, size, head=b"payload"):
        with self.object.open("wb") as f:
            f.write(head)
            f.truncate(size)

    def run_upload(self, *args, with_changelog=True):
        cmd = [
            "bash",
            str(ROOT / "scripts/publish-origin-upload.sh"),
            "--stage",
            str(self.stage),
        ]
        if with_changelog:
            cmd.extend(["--changelog", str(self.changelog)])
        cmd.extend(args)
        return subprocess.run(
            cmd,
            cwd=self.root,
            env=self.env,
            capture_output=True,
            text=True,
            timeout=30,
        )

    def calls(self):
        p = self.root / "calls.jsonl"
        return (
            [json.loads(line) for line in p.read_text().splitlines()]
            if p.exists()
            else []
        )

    def test_threshold_and_metadata_and_latest_order(self):
        for size, s3 in ((CAP, False), (CAP + 1, True)):
            with self.subTest(size=size):
                self.resize(size)
                self.state.write_text("{}")
                (self.root / "calls.jsonl").unlink(missing_ok=True)
                r = self.run_upload()
                self.assertEqual(r.returncode, 0, r.stderr)
                puts = [c for c in self.calls() if c["action"] in ("put", "create-multipart-upload")]
                payload = puts[0]
                self.assertEqual(payload["s3"], s3)
                args = payload["args"]
                self.assertEqual(
                    args[args.index("--content-type") + 1], "application/gzip"
                )
                self.assertEqual(
                    args[args.index("--cache-control") + 1],
                    "public, max-age=31536000, immutable",
                )
                if s3:
                    complete = next(c["args"] for c in self.calls() if c["action"] == "complete-multipart-upload")
                    self.assertEqual(complete[complete.index("--if-none-match") + 1], "*")
                    self.assertEqual(args[args.index("--bucket") + 1], "test-bucket")
                self.assertEqual(puts[-1]["key"], "solstone-journal/release/latest")

    def test_identical_large_object_is_reused_and_mismatch_refuses(self):
        self.resize(CAP + 1)
        self.assertEqual(self.run_upload().returncode, 0)
        count = len([c for c in self.calls() if c["action"] in ("put", "create-multipart-upload")])
        r = self.run_upload()
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(
            len([c for c in self.calls() if c["action"] in ("put", "create-multipart-upload")]), count + 1
        )  # latest
        self.resize(CAP + 1, b"different")
        r = self.run_upload()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("object-immutable", r.stderr)
        self.assertEqual(
            len([c for c in self.calls() if c["action"] in ("put", "create-multipart-upload")]), count + 1
        )

    def test_failed_or_racing_s3_write_never_updates_mutable_objects(self):
        for failure in ("error", "race", "receipt"):
            with self.subTest(failure=failure):
                self.resize(CAP + 1)
                self.state.write_text("{}")
                self.env["FAKE_FAIL"] = failure
                r = self.run_upload()
                self.assertNotEqual(r.returncode, 0)
                self.assertIn("via S3", r.stderr)
                self.assertEqual(self.calls()[-1]["action"], "abort-multipart-upload")
                state = json.loads(self.state.read_text())
                self.assertFalse(
                    any(
                        k.endswith(("latest", "install.sh", "CHANGELOG.md"))
                        for k in state
                    )
                )
                if failure == "race":
                    self.assertEqual(
                        bytes.fromhex(next(iter(state.values()))["head"]), b"competitor"
                    )

    def test_missing_credentials_and_oversize_refuse_without_put(self):
        for size, missing, error in (
            (CAP + 1, True, "origin-auth-missing"),
            (5363466241, False, "object-too-large"),
        ):
            with self.subTest(size=size):
                self.resize(size)
                if missing:
                    self.env.pop("SOLSTONE_R2_ENDPOINT")
                else:
                    self.env["SOLSTONE_R2_ENDPOINT"] = (
                        "https://test.r2.cloudflarestorage.com"
                    )
                r = self.run_upload()
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(error, r.stderr)
                self.assertFalse(any(c["action"] in ("put", "create-multipart-upload") for c in self.calls()))

    def test_oversized_mutable_document_cannot_multipart(self):
        self.resize(8)
        with self.changelog.open("wb") as f:
            f.truncate(CAP + 1)
        r = self.run_upload()
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("object-too-large", r.stderr)
        self.assertFalse(any(c["s3"] for c in self.calls()))

    def test_dry_run_needs_no_s3_credentials(self):
        self.resize(CAP + 1)
        self.env.pop("SOLSTONE_R2_ENDPOINT")
        r = self.run_upload("--dry-run")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertEqual(self.calls(), [])

    def test_dev_large_object_can_overwrite(self):
        dev = self.stage / "solstone-journal/dev"
        self.lane.rename(dev)
        self.object = dev / "9.9.9/payload.tar.gz"
        self.resize(CAP + 1)
        self.assertEqual(self.run_upload().returncode, 0)
        self.resize(CAP + 1, b"changed")
        r = self.run_upload()
        self.assertEqual(r.returncode, 0, r.stderr)
        s3 = [c for c in self.calls() if c["s3"]]
        self.assertEqual(sum(c["action"] == "complete-multipart-upload" for c in s3), 2)
        self.assertTrue(all("--if-none-match" not in c["args"] for c in s3))
        self.assertTrue(
            all(
                c["args"][c["args"].index("--cache-control") + 1] == "no-cache"
                for c in s3 if c["action"] == "create-multipart-upload"
            )
        )

    def test_defer_latest_uploads_payload_bootstrap_changelog_without_advancing_latest(self):
        self.resize(128)
        prior_latest = "version=9.9.8\n"
        self.state.write_text(
            json.dumps(
                {
                    "solstone-journal/release/latest": {
                        "head": prior_latest.encode().hex(),
                        "size": len(prior_latest),
                    }
                }
            )
        )
        r = self.run_upload("--defer-latest")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("deferred  solstone-journal/release/latest (version=9.9.9)", r.stdout)
        puts = [c["key"] for c in self.calls() if c["action"] in ("put", "create-multipart-upload")]
        self.assertIn("solstone-journal/release/9.9.9/payload.tar.gz", puts)
        self.assertIn("solstone-journal/install.sh", puts)
        self.assertIn("solstone-journal/CHANGELOG.md", puts)
        self.assertNotIn("solstone-journal/release/latest", puts)
        state = json.loads(self.state.read_text())
        self.assertEqual(
            bytes.fromhex(state["solstone-journal/release/latest"]["head"]).decode(),
            prior_latest,
        )

    def test_defer_latest_dry_run_reports_would_defer(self):
        self.resize(128)
        r = self.run_upload("--defer-latest", "--dry-run")
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("would defer https://updates.solstone.app/solstone-journal/release/latest", r.stdout)
        self.assertNotIn("would advance", r.stdout)
        self.assertEqual(self.calls(), [])

    def test_only_latest_verifies_origin_objects_and_advances_latest_only(self):
        self.resize(128)
        prior_latest = "version=9.9.8\n"
        self.state.write_text(
            json.dumps(
                {
                    "solstone-journal/release/latest": {
                        "head": prior_latest.encode().hex(),
                        "size": len(prior_latest),
                    }
                }
            )
        )
        r1 = self.run_upload("--defer-latest")
        self.assertEqual(r1.returncode, 0, r1.stderr)
        (self.root / "calls.jsonl").unlink(missing_ok=True)

        # Dry run needs no wrangler calls and reports would verify + would advance.
        r_dry = self.run_upload("--only-latest", "--dry-run", with_changelog=False)
        self.assertEqual(r_dry.returncode, 0, r_dry.stderr)
        self.assertIn("would verify https://updates.solstone.app/solstone-journal/release/9.9.9/payload.tar.gz", r_dry.stdout)
        self.assertIn("would advance https://updates.solstone.app/solstone-journal/release/latest", r_dry.stdout)
        self.assertNotIn("install.sh", r_dry.stdout)
        self.assertEqual(self.calls(), [])

        # Real --only-latest verifies payload, skips install.sh/changelog, advances ONLY latest.
        r2 = self.run_upload("--only-latest", with_changelog=False)
        self.assertEqual(r2.returncode, 0, r2.stderr)
        puts = [c["key"] for c in self.calls() if c["action"] in ("put", "create-multipart-upload")]
        self.assertEqual(puts, ["solstone-journal/release/latest"])
        gets = [c["key"] for c in self.calls() if c["action"] == "get"]
        self.assertIn("solstone-journal/release/9.9.9/payload.tar.gz", gets)
        self.assertNotIn("solstone-journal/install.sh", gets)
        state = json.loads(self.state.read_text())
        self.assertEqual(
            bytes.fromhex(state["solstone-journal/release/latest"]["head"]).decode(),
            "version=9.9.9\n",
        )

    def test_only_latest_refuses_missing_or_mismatched_objects_including_dev(self):
        for lane_name in ("release", "dev"):
            with self.subTest(lane=lane_name):
                self.setUp()
                if lane_name == "dev":
                    dev = self.stage / "solstone-journal/dev"
                    self.lane.rename(dev)
                    self.lane = dev
                    self.object = dev / "9.9.9/payload.tar.gz"
                self.resize(128, b"expected-bytes")
                # Missing object on origin -> refuse with zero puts.
                r_miss = self.run_upload("--only-latest", with_changelog=False)
                self.assertNotEqual(r_miss.returncode, 0)
                self.assertIn("object-missing", r_miss.stderr)
                self.assertFalse(any(c["action"] in ("put", "create-multipart-upload") for c in self.calls()))
                # Differing bytes on origin -> refuse unconditionally even for dev!
                (self.root / "calls.jsonl").unlink(missing_ok=True)
                self.state.write_text(
                    json.dumps(
                        {
                            f"solstone-journal/{lane_name}/9.9.9/payload.tar.gz": {
                                "head": b"other-bytes".hex(),
                                "size": 128,
                            }
                        }
                    )
                )
                r_diff = self.run_upload("--only-latest", with_changelog=False)
                self.assertNotEqual(r_diff.returncode, 0)
                self.assertIn("object-mismatch", r_diff.stderr)
                self.assertFalse(any(c["action"] in ("put", "create-multipart-upload") for c in self.calls()))

    def test_flag_conflicts_and_vacuous_only_latest_refuse(self):
        self.resize(128)
        # Mutual exclusion -> exit 2
        r_both = self.run_upload("--defer-latest", "--only-latest", with_changelog=False)
        self.assertEqual(r_both.returncode, 2)
        # --only-latest + --changelog -> exit 2
        r_chg = self.run_upload("--only-latest", with_changelog=True)
        self.assertEqual(r_chg.returncode, 2)
        # --only-latest with no non-latest objects -> refuse
        self.object.unlink()
        r_no_obj = self.run_upload("--only-latest", with_changelog=False)
        self.assertNotEqual(r_no_obj.returncode, 0)
        self.assertIn("only-latest-no-objects", r_no_obj.stderr)
        # --only-latest with no latest files -> refuse
        self.resize(128)
        (self.lane / "latest").unlink()
        r_no_lat = self.run_upload("--only-latest", with_changelog=False)
        self.assertNotEqual(r_no_lat.returncode, 0)
        self.assertIn("only-latest-empty", r_no_lat.stderr)

    def test_only_latest_respects_monotonicity(self):
        self.resize(128)
        self.assertEqual(self.run_upload("--defer-latest").returncode, 0)
        state = json.loads(self.state.read_text())
        newer = "version=10.0.0\n"
        state["solstone-journal/release/latest"] = {
            "head": newer.encode().hex(),
            "size": len(newer),
        }
        self.state.write_text(json.dumps(state))
        (self.root / "calls.jsonl").unlink(missing_ok=True)
        r = self.run_upload("--only-latest", with_changelog=False)
        self.assertEqual(r.returncode, 0, r.stderr)
        self.assertIn("held     solstone-journal/release/latest (already at version=10.0.0)", r.stdout)
        self.assertFalse(any(c["action"] in ("put", "create-multipart-upload") for c in self.calls()))


if __name__ == "__main__":
    unittest.main()
