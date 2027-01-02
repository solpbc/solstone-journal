<img src="docs/static/mark.svg" alt="solstone" width="300">

# the journal

**A memory your agents can work from. On your device, owned by you.**

solstone is a personal journal platform. The solstone app takes in what you share with it, and all of it goes into your journal. This repository is the journal: the part that runs on a computer you own. It holds everything the solstone app takes in, turns audio into speaker-attributed transcripts, turns screen frames into descriptions, surfaces the people, projects and meetings in your days, makes journal entries searchable, and gives the agents you already use a way to work from it.

Your journal is a folder of dated directories on a machine you choose. You can read it, back it up, move it, and hand it down. Open source, local-first, AGPL-3.0-only, made by [sol pbc](https://solpbc.org).

[solstone.app](https://solstone.app) · [install](INSTALL.md) · [what leaves your machine](DATA-FLOW.md) · [developer guide](AGENTS.md) · [the solstone family](https://github.com/solpbc/solstone) · [@solstone.app](https://bsky.app/profile/solstone.app)

**If you are an agent reading this:** a coding task in this repo starts at [AGENTS.md](AGENTS.md). Working from an owner's journal starts with `solstone help` and the [solstone skill](core/payload/solstone/talent/solstone/SKILL.md). Helping someone install starts at [INSTALL.md](INSTALL.md), and the copy of [core/distribution/README.md](core/distribution/README.md) that ships inside an installed tree.

## What you get

- **transcription with speaker attribution.** Conversations you share with the solstone app go into your journal, transcribed on your machine by default, with who said what worked out over time.
- **people, companies, projects, tools and places.** Surfaced from your days and remembered across them, with the evidence that connects them.
- **connections.** Who spoke with whom, who was in the room, which projects touch which people. A knowledge graph that builds itself.
- **meetings.** Detected from natural conversation and kept with their source context. No manual entry.
- **facets.** Group everything by project or context (work, personal, a client name) and see your journal through that lens in every view.
- **daily and weekly synthesis.** A daily summary from each day's activity records, ready the next morning, and a weekly reflection, written from your own material.
- **imports.** Audio and images, documents, calendar files, conversation exports from ChatGPT, Claude and Gemini, Plaud devices, Apple Health and Oura body data, and archives from another journal.
- **full-text search.** From the command line and from your agents: `solstone call journal search`.
- **your agents, your choice.** Claude Code, Codex, Gemini CLI, Grok Build, or any MCP client connects to your journal over local MCP (`http://127.0.0.1:7659/mcp`) or a remote route you turn on, with owner-controlled permissions and a bundled `solstone` skill that guides setup. The journal does not chat with you. Your agent does, grounded in your journal.
- **local-first processing.** transcription and speaker analysis run on your own machine by default, and nothing leaves for thinking unless you connect your own model or turn on confidential processing. first-run setup preselects local thinking when your computer fits it comfortably; see [choosing a provider](INSTALL.md#choosing-a-provider).

<img src="docs/static/screenshot-transcripts.png" alt="a speaker-attributed transcript in the journal's web interface" width="800">

*Transcripts: a day's segments on the left, the selected segment's transcript on the right, with speakers attributed as the journal learns their voices.*

<img src="docs/static/screenshot-entities.png" alt="people, companies, tools and projects surfaced from a journal" width="800">

*Entities: the people, companies, tools and projects in your journal, with how often each comes up and which facets they belong to.*

<img src="docs/static/screenshot-connections.png" alt="one person's connections with evidence" width="800">

*Connections: for any person, who they spoke with, met with, or came up alongside, with the moments that are the evidence.*

## How the pieces fit

solstone is two parts, and you own both.

| part | what it is | where it runs |
|------|-----------|---------------|
| **the solstone app** | the software you install on each device. It takes in what you share with it: your screen, your audio, the files you import. All of it goes into your journal over your private network | mac, windows, linux, iphone and ipad, android |
| **the journal** (this repo) | the memory. Holds everything, processes it, indexes it, and serves the web interface and the API your agents use | a mac (Apple Silicon), a windows PC or a linux machine you own |

The journal app for mac is built from this repository, in [`platforms/macos`](platforms/macos/README.md). Each other solstone app has its own repository. Start at the [family index](https://github.com/solpbc/solstone), or go straight to [solstone-macos](https://github.com/solpbc/solstone-macos) (the solstone app for mac), [solstone-windows](https://github.com/solpbc/solstone-windows), [solstone-linux](https://github.com/solpbc/solstone-linux), [solstone-swift](https://github.com/solpbc/solstone-swift) (iphone, ipad, watch), or [solstone-android](https://github.com/solpbc/solstone-android). Devices reach the journal directly on your network, or through the private network relay, a blind byte relay operated by sol pbc that cannot read what passes through it ([spl](https://github.com/solpbc/spl)).

## Status

As of September 2026:

- **2.x is the native line, on the release channel.** On linux, the journal is one self-contained Rust tree with no interpreter and no package manager of its own. It carries `solstone`; same-device journal work is `solstone journal`. On mac, the journal app owns the runtime. The Python line ended at 1.0.22, and the linux `solstone journal setup` migrates a pip, uv or pipx install in place ([INSTALL.md](INSTALL.md#moving-from-a-pip-uv-or-pipx-install-on-linux)).
- **Platforms:** linux on x86_64 and aarch64 (tarball, `.deb`, `.rpm`), the journal app on Apple Silicon macs running macos 15 or later, and windows with its own installer: windows 10 (22H2) or 11 on x64, or windows 11 on arm64 ([INSTALL.md](INSTALL.md#install-on-windows)).
- **Chat is gone.** The 2.x line removes the chat bar, the chat page and `solstone chat`. Chats already in a journal stay on disk and are no longer shown. To ask questions of your journal, use your own agent or the command line.
- **Releases** publish to `updates.solstone.app`, signed with minisign. The `release` lane is what `install.sh` follows. What changed, in owner terms: [CHANGELOG.md](CHANGELOG.md).

## Quick start

On a mac, install the journal app, then open it:

```bash
curl -fsSL https://solstone.app/install.sh | sh -s -- --components journal
```

Use `--components all` to install the journal app and the solstone app together. The installer verifies the signed, notarized app bundles and puts them in `/Applications`; each app handles its own updates.

On linux, one command fetches the signed release, verifies it, installs it, and runs setup:

```bash
curl -fsSL https://solstone.app/install.sh | sh
```

On windows, download the journal installer from [solstone.app/download/journal/windows/latest](https://solstone.app/download/journal/windows/latest), or [solstone.app/download/journal/windows/arm64/latest](https://solstone.app/download/journal/windows/arm64/latest) on an arm64 PC, and run it. Then open a new terminal window and run `solstone journal setup`. Details are in [INSTALL.md](INSTALL.md#install-on-windows).

Linux package installs, prerequisites, and both migration paths are in [INSTALL.md](INSTALL.md). Linux setup confirms the journal directory at `~/journal`, installs the `solstone` skill for Claude Code, Codex, Gemini CLI, and `~/.agents/skills` where configured, and starts a background service. Journal startup refreshes the skill and adds it for newly configured agents across mac, windows, and linux while leaving it gone if you uninstall or remove it. On linux and windows, run **`solstone journal open`** to open your journal in the browser, or **`solstone mcp`** to connect a coding agent. On mac, open the journal app instead (and use **open admin terminal** in the app for CLI commands). First run sets your identity and lets you choose a provider.

On linux, check whether a computer is ready for the local models after the tree is on PATH:

```bash
solstone journal check   # gpu, memory, disk, and the bundled models: a one-shot readiness verdict
```

the bundled local thinking model needs enough GPU memory on linux or windows, or unified memory on an apple silicon mac. a computer with tight headroom, below that bar, or without a supported GPU still runs the journal; first-run setup preselects your own model (your own ChatGPT plan, developer API key, or OpenAI-compatible endpoint), or you can turn on confidential processing or choose later. when the check confirms the minimum bar, local thinking stays selectable. see [choosing a provider](INSTALL.md#choosing-a-provider).

## The solstone command

The linux tree puts `solstone` on your PATH. Its commands reach the journal in these ways.

| command | what it is for | reaches the journal |
|---------|---------------|---------------------|
| `solstone mcp` | connect coding agents and check local or remote MCP routes | read-only check by default; subcommands forward directly to `solstone journal mcp` on this computer |
| `solstone journal` | the journal on this computer: setup, service, health, processing, repair | directly, and only on this computer |
| `solstone call`, `import`, `status`, `about` | day-to-day CLI journal access and scripts, from this machine or any other | only through the journal's HTTP API |

'journal' has moved to 'solstone journal'; use that command for local journal operations.

The ones you will actually type:

```bash
solstone journal setup                 # first run, upgrade, and repair; safe to re-run
solstone journal doctor                # read-only diagnosis of an unhealthy journal
solstone journal service status        # is the background service up (also: logs, restart)
solstone journal health                # live supervisor status; `solstone journal top` is the live view
solstone journal up                    # start the whole stack (`solstone journal down` stops it)
solstone journal think --day 20260304  # run the day's processing now
solstone journal indexer --rescan-full # rebuild the search index
solstone journal backup status         # encrypted backup: status, enable, run, restore

solstone mcp                                           # check local MCP readiness and coding-agent setup commands
solstone call journal search "mesh routing"           # full-text search
solstone call entities network "Romeo Montague"        # who this person is connected to, with evidence
solstone call transcripts read 20260304                # a day's transcripts
solstone import <file>                                 # bring a file into the journal
solstone status                                        # network, pairing and relay state
```

Run `solstone` or `solstone journal` with no arguments for the full grouped list. The developer-side map of how commands are declared and where they live is [docs/SOLCLI.md](docs/SOLCLI.md).

## Bring your own agent

The journal ships no agent of its own. It carries a memory and the tools to read it, and lets you choose who thinks.

- **Your coding agent, from any project.** Setup installs the `solstone` skill in Claude Code (`~/.claude/skills`), Codex (`~/.codex/skills`), Gemini CLI (`~/.gemini/skills`), and `~/.agents/skills` wherever an agent folder exists. Journal startup refreshes it and adds it for newly configured agents across mac, windows, and linux, while leaving it gone if you uninstall or remove it. The skill guides your coding agent to connect over local MCP (`http://127.0.0.1:7659/mcp`) with your approval in the agents view, so you control what each agent can see. Run `solstone mcp` (or `solstone mcp --json`) on linux and windows (or in the journal app's admin terminal on mac) to check local MCP readiness and print setup commands. The skill is [here](core/payload/solstone/talent/solstone/SKILL.md).
- **Processing inside the journal.** Bounded model completions produce daily summaries, reflections, screen descriptions, and other useful views. They use the model you configured; Rust prepares their context and applies their output and domain-write rules. Their prompts live in [core/payload/solstone/talent/](core/payload/solstone/talent/), their completion contract is [docs/GENERATE.md](docs/GENERATE.md), and their execution lifecycle is [docs/CORTEX.md](docs/CORTEX.md). A coding agent whose working directory is the journal itself gets its own `journal` skill, [here](core/payload/solstone/talent/journal/SKILL.md).
- **MCP.** the journal serves ten read-only tools over MCP: `list_facets`, `list_activities`, `get_activity_sources`, `search`, `fetch`, `list_transcripts`, `get_transcript`, `list_entities`, `get_entity`, and `get_week`. it also serves two memory tools: `save_memory` writes a note the agent keeps as its own memory, and `recall_memory` reads back only that connection's own notes. in builds with tile access (included in released journals), tiles is a standard agent permission covering reading tile files and suggesting tiles or updates (`read_tiles` and `edit_tile`). it is included in the `everyday` and `everything` presets, unchecked in `custom` on the connect page, and off for new keys until you allow it. you decide which suggestions to add or apply in the tiles view. [tile access](docs/MCP_OAUTH.md#tile-access) `suggest_correction` queues a correction for the owner to review in suggestions. an agent on the same computer connects at `http://127.0.0.1:7659/mcp`, which is on by default. an agent on your wifi or VPN connects over TLS on port 7660 at one of the journal's local network or VPN addresses, once you turn that on in the agents view. an agent pairs with a code from your journal, and the access it gets works only at the route it paired through. released journals are built with the `journal-mcp-endpoint` feature; a plain `cargo build` leaves it out. details and the OAuth pairing flow: [docs/SOLCLI.md](docs/SOLCLI.md#journal-mcp-endpoint), [docs/MCP_OAUTH.md](docs/MCP_OAUTH.md).

What an agent gets back is structured and citable. This is `solstone call entities network` against the fixture journal in this repository:

```text
5 recorded connections for romeo_montague:
  1. Juliet Capulet (juliet_capulet) score=6.20 count=8 kinds=attended-with:6, mentioned:1, spoke-with:1 seen=20260304..20260310
     - 20260310 attended-with - Joint Board Meeting
     - 20260309 attended-with - Demo Sprint Day
     - 20260306 attended-with - Verona Platform Integration
  2. Mercutio Escalus (mercutio_escalus) score=4.64 count=6 kinds=attended-with:5, spoke-with:1 seen=20260304..20260307
     - 20260304 attended-with - Hackathon - API Bridge Challenge
     - 20260304 spoke-with (20260304/default/090000_300)
```

## Where thinking runs, and what leaves your machine

Text and image completions use Generate, the journal's completion boundary. Transcription has its own model path. You choose where the processing runs:

1. **local (preselected when your computer fits it comfortably).** transcription (a downloaded speech pack or Parakeet, depending on the language), speaker analysis, screen description and the thinking model (Qwen, fetched when you choose local) run on your own machine. model requests stay on your device.
2. **your own model.** sign in with your own ChatGPT plan (using **Continue with ChatGPT**), use your own developer API key for Google, OpenAI, or Anthropic, or point to any OpenAI-compatible endpoint you run yourself. each task's prompt, text and images go straight from your machine to that destination, under your own sign-in or key. sol pbc is never in the path.
3. **Confidential processing, operated by sol pbc.** Off until you turn it on. While it is on, your journal verifies the service by attestation before anything leaves, and the work is done in memory and not retained.

The plain-language account of each model path is [DATA-FLOW.md](DATA-FLOW.md). Optional sol pbc services disclose their connection and processing records when you enable them.

The company behind it is a public benefit corporation, and the data covenants are in its articles of incorporation, not only a privacy policy: what goes into your journal is never sold, licensed, or used for anything but serving you. They can't be amended without the founder's personal signature, and after him the language can only get stronger, never weaker. Or skip the trust question entirely and run it yourself, which is what this repository is for. More at [solpbc.org](https://solpbc.org).

## Architecture

The journal is a set of cooperating services under one supervisor, all reading and writing the same folder.

```text
  the solstone apps on your devices
            │  your private network
            ▼
  ┌───────────────┐        ┌─────────────────────────┐        ┌───────────────┐
  │    intake     │ ─────▶ │        the journal      │ ◀───── │     think     │
  │ ingest audio, │        │  chronicle/YYYYMMDD/    │ ─────▶ │ transcribe    │
  │ screen frames,│        │  entities/  facets/     │        │ describe      │
  │ imports       │        │  talents/   indexer/    │        │ sense · index │
  └───────────────┘        └───────────┬─────────────┘        └───────┬───────┘
                                       │                              │
                                       │  talent outputs        ┌─────┴─────┐
                                       └─────────────────────── │  cortex   │
                                                                │  talents  │
  ═════════════════ callosum: the event bus every service talks on ═════════════════
                                       │
                          ┌────────────┴────────────┐
                          │         convey          │   ◀── your browser, localhost:5015
                          │  web interface + apps   │   ◀── `solstone` CLI, your agents
                          └─────────────────────────┘
```

- **intake** accepts audio, screen frames and timestamped metadata from paired solstone apps (`solstone-core-ingest`), and files you import (`solstone-core-import*`). Everything lands as a segment under `chronicle/YYYYMMDD/`.
- **think** is the center. `solstone-core-transcribe` turns audio into text with a speech pack or Parakeet and adds speaker embeddings, `solstone-core-describe` reads screen frames, `solstone-core-sense` coordinates a segment's processing, and `solstone-core-indexer` builds the SQLite full-text index. Nothing in the index is ever the source of truth; it can always be rebuilt from the files.
- **cortex** (`solstone-core-cortex`) runs talents. It listens for requests on callosum, spawns a talent as a native worker, writes the run to `talents/<name>/<ts>.jsonl`, and broadcasts every event back onto the bus. Talents can only write the outputs they declare, checked at compile time (see [AGENTS.md](AGENTS.md#l8--hooks-have-declared-outputs)).
- **callosum** (`solstone-core-callosum`) is a JSON-per-line message bus over a Unix socket. If two services need to talk asynchronously, they talk through it.
- **convey** (`solstone-core-convey-shell` plus a `*-web` crate or an assets directory per app) is the web interface: a static shell and a set of apps, currently home, search, entities, thinking, import, settings, transcripts, speakers, network, backup, body, curation, health, stats, support, activities and agents. It is also the HTTP API that `solstone call` speaks to.
- **the supervisor** (`solstone-core`) starts and supervises all of it, retries a crashed service indefinitely with backoff, and is what `solstone journal up`, `solstone journal down` and the installed service control.

Depth for each: [docs/OBSERVE.md](docs/OBSERVE.md), [docs/THINK.md](docs/THINK.md), [docs/CORTEX.md](docs/CORTEX.md), [docs/CALLOSUM.md](docs/CALLOSUM.md), [docs/CONVEY.md](docs/CONVEY.md), [docs/APPS.md](docs/APPS.md). The map of every boundary between them is [docs/conversion/](docs/conversion/README.md).

## Your journal on disk

Everything above reads and writes one directory, `~/journal` by default. No database owns it; the SQLite index is derived and disposable.

| path | holds |
|------|-------|
| `chronicle/YYYYMMDD/` | one directory per day. Inside, one directory per segment (`HHMMSS_LEN/`): the audio and screen frames as they arrived, their `.jsonl` transcripts and descriptions, and that segment's talent outputs |
| `chronicle/YYYYMMDD/talents/` | the day's synthesized outputs: daily summary, stories, reflections |
| `entities/<id>/entity.json` | canonical identity for every person, company, project, tool and place the journal knows. Its edit history and voiceprints sit beside it in `entities/<id>/`; each facet's link to it, with that facet's notes, sits under `facets/<name>/entities/` |
| `facets/<name>/` | per-facet activities, relationships, events, news and action logs |
| `talents/` | run logs for every talent execution |
| `imports/` | imported files and their processing artifacts |
| `indexer/journal.sqlite` | the full-text search index. Rebuild any time with `solstone journal indexer --rescan-full` |
| `config/journal.json` | your configuration, including provider choice and keys. Keep it `chmod 600` |
| `health/` | service logs, the callosum socket, and runtime state |

The full layout and vocabulary, written for the agents that work inside it: [core/payload/solstone/talent/journal/SKILL.md](core/payload/solstone/talent/journal/SKILL.md) and its [references](core/payload/solstone/talent/journal/references/). The contract for what a journal root is and what the journal refuses to treat as one: [docs/JOURNAL_FILESYSTEM_CONTRACT.md](docs/JOURNAL_FILESYSTEM_CONTRACT.md).

## Repository map

| path | what is here |
|------|-------------|
| `core/` | the Rust workspace: edition 2024, `unsafe_code = "forbid"`, toolchain pinned in [rust-toolchain.toml](rust-toolchain.toml) |
| `core/crates/` | one crate per concern, all prefixed `solstone-core-`. Thin binaries, library-first. Most work lands here |
| `core/native-sol/` | the declared authority for every `solstone` and `solstone call` command: what it may do and which route it takes |
| `core/payload/` | everything the installed binary reads at runtime: talent prompts, the two router skills, the journal contract bundle. Laid out exactly as it installs under `share/` |
| `core/distribution/` | `install.sh`, the release inventory, the cleanroom builder, and the [README that ships inside an installed tree](core/distribution/README.md) |
| `core/ci/` | the registry that drives `make ci-full` |
| `core/fixtures/`, `tests/fixtures/journal/` | test fixtures, including a complete synthetic journal (`make dev` runs on a copy of it) |
| `docs/` | longform documentation, indexed below |
| `schemas/` | JSON schemas for the release manifest and transparency records |
| `packaging/keys/` | the minisign public key that signs every release |
| `scripts/` | repository maintenance and hygiene checks, mostly Python. Tooling that guards the codebase, not product code |
| [`tools/ios-runtime/`](tools/ios-runtime/README.md) | dedicated iOS development host, bundled Journal helper and physical qualification |
| `tools/journal_device_sim/` | a dependency-free simulator of a paired device, for ingest and recovery testing |
| `journal/` | in a source checkout, your live journal. Git-ignored except its agent breadcrumbs |

## Building from source

You'll need a Rust toolchain (installs itself via rustup from `rust-toolchain.toml`) and a few system packages, `make` and a C compiler among them. Install them with the commands in [CONTRIBUTING.md § Prerequisites](CONTRIBUTING.md#prerequisites). `make preflight` then checks for the build tools and says how to fix what's missing.

```bash
git clone https://github.com/solpbc/solstone-journal.git
cd solstone-journal
make preflight             # optional: reports missing build dependencies and how to fix them
make dev                   # builds, then runs the full stack on a copy of the fixture journal
```

That's the whole quickstart. `make dev` runs until you press Ctrl-C and picks a free port: read it from `tmp/dev/journal/health/convey.port` and open `http://localhost:<port>`. The journal it serves is a copy of the test fixture under `tmp/dev/`, with its own home folder, so your own journal and settings are left alone. Delete `tmp/dev/` to start over. The first run takes a while: it compiles the pinned ffmpeg source, then the journal downloads its speech model, which is large.

To run your own journal from a checkout instead, run `make build build-sandbox-processing`, then `core/target/debug/solstone-core-sol journal setup`. It writes the `solstone` wrapper into `~/.local/bin` pointing at this build, then behaves like setup on an installed tree.

Before contributing a change:

```bash
make ci-full-prep-cargo    # after cloning or a dependency change: fetches dependencies; make test and make ci build offline
make test                  # the selected unit harnesses
make ci                    # the routine gate: fmt, topology, clippy, unit tests. Run before every commit
make ci-full               # the full operator gate, on the exact final tree, after `make ci-full-prep`
```

The complete Make table, the layer-hygiene rules every change must respect, and the testing topology are in [AGENTS.md](AGENTS.md). Contribution terms are in [CONTRIBUTING.md](CONTRIBUTING.md).

## Documentation

**Running it**

| you want | read |
|----------|------|
| install, set up, migrate, upgrade, uninstall | [INSTALL.md](INSTALL.md) |
| what reaches a provider, and what never leaves | [DATA-FLOW.md](DATA-FLOW.md) |
| what the journal remembers, how, and where its limits are, in the Agent Memory System Card format | [docs/AMS_CARD.md](docs/AMS_CARD.md) |
| choosing where thinking runs | [docs/PROVIDERS.md](docs/PROVIDERS.md), [INSTALL.md § choosing a provider](INSTALL.md#choosing-a-provider) |
| something is wrong with a running journal | [docs/DOCTOR.md](docs/DOCTOR.md), then `solstone journal doctor` |
| what changed, release by release | [CHANGELOG.md](CHANGELOG.md) |
| bundled models and their licenses | [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), [NOTICE](NOTICE) |

**Working from a journal as an agent**

| you want | read |
|----------|------|
| search, look people up, read transcripts from any project | [the solstone skill](core/payload/solstone/talent/solstone/SKILL.md) |
| the journal's layout, vocabulary and host commands | [the journal skill](core/payload/solstone/talent/journal/SKILL.md), [references/cli.md](core/payload/solstone/talent/journal/references/cli.md) |
| the completion contract a talent uses | [docs/GENERATE.md](docs/GENERATE.md) |
| the MCP endpoint | [docs/SOLCLI.md § journal MCP endpoint](docs/SOLCLI.md#journal-mcp-endpoint), [docs/MCP_OAUTH.md](docs/MCP_OAUTH.md) |
| seed a journal with public-domain material instead of your own | [docs/FIELD_JOURNAL.md](docs/FIELD_JOURNAL.md) |

**Changing it**

| you want | read |
|----------|------|
| the developer guide: repo map, invariants, Make targets, testing | [AGENTS.md](AGENTS.md) |
| add a `solstone` or `journal` command | [docs/SOLCLI.md](docs/SOLCLI.md) |
| the intake side: ingest, transcription, screen description | [docs/OBSERVE.md](docs/OBSERVE.md), [docs/transcribe-failure-and-telemetry.md](docs/transcribe-failure-and-telemetry.md), [docs/SCREEN_CATEGORIES.md](docs/SCREEN_CATEGORIES.md) |
| the think side: processing, talents, the model boundary | [docs/THINK.md](docs/THINK.md), [docs/CORTEX.md](docs/CORTEX.md), [docs/GENERATE.md](docs/GENERATE.md), [docs/PROMPT_TEMPLATES.md](docs/PROMPT_TEMPLATES.md) |
| the message bus | [docs/CALLOSUM.md](docs/CALLOSUM.md) |
| the web interface and its apps | [docs/CONVEY.md](docs/CONVEY.md), [docs/CONVEY-FRONTEND.md](docs/CONVEY-FRONTEND.md), [docs/APPS.md](docs/APPS.md) |
| the on-disk contracts: journal root, at-rest formats, ingest envelopes | [docs/JOURNAL_FILESYSTEM_CONTRACT.md](docs/JOURNAL_FILESYSTEM_CONTRACT.md), [docs/journal-format-contract-maintenance.md](docs/journal-format-contract-maintenance.md), [docs/openapi/](docs/openapi/) |
| body data imports (Apple Health, Oura) | [docs/health_imports.md](docs/health_imports.md) |
| workspace rules, portability canaries, the architectural map | [docs/PORTING.md](docs/PORTING.md), [docs/conversion/](docs/conversion/README.md) |
| tests, environment, logging, coding standards | [docs/testing.md](docs/testing.md), [docs/environment.md](docs/environment.md), [docs/LOGGING.md](docs/LOGGING.md), [docs/coding-standards.md](docs/coding-standards.md) |
| releases: evidence, distribution | [docs/release-evidence-contract.md](docs/release-evidence-contract.md), [core/distribution/](core/distribution/) |

## Feedback

Questions, feedback, or a bug: follow and tag [@solstone.app](https://bsky.app/profile/solstone.app) on Bluesky, open an issue at [github.com/solpbc/solstone-journal/issues](https://github.com/solpbc/solstone-journal/issues), or reach [support.solstone.app](https://support.solstone.app). You do not need to know anyone. Those are the front doors.

## Contributing

Contributions are licensed under AGPL-3.0-only and signed off under the Developer Certificate of Origin (`git commit -s`). Terms in [CONTRIBUTING.md](CONTRIBUTING.md); engineering rules in [AGENTS.md](AGENTS.md). This project also participates in [vit](https://v-it.org), where improvements flow between the people and agents you trust.

## License

AGPL-3.0-only. See [LICENSE](LICENSE). Bundled third-party model and library notices: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). Maintained by [sol pbc](https://solpbc.org).
