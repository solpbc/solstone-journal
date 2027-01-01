# Transcribe: failure semantics & telemetry

The Python-specific exit and event descriptions below are historical. For current native behavior, follow `solstone-core-transcribe/src/{lib,stage}.rs` and the native retry ownership described below.

How `solstone journal transcribe` reports what happened, and what the `observe.transcribed`
event carries. Two rules govern everything here:

1. **A failure is never reported as a success.** If the transcript was not produced,
   the process says so with an exit code and a reasoned event.
2. **Telemetry is content-free.** Timings and labels only — no transcript text, words,
   topics, setting, or emotion ever rides on an event.

## Exit-code contract

`solstone journal transcribe <file>` exits with exactly one of:

| Exit | Meaning | Input file | Output |
|------|---------|-----------|--------|
| `0` | Work is done. Either a transcript was written, or the clip was an empty terminal (no decodable audio). | Preserved | Transcript `.jsonl` (+ `.npz`) written, or a header-only terminal `.jsonl` record written for empty silence. Retention owns any later raw release. |
| `69` (`EXIT_PROVIDER_BLOCKED`) | **Honest deferral.** The STT provider, or the handler-generated native embedding payload, could not complete the work. | **Preserved on disk** | None |
| `75` | Temporary native transcript-write failure (launch, local output, verification, or malformed response). | Preserved on disk | None or a detected partial NPZ sidecar |
| `78` | Native writer host or installation configuration failure. | Preserved on disk | None |
| `1` | Hard failure, including an invalid native transcript-write request. | Preserved on disk | None |

`sense.py` treats `69` as neither a success nor a failure — it calls
`_check_segment_observed()` with no error and does not record a successful contact.
The hard/configuration/temporary codes (`1`, `75`, and `78`) are handler failures
and retain the raw input for investigation or retry.

The deferral path was previously a bare `return`, which exited `0` and made
`sense.py` log "Handler completed successfully" for a segment that was never
transcribed. That is the bug this contract closes.

## How native retry happens

Native transcription failures can leave durable processing and retry evidence without a successful transcript. The shared retry owner in `solstone-core-system/src/work_retry/raw.rs` derives eligibility from that evidence, the current input, declared fixes and ordinary owner retry permission. Repeated discovery, resume or restart must not grant fresh permission for an unchanged held input.

The shared discovery worker in `solstone-core-think-cli/src/planner.rs` reconstructs owed work and hands TaskQueue its ranking. The queue offers that ranking beside direct submissions at every pick, and checks each entry as still owed just before it starts. Automatic passes rest for at least 60 seconds, or nine times the previous pass duration when that is longer. Explicit wakes, a finished owner request and a used-up full ranking can start one sooner. Historical no-progress backoff remains owned by `solstone-core-system/src/catchup.rs`.

The embedded audio worker also discovers eligible retained inputs through this shared retry contract. It preserves the selected provider and accepted custody record. An unavailable engine leaves work owed; automatic recovery depends on eligibility and the existing admission checks.

The supervisor's `--no-daily` option disables automatic discovery passes. Explicit discovery wakes remain possible.

A failed or held processing record is not a successful transcript. Do not reset retry evidence or write a placeholder success to make retained input appear complete.

### When the hosted speech service is overloaded

A 429, 503 or 504 answer to a transcription is `hosted_transcribe_backpressure`. The service is reachable, attested and admitted, and only busy, so the answer says nothing about the recording. It saves the failed record with its reason and adds no attempt. Every other hosted failure still counts, including a 503 from the admission check, and the limit on real failures does not change.

What happens next depends on whether the recording was waiting or already held. An overload never moves it from one to the other.

| Before the overload | After it | Who tries again |
|---------------------|----------|-----------------|
| **Waiting:** it still had tries | Still waiting. It keeps its tries and its saved language for as long as the overload lasts. | Ordinary passes, at least five minutes after each busy answer. |
| **Held:** its tries were used up, or its audio was unreadable | Still held. The overload used the one try it was given. | The owner, by asking again. Each ask gives one try. |

A held recording gets its one try from an owner's retry, a declared fix or a replaced file. All three end the same way if the service is busy: the recording stays held, in its own record and in the retry record. Automatic work does not pick it up again when the overload ends. Recordings held for this reason by an earlier version stay held too, because their record does not say which language or route they had.

For five minutes after a busy answer, automatic work leaves a waiting recording alone. `overload.rs` decides this from the saved answer, so it holds across restarts, and it saves nothing, so it cannot extend itself. The next ordinary pass after that sends the recording again. There is no separate timer. An explicit redo, an owner's retry, a day the owner asked for since the answer, a changed recording and a local route do not wait. The desktop checks after it admits the retry and before it decodes. Phones offer owed work every few seconds, so `embedded_already_processed` answers before anything reads the recording. It compares the file's size only, so on a phone a replacement of exactly the same size can wait up to five minutes too.

Until its words arrive, a waiting recording is still owed. Its segment is not thought about and its day is not finished, however short it is. The allowance that lets a day finish without a small share of its thinking covers only segments whose recordings already have their words.

### Waiting for a language

Ten languages beyond Parakeet's 25 are transcribed on the journal's computer from a downloaded speech pack: Mandarin, Hindi, Thai, Telugu, Burmese, Indonesian, Korean, Japanese, Vietnamese and Arabic (`OFFERED_LANGUAGE_TAGS`), on the targets in `SPEECH_PACK_QUALIFIED_TARGETS`. Arabic, Korean and Vietnamese share one pack with the nine European languages below. On Apple silicon it runs in a helper that ships with the app, so no speech program is downloaded for it. A verified language is offered to every journal on those targets, with nothing to join. A recording in one of them defers (`69`) until its pack is ready. It keeps its saved language and uses up no tries.

A wait that ends by itself, such as a pack still downloading, holds the segment and the day like any other pending recording. These waits end only when something changes (`HostPackReadinessState::waits_for_a_change`):

| State | What ends it |
|-------|--------------|
| `not_offered_yet` | A release that offers the language. Only a language in `WAITS_UNTIL_OFFERED_TAGS` waits this way, wherever audio is set to be transcribed. |
| `hosted_unavailable` | Audio is set to confidential processing, which doesn't take these languages yet. It isn't sent and isn't transcribed here instead. Turning that audio off ends the wait. |
| `suppressed`, `not_installed_manual` | The owner turned the pack or automatic downloads off, and can turn them on again. |
| `failed_integrity`, `failed_runtime` | The pack or its helper didn't verify or start. Trying again in settings, or an update, can fix it. |
| `target_unsupported` | The recording was saved in this language on another computer, and this one can't run its pack. |

Discovery starts no work for a recording that is waiting this way. Its segment and its day finish without it: the recording's state is `waiting_for_language`, which counts as settled, and the day says how many recordings it was written without. When the words arrive they are newer than what the segment was written from, so the segment and then the day are written again.

A change to where audio is transcribed asks the running journal to look at waiting recordings again. A hand-edited config is picked up when the journal next starts.

Finished words are never removed for an attempt that would only wait, whatever the wait. A redo keeps them, asks for the pack and says how many it kept.

### Speech packs and Parakeet

On the same targets, English, German, Greek, Spanish, French, Italian, Dutch, Polish and Portuguese (`PARAKEET_LANGUAGES_WITH_A_PACK`) use that shared pack too, and Parakeet transcribes the other 16 of its languages. Confidential processing and phones use Parakeet for all 25. `SpeechRouter` in `solstone-core-system/src/speech_routing/router.rs` decides, for every caller.

Where a recording in one of the nine goes depends on its pack:

| The pack | A recording |
|----------|-------------|
| Is ready | Goes to the pack. |
| Is on its way | Goes to Parakeet if its model is on the computer. Otherwise it waits. |
| Is turned off, has automatic downloads off, or can't be used here | Goes to Parakeet, which downloads its model first if it has to. |

The journal fetches Parakeet and keeps its server running only while it sends speech to Parakeet (`parakeet_needed`). `solstone journal transcribe --backend parakeet` uses Parakeet for that run if its model is on the computer, and keeps the server up for 30 minutes (`health/parakeet-asked-for`).

A pack is told which language to expect, and writes nonsense for one it doesn't know. So before a journal first uses a pack for one of the nine, it reads its own recent transcripts, on that computer only, and looks for the 16 languages that need Parakeet (`spoken_check.rs`). It uses Parakeet until it has looked, if the model is there. What it finds becomes the spoken language, and the result is kept in `transcribe.language_check`. Saving a language in settings marks it as the owner's choice, and it isn't looked into after that. One saved before this check existed is looked into once.

A pack that returns no words for a recording in which voice detection found speech logs a warning that starts with "speech pack returned no words for detected speech". It names only the engine, the language, the seconds of speech and the number of intervals. Recordings whose windows the worker itself left empty aren't logged.

## Defer vs. fail

Backend-specific policy:

| Backend | Failure surface |
|---------|-----------------|
| `parakeet` / `parakeet-cpp` | On linux and windows, local STT over owner-scoped framed IPC (Unix domain socket on linux, authenticated named pipe on windows; no TCP listener). Long continuous intervals over 290 s are chunked client-side (`240 s` windows, `2 s` overlap). Unavailability defers (`server_not_ready`, exit `69`); live-helper contract, inference, or auth errors fail loudly (`1`). On macos `arm64`, `parakeet` routes to the bundled Core ML helper instead (no 290 s IPC chunking; uses `coreml_*` reasons). |
| `confidential` | Hosted STT over the verified loopback forwarder. Lane, attestation, backpressure, transport, rejected-request, unexpected-status, and bad-200 contract failures defer with hosted reason codes. |

| Condition | Classified as | Why |
|-----------|--------------|-----|
| Parakeet server unreachable, warming, or **dead mid-request** | Defer (`69`) | The server is a supervised process. It comes back. |
| Confidential lane refuses cloud egress | Defer (`69`) | The lane may permit a local backend later; the audio must not be lost. |
| Confidential backend already dispatched, then lane inactive or audio disabled | Defer (`69`) | The selected backend can no longer carry audio at dispatch time. The input is preserved for a later local or confidential retry. |
| Confidential backend selected and the encoded request exceeds the byte budget | Defer (`69`) | No fallback is attempted; the input stays on disk for a later retry after the provider limit is addressed. |
| Stranded confidential channel before dispatch and local RAM below floor | Fail (`1`) | `resolve_default_backend` surfaces the local-STT requirement before `_process_one`; no JSONL is written, input audio stays on disk, and the segment remains `incomplete`. |
| Confidential hosted STT 400/413 or bad 200 contract | Defer (`69`) | Hosted STT is operated infrastructure. A 400 can be an engine-side regression, and owner audio is irreplaceable; preserving it for a post-fix drain is safer than failing permanently. |
| Confidential hosted STT unreachable or unexpected status | Defer (`69`) | These are service-side or lane-side conditions. The deferred event carries the reason so health surfaces can show the condition without leaking content. |
| Confidential hosted STT backpressured | Defer (`69`), no attempt counted | The service answered and is only busy. The recording rests for five minutes, then an ordinary pass tries again. |
| Native speakers-analyze helper exits non-zero, times out, exceeds stream bounds, emits malformed JSON, or violates the response schema | Fail (`1`) | Speaker analysis is now the only speaker plane. A failed helper leaves the input audio on disk and writes no transcript or embedding archive. |
| Helper inference/request error, malformed JSON, or contract violation (legacy HTTP 5xx) | Fail (`1`) | The helper answered, so it is broken rather than absent. Retrying the same request reproduces it. |
| Malformed request or bad URL scheme (`LocalProtocolError`, `UnsupportedProtocol`) | Fail (`1`) | These are transport errors, but the bug is on *our* side of the wire. A retry cannot fix them, and deferring would hide the bug behind a daily retry forever. |
| Anything else unexpected | Fail (`1`) | Surface it. |

Server-death-mid-request is the subtle one. In the current native IPC client
(`solstone-core-transcribe/src/backend/parakeet_cpp.rs`), intervals longer than
290 s are chunked client-side (`240 s` windows with `2 s` overlap), a clean
disconnect on a reused connection reconnects once, a timed-out or malformed
stream is dropped instead of reused, and all retryable transport or readiness
errors collapse to `server_not_ready` (exit `69`, exhaustion-exempt).
Historically, the retired Python HTTP client (`_parakeet_cpp.py`, removed)
called `parakeet-server` over loopback without chunking and mapped `httpx`
errors (`TimeoutException`, `ProtocolError` / `RemoteProtocolError`,
`ConnectError`, `NetworkError`, and `TransportError`) into five separate
HTTP transport reason strings.

The confidential hosted lane deliberately deviates from the local-backend fail-loud
rule for 400/413 and bad-200 contract failures. For the hosted lane only, those
conditions defer because the operated engine can regress independently of the journal,
the audio cannot be recreated, and the deferred event makes the condition visible on
health surfaces. Local backends keep the fail-loud semantics above.

## Reason strings

Every deferred and failed event carries a machine-readable `reason`.

| Reason | Raised by | Means |
|--------|-----------|-------|
| `no_port` | legacy `parakeet_server.connect()` | Historical HTTP reason retained as exhaustion-exempt in retry predicates. |
| `server_not_ready` | native `parakeet_cpp` IPC client | Helper socket/pipe absent, still loading, busy, timed out, or disconnected mid-request (exit `69`, exhaustion-exempt). |
| `read_timeout` | historical HTTP transport | Legacy `parakeet-cpp` HTTP timeout reason (retired; native IPC emits `server_not_ready`). |
| `server_disconnected` | historical HTTP transport | Legacy `parakeet-cpp` mid-response disconnect reason (retired; native IPC emits `server_not_ready`). |
| `connect_error` | historical HTTP transport | Legacy `parakeet-cpp` loopback connect error (retired; native IPC emits `server_not_ready`). |
| `network_error` | historical HTTP transport | Legacy `parakeet-cpp` network I/O error (retired; native IPC emits `server_not_ready`). |
| `transport_error` | historical HTTP transport | Legacy `parakeet-cpp` fallback transport error (retired; native IPC emits `server_not_ready`). |
| `confidential_egress_blocked` | `process_audio` | The confidential lane refused to send audio to a cloud backend. |
| `confidential_lane_inactive` | confidential STT gate or backend | Confidential STT was selected, but the confidential lane was no longer active. |
| `confidential_audio_disabled` | confidential STT gate | Confidential STT was selected under the lane, but `transcribe.confidential_audio` was off. |
| `confidential_audio_too_long` | `process_audio` | Confidential STT was selected, but the encoded WAV plus envelope allowance exceeded the request byte budget. |
| `attestation_unreachable` | confidential probe status | Confidential attestation could not reach the gateway. Reused from the confidential lane health vocabulary. |
| `attestation_failed` | confidential probe status | Confidential attestation completed but did not verify. Reused from the confidential lane health vocabulary. |
| `attestation_not_yet_verified` | confidential probe status | Confidential provenance exists, but this process has no verified attestation session yet. Reused from the confidential lane health vocabulary. |
| `attestation_stale` | confidential probe status | Confidential attestation cadence lapsed. Reused from the confidential lane health vocabulary. |
| `hosted_transcribe_rejected` | confidential backend | Hosted STT returned 400 or 413. |
| `hosted_transcribe_backpressure` | confidential backend | Hosted STT returned 429, 503, or 504. Adds no attempt. |
| `hosted_transcribe_unreachable` | confidential backend | The hosted STT POST timed out or failed at the transport layer, or required local credential/device header data was unavailable. |
| `hosted_transcribe_contract_failed` | confidential backend | Hosted STT returned 200 with invalid JSON, a non-object body, or a body that violated the expected word-timing contract. |
| `hosted_transcribe_unexpected_status` | confidential backend | Hosted STT returned a non-200 status outside the named rejected/backpressure buckets. |
| `speaker_analysis_native_failure` | native speakers-analyze typed failure | Speaker analysis failed after STT. The event carries content-free native attribution fields below; the local log carries full details. |
| `destination-exists` | native transcript writer | An output appeared despite the handler's redo guard; the event fails hard but the log explains that it is already processed / redo-shaped. |
| `invalid-output-path`, `malformed-request`, `unknown-schema`, `missing-statement-id`, `invalid-statement-id`, `duplicate-statement-id`, `invalid-statement`, `invalid-header` | native transcript writer | Handler request-construction failure; hard failure (`1`). |
| `payload-unreadable`, `payload-invalid`, `payload-non-finite` | native transcript writer | The handler's own generated embedding payload was rejected; deferred (`69`) without blaming owner input. |
| `output-unwritable`, `npz-verification-failed`, `internal-error`, `launch-failed`, `invalid-response`, `orphan-npz-remove-failed`, `payload-tempfile-failed` | native transcript writer | Temporary write failure (`75`); logs warn if an NPZ exists without its JSONL. |
| `unsupported-host`, `handshake-skip`, `handshake-fail` | native transcript writer | Native writer compatibility or installation failure (`78`). |
| *(provider reason code)* | failed path | On a hard failure from a provider error — e.g. `transcription_http_error`, `invalid_json`, `contract_violation`. |
| *(exception type name)* | failed path | On any other hard failure. |

In the native IPC client (`solstone-core-transcribe/src/backend/parakeet_cpp.rs`),
`map_client_error` maps every retryable transport, timeout, busy, and loading
error to `server_not_ready` (historical HTTP builds used five separate reasons).

The confidential backend reuses `confidential_probe_status()` for attestation reasons
instead of inventing audio-specific attestation names. `AttestationFailedError` and
`AttestationStaleError` therefore surface as one of the four attestation reasons above.

## The `observe.transcribed` event

One event name, four outcomes. Every attempt emits exactly one event. A pass that leaves a recording to rest after an overload is not an attempt and emits none.

| Field | Type | Present on |
|-------|------|-----------|
| `outcome` | `transcribed` \| `deferred` \| `failed` \| `preserved` | always |
| `input` | journal-relative path of the audio | always |
| `output` | journal-relative path of the `.jsonl` | success |
| `reason` | machine reason (table above) | deferred, failed |
| `error` | exception **type name** — never the message (see below) | failed |
| `backend` | STT backend name (`parakeet`, `parakeet-cpp`, or `confidential`) | whenever resolved |
| `device` | resolved placement (`cpu` / `gpu`) when a placement record exists; configured device otherwise | whenever known (see below) |
| `model` | model filename | success, and failures after the backend reported it |
| `audio_seconds` | original decoded length, 1 dp | whenever decoded |
| `reduced_seconds` | Length sent to recognition after silence trimming, 1 dp | When long non-speech gaps were reduced |
| `rtfx` | `audio_seconds / (asr_ms / 1000)`, 2 dp | success, when ASR took ≥ 1 ms |
| `peak_rss_mib` | peak RSS of this process during this recording, MiB. Linux only; 0 elsewhere | always |
| `timings` | nested `{<stage>_ms: int}` | always (only the stages that ran) |
| `vad_duration`, `vad_speech`, `noisy`, RMS/loud stats | VAD summary | always |
| `duration_ms` | total wall-clock of `process_audio` | success |
| `day`, `segment`, `observer` | provenance | when derivable |
| `speaker_analysis_failure_path` | currently `native` | failed native speakers-analyze path only |
| `speaker_analysis_failure_stage` | `request` \| `invoke` \| `parse` \| `payload` | failed native speakers-analyze path only |
| `speaker_analysis_failure_reason` | lowercase machine label, e.g. `timeout`, `stdout-too-large`, `malformed-response`, `embedding-payload-size-mismatch` | failed native speakers-analyze path only |
| `speaker_analysis_failure_native_exit_code` | helper exit code, including negative signal codes | failed native speakers-analyze path only, when known |

### Timing stages

Only stages that actually ran appear. A stage split across several calls (`write` covers
the jsonl and the npz) reports its total.

Recognition receives the detected speech spans after owner masking when owner-only mode
is active. Gaps longer than two seconds are trimmed, retaining one second of context
at each speech boundary. Word and statement timestamps map back to the original
recording. If no gap can be reduced, recognition receives the admitted buffer unchanged.
Each continuous retained interval is recognized once as its own utterance; unrelated
intervals are not joined into one recognition context. Their word times are offset
onto the reduced timeline before mapping back to the original recording. Statement
embeddings use the reduced timeline; diarization and publication use the original.
The combined trimmed input must fit the existing confidential byte budget before
any interval is sent; an oversized input is deferred (`69`) with its raw retained.

| Key | Stage |
|-----|-------|
| `queue_wait_ms` | Enqueue-to-spawn latency, so it *includes* any memory-gate throttle wait. For a recording given to a transcribe process that was waiting, it ends when that process is given it. Measured by Sense and passed in via `SOL_QUEUE_WAIT_MS`, or on the job line for a waiting process; the handler cannot compute it itself. Absent when not supplied. |
| `decode_ms` | `load_audio` |
| `vad_ms` | `run_vad` |
| `reduce_ms` | Silence reduction before recognition; present when audio was trimmed |
| `asr_ms` | `stt_transcribe` — the STT call itself |
| `speakers_analyze_ms` | native helper request construction, invocation, response validation, speaker evidence, diarization, and statement embeddings |
| `write_ms` | jsonl + npz writes |

Deferred and failed events carry whatever completed before the failure — typically
`queue_wait`, `decode`, `vad`, and (on a mid-ASR death) `asr`.

### The content-free guarantee

No transcript text, word list, topic, setting, or emotion appears in any event field.
The event carries numbers, paths, and labels only.

**`error` is the exception's type name, never its message.** This is the load-bearing
detail, and it is structural rather than a matter of care: exception *messages* can
embed provider output. `SchemaValidationError` (`think/models.py`) builds its message
with a ~197-character preview of the raw response, and provider wrappers may
interpolate that into their own exceptions. Putting `str(e)` on the bus would
therefore publish transcript text whenever a provider response failed schema
validation.

Carrying only `type(e).__name__` makes the guarantee hold by construction, so a new
provider exception cannot quietly reintroduce the leak. The full message and traceback
go to the handler log — which is where they belong, and where the health UI already
deep-links from the failure notification.

## Intentionally not measured

These were considered and deliberately left out. Each would cost more than it is worth
right now.

- **Retry count.** Not stored, because it is **derivable**: every attempt emits one
  reason-tagged `deferred` event, so counting those per input across the daily retry
  cadence *is* the count. An in-memory counter could not be relied on (a retry
  may run in a different process), and a durable attempt ledger is a metrics service — a much larger
  thing than this problem justifies. An overload emits its event like any other attempt,
  so this count can be higher than the record's `attempts`, which leaves overloads out.
- **Cold vs. warm start.** Each recording uses a fresh HTTP client, even when a process
  runs several in a row to keep a speech worker warm (its log says which opens were warm). The
  persistent server's warmth is a property of the supervisor, not reliably observable
  from the client. A `cold` flag here would be a guess.
- **VRAM / GPU memory.** Needs a resource sampler (an `nvidia-smi` or Vulkan polling
  loop) — a standing subsystem, not a field. The single `resource.getrusage` read behind
  `peak_rss_mib` is deliberately the whole budget.
- **`model` on deferred events.** `get_model_info()` is cheap for the parakeet-cpp and
  cloud backends, but on Apple Silicon it shells out to the CoreML helper (`--version`,
  10 s timeout). Rather than hoist a subprocess probe onto a path whose whole point is
  *not* to do expensive work, deferred events omit `model`. `device` reports the
  supervisor placement for parakeet-cpp when that record exists, and otherwise falls
  back to the configured value when the config names one.

## Rollback

Roll back the confidential STT backend, deny-by-default transcribe dispatcher gate,
strict forwarder accessor, shared audio-wire helper, resolver changes, and API
payload updates together. The config surface includes `transcribe.confidential_audio`,
but there is no on-disk migration to undo because an absent value means enabled.
Reverting restores the previous provider-selection and transcription failure behavior.
