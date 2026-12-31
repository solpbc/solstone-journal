# cohere-coreml-helper

Swift helper that runs Cohere Transcribe 2 Nano on Core ML for solstone on
Apple silicon. It speaks the journal's `SPCH` v1 speech-worker framing on
stdin and stdout, so the host drives it through
`solstone_core_speech_wire::CoreMlWorkerSession`.

The journal uses it for Arabic, Korean and Vietnamese. The helper ships inside
the macOS package, and the `cohere-nano-coreml` speech pack brings the model,
one download for all of them.

The helper pins upstream FluidAudio 0.18.8 by commit in `Package.swift`, with
no package traits and no patches. It depends on nothing else.

## Build

```bash
swift build -c release   # or, from the repository root: make cohere-coreml-helper
swift test
```

Built binary: `.build/release/cohere-coreml-helper`.

## Protocol

The helper takes no arguments and serves one session per process:

1. `OpenRequest` names the model directory, the pinned revision, the
   `v5int8` decoder, the 22 model files with their sizes and SHA-256 digests,
   the window cap (at most 20 s at 16 kHz) and one of the 14 Cohere language
   tags. The helper checks every file before Core ML sees it. Each path
   component must be a real directory, and each file a regular file (never a
   symlink) with the right size and digest. It then loads exactly that set and
   answers `ReadyResponse`. The response reports the compute units in use,
   which must include CPU-only word alignment, and the verified digests.
2. Each `DecodeRequest` carries one window of 16 kHz mono `f32` little-endian
   PCM. The reply is a `DecodeResponse` whose payload has 10 ms-aligned word
   intervals.
3. `CloseRequest` gets `CloseAck`, and the helper exits 0.

Errors come back as `ErrorResponse` with a fixed message. Messages never carry
a path, a transcript or library error text.

## Guarantees

- **No downloads, no fallbacks.** The helper only loads files the host
  installed and verified. A missing or changed file fails the open. Nothing is
  fetched, repaired or replaced, and no other decoder is tried.
- **Word timestamps on a 10 ms grid.** Alignment runs on the CPU, which keeps
  its GPU buffer pool out of memory. Word times round to 160-sample
  boundaries, never overlap and stay inside the window. Untimed punctuation
  joins the word before it.
- **One window per model call.** The helper never uses FluidAudio's sliding
  long-audio path, whose seams break monotonic word times.
- **No truncated runaways.** If a call uses the whole 251-token budget, the
  helper retries with repetition penalty 1.1 and no repeated 3-grams. If the
  retry is also capped, it splits at the quietest 10 ms frame in the middle
  third and decodes each half the same way, at most two levels deep. A
  stretch still capped after that is left blank, never emitted cut short with
  stretched times. A window costs at most 14 model calls. One stderr line
  reports a recovery, and it contains counts only. When blanking leaves the
  whole window empty, the payload says `suppression: "max_tokens"`, so the
  host doesn't take it for silence. The host never retries it.
- **Quiet windows stay cheap.** A window under 100 ms, or one that is
  digitally silent, returns an empty payload without reaching the model.
- **Window-level fallback.** When the aligner leaves words untimed or its words
  don't match the text, the payload is `window_only`: one fragment over the
  whole window, not guessed word times.

The host launches the helper with an empty environment except `HOME`, with
the model directory as its working directory. Core ML keeps the compiled
Neural Engine plan under `~/Library/Caches/cohere-coreml-helper/`. The first
open on a machine compiles that plan, which takes 15 to 40 s. Later opens take
under a second.
