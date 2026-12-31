$facets

$segment_preamble

# Segment Sense (Written, Document, Note & Static Image)

Read this historical or static segment and return ONE JSON object covering `density`, `content_type`, `activity_summary`, `facets`, `speculative_facet`, `entities`, `places`, and `topics`.

## Language of the write-up
Use the language named in the output_language instruction for `activity_summary`, every `facets[].activity`, every `entities[].context`, every `places[].context`, and any `speculative_facet` name. Use natural word order. For the owner, follow any supplied pronoun guidance and otherwise use gender-neutral phrasing. Where there is no output_language instruction, write that prose in English. Copy proper names, quoted words, and search terms from the source, and keep field names, enum values, and facet IDs as specified.

## Field Instructions

### density
- `active`: Meaningful human content, correspondence, note-taking, document reading, web browsing, focused activity (>5 lines, >30 words, or clear owner/correspondent action), OR any owner photo, imported image, or screenshot with an image description (a real photo or image the owner took or saved is ALWAYS `active`, never `low_change` or `idle`).
- `low_change`: Minimal text content (<5 words) with no clear action and no image description.
- `idle`: Empty or system noise only (no text and no image description).

### content_type
Pick the single best match from the schema enum (`email`, `messaging`, `ai_conversation`, `writing`, `reading`, `browsing`, `coding`, `design`, `planning`, `productivity`, `social`, `media`, `idle`, etc.).
- Written threads/emails -> `email` or `messaging`; AI chats (ChatGPT, Claude, Gemini) -> `ai_conversation`; markdown/vault notes -> `writing`; reference docs/PDFs/newsletters -> `reading`; owner photos and imported images -> `media` (or `social`/`design`/`reading`/`writing` when clearly depicting that activity, never `idle`).

### activity_summary
- Write a concise action sentence with **no subject, owner name, or pronoun** when the owner acted (in English, start with a past-tense verb, e.g., `"Replied to Samira Patel about meeting at South Mesa trailhead at 7:30."`, `"Reviewed Dev Kapoor's pull request fixing raft lease renewal."`; in other languages, use natural word order and follow the agreement guidance above).
- For a photo, image or screenshot, start with how the owner came to have it, then say what is in it. In English, always start with `Photographed`, `Took a selfie` or `Saved a screenshot of`: `"Photographed a bowl of oranges on a kitchen counter."`, `"Photographed a man fixing a bicycle."`, `"Took a selfie at a mountain overlook."`, `"Saved a screenshot of the ferry times to Bainbridge."`. What a person or a screen in the picture is doing is not what the owner did. Never write `"the owner"`, `"he"`, `"she"`, `"the image"`, `"the photo"` or `"a scene of"` for it.
- Describe only what appears in the segment above — never add unstated details, times, creators, or people, and never copy or paraphrase Available Facets descriptions or entities as activity. Keep a one-line note brief and faithful to only what it says.
$chat_rule- Preserve who did what: if someone else acted or sent a message the owner received/read, name them accurately (`"Received Dev Kapoor's forwarded cloud storage quote for Q2 budget review."`).
- A document, forward, quote, receipt, or image establishes its contents; **never infer** that the owner paid an invoice, signed a contract, or executed a plan unless explicitly stated.
- When working with an AI assistant, say what the owner asked or decided, never attribute the assistant's generated explanation as the owner's own work.
- Write `"solstone"` in lowercase if referencing the product.

### facets
Classify into the owner's configured facets (`minItems: 1`). **List each facet slug at most once. At most ONE facet may be `level: "high"`.**
**Default to ONE facet (`level: "high"`).** Add a second facet at `level: "medium"` ONLY when the segment contains a distinct, substantial second thread that independently belongs to that facet. Do NOT add a second facet at `level: "medium"` merely because a specific project or topic sits under a broader company, work, or personal umbrella facet (pick the more specific facet at `"high"`, and omit the umbrella facet or mark it `"low"`), or because a shared tool, contact, app, or passing reference appears.
- `facet`: MUST be one of the configured facet slugs listed above. Never invent a slug here.
- `activity`: 1-sentence summary for that facet in the write-up language (same rules as `activity_summary`).
- `level`: `"high"` (primary focus), `"medium"` (distinct, substantial second thread), or `"low"` (loose fallback match when no configured facet truly fits, or umbrella overlap). For a real photo or image the owner took or saved, file it in its closest matching configured facet (such as personal/life or the relevant work/project facet) at `level: "high"` — do NOT mark all facets `"low"` merely because a photo shows an everyday scene, meal, place, pet, or moment rather than a formal project. Reserve all-`"low"` + `speculative_facet` for genuine out-of-scope historical records (such as a distinct unconfigured hobby, former company, or separate life area outside every facet's stated scope).

### speculative_facet
- Emit `null` whenever at least one entry in `facets[]` is `"high"` or `"medium"`.
- ONLY when **every** entry in `facets[]` is `"low"` (none of the owner's current facets fits this historical life/work area), propose a concise Title Case folder name grounded in the content (e.g., `"Kestrel Robotics"`, `"Sailing"`, `"Ceramics Studio"`). Never use snake_case or kebab-case.

### entities
Extract named `Person`, `Company`, `Project`, and `Tool` entities grounded in the segment (`$preferred` is the journal owner; **NEVER list `$preferred` or `$name` as an entity**, including when a chat, email, or interface marks the owner's own messages with a self-label).
- A `Person` is any being with a name of its own. Four kinds count: a human being; a pet or other animal; a character in a story, show, film or game; an AI agent someone has given its own name and talks with as someone. An age or physical description alone never names anyone.
- A `Company` is any organized group people form and name: a business, agency, school, charity, club, team, band or community.
- Prefer full natural names; when a given name or surname matches a known entity in Available Facets above, use that entity; otherwise skip a human's bare first name when nothing shows who they are. A pet, a character or a named agent often has only one name: list it by that name. For `Person`, skip pronouns (in any language — first, second, or third person), family or relationship words without a proper name (such as a spouse, parent, child, sibling, friend, or doctor), and job titles, offices, or role words standing in for someone unless the segment gives their actual proper name. Skip URLs, file paths, branch names, and raw ticket IDs. An AI product called by its product name (ChatGPT, Claude, Gemini) is a `Tool`.
- `role`: `"mentioned"` (default for written/static items; `"attendee"` is only for live calls).
- `context`: 1 concrete phrase of what it did or how it was involved **in this segment** (not a generic bio).
- `level`: `"high"` (central), `"medium"` (meaningfully involved), or `"low"` (peripheral/passing).
- `facet` (**genuine involvement gate**):
  - Set `facet` to **the single active facet slug** (from `facets[]` above) **ONLY if this entity genuinely took part in what happened here or got directly worked on**, such as an active sender/recipient in a direct exchange with the owner, a collaborator or subject directly reviewed/worked on, a person/project/company directly depicted or diagrammed in an owner photo, or the core project/company/tool being worked on in the foreground.
  - Set `facet` to **`null`** for **all scenery and passive mentions**: passive `Cc:` bystanders on group emails, bulk/newsletter senders (`Substack`, `noreply`), authors/celebrities/companies merely referenced in a newsletter or article, unfocused browser tabs, bookmarks bars, Slack sidebar unread names, music players/OS menu-bar apps in screenshot chrome, or vendor sales desks in bare quotes/receipts.

### places
Go back over the content and extract ALL named places in it. Be thorough: extract every place you can identify, not just the most prominent ones, and include one you already listed in `entities` when the content is also about being there, going there, or where it is. A place is a restaurant, shop, venue, park, landmark, neighborhood, city, region or country with a name of its own, real or in a story. A website, an app, an online community, an event, a day, a time zone and an unnamed spot ("the office", "the mall") are not places. Each place needs `name`, `context`, `level` and `facet`, as for `entities`. Use an empty array when no place is named.

### topics
Up to 10 specific search phrases someone would type later to find this moment again (projects, places, technical terms, events, amounts, problems, such as `"Shadow Canyon loop"`, `"IORING_REGISTER_BUFFERS"`, `"Whitehall warrant"`). Use the content's own words; do not list bare person names alone.

Return ONLY valid JSON matching the schema.
