# Linked-device observation

Multimodal desktop records and AI-assisted analysis.

## Linked-device architecture

### Partial audio evidence

The macOS client adds an optional `audio_capture` object to protocol-v3 `meta`.
The [generated v1 schema](../core/crates/solstone-core-transcripts-web/tests/fixtures/audio-capture-v1.schema.json)
and [Swift-emitted example](../core/crates/solstone-core-transcripts-web/tests/fixtures/audio-capture-v1.example.json)
are mirrored from `solstone-macos/contracts/`; the producer's native test detects
drift. This is an additive evidence contract, not an upload-admission requirement.

`state` describes recording lifecycle and known capture issues. Source counters
count original frames, including dropped writer input, and interrupted checkpoints
are lower bounds. `finished` does not prove that speech was present or that every
intended frame arrived. `remix` separately describes the current copy disposition;
one `prior_outcome` retains earlier copy failure without granting cleanup authority.
Only the existing explicit `unreadable_audio_sources` IDs retain their established
acknowledged-sidecar disposal meaning.

Ingest receipts preserve this object even when only screens arrive. The transcript
segment response reads those receipts independently of media or transcript files,
retains earlier source failures across duplicates, and exposes bounded diagnostics
through the existing warning details. Limits are 32 sources, 16 failures per source
and 256 KiB per capture object. Malformed, unsupported or unreadable evidence is
unknown/unavailable; historical absence does not imply healthy capture or create
a loss warning. Completed later copies display earlier failures as history.
Empty or failed audio transcript headers also carry the optional capture object.

Linked-device clients send segments to the journal through protocol v3 at [`POST /app/devices/ingest`](openapi/client-ingest-contract/projection.openapi.json). Each multipart request has one JSON `envelope` part and its `files` parts, sends `X-Solstone-Protocol-Version: 3`, and authenticates with the linked-device mTLS identity. The linked-device contract is the source for the request and authorization rules. Each client runs independently; the solstone app stores and processes the resulting journal.

| Linked-device client | What it records | Repo | Runs as |
|----------|-----------------|------|---------|
| **solstone-linux** | Screen + audio on Linux | `solstone-linux` | systemd user service / standalone |
| **solstone-macos** | Screen + audio on macOS | `solstone-macos` | Native menu bar app |
| **solstone app (terminal)** | Tmux terminal sessions | the `tmux` source of `solstone-linux` and `solstone-macos` | part of the app, off until the owner turns it on |
| **solstone-windows** | Audited protocol-v3 ingest consumer | `solstone-windows` | — |

An authenticated linked device may upload browser JSONL with `source="browser"` through the existing protocol-v3 ingest path; admission is independent of `solstone journal sense`, `solstone journal transcribe`, and `solstone journal describe`; each finalized segment period is one immutable `browser_pages.jsonl`. Allocation, reconciliation, reserved-marker, and segment-listing behavior follow the rules specified below.

### Calendar notes

A linked device may send the owner's calendar as calendar notes, with `source="calendar"`, through the same protocol-v3 ingest path. It sends them only to a journal whose `/api/system/status` lists `calendar_notes` in its `capabilities` array; every platform the journal is built for lists it. A journal recognizes a calendar stream by that bound source alone.

- **File.** Each envelope carries one file named `calendar_<id>.jsonl`, where `<id>` is the 64-character lowercase hex SHA-256 of the file's bytes. Each line is compact JSON with sorted keys, lines are sorted by `event` and then `occurrence` (null first), and the file ends with a newline, so a resend is recognized as a duplicate. A file holds at most 5,000 lines and 8 MiB; larger sets split into consecutive files for the same window.
- **Window.** `day` and `segment` name one window on the journal's 300-second grid. Every line's `changed_at`, read as wall-clock time in its own offset, falls inside that window. The journal checks each line against its own offset, never against `meta` or the journal's configured zone.
- **Lines.** Every key is always present, with `null` for a value that is not known: `v` (`1`), `change` (`added`, `changed` or `removed`), `event`, `occurrence`, `changed_at` (RFC 3339 with an offset), `calendar`, `title`, `location`, `notes`, `url`, `start`, `end`, `all_day`, `time_zone`, `organizer`, `attendees` and `repeats`. A timed event's `start` and `end` carry the event zone's offset, a floating event's carry none, and an all-day event's are dates with `end` the day after its last day. A `removed` line carries only the last-known `title` and `calendar` besides its identity and `changed_at`. Unknown keys are ignored.
- **Identity.** An event's identity is its `event` and `occurrence`. Occurrences compare as normalized values, so `…T15:00:00Z`, `…T15:00:00.000Z` and `…T15:00:00+00:00` are one occurrence. Repeating events arrive already expanded, one line per occurrence.
- **Answers.** `ok`, `duplicate` and `collision` mean delivered. `segment_removed` means a removal of that window's segment is still in progress, and the notes are not sent again; a segment the owner removed earlier takes them again as new data. A file that breaks any rule is refused whole with `calendar_note_invalid`, and so is a calendar file under another source or any other file under the calendar source.

A kept file is stored exactly as sent and queued for search at once. It sends no processing event and does not mark its day as changed: a calendar note is not something the owner did, so sense, the daily and weekly units, the maintenance schedule, health and the agent transcript listing leave it out. Search finds each note on the day it was stored and lists every event under the days it happens, as described in [THINK.md](THINK.md#calendar-listing).

Importing a calendar exported as an `.ics` file writes notes in the same format beside each import window's transcript; [THINK.md](THINK.md#calendar-listing) describes how they differ.

### Obsidian notes

The solstone app on the device where a vault lives reports each note change to its journal with `source="obsidian"`, through the same protocol-v3 ingest path. It sends only to a journal whose `/api/system/status` lists `obsidian_notes` in `capabilities`. The wire contract is in the [client ingest contract](openapi/client-ingest-contract/projection.openapi.json) and the producer's golden lines.

A file named `obsidian_<sha256>.jsonl` carries a window's changes. It is validated whole, and refused whole with `obsidian_note_invalid` if any rule breaks. It is never stored: ingest applies its lines to the journal's private state under `config/obsidian-vaults/` and writes one `note_transcript.md` for the window, holding only what changed. A note seen for the first time is the whole note. An edit holds what was inserted, with a count of the words removed and never the words themselves. A rename or delete is one entry, and link rewrites caused by a rename fold into it. An upload that changes nothing, such as a resend or a second device reporting what the journal already has, writes nothing and answers `duplicate`. A window later than the journal's today answers `obsidian_note_ahead` and the device sends it again later.

The private state is one file per note holding its latest text, used only to work out what changed. It is never a memory, never indexed and never served. `GET /app/devices/ingest/obsidian/vaults` lists vaults held from other devices, so an app can warn before the first send of a vault with the same name. A vault's notes from before the last week take the import place on the priority ladder and send no live processing event.

### Screenshots

The solstone app on a device sends each screenshot the owner takes with `source="screenshots"`, through the same protocol-v3 ingest path, one screenshot to an upload. It sends only to a journal whose `/api/system/status` lists `screenshots` in `capabilities`, and holds them until it does. The wire contract, every answer and what a device does on each, is the upload operation's `x-sources.screenshots` in the [client ingest contract](openapi/client-ingest-contract/projection.openapi.json), with [golden envelopes](openapi/client-ingest-contract/fixtures/screenshots-golden.jsonl).

- **File.** One `screenshot_screen.<png|jpg|jpeg|webp>`. An accepted type is the bytes exactly as the platform saved them. A type outside png, jpg, jpeg and webp is converted to PNG on the device, keeping its metadata, and these are the bytes of that PNG. At most 64 MiB and 100,000,000 pixels. The `_screen` stem puts the image, and what describe writes beside it, in the screen family.
- **Time and place.** `meta.screenshot` carries `v` (`1`), `captured_at` (RFC 3339 with its offset, from the platform or the file, never a model) and `taken_from` (`platform` or `file`). `day` and `segment` are that moment's date and second in its own offset, `HHMMSS_1`, so the screenshot lands at its capture second in the sending device's screenshots stream. A day later than the journal's today answers `screenshot_ahead`, and the device sends it again later. Anything else that breaks the contract is refused with `screenshot_invalid`, and so is a screenshot file under another source.
- **One memory.** A screenshot is the SHA-256 of its bytes. The source keeps its own record of what it received, one file per screenshot under `config/screenshots/received/`, written once the segment is durable. The same bytes from a second device, or sent again after a re-scan, a turn-back-on or a re-pair, answer `duplicate`. The record outlives a segment's delete, so a sync never brings back a screenshot the owner deleted; the Import page is a separate path and brings a file in as new data. A record that can't be read refuses the upload as retryable rather than reading as empty.
- **Reading.** The journal reads a screenshot the way it reads a screen: sense sends it to describe, not depict, under the owner's processing choice. It stays in its segment as the only copy, so the segment's trash takes all of it. A screenshot from before today is history arriving: the daily catch-up takes it, it holds the import place on the priority ladder, and earlier days' briefings stay as they were.

### Library photos

The solstone app on an iphone or ipad sends each photo the journal chose from the owner's photo library with `source="photos"`, through the same protocol-v3 ingest path, one photo to an upload. It sends only to a journal whose `/api/system/status` lists `photos_library_ingest` in `capabilities`. The wire contract, every answer and the class of action a device takes on each, is the upload operation's `x-sources.photos` in the [client ingest contract](openapi/client-ingest-contract/projection.openapi.json), with one declared case per answer in [`fixtures/wire-behavior.json`](openapi/client-ingest-contract/fixtures/wire-behavior.json).

- **File.** One `library_photo.jpg`: the reduced copy of the photo the device leased, sent unmodified. `meta.photo` carries `v` (`1`), the leased `asset_id` and `cloud_id` when the device knows one. A photos upload of any other shape, and `library_photo.jpg` under another source, is refused with `envelope_invalid`.
- **Placement.** The upload's `day` and `segment` are ignored. The photos library's receipt, the same one `POST /app/devices/photos-library/copy` uses, places the photo at its capture second in the journal's `photos` stream, and the answer names that coordinate. A photo already received answers `duplicate` with its `existing_day` and `existing_segment`. A photo settled as left out before any receipt answers `duplicate` with no coordinate.
- **Holding.** Until the owner's selection is settled, or while the source is turned off in config, a photo answers `503 photo_selection_pending` and the device holds it. A photo the journal no longer wants answers `409 photo_not_wanted`. Photos take no source lock: the photos library's own lock orders every receipt, and a wait on it past 15 seconds answers `503 journal_write_failed`. `gone` and `icloud_waiting` reports stay on the copy route.

## Commands

| Command | Purpose |
|---------|---------|
| `solstone journal transcribe` | Audio transcription (native STT + speaker embeddings) |
| `solstone journal describe` | Visual analysis of screen recordings |
| `solstone journal grab` | Walk available screen frames and optionally write frame images |
| `solstone journal sense` | Unified observation coordination |

## Architecture

```
Linked-device clients (standalone, per-platform repos)
       ↓ HTTP multipart upload
Linked-device Ingest API (protocol-v3 multipart via mTLS)
       ↓
   Raw media files (*.flac, *.m4a, *.ogg, *.mp4, *.webm, tmux_*.jsonl)
       ↓
solstone journal sense (coordination)
   ├── solstone journal transcribe → audio.jsonl
   └── solstone journal describe → screen.jsonl
```

## Journal processing

Screen/audio collection, platform activity detection, and the upload client live
in the per-platform repositories (`solstone-linux`, `solstone-macos`).
The journal processes the resulting records with:

- **`solstone journal sense`** dispatches transcription and description jobs.
- **`solstone journal transcribe`** creates audio transcription and speaker-analysis embeddings. Its exit-code contract is [here](transcribe-failure-and-telemetry.md).
- **`solstone journal describe`** analyzes screen records using the category guidance in [SCREEN_CATEGORIES.md](SCREEN_CATEGORIES.md).
- **The linked-device ingest service** handles protocol-v3 upload and segment-listing reconciliation.

### Vision input sizing

Image sizing depends on the processing phase. The application never enlarges an
input image.

| Path | Application sizing |
|---|---|
| Frame categorization (`observe.describe.frame`) | 1024 image-token area budget, with a 1920px longest-side ceiling, for all providers |
| Category extraction (`observe.describe.<category>`) | 1920px longest-side ceiling |
| Still depiction (`observe.depict`) | 1920px longest-side ceiling |
| Image/document import vision | 1920px longest-side ceiling |

The [native describe pipeline](../core/crates/solstone-core-describe/src/pipeline.rs)
applies the same categorization resize before dispatch to bundled runtimes,
configured BYO OpenAI-compatible endpoints, and cloud providers. The
[resize helper](../core/crates/solstone-core-describe/src/decode.rs) implements
the 1024 budget as an image-area ceiling of `1024 × 32 × 32 = 1,048,576` pixels.
This is an application sizing budget; actual image-token counts depend on the
model's preprocessor. Detailed extraction uses the original decoded frame with
only the 1920px longest-side ceiling, preserving more detail than categorization.

## Standalone clients

Each client is a standalone package in its own repository, with its own recording internals and lifecycle:

- **`solstone-linux`** records screen and audio on Linux; it runs as a systemd user service.
- **`solstone-macos`** records screen and audio on macOS; it is a native menu-bar app.
- **The solstone app's terminal source** records tmux terminal sessions, in `solstone-linux` and `solstone-macos`, off until the owner turns it on. Earlier installs of `solstone-tmux` still upload the same format.
- **`solstone-windows`** is an audited protocol-v3 ingest consumer.

All linked-device segments use the same [protocol-v3 contract](openapi/client-ingest-contract/projection.openapi.json). Device association and the linked-device mTLS identity authorize uploads and reconciliation. Legacy device-record keys do not authorize this path.

The journal derives duplicate identity from the segment directory on disk, not
from an append-only history index. For an upload, the server looks
under `chronicle/<day>/<stream>/` for segment directories sharing the requested
`HHMMSS` start, checks the exact requested key first, then checks the remaining
candidates lexicographically. The content set is the uploaded audio/video files
when the bundle has any; otherwise it is the uploaded non-reserved files, so
tmux-style JSONL-only bundles never match on an empty media set.

Reserved segment markers, including `stream.json` and `ingest.json`, are
journal-authored. If a client includes those names in a bundle, the bytes are
validated when covered by the journal contract, but they are not written from the
client payload and are recorded in receipt history as received-not-written.
Segment listings filter those audit-only records so clients never treat
journal-authored marker files as proof that their own marker bytes are held.

Every resolution into an existing candidate records `duplicate`. The
[reconciliation contract](openapi/client-ingest-contract/projection.openapi.json)
then lets `/app/devices/ingest/segments/<day>` corroborate that result for
linked-device clients before they remove local files, including segments that
were originally created by import or transfer.

Segment listings report each uploaded file as `present`, `processed`, or
`missing`. `present` means the recorded file still exists at its exact path.
`processed` applies only to raw audio/video media whose recorded path is absent
but whose same-stem JSONL sidecar at that segment path carries a terminal
`solstone.processing.v1` proof for the original input size. Legacy segments
without `ingest.json` use that proof to dedupe absent raw media, then graduate to
a manifest on the next resolution. Anything else is `missing` and remains
eligible for upload healing.

### Local diagnostics

The journal-side sense processor emits a local diagnostics event on
Callosum `observe.status` at startup and on its five-second cadence. It supports
local views such as the TUI; it is not a linked-device upload or reconciliation
operation.

## Output Formats

See the [output reference](../core/payload/solstone/talent/journal/references/captures.md) for detailed extract schemas:
- Audio transcripts: `audio.jsonl` with timestamps (speaker detection not included)
- Screen analysis: `screen.jsonl` with frame-by-frame categorization
- Protected video notes: `{segment}_protected_video.jsonl` on the next desktop segment. Each JSONL row has `t` of `protected_video`, `ts` and `end_ts` as epoch milliseconds, `service`, and optional `app` and `title`. Ingest stores the submitted name and does not validate the file; readers skip bad lines. A row means recording paused while that service's window was on screen; it is not proof the owner watched anything, and the interval ended before the segment that carries the file.
- Desktop activity notes: any file whose name ends with `_desktop_activity.jsonl`, and a segment may hold more than one. Ingest stores the bytes and does not validate the file; readers skip bad lines. A row is API metadata, not proof the owner read, typed, or approved anything.

## Configuration

Requires a resolved journal (see [environment.md](environment.md)). Vision and
STT use the active brain and bundled local runtimes; owner cloud keys live in
`config/journal.json`.

## tmux pane snapshots

The [producer's frame format](https://github.com/solpbc/solstone-linux/blob/main/crates/solstone-terminal/FORMAT.md)
defines `content.tmux.panes`. Alongside screen text and geometry, new frames may
include `cursor_x`, `cursor_y`, `cursor_visible`, `alternate_on`, and
`pane_in_mode`. Older frames omit them. These fields remain in stored originals;
the native screen-talent projection ignores them, and terminal Sense reads the cursor and pane mode to find typed input ([THINK.md](THINK.md) § Terminal segments).
Every frame of a session the owner listed in `output_sessions` may also carry
`content.tmux.output_session: true`; the projection ignores it too, and terminal
Sense reads it to tell the session is listed.
The raw frame codec remains lossless. Cursor and mode changes alone do not make
the producer save another screen.
