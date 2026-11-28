# experiences evaluation suite

reproducible evaluation harness for the solstone experiences pipeline (`solstone-core experiences detect --compose`).

the suite grades both **detection** (across every active facet of a day holistically, not facet-by-facet in isolation) and **composition** (against the exact stage 2 prompt packet sent to the model) using a calibrated Gemini judge (`gemini-3.8-flash` with auto dynamic thinking).

## what it measures

1. **holistic day-level detection**
   - precision, major-episode recall, and F1 across all active facets of a day.
   - structural defects: same-facet overlapping duplicate pairs, cross-facet overlapping duplicates, runaway activity counts, and runaway multi-hour spans.
   - false-positive breakdown: passive media / TV / podcasts when `playback` is unset, routine solo desk work, trivial short fragments, and cross-facet duplicates.
   - boundary quality (1-5) and single-activity appropriateness (distinguishing real standalone events from over-promoted fragments).
2. **exact-prompt composition grading**
   - a transparent recording proxy logs the exact prompt sent to the model (`prompt_sha256` bound) without mutating the request or sampling parameters.
   - four 1-5 judge scores: factual grounding (including attribution), desktop/background noise filtering, moment structure, and title/summary craft.
   - deterministic hard-clean checks (`hard_clean_rate`: unquoted first- or second-person pronouns, `Speaker N`, raw stream tokens, sensitive-pattern regexes, and non-empty title/summary/moments) plus Gemini-judged binary gates (`third_person_voice`, `has_hallucination_or_misattribution`, `bleed_or_sensitive_leaked`, and `acceptable_to_share`).
3. **public multi-persona messy corpus**
   - `materialize-synthetic` generates four fictional personas split into **dev** (2 personas, 6 days) and **held-out** (2 personas, 6 days) with zero overlap in persona names, entity names, or dates.
   - covers dense computer workdays, cross-facet overlaps, desktop screen bleed, passive broadcasts, consecutive cross-midnight episodes, storyless rows and photos, same-facet segment-subset duplicates, unresolved multi-speaker audio, legacy empty-stream rows, and 90-minute scene breaks.
   - the same `run` and `grade` subcommands also accept any local private journal directory without writing private content into the repository (see **data isolation and remote grading** below before running `grade` on a private journal).

## data isolation and remote grading

- `run` executes locally against `--endpoint` (for example a local `llama-server`) and keeps all scratch files under `--private-root`.
- `grade` transmits the evaluated day timelines (owner and attendee names, activity descriptions and stories, timestamps), recorded stage 2 composer prompt packets, and composed experiences over HTTPS to Google's Gemini Developer API (`generativelanguage.googleapis.com`) using `GEMINI_API_KEY`. do not run `grade` against a private journal unless you intend to send that journal content to Google's Gemini API.
- `--private-root` must be an absolute path outside any Git repository and is created with `0700` permissions, isolating local run artifacts from Git and other non-root POSIX accounts on mac and linux (not administrators, windows accounts, or the remote Gemini API during `grade`).
- recorded proxy payloads (`captures/*.json`), `run_manifest.json`, `grade_cache.json`, `graded_details.json`, and scratch `config/journal.json` are written with `0600` permissions; copied scratch-journal files inherit source file permissions inside the `0700` `--private-root`.
- the emitted `--out` scorecard JSON contains content-free aggregates and opaque day identifiers (`D01`, `D02`, ...).

## usage

### 1. calibrate the judge

run known-answer detection and composition controls and write a versioned calibration receipt bound to `method_sha256`:

```bash
GEMINI_API_KEY=... python3 -m tools.experiences_eval calibrate \
  --out tools/experiences_eval/results/calibration-v1.json
```

grading refuses to proceed unless the calibration receipt is qualified (`>= 7/8` detection controls and `>= 7/8` composition controls) and matches the current rubric and judge method fingerprint (`method_sha256`).

### 2. generate the public synthetic corpus

```bash
python3 -m tools.experiences_eval materialize-synthetic \
  --target /tmp/exp-eval-synth \
  --split all
```

### 3. run the experiences pipeline through the recording proxy

```bash
python3 -m tools.experiences_eval run \
  --corpus-manifest /tmp/exp-eval-synth/manifest.json \
  --solstone-core /path/to/solstone-core \
  --endpoint http://127.0.0.1:18431 \
  --corpus synthetic-modern \
  --split dev \
  --arm baseline \
  --private-root /tmp/exp-eval-private/synth-dev-baseline
```

for a single journal directory instead of a multi-persona manifest, pass `--journal /path/to/journal --days 20260406 20260407`.

### 4. grade and compare runs

```bash
GEMINI_API_KEY=... python3 -m tools.experiences_eval grade \
  --private-root /tmp/exp-eval-private/synth-dev-baseline \
  --calibration tools/experiences_eval/results/calibration-v1.json \
  --out /tmp/exp-eval-private/synth-dev-baseline.scorecard.json

python3 -m tools.experiences_eval compare \
  --baseline /tmp/exp-eval-private/synth-dev-baseline.scorecard.json \
  --tuned /tmp/exp-eval-private/synth-dev-tuned.scorecard.json
```

## running unit tests

```bash
python3 -m unittest discover -s tools/experiences_eval/tests -p 'test_*.py' -v
```
