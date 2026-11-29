# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""CLI runner for the reproducible Gemini-judged Experiences eval suite.

Subcommands:
- `calibrate`: run known-answer controls against pinned `gemini-3.8-flash` and write receipt.
- `materialize-synthetic`: generate the public multi-persona modern messy corpus (Dev + Held-Out).
- `run`: materialize isolated scratch copy of any journal, execute `solstone-core experiences detect --compose`
  through the transparent recording proxy, and capture exact prompts & outputs under `--private-root`.
- `grade`: verify calibration receipt, grade exact captured runs with Gemini Flash, and emit
  strictly content-free `scorecard.json` (private details stay 0600 inside `--private-root`).
- `compare`: render side-by-side before/after markdown & JSON deltas from two scorecards.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import json
import os
import shutil
import subprocess
import sys
import threading
from pathlib import Path
from typing import Any

from .controls import run_calibration, verify_calibration_receipt
from .gemini_judge import GeminiJudgeClient
from .holistic import (
    active_facets,
    aggregate_scorecard,
    audit_experience_deterministic,
    build_holistic_day_context,
    detect_structural_overlap_bugs,
    format_detected_experiences_for_judge,
    load_experiences_for_day,
    load_prev_day_extensions,
    prev_day_str,
)
from .proxy import RecordingProxy
from .rubric import (
    COMPOSITION_JUDGE_SCHEMA,
    DETECTION_JUDGE_SCHEMA,
    build_composition_judge_prompt,
    build_detection_judge_prompt,
    sha256_text,
)


def _assert_private_root_safe(private_root: Path) -> Path:
    if not private_root.is_absolute():
        raise RuntimeError(f"--private-root must be absolute: {private_root}")
    resolved = private_root.resolve()
    for parent in (resolved, *resolved.parents):
        if (parent / ".git").exists():
            raise RuntimeError(
                f"Refusing --private-root inside a git tree ({parent}): {resolved}"
            )
    os.makedirs(resolved, mode=0o700, exist_ok=True)
    os.chmod(resolved, 0o700)
    return resolved


_MEDIA_STUB_NAMES = frozenset(
    {"original.jpg", "original.jpeg", "original.png", "original.heic", "original.webp"}
)
_TEXT_EXTS = frozenset({".json", ".jsonl", ".md", ".txt"})


def _copy_contained_chronicle_day(src_day: Path, dst_day: Path) -> None:
    """Copy text/metadata chronicle files and media stubs for one day without symlinks."""
    if not src_day.is_dir():
        return
    for root, dirs, files in os.walk(src_day):
        rel = Path(root).relative_to(src_day)
        dst_dir = dst_day / rel
        dst_dir.mkdir(parents=True, exist_ok=True)
        for fname in files:
            src_f = Path(root) / fname
            dst_f = dst_dir / fname
            low = fname.lower()
            if low in _MEDIA_STUB_NAMES:
                dst_f.write_bytes(b"")
            elif Path(low).suffix in _TEXT_EXTS or low.startswith("tombstone"):
                shutil.copy2(src_f, dst_f)


def _copy_contained_entities(src_entities: Path, dst_entities: Path) -> None:
    """Copy entity metadata JSON files into scratch_journal without symlinks or binary blobs."""
    if not src_entities.is_dir():
        return
    for root, _dirs, files in os.walk(src_entities):
        rel = Path(root).relative_to(src_entities)
        dst_dir = dst_entities / rel
        dst_dir.mkdir(parents=True, exist_ok=True)
        for fname in files:
            low = fname.lower()
            if Path(low).suffix in _TEXT_EXTS:
                shutil.copy2(Path(root) / fname, dst_dir / fname)


def _is_safe_segment(name: object) -> bool:
    """Validate a single relative path component (matching accuracy.rs)."""
    return (
        isinstance(name, str)
        and bool(name)
        and name not in (".", "..")
        and not any(ch in name for ch in ("/", "\\", ":", "\x00"))
    )


def _is_contained_regular_file(path: Path, root: Path) -> bool:
    """Return True iff `path` is a non-symlink regular file strictly inside `root`."""
    try:
        if path.is_symlink() or not path.is_file():
            return False
        return path.resolve().is_relative_to(root.resolve())
    except OSError:
        return False


def _stage_location_accuracy_packs(source_journal: Path, scratch_dir: Path) -> None:
    """Stage installed read-only location accuracy packs without touching source locks.

    Copies `installed.json` and `.generation.json` as regular files into `scratch_dir`
    and symlinks only the verified immutable `.slpk` pack files strictly contained in
    `source_journal/cache/location/accuracy-assets/generations/<gen>/`. Copies
    `installed.json` last so a partial or invalid stage leaves no broken install record.
    """
    src_acc_root = source_journal / "cache" / "location" / "accuracy"
    src_inst = src_acc_root / "installed.json"
    if not _is_contained_regular_file(src_inst, src_acc_root):
        return
    dst_gen: Path | None = None
    try:
        inst_data = json.loads(src_inst.read_text(encoding="utf-8"))
        if not isinstance(inst_data, dict):
            return
        gen = inst_data.get("cache_generation")
        files = inst_data.get("files")
        if not _is_safe_segment(gen) or not isinstance(files, list) or not files:
            return
        src_gens_root = source_journal / "cache" / "location" / "accuracy-assets" / "generations"
        dst_gens_root = scratch_dir / "cache" / "location" / "accuracy-assets" / "generations"
        src_gen = src_gens_root / gen
        if src_gen.is_symlink() or not src_gen.is_dir():
            return
        if not src_gen.resolve().is_relative_to(src_gens_root.resolve()):
            return
        validated_files: list[str] = []
        seen_names: set[str] = set()
        for finfo in files:
            if not isinstance(finfo, dict):
                return
            fname = finfo.get("file")
            if not _is_safe_segment(fname):
                return
            if fname in seen_names:
                continue
            if not _is_contained_regular_file(src_gen / fname, src_gen):
                return
            seen_names.add(fname)
            validated_files.append(fname)
        if not validated_files:
            return
        dst_gen = dst_gens_root / gen
        dst_gen.mkdir(parents=True, exist_ok=True)
        if not dst_gen.resolve().is_relative_to(dst_gens_root.resolve()):
            shutil.rmtree(dst_gen, ignore_errors=True)
            return
        src_gmeta = src_gen / ".generation.json"
        if _is_contained_regular_file(src_gmeta, src_gen):
            shutil.copy2(src_gmeta, dst_gen / ".generation.json")
        for fname in validated_files:
            dst_file = dst_gen / fname
            if not dst_file.exists() and not dst_file.is_symlink():
                os.symlink((src_gen / fname).resolve(), dst_file)
        dst_inst = scratch_dir / "cache" / "location" / "accuracy" / "installed.json"
        dst_inst.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_inst, dst_inst)
    except (OSError, json.JSONDecodeError, ValueError):
        if dst_gen is not None and dst_gen.exists():
            shutil.rmtree(dst_gen, ignore_errors=True)


def materialize_scratch_journal(
    source_journal: Path,
    scratch_dir: Path,
    proxy_port: int,
    served_model_id: str,
    days: list[str] | None = None,
    served_context_window: int = 32768,
) -> Path:
    """Create an isolated writable scratch copy of `source_journal`.

    Copies only the evaluated days (+ previous day for cross-midnight context) of
    `chronicle/` text artifacts and `facets/*/activities/` without symlinks, plus
    `entities/` metadata, `places.json`, and read-only `.slpk` location accuracy
    pack symlinks (with all lockfiles kept strictly inside `scratch_dir`). Leaves
    `facets/*/experiences/` empty for clean detection and points
    `providers.local.endpoint_url` at the local recording proxy.
    """
    if scratch_dir.exists():
        shutil.rmtree(scratch_dir)
    os.makedirs(scratch_dir, mode=0o700, exist_ok=True)

    needed_days: set[str] | None = None
    if days:
        needed_days = set()
        for d in days:
            needed_days.add(d)
            pd = prev_day_str(d)
            if pd:
                needed_days.add(pd)

    # Copy entities metadata (no symlinks so Solstone's contained_path checks succeed)
    _copy_contained_entities(source_journal / "entities", scratch_dir / "entities")

    # Copy owner places metadata so DayBeside::read honors named & hidden places
    src_map_root = source_journal / "solstone" / "apps" / "map"
    src_places = src_map_root / "places.json"
    if _is_contained_regular_file(src_places, src_map_root):
        dst_places = scratch_dir / "solstone" / "apps" / "map" / "places.json"
        dst_places.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_places, dst_places)

    # Stage installed read-only location accuracy packs safely (locks stay in scratch_dir)
    _stage_location_accuracy_packs(source_journal, scratch_dir)

    # Copy chronicle metadata for needed days (or all days if unspecified)
    src_chron = source_journal / "chronicle"
    if src_chron.is_dir():
        for entry in sorted(src_chron.iterdir()):
            if not entry.is_dir():
                continue
            if needed_days is not None and entry.name not in needed_days:
                continue
            _copy_contained_chronicle_day(entry, scratch_dir / "chronicle" / entry.name)

    # Copy config/journal.json and override providers.local to route through recording proxy
    cfg_dir = scratch_dir / "config"
    cfg_dir.mkdir(parents=True, exist_ok=True)
    cfg: dict[str, Any] = {}
    src_cfg = source_journal / "config" / "journal.json"
    if src_cfg.is_file():
        cfg = json.loads(src_cfg.read_text(encoding="utf-8"))
    providers = dict(cfg.get("providers") or {})
    providers["active"] = {"provider": "local"}
    providers["local"] = {
        "endpoint_url": f"http://127.0.0.1:{proxy_port}",
        "served_model_id": served_model_id,
        "served_context_window": served_context_window,
    }
    cfg["providers"] = providers
    services = dict(cfg.get("services") or {})
    services.pop("confidential", None)
    cfg["services"] = services
    cfg_out = cfg_dir / "journal.json"
    cfg_out.write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")
    os.chmod(cfg_out, 0o600)

    # Copy active & muted facet declarations and needed day activities; start experiences/ empty
    src_facets = source_journal / "facets"
    dst_facets = scratch_dir / "facets"
    if src_facets.is_dir():
        for fdir in sorted(src_facets.iterdir()):
            if not fdir.is_dir():
                continue
            dst_f = dst_facets / fdir.name
            dst_f.mkdir(parents=True, exist_ok=True)
            fjson = fdir / "facet.json"
            if fjson.is_file():
                shutil.copy2(fjson, dst_f / "facet.json")
            acts_src = fdir / "activities"
            acts_dst = dst_f / "activities"
            acts_dst.mkdir(exist_ok=True)
            if acts_src.is_dir():
                for af in sorted(acts_src.glob("*.jsonl")):
                    if needed_days is not None and af.stem not in needed_days:
                        continue
                    shutil.copy2(af, acts_dst / af.name)
            (dst_f / "experiences").mkdir(exist_ok=True)

    return scratch_dir


def _cmd_calibrate(args: argparse.Namespace) -> int:
    client = GeminiJudgeClient(cap_usd=args.cap_usd)
    receipt = run_calibration(client, Path(args.out))
    print(
        json.dumps(
            {
                "qualified": receipt["qualified"],
                "method_sha256": receipt["method_sha256"],
                "detection": f"{receipt['detection']['passed']}/{receipt['detection']['total']}",
                "composition": f"{receipt['composition']['passed']}/{receipt['composition']['total']}",
                "est_total_cost_usd": receipt["est_total_cost_usd"],
                "out": str(args.out),
            },
            indent=2,
        )
    )
    return 0 if receipt["qualified"] else 1


def _cmd_materialize_synthetic(args: argparse.Namespace) -> int:
    from .fixtures.synthetic_modern import materialize_synthetic_modern

    manifest = materialize_synthetic_modern(Path(args.target), split=args.split)
    print(json.dumps(manifest, indent=2))
    return 0


def _cmd_run(args: argparse.Namespace) -> int:
    private_root = _assert_private_root_safe(Path(args.private_root))
    solstone_core = Path(args.solstone_core).resolve()
    talent_root = Path(args.talent_root).resolve() if args.talent_root else None

    targets: list[dict[str, Any]] = []
    if args.corpus_manifest:
        cm = json.loads(Path(args.corpus_manifest).read_text(encoding="utf-8"))
        for p in cm.get("personas") or []:
            if args.split != "all" and p.get("split") and p.get("split") != args.split:
                continue
            targets.append(
                {
                    "unit_id": str(p["id"]),
                    "source_journal": str(Path(p["journal_dir"]).resolve()),
                    "days": sorted(set(p["days"])),
                }
            )
    else:
        if not args.journal or not args.days:
            raise RuntimeError("Provide either --corpus-manifest or both --journal and --days")
        targets.append(
            {
                "unit_id": "primary",
                "source_journal": str(Path(args.journal).resolve()),
                "days": sorted(set(args.days)),
            }
        )

    if not targets:
        raise RuntimeError(f"No journal targets matched split={args.split}")

    capture_dir = private_root / "captures"
    proxy = RecordingProxy(args.endpoint, capture_dir)
    port = proxy.start()
    try:
        day_runs: list[dict[str, Any]] = []
        unit_records: list[dict[str, Any]] = []
        total_exps = 0

        for tgt in targets:
            uid = tgt["unit_id"]
            src_j = Path(tgt["source_journal"])
            scratch_j = private_root / (f"scratch_{uid}" if len(targets) > 1 else "scratch_journal")
            materialize_scratch_journal(
                source_journal=src_j,
                scratch_dir=scratch_j,
                proxy_port=port,
                served_model_id=args.model_id,
                days=tgt["days"],
            )
            unit_days = tgt["days"]
            unit_records.append(
                {
                    "unit_id": uid,
                    "source_journal": str(src_j),
                    "scratch_journal": str(scratch_j),
                    "days": unit_days,
                }
            )
            for day in unit_days:
                proxy.set_tag(f"{uid}_day_{day}")
                before_seq = len(proxy.records)
                cmd = [
                    str(solstone_core),
                    "experiences",
                    "detect",
                    "--day",
                    day,
                    "--compose",
                    "--journal",
                    str(scratch_j),
                    "--json",
                ]
                if talent_root is not None:
                    cmd.extend(["--talent-root", str(talent_root)])
                env = os.environ.copy()
                env["SOLSTONE_JOURNAL"] = str(scratch_j)
                proc = subprocess.run(
                    cmd,
                    capture_output=True,
                    text=True,
                    env=env,
                    timeout=args.day_timeout_s,
                    check=False,
                )
                after_seq = len(proxy.records)
                parsed_out: dict[str, Any] = {}
                if proc.returncode == 0 and proc.stdout.strip():
                    try:
                        parsed_out = json.loads(proc.stdout)
                    except Exception:
                        parsed_out = {"raw_stdout_len": len(proc.stdout)}
                day_runs.append(
                    {
                        "unit_id": uid,
                        "day": day,
                        "exit_code": proc.returncode,
                        "stderr_tail": proc.stderr[-500:] if proc.stderr else "",
                        "llm_calls": after_seq - before_seq,
                        "capture_indices": list(range(before_seq, after_seq)),
                        "cli_result": parsed_out,
                    }
                )
                if proc.returncode != 0:
                    print(
                        f"[warn] unit={uid} day={day} exit={proc.returncode} stderr={proc.stderr[-200:]}",
                        file=sys.stderr,
                    )
            days_set = set(unit_days)
            for d in unit_days:
                exps = load_experiences_for_day(scratch_j, d)
                pday = prev_day_str(d)
                if pday not in days_set:
                    seen = {str(e.get("id") or "") for e in exps}
                    for pe in load_prev_day_extensions(scratch_j, d):
                        if str(pe.get("id") or "") not in seen:
                            exps.append(pe)
                total_exps += len(exps)

        # Save run manifest inside private_root (0600)
        run_manifest = {
            "corpus": args.corpus,
            "split": args.split,
            "arm": args.arm,
            "units": unit_records,
            "days": [f"{r['unit_id']}:{r['day']}" if len(unit_records) > 1 else r["day"] for r in day_runs],
            "source_journal": unit_records[0]["source_journal"],
            "scratch_journal": unit_records[0]["scratch_journal"],
            "solstone_core": str(solstone_core),
            "talent_root": str(talent_root) if talent_root else None,
            "model_id": args.model_id,
            "proxy_records": proxy.records,
            "day_runs": day_runs,
        }
        manifest_path = private_root / "run_manifest.json"
        manifest_path.write_text(json.dumps(run_manifest, indent=2) + "\n", encoding="utf-8")
        os.chmod(manifest_path, 0o600)

        ok_days = sum(1 for r in day_runs if r["exit_code"] == 0)
        print(
            json.dumps(
                {
                    "corpus": args.corpus,
                    "split": args.split,
                    "arm": args.arm,
                    "units": len(unit_records),
                    "days_ok": f"{ok_days}/{len(day_runs)}",
                    "total_experiences": total_exps,
                    "llm_calls": len(proxy.records),
                    "manifest": str(manifest_path),
                },
                indent=2,
            )
        )
        return 0 if ok_days == len(day_runs) else 1
    finally:
        proxy.stop()


def _match_compose_capture(
    capture_dir: Path,
    proxy_records: list[dict[str, Any]],
    exp: dict[str, Any],
) -> tuple[str, str]:
    """Find the exact captured stage2_compose prompt text + SHA-256 for one Experience."""
    pf = str(exp.get("primary_facet") or "")
    acts = exp.get("activities") or []
    started = str(exp.get("started_at") or "").replace("T", " ")[:16]
    ended = str(exp.get("ended_at") or "").replace("T", " ")[:16]
    span_hint = f"Episode span: {started} to {ended} ({len(acts)} activities)" if started and ended else ""
    seg_hints: list[str] = []
    for m in exp.get("moments") or []:
        for sr in (m.get("segment_refs") or [])[:2]:
            seg_hints.append(str(sr))

    # Pass 1: exact Episode span + Primary facet match
    if span_hint:
        for rec in reversed(proxy_records):
            if rec.get("stage") != "stage2_compose":
                continue
            cap_path = capture_dir / str(rec.get("capture_file") or "")
            if not cap_path.is_file():
                continue
            cap = json.loads(cap_path.read_text(encoding="utf-8"))
            ptxt = str(cap.get("prompt_text") or "")
            if f"Primary facet: {pf}" in ptxt and span_hint in ptxt:
                marker = "## Episode Packet"
                idx = ptxt.find(marker)
                snippet = ptxt[idx:] if idx >= 0 else ptxt
                return snippet, str(cap.get("prompt_sha256") or sha256_text(ptxt))

    # Pass 2: Primary facet + activity count + segment hints
    for rec in reversed(proxy_records):
        if rec.get("stage") != "stage2_compose":
            continue
        cap_path = capture_dir / str(rec.get("capture_file") or "")
        if not cap_path.is_file():
            continue
        cap = json.loads(cap_path.read_text(encoding="utf-8"))
        ptxt = str(cap.get("prompt_text") or "")
        if f"Primary facet: {pf}" not in ptxt:
            continue
        if f"({len(acts)} activities)" not in ptxt and len(acts) > 0:
            continue
        if seg_hints and not any(sh in ptxt for sh in seg_hints):
            continue
        marker = "## Episode Packet"
        idx = ptxt.find(marker)
        snippet = ptxt[idx:] if idx >= 0 else ptxt
        return snippet, str(cap.get("prompt_sha256") or sha256_text(ptxt))

    # Pass 3: Primary facet + started timestamp prefix
    if started:
        for rec in reversed(proxy_records):
            if rec.get("stage") != "stage2_compose":
                continue
            cap_path = capture_dir / str(rec.get("capture_file") or "")
            if not cap_path.is_file():
                continue
            cap = json.loads(cap_path.read_text(encoding="utf-8"))
            ptxt = str(cap.get("prompt_text") or "")
            if f"Primary facet: {pf}" in ptxt and f"Episode span: {started}" in ptxt:
                marker = "## Episode Packet"
                idx = ptxt.find(marker)
                snippet = ptxt[idx:] if idx >= 0 else ptxt
                return snippet, str(cap.get("prompt_sha256") or sha256_text(ptxt))
    return "", ""


def _cmd_grade(args: argparse.Namespace) -> int:
    private_root = _assert_private_root_safe(Path(args.private_root))
    cal_meta = verify_calibration_receipt(Path(args.calibration))
    manifest = json.loads((private_root / "run_manifest.json").read_text(encoding="utf-8"))

    capture_dir = private_root / "captures"
    proxy_records: list[dict[str, Any]] = list(manifest.get("proxy_records") or [])

    client = GeminiJudgeClient(cap_usd=args.cap_usd)

    # Load or initialize prompt-hash grade cache inside private_root (0600)
    cache_path = private_root / "grade_cache.json"
    grade_cache: dict[str, dict[str, Any]] = {}
    if cache_path.is_file():
        grade_cache = json.loads(cache_path.read_text(encoding="utf-8"))
    cache_lock = threading.Lock()

    def call_cached(prompt: str, schema: dict[str, Any]) -> tuple[dict[str, Any], dict[str, Any]]:
        ph = sha256_text(prompt)
        with cache_lock:
            if ph in grade_cache:
                entry = grade_cache[ph]
                return entry["parsed"], entry["meta"]
        res = client.generate_json(prompt, schema)
        meta = {
            "model_requested": res.model_requested,
            "model_returned": res.model_returned,
            "thinking_mode": res.thinking_mode,
            "prompt_sha256": res.prompt_sha256,
            "finish_reason": res.finish_reason,
            "prompt_tokens": res.prompt_tokens,
            "candidates_tokens": res.candidates_tokens,
            "thoughts_tokens": res.thoughts_tokens,
            "total_tokens": res.total_tokens,
            "est_cost_usd": res.est_cost_usd,
            "latency_s": res.latency_s,
        }
        with cache_lock:
            grade_cache[ph] = {"parsed": res.parsed, "meta": meta}
        return res.parsed, meta

    # 1. Prepare all holistic day detection judge tasks + composition judge tasks
    day_jobs: list[dict[str, Any]] = []
    comp_jobs: list[dict[str, Any]] = []
    units = manifest.get("units") or [
        {
            "unit_id": "primary",
            "scratch_journal": manifest["scratch_journal"],
            "days": list(manifest["days"]),
        }
    ]

    day_counter = 0
    for unit in units:
        uid = str(unit["unit_id"])
        ujournal = Path(unit["scratch_journal"])
        udays: list[str] = list(unit["days"])
        udays_set = set(udays)
        unit_proxy_recs = [
            r for r in proxy_records if str(r.get("tag") or "").startswith(f"{uid}_day_")
        ] or proxy_records

        for day in udays:
            day_counter += 1
            day_ctx, day_stats = build_holistic_day_context(ujournal, day)
            exps = load_experiences_for_day(ujournal, day)
            pday = prev_day_str(day)
            prev_exts = load_prev_day_extensions(ujournal, day)
            if prev_exts and pday not in udays_set:
                seen_ids = {str(e.get("id") or "") for e in exps}
                for pe in prev_exts:
                    if str(pe.get("id") or "") not in seen_ids:
                        exps.append(pe)
                det_str = format_detected_experiences_for_judge(ujournal, exps)
            else:
                det_str = format_detected_experiences_for_judge(ujournal, exps)
                if prev_exts:
                    ext_str = format_detected_experiences_for_judge(ujournal, prev_exts)
                    det_str += (
                        "\n\n### Already covered by previous-day cross-midnight Experiences "
                        "(read-only context — do NOT score these in experience_verdicts, "
                        "and do NOT report their covered early-morning activities as missed):\n"
                        + ext_str
                    )
            prompt, prompt_sha = build_detection_judge_prompt(day_ctx, det_str)
            det_audits = [audit_experience_deterministic(e) for e in exps]
            structural = detect_structural_overlap_bugs(exps)
            day_jobs.append(
                {
                    "opaque_day_id": f"D{day_counter:02d}",
                    "unit_id": uid,
                    "day": day,
                    "prompt": prompt,
                    "prompt_sha": prompt_sha,
                    "day_stats": day_stats,
                    "exp_count": len(exps),
                    "single_act_count": sum(1 for a in det_audits if a["n_activities"] == 1),
                    "max_acts": max((a["n_activities"] for a in det_audits), default=0),
                    "max_span_hours": max((a["span_hours"] for a in det_audits), default=0.0),
                    "structural": structural,
                }
            )
            for exp_idx, (exp, det_a) in enumerate(zip(exps, det_audits)):
                if not det_a["composed"]:
                    continue
                comp_in, comp_in_sha = _match_compose_capture(capture_dir, unit_proxy_recs, exp)
                if not comp_in:
                    comp_in = format_detected_experiences_for_judge(ujournal, [exp])
                    comp_in_sha = sha256_text(comp_in)
                exp_out = {
                    "title": exp.get("title"),
                    "summary": exp.get("summary"),
                    "locations": exp.get("locations") or [],
                    "entity_refs": exp.get("entity_refs") or [],
                    "moments": exp.get("moments") or [],
                }
                cprompt, csha = build_composition_judge_prompt(
                    comp_in, comp_in_sha, json.dumps(exp_out, indent=2)
                )
                comp_jobs.append(
                    {
                        "opaque_case_id": f"D{day_counter:02d}_E{exp_idx + 1:02d}",
                        "unit_id": uid,
                        "day": day,
                        "exp_id": exp.get("id"),
                        "prompt": cprompt,
                        "prompt_sha": csha,
                        "compose_input_sha256": comp_in_sha,
                        "deterministic": det_a,
                    }
                )

    # Cap composed grading sample deterministically if --max-compose is set
    if args.max_compose and len(comp_jobs) > args.max_compose:
        step = len(comp_jobs) / args.max_compose
        comp_jobs = [comp_jobs[int(i * step)] for i in range(args.max_compose)]

    # 2. Execute Gemini judge calls concurrently (bounded workers)
    workers = max(1, min(args.workers, 8))
    day_results: list[dict[str, Any]] = []
    comp_results: list[dict[str, Any]] = []

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        day_futs = {
            pool.submit(call_cached, j["prompt"], DETECTION_JUDGE_SCHEMA): j for j in day_jobs
        }
        comp_futs = {
            pool.submit(call_cached, j["prompt"], COMPOSITION_JUDGE_SCHEMA): j for j in comp_jobs
        }
        for fut, job in day_futs.items():
            parsed, meta = fut.result()
            day_results.append({**{k: v for k, v in job.items() if k != "prompt"}, "judge_parsed": parsed, "judge_meta": meta})
        for fut, job in comp_futs.items():
            parsed, meta = fut.result()
            comp_results.append({**{k: v for k, v in job.items() if k != "prompt"}, "judge_parsed": parsed, "judge_meta": meta})

    day_results.sort(key=lambda x: x["opaque_day_id"])
    comp_results.sort(key=lambda x: x["opaque_case_id"])

    # Persist cache + full private graded details inside private_root (0600)
    cache_path.write_text(json.dumps(grade_cache, indent=2) + "\n", encoding="utf-8")
    os.chmod(cache_path, 0o600)
    full_details_path = private_root / "graded_details.json"
    full_details_path.write_text(
        json.dumps({"days": day_results, "compositions": comp_results}, indent=2) + "\n",
        encoding="utf-8",
    )
    os.chmod(full_details_path, 0o600)

    # Emit strictly content-free aggregate scorecard to --out
    scorecard = aggregate_scorecard(
        corpus_name=manifest["corpus"],
        split_name=manifest["split"],
        arm_label=manifest["arm"],
        day_results=day_results,
        comp_results=comp_results,
        calibration_meta=cal_meta,
        proxy_records=proxy_records,
    )
    # Include opaque per-day aggregate counts (zero text, zero real dates, zero names!)
    scorecard["per_day_opaque"] = [
        {
            "id": d["opaque_day_id"],
            "live_rows": d["day_stats"]["live_rows"],
            "storyless_rows": d["day_stats"]["storyless_rows"],
            "exp_count": d["exp_count"],
            "single_act_count": d["single_act_count"],
            "max_acts": d["max_acts"],
            "max_span_hours": d["max_span_hours"],
            "day_overall_score": d["judge_parsed"].get("day_overall_score"),
            "valid_exps": sum(
                1
                for ev in (d["judge_parsed"].get("experience_verdicts") or [])
                if ev.get("verdict") == "valid_experience"
            ),
            "missed_major": sum(
                1
                for ms in (d["judge_parsed"].get("missed_experiences") or [])
                if ms.get("severity") == "major"
            ),
            "structural": d["structural"],
        }
        for d in day_results
    ]

    out_path = Path(args.out)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(scorecard, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(scorecard, indent=2))
    return 0


def _cmd_compare(args: argparse.Namespace) -> int:
    base = json.loads(Path(args.baseline).read_text(encoding="utf-8"))
    tuned = json.loads(Path(args.tuned).read_text(encoding="utf-8"))
    bd, td = base["detection"], tuned["detection"]
    bc, tc = base["composition"], tuned["composition"]

    rows = [
        ("Experiences / day", bd["experiences_per_day"], td["experiences_per_day"]),
        ("Single-activity rate", bd["single_activity_rate"], td["single_activity_rate"]),
        ("Single-act appropriate rate", bd["single_activity_appropriate_rate"], td["single_activity_appropriate_rate"]),
        ("Detection Precision", bd["precision"], td["precision"]),
        ("Detection Recall (major)", bd["recall_major"], td["recall_major"]),
        ("Detection F1 (major)", bd["f1_major"], td["f1_major"]),
        ("Mean boundary quality (1-5)", bd["mean_boundary_quality"], td["mean_boundary_quality"]),
        ("Mean day score (1-5)", bd["mean_day_overall_score"], td["mean_day_overall_score"]),
        ("Max activities / exp", bd["max_activities_per_exp"], td["max_activities_per_exp"]),
        ("Max span hours", bd["max_span_hours"], td["max_span_hours"]),
        ("Same-facet dup pairs", bd["structural_defects"].get("same_facet_dup_pairs", 0), td["structural_defects"].get("same_facet_dup_pairs", 0)),
        ("Cross-facet dup verdicts", bd["verdict_counts"].get("duplicate_cross_facet", 0), td["verdict_counts"].get("duplicate_cross_facet", 0)),
        ("Passive-media FPs", bd["verdict_counts"].get("false_positive_passive_media", 0), td["verdict_counts"].get("false_positive_passive_media", 0)),
        ("Routine-solo FPs", bd["verdict_counts"].get("false_positive_routine_solo", 0), td["verdict_counts"].get("false_positive_routine_solo", 0)),
        ("Compose hard-clean rate", bc["hard_clean_rate"], tc["hard_clean_rate"]),
        ("Compose acceptable-to-share", bc["acceptable_to_share_rate"], tc["acceptable_to_share_rate"]),
        ("Compose 3rd-person rate", bc["third_person_rate"], tc["third_person_rate"]),
        ("Compose hallucination/misattr", bc["hallucination_or_misattribution_rate"], tc["hallucination_or_misattribution_rate"]),
        ("Compose bleed/sensitive rate", bc["bleed_or_sensitive_rate"], tc["bleed_or_sensitive_rate"]),
        ("Compose factual (1-5)", bc["mean_factual_grounding"], tc["mean_factual_grounding"]),
        ("Compose noise filter (1-5)", bc["mean_noise_filtering"], tc["mean_noise_filtering"]),
        ("Compose moment struct (1-5)", bc["mean_moment_structure"], tc["mean_moment_structure"]),
        ("Compose title/summary (1-5)", bc["mean_title_and_summary_craft"], tc["mean_title_and_summary_craft"]),
    ]

    print(f"| Metric ({base['corpus']} / {base['split']}) | Baseline ({base['arm']}) | Tuned ({tuned['arm']}) | Delta |")
    print("|---|---:|---:|---:|")
    for label, bv, tv in rows:
        delta = round(float(tv) - float(bv), 4)
        sign = "+" if delta > 0 else ""
        print(f"| {label} | {bv} | {tv} | {sign}{delta} |")
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        prog="experiences_eval",
        description="Reproducible Gemini-judged holistic evaluation suite for journal Experiences.",
    )
    sub = p.add_subparsers(dest="command", required=True)

    pc = sub.add_parser("calibrate", help="Run known-answer judge calibration controls")
    pc.add_argument("--out", required=True, help="Output calibration receipt JSON path")
    pc.add_argument("--cap-usd", type=float, default=5.0)
    pc.set_defaults(func=_cmd_calibrate)

    pm = sub.add_parser("materialize-synthetic", help="Generate synthetic modern messy corpus")
    pm.add_argument("--target", required=True, help="Output scratch directory")
    pm.add_argument("--split", choices=["dev", "heldout", "all"], default="all")
    pm.set_defaults(func=_cmd_materialize_synthetic)

    pr = sub.add_parser("run", help="Run solstone-core Experiences pipeline via recording proxy")
    pr.add_argument("--journal", default=None, help="Source journal directory (never mutated)")
    pr.add_argument("--corpus-manifest", default=None, help="Multi-persona manifest JSON from materialize-synthetic")
    pr.add_argument("--solstone-core", required=True, help="Path to compiled solstone-core binary")
    pr.add_argument("--talent-root", default=None, help="Optional talent root directory override")
    pr.add_argument("--endpoint", required=True, help="Upstream OpenAI-compatible llama-server URL")
    pr.add_argument("--model-id", default="local/qwen3.5-4b")
    pr.add_argument("--days", nargs="+", default=None, help="YYYYMMDD days to run in order")
    pr.add_argument("--corpus", required=True)
    pr.add_argument("--split", required=True)
    pr.add_argument("--arm", required=True)
    pr.add_argument("--private-root", required=True, help="Absolute dir outside git (0700)")
    pr.add_argument("--day-timeout-s", type=float, default=600.0)
    pr.set_defaults(func=_cmd_run)

    pg = sub.add_parser("grade", help="Grade a captured run with calibrated Gemini Flash judge")
    pg.add_argument("--private-root", required=True, help="Private root containing run_manifest.json")
    pg.add_argument("--calibration", required=True, help="Qualified calibration receipt JSON")
    pg.add_argument("--out", required=True, help="Source-free aggregate scorecard JSON path")
    pg.add_argument("--cap-usd", type=float, default=15.0)
    pg.add_argument("--workers", type=int, default=4)
    pg.add_argument("--max-compose", type=int, default=0, help="0 = grade all composed experiences")
    pg.set_defaults(func=_cmd_grade)

    px = sub.add_parser("compare", help="Compare baseline and tuned scorecards")
    px.add_argument("--baseline", required=True)
    px.add_argument("--tuned", required=True)
    px.set_defaults(func=_cmd_compare)

    return p


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    return int(args.func(args))
