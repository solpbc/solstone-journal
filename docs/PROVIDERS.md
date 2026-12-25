# Thinking Provider Architecture

Solstone is local-first software for personal use. It supports one active
provider/model profile, configured in Thinking, and never silently switches
providers. The implementation deliberately has no special Vertex AI, Azure
OpenAI, Bedrock, or other enterprise-cloud integration.

For the broader pipeline, see `docs/THINK.md`.

## One Active Brain

`config/journal.json` stores the selected profile at:

```json
{
  "providers": {
    "active": {
      "provider": "local",
      "model": "local/qwen3.5-4b"
    }
  }
}
```

The native thinking / talent runtime resolves Generate requests from
`providers.active`. A missing profile is an
explicit no-brain state. Key presence and local readiness never choose a
provider implicitly.

Provider and model overrides are rejected in talent frontmatter, cortex
requests, batch requests, and direct generate calls. Thinking is the sole
configuration surface for the active brain. Talent `disabled`
controls are separate metadata under `talent_overrides`; they do not route
models. See [Output and Context Budgets](#output-and-context-budgets).

## Supported Owner Choices

The Thinking view exposes six owner choices:

- Bundled local, using MLX on macOS and llama-server on Linux and Windows.
- An owner-supplied OpenAI-compatible URL, model id, and optional bearer key.
- OpenAI with an owner-supplied API key and model id.
- ChatGPT, using the owner's own ChatGPT plan.
- Anthropic with an owner-supplied API key and model id.
- Google AI Studio with an owner-supplied API key and Gemini model id.

The direct cloud options are convenience presets. The arbitrary endpoint is a
plain compatibility contract: Solstone sends OpenAI-compatible requests, but
does not add vendor-specific support for whatever sits behind that URL.

The OpenAI preset always sends to `api.openai.com` with a key. Any other service that
speaks the OpenAI API, including a cloud vendor's OpenAI-compatible endpoint,
belongs on the owner-supplied URL choice, which is also where the endpoint's
context window is handled.

The ChatGPT choice uses the owner's own ChatGPT plan through OpenAI's Sign in
with ChatGPT. Sign in on the journal's computer, with
`solstone journal thinking chatgpt sign-in` or the Thinking view. If the browser is on
another device, paste the final browser address back instead. Requests go from
the journal's computer to `api.openai.com` with the sign-in's OAuth access token,
not an API key.

Managed personal cloud keys remain journal-local:

- `env.OPENAI_API_KEY`
- `env.ANTHROPIC_API_KEY`
- `env.GOOGLE_API_KEY`

ChatGPT uses a journal-local OAuth sign-in, `config/chatgpt-sign-in.json`, rather
than an env key.

## Dispatch

Cloud (`google`, `openai`, `anthropic`, `chatgpt`) and `local` are the dispatch
lanes. Single-shot generation is `solstone-core generate --one-shot`. There is no Python
provider registry.

### Personal cloud

Personal cloud is the three key choices and the ChatGPT plan. Rust prepares the
talent's prompt and source context, sends a bounded Generate request, validates
the completion and publishes through the talent's output contract. The runtime
emits usage and terminal events. A usage limit fails with a named reason and
never falls back to another provider.

Key/model validation sends a bounded native generate probe through
`generate_client.generate_with_result`, so validation can incur a small
provider charge. Solstone still exposes only the four personal cloud choices;
there is no enterprise-provider configuration or credential path.

### Local and arbitrary endpoints

The local lane is a product-policy wrapper around the native runtime, not a
second general cloud adapter. It owns guarantees cloud providers do not
require:

- bundled runtime installation and manifest-backed readiness;
- context-budget fitting and local schema preparation;
- Qwen sampling and chat-template controls;
- cross-process local admission and bounded retry;
- content-free inference metadata in Generate responses;
- confidential egress/attestation gates;
- stable local error classification.

Bundled local posts to the supervisor-owned loopback server. it runs while
bundled local thinking is selected, and a switch to a cloud provider unloads
it on the normal observation rather than at the moment settings are saved. Its
install status lives under `health/providers/`. Artifact readiness comes from
the installed manifests and model generations.

On macOS, signed release packages include `mlx-helper` and its Metal resource
bundle. MLX is the bundled backend from startup. The local installer downloads
the pinned Qwen 3.5 4B MLX model from the update origin. For an existing local
installation, ordinary installer follow retries acquisition after its backoff.
Missing or damaged MLX artifacts remain not ready; startup verifies the files
and waits for HTTP health without running model-quality or speed evaluations.
The journal does not select or fall back to llama-server on macOS. Old migration
records and llama-server/GGUF caches do not select a backend and are left alone.

the supervisor can recycle the MLX process after 2,000 helper slot calls since
Ready admission and 60 seconds of unchanged idle activity. tokenization and
completion calls count; health, properties and maintenance observations do not.
footprint measurements are evidence only. it pauses queued think and describe
admission and waits up to 120 seconds for existing work to finish. if work remains
busy or helper activity changes, maintenance is deferred. the same installed
model restarts only after the old process exits; queued analysis resumes after
the successor is admitted Ready. direct operator calls bypass that queue and can
still be interrupted. a missing Ready activity observation is logged and disables
recycling for that admission.

unless `processing.unload_when_idle` is off, the supervisor also unloads the
bundled model after ten minutes without queued work. the scheduled
`think --cadence` check doesn't count when it has nothing to do: it runs without
waking the model or restarting the ten minutes. a direct `local generate`
call that finds it unloaded for that reason waits for it to start, within the
call's own timeout, and then sends its one request. `local connect` and other
callers are refused at once, and their request starts the model for the next
one. battery and off-hours holds are never waited out.

A configured endpoint uses:

- `providers.local.endpoint_url`
- `providers.local.served_model_id`
- `providers.local.credential` (optional)
- `providers.local.served_context_window` (optional; see
  [Output and Context Budgets](#output-and-context-budgets))
- `providers.local.sampling` (optional; see
  [Sampling on your own endpoint](#sampling-on-your-own-endpoint))

The configured logical provider remains `local`, so the same readiness and
safety boundary applies without maintaining vendor-specific adapters. Native
Generate owns endpoint requests and holds governed local admission during the
request. After saving in thinking settings, the journal checks whether the
endpoint answers in structured output and whether it reads images, and warns
without blocking when it doesn't.

Almost every talent asks for structured output (`response_format` with a JSON
schema), so an endpoint that refuses it fails nearly all processing even when
it answers text and reads images. Whether a server supports it can depend on the
model's runtime as well as the server: Ollama 0.40's MLX runner refused every
`response_format`, while the same model on its llama.cpp runner accepted them.

If you run llama.cpp's `llama-server` as your endpoint, two launch options
matter. Its prompt cache keeps earlier prompts in memory, up to 8,192 MiB by
default, and the journal's prompts gain little from it, because each segment's
prompt is mostly new screen text and images. `--cache-ram 0` turns the cache
off, and a small value such as `--cache-ram 2048` caps it. The bundled
`llama-server` on Linux and Windows runs with one of those two values. A server
that starts `llama-server` for you may keep the default: with Ollama 0.40 on a
Mac and a 4B model, the cache was most of an 11 to 13 GB footprint. Keep the
Jinja template engine on (`--jinja`, the default) with the model's own chat
template, so the journal's request not to think reaches the model. With
`--no-jinja` or a generic template such as `--chat-template chatml`, a Qwen
model can begin its replies with a `<think>` block.

#### Sampling on your own endpoint

The journal asks your own endpoint for the talent's own temperature and
nothing else about sampling, so it otherwise samples at its server's
defaults. A small model at those defaults can repeat itself until it reaches
the reply's output ceiling, which ends the run as `incomplete_json_length`.
`providers.local.sampling` sets the sampling the journal sends to your own
endpoint:

```json
"sampling": {"top_p": 0.8, "top_k": 20, "min_p": 0, "presence_penalty": 1.5, "presence_context_size": 256}
```

Those are the values the bundled Qwen model runs with, plus the wider
presence window MLX servers may need. The journal reads only these five keys. `top_k` and
`presence_context_size` take whole numbers; the others take any number. A key
it doesn't use, or a value of the wrong kind, is skipped and named in the
journal's log. Set only the keys your model needs.

- Only your own endpoint receives them. The bundled model and confidential
  processing keep their own controls, and the talent's temperature always
  stays the talent's.
- `presence_context_size` is the number of recent tokens the presence penalty
  looks back over on `mlx_lm.server` and `mlx_vlm.server`, 20 by default. Those
  servers take it only in the request, so set it here. Other servers usually
  ignore it.
- A server's own defaults are the other way to set sampling, where the server
  has them: `llama-server` takes `--top-p`, `--top-k`, `--min-p` and
  `--presence-penalty` at launch.
- The journal doesn't check the values, and not every server does. A value a
  server refuses fails the request rather than being dropped, so processing
  can start failing, and the save check can then say the endpoint doesn't
  follow structured output. Remove `sampling` first if that happens after you
  set it.
- The setting stays when you change the endpoint or the model in thinking
  settings. Review it when you switch to a different model.
- `debug.log_talent_requests` logs the talent's request, not the request sent
  to your endpoint, so sampling doesn't appear there.
- When a model doesn't finish a JSON answer (`incomplete_json_length` and the
  other incomplete-answer refusals), or a text answer runs to its output
  ceiling, the journal keeps the answer's first and last 1,500 characters in `health/incomplete-answers/<day>.jsonl`, with the
  call's context, model and token counts. That shows whether the model looped,
  ran on inside one string or kept adding items. Log cleanup removes these
  after about a week, and backups leave them out.

Bundled and configured local endpoints can use different JSON grammar engines.
Shipped talent schemas therefore stay inside the measured regex subset shared
by the two engines they are checked against: llama.cpp's `llama-server` (the
pinned build the journal bundles on Linux and Windows) and SGLang with XGrammar. The ordinary test
suite checks the known incompatible shapes and schema semantics. Schema
preparation also omits `minLength` or `maxLength` at 2,000 and above because the
pinned llama-server rejects those repetition bounds; canonical response
validation still enforces the original bound. These checks do not compile either
provider grammar. For schema and preparation changes, run the
ignored `live_schema_compatibility` test once against each engine. That probe
first verifies the endpoint rejects a deliberately invalid pattern, then asks it
to admit every shipped prepared schema without recording response bodies.

## Output and Context Budgets

Every request reserves room for the model's reply. Each talent declares that
ceiling as `max_output_tokens`, and so does every describe category and every
other built-in caller: its largest output measured on the bundled model, times
1.5, rounded up to a multiple of 256. The key is required, so a talent without
one fails validation, and there is no default.

Nothing raises it. There is no owner setting and no request field for it, and
an old `talent_overrides[…].max_output_tokens` in `config/journal.json` is
ignored. A lane only ever lowers the ceiling to fit a window it knows, and adds
room for thinking on top of it (below).

### Thinking

Thinking is off unless the owner turns it on for their own model, and it only
ever adds room on top of a talent's ceiling; it never takes any away. The
Thinking view stores the choice as `providers.byo_thinking_budget`: `8192`,
`16384` or `32768` turns it on at that budget, and absent, `0` or any other
value is off. It applies to Generate calls on the OpenAI,
Anthropic and Google presets and on a configured endpoint. Bundled local and
confidential processing always run with thinking off (`enable_thinking: false`)
and never read it.

Off still sends each cloud provider its lowest setting, and asks a configured
endpoint not to think, because a model that reasons by default can spend a small
talent's whole ceiling before it writes anything. Which values a model accepts
differs from model to model, so each preset sends the first value below and moves to the next only when the provider
refuses that field:

| | off | on, at the chosen budget |
|---|---|---|
| OpenAI | `reasoning.effort` `none`, then `low`, then none; ceiling + 1,024 | `medium`, `high` or `xhigh`, stepping down one level if refused; ceiling + budget |
| Anthropic | `output_config.effort` `low`, then none; ceiling + 1,024 | adaptive thinking at `medium`, `high` or `xhigh`, or a fixed `budget_tokens` on a model without effort; ceiling + budget |
| Google | `thinkingLevel` `MINIMAL`, then `LOW` if that level value is rejected; if the level control itself is refused, `thinkingBudget` `0`, then `128`, then `512`; ceiling + 1,024 | `thinkingLevel` `LOW` at 8192, `MEDIUM` then `LOW` at 16384, or `HIGH` at 32768; a rejected level value steps only to the next listed level and never starts budgets; if the level control is refused, `thinkingBudget` equal to the budget, with `24576` after `32768`; ceiling + budget, limited to 65,535 unless the visible ceiling is already larger |
| configured endpoint | `reasoning_effort` `none` and `chat_template_kwargs` `{"enable_thinking": false}`, dropping either one the endpoint refuses by name; ceiling unchanged | nothing sent; ceiling + budget as room for a model that thinks on its own |

The 1,024 covers the reasoning a current cloud model still does at its lowest
setting, since that reasoning shares the ceiling.

A reply with no visible text is never a result. When it reaches its ceiling
with reasoning done, it fails as `thinking_consumed_budget`. A configured
endpoint's leading `<think>…</think>` block or separate `reasoning_content` is
never talent output: it is removed and counted as `reasoning_tokens`.

### Context window

A configured endpoint also has to fit `input + reply` inside the context window
it serves. The window comes from, in order:

1. `providers.local.served_context_window`, when it is at least 2,048;
2. the `max_model_len` that `GET /v1/models` reports for `served_model_id`;
3. otherwise 32,768.

The input is fitted to the window less the reply ceiling, holding back at most
a quarter of the window for the reply, and the ceiling is clamped to what
remains after the input. When too little room is left for a reply, the
request fails as `context_budget_exceeded` instead of being sent. An endpoint
smaller than the window assumed for it, or one that counts the input as larger
than the estimate did, answers with a context refusal. A generate call then
refits its input, up to four times. When the refusal reports the input's real
size, the refit can scale the window by how far the estimate missed, so it
keeps more input than halving would. Otherwise it halves the window.

Bundled local fits against the window its own server was launched with, and
confidential processing against the service's own 262,144. Neither reads
`served_context_window`, which describes the owner's endpoint only.

## Model-Call Line

Every engine's Generate calls take turns in one line per journal, the
[model-call line](../core/crates/solstone-core-local/src/admission.rs): one call
at a time across every journal process, best priority first. It uses `flock`
ticket files under `health/model-calls/`. Waiting in the line has no deadline
and takes nothing from the call's own timeout; a cancelled caller leaves it.

A provider test or health check of the owner's own endpoint waits for its turn
too, ahead of background work, because that server may answer only one call at
a time. Its response timeout starts when its turn comes. Tests and health checks
of every other engine go straight through.

Confidential calls also share one attested connection per journal. The
supervisor keeps it, and a Generate process hands its confidential call to the
supervisor over the owner-only `health/generate.sock` (on Windows, an
authenticated private pipe named for that path) instead of attesting a
channel of its own. Without the supervisor's socket a call connects directly.

Bundled local inference also holds the local device lock under
`health/local-inference-admission/`, which on-device transcription and model
startup share. The [tier contract](../core/crates/solstone-core-local/src/tier.rs)
sizes the bundled server: one slot on the floor tier and two on the capable
tier. `providers.local.parallel_slots` is no longer read.

Generate responses carry inference timing, capacity, retry index, finish reason
and safe failure codes. Historical `health/local-inference/YYYYMMDD.jsonl`
records remain subject to operational-log retention; there is no current writer
for those files.

## Failure Semantics

Provider failure is not a routing signal. Solstone surfaces the failure and
recovery action for the active profile.

- Quota failures are recorded through `record_brain_runtime_failure` into `health/brain.json`.
- Endpoint reachability and contract errors are classified by the local
  endpoint wrapper.
- Local generate retries once only for narrow capacity/truncation cases, using
  the same provider.
- Missing local runtime, model files, RAM, endpoint readiness, or confidential
  attestation fails closed rather than falling back to cloud.

Owner-facing brain health and Thinking readiness read canonical evidence from
`health/brain.json`. When confidential processing is not the active thinking lane
but confidential transcription is on, the Thinking page's confidential status and
the Home health line also read `health/confidential-transcription.json`, which
transcription writes when it cannot verify the service and removes once it can.
Confidential SPP egress goes only over an RA-TLS channel
that passed attestation for that call (`confidential_generate` in
`core/crates/solstone-core-generate-wire/src/confidential.rs`).
The engine name can carry more than one engine. Establishing a channel walks
every address the name resolves to, at most eight, in random order, with a
10-second connect budget per address when there is more than one. It keeps
the first address whose channel passes the full appraisal. Each address is
appraised on its own, so failover never relaxes a check, and identity is the
attestation rather than the address. The whole walk shares one socket-timeout
budget, and it stops on a failure on this device (nvattest or nonce). When
every address fails, an appraisal refusal is reported over a transport or
protocol failure, and either over `gateway_unreachable`. The qualification
probe refuses a host that resolves to more than one address
(`qualification_target_ambiguous`), so it always appraises one named machine
(`establish_attested_channel_with_clock` in
`core/crates/solstone-core-spp-ratls/src/ratls/channel.rs`).
The process-local result is kept in `AttestationStateStore`
(`core/crates/solstone-core-spp-ratls/src/state.rs`).
The NVIDIA reference manifests used for GPU appraisal are
[packaged with the native payload](../core/crates/solstone-core-spp-attest/rims/README.md).

## Configuration and Install State

The active profile is explicit. The runtime does not infer it from retired
per-engine profiles or choose a provider because a key is present. Provider
install status and artifact manifests have separate owners under
`health/providers/`; selecting a profile does not establish installation or
readiness.

`solstone-core assets` emits an additive declarative registry of downloadable
artifacts. The installer pin tables remain the operational source for manifest
identity and cache layout. Native runtime and model installers, including the
macOS `local-model-mlx` installer, resolve their download URLs through this
registry.

There are no runtime compatibility shims for the retired shapes.

macOS local inference helper: [mlx-helper](../core/crates/solstone-core-local/mlx-helper/README.md).
