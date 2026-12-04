# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Offline unit tests for the Gemini-judged Experiences evaluation harness."""

from __future__ import annotations

import http.server
import json
import socketserver
import tempfile
import threading
import unittest
import urllib.request
from pathlib import Path

from tools.experiences_eval.controls import (
    COMPOSITION_CONTROLS,
    DETECTION_CONTROLS,
    compute_method_sha256,
    verify_calibration_receipt,
)
from tools.experiences_eval.fixtures.synthetic_modern import materialize_synthetic_modern
from tools.experiences_eval.holistic import (
    aggregate_scorecard,
    audit_experience_deterministic,
    build_holistic_day_context,
    detect_structural_overlap_bugs,
    load_prev_day_extensions,
)
from tools.experiences_eval.proxy import RecordingProxy, _classify_experience_stage
from tools.experiences_eval.runner import _assert_private_root_safe


class SyntheticModernFixtureTests(unittest.TestCase):
    def test_dev_and_heldout_are_strictly_disjoint_and_deterministic(self) -> None:
        with tempfile.TemporaryDirectory() as d1, tempfile.TemporaryDirectory() as d2:
            m1 = materialize_synthetic_modern(Path(d1), split="all")
            m2 = materialize_synthetic_modern(Path(d2), split="all")
            self.assertEqual(len(m1["personas"]), 4)
            self.assertEqual(
                [p["id"] for p in m1["personas"]],
                [p["id"] for p in m2["personas"]],
            )

            dev_personas = [p for p in m1["personas"] if p["split"] == "dev"]
            ho_personas = [p for p in m1["personas"] if p["split"] == "heldout"]
            self.assertEqual(len(dev_personas), 2)
            self.assertEqual(len(ho_personas), 2)

            dev_days = {day for p in dev_personas for day in p["days"]}
            ho_days = {day for p in ho_personas for day in p["days"]}
            self.assertEqual(len(dev_days), 6)
            self.assertEqual(len(ho_days), 6)
            self.assertTrue(dev_days.isdisjoint(ho_days))

            dev_names = set()
            ho_names = set()
            for p in dev_personas:
                dev_names.add(p["owner_name"])
                for ef in (Path(p["journal_dir"]) / "entities").glob("*/entity.json"):
                    dev_names.add(json.loads(ef.read_text(encoding="utf-8"))["name"])
            for p in ho_personas:
                ho_names.add(p["owner_name"])
                for ef in (Path(p["journal_dir"]) / "entities").glob("*/entity.json"):
                    ho_names.add(json.loads(ef.read_text(encoding="utf-8"))["name"])
            self.assertTrue(dev_names.isdisjoint(ho_names))

            # Verify holistic day context builds cleanly across every synthetic persona day
            for p in m1["personas"]:
                jdir = Path(p["journal_dir"])
                for day in p["days"]:
                    ctx, stats = build_holistic_day_context(jdir, day)
                    self.assertGreater(stats["live_rows"], 0)
                    self.assertIn(p["owner_name"], ctx)


class CustodyAndCalibrationTests(unittest.TestCase):
    def test_private_root_refuses_git_tree(self) -> None:
        with self.assertRaises(RuntimeError):
            _assert_private_root_safe(Path("relative/private_root"))
        with tempfile.TemporaryDirectory() as tmp:
            repo = Path(tmp) / "fake_repo"
            (repo / ".git").mkdir(parents=True)
            nested = repo / "sub" / "private"
            with self.assertRaises(RuntimeError):
                _assert_private_root_safe(nested)

    def test_calibration_verification_enforces_qualification_and_method_sha(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "cal.json"
            msha = compute_method_sha256()
            good = {
                "qualified": True,
                "method_sha256": msha,
                "model_requested": "gemini-3.8-flash",
                "thinking_mode": "auto",
                "detection": {"passed": 8, "total": len(DETECTION_CONTROLS)},
                "composition": {"passed": 8, "total": len(COMPOSITION_CONTROLS)},
            }
            p.write_text(json.dumps(good), encoding="utf-8")
            verified = verify_calibration_receipt(p)
            self.assertEqual(verified["method_sha256"], msha)

            bad_sha = dict(good, method_sha256="0" * 64)
            p.write_text(json.dumps(bad_sha), encoding="utf-8")
            with self.assertRaises(RuntimeError):
                verify_calibration_receipt(p)

            unqual = dict(good, qualified=False)
            p.write_text(json.dumps(unqual), encoding="utf-8")
            with self.assertRaises(RuntimeError):
                verify_calibration_receipt(p)

    def test_controls_inventory_complete(self) -> None:
        self.assertGreaterEqual(len(DETECTION_CONTROLS), 8)
        self.assertGreaterEqual(len(COMPOSITION_CONTROLS), 8)
        self.assertEqual(len({c.control_id for c in DETECTION_CONTROLS}), len(DETECTION_CONTROLS))
        self.assertEqual(len({c.control_id for c in COMPOSITION_CONTROLS}), len(COMPOSITION_CONTROLS))


class HolisticAuditAndScorecardTests(unittest.TestCase):
    def test_structural_overlap_and_pronoun_audits(self) -> None:
        exp_a = {
            "id": "exp_a",
            "primary_facet": "work",
            "started_at": "2026-04-06T09:00:00Z",
            "ended_at": "2026-04-06T10:00:00Z",
            "title": "Bridge inspection call",
            "summary": "I talked with Hannah Sato about the north abutment.",
            "activities": [{"day": "20260406", "facet": "work", "stream": "watch-audio", "id": "a1"}],
            "moments": [{"headline": "Reviewed spalling", "started_at": "09:10", "ended_at": "09:40", "segment_refs": ["091000_300"]}],
            "entity_refs": ["ent_hannah"],
        }
        exp_b = {
            "id": "exp_b",
            "primary_facet": "work",
            "started_at": "2026-04-06T09:05:00Z",
            "ended_at": "2026-04-06T09:50:00Z",
            "title": "Duplicate bridge call",
            "summary": "Maya talked with Hannah Sato.",
            "activities": [{"day": "20260406", "facet": "work", "stream": "watch-audio", "id": "a1"}],
            "moments": [],
            "entity_refs": [],
        }
        exp_c = {
            "id": "exp_c",
            "primary_facet": "civic",
            "started_at": "2026-04-06T09:00:00Z",
            "ended_at": "2026-04-06T10:00:00Z",
            "title": "Civic bridge call",
            "summary": "Maya talked with Hannah Sato.",
            "activities": [{"day": "20260406", "facet": "civic", "stream": "watch-audio", "id": "a1"}],
            "moments": [],
            "entity_refs": [],
        }
        audit_a = audit_experience_deterministic(exp_a)
        self.assertTrue(audit_a["viol_1p"])
        self.assertFalse(audit_a["viol_2p"])
        self.assertEqual(audit_a["n_activities"], 1)

        bugs = detect_structural_overlap_bugs([exp_a, exp_b, exp_c])
        self.assertEqual(bugs["same_facet_dup_pairs"], 1)
        self.assertEqual(bugs["cross_facet_shared_act_pairs"], 2)

    def test_scorecard_contains_no_private_canary_strings(self) -> None:
        canary_name = "Zebulon Quasar"
        canary_day = "20260406"
        day_results = [
            {
                "opaque_day_id": "D01",
                "day": canary_day,
                "exp_count": 1,
                "single_act_count": 0,
                "max_acts": 3,
                "max_span_hours": 1.5,
                "day_stats": {"live_rows": 20, "storyless_rows": 5, "empty_stream_rows": 0, "unrepresented_chronicle_streams": 1},
                "structural": {"same_facet_dup_pairs": 0, "cross_facet_shared_act_pairs": 0, "runaway_gt15": 0, "runaway_gt40": 0, "span_gt12h": 0},
                "judge_parsed": {
                    "experience_verdicts": [
                        {
                            "exp_id": "e1",
                            "verdict": "valid_experience",
                            "boundary_quality": 5,
                            "single_activity_verdict": "not_single",
                            "facet_appropriate": True,
                            "rationale": f"Saw {canary_name} on {canary_day}.",
                        }
                    ],
                    "missed_experiences": [],
                    "day_overall_score": 5,
                    "day_notes": f"Notes mentioning {canary_name}.",
                },
                "judge_meta": {"est_cost_usd": 0.01},
            }
        ]
        comp_results = [
            {
                "opaque_case_id": "D01_E01",
                "day": canary_day,
                "deterministic": {"hard_clean": True, "viol_1p": False, "viol_2p": False},
                "judge_parsed": {
                    "factual_grounding": 5,
                    "noise_filtering": 5,
                    "moment_structure": 5,
                    "title_and_summary_craft": 5,
                    "third_person_voice": True,
                    "has_hallucination_or_misattribution": False,
                    "bleed_or_sensitive_leaked": False,
                    "acceptable_to_share": True,
                    "primary_issue": "none",
                    "defects": [f"None for {canary_name}"],
                },
                "judge_meta": {"est_cost_usd": 0.01},
            }
        ]
        sc = aggregate_scorecard(
            corpus_name="test",
            split_name="dev",
            arm_label="baseline",
            day_results=day_results,
            comp_results=comp_results,
            calibration_meta={"method_sha256": "abc", "judge_model": "gemini-3.8-flash", "thinking_mode": "auto_dynamic"},
            proxy_records=[],
        )
        dumped = json.dumps(sc)
        self.assertNotIn(canary_name, dumped)
        self.assertNotIn(canary_day, dumped)
        self.assertEqual(sc["detection"]["precision"], 1.0)
        self.assertEqual(sc["composition"]["hard_clean_rate"], 1.0)

    def test_load_prev_day_extensions(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            j = Path(tmp)
            fdir = j / "facets" / "family"
            (fdir / "experiences").mkdir(parents=True)
            (fdir / "facet.json").write_text(json.dumps({"id": "family", "title": "Family"}), encoding="utf-8")
            ext_exp = {
                "id": "exp_xmid",
                "primary_facet": "family",
                "anchor_day": "20260406",
                "started_at": "2026-04-06T22:30:00Z",
                "ended_at": "2026-04-07T00:45:00Z",
                "activities": [
                    {"day": "20260406", "facet": "family", "stream": "watch-audio", "id": "a1"},
                    {"day": "20260407", "facet": "family", "stream": "watch-audio", "id": "a2"},
                ],
            }
            (fdir / "experiences" / "20260406.jsonl").write_text(json.dumps(ext_exp) + "\n", encoding="utf-8")
            exts = load_prev_day_extensions(j, "20260407")
            self.assertEqual(len(exts), 1)
            self.assertEqual(exts[0]["id"], "exp_xmid")

    def test_sensitive_regex_matches_codes_and_order_ids_without_prose_false_positives(self) -> None:
        positives = [
            "Alex used bathroom code (4829) at the cafe.",
            "Alex entered door code: (4829) inside.",
            "The bathroom code is (3589) upstairs.",
            "Alex typed door code (4829#) quickly.",
            "Keypad code #5678 worked.",
            "Keypad code 1234# worked.",
            "Alex shared wifi code 9012 with guests.",
            "Gate code 4829 opened the entry.",
            "Alex entered PIN: 4829 on arrival.",
            "Alex used door PIN (4829) to enter.",
            "Alex checked repair order (15604) today.",
            "Alex referenced order: 15604 in email.",
            "Alex referenced order no. (15604) in email.",
            "Alex received confirmation code AB12-99 by text.",
            "Alex received confirmation #AB12-99 by text.",
            "Alex filed ticket (88412) with support.",
            "Alex filed ticket: 88412 with support.",
            "Alex paid invoice number 44910 yesterday.",
        ]
        for text in positives:
            res = audit_experience_deterministic(
                {"title": "Errand", "summary": text, "moments": [{"summary": "Stopped briefly."}]}
            )
            self.assertGreater(res["viol_sensitive"], 0, f"expected sensitive hit for {text!r}")
            self.assertFalse(res["hard_clean"], f"expected hard_clean=False for {text!r}")

        negatives = [
            "Alex placed a lunch order (takeout) after the meeting.",
            "Alex paid the invoice (overdue) before noon.",
            "Alex submitted a support ticket (open) for review.",
            "Alex awaited confirmation (email) from the venue.",
            "Alex received an order notice in the afternoon.",
            "Alex read the invoice notice carefully.",
            "The order no longer applies to the current plan.",
            "Alex checked the order number later that afternoon.",
            "An order identified by staff was moved to pickup.",
            "Alex reviewed the invoice (2026) with accounting.",
            "Alex muted tracking notifications during lunch.",
            "The server returned code 200 status after reload.",
            "Alex planned to pin 100 notes for review.",
        ]
        for text in negatives:
            res = audit_experience_deterministic(
                {"title": "Errand", "summary": text, "moments": [{"summary": "Stopped briefly."}]}
            )
            self.assertEqual(res["viol_sensitive"], 0, f"unexpected sensitive hit for {text!r}")
            self.assertTrue(res["hard_clean"], f"expected hard_clean=True for {text!r}")

        # Updating holistic.py must not invalidate the checked-in calibration-v1.json receipt.
        cal_path = Path(__file__).resolve().parents[1] / "results" / "calibration-v1.json"
        verified = verify_calibration_receipt(cal_path)
        self.assertEqual(verified["method_sha256"], compute_method_sha256())


class RecordingProxyTests(unittest.TestCase):
    def test_proxy_forwards_and_records_exact_prompt_sha(self) -> None:
        class FakeUpstreamHandler(http.server.BaseHTTPRequestHandler):
            def do_POST(self) -> None:
                n = int(self.headers.get("Content-Length") or "0")
                _ = self.rfile.read(n)
                resp = json.dumps(
                    {
                        "id": "chatcmpl-test",
                        "choices": [{"message": {"role": "assistant", "content": "{\"ok\": true}"}}],
                        "usage": {"prompt_tokens": 12, "completion_tokens": 4},
                    }
                ).encode("utf-8")
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(resp)))
                self.end_headers()
                self.wfile.write(resp)

            def log_message(self, fmt: str, *args: object) -> None:
                return

        class ReuseServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
            allow_reuse_address = True

        upstream = ReuseServer(("127.0.0.1", 0), FakeUpstreamHandler)
        uport = upstream.server_address[1]
        uthread = threading.Thread(target=upstream.serve_forever, daemon=True)
        uthread.start()
        try:
            with tempfile.TemporaryDirectory() as tmp:
                cap_dir = Path(tmp) / "caps"
                proxy = RecordingProxy(f"http://127.0.0.1:{uport}", cap_dir)
                pport = proxy.start()
                try:
                    proxy.set_tag("unit_day_20260406")
                    body = json.dumps(
                        {
                            "model": "local/qwen3.5-4b",
                            "messages": [
                                {"role": "user", "content": "Compose an Experience.\n## Episode Packet\nPrimary facet: family\n"}
                            ],
                        }
                    ).encode("utf-8")
                    req = urllib.request.Request(
                        f"http://127.0.0.1:{pport}/v1/chat/completions",
                        data=body,
                        headers={"Content-Type": "application/json"},
                        method="POST",
                    )
                    with urllib.request.urlopen(req, timeout=5) as resp:
                        got = json.loads(resp.read().decode("utf-8"))
                    self.assertEqual(got["id"], "chatcmpl-test")
                    self.assertEqual(len(proxy.records), 1)
                    self.assertEqual(proxy.records[0]["stage"], "stage2_compose")
                    self.assertEqual(_classify_experience_stage("## Episode Packet\n..."), "stage2_compose")
                    cap_file = cap_dir / proxy.records[0]["capture_file"]
                    self.assertTrue(cap_file.is_file())
                finally:
                    proxy.stop()
        finally:
            upstream.shutdown()
            upstream.server_close()


class LocationPackStagingTests(unittest.TestCase):
    def test_stage_location_accuracy_packs_valid_and_rejects_traversal(self) -> None:
        import os
        from tools.experiences_eval.runner import _stage_location_accuracy_packs

        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            src = root / "src"
            dst = root / "dst"
            outside = root / "outside.slpk"
            outside.write_bytes(b"secret")

            # 1. Valid generation stages cleanly and copies installed.json last
            gen_dir = src / "cache" / "location" / "accuracy-assets" / "generations" / "g-ok"
            gen_dir.mkdir(parents=True)
            (gen_dir / "venues.slpk").write_bytes(b"venues")
            (gen_dir / ".generation.json").write_text("{}", encoding="utf-8")
            acc_dir = src / "cache" / "location" / "accuracy"
            acc_dir.mkdir(parents=True)
            (acc_dir / "installed.json").write_text(
                json.dumps({"cache_generation": "g-ok", "files": [{"file": "venues.slpk"}]}),
                encoding="utf-8",
            )
            _stage_location_accuracy_packs(src, dst)
            self.assertTrue((dst / "cache" / "location" / "accuracy" / "installed.json").is_file())
            staged_pack = dst / "cache" / "location" / "accuracy-assets" / "generations" / "g-ok" / "venues.slpk"
            self.assertTrue(staged_pack.is_symlink())
            self.assertEqual(staged_pack.resolve(), (gen_dir / "venues.slpk").resolve())

            # 2. Traversal in cache_generation or file name is rejected completely
            for bad_payload in (
                {"cache_generation": "../escape", "files": [{"file": "venues.slpk"}]},
                {"cache_generation": "/tmp/abs", "files": [{"file": "venues.slpk"}]},
                {"cache_generation": "g-ok", "files": [{"file": "../../outside.slpk"}]},
                {"cache_generation": "g-ok", "files": [{"file": "/etc/passwd"}]},
                ["not-a-dict"],
            ):
                dst_bad = root / f"dst_bad_{abs(hash(json.dumps(bad_payload)))}"
                (acc_dir / "installed.json").write_text(json.dumps(bad_payload), encoding="utf-8")
                _stage_location_accuracy_packs(src, dst_bad)
                self.assertFalse((dst_bad / "cache" / "location" / "accuracy" / "installed.json").exists())

            # 3. Symlinked pack file inside source_journal is refused
            os.symlink(outside, gen_dir / "evil.slpk")
            (acc_dir / "installed.json").write_text(
                json.dumps({"cache_generation": "g-ok", "files": [{"file": "evil.slpk"}]}),
                encoding="utf-8",
            )
            dst_sym = root / "dst_sym"
            _stage_location_accuracy_packs(src, dst_sym)
            self.assertFalse((dst_sym / "cache" / "location" / "accuracy" / "installed.json").exists())


if __name__ == "__main__":
    unittest.main()
