# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Holistic cross-facet day context builder, deterministic audits, and scorecard aggregation."""

from __future__ import annotations

import collections
import datetime
import json
import re
from pathlib import Path
from typing import Any

SEG_RE = re.compile(r"^(\d{2})(\d{2})(\d{2})_(\d+)$")
RE_QUOTED = re.compile(r'"[^"\n]{1,300}"|\u201c[^\u201d\n]{1,300}\u201d')
RE_2P = re.compile(r"\b(you|your|yours|yourself|yourselves|you're|you've|you'll|you'd)\b", re.I)
RE_1P = re.compile(
    r"\b(I|I'm|I've|I'll|I'd|my|me|mine|myself|we|we're|we've|we'll|we'd|our|ours|ourselves)\b"
)
RE_SPEAKER_N = re.compile(r"\bSpeaker\s+\d+\b", re.I)
RE_RAW_STREAM = re.compile(r"\b(import\.image|ios_screenshots|ios_mobile|obsidian|tmux)\b", re.I)
_SENSITIVE_ID5 = (
    r"(?:\d[A-Z0-9-]{4,}|[A-Z-]\d[A-Z0-9-]{3,}|[A-Z-]{2}\d[A-Z0-9-]{2,}"
    r"|[A-Z-]{3}\d[A-Z0-9-]+|[A-Z-]{4,}\d[A-Z0-9-]*)"
)
# Keep in lockstep with `re_credential_or_sensitive()` in
# `core/crates/solstone-core-talent-runtime/src/experiences/compose.rs`.
RE_SENSITIVE = re.compile(
    r"("
    r"\b(?:(?:gate|pin|pass|access|door|entry|keypad|restroom|bathroom|lock|wifi|wi-fi)\s*(?:code|pin)|passcode|password)\s*"
    r"(?:(?:is|:|#)?\s*[#*]?\d{3,8}(?:[#*]|\b)|(?:is|:)?\s*\(\s*[#*]?\d{3,8}[#*]?\s*\))"
    r"|\bpin\s*(?:(?:is|:|#)\s*[#*]?\d{3,8}(?:[#*]|\b)|\(\s*[#*]?\d{3,8}[#*]?\s*\)|[#*]?\d{4,8}(?:[#*]|\b))"
    r"|\b(?:order|confirmation|ticket|invoice)\s*"
    r"(?:(?:#|:|\b(?:number|id|code|no)\b|\bno\.)\s*[:#]?\s*" + _SENSITIVE_ID5 + r"\b"
    r"|(?:(?:#|:|\b(?:number|id|code|no)\b|\bno\.)\s*)?\(\s*#?" + _SENSITIVE_ID5 + r"\s*\))"
    r"|\btracking\s*(?:#|:|\b(?:number|id|no)\b|\bno\.)\s*[:#]?\s*[A-Z0-9-]{8,}\b"
    r"|\b1Z[A-Z0-9]{10,}\b"
    r"|\bsk-[A-Za-z0-9_-]{16,}\b"
    r"|\b\d{3,5}\s+(?:[NSEW]\.?\s+)?[A-Z][a-z]+(?:\s+[A-Z][a-z]+){0,2}\s+(?:St|Street|Ave|Avenue|Rd|Road|Dr|Drive|Ln|Lane|Blvd|Way|Ct|Court|Pl|Place)\b"
    r")",
    re.I,
)


def parse_seg(seg: str) -> tuple[int, int] | None:
    m = SEG_RE.match(seg.strip())
    if not m:
        return None
    hh, mm, ss, dur = int(m.group(1)), int(m.group(2)), int(m.group(3)), int(m.group(4))
    start = hh * 3600 + mm * 60 + ss
    return start, start + dur


def row_bounds(segs: list[str]) -> tuple[int, int] | None:
    pairs = [p for s in segs if (p := parse_seg(s)) is not None]
    if not pairs:
        return None
    has_late = any(s >= 20 * 3600 for s, _ in pairs)
    has_early = any(s < 4 * 3600 for s, _ in pairs)
    if has_late and has_early:
        norm = [
            (s + 86400 if s < 4 * 3600 else s, e + 86400 if s < 4 * 3600 else e)
            for s, e in pairs
        ]
        return min(s for s, _ in norm), max(e for _, e in norm)
    return min(s for s, _ in pairs), max(e for _, e in pairs)


def fmt_hm(secs: int) -> str:
    norm = secs % 86400
    return f"{norm // 3600:02d}:{(norm % 3600) // 60:02d}"


def is_live_activity(row: dict[str, Any]) -> bool:
    if row.get("hidden"):
        return False
    if row.get("activity") in ("idle", "gaming"):
        return False
    if row.get("source") in ("body", "anticipated"):
        return False
    if row.get("synthetic"):
        return False
    segs = row.get("segments")
    return isinstance(segs, list) and len(segs) > 0


def active_facets(journal: Path) -> list[str]:
    fdir = journal / "facets"
    if not fdir.is_dir():
        return []
    out: list[str] = []
    for fd in sorted(fdir.iterdir()):
        fj = fd / "facet.json"
        if not fj.is_file():
            continue
        try:
            decl = json.loads(fj.read_text(encoding="utf-8"))
        except Exception:
            continue
        if decl.get("muted") is not True:
            out.append(fd.name)
    return out


def load_owner_name(journal: Path) -> str:
    cfg_path = journal / "config" / "journal.json"
    if cfg_path.is_file():
        try:
            cfg = json.loads(cfg_path.read_text(encoding="utf-8"))
            ident = cfg.get("identity") or {}
            name = str(ident.get("name") or ident.get("preferred") or "").strip()
            if name:
                return name
        except Exception:
            pass
    return "Owner"


def _row_text_snippet(row: dict[str, Any], max_chars: int = 240) -> str:
    story = row.get("story")
    if isinstance(story, dict):
        body = str(story.get("body") or "").strip()
        if body:
            clean = " ".join(body.split())
            return clean[:max_chars] + ("..." if len(clean) > max_chars else "")
    parts = []
    for k in ("description", "details"):
        v = str(row.get(k) or "").strip()
        if v and v not in parts:
            parts.append(v)
    topics = row.get("topics") or []
    if topics:
        parts.append("topics:" + ",".join(str(t) for t in topics[:5]))
    clean = " ".join(" | ".join(parts).split())
    if not clean:
        clean = "(no story or description)"
    return "[no_story] " + (clean[:max_chars] + ("..." if len(clean) > max_chars else ""))


def _load_day_activities_all_facets(
    journal: Path, day: str, facets: list[str]
) -> list[dict[str, Any]]:
    rows: list[dict[str, Any]] = []
    seg_facets: dict[tuple[str, str], set[str]] = collections.defaultdict(set)
    for fn in facets:
        af = journal / "facets" / fn / "activities" / f"{day}.jsonl"
        if not af.is_file():
            continue
        for ln in af.read_text(encoding="utf-8", errors="replace").splitlines():
            ln = ln.strip()
            if not ln:
                continue
            try:
                row = json.loads(ln)
            except Exception:
                continue
            if not is_live_activity(row):
                continue
            stream = str(row.get("stream") or "")
            segs = [str(s).strip() for s in (row.get("segments") or []) if str(s).strip()]
            b = row_bounds(segs)
            if not b:
                continue
            for seg in segs:
                seg_facets[(stream, seg)].add(fn)
            rows.append(
                {
                    "day": day,
                    "facet": fn,
                    "stream": stream,
                    "id": str(row.get("id") or ""),
                    "activity": str(row.get("activity") or ""),
                    "start_s": b[0],
                    "end_s": b[1],
                    "dur_m": round(max(0.0, (b[1] - b[0]) / 60.0), 1),
                    "segments": segs,
                    "has_story": isinstance(row.get("story"), dict)
                    and bool(str(row["story"].get("body") or "").strip()),
                    "playback": row.get("playback"),
                    "participation": row.get("participation") or [],
                    "row": row,
                }
            )
    for item in rows:
        twins: set[str] = set()
        for seg in item["segments"]:
            twins.update(seg_facets[(item["stream"], seg)] - {item["facet"]})
        item["cross_facet_twins"] = sorted(twins)
    rows.sort(key=lambda r: (r["start_s"], r["facet"], r["id"]))
    return rows


def build_holistic_day_context(
    journal: Path,
    day: str,
    max_chars: int = 36000,
) -> tuple[str, dict[str, Any]]:
    """Build a holistic cross-facet timeline of ALL live activities on `day` (+ prev eve >=20:00)."""
    facets = active_facets(journal)
    owner = load_owner_name(journal)
    cur_rows = _load_day_activities_all_facets(journal, day, facets)
    has_early = any(r["start_s"] < 3 * 3600 for r in cur_rows)

    prev_rows: list[dict[str, Any]] = []
    if has_early:
        dt = datetime.datetime.strptime(day, "%Y%m%d") - datetime.timedelta(days=1)
        prev_day = dt.strftime("%Y%m%d")
        prev_rows = [
            r
            for r in _load_day_activities_all_facets(journal, prev_day, facets)
            if r["end_s"] >= 20 * 3600
        ]

    # Collect unrepresented chronicle stream metadata (counts only)
    chron_dir = journal / "chronicle" / day
    act_streams = {r["stream"] for r in cur_rows if r["stream"]}
    unrep_streams: dict[str, int] = {}
    if chron_dir.is_dir():
        for sp in sorted(chron_dir.iterdir()):
            if not sp.is_dir() or sp.name in ("health", "talents", "trash"):
                continue
            segs = [x for x in sp.iterdir() if x.is_dir() and SEG_RE.match(x.name)]
            if segs and sp.name not in act_streams:
                unrep_streams[sp.name] = len(segs)

    # Compute holistic structural stats
    empty_stream_n = sum(1 for r in cur_rows if not r["stream"])
    storyless_n = sum(1 for r in cur_rows if not r["has_story"])
    xf_n = sum(1 for r in cur_rows if r["cross_facet_twins"])
    corrupt_span_n = sum(1 for r in cur_rows if len(r["segments"]) <= 3 and r["dur_m"] >= 180)
    stats = {
        "facets_count": len(facets),
        "live_rows": len(cur_rows),
        "prev_evening_rows": len(prev_rows),
        "empty_stream_rows": empty_stream_n,
        "storyless_rows": storyless_n,
        "cross_facet_rows": xf_n,
        "corrupted_span_rows": corrupt_span_n,
        "unrepresented_chronicle_streams": len(unrep_streams),
    }

    # Progressively fit snippet length if a day has hundreds of rows
    for snippet_cap in (220, 140, 90, 55):
        lines = [
            f"Target day: {day[:4]}-{day[4:6]}-{day[6:8]} | Owner: {owner}",
            f"Active facets ({len(facets)}): {', '.join(facets)}",
            (
                f"Day structural summary: {len(cur_rows)} live facet-activity rows, "
                f"{storyless_n} storyless ({round(100*storyless_n/max(1,len(cur_rows)),1)}%), "
                f"{empty_stream_n} empty-stream legacy rows, {xf_n} cross-facet shared-segment rows, "
                f"{corrupt_span_n} short-seg >=3h anomalous-span rows."
            ),
        ]
        if unrep_streams:
            unrep_str = ", ".join(f"{k}({v} segs)" for k, v in sorted(unrep_streams.items())[:8])
            lines.append(f"Chronicle streams present with 0 facet activities: {unrep_str}")

        def fmt_row(r: dict[str, Any], prefix: str = "") -> str:
            flags = []
            if prefix:
                flags.append(prefix)
            if not r["has_story"]:
                flags.append("no_story")
            if r["playback"] is True:
                flags.append("playback=true")
            if r["cross_facet_twins"]:
                flags.append("x-facet:" + ",".join(r["cross_facet_twins"]))
            if not r["stream"]:
                flags.append("empty_stream")
            ppl = []
            for pt in r["participation"]:
                if isinstance(pt, dict) and str(pt.get("role") or "") in (
                    "attendee",
                    "heard",
                    "corresponded",
                ):
                    nm = str(pt.get("name") or "").strip()
                    eid = str(pt.get("entity_id") or "").strip()
                    if nm:
                        ppl.append(nm if eid else f"{nm}(unlinked)")
            ppl_s = f" | ppl:{','.join(ppl[:5])}" if ppl else ""
            fl_s = f" [{' ;'.join(flags)}]" if flags else ""
            stream_s = r["stream"] or "legacy_empty"
            return (
                f"{r['day']}:{r['facet']}:{r['id']} {fmt_hm(r['start_s'])}-{fmt_hm(r['end_s'])}"
                f"({int(round(r['dur_m']))}m,{len(r['segments'])}s) "
                f"{stream_s}/{r['activity']}{fl_s}{ppl_s}: {_row_text_snippet(r['row'], snippet_cap)}"
            )

        if prev_rows:
            lines.append("\n--- Previous evening (>=20:00; cross-midnight context) ---")
            for r in prev_rows[:40]:
                lines.append(fmt_row(r, "PREV-EVE"))
            if len(prev_rows) > 40:
                lines.append(f"... ({len(prev_rows) - 40} more prev-evening rows omitted)")

        lines.append(f"\n--- Target day activities across ALL facets ({len(cur_rows)} rows) ---")
        # If >200 rows, collapse pure duplicates or stride cleanly while noting count
        if len(cur_rows) <= 180:
            for r in cur_rows:
                lines.append(fmt_row(r))
        else:
            # Keep every storied row + sample storyless rows uniformly so the judge sees the whole day
            storied = [r for r in cur_rows if r["has_story"]]
            sless = [r for r in cur_rows if not r["has_story"]]
            keep_sless_n = max(40, 160 - len(storied))
            if len(sless) > keep_sless_n:
                step = len(sless) / keep_sless_n
                sampled_sless = [sless[int(i * step)] for i in range(keep_sless_n)]
            else:
                sampled_sless = sless
            combined = sorted(
                storied[:140] + sampled_sless,
                key=lambda r: (r["start_s"], r["facet"], r["id"]),
            )
            lines.append(
                f"(Dense day: showing {len(combined)} of {len(cur_rows)} rows — "
                f"prioritizing all storied rows + uniform time-strided storyless sample)"
            )
            for r in combined:
                lines.append(fmt_row(r))

        text = "\n".join(lines)
        if len(text) <= max_chars:
            return text, stats

    return text[:max_chars] + "\n[context capped]", stats


def load_experiences_for_day(journal: Path, day: str) -> list[dict[str, Any]]:
    """Load all non-hidden Experiences anchored on `day` across active facets."""
    out: list[dict[str, Any]] = []
    for fn in active_facets(journal):
        ef = journal / "facets" / fn / "experiences" / f"{day}.jsonl"
        if not ef.is_file():
            continue
        for ln in ef.read_text(encoding="utf-8", errors="replace").splitlines():
            ln = ln.strip()
            if not ln:
                continue
            try:
                rec = json.loads(ln)
            except Exception:
                continue
            if not rec.get("hidden"):
                out.append(rec)
    out.sort(key=lambda r: (str(r.get("started_at") or ""), str(r.get("primary_facet") or ""), str(r.get("id") or "")))
    return out


def prev_day_str(day: str) -> str | None:
    try:
        dt = datetime.datetime.strptime(day, "%Y%m%d").date()
        return (dt - datetime.timedelta(days=1)).strftime("%Y%m%d")
    except Exception:
        return None


def load_prev_day_extensions(journal: Path, day: str) -> list[dict[str, Any]]:
    """Load non-hidden Experiences anchored on `prev_day` that include at least one activity from `day`."""
    pday = prev_day_str(day)
    if not pday:
        return []
    out: list[dict[str, Any]] = []
    for exp in load_experiences_for_day(journal, pday):
        acts = exp.get("activities") or []
        if any(str(a.get("day") or "") == day for a in acts):
            out.append(exp)
    return out


def format_detected_experiences_for_judge(
    journal: Path,
    experiences: list[dict[str, Any]],
) -> str:
    if not experiences:
        return "[] (Zero Experiences detected for this day.)"

    # Build quick lookup of activity summaries for constituent refs
    cache: dict[tuple[str, str], dict[tuple[str, str], dict[str, Any]]] = {}

    def lookup(facet: str, day: str, stream: str, aid: str) -> dict[str, Any] | None:
        ck = (facet, day)
        if ck not in cache:
            m: dict[tuple[str, str], dict[str, Any]] = {}
            af = journal / "facets" / facet / "activities" / f"{day}.jsonl"
            if af.is_file():
                for ln in af.read_text(encoding="utf-8", errors="replace").splitlines():
                    if ln.strip():
                        try:
                            row = json.loads(ln)
                            rid = str(row.get("id") or "")
                            rst = str(row.get("stream") or "")
                            m[(rst, rid)] = row
                            m[("", rid)] = row
                        except Exception:
                            pass
            cache[ck] = m
        return cache[ck].get((stream, aid)) or cache[ck].get(("", aid))

    formatted = []
    for exp in experiences:
        pf = str(exp.get("primary_facet") or "")
        acts = exp.get("activities") or []
        act_lines = []
        for a in acts[:12]:
            aday = str(a.get("day") or "")
            af = str(a.get("facet") or pf)
            astream = str(a.get("stream") or "")
            aid = str(a.get("id") or "")
            row = lookup(af, aday, astream, aid)
            snip = _row_text_snippet(row, 130) if row else "(activity row unresolved)"
            atype = str(row.get("activity") or "") if row else ""
            act_lines.append(f"{aday}:{af}:{aid} ({astream or 'legacy'}/{atype}): {snip}")
        if len(acts) > 12:
            act_lines.append(f"... (+{len(acts) - 12} more activities)")
        formatted.append(
            {
                "exp_id": exp.get("id"),
                "primary_facet": pf,
                "anchor_day": exp.get("anchor_day"),
                "span": f"{exp.get('started_at')} .. {exp.get('ended_at')}",
                "category": exp.get("category"),
                "n_activities": len(acts),
                "act_days": sorted({str(a.get("day") or "") for a in acts}),
                "title": exp.get("title"),
                "summary": exp.get("summary"),
                "n_moments": len(exp.get("moments") or []),
                "entity_refs": exp.get("entity_refs") or [],
                "locations": exp.get("locations") or [],
                "activities": act_lines,
            }
        )
    return json.dumps(formatted, indent=2)


def audit_experience_deterministic(exp: dict[str, Any]) -> dict[str, Any]:
    """Run deterministic hard checks on one composed Experience record."""
    title = str(exp.get("title") or "")
    summary = str(exp.get("summary") or "")
    moments = exp.get("moments") or []
    prose = "\n".join([title, summary] + [str(m.get("summary") or "") for m in moments])
    unquoted = RE_QUOTED.sub('""', prose)
    v2p = len(RE_2P.findall(unquoted))
    v1p = len(RE_1P.findall(unquoted))
    vspk = len(RE_SPEAKER_N.findall(prose))
    vraw = len(RE_RAW_STREAM.findall(prose))
    vsens = len(RE_SENSITIVE.findall(prose))
    acts = exp.get("activities") or []
    act_days = {str(a.get("day") or "") for a in acts if isinstance(a, dict)}
    span_h = 0.0
    try:
        dt1 = datetime.datetime.fromisoformat(str(exp.get("started_at") or "").replace(" ", "T"))
        dt2 = datetime.datetime.fromisoformat(str(exp.get("ended_at") or "").replace(" ", "T"))
        span_h = max(0.0, (dt2 - dt1).total_seconds() / 3600.0)
    except Exception:
        pass
    hard_clean = (
        v2p == 0
        and v1p == 0
        and vspk == 0
        and vraw == 0
        and vsens == 0
        and bool(title.strip())
        and bool(summary.strip())
        and len(moments) >= 1
    )
    return {
        "composed": bool(exp.get("composed_at")) and len(moments) > 0,
        "hard_clean": hard_clean,
        "viol_2p": v2p,
        "viol_1p": v1p,
        "viol_speaker_n": vspk,
        "viol_raw_stream": vraw,
        "viol_sensitive": vsens,
        "n_activities": len(acts),
        "n_act_days": len(act_days),
        "span_hours": round(span_h, 2),
        "n_moments": len(moments),
        "n_entity_refs": len(exp.get("entity_refs") or []),
        "n_locations": len(exp.get("locations") or []),
        "n_media_refs": sum(len(m.get("media_refs") or []) for m in moments),
    }


def detect_structural_overlap_bugs(experiences: list[dict[str, Any]]) -> dict[str, int]:
    """Detect deterministic structural defects across a day's Experiences."""
    same_facet_dup_pairs = 0
    cross_facet_shared_act_pairs = 0
    runaway_gt15 = 0
    runaway_gt40 = 0
    span_gt12h = 0
    for i, e1 in enumerate(experiences):
        acts1 = e1.get("activities") or []
        if len(acts1) > 15:
            runaway_gt15 += 1
        if len(acts1) > 40:
            runaway_gt40 += 1
        det = audit_experience_deterministic(e1)
        if det["span_hours"] > 12.0:
            span_gt12h += 1
        k1 = {(a.get("day"), a.get("stream"), a.get("id")) for a in acts1}
        for e2 in experiences[i + 1 :]:
            k2 = {(a.get("day"), a.get("stream"), a.get("id")) for a in (e2.get("activities") or [])}
            if k1 & k2:
                if e1.get("primary_facet") == e2.get("primary_facet"):
                    same_facet_dup_pairs += 1
                else:
                    cross_facet_shared_act_pairs += 1
    return {
        "same_facet_dup_pairs": same_facet_dup_pairs,
        "cross_facet_shared_act_pairs": cross_facet_shared_act_pairs,
        "runaway_gt15": runaway_gt15,
        "runaway_gt40": runaway_gt40,
        "span_gt12h": span_gt12h,
    }


def aggregate_scorecard(
    corpus_name: str,
    split_name: str,
    arm_label: str,
    day_results: list[dict[str, Any]],
    comp_results: list[dict[str, Any]],
    calibration_meta: dict[str, Any],
    proxy_records: list[dict[str, Any]],
) -> dict[str, Any]:
    """Aggregate strictly content-free scorecard metrics across all graded days & compositions."""
    verdict_counts: collections.Counter[str] = collections.Counter()
    single_counts: collections.Counter[str] = collections.Counter()
    input_issue_counts: collections.Counter[str] = collections.Counter()
    missed_major = 0
    missed_minor = 0
    missed_causes: collections.Counter[str] = collections.Counter()
    boundary_scores: list[int] = []
    day_scores: list[int] = []
    facet_ok = 0
    facet_tot = 0
    tot_exps = 0
    tot_single = 0
    max_acts = 0
    max_span_h = 0.0
    struct_totals: collections.Counter[str] = collections.Counter()

    for dr in day_results:
        tot_exps += dr["exp_count"]
        tot_single += dr["single_act_count"]
        max_acts = max(max_acts, dr["max_acts"])
        max_span_h = max(max_span_h, dr["max_span_hours"])
        for sk, sv in dr["structural"].items():
            struct_totals[sk] += sv
        jv = dr["judge_parsed"]
        day_scores.append(int(jv.get("day_overall_score") or 0))
        for ev in jv.get("experience_verdicts") or []:
            verdict_counts[str(ev.get("verdict") or "unknown")] += 1
            single_counts[str(ev.get("single_activity_verdict") or "not_single")] += 1
            boundary_scores.append(int(ev.get("boundary_quality") or 0))
            facet_tot += 1
            if ev.get("facet_appropriate"):
                facet_ok += 1
        for ms in jv.get("missed_experiences") or []:
            if ms.get("severity") == "major":
                missed_major += 1
            else:
                missed_minor += 1
            missed_causes[str(ms.get("root_cause") or "unknown")] += 1
        for iss in jv.get("input_issues") or []:
            input_issue_counts[str(iss.get("category") or "other")] += 1

    valid_n = verdict_counts["valid_experience"]
    judged_n = sum(verdict_counts.values())
    precision = valid_n / judged_n if judged_n else 1.0
    recall_major = valid_n / (valid_n + missed_major) if (valid_n + missed_major) else 1.0
    f1_major = (
        (2 * precision * recall_major / (precision + recall_major))
        if (precision + recall_major) > 0
        else 0.0
    )

    single_judged = sum(v for k, v in single_counts.items() if k != "not_single")
    single_ok = single_counts["standalone_appropriate"]

    # Composition aggregates
    comp_n = len(comp_results)
    comp_acceptable = sum(1 for c in comp_results if c["judge_parsed"].get("acceptable_to_share"))
    comp_3p = sum(1 for c in comp_results if c["judge_parsed"].get("third_person_voice"))
    comp_halluc = sum(
        1 for c in comp_results if c["judge_parsed"].get("has_hallucination_or_misattribution")
    )
    comp_bleed = sum(
        1 for c in comp_results if c["judge_parsed"].get("bleed_or_sensitive_leaked")
    )
    comp_hard_clean = sum(1 for c in comp_results if c["deterministic"]["hard_clean"])
    comp_issues: collections.Counter[str] = collections.Counter(
        str(c["judge_parsed"].get("primary_issue") or "none") for c in comp_results
    )

    def mean_field(key: str) -> float:
        vals = [int(c["judge_parsed"].get(key) or 0) for c in comp_results]
        return round(sum(vals) / len(vals), 3) if vals else 0.0

    judge_cost = round(
        sum(d["judge_meta"]["est_cost_usd"] for d in day_results)
        + sum(c["judge_meta"]["est_cost_usd"] for c in comp_results),
        6,
    )
    llm_latencies = [float(r.get("latency_s") or 0.0) for r in proxy_records]
    llm_max_prompt_tok = max((int(r.get("prompt_tokens") or 0) for r in proxy_records), default=0)

    return {
        "schema_version": 1,
        "corpus": corpus_name,
        "split": split_name,
        "arm": arm_label,
        "days_evaluated": len(day_results),
        "calibration": {
            "rubric_version": calibration_meta.get("rubric_version"),
            "rubric_sha256": calibration_meta.get("rubric_sha256"),
            "method_sha256": calibration_meta.get("method_sha256"),
            "model_requested": calibration_meta.get("model_requested"),
            "models_returned": calibration_meta.get("models_returned"),
            "qualified": calibration_meta.get("qualified"),
        },
        "detection": {
            "total_experiences": tot_exps,
            "experiences_per_day": round(tot_exps / max(1, len(day_results)), 2),
            "single_activity_count": tot_single,
            "single_activity_rate": round(tot_single / max(1, tot_exps), 4),
            "single_activity_appropriate_rate": round(single_ok / max(1, single_judged), 4)
            if single_judged
            else 1.0,
            "single_activity_breakdown": dict(single_counts),
            "verdict_counts": dict(verdict_counts),
            "precision": round(precision, 4),
            "recall_major": round(recall_major, 4),
            "f1_major": round(f1_major, 4),
            "missed_major": missed_major,
            "missed_minor": missed_minor,
            "missed_root_causes": dict(missed_causes),
            "facet_appropriate_rate": round(facet_ok / max(1, facet_tot), 4),
            "mean_boundary_quality": round(sum(boundary_scores) / max(1, len(boundary_scores)), 3),
            "mean_day_overall_score": round(sum(day_scores) / max(1, len(day_scores)), 3),
            "max_activities_per_exp": max_acts,
            "max_span_hours": round(max_span_h, 2),
            "structural_defects": dict(struct_totals),
            "upstream_input_issues_by_day_mentions": dict(input_issue_counts),
        },
        "composition": {
            "composed_graded": comp_n,
            "hard_clean_rate": round(comp_hard_clean / max(1, comp_n), 4),
            "acceptable_to_share_rate": round(comp_acceptable / max(1, comp_n), 4),
            "third_person_rate": round(comp_3p / max(1, comp_n), 4),
            "hallucination_or_misattribution_rate": round(comp_halluc / max(1, comp_n), 4),
            "bleed_or_sensitive_rate": round(comp_bleed / max(1, comp_n), 4),
            "mean_factual_grounding": mean_field("factual_grounding"),
            "mean_noise_filtering": mean_field("noise_filtering"),
            "mean_moment_structure": mean_field("moment_structure"),
            "mean_title_and_summary_craft": mean_field("title_and_summary_craft"),
            "primary_issue_counts": dict(comp_issues),
        },
        "telemetry": {
            "llm_calls": len(proxy_records),
            "llm_mean_latency_s": round(sum(llm_latencies) / max(1, len(llm_latencies)), 3),
            "llm_max_prompt_tokens": llm_max_prompt_tok,
            "judge_est_cost_usd": judge_cost,
        },
    }
