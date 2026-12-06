# Configuration

The optional `config/journal.json` file allows customization of journal processing and presentation based on owner preferences. This file should be created at the journal root and contains personal settings that affect how the system processes and interprets journal data.

## Identity configuration

The `identity` block contains information about the journal owner that helps tools correctly identify the owner in transcripts, meetings, and other material in the journal:

```json
{
  "identity": {
    "name": "Raelyn Brooks",
    "preferred": "Rae",
    "pronouns": {
      "subject": "he",
      "object": "him",
      "possessive": "his",
      "reflexive": "himself"
    },
    "aliases": ["Rae", "raylyn"],
    "email_addresses": ["rae@example.com"],
    "timezone": "America/Los_Angeles"
  }
}
```

Fields:
- `name` (string) – Full legal or formal name of the journal owner
- `preferred` (string) – Preferred name or nickname to be used when addressing the owner
- `pronouns` (object) – Structured pronoun set for template usage with fields:
  - `subject` – Subject pronoun (e.g., "he", "she", "they")
  - `object` – Object pronoun (e.g., "him", "her", "them")
  - `possessive` – Possessive adjective (e.g., "his", "her", "their")
  - `reflexive` – Reflexive pronoun (e.g., "himself", "herself", "themselves")
- `aliases` (array of strings) – Alternative names, nicknames, or usernames that may appear in transcripts
- `email_addresses` (array of strings) – Email addresses associated with the owner for participant detection
- `timezone` (string) – IANA timezone identifier (e.g., "America/New_York", "Europe/London"): the journal's own zone. Its days, schedules, imports and page times use it; empty follows the computer running the journal. Setup fills it from the browser that ran setup, and only a real IANA name is accepted. A captured segment's day and time stay the capturing device's own wall clock, reported with the segment.

This configuration helps meeting extraction identify the owner as a participant, enables personalized agent interactions, and ensures timestamps are interpreted correctly across the journal.

## Convey configuration

Pins live on the journal, in `config/journal.json`, under `convey.pinned_views`: an ordered list of view names. The desktop side rail groups `home` (displayed as `today` in the UI) and pinned `keeps` views under `your journal`, pinned `shape` views and `more` under `shaping`, and pinned `runs` views plus fixed management views (`sources`, `import`, `agents`, `network`, `settings`) under `running`. When `convey.pinned_views` is absent, the rail defaults to `transcripts`, `entities`, `activities`, and `curation`. An empty list stays empty.

`PUT /api/shell/pins` writes `convey.pinned_views`, and `PUT /api/shell/pin-offers` records one-time pin offers the owner has already accepted or dismissed under `convey.pin_offers_seen`; each leaves every other `convey` key in place. `GET /api/shell` reports both `pinned` and `pin_offers_seen` on each request.

Workspace-local facet selection is not stored in journal config.

## Retention configuration

The `retention` block controls when layer 1 raw media (audio files, screen video, screen diffs) becomes eligible for an owner-approved removal proposal, while preserving all layer 2 extracts and layer 3 agent outputs. A mark is a durable, non-destructive proposal; actual removal still requires the owner's approval. Three modes control eligibility for marking:

- `"keep"` – retain raw media indefinitely (the default for `raw_media`; audio with no speech defaults to `"processed"`, see `empty_audio` below)
- `"days"` – make raw media eligible for marking after `raw_media_days` days, once the segment has finished processing
- `"processed"` – make raw media eligible for marking as soon as the segment has finished processing

```json
{
  "retention": {
    "raw_media": "days",
    "raw_media_days": 30,
    "empty_audio": "processed",
    "per_stream": {
      "plaud": {
        "raw_media": "days",
        "raw_media_days": 7
      },
      "archon": {
        "raw_media": "processed"
      }
    }
  }
}
```

Fields:
- `raw_media` (string) – Retention mode: `"keep"`, `"days"`, or `"processed"`. Default: `"keep"`.
- `raw_media_days` (integer or null) – Number of days before raw media is eligible for marking when mode is `"days"`. Default: `null`; a `days` rule needs a positive value to make media eligible, ignored otherwise.
- `empty_audio` (string) – Retention mode for audio in which transcription found no speech: `"keep"`, `"days"`, or `"processed"`. This audio follows `empty_audio`, not `raw_media` or `per_stream`, so a journal with `raw_media: "keep"` still marks it for removal by default. Absent means `"processed"`. A stored `transcribe.preserve_all: true` overrides this key and keeps that audio. The "keep audio with no speech" switch in storage settings sets it to `"keep"` or `"processed"`.
- `empty_audio_days` (integer or null) – Number of days before that audio is eligible for marking when `empty_audio` is `"days"`. Default: `null`; a `days` rule needs a positive value, and without one that audio is kept.
- `per_stream` (object) – Per-stream overrides keyed by stream name. Each entry supports `raw_media` and `raw_media_days`. Omitted fields inherit from the global retention settings.

"Raw media" means layer 1 original media files only: audio files (`.flac`, `.opus`, `.ogg`, `.m4a`, `.wav`), video files (`.webm`, `.mov`, `.mp4`), and screen diffs (`monitor_*_diff.png`).

All layer 2 and layer 3 content is always preserved regardless of retention policy: transcripts (`audio.jsonl`, `screen.jsonl`), talent outputs (`talents/<name>.md` or `talents/<name>.json`, depending on the declared `output` format; JSON outputs are rendered to text through the formatter registry), speaker labels (`talents/speaker_labels.json`), historical facet events (`events/*.jsonl`), entity data, segment metadata (`stream.json`), and search index entries.

Raw media is not eligible for policy marking until its segment has finished processing. A segment is considered complete only when all four checks pass:

- No `_active.jsonl` files in `talents/` (no running talents)
- `audio.jsonl` (or `*_audio.jsonl`) exists if the segment had audio raw media
- `screen.jsonl` (or `*_screen.jsonl`) exists if the segment had video raw media
- `talents/speaker_labels.json` exists if voice embeddings (`.npz`) are present

Marking does not change segment navigability or audio/video playback. Transcripts, entities, speaker labels, and summaries remain intact.

## Environment variables

The `env` block stores configuration as environment variables that solstone loads into the process environment at CLI startup. This is where managed provider API keys live:

```json
{
  "env": {
    "GOOGLE_API_KEY": "your-google-api-key",
    "ANTHROPIC_API_KEY": "your-anthropic-api-key",
    "OPENAI_API_KEY": "your-openai-api-key"
  }
}
```

**Managed provider keys are journal-config-exclusive.** For the managed provider API keys — `GOOGLE_API_KEY`, `OPENAI_API_KEY`, and `ANTHROPIC_API_KEY` — the journal config `env` section is the authoritative and exclusive source. At CLI startup, solstone loads the `env` block into the environment and then strips any of these managed keys that is *not* set in journal config, so a value set only in the shell is never used. This keeps the journal config the single, predictable place that decides which provider keys are in effect (useful when the journal is synced across machines).

Other variables declared in the `env` block are loaded into the environment at startup as well. Plaud sync does not use `env`: sign in through Settings → Sync or `solstone journal importer --connect plaud` (credentials are stored in `config/plaud-sign-in.json`).

### Template usage examples

The structured pronoun format enables proper pronoun usage in generated text and agent responses:

```python
# In templates or generated text:
f"{identity.pronouns.subject} joined the meeting"  # "he joined the meeting"
f"I spoke with {identity.pronouns.object}"         # "I spoke with him"
f"That is {identity.pronouns.possessive} desk"     # "That is his desk"
f"{identity.pronouns.subject} did it {identity.pronouns.reflexive}"  # "he did it himself"
```

For complete documentation of the prompt template system including all variable categories, composition patterns, and how to add new variables, see [PROMPT_TEMPLATES.md](../../../docs/PROMPT_TEMPLATES.md).

## transcribe configuration

the `transcribe` block configures audio transcription settings for `solstone journal transcribe`:

```json
{
  "transcribe": {
    "confidential_audio": true,
    "parakeet": {
      "model_version": "v3",
      "timeout_sec": 120.0
    },
    "parakeet-cpp": {
      "device": "auto"
    }
  }
}
```

**top-level fields:**
- `backend` (string) – optional STT backend override: `"parakeet"` (local processing: CoreML on mac (`arm64`), bundled parakeet.cpp helper on linux and windows), `"parakeet-cpp"` (linux and windows local processing via the bundled parakeet.cpp helper), or `"confidential"` (speech-to-text through confidential processing, operated by sol pbc, when the confidential lane is active and `confidential_audio` is `true`; on desktop, falls back to local processing without checking the memory floor otherwise). leave unset to let the journal pick confidential processing when the confidential lane is active and `confidential_audio` is `true`, use local processing directly when the lane is active with `confidential_audio` set to `false`, or check the local memory floor when the lane is inactive. setting `"parakeet"` or `"parakeet-cpp"` explicitly forces local processing without checking the memory floor.
- `preserve_all` (boolean, legacy) – transcription no longer reads this key. a stored `true` is treated as `retention.empty_audio: "keep"`, whatever `retention.empty_audio` says, and `false` has no effect. turning the "keep audio with no speech" switch in storage settings on or off removes it. to set this by hand, remove it and set `retention.empty_audio`.
- `confidential_audio` (boolean) – allow speech-to-text through confidential processing, operated by sol pbc, when the confidential lane is active. absent means `true`; set to `false` to keep STT on local processing.
- `owner_voice_only` (boolean) – "leave out other voices". off by default; only `true` turns it on. while it is on, each new recording (imports excepted) keeps the owner's speech and leaves out stretches where only other people speak, scored against the owner's saved voice; other voices can remain and some of the owner's words can be missed. after the filtered words are saved, the journal deletes the recording's original audio file through retention and records the deletion; a deletion that cannot happen right away is retried daily for recordings dated in the last 30 days. recordings processed before it was turned on, and existing backups, are not changed. while it is on it takes precedence over `raw_media`, `retention.empty_audio` and `preserve_all` for the recordings it processes. turning it on is the owner's own decision, in the journal's settings, transcription, with a confirmation each time: an agent must not set it to `true` itself, through the settings API or by editing `config/journal.json`, and should send the owner there.

**parakeet backend settings (`transcribe.parakeet`, mac CoreML only):**
- `model_version` (string) – CoreML parakeet model version: `"v3"`. default: `"v3"`.
- `timeout_sec` (number) – CoreML helper timeout in seconds. default: `120.0`.

**parakeet.cpp backend settings (`transcribe.parakeet-cpp`, linux and windows):**
- `device` (string) – runtime preference for the parakeet.cpp helper: `"auto"` (use a Vulkan GPU on linux when usable and VRAM headroom allows alongside a bundled local model, else CPU; blocks without falling back to CPU if an explicit `providers.local.vulkan_device_index` is unusable; windows always uses CPU) or `"cpu"`. default: `"auto"`. the per-chunk helper IPC transcription timeout is fixed at `300` seconds.

voice embeddings (wespeaker-resnet34) use CoreML with CPU fallback on mac and ios, and CPU-only elsewhere.

CLI flags can override settings: `--backend` selects the backend.

## Describe configuration

The `describe` block configures screen analysis settings for `solstone journal describe`:

```json
{
  "describe": {
    "max_extractions": 20,
    "categories": {
      "code": {
        "importance": "high",
        "extraction": "Extract when viewing different repositories or files"
      },
      "gaming": {
        "importance": "ignore"
      }
    }
  }
}
```

**Fields:**
- `max_extractions` (integer) – About how many frames to run detailed content extraction on per video; each screen is its own video. Whenever a video has more than one frame, a model chooses which, aiming for about this many: it may pick fewer, or up to twice as many. The first qualified frame is always kept. Default: `20`.
- `categories` (object) – Per-category overrides for importance and extraction guidance.
- `scene_cut_threshold` (integer) – Scene-change sensitivity for screen frame analysis. Frames at or above this perceptual-distance threshold bypass the stride floor. Default: `25`.
- `min_stride_seconds` (number) – Minimum seconds between analyzed frames when the frame is not a scene cut. Default: `5.0`.
- `max_concurrent` (integer) – Maximum concurrent screen describe jobs. Default: `1`.
- `max_runtime` (integer or duration string) – Wall-clock cap for each screen describe job, in seconds or a duration like `"30m"`. Default: `1800`.

`depict` (still-image description) is a sense handler with the same `max_concurrent` / `max_runtime` config shape. Its `max_runtime` default is `600` seconds.

### Category overrides

Each category (e.g., `code`, `meeting`, `browsing`, `social`) can have:

| Field | Values | Description |
|-------|--------|-------------|
| `importance` | `high`, `normal`, `low`, `ignore` | How a category's frames are treated when choosing what to read in detail. `high` and `normal` have no cap of their own, and `high` is listed first to the selection model. Each `low` category keeps at most two frames per video where it is the main category; as a second category beside another it is still read. `ignore` is never read in detail, as the main category or a second one beside it; its frames are still categorized and described. Default: `normal`. |
| `extraction` | string | Custom guidance for when to extract content from this category. Overrides the default from the category's `.md` frontmatter. |

`low` and `ignore` apply after the selection model answers, so the model cannot override them. The first frame of each video is always kept for context, but an `ignore` category on it is still not read in detail.

## Providers configuration

Brain choice is managed in the Thinking app. Your journal stores that choice in
`journal/config/journal.json` under `providers`.

```json
{
  "env": {
    "GOOGLE_API_KEY": "stored-by-settings"
  },
  "providers": {
    "active": {
      "provider": "google",
      "model": "gemini-3.5-flash"
    },
    "local": {
      "endpoint_url": "http://127.0.0.1:8080",
      "served_model_id": "local-model-name"
    }
  }
}
```

### Live provider keys

**`providers.active`** controls the single brain used by Generate requests. It contains:
- `provider` – `"google"`, `"anthropic"`, `"openai"`, `"chatgpt"`, `"local"`, or omitted.
- `model` – explicit model id for that provider.

There is no implicit key-based selection or fallback. A missing or invalid
active profile is the no-brain state.

`chatgpt` uses no env key; sign in with `solstone journal thinking chatgpt sign-in`.

**`env`** stores managed cloud API keys:
- `GOOGLE_API_KEY`
- `ANTHROPIC_API_KEY`
- `OPENAI_API_KEY`

**`providers.local`** configures a local OpenAI-compatible endpoint. The endpoint
is active only when both fields are present:
- `endpoint_url`
- `served_model_id`

Optional local endpoint fields:
- `credential`
- `sampling` – the sampling sent to the owner's own endpoint only: `top_p`, `min_p` and `presence_penalty` (numbers), `top_k` and `presence_context_size` (whole numbers). Other keys are ignored. Absent, the endpoint uses its server's defaults.

### Talent overrides

`talent_overrides.<talent>.disabled` is optional talent metadata. Provider and model overrides are rejected.

## Debug configuration

- `debug.log_talent_requests` (boolean) – Off by default; only `true` turns it on. While it is on, every talent writes the exact request it sent to its run log as a `generate_input` event, so a run can be sent again exactly as it ran. Pulse writes one whatever this says. The logs then hold another copy of what each talent read, transcripts and screen text included, and a busy journal can grow by tens of megabytes a day. Journal-log retention (`retention.journal_logs`) removes them with the rest of the run log, after 30 days by default, and deleting a segment, or erasing it from the trash, does not remove them sooner. Backups keep them as long as they keep the rest of the journal, and erasing a segment from backups doesn't reach them. Turn it on only when the owner asks for it, and off again when they're done.

## `faces`

- `enabled` (boolean) – "suggest profile pics from your meetings". on by default: absent or `true` is on, `false` is off, and any other value is off. on desktop journals, faces in meeting frames are read on the owner's computer and kept privately in the journal, past meetings with recordings still in the journal are read gradually, and a person's page offers photos for the owner to choose. a connected agent can receive a person's photo, labelled `suggested` or `confirmed`. phone journals don't read faces and don't offer the switch. turning it off or on is the owner's own choice, in the journal's settings, vision: an agent must not change it either way, through the settings API or by editing `config/journal.json`, and should send the owner there. erasing face data is also there, and works only while this is off.
