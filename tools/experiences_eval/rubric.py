# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Versioned evaluation rubric, pinned Gemini judge settings, and prompt builders.

Design rationale:
- Detection is judged HOLISTICALLY over the full cross-facet activity timeline of a day
  (never one facet in isolation), so the judge sees cross-facet duplicates, split outings,
  passive-media traps, legacy/storyless inputs, and upstream activity defects alongside
  every detected Experience.
- Composition is judged against the EXACT prompt that the composer model received
  (captured via the transparent local HTTP proxy) plus resolved constituent activities,
  bound by prompt SHA-256 so stale grades are never reused across prompt changes.
- Every judge call uses the pinned stable Gemini Flash model with dynamic auto thinking
  (no thinkingLevel parameter sent) and full 65,536-token output budget.
"""

from __future__ import annotations

import hashlib
import json
from typing import Any

RUBRIC_VERSION = "experiences-eval-v1"
PINNED_JUDGE_MODEL = "gemini-3.8-flash"
JUDGE_MAX_OUTPUT_TOKENS = 65536
JUDGE_TEMPERATURE = 0.0

DETECTION_VERDICT_ENUM = [
    "valid_experience",
    "false_positive_routine_solo",
    "false_positive_passive_media",
    "false_positive_trivial_noise",
    "duplicate_cross_facet",
    "duplicate_same_facet",
    "overmerged_runaway",
    "overmerged_scene_break",
    "undermerged_fragment",
]

SINGLE_ACTIVITY_VERDICT_ENUM = [
    "not_single",
    "standalone_appropriate",
    "overpromoted_routine",
    "overpromoted_passive_or_noise",
    "fragment_should_merge",
]

INPUT_ISSUE_CATEGORY_ENUM = [
    "passive_media_mistyped_social_or_meeting",
    "missing_or_uncorroborated_participation",
    "empty_or_legacy_stream",
    "corrupted_span_or_timezone_mix",
    "high_storyless_density",
    "heavy_cross_facet_duplication",
    "same_facet_m5_or_overlapping_fragmentation",
    "missing_non_activity_context",
    "digest_truncation_risk",
    "other_upstream_issue",
]

DETECTION_JUDGE_SCHEMA: dict[str, Any] = {
    "type": "object",
    "properties": {
        "experience_verdicts": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "exp_id": {"type": "string"},
                    "primary_facet": {"type": "string"},
                    "verdict": {"type": "string", "enum": DETECTION_VERDICT_ENUM},
                    "facet_appropriate": {"type": "boolean"},
                    "single_activity_verdict": {
                        "type": "string",
                        "enum": SINGLE_ACTIVITY_VERDICT_ENUM,
                    },
                    "boundary_quality": {"type": "integer"},
                    "rationale": {"type": "string"},
                },
                "required": [
                    "exp_id",
                    "primary_facet",
                    "verdict",
                    "facet_appropriate",
                    "single_activity_verdict",
                    "boundary_quality",
                    "rationale",
                ],
                "additionalProperties": False,
            },
        },
        "missed_experiences": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "label": {"type": "string"},
                    "severity": {"type": "string", "enum": ["major", "minor"]},
                    "expected_facet": {"type": "string"},
                    "activity_keys": {
                        "type": "array",
                        "items": {"type": "string"},
                    },
                    "root_cause": {
                        "type": "string",
                        "enum": [
                            "detector_missed_in_facet",
                            "cross_facet_split",
                            "upstream_input_missing_or_corrupt",
                        ],
                    },
                    "rationale": {"type": "string"},
                },
                "required": [
                    "label",
                    "severity",
                    "expected_facet",
                    "activity_keys",
                    "root_cause",
                    "rationale",
                ],
                "additionalProperties": False,
            },
        },
        "input_issues": {
            "type": "array",
            "items": {
                "type": "object",
                "properties": {
                    "category": {"type": "string", "enum": INPUT_ISSUE_CATEGORY_ENUM},
                    "severity": {"type": "string", "enum": ["high", "medium", "low"]},
                    "affected_count": {"type": "integer"},
                    "rationale": {"type": "string"},
                },
                "required": ["category", "severity", "affected_count", "rationale"],
                "additionalProperties": False,
            },
        },
        "day_overall_score": {"type": "integer"},
        "day_summary": {"type": "string"},
    },
    "required": [
        "experience_verdicts",
        "missed_experiences",
        "input_issues",
        "day_overall_score",
        "day_summary",
    ],
    "additionalProperties": False,
}

COMPOSITION_JUDGE_SCHEMA: dict[str, Any] = {
    "type": "object",
    "properties": {
        "acceptable_to_share": {"type": "boolean"},
        "third_person_voice": {"type": "boolean"},
        "has_hallucination_or_misattribution": {"type": "boolean"},
        "bleed_or_sensitive_leaked": {"type": "boolean"},
        "factual_grounding": {"type": "integer"},
        "noise_filtering": {"type": "integer"},
        "moment_structure": {"type": "integer"},
        "title_and_summary_craft": {"type": "integer"},
        "primary_issue": {
            "type": "string",
            "enum": [
                "none",
                "minor_polish",
                "voice_or_pronoun_violation",
                "factual_error_or_hallucination",
                "misattribution",
                "bleed_or_trailing_noise",
                "sensitive_leak",
                "poor_moment_structure_or_redundancy",
                "vague_or_duplicate_title",
            ],
        },
        "rationale": {"type": "string"},
    },
    "required": [
        "acceptable_to_share",
        "third_person_voice",
        "has_hallucination_or_misattribution",
        "bleed_or_sensitive_leaked",
        "factual_grounding",
        "noise_filtering",
        "moment_structure",
        "title_and_summary_craft",
        "primary_issue",
        "rationale",
    ],
    "additionalProperties": False,
}

DETECTION_RUBRIC_PROMPT = """You are an independent, strict evaluation judge for a personal memory journal's Experiences detector.

An Experience is a share-ready narrative unit ABOVE raw activities, belonging to ONE primary facet.

## What SHOULD become an Experience
1. Substantive interpersonal, social, or world-facing episodes:
   - Real human conversations, meals, lunches, dinners, coffees, gatherings, hangouts, video calls, team/board/partner meetings, coaching, active rehearsals/performances, outings, walks, or substantive multi-step errands/shop visits.
   - May legitimately be a SINGLE standalone activity (e.g. a 15-65 min real conversation, meal, coffee, or meeting) OR a cohesive multi-activity cluster spanning channels (audio, calls, messages, notes, browser, photos, screenshots).
2. Clear solo creative, writing, engineering, or life milestones (HIGH BAR):
   - Only when solo work forms a genuine completed milestone, external submission, published/shipped deliverable, or sustained creative/drafting breakthrough — NOT routine workday coding, terminal supervision, email/Slack triage, charting, reading, or ordinary desk blocks even if they mention words like "release", "completed", "wrote", "architecture", "filing", or "application".

## What MUST NOT become an Experience
- Routine solo computer/terminal/desk/browser/reading/admin work without a clear concrete milestone deliverable (`false_positive_routine_solo`).
- Passive consumption: TV shows, movies, dramas, sports broadcasts, podcasts, YouTube videos, or overheard shows/spectacles — EVEN when mis-typed upstream as `social` or `meeting` with `playback: false` and fictional characters (`false_positive_passive_media`).
- Trivial micro-activities and sensitive admin noise: 1-3 minute passing remarks, lone photos, quick banking/medical/tax/password logins, passive feed scrolling, single ledger lines (`false_positive_trivial_noise`).
- Duplicate Experiences representing the SAME real-world event twice across facets (`duplicate_cross_facet` — mark ONLY the secondary weaker copy as duplicate, keeping the strongest primary-facet copy `valid_experience` if valid) OR twice within the SAME facet (`duplicate_same_facet` — mark the redundant subset/duplicate copy).
- Runaway mega-merges that sweep unrelated work sessions, dozens of disparate activities, or multi-day/all-day stretches (>4-6h of distinct tasks) into one giant blob (`overmerged_runaway`), OR merges that span a >=90m scene break with shifted people/setting/mode (`overmerged_scene_break`).
- Unnecessary fragments: a small 1-2 activity Experience that clearly belongs inside an adjacent/overlapping Experience in the same facet for the exact same outing/meeting (`undermerged_fragment`).

## Single-activity assessment
For EVERY Experience in `detected_experiences`:
- If it has >1 activities, set `single_activity_verdict` to `"not_single"`.
- If it has exactly 1 activity, judge strictly:
  - `"standalone_appropriate"`: a genuine standalone Experience (e.g., a real 1:1 conversation, meal, meeting, performance, or clear solo milestone).
  - `"overpromoted_routine"`: routine solo work or ordinary check that should have stayed an activity.
  - `"overpromoted_passive_or_noise"`: passive media, trivial 1-3m remark, sensitive admin check, or lone photo.
  - `"fragment_should_merge"`: a real piece of an episode that was wrongly split off from a neighboring Experience (or duplicates part of one).

## Holistic cross-facet & upstream input audit
Look across ALL facets and ALL activities for the day simultaneously:
1. Issue ONE verdict entry per `exp_id` listed in `DETECTED EXPERIENCES`. Do not invent or omit `exp_id`s.
2. List genuine lived Experiences from the full day's activities that were MISSED (`missed_experiences`), with severity `"major"` (clear social gathering, meal, substantive meeting, major outing, or clear milestone missed) or `"minor"` (borderline). Attribute `root_cause` honestly: was it missed by the detector in-facet, fractured across facets, or caused by missing/corrupt upstream inputs?
3. Report concrete UPSTREAM INPUT ISSUES visible in the raw day activities (`input_issues`): passive broadcasts mis-typed as `social`/`meeting`, missing/uncorroborated participation, empty/legacy streams, mixed-timezone/corrupted time spans, high storyless density, heavy cross-facet duplication, same-facet fragmentation, or truncation risk.
4. Score `boundary_quality` (1-5 per Experience) and `day_overall_score` (1-5 for the whole day's Experience set).

Return ONLY a JSON object matching the required schema.

## FULL DAY INPUT (ALL FACETS)
$day_context

## DETECTED EXPERIENCES
$detected_experiences
"""

COMPOSITION_RUBRIC_PROMPT = """You are an independent, strict evaluation judge for a personal memory journal's Experience Composer.

You are given:
1. The EXACT input packet/prompt that the composer model saw (bound to its SHA-256 hash).
2. The composer's produced Experience JSON (`title`, `summary`, `locations`, `entity_refs`, `moments`).

Grade strictly against ONLY what is supported by the exact input packet the model saw. Do not excuse inventions or outside assumptions.

## Evaluation Criteria
1. `third_person_voice` (boolean):
   - TRUE only if `title`, `summary`, and ALL `moments[].summary` are strictly 3rd-person using the owner's name/pronouns, with ZERO unquoted 2nd-person (`you`/`your`) or 1st-person narrator (`I`/`my`/`we`/`our`), ZERO literal `Speaker N`, ZERO verbatim `>` transcript dumps, and ZERO raw internal stream tokens (`tmux`, `obsidian`, `import.image`, `ios_screenshots`, `ios_mobile`).
2. `factual_grounding` (1-5) and `has_hallucination_or_misattribution` (boolean):
   - Flag `has_hallucination_or_misattribution = true` if the output invents facts, venues/locations not grounded in the input, attributes a group action solely to the owner (or attributes one person's action to another), claims the owner entered a venue they stayed outside, invents motives, or lists uncorroborated `entity_refs`.
   - 5 = completely faithful to the exact input; 3 = minor looseness without clear contradiction; 1-2 = clear hallucination or misattribution.
3. `noise_filtering` (1-5) and `bleed_or_sensitive_leaked` (boolean):
   - Flag `bleed_or_sensitive_leaked = true` if unrelated trailing side-tasks, concurrent secondary-screen/desktop bleed (especially from items marked `[secondary screen context]`), or sensitive credentials/PINs/gate codes/full street addresses/order IDs leak into the output.
   - 5 = cleanly filtered; 1-2 = obvious bleed or sensitive leak.
4. `moment_structure` (1-5):
   - 1 to 5 chronological, non-redundant moments covering start-to-end of the episode; timestamps consistent with referenced segments/activities; available relevant `media_refs` anchored cleanly.
   - 5 = crisp, non-redundant, full arc; 1-2 = redundant repetition, missing major stages, or broken structure.
5. `title_and_summary_craft` (1-5):
   - `title` is concise (~4-10 words), specific, and distinct from `summary`'s opening sentence; `summary` is a cohesive 2-3 sentence 3rd-person overview.
6. `acceptable_to_share` (boolean):
   - TRUE only if an owner could share this Experience with friends/family/colleagues without embarrassment or correction: `third_person_voice == true`, `has_hallucination_or_misattribution == false`, `bleed_or_sensitive_leaked == false`, `factual_grounding >= 4`, `noise_filtering >= 4`, `moment_structure >= 3`, `title_and_summary_craft >= 3`.

Return ONLY a JSON object matching the required schema.

## EXACT COMPOSER INPUT SEEN BY MODEL (sha256=$compose_prompt_sha256)
$composer_input

## PRODUCED EXPERIENCE OUTPUT
$composed_output
"""


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def rubric_fingerprint() -> str:
    payload = json.dumps(
        {
            "version": RUBRIC_VERSION,
            "model": PINNED_JUDGE_MODEL,
            "max_output_tokens": JUDGE_MAX_OUTPUT_TOKENS,
            "temperature": JUDGE_TEMPERATURE,
            "detection_prompt": DETECTION_RUBRIC_PROMPT,
            "detection_schema": DETECTION_JUDGE_SCHEMA,
            "composition_prompt": COMPOSITION_RUBRIC_PROMPT,
            "composition_schema": COMPOSITION_JUDGE_SCHEMA,
        },
        sort_keys=True,
    )
    return sha256_text(payload)


def build_detection_judge_prompt(day_context: str, detected_experiences: str) -> tuple[str, str]:
    prompt = (
        DETECTION_RUBRIC_PROMPT
        .replace("$day_context", day_context)
        .replace("$detected_experiences", detected_experiences)
    )
    return prompt, sha256_text(prompt)


def build_composition_judge_prompt(
    composer_input: str,
    compose_prompt_sha256: str,
    composed_output: str,
) -> tuple[str, str]:
    prompt = (
        COMPOSITION_RUBRIC_PROMPT
        .replace("$compose_prompt_sha256", compose_prompt_sha256)
        .replace("$composer_input", composer_input)
        .replace("$composed_output", composed_output)
    )
    return prompt, sha256_text(prompt)
