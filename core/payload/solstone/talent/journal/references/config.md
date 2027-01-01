# configuration

the optional `config/journal.json` file customizes journal processing and presentation based on owner preferences. create it at the journal root.

## identity configuration

the `identity` block holds information about the journal owner so tools identify the owner accurately in transcripts, meetings, and other material in the journal:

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

fields:
- `name` (string) – full legal or formal name of the journal owner
- `preferred` (string) – preferred name or nickname to use when addressing the owner
- `pronouns` (object) – structured pronoun set for template usage with fields:
  - `subject` – subject pronoun (for example, "he", "she", "they")
  - `object` – object pronoun (for example, "him", "her", "them")
  - `possessive` – possessive adjective (for example, "his", "her", "their")
  - `reflexive` – reflexive pronoun (for example, "himself", "herself", "themselves")
- `aliases` (array of strings) – alternative names, nicknames, or usernames that may appear in transcripts
- `email_addresses` (array of strings) – email addresses associated with the owner for participant detection
- `timezone` (string) – IANA timezone identifier (for example, "America/New_York", "Europe/London"): the journal's own zone. its days, schedules, imports and page times use it; empty follows the computer running the journal. setup fills it from the browser that ran setup, and only a real IANA name is accepted. a segment's day and time stay the source device's own wall clock, reported with the segment.

this configuration helps meeting extraction identify the owner as a participant, keeps agent wording consistent, and interprets timestamps consistently across the journal.

## convey configuration

pins live on the journal, in `config/journal.json`, under `convey.pinned_views`: an ordered list of view names. the desktop side rail groups `home` (displayed as `today` in the UI) and pinned `keeps` views under `your journal`, pinned `shape` views and `more` under `shaping`, and pinned `runs` views plus fixed management views (`sources`, `import`, `agents`, `network`, `settings`) under `running`. when `convey.pinned_views` is absent, the rail defaults to `memories`, `entities`, `activities`, and `curation`. the memories view took the place of the transcripts view, so a saved `transcripts` shows as `memories`, and a list saved before that change which names neither (an empty one too) shows `memories` last. the first pin the owner changes after that saves the list as they see it and sets `convey.pins_hold_memories`; from then on nothing is added, so an unpinned `memories` stays unpinned and an empty list stays empty.

`PUT /api/shell/pins` writes `convey.pinned_views`, and `PUT /api/shell/pin-offers` records one-time pin offers the owner has already accepted or dismissed under `convey.pin_offers_seen`; each leaves every other `convey` key in place. `GET /api/shell` reports both `pinned` and `pin_offers_seen` on each request.

workspace-local facet selection is not stored in journal config.

## retention configuration

the `retention` block controls when releasable layer 1 raw media (audio and video files) becomes eligible for an owner-approved removal proposal, while preserving all layer 2 extracts and layer 3 processing outputs. a mark is a durable, non-destructive proposal; actual removal still requires the owner's approval. three modes control eligibility for marking:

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

fields:
- `raw_media` (string) – retention mode: `"keep"`, `"days"`, or `"processed"`. default: `"keep"`.
- `raw_media_days` (integer or null) – number of days before raw media is eligible for marking when mode is `"days"`. default: `null`; a `days` rule needs a positive value to make media eligible, ignored otherwise.
- `empty_audio` (string) – retention mode for audio in which transcription found no speech: `"keep"`, `"days"`, or `"processed"`. this audio follows `empty_audio`, not `raw_media` or `per_stream`, so a journal with `raw_media: "keep"` still marks it for removal by default. absent means `"processed"`. a stored `transcribe.preserve_all: true` overrides this key and keeps that audio. the "keep audio with no speech" switch in storage settings sets it to `"keep"` or `"processed"`.
- `empty_audio_days` (integer or null) – number of days before that audio is eligible for marking when `empty_audio` is `"days"`. default: `null`; a `days` rule needs a positive value, and without one that audio is kept.
- `per_stream` (object) – per-stream overrides keyed by stream name. each entry supports `raw_media` and `raw_media_days`. each entry replaces the global rule for that stream rather than merging with it: omitting `raw_media`, or setting `"days"` without a positive `raw_media_days`, keeps that stream's media.

releasable "raw media" covers claimed audio files (`.flac`, `.opus`, `.ogg`, `.m4a`, `.mp3`, `.wav`) and video files (`.webm`, `.mov`, `.mp4`). image files (including `.png` screen diffs, `.jpg`, `.jpeg`, `.heic`, `.heif`, `.gif`, `.webp`, and `.tiff`) have no retention handler: they are always held from policy marking, and because they belong to the segment's ordinary-media group, they also hold the rest of that segment's ordinary media.

all layer 2 and layer 3 content is always preserved regardless of retention policy: transcripts (`audio.jsonl`, `screen.jsonl`), processing outputs (`talents/<name>.md` or `talents/<name>.json`, depending on the declared `output` format; JSON outputs are rendered to text through the formatter registry), speaker labels (`talents/speaker_labels.json`), historical facet events (`events/*.jsonl`), entity data, segment metadata (`stream.json`), and search index entries.

for policy marking, each segment is split into two independent groups: handler-written empty audio (governed by `empty_audio`) and all other media (ordinary media, including images, governed by `raw_media` / `per_stream`). proof is checked per file against its own `<stem>.jsonl` sidecar, and any single blocker holds every file in that group. a file clears its check only when:

- a closed-set handler claims its extension (`transcribe` for audio, `describe` for video)
- its sidecar has either a non-failed `_solstone_processing` terminal record matching the file's exact on-disk byte size (plus an analysis row when the state is `analyzed`), or pre-record legacy analysis rows

`talents/<name>/*_active.jsonl` at the journal root protects active run logs during log retention only (flat `talents/*.jsonl` day indexes have no `_active` exemption); neither `_active.jsonl` nor `talents/speaker_labels.json` gates raw-media marking.

marking does not change segment navigability or audio/video playback. transcripts, entities, speaker labels, and summaries remain intact.

## environment variables

the `env` block stores managed provider API keys that the journal reads directly from `config/journal.json`:

```json
{
  "env": {
    "GOOGLE_API_KEY": "your-google-api-key",
    "ANTHROPIC_API_KEY": "your-anthropic-api-key",
    "OPENAI_API_KEY": "your-openai-api-key"
  }
}
```

**managed provider keys live exclusively in journal config.** for `GOOGLE_API_KEY`, `OPENAI_API_KEY`, and `ANTHROPIC_API_KEY`, the journal reads directly from `env` in `config/journal.json` and ignores ambient shell environment variables for those names. arbitrary keys placed in `env` are not exported into the process environment at CLI startup. this keeps journal config the single, predictable place that decides which provider keys are in effect (useful when you sync the journal across machines).

Plaud sync does not use `env`: sign in on the Plaud page under `sources`, or run `solstone journal importer --connect plaud` (credentials are stored in `config/plaud-sign-in.json`).

### template usage examples

the structured pronoun format enables proper pronoun usage in generated text and agent responses:

```python
# In templates or generated text:
f"{identity.pronouns.subject} joined the meeting"  # "he joined the meeting"
f"I spoke with {identity.pronouns.object}"         # "I spoke with him"
f"That is {identity.pronouns.possessive} desk"     # "That is his desk"
f"{identity.pronouns.subject} did it {identity.pronouns.reflexive}"  # "he did it himself"
```

for full documentation of the prompt template system, including variable categories, composition patterns, and adding new variables, see `docs/PROMPT_TEMPLATES.md` in the `solstone-journal` source repository.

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
- `backend` (string) – optional STT backend override: `"parakeet"` (local processing, with a speech pack or Parakeet depending on the language; Parakeet runs on Core ML on mac (`arm64`) and in the bundled parakeet.cpp helper on linux and windows), `"parakeet-cpp"` (the same, on linux and windows only), or `"confidential"` (speech-to-text through confidential processing, operated by sol pbc, when the confidential lane is active and `confidential_audio` is `true`; on desktop, falls back to local processing without checking the memory floor otherwise). leave unset to let the journal pick confidential processing when the confidential lane is active and `confidential_audio` is `true`, use local processing directly when the lane is active with `confidential_audio` set to `false`, or check the local memory floor when the lane is inactive. setting `"parakeet"` or `"parakeet-cpp"` explicitly forces local processing without checking the memory floor.
- `preserve_all` (boolean, legacy) – transcription no longer reads this key. a stored `true` is treated as `retention.empty_audio: "keep"`, whatever `retention.empty_audio` says, and `false` has no effect. turning the "keep audio with no speech" switch in storage settings on or off removes it. to set this by hand, remove it and set `retention.empty_audio`.
- `confidential_audio` (boolean) – allow speech-to-text through confidential processing, operated by sol pbc, when the confidential lane is active. absent means `true`; set to `false` to keep STT on local processing.
- `owner_voice_only` (boolean) – "leave out other voices". off by default; only `true` turns it on. while it is on, each new recording (imports excepted) keeps the owner's speech and leaves out stretches where only other people speak, scored against the owner's saved voice; other voices can remain and some of the owner's words can be missed. after the filtered words are saved, the journal deletes the recording's original audio file through retention and records the deletion; a deletion that cannot happen right away is retried daily for recordings dated in the last 30 days. recordings processed before it was turned on, and existing backups, are not changed. while it is on it takes precedence over `raw_media`, `retention.empty_audio` and `preserve_all` for the recordings it processes. turning it on is the owner's own decision, in the journal's settings, transcription, with a confirmation each time: an agent must not set it to `true` itself, through the settings API or by editing `config/journal.json`, and should send the owner there.

- `language` (string) – the language the journal's recordings are in, such as `"en-US"` or `"sv"`. absent means the journal's own language. the owner chooses it as the spoken language in settings, and the journal can set it itself, as `language_check` explains.
- `speech_packs` (object) – `auto_download` (boolean, absent means `true`) and `suppressed_languages` (list of languages whose speech pack the owner turned off). English, German, Greek, Spanish, French, Italian, Dutch, Polish and Portuguese use a speech pack on linux, windows and macs with apple silicon, and Parakeet when that pack is turned off or can't be used. while the pack is still on its way, recordings wait unless Parakeet is already installed. `backend` doesn't choose between the two: to use Parakeet for one of these languages, add its tag, such as `"en-US"`, to `suppressed_languages`.
- `language_check` (object) – written by the journal, not by hand. it shows that the journal has looked for a language that only Parakeet covers, in its recent transcripts, or in the languages set on the computer or in the browser used for setup. when it finds one, it saves it as `language`. `found` is that language or `null`, and `from` is `"recordings"` or `"computer"`. saving `language` in settings sets `found` to `null`.

**parakeet backend settings (`transcribe.parakeet`, mac Core ML only):**
- `model_version` (string) – Core ML parakeet model version: `"v3"`. default: `"v3"`.
- `timeout_sec` (number) – Core ML helper timeout in seconds. default: `120.0`.

**parakeet.cpp backend settings (`transcribe.parakeet-cpp`, linux and windows):**
- `device` (string) – runtime preference for the parakeet.cpp helper: `"auto"` (use a Vulkan GPU on linux when usable and VRAM headroom allows alongside a bundled local model, else CPU; blocks without falling back to CPU if an explicit `providers.local.vulkan_device_index` is unusable; windows always uses CPU) or `"cpu"`. default: `"auto"`. the per-chunk helper IPC transcription timeout is fixed at `300` seconds.

voice embeddings (wespeaker-resnet34) use Core ML with CPU fallback on mac and ios, and CPU-only elsewhere.

CLI flags can override settings: `--backend` selects the backend, and `--backend parakeet` uses Parakeet itself for that run if its model is installed.

## describe configuration

the `describe` block configures screen analysis settings for `solstone journal describe`:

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

**fields:**
- `max_extractions` (integer) – about how many frames to run detailed content extraction on per video; each screen is its own video. when a video has more readable frames than `max_extractions`, a model chooses which, aiming for about this many: it may pick fewer, or up to twice as many. when all readable frames fit within `max_extractions`, the model call is skipped and those frames are kept (subject to `low` and `ignore` caps). the first qualified frame is always kept. default: `20`.
- `categories` (object) – per-category overrides for importance and extraction guidance.
- `scene_cut_threshold` (integer) – scene-change sensitivity for screen frame analysis. frames at or above this perceptual-distance threshold bypass the stride floor. default: `25`.
- `min_stride_seconds` (number) – minimum seconds between analyzed frames when the frame is not a scene cut. default: `5.0`.
- `max_concurrent` (integer) – maximum concurrent screen describe jobs. default: `1`.
- `max_runtime` (integer or duration string) – wall-clock cap for each screen describe job, in seconds or a duration like `"30m"`. default: `1800`.

`depict` (still-image description) is a sense handler with the same `max_concurrent` / `max_runtime` config shape. its `max_runtime` default is `600` seconds.

### category overrides

each category (for example, `code`, `meeting`, `browsing`, `social`) can have:

| field | values | description |
|-------|--------|-------------|
| `importance` | `high`, `normal`, `low`, `ignore` | how a category's frames are treated when choosing what to read in detail. `high` and `normal` have no cap of their own, and `high` is listed first to the selection model. each `low` category keeps at most two frames per video where it is the main category; as a second category beside another it is still read. `ignore` is never read in detail, as the main category or a second one beside it; its frames are still categorized and described. default: `normal`. |
| `extraction` | string | custom guidance for when to extract content from this category. overrides the default from the category's `.md` frontmatter. |

`low` and `ignore` apply after the selection model answers, so the model cannot override them. the first frame of each video is always kept for context, but an `ignore` category on it is still not read in detail.

## providers configuration

provider and model choice is managed in the journal's `thinking` view. your journal stores that choice in `config/journal.json` under `providers`.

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

### live provider keys

**`providers.active`** controls the single provider and model used by generation requests. it contains:
- `provider` – `"google"`, `"anthropic"`, `"openai"`, `"chatgpt"`, `"local"`, `"none"`, or omitted. confidential processing uses `"local"` together with `providers.local` and `services.confidential`, configured from the journal's `thinking` view.
- `model` – explicit model id for that provider.

there is no implicit key-based selection or fallback. a missing or invalid active profile leaves no provider configured.

`chatgpt` uses no env key; sign in with `solstone journal thinking chatgpt sign-in`.

**`env`** stores managed cloud API keys:
- `GOOGLE_API_KEY`
- `ANTHROPIC_API_KEY`
- `OPENAI_API_KEY`

**`providers.local`** configures local model execution and an optional OpenAI-compatible endpoint. a custom endpoint is active only when both fields are present:
- `endpoint_url`
- `served_model_id`

optional `providers.local` fields:
- `vulkan_device_index` – non-negative whole number selecting the Vulkan GPU for bundled local thinking and linux `parakeet-cpp` `"auto"` placement (applies without `endpoint_url` or `served_model_id`). negative or unparseable values are ignored.
- `credential` – optional credential for the owner's custom endpoint.
- `sampling` – sampling parameters sent to the owner's own endpoint only: `top_p`, `min_p` and `presence_penalty` (numbers), `top_k` and `presence_context_size` (whole numbers). other keys are ignored. when absent, the endpoint uses its server's defaults.

### processing-run overrides

`talent_overrides."talent.system.<name>".disabled` (or `talent_overrides."talent.<app>.<name>".disabled`) is optional per-task metadata. only `disabled` is read; other keys such as `provider` and `model` are ignored.

## debug configuration

- `debug.log_talent_requests` (boolean) – off by default; only `true` turns it on. while it is on, every processing run writes the exact request it sent to its run log as a `generate_input` event, so a run can be replayed exactly as it ran. the recent-activity summary run (`pulse`) writes one whatever this says. the logs then hold another copy of what each run read, transcripts and screen text included, and a busy journal can grow by tens of megabytes a day. journal-log retention (`retention.journal_logs`) removes them with the rest of the run log, after 30 days by default, and deleting a segment, or erasing it from the trash, does not remove them sooner. backups keep them as long as they keep the rest of the journal, and erasing a segment from backups doesn't reach them. turn it on only when the owner asks for it, and off again when they're done.

## `faces`

- `enabled` (boolean) – "profile pics from meetings and photos" on desktop by default (labelled "profile pics from your meetings" when `faces.photo_match_enabled` is `false` or invalid). on by default: absent or `true` is on, `false` is off, and any other value is off. on desktop journals, faces in meeting frames are read on the owner's computer and kept privately in the journal, past meetings with recordings still in the journal are read gradually, still-photo faces can also be matched against people known from meetings while `faces.photo_match_enabled` is on (absent or `true`), and a person's page offers photos for the owner to choose. a connected agent can receive a person's photo, labelled `suggested` or `confirmed`. phone journals don't read faces and don't offer the switch. turning it off or on is the owner's own choice, in the journal's settings, vision: an agent must not change it either way, through the settings API or by editing `config/journal.json`, and should send the owner there. erasing face data is also there, and works only while this is off.
