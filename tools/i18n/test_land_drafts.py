#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc
"""Tests for land_drafts.py: concurrent landing, staleness, exclusions, and byte identity."""

from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

TOOLS_I18N = Path(__file__).resolve().parent
LAND_DRAFTS = TOOLS_I18N / "land_drafts.py"


def find_compiler() -> Path:
    env_path = os.environ.get("I18N_COMPILER")
    if env_path:
        return Path(env_path).resolve()
    candidates = [
        TOOLS_I18N / "target/debug/i18n-catalog",
        TOOLS_I18N.parent.parent / "core/target/i18n-catalog/debug/i18n-catalog",
    ]
    for c in candidates:
        if c.is_file():
            return c
    raise RuntimeError(
        "Set I18N_COMPILER to a built i18n-catalog binary before running test_land_drafts.py"
    )


def run(cmd: list[str], cwd: Path | None = None, check: bool = True) -> subprocess.CompletedProcess[str]:
    proc = subprocess.run(cmd, cwd=cwd, text=True, capture_output=True)
    if check and proc.returncode != 0:
        raise AssertionError(
            f"Command failed (exit {proc.returncode}): {cmd}\nSTDOUT:\n{proc.stdout}\nSTDERR:\n{proc.stderr}"
        )
    return proc


def init_sample_repo(compiler: Path, base: Path) -> tuple[Path, Path, dict[str, str]]:
    """Create a bare remote + working clone with a valid link-host catalog."""
    remote = base / "remote.git"
    run(["git", "init", "--bare", "-b", "main", str(remote)])

    work = base / "seed"
    run(["git", "clone", str(remote), str(work)])
    run(["git", "config", "user.name", "Test"], cwd=work)
    run(["git", "config", "user.email", "test@example.invalid"], cwd=work)

    cat = work / "i18n/catalog"
    (cat / "source").mkdir(parents=True)
    (cat / "meta").mkdir(parents=True)
    (cat / "translations").mkdir(parents=True)

    (cat / "catalog.json").write_text(
        json.dumps(
            {
                "catalog_version": 1,
                "label": "Concurrent landing test catalog",
                "history": False,
                "source_locale": "en-US",
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )

    source_ftl = (
        "link.test.a1 = open solstone on your phone\n"
        "link.test.a2 = keep your journal private\n"
        "link.test.b1 = { $count ->\n"
        "    [one] { $count } device paired\n"
        "   *[other] { $count } devices paired\n"
        "}\n"
        "link.test.b2 = visit solstone.me for details\n"
        "link.test.terms = terms of service stay english\n"
        "link.test.statute = cancel contracts here\n"
    )
    (cat / "source/en-US.ftl").write_text(source_ftl, encoding="utf-8")

    # Write placeholder source_revision then let `lock` compute exact hashes
    dummy_rev = "0" * 64
    specs = {
        "link.test.a1": ("routine", True, False),
        "link.test.a2": ("routine", True, False),
        "link.test.b1": ("routine", True, True),
        "link.test.b2": ("consent", False, False),
        "link.test.terms": ("legal", False, False),
        "link.test.statute": ("statutory", False, False),
    }
    for mid, (risk, auto_merge, cardinal) in specs.items():
        meta: dict = {
            "description": "test",
            "context": "test",
            "surfaces": ["link-host"],
            "bundles": ["link-host"],
            "arguments": [],
            "format_intent": "text",
            "max_length": 120,
            "source_revision": dummy_rev,
            "risk": risk,
            "auto_merge": auto_merge,
        }
        if cardinal:
            meta["format_intent"] = "cardinal"
            meta["arguments"] = [
                {
                    "name": "count",
                    "type": "cardinal",
                    "numeric_style": "ungrouped",
                    "min": 0,
                    "max": 1000,
                }
            ]
            meta["selector"] = {"name": "count", "type": "cardinal"}
        (cat / "meta" / f"{mid}.json").write_text(
            json.dumps(meta, indent=2) + "\n", encoding="utf-8"
        )

    run([str(compiler), "lock", str(cat)])
    lock_data = json.loads((cat / "source-lock.json").read_text(encoding="utf-8"))
    revs = {m["id"]: m["source"] for m in lock_data["messages"]}
    for mid, rev in revs.items():
        p = cat / "meta" / f"{mid}.json"
        m = json.loads(p.read_text(encoding="utf-8"))
        m["source_revision"] = rev
        p.write_text(json.dumps(m, indent=2) + "\n", encoding="utf-8")

    run([str(compiler), "history", str(cat)])
    cat_cfg = json.loads((cat / "catalog.json").read_text(encoding="utf-8"))
    cat_cfg["history"] = True
    (cat / "catalog.json").write_text(json.dumps(cat_cfg, indent=2) + "\n", encoding="utf-8")
    run([str(compiler), "compile", str(cat), "--channel", "production"])

    run(["git", "add", "."], cwd=work)
    run(["git", "commit", "-m", "Seed catalog"], cwd=work)
    run(["git", "push", "origin", "main"], cwd=work)
    return remote, work, revs


class LandDraftsTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.released_compiler = find_compiler()
        # Compile the same tool against a fixture registry; production rollouts must
        # not change what verify, lock, targets, and land consider a draft in these tests.
        scratch = tempfile.TemporaryDirectory(prefix="draft-compiler-")
        cls.addClassCleanup(scratch.cleanup)
        root = Path(scratch.name)
        crate = root / "i18n"
        crate.mkdir()
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copy2(TOOLS_I18N / name, crate / name)
        for name in ("src", "vendor"):
            shutil.copytree(TOOLS_I18N / name, crate / name)
        registry_file = crate / "locales.json"
        registry = json.loads((TOOLS_I18N / "locales.json").read_text())
        for row in registry["locales"]:
            if row["tag"] in {"es-419", "de", "it", "te", "th"}:
                row.update(tier="draft", development="released", production="withheld")
        registry_file.write_text(json.dumps(registry))
        target = root / "target"
        run(["cargo", "build", "--locked", "--offline", "--manifest-path", str(crate / "Cargo.toml"),
             "--target-dir", str(target)], cwd=TOOLS_I18N)
        cls.compiler = target / "debug/i18n-catalog"

    def test_concurrent_units_race_retry_and_staleness_after_english_edit(self) -> None:
        with tempfile.TemporaryDirectory(prefix="test-land-drafts-") as tmp_str:
            tmp = Path(tmp_str)
            remote, seed, revs = init_sample_repo(self.compiler, tmp)

            # Two independent clones at the same base commit (simulating concurrent translators)
            clone_a = tmp / "clone-a"
            clone_b = tmp / "clone-b"
            for c in (clone_a, clone_b):
                run(["git", "clone", str(remote), str(c)])
                run(["git", "config", "user.name", "Unit"], cwd=c)
                run(["git", "config", "user.email", "unit@example.invalid"], cwd=c)

            # Unit A owns a1, a2, terms (legal excluded)
            manifest_a = tmp / "manifest-a.json"
            manifest_a.write_text(
                json.dumps(
                    {
                        "unit": "unit-a",
                        "messages": [
                            {"id": "link.test.a1", "risk": "routine", "source_revision": revs["link.test.a1"]},
                            {"id": "link.test.a2", "risk": "routine", "source_revision": revs["link.test.a2"]},
                            {"id": "link.test.terms", "risk": "legal", "source_revision": revs["link.test.terms"]},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            ftl_a = tmp / "unit-a.ftl"
            ftl_a.write_text(
                "link.test.a1 = abre solstone en tu teléfono\n"
                "link.test.a2 = mantén tu diario privado\n",
                encoding="utf-8",
            )
            jsonl_a = tmp / "unit-a.jsonl"
            jsonl_a.write_text(
                "\n".join(
                    [
                        json.dumps({"id": "link.test.a1", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.a2", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.terms", "status": "excluded", "reason": "legal", "flags": [], "note": ""}),
                    ]
                )
                + "\n",
                encoding="utf-8",
            )

            # Unit B owns b1 (cardinal), b2 (left uncertain -> excluded), statute (statutory excluded)
            manifest_b = tmp / "manifest-b.json"
            manifest_b.write_text(
                json.dumps(
                    {
                        "unit": "unit-b",
                        "messages": [
                            {"id": "link.test.b1", "risk": "routine", "source_revision": revs["link.test.b1"]},
                            {"id": "link.test.b2", "risk": "consent", "source_revision": revs["link.test.b2"]},
                            {"id": "link.test.statute", "risk": "statutory", "source_revision": revs["link.test.statute"]},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            ftl_b = tmp / "unit-b.ftl"
            ftl_b.write_text(
                "link.test.b1 = { $count ->\n"
                "    [one] { $count } dispositivo vinculado\n"
                "    [many] { $count } dispositivos vinculados\n"
                "   *[other] { $count } dispositivos vinculados\n"
                "}\n",
                encoding="utf-8",
            )
            jsonl_b = tmp / "unit-b.jsonl"
            jsonl_b.write_text(
                "\n".join(
                    [
                        json.dumps({"id": "link.test.b1", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.b2", "status": "excluded", "reason": "uncertain", "flags": ["uncertain"], "note": "confirm details wording"}),
                        json.dumps({"id": "link.test.statute", "status": "excluded", "reason": "statutory", "flags": [], "note": ""}),
                    ]
                )
                + "\n",
                encoding="utf-8",
            )

            original_tip = run(["git", "rev-parse", "main"], cwd=remote).stdout
            sentinel = clone_a / "untracked-sentinel"
            sentinel.touch()
            common = ["--compiler", str(self.released_compiler), "--locale", "es-419"]
            for verb in ("verify", "apply", "land"):
                if verb == "land":
                    args = ["--repo", str(clone_a), "--entry",
                            f"i18n/catalog:{manifest_a}:{ftl_a}:{jsonl_a}:unit-a",
                            "--message", "translation"]
                else:
                    args = ["--catalog", str(clone_a / "i18n/catalog"), "--manifest", str(manifest_a),
                            "--ftl", str(ftl_a), "--drafts-jsonl", str(jsonl_a), "--shard", "unit-a"]
                refused = run(["python3", str(LAND_DRAFTS), verb, *common, *args], check=False)
                self.assertNotEqual(refused.returncode, 0)
                self.assertIn("not a draft locale", refused.stderr)
                self.assertEqual(run(["git", "status", "--porcelain"], cwd=clone_a).stdout.strip(),
                                 "?? untracked-sentinel")
                self.assertEqual(run(["git", "rev-parse", "main"], cwd=remote).stdout, original_tip)
            sentinel.unlink()

            # Verify Unit A with targets + production byte-identity check
            v_res = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--catalog",
                    str(clone_a / "i18n/catalog"),
                    "--manifest",
                    str(manifest_a),
                    "--ftl",
                    str(ftl_a),
                    "--drafts-jsonl",
                    str(jsonl_a),
                    "--shard",
                    "unit-a",
                    "--check-targets",
                    "esm,rust",
                ]
            )
            v_json = json.loads(v_res.stdout)
            self.assertTrue(v_json["production_byte_identical"])
            self.assertEqual(v_json["drafted"], 2)
            self.assertEqual(v_json["excluded_by_reason"], {"legal": 1})

            # Unit A lands first onto main
            run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "land",
                    "--repo",
                    str(clone_a),
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--entry",
                    f"i18n/catalog:{manifest_a}:{ftl_a}:{jsonl_a}:unit-a",
                    "--message",
                    "i18n: land es-419 draft unit-a",
                ]
            )

            # Unit B (whose clone is still at the old commit) lands on top without conflict
            run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "land",
                    "--repo",
                    str(clone_b),
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--entry",
                    f"i18n/catalog:{manifest_b}:{ftl_b}:{jsonl_b}:unit-b",
                    "--message",
                    "i18n: land es-419 draft unit-b",
                ]
            )

            # Inspect merged main: BOTH shards present, BOTH acked, legal/statutory/uncertain absent
            run(["git", "pull", "--ff-only", "origin", "main"], cwd=seed)
            self.assertTrue((seed / "i18n/catalog/translations/es-419/unit-a.ftl").is_file())
            self.assertTrue((seed / "i18n/catalog/translations/es-419/unit-b.ftl").is_file())
            status_proc = run(
                [
                    str(self.compiler),
                    "status",
                    str(seed / "i18n/catalog"),
                    "--locale",
                    "es-419",
                    "--json",
                ]
            )
            st = json.loads(status_proc.stdout)
            self.assertEqual(st["fresh"], ["link.test.a1", "link.test.a2", "link.test.b1"])
            self.assertEqual(st["stale"], [])
            self.assertEqual(st["excluded_restricted"], ["link.test.statute", "link.test.terms"])
            self.assertEqual(st["missing"], ["link.test.b2"])

            # Another session edits English for link.test.a1 and runs lock WITHOUT --acknowledge es-419
            src_path = seed / "i18n/catalog/source/en-US.ftl"
            src_path.write_text(
                src_path.read_text(encoding="utf-8").replace(
                    "link.test.a1 = open solstone on your phone",
                    "link.test.a1 = open solstone on your mobile device",
                ),
                encoding="utf-8",
            )
            run([str(self.compiler), "lock", str(seed / "i18n/catalog")])
            new_lock = json.loads((seed / "i18n/catalog/source-lock.json").read_text(encoding="utf-8"))
            new_a1_rev = next(m["source"] for m in new_lock["messages"] if m["id"] == "link.test.a1")
            meta_a1 = seed / "i18n/catalog/meta/link.test.a1.json"
            m_obj = json.loads(meta_a1.read_text(encoding="utf-8"))
            m_obj["source_revision"] = new_a1_rev
            meta_a1.write_text(json.dumps(m_obj, indent=2) + "\n", encoding="utf-8")

            # Production compile STILL succeeds
            run([str(self.compiler), "compile", str(seed / "i18n/catalog"), "--channel", "production"])

            # Strict development compile FAILS with stale on link.test.a1
            stale_proc = run(
                [str(self.compiler), "compile", str(seed / "i18n/catalog"), "--channel", "development", "--locale", "es-419"],
                check=False,
            )
            self.assertNotEqual(stale_proc.returncode, 0)
            self.assertIn("link.test.a1:es-419:stale", stale_proc.stderr)

            # status --json reports link.test.a1 stale and the other two fresh
            st2_proc = run(
                [str(self.compiler), "status", str(seed / "i18n/catalog"), "--locale", "es-419", "--json"],
                check=False,
            )
            self.assertEqual(st2_proc.returncode, 1)
            st2 = json.loads(st2_proc.stdout)
            self.assertEqual(st2["stale"], ["link.test.a1"])
            self.assertEqual(st2["fresh"], ["link.test.a2", "link.test.b1"])

    def test_verify_rejects_english_fill_on_excluded_and_broken_fixed_term(self) -> None:
        with tempfile.TemporaryDirectory(prefix="test-land-reject-") as tmp_str:
            tmp = Path(tmp_str)
            _, seed, revs = init_sample_repo(self.compiler, tmp)

            manifest = tmp / "manifest.json"
            manifest.write_text(
                json.dumps(
                    {
                        "unit": "bad-unit",
                        "messages": [
                            {"id": "link.test.a1", "risk": "routine", "source_revision": revs["link.test.a1"]},
                            {"id": "link.test.terms", "risk": "legal", "source_revision": revs["link.test.terms"]},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            # 1. Rejects excluded legal message stuffed into FTL
            ftl_bad = tmp / "bad.ftl"
            ftl_bad.write_text(
                "link.test.a1 = abre solstone en tu teléfono\n"
                "link.test.terms = terms of service stay english\n",
                encoding="utf-8",
            )
            jsonl = tmp / "bad.jsonl"
            jsonl.write_text(
                json.dumps({"id": "link.test.a1", "status": "drafted", "reason": None, "flags": [], "note": ""})
                + "\n"
                + json.dumps({"id": "link.test.terms", "status": "excluded", "reason": "legal", "flags": [], "note": ""})
                + "\n",
                encoding="utf-8",
            )
            proc1 = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--catalog",
                    str(seed / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(ftl_bad),
                    "--drafts-jsonl",
                    str(jsonl),
                ],
                check=False,
            )
            self.assertNotEqual(proc1.returncode, 0)
            self.assertIn("present in candidate FTL", proc1.stderr)

            # 2. Rejects fixed-term casing break (Solstone instead of solstone)
            ftl_case = tmp / "case.ftl"
            ftl_case.write_text("link.test.a1 = abre Solstone en tu teléfono\n", encoding="utf-8")
            proc2 = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--catalog",
                    str(seed / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(ftl_case),
                    "--drafts-jsonl",
                    str(jsonl),
                ],
                check=False,
            )
            self.assertNotEqual(proc2.returncode, 0)
            self.assertIn("changed casing", proc2.stderr)

            # 3. Rejects missing --locale (no implicit es-419 default)
            proc3 = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--catalog",
                    str(seed / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(ftl_case),
                    "--drafts-jsonl",
                    str(jsonl),
                ],
                check=False,
            )
            self.assertNotEqual(proc3.returncode, 0)
            self.assertIn("--locale", proc3.stderr)

            # 4. Rejects retired IDs (missing meta) even when --allow-drifted-source is set
            ftl_valid = tmp / "valid.ftl"
            ftl_valid.write_text("link.test.a1 = abre solstone en tu teléfono\n", encoding="utf-8")
            (seed / "i18n/catalog/meta/link.test.a1.json").unlink()
            proc4 = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "es-419",
                    "--catalog",
                    str(seed / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(ftl_valid),
                    "--drafts-jsonl",
                    str(jsonl),
                    "--allow-drifted-source",
                ],
                check=False,
            )
            self.assertNotEqual(proc4.returncode, 0)
            self.assertIn("retired since manifest freeze", proc4.stderr)

    def test_partial_draft_cannot_replace_existing_translations(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            _, seed, revs = init_sample_repo(self.compiler, tmp)
            cat = seed / "i18n/catalog"
            lock = cat / "source-lock.json"
            manifest, ftl, rows = tmp / "manifest", tmp / "draft.ftl", tmp / "rows"
            common = ["--compiler", str(self.compiler), "--locale", "es-419"]
            inputs = ["--catalog", str(cat), "--manifest", str(manifest),
                      "--ftl", str(ftl), "--drafts-jsonl", str(rows)]
            first = "link.test.a1 = abre solstone en tu teléfono\n"
            second = "link.test.a2 = mantén tu diario privado\n"

            def draft(*ids: str) -> None:
                manifest.write_text(json.dumps({"messages": [
                    {"id": mid, "source_revision": revs[mid]} for mid in ids
                ]}))
                rows.write_text("".join(json.dumps({"id": mid, "status": "drafted"}) + "\n"
                                        for mid in ids))

            dest = cat / "translations/es-419.ftl"
            dest.write_text(second)
            before = lock.read_bytes()
            draft("link.test.a1")
            ftl.write_text(first)
            for command in ("verify", "apply"):
                result = run(["python3", str(LAND_DRAFTS), command, *common, *inputs,
                              "--allow-drifted-source"], check=False)
                self.assertNotEqual(result.returncode, 0, command)
                self.assertIn("link.test.a2", result.stderr)
                self.assertIn(dest.name, result.stderr)
                self.assertEqual(dest.read_text(), second)
                self.assertEqual(lock.read_bytes(), before)

            draft("link.test.a1", "link.test.a2")
            ftl.write_text(first + "\n" + second)
            result = run(["python3", str(LAND_DRAFTS), "apply", *common, *inputs])
            self.assertEqual(json.loads(result.stdout)["fresh_verified"], 2)
            self.assertEqual(dest.read_text(), ftl.read_text())

    def test_land_checks_fetched_shard_even_for_empty_draft(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            remote, seed, _ = init_sample_repo(self.compiler, tmp)
            clone = tmp / "clone"
            run(["git", "clone", str(remote), str(clone)])
            run(["git", "config", "user.name", "Unit"], cwd=clone)
            run(["git", "config", "user.email", "unit@example.invalid"], cwd=clone)
            rel = "i18n/catalog/translations/es-419/unit.ftl"
            dest = seed / rel
            dest.parent.mkdir()
            dest.write_text("link.test.a2 = mantén tu diario privado\n")
            run([str(self.compiler), "lock", str(seed / "i18n/catalog"),
                 "--acknowledge", "es-419", "--id", "link.test.a2"])
            run(["git", "add", "i18n"], cwd=seed)
            run(["git", "commit", "-m", "Add translation"], cwd=seed)
            run(["git", "push", "origin", "main"], cwd=seed)
            tip = run(["git", "rev-parse", "HEAD"], cwd=seed).stdout

            manifest, ftl, rows = tmp / "manifest", tmp / "draft.ftl", tmp / "rows"
            manifest.write_text(json.dumps({"messages": [{"id": "link.test.a2"}]}))
            rows.write_text(json.dumps({"id": "link.test.a2", "status": "excluded",
                                        "reason": "uncertain", "note": "needs review"}))
            ftl.touch()
            result = run(["python3", str(LAND_DRAFTS), "land", "--repo", str(clone),
                          "--compiler", str(self.compiler), "--locale", "es-419",
                          "--entry", f"i18n/catalog:{manifest}:{ftl}:{rows}:unit",
                          "--message", "Replace unit"], check=False)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("link.test.a2", result.stderr)
            self.assertIn("unit.ftl", result.stderr)
            self.assertEqual(run(["git", "rev-parse", "main"], cwd=remote).stdout, tip)
            self.assertEqual(run(["git", "rev-parse", "HEAD"], cwd=clone).stdout, tip)
            self.assertEqual(run(["git", "status", "--porcelain"], cwd=clone).stdout, "")

    def test_parallel_push_race_retries_and_preserves_all_shards(self) -> None:
        from concurrent.futures import ThreadPoolExecutor

        with tempfile.TemporaryDirectory(prefix="test-land-race-") as tmp_str:
            tmp = Path(tmp_str)
            remote, seed, revs = init_sample_repo(self.compiler, tmp)

            units = [
                ("s1", "link.test.a1", "routine", "link.test.a1 = abre solstone en tu teléfono\n"),
                ("s2", "link.test.a2", "routine", "link.test.a2 = mantén tu diario privado\n"),
                (
                    "s3",
                    "link.test.b1",
                    "routine",
                    "link.test.b1 = { $count ->\n    [one] { $count } dispositivo vinculado\n    [many] { $count } dispositivos vinculados\n   *[other] { $count } dispositivos vinculados\n}\n",
                ),
                ("s4", "link.test.b2", "consent", "link.test.b2 = visita solstone.me para detalles\n"),
            ]

            def launch(spec: tuple[str, str, str, str]) -> dict:
                shard, mid, risk, ftl_body = spec
                clone = tmp / f"clone-{shard}"
                run(["git", "clone", str(remote), str(clone)])
                run(["git", "config", "user.name", shard], cwd=clone)
                run(["git", "config", "user.email", f"{shard}@example.invalid"], cwd=clone)
                manifest = tmp / f"m-{shard}.json"
                manifest.write_text(
                    json.dumps(
                        {"unit": shard, "messages": [{"id": mid, "risk": risk, "source_revision": revs[mid]}]}
                    ),
                    encoding="utf-8",
                )
                ftl = tmp / f"{shard}.ftl"
                ftl.write_text(ftl_body, encoding="utf-8")
                jsonl = tmp / f"{shard}.jsonl"
                jsonl.write_text(
                    json.dumps({"id": mid, "status": "drafted", "reason": None, "flags": [], "note": ""}) + "\n",
                    encoding="utf-8",
                )
                proc = run(
                    [
                        "python3",
                        str(LAND_DRAFTS),
                        "land",
                        "--repo",
                        str(clone),
                        "--compiler",
                        str(self.compiler),
                        "--locale",
                        "es-419",
                        "--entry",
                        f"i18n/catalog:{manifest}:{ftl}:{jsonl}:{shard}",
                        "--message",
                        f"i18n: land es-419 {shard}",
                    ]
                )
                return json.loads(proc.stdout)

            with ThreadPoolExecutor(max_workers=4) as pool:
                outcomes = list(pool.map(launch, units))

            self.assertEqual(len(outcomes), 4)
            for out in outcomes:
                self.assertEqual(out["status"], "pushed")

            run(["git", "pull", "--ff-only", "origin", "main"], cwd=seed)
            for shard, _, _, _ in units:
                self.assertTrue((seed / f"i18n/catalog/translations/es-419/{shard}.ftl").is_file())
            st = json.loads(
                run(
                    [str(self.compiler), "status", str(seed / "i18n/catalog"), "--locale", "es-419", "--json"]
                ).stdout
            )
            self.assertEqual(
                st["fresh"],
                ["link.test.a1", "link.test.a2", "link.test.b1", "link.test.b2"],
            )
            self.assertEqual(st["stale"], [])
            self.assertEqual(st["excluded_restricted"], ["link.test.statute", "link.test.terms"])

    def test_parallel_multi_locale_push_race_and_scoped_verify_over_en_xa_bundle(self) -> None:
        from concurrent.futures import ThreadPoolExecutor

        with tempfile.TemporaryDirectory(prefix="test-land-multilocale-") as tmp_str:
            tmp = Path(tmp_str)
            remote, seed, revs = init_sample_repo(self.compiler, tmp)

            # Land de (sharded x2), it (sharded x2), and te (single file) simultaneously into the same catalog
            jobs = [
                (
                    "de",
                    "s1",
                    "link.test.a1",
                    "routine",
                    "link.test.a1 = öffne die solstone-App auf deinem Handy\n",
                ),
                (
                    "de",
                    "s2",
                    "link.test.b1",
                    "routine",
                    "link.test.b1 = { $count ->\n    [one] { $count } Gerät gekoppelt\n   *[other] { $count } Geräte gekoppelt\n}\n",
                ),
                (
                    "it",
                    "s1",
                    "link.test.a1",
                    "routine",
                    "link.test.a1 = apri solstone sul tuo telefono\n",
                ),
                (
                    "it",
                    "s2",
                    "link.test.b1",
                    "routine",
                    "link.test.b1 = { $count ->\n    [one] { $count } dispositivo associato\n    [many] { $count } dispositivi associati\n   *[other] { $count } dispositivi associati\n}\n",
                ),
                (
                    "te",
                    None,
                    "link.test.a1",
                    "routine",
                    "link.test.a1 = మీ ఫోన్‌లో solstoneను తెరవండి\n",
                ),
            ]

            def launch(spec: tuple[str, str | None, str, str, str]) -> dict:
                locale, shard, mid, risk, ftl_body = spec
                tag = f"{locale}-{shard or 'single'}"
                clone = tmp / f"clone-{tag}"
                run(["git", "clone", str(remote), str(clone)])
                run(["git", "config", "user.name", tag], cwd=clone)
                run(["git", "config", "user.email", f"{tag}@example.invalid"], cwd=clone)
                manifest = tmp / f"m-{tag}.json"
                manifest.write_text(
                    json.dumps(
                        {"unit": tag, "messages": [{"id": mid, "risk": risk, "source_revision": revs[mid]}]}
                    ),
                    encoding="utf-8",
                )
                ftl = tmp / f"{tag}.ftl"
                ftl.write_text(ftl_body, encoding="utf-8")
                jsonl = tmp / f"{tag}.jsonl"
                jsonl.write_text(
                    json.dumps({"id": mid, "status": "drafted", "reason": None, "flags": [], "note": ""}) + "\n",
                    encoding="utf-8",
                )
                entry = f"i18n/catalog:{manifest}:{ftl}:{jsonl}" + (f":{shard}" if shard else "")
                proc = run(
                    [
                        "python3",
                        str(LAND_DRAFTS),
                        "land",
                        "--repo",
                        str(clone),
                        "--compiler",
                        str(self.compiler),
                        "--locale",
                        locale,
                        "--entry",
                        entry,
                        "--message",
                        f"i18n({locale}): land {tag}",
                    ]
                )
                return json.loads(proc.stdout)

            with ThreadPoolExecutor(max_workers=5) as pool:
                outcomes = list(pool.map(launch, jobs))

            self.assertEqual(len(outcomes), 5)
            for out in outcomes:
                self.assertEqual(out["status"], "pushed")

            run(["git", "pull", "--ff-only", "origin", "main"], cwd=seed)
            self.assertTrue((seed / "i18n/catalog/translations/de/s1.ftl").is_file())
            self.assertTrue((seed / "i18n/catalog/translations/de/s2.ftl").is_file())
            self.assertTrue((seed / "i18n/catalog/translations/it/s1.ftl").is_file())
            self.assertTrue((seed / "i18n/catalog/translations/it/s2.ftl").is_file())
            self.assertTrue((seed / "i18n/catalog/translations/te.ftl").is_file())

            for locale, expected_fresh in [
                ("de", ["link.test.a1", "link.test.b1"]),
                ("it", ["link.test.a1", "link.test.b1"]),
                ("te", ["link.test.a1"]),
            ]:
                st = json.loads(
                    run(
                        [str(self.compiler), "status", str(seed / "i18n/catalog"), "--locale", locale, "--json"]
                    ).stdout
                )
                self.assertEqual(st["fresh"], expected_fresh, locale)
                self.assertEqual(st["stale"], [], locale)

            # Verify --check-targets passes on a bundle containing en-XA (journal-window) without en-XA.ftl
            en_xa_cat = tmp / "en-xa-cat"
            (en_xa_cat / "source").mkdir(parents=True)
            (en_xa_cat / "meta").mkdir(parents=True)
            (en_xa_cat / "translations").mkdir(parents=True)
            (en_xa_cat / "catalog.json").write_text(
                json.dumps({"catalog_version": 1, "label": "en-XA test", "history": False, "source_locale": "en-US"}) + "\n",
                encoding="utf-8",
            )
            (en_xa_cat / "source/en-US.ftl").write_text(
                "journal.window.test.hello = open solstone\n",
                encoding="utf-8",
            )
            (en_xa_cat / "meta/journal.window.test.hello.json").write_text(
                json.dumps(
                    {
                        "description": "test",
                        "context": "test",
                        "surfaces": ["journal-window"],
                        "bundles": ["journal-window"],
                        "arguments": [],
                        "format_intent": "text",
                        "max_length": 60,
                        "source_revision": "0" * 64,
                        "risk": "routine",
                        "auto_merge": True,
                    }
                )
                + "\n",
                encoding="utf-8",
            )
            run([str(self.compiler), "lock", str(en_xa_cat)])
            rev = json.loads((en_xa_cat / "source-lock.json").read_text(encoding="utf-8"))["messages"][0]["source"]
            m_path = en_xa_cat / "meta/journal.window.test.hello.json"
            m_data = json.loads(m_path.read_text(encoding="utf-8"))
            m_data["source_revision"] = rev
            m_path.write_text(json.dumps(m_data, indent=2) + "\n", encoding="utf-8")
            run([str(self.compiler), "history", str(en_xa_cat)])
            cfg = json.loads((en_xa_cat / "catalog.json").read_text(encoding="utf-8"))
            cfg["history"] = True
            (en_xa_cat / "catalog.json").write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")

            m_enxa = tmp / "m-enxa.json"
            m_enxa.write_text(
                json.dumps({"unit": "w1", "messages": [{"id": "journal.window.test.hello", "risk": "routine", "source_revision": rev}]}),
                encoding="utf-8",
            )
            ftl_enxa = tmp / "w1.ftl"
            ftl_enxa.write_text("journal.window.test.hello = öffne solstone\n", encoding="utf-8")
            jsonl_enxa = tmp / "w1.jsonl"
            jsonl_enxa.write_text(
                json.dumps({"id": "journal.window.test.hello", "status": "drafted", "reason": None, "flags": [], "note": ""}) + "\n",
                encoding="utf-8",
            )
            v_enxa = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "de",
                    "--catalog",
                    str(en_xa_cat),
                    "--manifest",
                    str(m_enxa),
                    "--ftl",
                    str(ftl_enxa),
                    "--drafts-jsonl",
                    str(jsonl_enxa),
                    "--shard",
                    "w1",
                    "--check-targets",
                    "rust,classic",
                ]
            )
            self.assertTrue(json.loads(v_enxa.stdout)["production_byte_identical"])

    def test_fixed_terms_allow_sentence_final_period_and_catch_casing(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location("land_drafts", LAND_DRAFTS)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        terms = list(mod.DEFAULT_FIXED_TERMS)

        # Manifest fixed_terms takes effect when --fixed-terms is omitted
        parser = mod.build_parser()
        parsed = parser.parse_args(
            [
                "verify",
                "--compiler",
                "/bin/true",
                "--locale",
                "de",
                "--catalog",
                "/tmp/c",
                "--manifest",
                "/tmp/m",
                "--ftl",
                "/tmp/f",
                "--drafts-jsonl",
                "/tmp/j",
            ]
        )
        self.assertEqual(mod.resolve_fixed_terms(parsed, {"fixed_terms": ["custom-mark"]}), ["custom-mark"])

        self.assertEqual(
            mod.check_fixed_terms(
                {
                    "a": "a = open with the solstone app.",
                    "b": "b = open in sol pbc's apps.",
                    "c": "c = visit solstone.app/install",
                    "d": "d = open the solstone app",
                    "e": "e = open solstone on your phone",
                    "f": "f = activity summary",
                    "g": "g = in writing: [1]solstone[/1] is always lowercase; never Solstone or SOLSTONE.",
                },
                {
                    "a": "a = abre con la app de solstone.",
                    "b": "b = se abre en las apps de sol pbc.",
                    "c": "c = visita solstone.app/install",
                    "d": "d = öffne die solstone-App",
                    "e": "e = మీ ఫోన్‌లో solstoneను తెరవండి",
                    "f": "f = riepilogo delle attività",
                    "g": "g = schriftlich: [1]solstone[/1] ist immer kleingeschrieben; nie Solstone oder SOLSTONE.",
                },
                terms,
            ),
            [],
        )
        violations = mod.check_fixed_terms(
            {
                "a": "a = open with the solstone app.",
                "b": "b = open the solstone app",
                "c": "c = open solstone on your phone",
            },
            {
                "a": "a = abre con la app de Solstone.",
                "b": "b = öffne die Solstone-App",
                "c": "c = మీ ఫోన్‌లో Solstoneను తెరవండి",
            },
            terms,
        )
        self.assertEqual(len(violations), 3)
        for v in violations:
            self.assertIn("changed casing", v)

    def test_thai_no_spaces_fixed_terms_placeholders_and_other_plural(self) -> None:
        import importlib.util

        spec = importlib.util.spec_from_file_location("land_drafts", LAND_DRAFTS)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        terms = list(mod.DEFAULT_FIXED_TERMS) + ["custom-mark"]

        # Spaceless Thai around fixed marks, bracket tags, and placeholders passes.
        self.assertEqual(
            mod.check_fixed_terms(
                {
                    "a": "a = open solstone on your phone",
                    "b": "b = made by sol pbc for you",
                    "c": "c = visit solstone.me for details",
                    "d": "d = share with vit today",
                    "e": "e = open solstone { $version } now",
                    "f": "f = in writing: [1]solstone[/1] is lowercase.",
                    "g": "g = ask custom-mark for help",
                },
                {
                    "a": "a = เปิดsolstoneบนโทรศัพท์ของคุณ",
                    "b": "b = สร้างโดยsol pbcเพื่อคุณ",
                    "c": "c = เยี่ยมชมsolstone.meเพื่อดูรายละเอียด",
                    "d": "d = แชร์ด้วยvitวันนี้",
                    "e": "e = เปิดsolstone{ $version }ตอนนี้",
                    "f": "f = ในงานเขียน:[1]solstone[/1]เป็นตัวพิมพ์เล็กเสมอ",
                    "g": "g = ถามcustom-markเพื่อขอความช่วยเหลือ",
                },
                terms,
            ),
            [],
        )

        # Wrong casing or domain-only substitution in spaceless Thai is caught.
        bad_th = mod.check_fixed_terms(
            {
                "a": "a = open solstone on your phone",
                "b": "b = made by sol pbc for you",
                "c": "c = share with vit today",
                "d": "d = open solstone on your phone",
            },
            {
                "a": "a = เปิดSolstoneบนโทรศัพท์ของคุณ",
                "b": "b = สร้างโดยSol pbcเพื่อคุณ",
                "c": "c = แชร์ด้วยVitวันนี้",
                "d": "d = เปิดsolstone.appบนโทรศัพท์ของคุณ",
            },
            terms,
        )
        self.assertEqual(len(bad_th), 4, bad_th)
        self.assertIn("changed casing", bad_th[0])
        self.assertIn("changed casing", bad_th[1])
        self.assertIn("changed casing", bad_th[2])
        self.assertIn("missing in draft", bad_th[3])

        # End-to-end verify + land with spaceless Thai placeholders and `other`-only cardinal.
        with tempfile.TemporaryDirectory(prefix="test-land-thai-") as tmp_str:
            tmp = Path(tmp_str)
            remote, seed, revs = init_sample_repo(self.compiler, tmp)
            clone = tmp / "clone-th"
            run(["git", "clone", str(remote), str(clone)])
            run(["git", "config", "user.name", "Unit"], cwd=clone)
            run(["git", "config", "user.email", "unit@example.invalid"], cwd=clone)

            manifest = tmp / "manifest-th.json"
            manifest.write_text(
                json.dumps(
                    {
                        "unit": "th-unit",
                        "messages": [
                            {"id": "link.test.a1", "risk": "routine", "source_revision": revs["link.test.a1"]},
                            {"id": "link.test.b1", "risk": "routine", "source_revision": revs["link.test.b1"]},
                            {"id": "link.test.b2", "risk": "consent", "source_revision": revs["link.test.b2"]},
                            {"id": "link.test.terms", "risk": "legal", "source_revision": revs["link.test.terms"]},
                        ],
                    }
                ),
                encoding="utf-8",
            )
            jsonl = tmp / "th.jsonl"
            jsonl.write_text(
                "\n".join(
                    [
                        json.dumps({"id": "link.test.a1", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.b1", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.b2", "status": "drafted", "reason": None, "flags": [], "note": ""}),
                        json.dumps({"id": "link.test.terms", "status": "excluded", "reason": "legal", "flags": [], "note": ""}),
                    ]
                )
                + "\n",
                encoding="utf-8",
            )

            # Reject `[one]` branch on Thai cardinal.
            bad_plural_ftl = tmp / "th-bad-plural.ftl"
            bad_plural_ftl.write_text(
                "link.test.a1 = เปิดsolstoneบนโทรศัพท์\n"
                "link.test.b1 = { $count ->\n"
                "    [one] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n"
                "   *[other] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n"
                "}\n"
                "link.test.b2 = ดูรายละเอียดที่solstone.meได้เลย\n",
                encoding="utf-8",
            )
            proc_bad_plural = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "th",
                    "--catalog",
                    str(clone / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(bad_plural_ftl),
                    "--drafts-jsonl",
                    str(jsonl),
                ],
                check=False,
            )
            self.assertNotEqual(proc_bad_plural.returncode, 0)
            self.assertIn("cardinal-branch-unreachable", proc_bad_plural.stderr)

            # Reject extra/unknown placeholder adjacent to Thai text.
            bad_ph_ftl = tmp / "th-bad-ph.ftl"
            bad_ph_ftl.write_text(
                "link.test.a1 = เปิดsolstoneบนโทรศัพท์{ $extra }\n"
                "link.test.b1 = { $count ->\n"
                "   *[other] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n"
                "}\n"
                "link.test.b2 = ดูรายละเอียดที่solstone.meได้เลย\n",
                encoding="utf-8",
            )
            proc_bad_ph = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "th",
                    "--catalog",
                    str(clone / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(bad_ph_ftl),
                    "--drafts-jsonl",
                    str(jsonl),
                ],
                check=False,
            )
            self.assertNotEqual(proc_bad_ph.returncode, 0)
            self.assertIn("argument-parity", proc_bad_ph.stderr)

            # Valid spaceless Thai verifies across all targets and lands cleanly.
            good_ftl = tmp / "th-good.ftl"
            good_ftl.write_text(
                "link.test.a1 = เปิดsolstoneบนโทรศัพท์\n"
                "link.test.b1 = { $count ->\n"
                "   *[other] เชื่อมต่อแล้ว{ $count }อุปกรณ์\n"
                "}\n"
                "link.test.b2 = ดูรายละเอียดที่solstone.meได้เลย\n",
                encoding="utf-8",
            )
            v_res = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "verify",
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "th",
                    "--catalog",
                    str(clone / "i18n/catalog"),
                    "--manifest",
                    str(manifest),
                    "--ftl",
                    str(good_ftl),
                    "--drafts-jsonl",
                    str(jsonl),
                    "--check-targets",
                    "esm,rust,classic,android,apple,gettext",
                ]
            )
            v_json = json.loads(v_res.stdout)
            self.assertTrue(v_json["production_byte_identical"])
            self.assertEqual(v_json["drafted"], 3)
            self.assertEqual(v_json["excluded_by_reason"], {"legal": 1})

            l_res = run(
                [
                    "python3",
                    str(LAND_DRAFTS),
                    "land",
                    "--repo",
                    str(clone),
                    "--compiler",
                    str(self.compiler),
                    "--locale",
                    "th",
                    "--entry",
                    f"i18n/catalog:{manifest}:{good_ftl}:{jsonl}",
                    "--message",
                    "i18n(th): land test thai draft",
                ]
            )
            self.assertEqual(json.loads(l_res.stdout)["status"], "pushed")
            run(["git", "pull", "--ff-only", "origin", "main"], cwd=seed)
            st = json.loads(
                run(
                    [str(self.compiler), "status", str(seed / "i18n/catalog"), "--locale", "th", "--json"]
                ).stdout
            )
            self.assertEqual(st["fresh"], ["link.test.a1", "link.test.b1", "link.test.b2"])
            self.assertEqual(st["stale"], [])


    def test_zh_hans_no_spaces_fixed_terms_and_placeholders(self) -> None:
        import importlib.util

        spec = importlib.util.spec_from_file_location("land_drafts", LAND_DRAFTS)
        mod = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(mod)
        terms = list(mod.DEFAULT_FIXED_TERMS)

        self.assertEqual(
            mod.check_fixed_terms(
                {
                    "a": "a = open solstone on your phone",
                    "b": "b = made by sol pbc for you",
                    "c": "c = visit solstone.me for details",
                    "d": "d = share with vit today",
                    "e": "e = open solstone { $version } now",
                    "f": "f = in writing: [1]solstone[/1] is lowercase.",
                },
                {
                    "a": "a = 打开solstone在手机上。",
                    "b": "b = 由sol pbc为你制作",
                    "c": "c = 访问solstone.me查看详情、",
                    "d": "d = 今天和vit分享",
                    "e": "e = 打开solstone{ $version }现在",
                    "f": "f = 书面：[1]solstone[/1]始终小写。",
                },
                terms,
            ),
            [],
        )

        bad = mod.check_fixed_terms(
            {
                "a": "a = open solstone on your phone",
                "b": "b = made by sol pbc for you",
                "c": "c = open solstone on your phone",
            },
            {
                "a": "a = 打开Solstone在手机上",
                "b": "b = 由Sol pbc为你制作",
                "c": "c = 打开solstone.app在手机上",
            },
            terms,
        )
        self.assertEqual(len(bad), 3, bad)
        self.assertIn("changed casing", bad[0])
        self.assertIn("changed casing", bad[1])
        self.assertIn("missing in draft", bad[2])


if __name__ == "__main__":
    unittest.main()
