# Callosum Protocol

Callosum is a JSON-per-line message bus for real-time event distribution across solstone services.

## Protocol

**Transport:** Desktop Unix clients pass the journal's logical
`health/callosum.sock` address through `solstone_core_callosum::endpoint_path`.
When the journal has a runtime namespace, that resolver selects `callosum.sock`
beside `journal.sock`; otherwise it keeps the journal-local socket. Embedded
Unix hosts retain their local transport. Windows uses an authenticated,
deterministically named pipe derived from that journal endpoint. The Windows
pipe accepts only the current user and rejects remote clients: this is a cross-user/cross-identity
and remote-network boundary, not a defense against malware already running as that same user/SID.

**Format:** Newline-delimited JSON. Broadcast to all connected clients.

**Message Structure:**
```json
{
  "tract": "source_subsystem",
  "event": "event_type",
  "ts": 1234567890123,
  // ... tract-specific fields
}
```

**Required Fields:**
- `tract` - Source subsystem identifier (string)
- `event` - Event type within tract (string)
- `ts` - Timestamp in milliseconds (auto-added by server if missing)

**Behavior:**
- All connections are bidirectional (can emit and receive)
- No routing, no filtering - all messages broadcast to all clients
- Clients should drain socket continuously to prevent backpressure

---

## Tract Registry

> **Note:** This registry is kept intentionally high-level. For detailed field schemas and current implementation, always refer to the source files listed - they are the authoritative reference.
>
> **Bus events vs durable rows.** Most events here are broadcast on the bus. Some are written **only** to a segment's `events.jsonl` and never broadcast; they are marked *durable-only* below. The generated wire vocabulary is `core/fixtures/callosum_registry.json`. ⚠ It does not track that distinction: it omits `observe.interrupted` but still lists `observe.transcribed`, which is durable-only.

### `cortex` - Agent execution events
**Source:** `solstone-core-cortex`
**Events:** `request`, `start`, `thinking`, `tool_start`, `tool_end`, `finish`, `error`, `talent_updated`, `info`, `status`, `cancel`, `dry_run`, `progress`, `text_delta`, `tool_budget_exhausted`, `warning`, `budget_escalation`
**Details:** See [CORTEX.md](CORTEX.md) for agent lifecycle, configuration, and event schemas

**`info` note:** `info` is the vocabulary for cortex telemetry. See [CORTEX.md](CORTEX.md) for its schema.

### `work` - Talent-run, reflection, and support-draft events
**Source:** talent-run and support-draft producers. There is no native producer on this tract today; the vocabulary is closed so a future dispatcher cannot silently grow it.
**Events:** `talent_queued`, `talent_spawned`, `talent_finished`, `talent_errored`, `result`, `reflection_ready`, `support_draft`, `support_submit_claim`
**Purpose:** Live talent-run status, thinking `reflection_ready`, and support draft/submit-claim. Unknown event kinds are rejected. Closedness lives in `callosum.work.event` (`classification: closed`, `unknown_value_behavior: reject`), published in the OpenAPI `x-vocabularies` and the client-ingest `manifest.json` `vocabularies[]`. The registry-level `callosum.tract_event` stays extensible. `cortex` carries talent-worker lifecycle events; `think` carries daily processing events. `work` is also an owner-facing facet id — tract and facet are different namespaces.

### `supervisor` - Process lifecycle management
**Source:** `solstone-core`. Most events are emitted from `src/supervisor/bus.rs`, which wraps queue, process and schedule types from `solstone-core-system`. `service_stop` is the exception: it is a Windows-only one-shot write to the socket from `src/service_windows.rs`.
**Events:** `started`, `stopped`, `held`, `restarting`, `status`, `queue`, `scheduled`, `provider_runtime`, `service_stop`, `request`, `restart`, `drain`, `skipped`, `sync_conflict`
**Listens for:** `request` (task spawn), `restart` (service restart), `drain` (catchup work)
**Key fields:** `ref` (instance ID), `service` (name), `pid`, `exit_code`
**Purpose:** Unified lifecycle events for all supervised processes (services and tasks)

**Per-command task queue:** Tasks are serialized by command name (e.g., "indexer"):
- If no task with that command is running → run immediately
- If command is already running → queue the request (FIFO)
- Deduped by exact `cmd` match (same command+args won't queue twice)
- When task completes → next queued request runs automatically, once the supervisor has proven the finished task's processes are gone
- If it cannot prove that, the command is held: each of its refs gets one `held` event (`service`, `ref`, `reasons`), later requests keep queuing, and `solstone journal health` lists it. Its `stopped` events follow once a later check proves the processes gone

**Ref tracking:** Callers can provide a `ref` field in requests to track completion:
- If omitted, supervisor generates a timestamp-based ref
- `stopped` events include the ref, allowing callers to match their request
- When duplicate requests are deduped, their refs are coalesced - all refs receive `stopped` events when the single execution completes

**Queue event:** Emitted when queue state changes:
```json
{"tract": "supervisor", "event": "queue", "command": "indexer", "running": "ref123", "queued": 2, "queue": [{"refs": ["ref456"], "cmd": ["solstone", "journal", "heartbeat"]}]}
```

### `logs` - Process output streaming
**Source:** `solstone-core` (`src/supervisor/bus.rs`), from the output of the processes the supervisor runs
**Events:** `exec`, `line`, `exit`
**Key fields:** `ref` (correlates with supervisor), `name`, `stream` (stdout/stderr), `line`
**Purpose:** Real-time stdout/stderr streaming and process exit events

### `observe` - Multimodal capture and processing
**Sources:**
- Capture: linked-device clients (solstone-linux, solstone-macos, and earlier solstone-tmux installs) upload through native client ingest
- Processing: native `solstone journal sense`, `solstone-core-describe`, native `solstone journal transcribe`

**Events:**
| Event | Emitter | Purpose |
|-------|---------|---------|
| `status` | sense | Periodic state (every 5s) - see the status emitter in `solstone-core-sense` (`dispatch.rs`) |
| `observing` | ingest | Recording window boundary crossed, files saved |
| `detected` | sense | File detected, and its handler spawned or, for a recording, given to a transcribe process that was waiting for one |
| `described` | describe | Vision analysis complete |
| `transcribed` | transcribe | Audio transcription complete (includes VAD metadata). **Durable-only**: appended by `solstone-core-transcribe` (`event.rs`), never broadcast |
| `observed` | sense | All files for segment fully processed (may include errors) |
| `interrupted` | sense | Segment processing interrupted during graceful shutdown. **Durable-only**: appended by `solstone-core-sense` (`dispatch.rs`), never broadcast |
| `memory_throttle_started` | sense | Handler waiting for memory headroom |
| `memory_throttle_completed` | sense | Handler admitted or stopped after memory throttle |

**Common fields:** `day`, `segment`, `stream` (stream name, e.g., `"archon"`, `"import.apple"`)
**`observing` event fields:**
- `cid` (str): Linked-device client identity for this ingest.
- `source` (str): Client-supplied source selected with `cid` when binding the native stream.
- `meta` (dict, optional): Metadata dict from the ingest request. Contains any client-provided fields (e.g., `facet`, `setting`). Passed to handlers via `SEGMENT_META` env var (or the job line, for a transcribe process that is already running) and unrolled into JSONL metadata headers.
- `stream` (str, optional): Native stream name identifying the segment source.

**`interrupted` event fields:**
- `reason` (str): Reason for interruption (`"shutdown"`)
- `handlers` (list[str]): Array of unfinished handler names
- `day` (str), `segment` (str), `stream` (str, optional)

**`observed` event fields:**
- `stream` (str, optional): Stream name, forwarded from the originating `observing` event.
- `error` (bool, optional): `true` if any handler failed during segment processing
- `errors` (list[str], optional): Error descriptions for failed handlers (e.g., `["transcribe exit 1"]`)

**Correlation:** `detected.ref` matches `logs.exec.ref`; `segment` groups files from same capture window

**Imports:** an import sends `observed` with `batch: true` for its first 32 segments only. It is a nudge to refresh, not a record per segment; `supervisor.drain` starts the thinking.

**Event Log:** A segment's `events.jsonl` is a mixed durable log with two kinds of writer.
- **Copied from the bus:** the supervisor appends `observe` and `think` events that carry `day` + `segment` (`solstone-core/src/supervisor/tick.rs`, `handle_segment_event_log`). That allowlist is the whole set it copies.
- **Appended directly by the producer**, never broadcast: `observe.transcribed` (transcribe), `observe.interrupted` (sense), device-ingest records (ingest), and the `retention` tract's rows.
- **Path:** `<day>/<stream>/<segment>/events.jsonl` when the event carries a `stream`, and `<day>/<segment>/events.jsonl` when it does not.
- **After a removal:** the supervisor can append a line to a segment that was just removed, beside its tombstone. Daylio, chat, note, calendar and text imports still take that place later when the log holds only `observe.observed` and `think` progress about that segment (`solstone-core-segment/src/late_log.rs`), and the log stays. Any other row can be read back as if it were about the new segment, so it keeps the place taken. Writers that need an empty folder, or put body records there, leave the place as it is.

### `importer` - Media import processing
**Source:** `solstone-core-import`
**Events:** `started`, `status`, `completed`, `error`, `file_imported`, `enrichment_ready`
**Key fields:** `import_id` (correlates all events), `stage`, `segments` (created segment keys), `stream` (stream name, e.g., `"import.apple"`)
**Stages:** `initialization`, `segmenting`, `transcribing`, `summarizing`
**Purpose:** Track media file import from upload through transcription to segment creation

### `link` - Secure listener and device-link events
**Source:** `solstone-core-convey-shell` (`network.rs`) and `solstone-core-sol-link`
**Events:** `pair_complete`, `last_seen`, `stream_reset`
**Purpose:** Report device pairing, secure-listener handshake activity, and stream-reset diagnostics. `pair_complete` is emitted directly by the network route. The secure-listener runtime supplies a `link`-tract callback that relays the `last_seen` and `stream_reset` events emitted by its accept loop.

### `think` - Generator and agent processing
**Source:** `solstone-core-thinking`
**Events:** `started`, `status`, `group_started`, `group_completed`, `talent_started`, `talent_completed`, `completed`, `segments_started`, `segments_completed`, `memory_throttle_started`, `memory_throttle_completed`, `daily_complete`
**Key fields:** `mode` ("daily"/"segment"/"activity"/"flush"), `day`, `segment` (when mode="segment" or "flush"), `activity` and `facet` (when mode="activity")
**Purpose:** Track think processing from generators through scheduled agents
**`status`** - Periodic progress (every ~5s). Fields: `mode`, `day`, `segment`, `stream`, `agents_completed`, `agents_total`, `current_group_priority`, `current_agents` (list of running agent names). In `--segments` batch mode, also includes `segments_completed`, `segments_total`. In activity mode, includes `activity`, `facet`.

### `storage` - Storage health warnings
**Source:** no native producer emits this tract today; the vocabulary stays declared so a future producer has a name to use. Checked 2026-09-16 by searching every `src/` tree and the browser assets for the tract name.
**Events:** `warning`
**Purpose:** Surface storage conditions that need attention while retaining a shared notification path for owner-facing alerts.

### `notification` - In-app notification display
**Source:** `core/crates/solstone-core-convey-shell/assets/static/websocket.js` (client-side listener; any service can emit)
**Events:** any (event name is not interpreted)
**Key fields:** `title` (string), `message` (string), `icon` (string, Lucide icon name), `action` (string, URL path), `autoDismiss` (number, ms), `app` (string, app name)
**Defaults:** `app` → "system", `icon` → "mailbox", `title` → "Notification" (applied by `AppServices.notifications.show()`)
**Purpose:** Forward Callosum events directly to the browser notification UI — any service can trigger an in-app notification card by emitting to this tract

### `owner_notice` - Owner notices, once per episode
**Source:** producers that positively know a fact the owner should hear about: device pairing and first agent grant (`solstone-core-convey-shell` `network.rs`, `solstone-core-mcp-endpoint` `oauth/token.rs`), turned-away uploads (`solstone-core-ingest` `rejection_notice.rs`), low disk (`solstone-core` `supervisor/disk_space.rs`), and persistent backup failure (`solstone-core-backup-runtime` `owner_notice.rs`)
**Events:** `raise`, `clear`
**Key fields:** `key` (string, stable episode id `<family>:<id>`; the family becomes the push kind), `title` (string), `message` (string), `action` (string, `/app/` path only)
**Consumer:** the push subscriber in `solstone-core-convey-shell` (`owner_notices.rs`), with the episode record in `solstone-core-push` (`owner_notice.rs`, `health/owner-notices.json`)
**Purpose:** Announce the current truth, re-announcing on each observation. A `raise` that starts an episode pushes once to push-enabled devices and shows a `notification` card keyed `owner_notice:<key>`; repeats show nothing. A `clear` ends the episode, and pushes and shows only when it carries a `title`. Lines from separate one-shot senders can arrive out of order, so producers stay level-triggered.

### `navigate` - Browser navigation control
**Source:** `solstone journal navigate` (`solstone-core-journal-cli`)
**Events:** `request`
**Key fields:** `path` (string, URL path)
**Consumer:** `core/crates/solstone-core-convey-shell/assets/static/websocket.js` (built-in listener)
**Purpose:** Navigate the browser to a URL path. Workspace-local facet selection stays in that workspace's URL/query contract.

### `retention` - Raw-original deletion records
**Source:** `solstone-core-retention` (`door.rs`, `release_raw`; `owner_voice.rs`; `remove_marked.rs`; `let_go.rs`)
**Purpose:** Record why the journal deleted a raw original, so the transcripts page names a cause only from a record and never from a missing file, record an original that voice-only transcription keeps for good because it changed after it was transcribed, and tell an upload that is a file's only copy from one its owner let go of.
**Events:** `original_deleted`, `original_recovered`, `original_release_refused`, `original_uploaded`, `original_offloading`, `original_erased`
**Key fields:**
- `name` (string): The filename within the segment directory (e.g., `"audio.flac"`, `"screen.webm"`)
- `class` (string): Wire cause tag (`"policy_raw_release"`, `"offload_raw_release"`, `"owner_raw_release"`, `"owner_voice_raw_release"`)
- `reason` (string, `original_release_refused` only): `"size_changed"` or `"bytes_changed"`
- `item` (string): The trash item the row is about. `original_deleted` has it only when the file went to the trash as itself
- `manifest_id` (string, `original_uploaded` and `original_offloading` only): The upload, as the offload record names it
- `witness_id` (string, `original_offloading` only): The file's copy in that upload, as the offload record names it
- `files` (array, `original_uploaded` only): The files of that upload, each with its `name` and `witness_id`
- `journal_id`, `folder` (`original_uploaded` only): The journal's folder and the recording's, by the numbers their disk gives them
- `uploads` (array, `original_erased` only): The uploads of that file nobody depends on, each with its `manifest_id` and `witness_id`
- `ts` (integer): Milliseconds since Unix epoch
**Semantics:**
- Durable-only: written to `chronicle/**/<seg>/events.jsonl`. `original_deleted` is written by the deletion door after a confirmed unlink
- `original_uploaded` is written once a new upload is on record, in the log of the very recording it was made of. A moved recording takes its log along, another can come to its place with the same files, and an export carries a copy of the log. So only the very folder the line names may depend on that upload. Anywhere else, and without the line, the upload isn't used again, no approval removes a file for it, and it is never taken for one its owner let go of
- `original_offloading` is written and synced **before** an approval removes a file that an offload names, and is never taken back: from then on that upload may be the file's only copy. If it can't be written, the file stays
- `original_erased` is written **before** the trash erases an original, for the uploads that are shown to be of it. Bringing back, turning backup off and erasing from backups go by it once the file itself is gone
- An older version writes none of these three. One that approves an offload in the same journal leaves no `original_offloading`, and if it also stops before its `original_deleted` row, a later version can take that upload for one its owner let go of. An upload whose `manifest_id` doesn't start with `noted-` was made by a version that writes no `original_uploaded`. It can be used again and approved as it always could, and is never taken for one that was let go of
- Never broadcast on the live bus
- Not in `core/fixtures/callosum_registry.json`
- The supervisor does not log this tract (its event-log allowlist is `observe` | `think`); the retention crate writes these rows itself

---

## Key Concepts

**Correlation ID (`ref`):** Universal identifier for process instances, used across tracts to correlate events. Auto-generated as epoch milliseconds if not provided.

**Field Semantics:**
- `service` - Human-readable name (e.g., "cortex", "journal import")
- `ref` - Unique instance ID (changes on each restart)
- `pid` - Operating system process ID

---

## Implementation

The bus is `solstone-core-callosum`. On Unix, its socket is
the logical `journal/health/callosum.sock` address through the shared endpoint
resolver described above; on Windows, the same facade derives an authenticated named pipe
from that endpoint. Messages are one JSON object per line with `tract`, `event`, `ts`, plus event
fields.

Convey emits through the shell bridge. Native crates use the callosum client
in `solstone-core-callosum`. There is no Python `CallosumConnection` and no
`@on_event` app handler.

## Common Patterns

### Event-Driven Processing Chain

The observe pipeline demonstrates event-driven handoffs:

```
observe.observing (files saved)
    ↓ sense (listening via Callosum)
observe.detected (handler spawned)
    ↓ logs.exec (process started)
observe.described / observe.transcribed (processing complete)
    ↓ sense tracks completion
observe.observed (segment fully processed)
    ↓ supervisor triggers think, tracks flush timer
think (segment)
    ↓ activity state updated; the stream's day is checked for activities that have settled
    ↓ a settled activity is written as a record, and schedule="activity" agents run for it

[When a stream's next settle check is due:]
    ↓ supervisor queues think --settle --stream STREAM
think --settle (writes each activity whose segments have stayed unchanged for 5 minutes)

[If no new segments for FLUSH_TIMEOUT (1h):]
    ↓ supervisor queues flush
think --flush (ends activities still open at the last segment, then runs hook.flush agents)
```

An activity is written from its stream's day rebuilt in capture order, not where live thinking sees it end, because some sources deliver late and out of order (a phone relaying a watch's recordings sends the newest first). A record written this way can later grow when more of the same activity arrives; its agents then run again.

See `solstone-core/src/supervisor/tick.rs` for the observe→think trigger and the flush timer, and `solstone-core-think-cli` for how an ended activity becomes a record and runs its agents. Activity lifecycle is not broadcast on the bus.

**Activity-scheduled agents** declare `schedule: "activity"` with a required `activities` list (activity types to match, or `["*"]` for all). They receive the activity's segment span as transcript source and `$activity_*` template variables in their prompts.

### Status Event Pattern

Long-running services emit `status` events every 5 seconds for health monitoring:
- Supervisor checks event freshness to detect stale processes
- UI displays live state from status events
- See status emission methods in sense and cortex for examples

### Request/Response via Callosum

For async task dispatch, emit `supervisor` / `request` on Callosum. For
talent requests, emit `cortex` / `request` (see [CORTEX.md](CORTEX.md)).
The native client is `solstone-core-cortex-client`.
