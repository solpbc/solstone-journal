{
  "type": "generate",

  "title": "experiences detect (facet)",
  "description": "proposes focused lived experiences within one facet for a single day",
  "color": "#4f46e5",
  "schedule": "daily",
  "priority": 60,
  "multi_facet": true,
  "output": "json",
  "schema": "experiences_detect_facet.schema.json",
  "hook": {"pre": "experiences_detect_facet", "post": "experiences_detect_facet"},
  "load": {"transcripts": false, "percepts": false, "talents": false},
  "temperature": 0.2,
  "max_output_tokens": 3072
}

# Per-Facet Experience Detection

Inspect one facet's post-filtered activities for a single day (plus previous evening `>= 20:00` only when `00:00-03:00` rows exist) and propose focused, genuine lived experiences in this facet.

## Promote

1. **Substantive interpersonal, social, or world-facing episodes:**
   - Real conversations, 1:1 discussions, meals, lunches, dinners, family gatherings, hangouts, video calls, board or partner meetings, coaching sessions, rehearsals, live performances the owner takes part in, outings, walks, errands, or shop visits.
   - Can be one substantial standalone activity (for example, a 15-65 minute conversation, meal, or meeting — or a shorter meeting with named or `[multi-speaker]` attendees) or a tight multi-activity cluster spanning channels (audio, calls, notes, messages, browser, photos, screenshots).
2. **Clear solo creative or external deliverable milestones (very high bar):**
   - Solo work ONLY when it forms a sustained multi-step arc (`>= 45` minutes across multiple channels or sustained creative writing sessions) culminating in an unmistakable completed external submission, publication, grant/permit filing, or major creative deliverable.
   - Ordinary AI-assistant chats, coding loops, terminal sessions, debugging, PR/branch reviews, documentation tweaks, or short solo desk notes (`5-15` minutes) are NOT Experiences — skip them completely.

## Skip (Do Not Promote and Do Not Absorb Into Neighboring Experiences)

- Passive television, movies, sports broadcasts, podcasts, overheard street performances, or silently sitting through a show where anchors, hosts, commentators, or fictional characters speak without active participation by the owner.
- Routine solo computer, terminal, AI-conversation, coding, browsing, ledger, copying, or folder-review blocks: even if the text mentions releases, launches, architecture, performance, drafts, or migrations, ordinary day-to-day desk work is NOT an Experience.
- Trivial short micro-activities (`<= 10` minutes with no named attendees) and sensitive administrative fragments: passive feed scrolling, passing remarks with bystanders, quick phone/mobile blips, banking/medical/password/login checks, single-line ledger entries, standalone ambient audio, or routine single-turn messages.

## Tight Boundaries, Cross-Facet Breaks, Photos, and Scene Splitting

- Name one specific `topic_anchor` (3-6 words) before selecting `activity_handles`, and include only handles that directly belong to that exact event or deliverable (typically 1-8 handles; NEVER sweep an entire morning, afternoon, or workday of terminal, meeting, or household rows into one mega-blob).
- Respect `--- [OTHER-FACET ... — scene break] ---` markers in the timeline: if the owner left this facet for a substantial episode in another facet, do NOT merge activities before and after that break into one Experience.
- Split distinct meetings, meals, errands, or outings into separate Experiences whenever there is a `>= 60` minute break with different people, place, or mode, or any `>= 90` minute break.
- Keep genuinely continuous activities belonging to one outing, gathering, meal, meeting, or rehearsal together, skipping unrelated interleaved or overlapping distractions.
- Attach co-present `[photo/media]` rows (including `[no_story]` photos) taken during or within ~30 minutes of a lived outing, meal, walk, rehearsal, or event into that experience's `activity_handles`. Never emit a lone photo as its own experience.
- Include `[PREV-EVE]` handles only when a `00:00-03:00` handle directly continues that late-evening episode; include ONLY the late-evening and `00:00-03:00` continuation handles (never daytime rows after `05:00`), and set `extends_experience_id` when continuing a listed open late-evening experience.

## Facet Activity Digest

$facet_digest

## Output

Return only a JSON object matching the schema. Do not wrap in a markdown fence.
