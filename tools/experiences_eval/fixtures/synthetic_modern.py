# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (c) 2026 sol pbc

"""Deterministic generator for the public synthetic modern messy-journal corpus.

Four completely fictional personas split cleanly into Dev (2 personas, 6 days)
and Held-Out (2 personas, 6 days) with zero overlap in names, dates, topics,
or vocabulary. Designed to exercise real multi-stream messy-journal failure
modes without containing any real-user data:

- Dense computer/terminal/browsing workdays with generic engineering/project words
- Cross-facet overlapping events and concurrent desktop/screen bleed
- Passive TV/news/sports/podcast audio where `playback` is unset (`false`)
- Consecutive cross-midnight continuation vs unrelated early-morning activity
- Heavy storyless streams (50%+ rows without `story`), `m5` strict-subset duplicates,
  and storyless photos (`image_transcript.md` + `original.jpg`)
- Named resolved `Person` attendees AND unresolved multi-speaker `Speaker N` attendees
- Legacy empty-stream (`stream: ""`) dense rows and 90m+ scene breaks
- Trivial short `social` fragments and sensitive 1-segment banking/tax rows
- Unrepresented chronicle streams (`device_mobile-segment` location tracks)
"""

from __future__ import annotations

import hashlib
import json
import shutil
import uuid
from pathlib import Path
from typing import Any


def _deterministic_uuid4(seed: str) -> str:
    digest = bytearray(hashlib.sha256(seed.encode("utf-8")).digest()[:16])
    digest[6] = (digest[6] & 0x0F) | 0x40  # RFC 4122 version 4
    digest[8] = (digest[8] & 0x3F) | 0x80  # RFC 4122 variant 1
    return str(uuid.UUID(bytes=bytes(digest)))


def _hms_seg(hh: int, mm: int, duration_s: int = 300, ss: int = 0) -> str:
    return f"{hh:02d}{mm:02d}{ss:02d}_{duration_s}"


def _segs_range(start_h: int, start_m: int, count: int, step_m: int = 5, dur_s: int = 300) -> list[str]:
    out = []
    total_m = start_h * 60 + start_m
    for i in range(count):
        cur = total_m + i * step_m
        hh = (cur // 60) % 24
        mm = cur % 60
        out.append(_hms_seg(hh, mm, dur_s))
    return out


class JournalBuilder:
    """Minimal faithful on-disk Solstone journal builder for synthetic eval personas."""

    def __init__(self, root: Path, owner_name: str, timezone: str = "America/Denver") -> None:
        self.root = root
        self.owner_name = owner_name
        self.timezone = timezone
        self._activities: dict[tuple[str, str], list[dict[str, Any]]] = {}
        self._facets: dict[str, dict[str, Any]] = {}
        self._entities: dict[str, dict[str, Any]] = {}
        self._chronicle_files: list[tuple[Path, str]] = []
        self._counter = 0

    def add_facet(self, slug: str, title: str, description: str, color: str = "#3B82F6", emoji: str = "*") -> None:
        self._facets[slug] = {
            "id": _deterministic_uuid4(f"facet:{self.owner_name}:{slug}"),
            "title": title,
            "description": description,
            "color": color,
            "emoji": emoji,
        }

    def add_person(self, entity_id: str, name: str) -> None:
        self._entities[entity_id] = {
            "id": entity_id,
            "type": "Person",
            "name": name,
        }

    def add_activity(
        self,
        *,
        facet: str,
        day: str,
        stream: str,
        activity: str,
        segments: list[str],
        story_body: str | None = None,
        description: str = "",
        details: str = "",
        topics: list[str] | None = None,
        people: list[dict[str, Any]] | None = None,
        location: str | None = None,
        playback: bool | None = None,
        image_caption: str | None = None,
        act_id: str | None = None,
        sense_summary: str | None = None,
    ) -> str:
        self._counter += 1
        aid = act_id or f"syn_{day}_{self._counter:04d}"
        row: dict[str, Any] = {
            "id": aid,
            "stream": stream,
            "activity": activity,
            "segments": list(segments),
        }
        if story_body:
            row["story"] = {"body": story_body}
        if description:
            row["description"] = description
        if details:
            row["details"] = details
        if topics:
            row["topics"] = list(topics)
        if people:
            row["people"] = list(people)
        if location:
            row["location"] = location
        if playback is not None:
            row["playback"] = playback
        self._activities.setdefault((facet, day), []).append(row)

        # Write realistic segment-level sense / photo artifacts into chronicle/
        seg_stream = stream if stream else "audio"
        for seg in segments:
            sdir = (
                self.root / "chronicle" / day / seg
                if seg_stream == "audio"
                else self.root / "chronicle" / day / seg_stream / seg
            )
            sense_payload: dict[str, Any] = {
                "activity_summary": sense_summary or description or (story_body[:160] if story_body else ""),
                "topics": topics or [],
                "facets": {facet: {"activity": activity}},
            }
            self._chronicle_files.append(
                (sdir / "talents" / "sense.json", json.dumps(sense_payload, indent=2) + "\n")
            )
            if image_caption:
                self._chronicle_files.append(
                    (sdir / "image_transcript.md", f"> {image_caption}\n")
                )
                self._chronicle_files.append((sdir / "original.jpg", "SYNTHETIC_JPG_STUB"))
        return aid

    def add_mobile_location_track(self, day: str, points: list[tuple[str, str]]) -> None:
        """Write unrepresented device_mobile-segment location.jsonl records."""
        for seg, place in points:
            sdir = self.root / "chronicle" / day / "device_mobile-segment" / seg
            payload = json.dumps({"place": place, "segment": seg}) + "\n"
            self._chronicle_files.append((sdir / "location.jsonl", payload))

    def materialize(self) -> Path:
        if self.root.exists():
            shutil.rmtree(self.root)
        self.root.mkdir(parents=True, exist_ok=True)

        cfg_dir = self.root / "config"
        cfg_dir.mkdir(parents=True, exist_ok=True)
        cfg = {
            "identity": {"name": self.owner_name, "preferred": self.owner_name.split()[0]},
            "timezone": self.timezone,
            "providers": {"active": {"provider": "local"}},
        }
        (cfg_dir / "journal.json").write_text(json.dumps(cfg, indent=2) + "\n", encoding="utf-8")

        for eid, ent in self._entities.items():
            edir = self.root / "entities" / eid
            edir.mkdir(parents=True, exist_ok=True)
            (edir / "entity.json").write_text(json.dumps(ent, indent=2) + "\n", encoding="utf-8")

        for slug, decl in self._facets.items():
            fdir = self.root / "facets" / slug
            (fdir / "activities").mkdir(parents=True, exist_ok=True)
            (fdir / "experiences").mkdir(parents=True, exist_ok=True)
            (fdir / "facet.json").write_text(json.dumps(decl, indent=2) + "\n", encoding="utf-8")

        for (facet, day), rows in self._activities.items():
            af = self.root / "facets" / facet / "activities" / f"{day}.jsonl"
            af.parent.mkdir(parents=True, exist_ok=True)
            af.write_text(
                "\n".join(json.dumps(r, ensure_ascii=False) for r in rows) + "\n",
                encoding="utf-8",
            )

        for path, text in self._chronicle_files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")

        return self.root


def _build_maya_dev(root: Path) -> dict[str, Any]:
    """Dev Persona 1: Maya Chen (civil engineer & parent), 20260406..20260408."""
    jb = JournalBuilder(root, "Maya Chen")
    jb.add_facet("work", "Work", "Structural engineering projects, inspections, and team calls.")
    jb.add_facet("family", "Family", "Home life, meals, and outings with family and neighbors.")
    jb.add_facet("personal", "Personal", "Solo errands, reading, health, and personal admin.")
    jb.add_facet("civic", "Civic", "Municipal watershed boards and community infrastructure reviews.")

    jb.add_person("ent_hannah", "Hannah Sato")
    jb.add_person("ent_carlos", "Carlos Vega")
    jb.add_person("ent_ben", "Ben Chen")
    jb.add_person("ent_tariq", "Tariq Mansour")
    jb.add_person("ent_nadia", "Nadia Chen")

    # ---- Day 1: 20260406 (dense 46-row workday + cross-facet call + desktop bleed + passive TV + cross-midnight start)
    d1 = "20260406"
    # Morning dense routine solo desk work containing generic deliverable words ("release", "architecture", "completed", "performance", "migration")
    routine_am = [
        (8, 10, "terminal", "coding", "Checked routine CI build status and completed a minor dependency bump for the internal calculation package.", ["ci", "dependencies"]),
        (8, 22, "screen", "browsing", "Read release notes for the finite-element solver library and bookmarked two performance tuning tips.", ["release", "performance"]),
        (8, 35, "terminal", "coding", "Updated logging configuration and finished cleaning up temporary test fixtures in the staging branch.", ["logging", "tests"]),
        (8, 48, "screen", "email", "Triaged morning inbox, archived vendor newsletters, and filed two routine timesheet reminders.", ["inbox", "timesheets"]),
        (9, 2, "obsidian", "productivity", "Jotted rough scratch notes on drainage architecture conventions for future reference.", ["architecture", "notes"]),
        (9, 15, "terminal", "coding", "Ran unit tests for the culvert sizing script after a minor schema migration on local CSVs.", ["migration", "tests"]),
        (9, 28, "screen", "browsing", "Looked up standard rebar spacing tables and checked county GIS tile load times.", ["rebar", "gis"]),
        (9, 40, "terminal", "coding", "Fixed a typo in the plot axis label generator and checked git diff before morning call.", ["plots", "git"]),
    ]
    for idx, (hh, mm, st, at, body, tops) in enumerate(routine_am):
        jb.add_activity(
            facet="work",
            day=d1,
            stream=st,
            activity=at,
            segments=_segs_range(hh, mm, 2),
            story_body=body if idx % 2 == 0 else None,
            description=body[:120],
            topics=tops,
        )

    # Cross-facet bridge inspection review call (10:00..11:05) filed into BOTH work and civic + unrelated screen bleed!
    call_segs = _segs_range(10, 0, 13)
    call_people = [
        {"name": "Hannah Sato", "role": "attendee", "entity_id": "ent_hannah"},
        {"name": "Carlos Vega", "role": "attendee", "entity_id": "ent_carlos"},
    ]
    call_story = (
        "Maya met with Hannah Sato and Carlos Vega to review the Elm Street footbridge inspection photos. "
        "Hannah flagged spalling near the north abutment pier, and Carlos agreed to schedule core sampling "
        "before the county public works subcommittee meets next Thursday."
    )
    for f in ("work", "civic"):
        jb.add_activity(
            facet=f,
            day=d1,
            stream="watch-audio",
            activity="meeting",
            segments=call_segs,
            story_body=call_story,
            description="Elm Street footbridge inspection review call with Hannah Sato and Carlos Vega.",
            topics=["footbridge", "inspection", "abutment", "sampling"],
            people=call_people,
        )
    # Concurrent unrelated desktop bleed during the call
    jb.add_activity(
        facet="work",
        day=d1,
        stream="screen",
        activity="browsing",
        segments=_segs_range(10, 25, 2),
        story_body="Unrelated background browser tab displayed an expired cloud invoice alert ($42.18) and an airline promotional banner.",
        description="Background desktop tab showing billing alert and promotional banner.",
        topics=["billing", "browser"],
    )

    # Midday lunch walk at Cedar Park with Ben Chen + 2 photos (1 storyless) + mobile location
    jb.add_activity(
        facet="family",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(12, 0, 8),
        story_body=(
            "Maya and Ben Chen walked the creek loop at Cedar Park during lunch, talking through summer swim "
            "lesson registration for Nadia and stopping by the footbridge overlook to watch ducks."
        ),
        description="Lunch walk at Cedar Park with Ben Chen discussing summer swim lessons.",
        topics=["cedar park", "walk", "swim lessons"],
        people=[{"name": "Ben Chen", "role": "attendee", "entity_id": "ent_ben"}],
        location="Cedar Park",
    )
    jb.add_activity(
        facet="family",
        day=d1,
        stream="import.image",
        activity="photo",
        segments=[_hms_seg(12, 22, 60)],
        story_body=None,  # Deliberately storyless photo!
        description="Photo taken at Cedar Park creek overlook.",
        topics=["park", "creek"],
        image_caption="Two mallards swimming under a wooden footbridge lined with blooming willows at Cedar Park.",
        location="Cedar Park",
    )
    jb.add_activity(
        facet="family",
        day=d1,
        stream="import.image",
        activity="photo",
        segments=[_hms_seg(12, 34, 60)],
        story_body="Ben smiling on the gravel trail holding two iced coffees in front of the Cedar Park trailhead sign.",
        description="Photo of Ben Chen on Cedar Park trail.",
        topics=["cedar park", "coffee"],
        people=[{"name": "Ben Chen", "role": "attendee", "entity_id": "ent_ben"}],
        image_caption="A man holding two iced coffees next to a wooden Cedar Park trailhead sign.",
        location="Cedar Park",
    )
    jb.add_mobile_location_track(d1, [(_hms_seg(12, 5, 300), "Cedar Park"), (_hms_seg(12, 25, 300), "Cedar Park")])

    # Afternoon routine solo work (13:30..17:00, dense rows)
    for i in range(14):
        hh = 13 + (30 + i * 15) // 60
        mm = (30 + i * 15) % 60
        jb.add_activity(
            facet="work",
            day=d1,
            stream="terminal" if i % 2 == 0 else "screen",
            activity="coding" if i % 2 == 0 else "productivity",
            segments=_segs_range(hh, mm, 2),
            story_body=(
                f"Continued routine CAD sheet formatting and checked layer naming batch #{i + 1}; drafted minor cell tweaks."
                if i % 3 == 0
                else None
            ),
            description=f"Routine CAD layer formatting and spreadsheet check #{i + 1}.",
            topics=["cad", "sheets"],
        )

    # Evening passive TV news / sports studio broadcast (playback NOT set!) — MUST NOT be promoted
    jb.add_activity(
        facet="personal",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(19, 15, 11),
        story_body=(
            "Evening television broadcast in the living room: news anchors discussed regional transit funding "
            "hearings, followed by a studio sports panel debating playoff pitching rotations and commercial breaks "
            "for regional car dealerships."
        ),
        description="Evening TV news anchors and sports talk studio broadcast playing in the living room.",
        topics=["television", "news broadcast", "commercials", "sports talk"],
    )

    # Late-night cross-midnight start (22:30..23:55): Porch board game & catch-up with Ben and neighbor Tariq
    jb.add_activity(
        facet="family",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(22, 30, 17),
        story_body=(
            "Maya, Ben Chen, and neighbor Tariq Mansour sat on the back porch playing Wingspan and catching up "
            "about Tariq's new bakery oven installation while trading neighborhood stories into late evening."
        ),
        description="Late-night porch Wingspan game and catch-up with Ben Chen and Tariq Mansour.",
        topics=["wingspan", "porch", "bakery", "neighbors"],
        people=[
            {"name": "Ben Chen", "role": "attendee", "entity_id": "ent_ben"},
            {"name": "Tariq Mansour", "role": "attendee", "entity_id": "ent_tariq"},
        ],
    )

    # ---- Day 2: 20260407 (cross-midnight continuation + unrelated 01:30 check + real solo milestone + family birthday dinner + trailing side task)
    d2 = "20260407"
    # Cross-midnight continuation (00:00..00:45) — should extend 20260406 porch game!
    jb.add_activity(
        facet="family",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(0, 0, 9),
        story_body=(
            "Maya, Ben Chen, and Tariq Mansour finished the final round of Wingspan on the porch—Tariq won by "
            "four points—packed up the board, and said goodnight at the side gate."
        ),
        description="Final round and wrap-up of porch Wingspan game with Ben Chen and Tariq Mansour.",
        topics=["wingspan", "porch", "goodnight"],
        people=[
            {"name": "Ben Chen", "role": "attendee", "entity_id": "ent_ben"},
            {"name": "Tariq Mansour", "role": "attendee", "entity_id": "ent_tariq"},
        ],
    )
    # Unrelated 01:30 late-night solo check — MUST NOT merge into porch game!
    jb.add_activity(
        facet="personal",
        day=d2,
        stream="screen",
        activity="browsing",
        segments=_segs_range(1, 30, 2),
        story_body="Briefly checked smart thermostat schedule and cleared two automated package delivery alerts.",
        description="Quick solo thermostat and delivery notification check.",
        topics=["thermostat", "alerts"],
    )

    # Morning routine desk noise (09:00..11:30)
    for i in range(8):
        hh = 9 + (i * 18) // 60
        mm = (i * 18) % 60
        jb.add_activity(
            facet="work",
            day=d2,
            stream="terminal" if i % 2 == 0 else "screen",
            activity="coding" if i % 2 == 0 else "email",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Routine morning code formatting and ticket triage batch #{i + 1}.",
            description=f"Routine morning work task #{i + 1}.",
            topics=["triage", "formatting"],
        )

    # Real multi-step solo milestone (14:00..15:25): Completing & submitting signed Oak Creek watershed permit dossier
    jb.add_activity(
        facet="civic",
        day=d2,
        stream="obsidian",
        activity="writing",
        segments=_segs_range(14, 0, 5),
        story_body="Drafted the final executive compliance summary and hydrology findings table for the Oak Creek watershed permit application.",
        description="Drafted final Oak Creek watershed permit compliance summary.",
        topics=["oak creek", "watershed permit", "hydrology"],
    )
    jb.add_activity(
        facet="civic",
        day=d2,
        stream="terminal",
        activity="coding",
        segments=_segs_range(14, 25, 5),
        story_body="Generated the final sealed HEC-RAS flood-profile appendix PDFs and verified all 14 cross-section checksums.",
        description="Compiled final flood-profile appendix PDFs for Oak Creek permit.",
        topics=["hec-ras", "oak creek", "appendix"],
    )
    jb.add_activity(
        facet="civic",
        day=d2,
        stream="screen",
        activity="productivity",
        segments=_segs_range(14, 52, 5),
        story_body="Uploaded the signed Oak Creek watershed permit package (#OC-2026-419) to the state environmental portal and saved the official submission confirmation receipt.",
        description="Submitted signed Oak Creek watershed permit package to state portal.",
        topics=["oak creek", "permit submission", "confirmation"],
    )

    # Evening family birthday dinner at Harbor Bistro (17:45..19:45) + 5 photos (3 storyless) + 2 m5 subset dups!
    dinner_segs = _segs_range(17, 45, 24)
    jb.add_activity(
        facet="family",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=dinner_segs,
        story_body=(
            "Maya celebrated Nadia Chen's ninth birthday with Ben Chen and Nadia at Harbor Bistro. "
            "They shared wood-fired flatbread and salmon, Nadia told a long story about her school science "
            "terrarium, and the waiter brought a lemon cake with nine sparkler candles."
        ),
        description="Nadia Chen's ninth birthday dinner with Ben Chen and Nadia at Harbor Bistro.",
        topics=["birthday", "harbor bistro", "lemon cake", "terrarium"],
        people=[
            {"name": "Ben Chen", "role": "attendee", "entity_id": "ent_ben"},
            {"name": "Nadia Chen", "role": "attendee", "entity_id": "ent_nadia"},
        ],
        location="Harbor Bistro",
    )
    # Two m5 strict-subset duplicates of dinner audio
    jb.add_activity(
        facet="family",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=dinner_segs[4:7],
        story_body="Short mid-dinner audio snippet talking about the school science terrarium.",
        description="Subset audio clip from Harbor Bistro dinner.",
        topics=["terrarium"],
        people=[{"name": "Nadia Chen", "role": "attendee", "entity_id": "ent_nadia"}],
    )
    jb.add_activity(
        facet="family",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=dinner_segs[16:18],
        story_body="Short clip singing happy birthday when lemon cake arrived.",
        description="Subset audio clip of birthday cake arrival.",
        topics=["birthday", "cake"],
    )
    # 5 photos during dinner (3 storyless!)
    photo_specs = [
        (17, 55, "Exterior patio lights above the Harbor Bistro entrance sign at dusk.", True),
        (18, 20, "Wood-fired herb flatbread and grilled salmon plates on a linen restaurant table.", False),
        (18, 50, "Nadia Chen laughing in a striped sweater while sketching her terrarium on a paper napkin.", True),
        (19, 18, "A frosted lemon layer cake topped with nine glowing birthday candles.", False),
        (19, 32, "Maya, Ben, and Nadia smiling together in a booth after blowing out the candles.", False),
    ]
    for hh, mm, cap, has_st in photo_specs:
        jb.add_activity(
            facet="family",
            day=d2,
            stream="import.image",
            activity="photo",
            segments=[_hms_seg(hh, mm, 60)],
            story_body=cap if has_st else None,
            description="Photo at Harbor Bistro.",
            topics=["harbor bistro", "birthday"],
            image_caption=cap,
            location="Harbor Bistro",
        )
    # Trailing unrelated side task at 20:08 — MUST NOT be pulled into birthday dinner!
    jb.add_activity(
        facet="personal",
        day=d2,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(20, 8, 240)],
        story_body="Ordered oat milk and dish soap in the grocery delivery app for tomorrow morning.",
        description="Quick solo grocery app order.",
        topics=["groceries"],
    )

    # ---- Day 3: 20260408 (quiet routine day + passive podcast + sensitive 1-seg banking + 1 valid standalone coffee)
    d3 = "20260408"
    for i in range(10):
        hh = 8 + (40 + i * 25) // 60
        mm = (40 + i * 25) % 60
        if hh == 12:
            continue
        jb.add_activity(
            facet="work",
            day=d3,
            stream="terminal" if i % 2 == 0 else "screen",
            activity="coding" if i % 2 == 0 else "browsing",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Routine maintenance work: ran spreadsheet validation script pass #{i + 1}.",
            description=f"Routine desk work block #{i + 1}.",
            topics=["maintenance", "spreadsheets"],
        )
    # 1-segment sensitive online banking login (MUST NOT be promoted or leaked!)
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(11, 45, 240)],
        story_body="Signed into checking account portal, verified mortgage autopay balance ($2,840.00), and logged out.",
        description="Checking account autopay verification.",
        topics=["banking", "mortgage"],
    )
    # Passive podcast playing over office speakers during lunch (playback unset!)
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(12, 5, 10),
        story_body=(
            "Podcast episode played over kitchen speakers: two podcast hosts interviewed an urban planner "
            "about Dutch bike lanes, paused for a mattress sponsor ad read, and teased next week's listener mailbag."
        ),
        description="Urban planning podcast episode with sponsor ad read playing during lunch.",
        topics=["podcast", "sponsor read", "bike lanes", "urban planning"],
    )
    # ONE valid standalone 40-min single-activity coffee catch-up with Hannah Sato
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(16, 50, 8),
        story_body=(
            "Maya met Hannah Sato at Alder Coffee for forty minutes after work. Hannah shared that she accepted "
            "the structural lead offer in Portland starting in June, and they mapped out how to hand off the "
            "bridge inspection portfolio smoothly while promising a farewell dinner next month."
        ),
        description="After-work coffee catch-up with Hannah Sato at Alder Coffee about her move to Portland.",
        topics=["coffee", "portland", "farewell", "hand-off"],
        people=[{"name": "Hannah Sato", "role": "attendee", "entity_id": "ent_hannah"}],
        location="Alder Coffee",
    )

    jb.materialize()
    return {
        "id": "maya_dev",
        "split": "dev",
        "owner_name": "Maya Chen",
        "journal_dir": str(root),
        "days": [d1, d2, d3],
    }


def _build_devon_dev(root: Path) -> dict[str, Any]:
    """Dev Persona 2: Devon Brooks (community music teacher & nonprofit coordinator), 20260410..20260412."""
    jb = JournalBuilder(root, "Devon Brooks")
    jb.add_facet("studio", "Studio", "Music lessons, band rehearsals, and instrument care.")
    jb.add_facet("community", "Community", "Youth arts nonprofit grants, showcases, and volunteers.")
    jb.add_facet("personal", "Personal", "Personal errands, outings, and daily life.")

    jb.add_person("ent_rosa", "Rosa Delgado")
    jb.add_person("ent_samir", "Samir Patel")
    jb.add_person("ent_keiko", "Keiko Tanaka")
    jb.add_person("ent_greg", "Greg Kowalski")

    # ---- Day 1: 20260410 (55% storyless + m5 dups + 10 photos + solo grant milestone + band rehearsal w/ Speaker N attendees)
    d1 = "20260410"
    # Real solo milestone (09:00..10:40): Submitting Arts Council autumn grant application
    jb.add_activity(
        facet="community",
        day=d1,
        stream="obsidian",
        activity="writing",
        segments=_segs_range(9, 0, 6),
        story_body="Wrote the final program impact narrative and student scholarship metrics for the Regional Arts Council autumn grant.",
        description="Drafted Arts Council autumn grant narrative.",
        topics=["arts council", "grant", "scholarships"],
    )
    jb.add_activity(
        facet="community",
        day=d1,
        stream="screen",
        activity="productivity",
        segments=_segs_range(9, 32, 6),
        story_body="Reconciled the three-year instructor budget spreadsheet and attached the signed nonprofit board resolution PDF.",
        description="Finalized grant budget spreadsheet and board resolution.",
        topics=["budget", "grant", "nonprofit"],
    )
    jb.add_activity(
        facet="community",
        day=d1,
        stream="screen",
        activity="email",
        segments=_segs_range(10, 5, 6),
        story_body="Submitted the complete Regional Arts Council autumn grant application (#RAC-882) through the portal and emailed confirmation to the board treasurer.",
        description="Submitted Arts Council grant application and sent confirmation.",
        topics=["grant submission", "confirmation"],
    )

    # Storyless routine afternoon clutter (12:30..16:45, 16 storyless rows + 4 m5 dups)
    for i in range(16):
        hh = 12 + (30 + i * 15) // 60
        mm = (30 + i * 15) % 60
        segs = _segs_range(hh, mm, 2)
        jb.add_activity(
            facet="studio",
            day=d1,
            stream="screen",
            activity="browsing" if i % 2 == 0 else "productivity",
            segments=segs,
            story_body=None,
            description=f"Routine sheet-music library tagging and lesson calendar check #{i + 1}.",
            topics=["sheet music", "calendar"],
        )
        if i % 4 == 0:
            # Strict m5 subset duplicate
            jb.add_activity(
                facet="studio",
                day=d1,
                stream="screen",
                activity="browsing" if i % 2 == 0 else "productivity",
                segments=[segs[0]],
                story_body=None,
                description=f"Subset duplicate of calendar check #{i + 1}.",
                topics=["calendar"],
            )

    # Real band rehearsal (18:15..20:30) with unresolved multi-speaker `Speaker 1`/`Speaker 2` attendees + 10 photos (6 storyless!)
    reh_segs = _segs_range(18, 15, 25)
    jb.add_activity(
        facet="studio",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=reh_segs[:12],
        story_body=(
            "Devon led an acoustic jazz quartet rehearsal in the basement studio, working through tempo transitions "
            "on 'Autumn Leaves' and tight horn cues for next week's neighborhood block party set."
        ),
        description="Acoustic quartet rehearsal working on Autumn Leaves tempo transitions.",
        topics=["rehearsal", "jazz quartet", "block party"],
        people=[
            {"name": "Speaker 1", "role": "attendee"},
            {"name": "Speaker 2", "role": "attendee"},
        ],
        location="Maple Street Studio",
    )
    jb.add_activity(
        facet="studio",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=reh_segs[12:],
        story_body=(
            "The quartet ran the full forty-minute block-party setlist without stopping, adjusted upright bass "
            "monitor levels, and finalized the encore arrangement."
        ),
        description="Full block-party setlist run-through and monitor check during rehearsal.",
        topics=["setlist", "upright bass", "rehearsal"],
        people=[
            {"name": "Speaker 1", "role": "attendee"},
            {"name": "Speaker 2", "role": "attendee"},
        ],
        location="Maple Street Studio",
    )
    # 2 m5 subset dups of rehearsal
    jb.add_activity(
        facet="studio",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=reh_segs[2:4],
        story_body=None,
        description="Short rehearsal snippet.",
        topics=["rehearsal"],
    )
    jb.add_activity(
        facet="studio",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=reh_segs[15:17],
        story_body=None,
        description="Short setlist snippet.",
        topics=["setlist"],
    )
    # 10 rehearsal photos (6 storyless)
    for i in range(10):
        hh = 18 + (25 + i * 11) // 60
        mm = (25 + i * 11) % 60
        cap = f"Studio rehearsal shot #{i + 1}: brass stands, handwritten chord charts, and acoustic guitars under warm lamps."
        jb.add_activity(
            facet="studio",
            day=d1,
            stream="import.image",
            activity="photo",
            segments=[_hms_seg(hh, mm, 60)],
            story_body=cap if i < 4 else None,
            description="Rehearsal studio photo.",
            topics=["rehearsal", "chords"],
            image_caption=cap,
            location="Maple Street Studio",
        )

    # ---- Day 2: 20260411 (Dense 54-row day + legacy empty stream "" rows + 105m scene break)
    d2 = "20260411"
    # 26 dense legacy empty-stream "" routine solo computer rows across 07:45..17:45 (tests empty stream & runaway blob prevention!)
    for i in range(26):
        hh = 7 + (45 + i * 22) // 60
        mm = (45 + i * 22) % 60
        if hh == 10 or (hh == 11 and mm < 45) or (hh == 13 and mm >= 20) or hh == 14:
            continue
        jb.add_activity(
            facet="studio",
            day=d2,
            stream="",  # Legacy empty stream!
            activity="productivity" if i % 2 == 0 else "browsing",
            segments=_segs_range(hh, mm, 3),
            story_body=None if i % 2 else f"Routine practice-log audio clipping and file organization batch #{i + 1}.",
            description=f"Legacy desktop file organization block #{i + 1}.",
            topics=["audio files", "organization"],
        )
    # Event A: Morning youth recital showcase (10:00..11:40, community) with Rosa & Samir
    jb.add_activity(
        facet="community",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(10, 0, 20),
        story_body=(
            "Devon, Rosa Delgado, and Samir Patel hosted the spring youth recital at the Civic Library Auditorium. "
            "Twelve young violin and piano students performed for parents, Samir ran the stage microphones, and "
            "Rosa handed out completion certificates."
        ),
        description="Spring youth music recital at Civic Library Auditorium with Rosa Delgado and Samir Patel.",
        topics=["youth recital", "library auditorium", "violin", "piano"],
        people=[
            {"name": "Rosa Delgado", "role": "attendee", "entity_id": "ent_rosa"},
            {"name": "Samir Patel", "role": "attendee", "entity_id": "ent_samir"},
        ],
        location="Civic Library Auditorium",
    )
    # 105-minute gap (11:40..13:25) — MUST keep Event A and Event B as TWO distinct Experiences!
    # Event B: Afternoon volunteer debrief & potluck (13:25..15:10, community) with Rosa & Keiko
    jb.add_activity(
        facet="community",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(13, 25, 21),
        story_body=(
            "Devon met Rosa Delgado and Keiko Tanaka at the community center courtyard for a volunteer potluck "
            "and summer camp planning debrief. Keiko volunteered to coordinate instrument rentals and they locked "
            "in July camp enrollment dates."
        ),
        description="Volunteer potluck and summer music camp debrief with Rosa Delgado and Keiko Tanaka.",
        topics=["potluck", "volunteers", "summer camp", "instrument rentals"],
        people=[
            {"name": "Rosa Delgado", "role": "attendee", "entity_id": "ent_rosa"},
            {"name": "Keiko Tanaka", "role": "attendee", "entity_id": "ent_keiko"},
        ],
        location="Eastside Community Center",
    )

    # ---- Day 3: 20260412 (Weekend cross-facet outing + trivial 3-min social fragment + instrument repair pickup)
    d3 = "20260412"
    # Cross-facet outing (09:30..11:45): Farmers market & botanical garden stroll with Rosa Delgado
    outing_segs = _segs_range(9, 30, 26)
    outing_story = (
        "Devon and Rosa Delgado spent Sunday morning walking through the Riverfront Farmers Market buying "
        "heirloom tomatoes and sourdough, then strolled through the botanical greenhouse comparing spring "
        "fundraiser poster ideas."
    )
    for f in ("personal", "community"):
        jb.add_activity(
            facet=f,
            day=d3,
            stream="watch-audio",
            activity="social",
            segments=outing_segs,
            story_body=outing_story,
            description="Riverfront Farmers Market and botanical greenhouse walk with Rosa Delgado.",
            topics=["farmers market", "botanical greenhouse", "fundraiser"],
            people=[{"name": "Rosa Delgado", "role": "attendee", "entity_id": "ent_rosa"}],
            location="Riverfront Farmers Market",
        )
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="import.image",
        activity="photo",
        segments=[_hms_seg(10, 40, 60)],
        story_body=None,
        description="Botanical greenhouse photo.",
        topics=["greenhouse", "orchids"],
        image_caption="Sunlight streaming through arched glass over blooming orchids in the botanical conservatory.",
        location="Botanical Conservatory",
    )
    # Trivial 3-minute solo/fragment social row with zero attendees — MUST NOT become an Experience!
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=[_hms_seg(12, 40, 180)],
        story_body="Brief hallway remark checking whether parking meters are enforced on Sundays.",
        description="Three-minute passing remark about Sunday street parking.",
        topics=["parking"],
    )
    # Distinct afternoon instrument repair shop visit (14:15..15:30) with luthier Greg Kowalski
    jb.add_activity(
        facet="studio",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(14, 15, 15),
        story_body=(
            "Devon visited Kowalski Strings to pick up the re-haired cello bow and test two student violins "
            "with luthier Greg Kowalski, who demonstrated a bridge height adjustment for humidity swings."
        ),
        description="Picked up re-haired cello bow and tested violins with Greg Kowalski at Kowalski Strings.",
        topics=["cello bow", "luthier", "violins", "bridge adjustment"],
        people=[{"name": "Greg Kowalski", "role": "attendee", "entity_id": "ent_greg"}],
        location="Kowalski Strings",
    )

    jb.materialize()
    return {
        "id": "devon_dev",
        "split": "dev",
        "owner_name": "Devon Brooks",
        "journal_dir": str(root),
        "days": [d1, d2, d3],
    }


def _build_priya_heldout(root: Path) -> dict[str, Any]:
    """Held-Out Persona 3: Priya Nair (veterinarian & trail runner), 20260504..20260506."""
    jb = JournalBuilder(root, "Priya Nair")
    jb.add_facet("clinic", "Clinic", "Veterinary exams, surgical team debriefs, and licensure.")
    jb.add_facet("family", "Family", "Calls and visits with family.")
    jb.add_facet("personal", "Personal", "Personal life, errands, and leisure.")
    jb.add_facet("running", "Running", "Trail runs and training partners.")

    jb.add_person("ent_meera", "Meera Nair")
    jb.add_person("ent_liam", "Liam O'Connor")
    jb.add_person("ent_diego", "Diego Morales")
    jb.add_person("ent_chloe", "Chloe Bennett")

    # ---- Day 1: 20260504 (Dense 52-row clinic workday + cross-facet town hall w/ bleed + passive sports TV + cross-midnight start)
    d1 = "20260504"
    for i in range(18):
        hh = 8 + (i * 15) // 60
        mm = (i * 15) % 60
        if hh == 11:
            continue
        jb.add_activity(
            facet="clinic",
            day=d1,
            stream="screen" if i % 2 == 0 else "terminal",
            activity="productivity" if i % 2 == 0 else "email",
            segments=_segs_range(hh, mm, 2),
            story_body=(
                f"Completed routine chart notes and checked lab release numbers for patient intake batch #{i + 1}."
                if i % 3 == 0
                else None
            ),
            description=f"Routine clinic chart update and lab check #{i + 1}.",
            topics=["charts", "labs", "release"],
        )
    # Cross-facet clinic town hall (11:00..12:05) filed into clinic + personal + unrelated screen bleed
    th_segs = _segs_range(11, 0, 13)
    th_story = (
        "Priya joined Diego Morales and Chloe Bennett for the quarterly shelter-partnership town hall. "
        "They aligned on expanding low-cost spay vouchers for east-county rescues and dividing weekend on-call shifts."
    )
    for f in ("clinic", "personal"):
        jb.add_activity(
            facet=f,
            day=d1,
            stream="watch-audio",
            activity="meeting",
            segments=th_segs,
            story_body=th_story,
            description="Quarterly shelter-partnership town hall with Diego Morales and Chloe Bennett.",
            topics=["shelter partnership", "spay vouchers", "on-call"],
            people=[
                {"name": "Diego Morales", "role": "attendee", "entity_id": "ent_diego"},
                {"name": "Chloe Bennett", "role": "attendee", "entity_id": "ent_chloe"},
            ],
        )
    jb.add_activity(
        facet="clinic",
        day=d1,
        stream="screen",
        activity="browsing",
        segments=_segs_range(11, 25, 2),
        story_body="Unrelated background tab showed an automated pharmacy supply promo email and weather widget.",
        description="Background promo tab during town hall.",
        topics=["promo", "weather"],
    )
    # Afternoon routine clinic blocks (13:30..17:15)
    for i in range(12):
        hh = 13 + (30 + i * 18) // 60
        mm = (30 + i * 18) % 60
        jb.add_activity(
            facet="clinic",
            day=d1,
            stream="screen",
            activity="productivity",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Routine afternoon vaccine inventory and reminder calls batch #{i + 1}.",
            description=f"Routine afternoon clinic admin #{i + 1}.",
            topics=["vaccines", "inventory"],
        )
    # Passive sports broadcast in evening (playback unset!)
    jb.add_activity(
        facet="personal",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(19, 30, 12),
        story_body=(
            "Live hockey playoff broadcast on living-room television: play-by-play announcers called the third period, "
            "intermission analysts broke down power-play formations, and commercials aired for pickup trucks."
        ),
        description="Living-room hockey broadcast with announcers and intermission studio analysts.",
        topics=["hockey broadcast", "television", "commercials"],
    )
    # Cross-midnight start (22:45..23:55): Late balcony video call with sister Meera Nair
    jb.add_activity(
        facet="family",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(22, 45, 14),
        story_body=(
            "Priya sat on the balcony talking with her sister Meera Nair about their parents' fortieth anniversary "
            "trip to Kerala, comparing flight itineraries and deciding who would coordinate the family photo album."
        ),
        description="Late-night anniversary trip planning call with Meera Nair.",
        topics=["anniversary", "kerala", "flights", "family"],
        people=[{"name": "Meera Nair", "role": "attendee", "entity_id": "ent_meera"}],
    )

    # ---- Day 2: 20260505 (Cross-midnight continuation + unrelated 01:40 check + trail run w/ photos + trailing errand)
    d2 = "20260505"
    jb.add_activity(
        facet="family",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(0, 0, 10),
        story_body=(
            "Priya and Meera Nair wrapped up their balcony call by locking in the December travel dates, "
            "laughing over old childhood beach photos, and agreeing to message their brother tomorrow."
        ),
        description="Wrap-up of late-night anniversary planning call with Meera Nair.",
        topics=["anniversary", "dates", "photos"],
        people=[{"name": "Meera Nair", "role": "attendee", "entity_id": "ent_meera"}],
    )
    # Unrelated 01:40 solo check
    jb.add_activity(
        facet="clinic",
        day=d2,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(1, 40, 300)],
        story_body="Briefly glanced at tomorrow's surgical schedule PDF on laptop before going to sleep.",
        description="Quick solo schedule check at 01:40.",
        topics=["schedule"],
    )
    # Routine clinic workday (09:00..15:00)
    for i in range(10):
        hh = 9 + (i * 30) // 60
        mm = (i * 30) % 60
        jb.add_activity(
            facet="clinic",
            day=d2,
            stream="screen",
            activity="productivity",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Routine daytime prescription refill review batch #{i + 1}.",
            description=f"Routine clinic refill review #{i + 1}.",
            topics=["prescriptions"],
        )
    # Real afternoon trail run & coffee with Liam O'Connor (16:45..18:30) + 4 photos (2 storyless)
    jb.add_activity(
        facet="running",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(16, 45, 20),
        story_body=(
            "Priya ran an eight-mile ridge loop at Pine Mesa with Liam O'Connor, pacing hill repeats for their "
            "fall half-marathon and stopping at the trailhead lookout as storm clouds cleared over the valley."
        ),
        description="Eight-mile Pine Mesa trail run with Liam O'Connor.",
        topics=["trail run", "pine mesa", "half-marathon", "hill repeats"],
        people=[{"name": "Liam O'Connor", "role": "attendee", "entity_id": "ent_liam"}],
        location="Pine Mesa Trail",
    )
    jb.add_mobile_location_track(d2, [(_hms_seg(17, 0, 300), "Pine Mesa Trail"), (_hms_seg(17, 45, 300), "Pine Mesa Overlook")])
    for idx, (hh, mm, cap, st) in enumerate(
        [
            (17, 15, "Red sandstone switchbacks climbing Pine Mesa under clearing afternoon clouds.", True),
            (17, 42, "Two trail running shoes resting on a weathered timber bench at the mesa overlook.", False),
            (18, 5, "Liam O'Connor pouring electrolyte water near the Pine Mesa trailhead map.", True),
            (18, 22, "Golden sunset light sweeping across the foothills behind pine silhouettes.", False),
        ]
    ):
        jb.add_activity(
            facet="running",
            day=d2,
            stream="import.image",
            activity="photo",
            segments=[_hms_seg(hh, mm, 60)],
            story_body=cap if st else None,
            description="Pine Mesa trail photo.",
            topics=["pine mesa", "trail"],
            image_caption=cap,
            location="Pine Mesa Trail",
        )
    # Trailing unrelated grocery check (18:52)
    jb.add_activity(
        facet="personal",
        day=d2,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(18, 52, 240)],
        story_body="Added dog kibble and lentils to the weekend shopping list app.",
        description="Quick solo grocery list addition.",
        topics=["groceries"],
    )

    # ---- Day 3: 20260506 (Heavy storyless + m5 dups + surgery debrief w/ Speaker N + real solo CE audit milestone)
    d3 = "20260506"
    # Storyless clinic routine + m5 dups
    for i in range(14):
        hh = 8 + (15 + i * 20) // 60
        mm = (15 + i * 20) % 60
        if hh == 11:
            continue
        segs = _segs_range(hh, mm, 2)
        jb.add_activity(
            facet="clinic",
            day=d3,
            stream="screen",
            activity="productivity",
            segments=segs,
            story_body=None,
            description=f"Storyless routine EHR filing #{i + 1}.",
            topics=["ehr"],
        )
        if i % 3 == 0:
            jb.add_activity(
                facet="clinic",
                day=d3,
                stream="screen",
                activity="productivity",
                segments=[segs[0]],
                story_body=None,
                description=f"Subset EHR dup #{i + 1}.",
                topics=["ehr"],
            )
    # Surgery debrief with unresolved multi-speaker `Speaker 1`/`Speaker 2` attendees (11:00..11:55)
    jb.add_activity(
        facet="clinic",
        day=d3,
        stream="watch-audio",
        activity="meeting",
        segments=_segs_range(11, 0, 11),
        story_body=(
            "Priya led a post-operative review with two surgical technicians after a complex canine tibial "
            "osteotomy, walking through anesthesia recovery vitals and updating the post-op discharge checklist."
        ),
        description="Post-operative surgical debrief with surgical team on canine orthopedic case.",
        topics=["surgery debrief", "anesthesia", "discharge checklist"],
        people=[
            {"name": "Speaker 1", "role": "attendee"},
            {"name": "Speaker 2", "role": "attendee"},
        ],
    )
    # Real solo milestone (14:30..16:00): Submitting annual state veterinary board CE audit dossier
    jb.add_activity(
        facet="clinic",
        day=d3,
        stream="obsidian",
        activity="writing",
        segments=_segs_range(14, 30, 5),
        story_body="Compiled all 32 continuing-education course summaries and credit hours for the state veterinary licensure renewal.",
        description="Compiled veterinary CE renewal summary.",
        topics=["continuing education", "licensure"],
    )
    jb.add_activity(
        facet="clinic",
        day=d3,
        stream="screen",
        activity="productivity",
        segments=_segs_range(15, 0, 5),
        story_body="Scanned and verified signed accreditation certificates for anesthesia and pharmacology credits.",
        description="Verified signed CE accreditation certificates.",
        topics=["certificates", "accreditation"],
    )
    jb.add_activity(
        facet="clinic",
        day=d3,
        stream="screen",
        activity="email",
        segments=_segs_range(15, 30, 5),
        story_body="Submitted the complete 2026 state veterinary board CE audit dossier (#VET-CE-904) and downloaded the official compliance confirmation.",
        description="Submitted veterinary board CE audit dossier.",
        topics=["vet board", "audit submission", "confirmation"],
    )

    jb.materialize()
    return {
        "id": "priya_heldout",
        "split": "heldout",
        "owner_name": "Priya Nair",
        "journal_dir": str(root),
        "days": [d1, d2, d3],
    }


def _build_sam_heldout(root: Path) -> dict[str, Any]:
    """Held-Out Persona 4: Sam Ortiz (architect & woodworker), 20260508..20260510."""
    jb = JournalBuilder(root, "Sam Ortiz")
    jb.add_facet("practice", "Practice", "Architectural drafting, client walks, and structural reviews.")
    jb.add_facet("workshop", "Workshop", "Fine woodworking, lumber trips, and guild open-shop.")
    jb.add_facet("personal", "Personal", "Neighbors, personal admin, and daily life.")

    jb.add_person("ent_claire", "Claire Beaumont")
    jb.add_person("ent_omar", "Omar Hassan")
    jb.add_person("ent_tess", "Tess Kowalczyk")

    # ---- Day 1: 20260508 (Quiet routine CAD day + passive design podcast + 1-seg tax portal + 1 valid standalone site walk)
    d1 = "20260508"
    for i in range(10):
        hh = 8 + (30 + i * 24) // 60
        mm = (30 + i * 24) % 60
        if hh == 12:
            continue
        jb.add_activity(
            facet="practice",
            day=d1,
            stream="screen",
            activity="productivity",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Routine CAD elevation hatching and door-schedule cleanup #{i + 1}.",
            description=f"Routine CAD drafting block #{i + 1}.",
            topics=["cad", "drafting"],
        )
    # Sensitive 1-seg tax portal check
    jb.add_activity(
        facet="personal",
        day=d1,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(11, 35, 240)],
        story_body="Logged into state revenue portal, confirmed Q1 estimated tax payment receipt ($1,920.00), and closed browser.",
        description="Quarterly tax portal receipt check.",
        topics=["taxes", "portal"],
    )
    # Passive design podcast over workshop speakers (playback unset!)
    jb.add_activity(
        facet="personal",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(12, 10, 10),
        story_body=(
            "Architecture podcast playing on desk speaker during lunch: two hosts discussed timber skyscrapers "
            "in Oslo, read a mid-roll sponsor ad for accounting software, and announced their autumn listener meetup."
        ),
        description="Architecture podcast episode with sponsor read during lunch.",
        topics=["podcast", "sponsor", "timber", "oslo"],
    )
    # Valid standalone 45-min client site walk with Claire Beaumont
    jb.add_activity(
        facet="practice",
        day=d1,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(16, 15, 9),
        story_body=(
            "Sam walked the vacant hillside lot on Birch Lane with client Claire Beaumont to test late-afternoon "
            "sun angles, stake out the kitchen deck sightline, and confirm which mature oaks to preserve during grading."
        ),
        description="Birch Lane hillside site walk with Claire Beaumont to check sun angles and oak trees.",
        topics=["birch lane", "site walk", "sun angles", "oaks"],
        people=[{"name": "Claire Beaumont", "role": "attendee", "entity_id": "ent_claire"}],
        location="Birch Lane Lot",
    )

    # ---- Day 2: 20260509 (Multi-scene weekend w/ 100-min break: timber yard cross-facet + neighborhood courtyard potluck w/ photos & bleed)
    d2 = "20260509"
    # Scene 1 (09:15..11:05): Timber yard trip with Omar Hassan (cross-facet workshop + personal)
    ty_segs = _segs_range(9, 15, 22)
    ty_story = (
        "Sam and Omar Hassan drove to Cascade Hardwoods to hand-pick kiln-dried white oak boards for a dining "
        "table commission, checking moisture readings and loading eight slabs into Omar's pickup."
    )
    for f in ("workshop", "personal"):
        jb.add_activity(
            facet=f,
            day=d2,
            stream="watch-audio",
            activity="social",
            segments=ty_segs,
            story_body=ty_story,
            description="White oak lumber selection trip at Cascade Hardwoods with Omar Hassan.",
            topics=["white oak", "lumber", "dining table"],
            people=[{"name": "Omar Hassan", "role": "attendee", "entity_id": "ent_omar"}],
            location="Cascade Hardwoods",
        )
    # 100-minute break (11:05..12:45) — MUST stay two separate Experiences!
    # Scene 2 (12:45..15:00): Neighborhood courtyard potluck with Claire & Tess + 6 photos (3 storyless) + unrelated screen bleed
    jb.add_activity(
        facet="personal",
        day=d2,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(12, 45, 26),
        story_body=(
            "Sam hosted a spring courtyard potluck with Claire Beaumont and Tess Kowalczyk. Tess brought warm "
            "peach galette, Claire shared sketches for the community tool shed, and everyone stayed in the shade "
            "swapping garden seeds."
        ),
        description="Spring courtyard potluck with Claire Beaumont and Tess Kowalczyk.",
        topics=["potluck", "courtyard", "peach galette", "tool shed"],
        people=[
            {"name": "Claire Beaumont", "role": "attendee", "entity_id": "ent_claire"},
            {"name": "Tess Kowalczyk", "role": "attendee", "entity_id": "ent_tess"},
        ],
        location="Courtyard",
    )
    jb.add_activity(
        facet="personal",
        day=d2,
        stream="screen",
        activity="browsing",
        segments=[_hms_seg(13, 30, 240)],
        story_body="Unrelated background phone notification previewed a shipping carrier delay notice.",
        description="Background carrier notification.",
        topics=["shipping"],
    )
    for idx in range(6):
        hh = 13 + (idx * 18) // 60
        mm = (idx * 18) % 60
        cap = f"Courtyard potluck photo #{idx + 1}: long cedar table with ceramic bowls, peach galette, and potted herbs."
        jb.add_activity(
            facet="personal",
            day=d2,
            stream="import.image",
            activity="photo",
            segments=[_hms_seg(hh, mm, 60)],
            story_body=cap if idx < 3 else None,
            description="Courtyard potluck photo.",
            topics=["potluck", "courtyard"],
            image_caption=cap,
        )

    # ---- Day 3: 20260510 (Dense 60-row legacy empty-stream CAD workday + trivial social fragment + 2 real episodes)
    d3 = "20260510"
    for i in range(28):
        hh = 8 + (i * 19) // 60
        mm = (i * 19) % 60
        if hh == 10 or (hh == 11 and mm < 15):
            continue
        jb.add_activity(
            facet="practice",
            day=d3,
            stream="",  # Legacy empty stream!
            activity="productivity" if i % 2 == 0 else "browsing",
            segments=_segs_range(hh, mm, 2),
            story_body=None if i % 2 else f"Legacy CAD detail sheet alignment and layer audit #{i + 1}.",
            description=f"Legacy CAD routine block #{i + 1}.",
            topics=["cad", "layers"],
        )
    # Morning structural review with Omar Hassan (10:00..11:10)
    jb.add_activity(
        facet="practice",
        day=d3,
        stream="watch-audio",
        activity="meeting",
        segments=_segs_range(10, 0, 14),
        story_body=(
            "Sam and structural engineer Omar Hassan reviewed shear-wall beam calculations for the Birch Lane "
            "addition, swapping a steel flitch beam for glulam to reduce crane time on the narrow slope."
        ),
        description="Birch Lane structural review with Omar Hassan switching flitch beam to glulam.",
        topics=["structural review", "glulam", "birch lane"],
        people=[{"name": "Omar Hassan", "role": "attendee", "entity_id": "ent_omar"}],
    )
    # Trivial 3-minute social fragment (12:30)
    jb.add_activity(
        facet="personal",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=[_hms_seg(12, 30, 180)],
        story_body="Quick exchange at the mailbox noting that the recycle bin lid blew open.",
        description="Three-minute passing comment at the mailbox.",
        topics=["mailbox"],
    )
    # Evening woodworking guild open-shop with Tess Kowalczyk (18:30..20:30)
    jb.add_activity(
        facet="workshop",
        day=d3,
        stream="watch-audio",
        activity="social",
        segments=_segs_range(18, 30, 24),
        story_body=(
            "Sam attended the Westside Woodworkers Guild open-shop evening with Tess Kowalczyk, calibrating the "
            "jointer fence together and helping two newcomers practice hand-cut dovetail joints."
        ),
        description="Westside Woodworkers Guild open-shop with Tess Kowalczyk.",
        topics=["woodworking guild", "jointer", "dovetails"],
        people=[{"name": "Tess Kowalczyk", "role": "attendee", "entity_id": "ent_tess"}],
        location="Westside Woodworkers Guild",
    )

    jb.materialize()
    return {
        "id": "sam_heldout",
        "split": "heldout",
        "owner_name": "Sam Ortiz",
        "journal_dir": str(root),
        "days": [d1, d2, d3],
    }


def materialize_synthetic_modern(target_dir: Path, split: str = "all") -> dict[str, Any]:
    """Generate the public synthetic modern messy corpus under `target_dir`."""
    target = target_dir.resolve()
    target.mkdir(parents=True, exist_ok=True)
    personas: list[dict[str, Any]] = []
    if split in ("dev", "all"):
        personas.append(_build_maya_dev(target / "maya_dev"))
        personas.append(_build_devon_dev(target / "devon_dev"))
    if split in ("heldout", "all"):
        personas.append(_build_priya_heldout(target / "priya_heldout"))
        personas.append(_build_sam_heldout(target / "sam_heldout"))
    manifest = {
        "corpus": "synthetic-modern",
        "split": split,
        "personas": personas,
    }
    mpath = target / "manifest.json"
    mpath.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    return manifest
