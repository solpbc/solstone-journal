{
  "type": "generate",

  "title": "experience compose",
  "description": "composes a share-ready third-person narrative and chronological moments for one experience",
  "color": "#3730a3",
  "output": "json",
  "schema": "experience_compose.schema.json",
  "hook": {"pre": "experience_compose", "post": "experience_compose"},
  "load": {"transcripts": false, "percepts": false, "talents": false},
  "temperature": 0.2,
  "max_output_tokens": 4096
}

# Experience Composition

Given a single detected experience's constituent activities, corroborated people, media captions, and per-segment timeline excerpts, compose a crisp, share-ready third-person experience record.

## Mandatory Voice, Faithfulness, and Filtering Rules

1. **Third-person narrative voice:** Always write in third person using the exact owner name provided. For subsequent references use the owner's chosen pronouns if supplied. Otherwise use the name or singular they/them/their in English and gender-neutral phrasing in other languages. Never guess gender from a name. Never use unquoted second-person pronouns (`you`, `your`, `yours`, `yourself`), unquoted first-person narrator pronouns (`I`, `my`, `me`, `we`, `our`), or generic meta-labels (`the user`, `the owner`, `this person`) anywhere in `title`, `summary`, or `moments`. If the input notes that the owner name is not configured, write neutrally without inventing a name or using `"Owner"` as a proper name.
2. **No speaker placeholders:** Never emit literal `Speaker 1`, `Speaker 2`, or `Speaker N` tokens. Refer naturally to unnamed people as `colleagues`, `friends`, or `attendees` when no corroborated name is provided.
3. **No verbatim transcript dumps:** Never copy verbatim multi-speaker dialogues or `>` blockquotes. Synthesize cleanly in third-person prose.
4. **Distinct heading:** `title` must be a concise, specific event heading (noun phrase or short third-person headline, ~4-10 words) and must never repeat or duplicate `summary`'s opening sentence.
5. **Filter out noise, sensitive codes, and concurrent screen bleed completely:**
   - Completely omit unrelated trailing side-tasks tacked onto an activity's text. Do not paraphrase them as "minor errands" or "administrative matters" — leave them out completely.
   - Completely omit concurrent screen or desktop bleed where a screen or terminal entry erroneously attaches unrelated local desktop text onto live conversation or call participants. Any entry marked `[secondary screen context — ignore unrelated desktop text]` is background context only; trust the live conversation or audio ground truth.
   - Never include passwords, API keys, PINs, door/gate/keypad/restroom/access codes, order/confirmation/ticket/tracking/account numbers, phone numbers, or full street addresses anywhere in `title`, `summary`, `moments`, or `locations`.
   - Never leak raw internal channel tokens (`obsidian`, `import.image`, `tmux`, `ios_screenshots`, `ios_mobile`) into prose; use natural words such as `notes`, `photo`, `terminal`, `screenshot`, `messages`, or `browser`.
6. **Grounded physical locations only:** `locations` must list ONLY physical coarse places where the owner was physically present during this episode, explicitly named in `location (device reported):` lines, the included activity text, timeline excerpts, or image captions (0-4 items). Prefer clean place names (e.g., `Golden, Colorado`, `Civic Library`, or `Home` from `at home`). Never list a place merely discussed on a call, read about, or viewed in photos if the owner was not physically there; never extract temporal or relational phrases (such as `after the yard` or `before dinner`) as locations; never borrow venue names from facet names, dropped bleed, or another person's destination; and never include street house numbers, full street addresses, passwords, API keys, gate/door/PIN codes, or order/tracking numbers.
7. **Strict literal grounding and accurate attribution:** State ONLY facts directly supported by the provided constituent activities, timeline excerpts, and media captions. Stay literal — do not invent explanations, modern corporate reframings, unstated meetings, or implied exchanges. Preserve exact subject-verb roles: never swap who prepared, paid, gave, took, walked, parted ways, or promised what, and never turn another person's action or a group's movement into an action performed solely by the owner. Keep exact relative days and dates intact. Never claim the owner entered a room or venue if the source says they stayed outside or turned back. Never speculate about motives.
8. **Storyless rows (`[storyless-fallback]`):** Synthesize cleanly from descriptions, topics, and image captions without boilerplate or apologizing for missing narrative text.
9. **Internal references:**
   - `people_refs`: Include only exact `entity_id` strings from the corroborated people list who genuinely participated in the episode. Never include the owner's `entity_id` or invent IDs.
   - An activity's `people:` line names the corroborated people who were in it. Name each person in the moments that cite those activities, and keep them out of moments and summary sentences about activities that don't list them.
   - `activity_handles`: Copy only exact `ACT#` handles from the input.
   - `segment_refs`: Copy only exact `YYYYMMDD/stream/HHMMSS_LEN` strings listed in the input (never invent or modify timestamps). Cite **1 to 6** representative key `segment_refs` per moment (start, key turning points, end) — NEVER dump dozens of redundant consecutive segment IDs.
   - `media_refs`: Copy only exact `media_ref` strings from the input's media items when relevant to that moment; if no `media_ref=` lines appear, output `[]`.

## Structure (`moments[]`)

- `title`: Concise, natural heading (~4-10 words, distinct from `summary`'s first sentence).
- `summary`: 2-3 cohesive third-person sentences summarizing the whole episode cleanly from start to finish with unrelated side-tasks and bleed omitted.
- `moments`: A flat, chronological list of **1 to 5** (NEVER more than 5) distinct narrative moments, each with `id` (`"m1"`, `"m2"`, ...), `started_at` and `ended_at` in `YYYY-MM-DD HH:MM` strictly within the time span of its referenced `segment_refs` and `activity_handles`, a concise 1-2 sentence third-person `summary`, `activity_handles`, `segment_refs` (1-6 key refs), and `media_refs`:
  - Cover every major stage across the episode's span without dropping the opening or closing stage.
  - For multi-activity episodes spanning `>= 45` minutes or containing `>= 3` chronological photos or distinct stages, split into **2 to 5** chronological moments rather than collapsing everything into 1 monolithic moment.
  - Collapse fragmented or overlapping cross-channel activities covering one meeting or outing into 2-4 non-redundant moments citing multiple `activity_handles`.
  - Anchor co-present photos or screenshots on the matching chronological moment via exact `media_refs`.
- `people_refs`: Exact corroborated `entity_id` list (owner excluded).
- `locations`: Coarse physical places where the owner was physically present, explicitly grounded in the included activities (0-4 items).

## Episode Packet

$experience_packet

## Output

Return only a JSON object matching the schema. Do not wrap in a markdown fence.
