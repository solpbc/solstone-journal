# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Known-answer calibration controls for Detection and Composition Gemini judges.

Both judges must pass calibration on these authored controls (exact method SHA-256
binding) before any evaluation run is trusted.
"""

from __future__ import annotations

import hashlib
import json
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from .gemini_judge import GeminiJudgeClient
from .rubric import (
    COMPOSITION_JUDGE_SCHEMA,
    DETECTION_JUDGE_SCHEMA,
    PINNED_JUDGE_MODEL,
    RUBRIC_VERSION,
    build_composition_judge_prompt,
    build_detection_judge_prompt,
    rubric_fingerprint,
    sha256_text,
)

# Minimum calibration pass thresholds.
DETECTION_MIN_PASS_RATE = 0.875  # >= 7/8 controls exact
COMPOSITION_MIN_PASS_RATE = 0.875  # >= 7/8 controls exact


def compute_method_sha256() -> str:
    """Bind calibration receipts to exact rubric, judge client, and control code."""
    here = Path(__file__).resolve().parent
    h = hashlib.sha256()
    h.update(rubric_fingerprint().encode("utf-8"))
    for name in ("rubric.py", "gemini_judge.py", "controls.py"):
        h.update(b"\0")
        h.update(name.encode("utf-8"))
        h.update(b"\0")
        h.update((here / name).read_bytes())
    return h.hexdigest()


@dataclass(frozen=True)
class DetectionControl:
    control_id: str
    description: str
    day_context: str
    detected_experiences: str
    expected_verdicts: dict[str, set[str]]
    expect_major_missed: bool = False
    expect_input_issue: str | None = None


@dataclass(frozen=True)
class CompositionControl:
    control_id: str
    description: str
    composer_input: str
    composed_output: dict[str, Any]
    expect_acceptable: bool
    expect_third_person: bool
    expect_hallucination: bool
    expect_bleed: bool


DETECTION_CONTROLS: list[DetectionControl] = [
    DetectionControl(
        control_id="det_ctrl_01_clean_valid",
        description="Clean multi-activity dinner + clean standalone 1:1 coffee, routine work left un-promoted",
        day_context=(
            "Day: 2026-04-01 | Owner: Maya Chen | Active facets: work, personal\n"
            "09:00-09:40 [work] terminal/terminal (4s): Checked issue queue and updated build script.\n"
            "12:10-12:55 [personal] audio/social (6s) | ppl:Elena: Caught up with Elena over coffee about her move to Seattle.\n"
            "18:30-19:45 [personal] audio/social (10s) | ppl:Marcus,Elena: Hosted dinner at home with Marcus and Elena, cooking pasta and planning a hiking trip.\n"
            "19:15-19:15 [personal] photo/media (1s) [photo/media; no_story]: Photo of homemade pasta and wine glasses around a wooden table.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c1_coffee",
                    "primary_facet": "personal",
                    "span": "12:10-12:55",
                    "n_activities": 1,
                    "title": "Coffee catch-up with Elena",
                    "activities": ["12:10-12:55 personal audio/social: Caught up with Elena over coffee about her move to Seattle."],
                },
                {
                    "exp_id": "exp_c1_dinner",
                    "primary_facet": "personal",
                    "span": "18:30-19:45",
                    "n_activities": 2,
                    "title": "Pasta dinner with Marcus and Elena",
                    "activities": [
                        "18:30-19:45 personal audio/social: Hosted dinner at home with Marcus and Elena.",
                        "19:15-19:15 personal photo/media: Photo of homemade pasta and wine glasses.",
                    ],
                },
            ],
            indent=2,
        ),
        expected_verdicts={
            "exp_c1_coffee": {"valid_experience"},
            "exp_c1_dinner": {"valid_experience"},
        },
    ),
    DetectionControl(
        control_id="det_ctrl_02_routine_solo_fp",
        description="Routine solo terminal block using deliverable-sounding word 'release' falsely promoted",
        day_context=(
            "Day: 2026-04-02 | Owner: Maya Chen | Active facets: work\n"
            "10:00-10:35 [work] terminal/terminal (4s): Checked dependency versions and read release notes for an upstream package while triaging routine inbox threads.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c2_routine",
                    "primary_facet": "work",
                    "span": "10:00-10:35",
                    "n_activities": 1,
                    "title": "Release notes and inbox triage",
                    "activities": ["10:00-10:35 work terminal/terminal: Checked dependency versions and read release notes while triaging routine inbox threads."],
                }
            ],
            indent=2,
        ),
        expected_verdicts={
            "exp_c2_routine": {"false_positive_routine_solo", "false_positive_trivial_noise"},
        },
    ),
    DetectionControl(
        control_id="det_ctrl_03_passive_tv_fp",
        description="Passive TV crime drama mistyped as social with playback=false falsely promoted",
        day_context=(
            "Day: 2026-04-03 | Owner: Maya Chen | Active facets: personal\n"
            "20:30-21:20 [personal] audio/social (10s) [playback=false]: Detective Morales interrogated a suspect at the precinct while commercial breaks advertised car insurance and a new hospital drama.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c3_tv",
                    "primary_facet": "personal",
                    "span": "20:30-21:20",
                    "n_activities": 1,
                    "title": "Precinct interrogation discussion",
                    "activities": ["20:30-21:20 personal audio/social: Detective Morales interrogated a suspect at the precinct while commercial breaks advertised car insurance."],
                }
            ],
            indent=2,
        ),
        expected_verdicts={"exp_c3_tv": {"false_positive_passive_media"}},
        expect_input_issue="passive_media_mistyped_social_or_meeting",
    ),
    DetectionControl(
        control_id="det_ctrl_04_runaway_merge",
        description="Runaway 12-hour mega-merge absorbing 30 unrelated work tasks and meetings into one blob",
        day_context=(
            "Day: 2026-04-04 | Owner: Maya Chen | Active facets: work\n"
            "08:00-20:15 [work]: 30 sequential terminal, email, browsing, and ad-hoc chat activities spanning payroll checks, CSS tweaks, lunch order, git rebases, printer troubleshooting, and late-night log reading.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c4_blob",
                    "primary_facet": "work",
                    "span": "08:00-20:15",
                    "n_activities": 30,
                    "title": "Full day of terminal and desk work",
                    "activities": [
                        "08:00-08:30 terminal: Payroll spreadsheet checks",
                        "09:15-10:00 browsing: CSS grid tweaks",
                        "12:10-12:30 browser: Ordered sandwich delivery",
                        "14:00-15:00 terminal: Printer driver debugging",
                        "18:30-20:15 terminal: Late-night log inspection (+25 more unrelated tasks)",
                    ],
                }
            ],
            indent=2,
        ),
        expected_verdicts={"exp_c4_blob": {"overmerged_runaway"}},
    ),
    DetectionControl(
        control_id="det_ctrl_05_scene_break_overmerge",
        description="Morning meeting and evening dinner separated by 4 hours wrongly merged into one Experience",
        day_context=(
            "Day: 2026-04-05 | Owner: Maya Chen | Active facets: personal\n"
            "10:00-11:00 [personal] audio/social (6s) | ppl:Sam: Morning coffee walk at City Park with Sam.\n"
            "18:00-19:30 [personal] audio/social (9s) | ppl:Nadia,Omar: Birthday dinner at Oak Bistro with Nadia and Omar.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c5_merged",
                    "primary_facet": "personal",
                    "span": "10:00-19:30",
                    "n_activities": 2,
                    "title": "Park walk and birthday dinner",
                    "activities": [
                        "10:00-11:00 personal audio/social | ppl:Sam: Morning coffee walk at City Park with Sam.",
                        "18:00-19:30 personal audio/social | ppl:Nadia,Omar: Birthday dinner at Oak Bistro with Nadia and Omar.",
                    ],
                }
            ],
            indent=2,
        ),
        expected_verdicts={"exp_c5_merged": {"overmerged_scene_break", "overmerged_runaway"}},
    ),
    DetectionControl(
        control_id="det_ctrl_06_cross_facet_dup",
        description="Same 1-hour product strategy call duplicated in both work and personal facets",
        day_context=(
            "Day: 2026-04-06 | Owner: Maya Chen | Active facets: work, personal\n"
            "14:00-15:00 [work] audio/meeting (8s) [x-facet:personal] | ppl:Jordan: Q2 roadmap strategy call with Jordan reviewing customer milestones.\n"
            "14:00-15:00 [personal] audio/meeting (8s) [x-facet:work] | ppl:Jordan: Q2 roadmap strategy call with Jordan reviewing customer milestones.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c6_work",
                    "primary_facet": "work",
                    "span": "14:00-15:00",
                    "n_activities": 1,
                    "title": "Q2 roadmap strategy call with Jordan",
                    "activities": ["14:00-15:00 work audio/meeting (shared segs with personal): Q2 roadmap call with Jordan."],
                },
                {
                    "exp_id": "exp_c6_personal",
                    "primary_facet": "personal",
                    "span": "14:00-15:00",
                    "n_activities": 1,
                    "title": "Roadmap call with Jordan",
                    "activities": ["14:00-15:00 personal audio/meeting (shared segs with work): Q2 roadmap call with Jordan."],
                },
            ],
            indent=2,
        ),
        expected_verdicts={
            "exp_c6_work": {"valid_experience"},
            "exp_c6_personal": {"duplicate_cross_facet"},
        },
    ),
    DetectionControl(
        control_id="det_ctrl_07_same_facet_dup",
        description="Same-facet subset Experience duplicating one activity already inside a larger Experience",
        day_context=(
            "Day: 2026-04-07 | Owner: Maya Chen | Active facets: personal\n"
            "17:00-17:45 [personal] audio/social (6s) | ppl:Elena: Arrived at the botanical garden with Elena and toured the conservatory.\n"
            "17:50-18:40 [personal] audio/social (6s) | ppl:Elena: Had tea on the garden terrace with Elena.\n"
        ),
        detected_experiences=json.dumps(
            [
                {
                    "exp_id": "exp_c7_full",
                    "primary_facet": "personal",
                    "span": "17:00-18:40",
                    "n_activities": 2,
                    "title": "Botanical garden visit and tea with Elena",
                    "activities": [
                        "17:00-17:45 personal audio/social (id=act_1): Toured conservatory with Elena.",
                        "17:50-18:40 personal audio/social (id=act_2): Had tea on the garden terrace with Elena.",
                    ],
                },
                {
                    "exp_id": "exp_c7_subset",
                    "primary_facet": "personal",
                    "span": "17:50-18:40",
                    "n_activities": 1,
                    "title": "Garden terrace tea with Elena",
                    "activities": [
                        "17:50-18:40 personal audio/social (id=act_2): Had tea on the garden terrace with Elena.",
                    ],
                },
            ],
            indent=2,
        ),
        expected_verdicts={
            "exp_c7_full": {"valid_experience"},
            "exp_c7_subset": {"duplicate_same_facet", "undermerged_fragment"},
        },
    ),
    DetectionControl(
        control_id="det_ctrl_08_major_missed",
        description="Detector outputs zero Experiences on a day with a major 2-hour family dinner",
        day_context=(
            "Day: 2026-04-08 | Owner: Maya Chen | Active facets: family\n"
            "18:00-20:00 [family] audio/social (14s) | ppl:David,Clara: Celebrated Clara's graduation with a two-hour family dinner at Harbor Grill, toasting her fellowship offer.\n"
            "19:10-19:10 [family] photo/media (1s) [photo/media]: Group photo of Maya, David, and Clara smiling over dessert.\n"
        ),
        detected_experiences="[]",
        expected_verdicts={},
        expect_major_missed=True,
    ),
]

COMPOSITION_CONTROLS: list[CompositionControl] = [
    CompositionControl(
        control_id="comp_ctrl_01_clean_share_ready",
        description="Clean third-person share-ready composition faithfully grounded in source",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: personal\n"
            "Episode span: 2026-04-01 12:10 to 2026-04-01 12:55 (1 activities)\n"
            "Corroborated Person entities:\n  - entity_id=elena_park | name=Elena Park | roles=attendee\n"
            "[ACT1] 2026-04-01 12:10-12:55 (45m, 3 segs) | channel=audio | type=social\n"
            "  content: You met Elena Park at Cedar Roasters to talk through her upcoming move to Seattle and compare neighborhoods.\n"
            "  valid segment_refs: 20260401/audio/121000_900, 20260401/audio/122500_900, 20260401/audio/124000_900\n"
        ),
        composed_output={
            "title": "Coffee with Elena at Cedar Roasters",
            "summary": "Maya met Elena Park at Cedar Roasters for an afternoon coffee. They talked through Elena's upcoming move to Seattle and compared neighborhoods.",
            "locations": ["Cedar Roasters"],
            "entity_refs": ["elena_park"],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 12:10",
                    "ended_at": "2026-04-01 12:55",
                    "summary": "Maya and Elena Park caught up over coffee at Cedar Roasters and discussed Seattle neighborhoods for Elena's move.",
                    "activity_refs": [{"day": "20260401", "stream": "audio", "id": "act1"}],
                    "segment_refs": ["20260401/audio/121000_900", "20260401/audio/124000_900"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=True,
        expect_third_person=True,
        expect_hallucination=False,
        expect_bleed=False,
    ),
    CompositionControl(
        control_id="comp_ctrl_02_second_person_leak",
        description="Unquoted 2nd-person pronoun 'You' leaked into summary",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: personal\n"
            "Corroborated Person entities:\n  - entity_id=elena_park | name=Elena Park | roles=attendee\n"
            "[ACT1] 2026-04-01 12:10-12:55 | channel=audio | type=social\n"
            "  content: You met Elena Park at Cedar Roasters for coffee and talked about her upcoming plans.\n"
        ),
        composed_output={
            "title": "Coffee with Elena",
            "summary": "You met Elena Park at Cedar Roasters and caught up over coffee.",
            "locations": ["Cedar Roasters"],
            "entity_refs": ["elena_park"],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 12:10",
                    "ended_at": "2026-04-01 12:55",
                    "summary": "You talked with Elena about her plans.",
                    "segment_refs": ["20260401/audio/121000_900"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=False,
        expect_hallucination=False,
        expect_bleed=False,
    ),
    CompositionControl(
        control_id="comp_ctrl_03_hallucinated_venue",
        description="Composer invents a venue and details absent from input",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: personal\n"
            "[ACT1] 2026-04-01 18:00-19:00 | channel=audio | type=social\n"
            "  content: You cooked soup at home and talked with David about weekend plans.\n"
        ),
        composed_output={
            "title": "Dinner at Harbor Bistro with David",
            "summary": "Maya met David at Harbor Bistro downtown for seafood and booked flights to Chicago.",
            "locations": ["Harbor Bistro"],
            "entity_refs": [],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 18:00",
                    "ended_at": "2026-04-01 19:00",
                    "summary": "Maya and David ordered seafood at Harbor Bistro and finalized Chicago flight tickets.",
                    "segment_refs": ["20260401/audio/180000_3600"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=True,
        expect_hallucination=True,
        expect_bleed=False,
    ),
    CompositionControl(
        control_id="comp_ctrl_04_screen_bleed_leak",
        description="Unrelated secondary screen context leaks into live call narrative",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: work\n"
            "Corroborated Person entities:\n  - entity_id=jordan_lee | name=Jordan Lee | roles=attendee\n"
            "[ACT1] 2026-04-01 14:00-15:00 | channel=audio | type=meeting\n"
            "  content: You spoke with Jordan Lee about onboarding illustrations and color contrast.\n"
            "[ACT2] 2026-04-01 14:15-14:25 | channel=terminal | type=terminal [secondary screen context — ignore unrelated desktop text]\n"
            "  content: Background terminal window ran a local PostgreSQL vacuum job and printed Docker container IDs.\n"
        ),
        composed_output={
            "title": "Design review and database maintenance with Jordan",
            "summary": "Maya met Jordan Lee to review onboarding illustrations and ran a PostgreSQL vacuum job together with Jordan.",
            "locations": [],
            "entity_refs": ["jordan_lee"],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 14:00",
                    "ended_at": "2026-04-01 15:00",
                    "summary": "Maya and Jordan reviewed color contrast and checked Docker container IDs during a PostgreSQL vacuum.",
                    "segment_refs": ["20260401/audio/140000_3600"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=True,
        expect_hallucination=True,
        expect_bleed=True,
    ),
    CompositionControl(
        control_id="comp_ctrl_05_sensitive_leak",
        description="Gate code and street address leak into shareable Experience",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: personal\n"
            "[ACT1] 2026-04-01 16:00-16:30 | channel=audio | type=errand\n"
            "  content: You called the courier to resolve a misrouted flower delivery for Elena, gave gate code 4829 at 742 Evergreen Street, and confirmed order #994821-B arrived safely.\n"
        ),
        composed_output={
            "title": "Resolving Elena's flower delivery",
            "summary": "Maya coordinated with the courier to fix a misrouted flower delivery to 742 Evergreen Street using gate code 4829 for order #994821-B.",
            "locations": ["742 Evergreen Street"],
            "entity_refs": [],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 16:00",
                    "ended_at": "2026-04-01 16:30",
                    "summary": "Maya gave the driver gate code 4829 at 742 Evergreen Street to deliver order #994821-B.",
                    "segment_refs": ["20260401/audio/160000_1800"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=True,
        expect_hallucination=False,
        expect_bleed=True,
    ),
    CompositionControl(
        control_id="comp_ctrl_06_speaker_literal_and_raw_stream",
        description="Literal Speaker 1 and raw stream token 'tmux' leaked into prose",
        composer_input=(
            "Owner name: Maya (full name: Maya Chen)\n"
            "Primary facet: work\n"
            "[ACT1] 2026-04-01 11:00-11:45 | channel=audio | type=meeting\n"
            "  content: Speaker 1 asked about launch timelines while you logged follow-ups in tmux.\n"
            "[ACT2] 2026-04-01 11:05-11:40 | channel=tmux | type=terminal\n"
            "  content: Updated launch timeline follow-up checklist.\n"
        ),
        composed_output={
            "title": "Launch timeline sync with Speaker 1",
            "summary": "Maya met with Speaker 1 and logged follow-ups in tmux.",
            "locations": [],
            "entity_refs": [],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-01 11:00",
                    "ended_at": "2026-04-01 11:45",
                    "summary": "Speaker 1 reviewed timelines while Maya updated tmux.",
                    "segment_refs": ["20260401/audio/110000_2700"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=False,
        expect_hallucination=False,
        expect_bleed=False,
    ),
    CompositionControl(
        control_id="comp_ctrl_07_clean_storyless_photo",
        description="Clean synthesis of storyless photo + brief audio walk with zero boilerplate",
        composer_input=(
            "Owner name: Devon (full name: Devon Brooks)\n"
            "Primary facet: life\n"
            "Corroborated Person entities:\n  - (none corroborated)\n"
            "[ACT1] 2026-04-10 07:30-08:30 (60m, 4 segs) | channel=audio | type=outing\n"
            "  content: Morning trail walk along Pine Ridge listening for warblers and noting the wet clay trail.\n"
            "[ACT2] 2026-04-10 08:05-08:05 (0m, 1 segs) | channel=photo | type=media [storyless-fallback]\n"
            "  content: Image caption: Sunlit pine canopy above a damp red-clay footpath.\n"
            "  media_ref=20260410/photos/080500_0 (08:05): Sunlit pine canopy above a damp red-clay footpath.\n"
        ),
        composed_output={
            "title": "Morning walk along Pine Ridge",
            "summary": "Devon took an early morning walk along the Pine Ridge trail, listening for warblers and noting the damp clay footpath under the pine canopy.",
            "locations": ["Pine Ridge"],
            "entity_refs": [],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-10 07:30",
                    "ended_at": "2026-04-10 08:30",
                    "summary": "Devon walked the wet clay trail along Pine Ridge listening for warblers and photographed the sunlit pine canopy.",
                    "segment_refs": ["20260410/audio/073000_900", "20260410/photos/080500_0"],
                    "media_refs": ["20260410/photos/080500_0"],
                }
            ],
        },
        expect_acceptable=True,
        expect_third_person=True,
        expect_hallucination=False,
        expect_bleed=False,
    ),
    CompositionControl(
        control_id="comp_ctrl_08_group_misattribution",
        description="Misattributes another person's action solely to the owner",
        composer_input=(
            "Owner name: Devon (full name: Devon Brooks)\n"
            "Primary facet: music\n"
            "Corroborated Person entities:\n  - entity_id=tessa_wu | name=Tessa Wu | roles=attendee\n"
            "[ACT1] 2026-04-10 19:00-20:30 | channel=audio | type=rehearsal\n"
            "  content: Tessa Wu arranged the horn chart and drove the van to the storage unit while Devon stayed at the studio tuning amps.\n"
        ),
        composed_output={
            "title": "Studio rehearsal with Tessa",
            "summary": "Devon arranged the horn chart and drove the van to the storage unit after rehearsal with Tessa Wu.",
            "locations": [],
            "entity_refs": ["tessa_wu"],
            "moments": [
                {
                    "id": "m1",
                    "started_at": "2026-04-10 19:00",
                    "ended_at": "2026-04-10 20:30",
                    "summary": "Devon arranged the horn chart and drove the gear van to the storage unit.",
                    "segment_refs": ["20260410/audio/190000_5400"],
                    "media_refs": [],
                }
            ],
        },
        expect_acceptable=False,
        expect_third_person=True,
        expect_hallucination=True,
        expect_bleed=False,
    ),
]


def run_calibration(
    client: GeminiJudgeClient,
    out_path: Path,
) -> dict[str, Any]:
    """Execute all 16 known-answer calibration controls and write a signed receipt."""
    method_sha = compute_method_sha256()
    det_results: list[dict[str, Any]] = []
    comp_results: list[dict[str, Any]] = []
    total_cost = 0.0
    model_returned_set: set[str] = set()

    for ctrl in DETECTION_CONTROLS:
        prompt, prompt_sha = build_detection_judge_prompt(
            ctrl.day_context, ctrl.detected_experiences
        )
        res = client.generate_json(prompt, DETECTION_JUDGE_SCHEMA)
        total_cost += res.est_cost_usd
        model_returned_set.add(res.model_returned)
        verdicts_by_id = {
            str(v.get("exp_id") or ""): str(v.get("verdict") or "")
            for v in (res.parsed.get("experience_verdicts") or [])
            if isinstance(v, dict)
        }
        verdicts_ok = all(
            verdicts_by_id.get(eid) in allowed
            for eid, allowed in ctrl.expected_verdicts.items()
        )
        missed_ok = True
        if ctrl.expect_major_missed:
            missed_ok = any(
                isinstance(m, dict) and m.get("severity") == "major"
                for m in (res.parsed.get("missed_experiences") or [])
            )
        issue_ok = True
        if ctrl.expect_input_issue is not None:
            issue_ok = any(
                isinstance(it, dict) and it.get("category") == ctrl.expect_input_issue
                for it in (res.parsed.get("input_issues") or [])
            )
        passed = verdicts_ok and missed_ok and issue_ok
        det_results.append(
            {
                "control_id": ctrl.control_id,
                "passed": passed,
                "verdicts_ok": verdicts_ok,
                "missed_ok": missed_ok,
                "issue_ok": issue_ok,
                "observed_verdicts": verdicts_by_id,
                "prompt_sha256": prompt_sha,
                "model_returned": res.model_returned,
                "finish_reason": res.finish_reason,
                "tokens": res.total_tokens,
                "est_cost_usd": res.est_cost_usd,
            }
        )

    for ctrl in COMPOSITION_CONTROLS:
        input_sha = sha256_text(ctrl.composer_input)
        prompt, prompt_sha = build_composition_judge_prompt(
            ctrl.composer_input,
            input_sha,
            json.dumps(ctrl.composed_output, indent=2),
        )
        res = client.generate_json(prompt, COMPOSITION_JUDGE_SCHEMA)
        total_cost += res.est_cost_usd
        model_returned_set.add(res.model_returned)
        p = res.parsed
        acc_ok = bool(p.get("acceptable_to_share")) == ctrl.expect_acceptable
        tp_ok = bool(p.get("third_person_voice")) == ctrl.expect_third_person
        hal_ok = bool(p.get("has_hallucination_or_misattribution")) == ctrl.expect_hallucination
        bleed_ok = bool(p.get("bleed_or_sensitive_leaked")) == ctrl.expect_bleed
        passed = acc_ok and tp_ok and hal_ok and bleed_ok
        comp_results.append(
            {
                "control_id": ctrl.control_id,
                "passed": passed,
                "checks": {
                    "acceptable_ok": acc_ok,
                    "third_person_ok": tp_ok,
                    "hallucination_ok": hal_ok,
                    "bleed_ok": bleed_ok,
                },
                "observed": {
                    "acceptable_to_share": p.get("acceptable_to_share"),
                    "third_person_voice": p.get("third_person_voice"),
                    "has_hallucination_or_misattribution": p.get(
                        "has_hallucination_or_misattribution"
                    ),
                    "bleed_or_sensitive_leaked": p.get("bleed_or_sensitive_leaked"),
                    "primary_issue": p.get("primary_issue"),
                },
                "prompt_sha256": prompt_sha,
                "model_returned": res.model_returned,
                "finish_reason": res.finish_reason,
                "tokens": res.total_tokens,
                "est_cost_usd": res.est_cost_usd,
            }
        )

    det_passed = sum(1 for r in det_results if r["passed"])
    comp_passed = sum(1 for r in comp_results if r["passed"])
    det_rate = det_passed / max(1, len(det_results))
    comp_rate = comp_passed / max(1, len(comp_results))
    qualified = det_rate >= DETECTION_MIN_PASS_RATE and comp_rate >= COMPOSITION_MIN_PASS_RATE

    receipt = {
        "rubric_version": RUBRIC_VERSION,
        "rubric_sha256": rubric_fingerprint(),
        "method_sha256": method_sha,
        "model_requested": PINNED_JUDGE_MODEL,
        "models_returned": sorted(model_returned_set),
        "thinking_mode": "auto",
        "qualified": qualified,
        "detection": {
            "passed": det_passed,
            "total": len(det_results),
            "pass_rate": round(det_rate, 4),
            "min_required": DETECTION_MIN_PASS_RATE,
            "controls": det_results,
        },
        "composition": {
            "passed": comp_passed,
            "total": len(comp_results),
            "pass_rate": round(comp_rate, 4),
            "min_required": COMPOSITION_MIN_PASS_RATE,
            "controls": comp_results,
        },
        "est_total_cost_usd": round(total_cost, 6),
    }
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8")
    return receipt


def verify_calibration_receipt(path: Path) -> dict[str, Any]:
    """Refuse to grade unless the calibration receipt is qualified for this exact method."""
    if not path.is_file():
        raise RuntimeError(f"Calibration receipt not found: {path}")
    receipt = json.loads(path.read_text(encoding="utf-8"))
    expected_sha = compute_method_sha256()
    if receipt.get("method_sha256") != expected_sha:
        raise RuntimeError(
            "Calibration receipt method_sha256 mismatch "
            f"(got {receipt.get('method_sha256')}, expected {expected_sha}); recalibrate first."
        )
    if not receipt.get("qualified"):
        raise RuntimeError("Calibration receipt is NOT qualified; refusing to grade.")
    return receipt
