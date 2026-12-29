# Original Media and Extracts

## The Three-Layer Architecture

solstone turns the original audio and video into actionable understanding through a three-layer pipeline:

```
┌─────────────────────────────────────┐
│  LAYER 3: AGENT OUTPUTS             │  Narrative summaries
│  (.md/.json files)                  │  "What it means"
│  - talents/<name>.md or .json (day) │
│  - talents/<name>.md or .json (seg) │
└─────────────────────────────────────┘
         ↑ synthesized from
┌─────────────────────────────────────┐
│  LAYER 2: EXTRACTS                  │  Structured data
│  (JSON/JSONL files)                 │  "What happened"
│  - audio.jsonl, *_audio.jsonl       │
│  - screen.jsonl, *_screen.jsonl     │
│  - events/*.jsonl (historical)      │
└─────────────────────────────────────┘
         ↑ derived from
┌─────────────────────────────────────┐
│  LAYER 1: CAPTURES                  │  Original media
│  (Binary media files)               │  "What came in"
│  - *.flac, *.m4a, *.mp3, *.ogg,     │
│    *.opus, *.wav (audio)            │
│  - *.mp4, *.webm, *.mov (video)     │
└─────────────────────────────────────┘
```

`LAYER 1` through `LAYER 3` are the layer identifiers used in code and logs.
Layer 1 is the original media: the audio and video files as they arrived.

### Vocabulary Quick Reference

**Pipeline Layers**

| Term | Definition | Examples |
|------|------------|----------|
| **Original media** | An audio or video file as it arrived | `*.flac`, `*.m4a`, `*.mp3`, `*.ogg`, `*.opus`, `*.wav`, `*.mp4`, `*.webm`, `*.mov` |
| **Extract** | Structured data derived from the original media | `*.jsonl` |
| **Agent Output** | AI-generated narrative summary | `talents/<name>.md` or `talents/<name>.json`; segment outputs use the segment's `talents/` directory |

**Organization**

| Term | Definition | Examples |
|------|------------|----------|
| **Day** | 24-hour activity directory | `20250119/` |
| **Segment** | 5-minute time window | `143022_300/` (14:30:22, 5 min) |
| **Span** | Sequential segment group | Import creating 3 segments |
| **Facet** | Project/context scope | `#work`, `#personal` |

**Extracted Data**

| Term | Definition | Examples |
|------|------------|----------|
| **Entity** | Tracked person/project/concept | People, companies, tools |
| **Occurrence** | Historical term; occurrence hook retired 2026-04-18 Sprint 4. Produced `facets/{facet}/events/{day}.jsonl`, still searchable via `search_journal(agent="event")`. | Meetings, messages, files |

## Imported Audio

The `imports/` directory stores audio files imported via the import app, along with their processing artifacts. Each import is organized by detected timestamp:

```
imports/
  └── YYYYMMDD_HHMMSS/           # Import directory (detected or owner-specified timestamp)
      ├── import.json            # Import metadata and processing status
      ├── {original_filename}    # Original uploaded audio file
      ├── imported.json          # Processed transcript in standard format
      └── segments.json          # List of segment keys created for this import
```

### Import metadata

The `import.json` file tracks the import process:

```json
{
  "original_filename": "meeting_recording.m4a",
  "upload_timestamp": 1755034698276,
  "upload_datetime": "2025-08-12T15:38:18.276000",
  "detection_result": {
    "day": "20250630",
    "time": "143256",
    "confidence": "high",
    "source": "Date/Time Original"
  },
  "detected_timestamp": "20250630_143256",
  "user_timestamp": "20250630_143256",
  "file_size": 13950943,
  "mime_type": "audio/x-m4a",
  "facet": "work",
  "processing_completed": "2025-08-12T15:41:42.970189"
}
```

Once processed, imports are linked into the appropriate day's segment via `imported_audio.jsonl` files that reference the original import location.

## Day folder contents

Within each day, material is organized into **segments** (timestamped duration folders). The folder name starts with the **segment key**, which usually identifies the segment (two streams can share a key, and so can two folders in one stream, such as `143022_300` and `143022_300_summary`) and follows this format:

- `HHMMSS_LEN/` – Start time and duration in seconds (e.g., `143022_300/` for a 5-minute segment starting at 14:30:22)

Each segment progresses through the three-layer pipeline: the original media arrives, extracts are derived from it, and agent outputs are synthesized.

### Stream identity

Every segment belongs to a **stream** — a named series of segments from a single source. Streams provide navigable chains linking each segment to its predecessor.

- `stream.json` – Per-segment stream marker containing:
  - `stream` – stream name (e.g., `"archon"`, `"import.apple"`)
  - `prev_day` – day of the previous segment in this stream (null for first)
  - `prev_segment` – segment key of the predecessor (null for first)
  - `seq` – sequence number within the stream

Stream names follow the convention: `{hostname}` for a source on this host, `{device_name}` for a linked device, `import.{type}` for imports (e.g., `import.apple`, `import.text`). Global stream state is tracked in the top-level `streams/` directory as `{name}.json` files.

Pre-stream segments (created before stream identity was added) have no `stream.json` and are handled gracefully as `None` throughout the pipeline.

### Location

A phone that sends location writes `location.jsonl` into its own segments: an iPhone or Watch file starts with a `solstone.location.segment/1` header, then `solstone.location.fix/1` readings and `solstone.location.visit/1` visits the iPhone reported; an Android file holds bare readings (`timestamp` in epoch milliseconds, `lat`, `lon`, `accuracy`). Times are UTC, and the readings' own times govern, not the segment key.

The journal names each day's readings at area level from place names bundled with it, and writes the words to `location.md` in the day folder (for example "readings near Golden, Colorado, United States, 14:00 to 14:10"). When the owner has downloaded location accuracy, a visit or a stay is also named by what lies within its margin of error ("near Pigtrain Coffee Company (coffee shop)") and "at" an outline that holds the whole margin, and a visit, a stay or a reading is "in" a neighbourhood or town whose boundary holds the whole margin. "near" describes the map around a position, never what the owner did there. A run of precise readings that stays within 100 m of the first of them for at least five minutes is listed as "a stay your journal worked out", with its first and last reading; approximate readings never make one. A visit that lasted several nights is written on every day it covers, with the same arrival and departure, once the phone has reported leaving; until then only the day it began has it. A stay or visit on a spot the owner has named carries that name ("at the climbing gym (a place you named)"). That file is search content, rebuilt from the segments that survive whenever they change, and it never holds coordinates. The map app shows the day itself.

## Layer 1: Original Media

Layer 1 is the original media: the binary audio and video files as the linked
devices sent them, unmodified.

`solstone journal grab` walks the screen material from day to stream to segment to screen to frame.
Without `--out` it lists what is available or shows one frame's details.
With `--out` it writes one or more frame images using the suffix you choose.
Name a screen by its video's file name without the extension, such as `screen`,
`display_1_screen` or `center_DP-3_screen`.

### Audio and screen files

A linked device's files sit in the segment folder, `<stream>/HHMMSS_LEN/` inside
the day folder, under the names the app sent. The solstone apps write these today:

| App | Audio | Screen video |
|-----|-------|--------------|
| macOS | `HHMMSS_LEN_audio.m4a` | `HHMMSS_LEN_display_<displayID>_screen.mp4`, one per display |
| Windows | `audio.flac` | `display_1_screen.mp4` |
| Linux | `audio.flac`, or `mic_audio.flac` and `sys_audio.flac` | `<position>_<connector>_screen.webm`, one per monitor |
| iPhone and iPad | `audio.m4a` | `screen.mp4` |
| Android | `audio.m4a` | `screen.mp4` |
| Apple Watch and Wear OS | `audio.m4a` | none |
| Garmin watch, through the phone app | `audio.ogg` | none |

On macOS the `HHMMSS_LEN_` prefix is the segment key the app sent. If that key
was already taken, the journal files the segment under a nearby one and each file
keeps its name. Linux position labels include `center`, `left`, `right`, `top`,
`bottom` and combinations like `left-top`.

So the apps write `.flac`, `.m4a` and `.ogg` audio, and `.mp4` and `.webm` video.
The journal also processes `.mp3`, `.opus`, `.wav` and `.mov`. Older journals and
imports hold other names, so find media by extension, not by name.

## Layer 2: Extracts

Extracts are structured data files (JSON/JSONL) derived from the original media through AI analysis.

### Audio transcript extracts

A transcript has its audio file's name with the extension replaced by `.jsonl`, such as `audio.jsonl` or `HHMMSS_LEN_audio.jsonl`. It contains a metadata line followed by one JSON object per transcript segment.

Example transcript file:

```jsonl
{"raw": "audio.flac"}
{"start": "00:00:01", "source": "mic", "text": "So we need to finalize the authentication module today."}
{"start": "00:00:15", "source": "sys", "text": "I agree. Let's make sure we have proper unit tests."}
```

**Metadata line (first line):**
- `raw` – path to processed audio file (required)
- `backend` – STT backend used (e.g., "parakeet", "parakeet-cpp")
- `model` – model used for transcription (e.g., "parakeet-tdt-0.6b-v3")
- `device` – device used for inference (e.g., "cuda", "cpu", "coreml")
- `compute_type` – compute precision used (e.g., "float16", "int8")
- `observer` – stored identifier: the name of the linked device the audio came from, when it came from one (optional)
- `topics` – legacy enrichment topics, still present in some existing journals
- `setting` – legacy enrichment setting, still present in some existing journals
- `warning` – legacy enrichment warning, still present in some existing journals
- `imported` – object with import metadata for external files (optional):
  - `id` – unique import identifier
  - `facet` – facet name for entity extraction
  - `setting` – contextual setting description

**Transcript statements (subsequent lines):**
- `start` – timestamp in HH:MM:SS format (required)
- `text` – transcribed text (required)
- `source` – audio source: "mic" or "sys" (optional)
- `speaker` – speaker identifier, numeric or string (optional, from native speaker analysis)
- `corrected` – legacy LLM-corrected version of text, still present in some existing journals
- `emotion` – legacy tone label, e.g., "excited", still present in some existing journals; never shown or returned

### Screen frame extracts

A screen analysis file has its video's name with the extension replaced by `.jsonl`, such as `screen.jsonl`, `display_1_screen.jsonl` or `center_DP-3_screen.jsonl`. Each file contains one JSON object per qualified frame. Frames qualify when they show significant visual change (≥5% RMS difference) compared to the previous qualified frame.

Example frame record:

```json
{
  "frame_id": 123,
  "timestamp": 45.67,
  "requests": [
    {"type": "describe", "model": "gemini-2.5-flash-lite", "duration": 0.5},
    {"type": "category", "category": "reading", "model": "gemini-3-flash", "duration": 1.2}
  ],
  "analysis": {
    "visual_description": "Documentation page showing API reference.",
    "primary": "reading",
    "secondary": "none"
  },
  "content": {
    "reading": "# API Reference\n\n## Authentication\n\nUse Bearer tokens..."
  }
}
```

**Common fields:**
- `frame_id` – sequential frame number in the video
- `timestamp` – time in seconds from video start
- `requests` – list of vision API requests made for this frame (type: "describe" for initial, "category" for follow-ups)
- `analysis` – categorization result with `primary`, `secondary`, and `visual_description`. Older records may also include `overlap`.
- `content` – object containing category-specific extracted content (see below)
- `detections` – optional detector provenance and object block with `engine`, `engine_ref`, `model`, `threshold`, `source` (`screen` or `still`), `gate`, `image`, and `objects`. `objects` is the raw, unfiltered detector output at the run threshold; each `bbox` is `[x_min, y_min, x_max, y_max]` in `image` pixels. The journal applies one read-side policy to it: on screen frames it drops `laptop`, `tv` and `cell phone` (the screen itself), keeps `person`, `car`, `bird`, `tie`, `bottle`, `cup`, `truck` and `bowl` at score 0.4 or higher (on stills, `laptop`, `tv` and `cell phone` too), and drops every other class; `solstone-core-format`'s `objects` module is the source of truth for that policy. What passes appears as an `**Objects:** person ×2, car` line in the frame's text, and per segment in `talents/objects.md`, which is searchable. When detection fails, the row carries `detection_error` (`reason_code: "rfdetr-unavailable"`) instead. Phone and camera stills keep the same block on their description row in the image's `.jsonl` sidecar.

  ```json
  {
    "engine": "rf-detr.cpp",
    "engine_ref": "ec73712e",
    "model": "rfdetr-nano-f16",
    "threshold": 0.25,
    "source": "screen",
    "gate": "primary:media",
    "image": {"width": 100, "height": 50},
    "objects": [
      {
        "class_id": 1,
        "class_name": "cup",
        "score": 0.72,
        "bbox": [1, 2, 3, 4]
      }
    ]
  }
  ```

- `error` – present when processing failed after retries
- `carried_from` – present on the first row when the screen had not changed since the previous segment. The row copies the described row's content with its own `frame_id` and `timestamp`; `{"segment": "<segment>", "frame_id": <id>}` names the segment and frame that were described, which may be further back than the previous segment, and `requests` is empty because no model was asked again.

**Category-specific content (inside `content` object):**
Each category file in `solstone/observe/categories/*.md` carries an extraction prompt; results are keyed by category name. `meeting` emits structured JSON, and other categories emit formatted markdown.

The vision analysis uses multi-stage conditional processing:
1. Initial categorization determines content type. See `solstone/observe/categories/` for the full list of categories.
2. Category-specific follow-up prompts are discovered from `solstone/observe/categories/*.md` files
3. Follow-ups run from the matching category `.md` file; `meeting` outputs JSON, and other categories output markdown

### Historical event extracts

The retired occurrence hook previously extracted time-based events from the day's transcripts—meetings, messages, follow-ups, file activity, and more. Those historical event rows were stored per-facet in JSONL files at `facets/{facet}/events/{day}.jsonl`. These files persist for historical search via `search_journal(agent="event")`.

```jsonl
{"type": "meeting", "start": "09:00:00", "end": "09:30:00", "title": "Team stand-up", "summary": "Status update with the engineering team", "work": true, "participants": ["Raelyn Miller", "Alice", "Bob"], "facet": "work", "agent": "meetings", "occurred": true, "source": "20250101/talents/meetings.md", "details": "Sprint planning discussion"}
```

**Common historical fields:**
- **type** – event kind such as `meeting`, `message`, `file`, `followup`, `documentation`, `research`, `media`, `deadline`, or `appointment`
- **start** and **end** – HH:MM:SS timestamps (or `null` when a time was not known)
- **title** and **summary** – short text for display and search
- **facet** – facet name the event belonged to
- **agent** – source generator type for the historical event row (for example `"meetings"`)
- **occurred** – `true` for historical event rows in `facets/*/events/*.jsonl`
- **source** – path to the output file that generated the event row
- **work** – boolean, work vs. personal classification
- **participants** – optional list of people or entities involved
- **details** – free-form string with additional context

These persisted historical files still allow the indexer to collect and search event rows across all facets and days.

## Layer 3: Agent Outputs

Agent outputs are AI-generated `.md` or `.json` files that provide human-readable narratives synthesized from the original media and extracts. JSON outputs are rendered to text through the formatter registry.

### Segment outputs

After the original media is processed, segment-level outputs are generated within each segment folder as `talents/<name>.md` or `talents/<name>.json`, depending on the talent's declared `output` format. `solstone journal talent list --schedule segment` lists the talents that write them.

### Daily outputs

Post-processing generates day-level outputs in the `talents/` directory that synthesize all segments.

**Which talents run:** the journal ships its talents, system ones and app-specific ones, each a `.md` file with JSON frontmatter (title, description, schedule, priority, output format). The `schedule` field says when one runs: `"segment"`, `"activity"`, `"cadence"`, `"daily"` or `"weekly"`; a talent without one runs only when a feature asks for it. `solstone journal talent list` lists them all, `--schedule daily` filters by schedule, `--json` prints each one's frontmatter, and `solstone journal talent show <name>` shows one.

**Output naming:**
- System outputs: `talents/{agent}.md` or `talents/{agent}.json`, depending on declared `output`
- App outputs: `talents/_{app}_{agent}.md` or `talents/_{app}_{agent}.json`, depending on declared `output`
- JSON outputs are rendered to text through the formatter registry
- Story fields (`story`, `relations`) live on the activity record in `facets/{facet}/activities/{day}.jsonl`

Each generator type has a corresponding template file (`{name}.md`) that defines how the AI synthesizes extracts into narrative form.
