# solstone Developer Guide

This file is the **developer guide** for the solstone-journal repository. Read it before writing code. The Rust conversion is closed: there is no Python reference implementation and no Python product code remains in this repository. Every write path lives in a crate under `core/crates/`. The journal app for mac, in `platforms/macos/`, is a Swift lifecycle and window adapter around that runtime; it never writes what the journal holds.

Audience:

- **Coders** (cwd = repo root, editing `core/crates/`, `core/native-sol/`, `core/payload/solstone/talent/`) — you're in the right place.
- **Mac app work** (Swift, `platforms/macos/`) — read `platforms/macos/AGENTS.md`; it is a separate Swift package with its own Makefile, built on a Mac.
- **Generate talents** (running inside the live system) — `docs/GENERATE.md` defines the completion boundary; `docs/CORTEX.md` and `docs/THINK.md` describe preparation, hooks and publication. Rust supplies their context and applies their output and domain-write rules. Neither this file nor the journal's skills are loaded into a talent's context.
- **Operators** debugging a running system — see `docs/DOCTOR.md`.

`CLAUDE.md` and `GEMINI.md` at the repo root are symlinks to this file.

## 1. Start here

Read, in order, when you enter the repo for a coding task:

1. **This file through §8** — the invariants must be in working memory before your first edit.
2. **`docs/SOLCLI.md`** — the CLI routing map. `solstone` is the unified native Rust CLI; `solstone journal` runs same-device operations.
3. **For system orientation** — there is no single file or TUI that ties callosum, supervisor, and service status together in one read. The closest thing is `solstone journal top` (`core/crates/solstone-core-top/`), a live rendered view of supervised services. For the underlying wiring, read the callosum, supervisor, and system crates under `core/crates/` (`solstone-core-callosum`, the supervisor module in `solstone-core`, `solstone-core-system`).
4. **The area you're about to touch:**
   - User-visible feature or `solstone call <app> <verb>` → `core/native-sol/apps/<name>/` + the matching `*-web` crate or `convey-shell/assets/<name>/`. See `docs/APPS.md`.
   - Think pipeline → the matching crate under `core/crates/solstone-core-*`.
   - AI talent prompt or behavior → `core/payload/solstone/talent/<name>.md`.
   - Capture / observe → `solstone-core-ingest`, `solstone-core-transcribe`, `solstone-core-describe`.
5. **Run `solstone`** (no args) — prints the static grouped command list. Orients you to the public CLI surface.
6. **`make dev`** when you need a running stack to iterate against. It runs in the foreground until Ctrl-C.

> If you cannot state in one sentence **which module owns the data your change touches**, stop and re-read §7 L2 (the domain ownership table). Writing to a domain from the wrong module violates that boundary.

## 2. Repo map

| Dir | Purpose | Go here when | Depth doc |
|-----|---------|--------------|-----------|
| `core/crates/solstone-core-journal-cli/` | Owns native journal parsing, local authorities, and the closed service-process table | adding a `solstone journal <cmd>` or same-device authority | `docs/SOLCLI.md` |
| `core/crates/solstone-core-{ingest,transcribe,describe}/` | Multimodal capture — ingest, transcribe, describe, sense | capture-side bugs, new input modalities | `docs/OBSERVE.md` |
| `core/crates/solstone-core-*/` | Post-processing core — cortex, talent, callosum, indexer, entities, facets, activities, scheduler, heartbeat, supervisor | anything downstream of capture; most coder work lives here | `docs/THINK.md`, `docs/CORTEX.md`, `docs/GENERATE.md`, `docs/CALLOSUM.md` |
| `core/crates/solstone-core-convey-shell/` | Web app framework — shell, session gate, app registry | layout / framework-level UI changes | `docs/CONVEY.md`, `docs/CONVEY-FRONTEND.md` |
| `core/crates/solstone-core-*-web/` + `convey-shell/assets/` | Convey apps — registered in `APP_REGISTRY`, served by a `*-web` crate or shell assets | adding a user-facing feature, a `solstone call <app>` verb, a UI surface | `docs/APPS.md` |
| `core/payload/solstone/talent/` | The shipped payload's talent tree: AI talent configs (markdown prompts) + installed router skills (`solstone`, `journal`). This is the checkout's stand-in for the installed `share/` prefix — see `core/payload/README.md` | defining or tuning a talent; updating router guidance | `core/payload/solstone/talent/journal/SKILL.md`, `docs/PROMPT_TEMPLATES.md` |
| `core/` | Rust workspace — thin `solstone-core` bin plus library-first adapter crates | Rust scaffold, gates, workspace rules | `docs/PORTING.md` |
| `scripts/` | Repo maintenance scripts, mostly Python: generators, release and Windows build helpers. The native inventory generator is a manual regeneration tool; the Rust gate checks that its authority sources have not changed since regeneration | tooling that guards the codebase | `docs/SOLCLI.md` |
| `tools/i18n/` | Build-only [catalog compiler](tools/i18n/README.md), [source extraction](tools/i18n/extract/README.md) and [test locale activation](tools/i18n/locale/README.md) | catalog preparation and source adjudication | the linked tool guides |
| `tools/journal_device_sim/` | Dependency-free linked-device fixture simulator; native `solstone link` remains the PL/SPL and identity boundary | composed ingest, reconciliation, recovery, and field-journal validation through a disposable receiver | `tools/journal_device_sim/README.md` |
| `tests/` | `tests/fixtures/journal/` mock journal. Rust tests live beside their crates under `core/crates/*/tests/`; there is no separate top-level Python test tree | `make dev` runs on a copy of the fixtures | `docs/testing.md` |
| `docs/` | All longform documentation | reference lookups; never your first stop | §11 below |
| `platforms/macos/` | The journal app for mac: a Swift package (`SolstoneJournalMac`) that installs, starts, supervises and shows the native runtime, plus its packaging, signing and release targets. Shared Mac libraries come from solstone-macos at a pinned commit | changing the mac app, its first run, updates or packaging | `platforms/macos/README.md`, `platforms/macos/AGENTS.md` |
| `journal/` | The live journal (journal contents). Git-ignored content; checked-in template (`AGENTS.md`, skills symlinks) | **rarely as a coder** — modify `core/crates/` or `core/payload/solstone/talent/`, not journal data | `core/payload/solstone/talent/journal/SKILL.md` |

Top-level dirs intentionally not in the table: `.venv/`, `scratch/`, `logs/`, `tmp/`, `observers/`, `routines/`, `skills/` — not active coder surfaces. `solstone/` is not a coder surface either: it now holds exactly three files (`solstone/apps/devices/ingest.schema.json`, `solstone/think/detect_created.md`, `solstone/think/detect_created.schema.json`) and no product code.

## 3. Mental model

**The pipeline:** `observe` (capture) → JSON transcripts in `journal/chronicle/YYYYMMDD/` → `think` (analyze) → SQLite index + derived artifacts → `convey` (web UI) and `solstone call` CLIs.

**Think is the center.** observe feeds it raw material; convey + apps render its outputs; talent prompts + cortex run AI against it; indexer makes it searchable. A change in the think-layer crates usually ripples outward.

**Key concepts, priority-ordered:**

- **Journal** — the on-disk record rooted at `journal/` in the repo. Every day is a `journal/chronicle/YYYYMMDD/` directory. Segments (timestamped capture windows) are anchored to creation/modification time, not content "about" time. `solstone-core-journal::resolve_journal_path` is the resolver. Source-checkout installs inherit `SOLSTONE_JOURNAL` from the managed wrapper at `~/.local/bin/solstone`; a tree install puts `solstone` on PATH (see `INSTALL.md`). Tests and sandboxes set the env explicitly. Application code must not set it itself. See `docs/environment.md`.
- **Talents** — AI processors (markdown prompt + a closed set of typed Rust hook stages, never an arbitrary plugin). Each has a config in `core/payload/solstone/talent/<name>.md` with frontmatter that declares hooks, priority, model, and output. Cortex spawns them as subprocesses.
- **Callosum** — Unix-socket JSON message bus whose logical `journal/health/callosum.sock` address resolves beside the owner HTTP socket on desktop Unix when the journal has a runtime namespace; otherwise it stays journal-local. Windows uses an authenticated named-pipe transport derived from the logical endpoint. Its Windows boundary protects cross-user/cross-identity and remote-network access, not malware already running as the same user/SID. Real-time event distribution across services (`tract` + `event` + payload). If components need to talk asynchronously, they talk through callosum.
- **Cortex** — process manager for talent runs. Listens on callosum (`tract="cortex"`, `event="request"`), resolves the sibling `solstone-core` binary and spawns it with `__talent-worker`, writes `<talent>/<ts>_active.jsonl` then renames to `<talent>/<ts>.jsonl` on completion, broadcasts all events back through callosum. Read `docs/CORTEX.md` before modifying talent execution.
- **Facets** — project/context scopes (`work`, `personal`, …). Group related entities, activities, and relationships. Facet data lives under `journal/facets/<facet>/`, fully owned by `core/crates/solstone-core-facets/`.
- **Entities** — tracked people / projects / tools. Extracted from transcripts and accumulated across time. Canonical records in `journal/entities/<slug>/entity.json`, owned by `core/crates/solstone-core-entity/`.
- **Activities** — observed "things that happen" (meetings, coding, browsing). Per-facet JSONL at `journal/facets/<facet>/activities/<day>.jsonl`. Sources include `user` (manual); historical talent-inferred records can carry `cogitate`. Retired `anticipated` plan records stay on disk and no reader returns them.
- **Experiences** — third-person episode accounts grouped from one or more activities under a primary facet (`journal/facets/<facet>/experiences/<anchor_day>.jsonl`). Stored with lightweight internal refs (`activities`, `entity_refs`, `moments[].{activity_refs,segment_refs,media_refs}`) hydrated on read; owned by `core/crates/solstone-core-facets/`. Muted (`hidden: true`) rows stay on disk so daily detection never recreates them.
- **Indexer** — reads journal state, builds SQLite + FTS5 index. **Never** mutates source data (§7 L6). Rerunning on unchanged data is a no-op. Ownership is split: `solstone-core-indexer-store` owns the schema, connection, and writes through one drain; producers enqueue paths or corpus tokens without opening SQLite; `solstone-core-indexer` computes what to persist (discovery, edges, entity search, metadata) and calls into indexer-store; `solstone-core-indexer-query` is read-only.
- **Supervisor** — top-level process manager. Starts/restarts services, talks to callosum. `solstone journal supervisor` / `solstone journal start`. A supervised service is retried indefinitely with backoff rather than permanently given up on; there is no give-up state.

## 4. The solstone CLI

Two surfaces:

- **`solstone <command>`** — native access commands declared under `core/native-sol/think/native/<command>/authority.toml` and implemented by `core/crates/solstone-core-sol-client/native/think/<command>/command.rs` (e.g., `solstone import`).
- **`solstone journal <command>`** — same-device commands owned by `solstone-core-journal-cli`. `solstone journal` is canonical; Unix managed work uses `solstone-core-journal`; Windows managed work uses `solstone.exe journal` (`docs/SOLCLI.md` § One program, two names). Local writers execute in Rust; service commands use the native closed process table (e.g., `solstone journal think`, `solstone journal supervisor`, `solstone journal heartbeat`). `solstone journal up/down` are fixed aliases for `solstone journal service up/down`.
- **`solstone call <app> <verb>`** — native app commands declared under `core/native-sol/apps/<app>/native/` or `core/native-sol/think/tools/native/` and implemented under `core/crates/solstone-core-sol-client/native/{apps,tools}/`. `solstone call journal` exposes its native 17-leaf journal group through this boundary.

**Adding a top-level `solstone` command:** add a native authority under `core/native-sol/think/native/<command>/authority.toml` and implement the handler at `core/crates/solstone-core-sol-client/native/think/<command>/command.rs`. Use `core/native-sol/think/native/import/authority.toml` with `core/crates/solstone-core-sol-client/native/think/import/command.rs` as the current pattern.

**Adding a `solstone call` sub-verb:** update `core/native-sol/apps/<app>/native/authority.toml`, implement the handler in `core/crates/solstone-core-sol-client/native/apps/<app>/command.rs`, and regenerate the native inventory.
Portable journal archives can be downloaded from the Journal archive flow on the Import screen and previewed there before merge.

Run `solstone` (no args) for the static grouped command list.

## 5. Make commands

Verified against `Makefile`. Grouped by use.

### Install

| Target | When to use |
|--------|-------------|
| `make preflight` | Standalone host-readiness check for a from-source build: Rust toolchain, clang headers, ffmpeg/nasm/ripgrep/minisign, gstreamer/pipewire. Reports what's missing and how to fix it; never installs anything itself, and is not a dependency of any other target. |
| `make install` | **Retired.** Install the journal from the distribution tree; develop against this checkout with Cargo directly. |
| `make skills` | Refresh the `solstone` + `journal` router skill symlinks in `journal/`. |
| `make update` | Upgrade all deps to latest, regenerate `uv.lock` (the remaining `scripts/` Python tooling's own dependencies — not a product dependency set). |
| `make clean` | Remove build artifacts, caches, and the skill symlink dirs (`journal/.agents/`, `journal/.claude/`). Does not touch `.venv/`. Before `cargo clean`, refuses if a live process has an open file, mapping, cwd, or executable under this checkout's `RUST_TARGET_DIR` (`core/target`, or `CARGO_TARGET_DIR` if set) and prints blocker pids+paths. Override with `CLEAN_FORCE=1`. |
| `make clean-install` | Runs `clean` first (same live-use refuse / `CLEAN_FORCE=1`), then deletes `.venv/` and `.installed`, then exits 1 as retired. |

### Run the stack

| Target | When to use |
|--------|-------------|
| `make dev` | Start the full stack (supervisor + callosum + sense + cortex + convey) on a copy of `tests/fixtures/journal/` under `tmp/dev/`, with its own home folder, no observers, no daily processing. Primary inner-loop for UI work. Ctrl-C to stop. |

### Format, lint, test

| Target | When to use |
|--------|-------------|
| `make` / `make all` / `make build` | Build the native Rust workspace, excluding the three host-native ONNX-linked helper packages (`solstone-core-speakers-analyze`, `solstone-core-speakers-onnx`, `solstone-core-vad-analyze`). |
| `make build-sandbox-processing` | Opt in to build the two native processing helpers and their shared runtime bundle into the effective Cargo target directory. |
| `make check-rust-sandbox-processing-build` | Verify an existing processing bundle and both helpers' loader-independent startup; it never builds or repairs. |
| `make format` | Format the Rust workspace with Cargo fmt; modifies Rust source. |
| `make format-check` | Cargo fmt dry-run (`cargo fmt --all -- --check`); one of the Rust-only CI checks. |
| `make test` | Focused code-test path for contributors. It runs selected library and binary unit harnesses, including the runtime-free same-crate units in the three ONNX-linked packages through their no-default-feature library closure, then prints its source-derived evidence boundary. |
| `make check-journal-device-sim` | Standard-library tests for the repository-local Python device simulator; no journal, external network, credentials, or product runtime. |
| `make ci` | Routine code-landing gate: formatting, CI-topology validation, library and binary Clippy, and the same selected unit harnesses as `make test`. For `solstone-core-speakers-analyze`, `solstone-core-speakers-onnx`, and `solstone-core-vad-analyze`, it statically checks the default production closure and runs the runtime-free library closure. Their broader same-crate tests use `full-tests` with the normal runtime feature and remain in the staged full gate. In every crate, tests that start a process, open a socket, read host state or wait on the wall clock belong behind that crate's `full-tests` feature, which `make ci-full` runs. |
| — | ⛔ **No gate launches a browser.** `make ci` is unit tests only; `make ci-full` is minimal integration on local tools. Front-end JavaScript is tested under plain Node with a stand-in DOM (the `shell_chrome_dom` pattern); the HTML pages under `assets/*/tests/` are opened by hand. |
| `make ci-full` | Registry-driven (`core/ci/suites.toml`) final-tree operator gate. It runs selected entries independently, including package-specific classified full-test legs and the existing `clippy-full` entry with feature-enabled linting for same-crate product-test modules, continues after entry failures, applies per-entry timeouts, and writes a revision-bound receipt under `target/ci-receipts/`. It owns the broader integration, native, platform, policy, package, release, and host evidence. Requires a clean Git worktree and a prior `make ci-full-prep`; run it on the exact final-tree SHA, never an in-progress diff. |
| `WIN_REMOTE_HOST=user@host make win-host-ci` | Transfer an exact, source-bound snapshot to the configured Windows build host and run the first native MSVC journal substrate gate. The host carries no ambient MSYS2 shell, GNU make, NASM or libclang, so the gate acquires the four pinned FFmpeg build-toolchain archives on the host with `solstone-distribution acquire ffmpeg-windows-tools` (keeping any it already holds with the right digest), re-verifies them against the transferred checkout's own pins, stages them, and reports the four archive identities plus `JOURNAL_WIN_CI_FFMPEG_TOOLS=executed/pass`. It builds `solstone-core-journal`, `solstone-core-journal-config`, `solstone-core-journal-io`, `solstone-core-system`, and `solstone-core-win-owner-rail`; compiles the `solstone-core` library test harness with `test-hooks`; runs journal-config, journal-io (library, lock-component, detailed-atomic-publication), and the required journal library tests; then proves NTFS and ReFS publication, Cortex-use recovery, canonical operational-log discovery, and stale-heartbeat cleanup through separate native receipt children, plus the mandatory ordinary-owner inventory control. The final `JOURNAL_WIN_HOST_CI_VERIFIED` line reports each of those as `executed/pass`; Cloud Files sync-root registration is the one leg that stays opt-in and reads `skipped` unless `JOURNAL_WIN_CI_RUN_CLOUD_SYNC_TEST=1`. |
| `make verify` | Alias for `make ci`. |
| `make build-native-sol-inventory` | Regenerate the compiled `solstone call` inventory after an `authority.toml` change. A Rust `make ci` test refuses stale authority sources. `make check-native-sol-inventory` remains a manual exact-output check. |

Use the narrowest applicable `make check-rust-*` target for a focused change, then `make test` for selected unit evidence and `make ci` before commit. Run `make ci-full` on the exact release tree for full host evidence; a change lands on the tests that cover it and `make ci`, not on `make ci-full`.

Run a backgrounded gate bare (`make ci > ci.log 2>&1 &`) so the job's exit status is the gate's own. With `; echo rc=$?` appended, the job reports `echo`'s exit 0 over a red tree. Read the gate's result before you commit or push, and never chain a push onto the command that reads its output.

The native Windows rail is operator-run and deliberately separate from
`ci-full`. `make win-host-ci` refuses untracked, non-ignored files, binds the
transferred Git snapshot to the workspace lockfile digest, and reports success
only after the remote checkout acknowledges both values. Its one FFmpeg-bearing
step is the runtime-component receipt near the end of the gate, so a build host
missing the pinned toolchain used to fail only after everything before it had
already passed; the toolchain is staged and proved up front for that reason. Treat the runner's explicit
not-run list as the evidence boundary; a transport pass is not filesystem,
Callosum, packaging, install, signing, or smoke evidence.
Do not rerun an unchanged failure merely to seek green.
When the build box is reserved for a release run, set `SOLPBC_WINBUILD_TRAIN` to that
run's reservation name and the gate carries it into the box's remote process; the name
bypasses the reservation only, never another hold; unset, it adds nothing.

### Rust test topology

Treat every Cargo test target as a build-cost decision. [By default, Cargo
builds each top-level integration-test file as a separate
executable](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#integration-tests),
so prefer the narrowest owning crate and a grouped harness; explicit `[[test]]`
targets have the same cost. Preserve black-box tests when the process boundary
is the behavior; the goal is fewer binaries, not relabeling integration tests.

The three ONNX-linked packages have two explicit Cargo closures. Their default `runtime` feature is the production closure used by shipped helpers and supported-target compilation. Their no-default-feature library closure contains only runtime-free code and same-crate unit tests. The nondefault `full-tests` feature selects broader same-crate tests and activates the same `runtime` feature already present in production defaults. It is not an alternate runtime or a shipping feature.

Use `cargo test --manifest-path core/Cargo.toml -p <package> --no-default-features --lib` for a focused runtime-free unit run in one of these packages. Use `make check-rust-onnx-test` for their staged, serial full same-crate tests. `solstone-core-vad-analyze::vad_oracles` remains a separate Cargo integration target selected by the full registry.

- Put same-crate behavior tests in `#[cfg(test)]` modules beside the owning code. Cargo's target classification (`--lib`/`--bins` versus a `--test` binary) is a build-cost decision, not a claim about validation scope. The routine library/binary gate is for code correctness, contract correctness and build cleanliness. A test that starts a process, opens a socket, reads host state or waits on the wall clock goes behind the crate's non-default `full-tests` feature: mark the test function or module `#[cfg(all(test, feature = "full-tests"))]`, declare `full-tests = []` in the crate manifest, and enable it on the crate's package suite in `core/ci/suites.toml` (`features = ["full-tests"]`, `default_full = true`). CI topology validation refuses a package that declares the feature without a suite running it. It also refuses a suite that leaves out a feature its crate declares and `core/distribution/shipped-core-features.txt` lists, because released journals are built with those and a suite without one skips the tests behind it. `make ci` runs its unit tests with all of them on. A test's location under `src/` does not make it routine evidence. Keep a mixed module wholly broad or split it only when the smaller group has a coherent boundary of its own. Put public API and process contracts in the narrowest owning leaf crate unless the behavior genuinely belongs to the aggregate `solstone-core` composition boundary.
- Add cases to an existing grouped domain harness; if none fits, create one.
  Any additional top-level target must state its Cargo-level reason, such as
  irreconcilable process-global setup, `required-features`, or custom harness
  configuration. Check [`autotests`](https://doc.rust-lang.org/cargo/reference/cargo-targets.html#target-auto-discovery)
  before adding a file and confirm new targets in `cargo metadata`; packages
  with discovery disabled need explicit wiring.
  Use OS-assigned ephemeral ports; environment mutation, shared state, and
  subprocess lifecycle do not alone justify another target.
- Put repository, source, manifest, Makefile, packaging, and workspace-policy
  assertions in a dedicated lightweight repository-contract crate or target so
  they do not link the product graph. Establish that home from a concrete
  inventory; do not broaden a product crate or add an empty architectural
  placeholder.
- A new check that walks the whole repository belongs in `make ci-full`. Prefer
  a visibility boundary the compiler enforces to a scan, and do not pin the text
  of the Makefile or CI configuration in a test.
- Do not write tests that enforce design choices such as copy, casing, punctuation or color.
- Iterate with the narrowest command, such as `cargo test --manifest-path core/Cargo.toml -p <package> --lib` or the affected `--test <harness> <test>`. Run a filtered selection through `scripts/cargo-test-floor.sh` with the same arguments: Cargo exits 0 when a filter matches nothing (a module behind `full-tests`, or an `--exact` filter missing its module path), and the wrapper fails that run instead. A default-feature `--lib`/`--bins` selection contains only routine same-crate evidence; an explicit `--test` harness keeps its declared validation scope. For a crate's `full-tests` evidence, run `make check-rust-registry-package CI_PACKAGE=<package> CI_FEATURES=<features> CI_RUNTIME=<runtime>` with the features and runtime its package suite in `core/ci/suites.toml` names; `make check-rust-clippy-full` lints the same feature sets. `make ci` is the routine gate: a formatting check, topology validation, library/binary Clippy, and library/binary unit harnesses. It does not link or execute integration-test binaries, so run affected harnesses directly.
- [`make ci-full`](Makefile) runs once on the exact release tree, not on each
  landing. It is host-conditional and reports unsupported platform legs as
  skipped, so a change to code only one platform compiles runs that platform's
  lane on its supported host before it lands. Separately
  run `make check-rust-race` for concurrency-sensitive supervisor changes.

### Linux service management (systemd)

On Linux, `solstone journal setup` is the runtime install path once you have the `solstone` binary, from a tree install or from `cargo build` in this checkout. `make install` is retired. It installs or refreshes the managed wrapper, installs the Claude Code skill when Claude is configured, and starts the background service on port 5015 by default. After the first run, the wrapper at `~/.local/bin/solstone` is installed; `journal <args>` has moved to `solstone journal <args>`; update any commands or scripts that use the old name. Use `solstone journal service <install|start|stop|restart|status|logs>` for manual service operations.

| Target | When to use |
|--------|-------------|
| `make service-logs` | Tail the installed service's logs. |

### Other

| Target | When to use |
|--------|-------------|
| `make pre-commit` | Install pre-commit hooks (optional). |
| `make versions` | Print the Python version and key package versions from the `.venv` the remaining `scripts/` tooling uses (not a product dependency). Diagnostic. |
| `make agent-setup` | Alias for `ci-full-prep-cargo`; a coding agent's one-shot cargo-side prep before a `ci-full`-adjacent run. |

### Mac app (on a Mac only)

The journal app's own Makefile in `platforms/macos/` holds its build, test, packaging and release targets. `make ci`, `ci-full` and `build` never touch it. These delegates run its entrypoints from the root:

| Target | When to use |
|--------|-------------|
| `make macos-app-ci` | The mac app's unit gate: brand assets, `swift test`, and its packaging Python tests. |
| `make macos-app-build` | Debug build of the app, its watchdog helper and the icon generator. |
| `make macos-app-dev` | A local `journal.app` with a runtime built from this checkout. |
| `make macos-app-integration-native` | The mac app's opt-in integration tier against a real native runtime. |

### Release and transparency

See [`docs/PORTING.md`](docs/PORTING.md) and
[`docs/release-evidence-contract.md`](docs/release-evidence-contract.md).

### Don't use

| Target | Why not |
|--------|---------|
| `make uninstall` | Disabled by design. Use `solstone journal service uninstall`, `solstone skills uninstall`, or `make clean-install` to rebuild the local dev env. |

## 6. Testing quickstart

- **Test hierarchy, narrowest to broadest:** start with `cargo test --manifest-path core/Cargo.toml -p <crate> --lib` (or the affected `--test <harness>`) for the area you are touching. The default-feature `--lib`/`--bins` selection contains only routine same-crate evidence; explicit integration harnesses keep their declared validation scope, and a crate's registry package suite runs its broader `full-tests` evidence (§5 Rust test topology; for the three ONNX-linked packages, `make check-rust-onnx-test`). `make test` is selected library/binary unit evidence, not a full workspace sweep; read its source-derived omission report. `make ci` is the routine code-landing gate, adding formatting, topology validation, and Clippy to that same unit boundary. `make ci-full` is the final-tree operator gate covering the broader integration, native, platform, policy, package, release, and host evidence.
- **There is no Python product test suite.** Rust tests live beside their crates under `core/crates/*/tests/` and in `#[cfg(test)]` modules. `tests/` holds only the fixture journal (`tests/fixtures/journal/`).
- **After editing `solstone/convey/` or `solstone/apps/`:** these paths no longer exist — convey and app code lives under `core/crates/solstone-core-convey-shell/` and the matching `*-web` crates. Run `solstone journal down && solstone journal up` to fully restart the stack after a native change.
- **Runtime artifacts:** `make dev` writes them under `tmp/dev/`, which is git-ignored. The journal there persists between runs; delete `tmp/dev/` to start over from the fixtures.
- **Test invariants, not snapshots.** A test asserts what must hold in *every* valid state of the system — not what happens to be true today. Never pin a test to hand-edited prose (CHANGELOG / README / docs), to a value the system is *designed* to change (a version, a date, a growing count), or to a transient state. The tell: if doing the correct next thing (cutting a release, renaming a label, graduating a shipped changelog entry) turns the test red, the test is wrong, not the system. And test the code that *produces* a fact, never the rendered text about it.

Full depth: `docs/testing.md`.

## 7. Layer hygiene — required reading (L1–L9)

**Why this lives here.** Infrastructure modules must not write domain state, CLI read-verbs must not mutate, and get-prefixed functions must not create records on miss. These invariants keep those layer violations out of the Rust crates. They're inlined here because a one-click-away invariant is a routinely-skipped invariant.

⚠ **L1/L2 domain-boundary discipline has no automated grep check today.** The old low-bar checkers, `scripts/check_layer_hygiene.py`, `scripts/check_journal_io_access.py`, `scripts/check_journal_io_mechanic.py`, `scripts/check_api_conventions.py` and `scripts/check_journal_config_owner.py`, read the Python tree the conversion deleted; they were removed rather than left passing vacuously. L1/L2 are held by review and by Rust module/crate boundaries, not by a gate. **L8 is the exception** — see below.

### L1 — Layer boundaries are load-bearing

Each module family has a declared responsibility. Infrastructure modules (indexer, importer, scheduler, search, graph, stats) may write **only their own output artifacts**. They may not create, modify, or delete domain state (entities, facets, observations, activities, events, chronicle day content). If an infrastructure module needs to trigger a domain mutation, it emits a callosum event or invokes a `solstone call <domain> <verb>` subprocess — never writes domain state directly.

### L2 — Domain write ownership

Each domain has exactly **one** write-owning module (or one tightly-scoped family of modules), or is called out below as split by operation type, or as a currently-real gap with no writer at all. No module may write another domain's on-disk state.

Find the owner below, then see [Choosing a journal writer](docs/coding-standards.md#choosing-a-journal-writer) for file operations inside that module.

Verified directly against source, not against this table's own history — a stale row here is worse than no row. Where a domain has genuinely lost its writer since the Python cutover, it is marked as a gap rather than assigned a plausible-sounding crate; do not "fix" a gap row by inventing an owner.

| Domain | Write-owning module(s) |
|--------|------------------------|
| Journal statistics (`stats.json`, `chronicle/<day>/stats.json`, `stats-dashboard.json`, `stats-health.json`, `stats-evidence.json`, `stats-refresh-work.json`, and token rollup caches) | `core/crates/solstone-core-journal-stats-cli/` publishes the reports and records pending refresh work. |
| Entities (`entities/*/entity.json`) | `core/crates/solstone-core-entity/` (`store/write.rs`, `store/create.rs`, `store/merge.rs`, `store/lifecycle.rs`) |
| Entity voiceprints (`entities/*/voiceprints.npz`) | `core/crates/solstone-core-entity/src/store/voiceprints.rs` (`save_voiceprints_batch`), called by `core/crates/solstone-core-speaker-resolve/` |
| Entity face evidence, owner choices and derived rules (`entities/*/{faceprints.npz,faces_state.json,photo.jpg}`, `entities/faces_derived.json`) | `core/crates/solstone-core-entity/src/store/faceprints/`; participation writes reconcile through the facets crate, and removal and recovery call the entity store |
| Entity owner-centroid (`entities/*/owner_centroid.npz`) | `core/crates/solstone-core-speaker-resolve/src/owner_centroid.rs` (a different crate from the voiceprints write above; don't conflate the two files) |
| Entity history content (`entities/*/history/{events,prepared}/**`; `history/private/**` holds copies older merges kept for undo: no merge writes them and nothing reads them, and recovery, merge cleanup and delete handle them as ordinary files) | `core/crates/solstone-core-entity/` (`store/write.rs`, `store/history.rs`, `store/merge.rs`) |
| Bundles on their way into the archive (`bundles/.workspace/**`: the list so far, and what is needed to carry on) | `core/crates/solstone-core-bundles/src/workspace.rs`. Everything in it can be made again from the source, so backups, exports and copies skip it. |
| Saved bundles (`bundles/<id>/**`: what's in each, and in which sealed pieces), their keys (`bundles/keys.age`, sealed with the recovery key) and the drives that hold them (`bundles/places/<id>.json`) | `core/crates/solstone-core-bundles/src/{batch,place}.rs`. A saved bundle's folder moves in whole and never changes. A key is only ever added, but when the list is made again, those of erased bundles that no drive has anything of are left out. A `bundles/keys.age` that doesn't open is set aside as `bundles/keys.unopened.<n>.age` and never deleted. The pieces themselves are on the drives. |
| That a removed bundle is gone for good (`bundles/erased/<id>`, an empty file) | `core/crates/solstone-core-import/src/bundle_trash.rs` writes it when the Trash erases the bundle, and takes an old one away when the bundle moves. `core/crates/solstone-core-bundles/src/save.rs` only removes the pieces on a drive once it is there. |
| Search files for saved bundles (`indexer/bundles/**`, one for each batch) | `core/crates/solstone-core-bundles-search/src/index.rs`. Each is made from its batch, moves in whole and never changes, and any search makes a missing one again. Nothing else opens them, so nothing in a bundle turns up in the journal's own search. |
| Which files of a bundle can be imported (`indexer/bundle-parts/<id>.json`) | `core/crates/solstone-core-bundles/src/workspace.rs` writes it, `core/crates/solstone-core-bundles-journal/src/parts.rs` works it out. It goes with its bundle and can be made again. |
| Merged entity ids (`entities/retired.json`) | `core/crates/solstone-core-entity/src/store/retired.rs`; written only by merge inside its recovery transaction. A merged id is never created again (with `logs/entity-merges.jsonl` covering merges made before the record existed). Connection reads use the record and that log to count a merged id's edge rows under its survivor (`entity_edge_aliases`); the edge index is never rewritten for a merge. |
| Owner voice candidate (`awareness/owner_candidate.npz`) | `core/crates/solstone-core-speaker-resolve/src/owner_candidate.rs` |
| Owner voice setup state (the `voiceprint` member of `awareness/current.json`) | `core/crates/solstone-core-speaker-resolve/src/owner_voice.rs` (`update_voiceprint_state`). Detection (`owner_detection.rs`), confirm, reject, undo and the daily `speakers:backfill-pool` look all write through it |
| Speaker discovery clusters (`awareness/discovery_clusters.json`) | `core/crates/solstone-core-speaker-resolve/src/discovery_scan.rs` (`write_discovery_cache`) |
| Speaker discovery clusters, resolved (`awareness/discovery_clusters.resolved.json`) | `core/crates/solstone-core-speaker-resolve/src/identify_forward_phases.rs` (`replace_resolved_clusters`), a different module from the unresolved file above. An entity merge deletes `awareness/discovery_clusters.json` after its source commit and before its recovery record finishes, and recovery of a committed merge deletes it too; the entity crate does not snapshot or restore either cache. |
| Speaker candidate pool (`awareness/speaker_candidates.json`) | `core/crates/solstone-core-speaker-resolve/src/candidate_tracker.rs` |
| Speaker pool catch-up progress (`awareness/speaker_candidates_backfill.json`) | `core/crates/solstone-core-speaker-resolve/src/candidate_tracker.rs` |
| Speaker pool catch-up progress lock (`awareness/speaker_candidates_backfill.json.lock`) | `core/crates/solstone-core-speaker-resolve/src/candidate_tracker.rs` |
| Speaker identify operation ledger (`speakers/identify-operations.jsonl`) | `core/crates/solstone-core-speaker-resolve/src/identify_operations.rs` |
| Speaker backfill operation ledger (`speakers/backfill-operations.jsonl`) | `core/crates/solstone-core-speaker-resolve/src/backfill_operations.rs` |
| Entity merge interruption records (`health/entity-merge-recovery/*`) | `core/crates/solstone-core-entity/src/store/merge_rollback.rs`; a committed retry removes the discovery cache and finishes; it does not restore sources or touch the edge index. Conflicts retain current files and before-images. Records left by an undo from an earlier version still recover. |
| Labels the journal has tried (`health/entity-labels.json`) | `core/crates/solstone-core-talent-runtime/src/entities/labels.rs` (`save_tried`). The label itself is on the entity, written by the owner through the entity edit routes and by the journal through `write_journal_label` in `solstone-core-entity`. |
| Entity review sweep completion (`health/entity-review-sweep.json`) | `core/crates/solstone-core-entity/src/store/review_policy.rs` (`sweep_entity_review_policy`) |
| Entity resolution ambiguities (`entities/ambiguities.jsonl`) | `core/crates/solstone-core-entity/src/store/write.rs` (`record_ambiguity_observation`, `record_ambiguity_choice`, `mutate_ambiguities`) |
| Entity merge candidates (`entities/review-candidates.jsonl`) | `core/crates/solstone-core-entity/src/store/review_candidates.rs` |
| Facet review candidates (`facets/review-candidates.jsonl`) | `core/crates/solstone-core-facets/src/store/review_candidates.rs` |
| Speaker review candidates (`speakers/review-candidates.jsonl`) | `core/crates/solstone-core-speaker-resolve/src/speaker_review_candidates.rs` |
| Speaker candidate-pair review candidates (`speakers/candidate-pair-review-candidates.jsonl`) | `core/crates/solstone-core-speaker-resolve/src/speaker_candidate_pair_review_candidates.rs` |
| Speaker discovery cluster dismissals (`speakers/cluster-dismissals.jsonl`) | `core/crates/solstone-core-convey-shell/src/speakers_discovery_write.rs` |
| Speaker keep-separate assertions (`speakers/keep-separate.jsonl`) | `core/crates/solstone-core-speaker-resolve/src/keep_separate.rs` |
| Observations (`observations.jsonl`) | Ordinary record/append/ops/copy-in through writer (`apply_observation_change` in `core/crates/solstone-core-entity/src/store/observations.rs`, re-exported by `solstone-core-facets`). Merge, importers, owner add, and observer ops are callers. |
| Hidden detected names (`facets/*/hidden-names.json`) | `core/crates/solstone-core-facets/src/store/hidden_names.rs` (`hide_detected_name`, `unhide_detected_name`, and `merge_hidden_names_locked` for a facet merge), under the facet trust lock. The path, record and strict read belong to `solstone-core-entity` `hidden_names`, which every reader uses; a damaged file is left as it is, its facet's detections are shown and indexed as none, and a hide or unhide refuses |
| Activity definitions (`facets/*/activities.jsonl`) | `core/crates/solstone-core-facets/src/store/activities.rs` |
| Activity records (`facets/*/activities/{day}.jsonl`) | `core/crates/solstone-core-facets/src/store/activity_records.rs` (a sibling module to activity definitions above, same crate). An owner or command-line update records what it set and what was there before; `remove_activity_edit` marks one removed and gives each field it set the value the remaining edits leave it |
| Experience records (`facets/*/experiences/{day}.jsonl`) | `core/crates/solstone-core-facets/src/store/experiences.rs` (same crate as activity records, under facet-trust, entity-trust, and day-file locks). Stores third-person episode records (`activities`, `entity_refs`, flat chronological `moments[]`, `owner_holds`, `edits`, `hidden`); hydrated on read by `core/crates/solstone-core-facets/src/experiences.rs`. Entity merge rewrites `entity_refs` in `solstone-core-entity/src/store/merge.rs`; segment trash cascades and recovers via `solstone-core-import/src/made_from.rs`. |
| Experience detection candidates (`chronicle/<day>/health/experience-candidates/<facet>.json`) | `core/crates/solstone-core-talent-runtime/src/experiences/` (written by per-facet `experiences_detect_facet`, read by day-level `experiences_detect`; `Wipeable` derived artifact). |
| Action logs (`config/actions/*.jsonl`, `facets/*/logs/*.jsonl`) | `core/crates/solstone-core-facets/src/action_log.rs` (`append_action_log`, `append_action_log_for_day`) |
| Facet newsletters (`facets/*/news/*.md`) | No product writer. Surviving readers are `read_news_file` in `core/crates/solstone-core-facets/src/store/news.rs` (for merge and archive import), and identity adoption, which moves the directory. |
| Entity talent outcome sidecars (`chronicle/**/<seg>/talents/detection_outcome.json`, `facets/*/entities/*_{observer,review}_outcome.json`, `facets/*/entities/*_observer_suggestions.json`) | `core/crates/solstone-core-talent-runtime/src/entities/{detection,observer,review,suggest}.rs` |
| Per-segment sense outputs (`chronicle/**/<seg>/talents/{sense.json,facets.json,speakers.json,density.json,change.json,activity.md,sense.md,topics.md}`) | `core/crates/solstone-core-think-cli/src/segment.rs` (`write_sense_and_change`, private to that module) |
| `_solstone_processing` records on header-only native describe/transcribe outputs (`chronicle/**/<seg>/{screen,*_screen,audio,*_audio}.jsonl`) | Shared judgment/vocabulary only (not itself a writer): `core/crates/solstone-core-processing-record/`. Per-handler header writes: `core/crates/solstone-core-transcribe/`, `core/crates/solstone-core-describe/`, `core/crates/solstone-core-depict/`. Bulk repair CLI: `solstone journal backfill-processing-records` (`core/crates/solstone-core-backfill-cli/`) |
| Cortex use-id high watermark (`health/cortex-use-id.json`) | `core/crates/solstone-core-journal-io/src/cortex_use/allocation.rs` (`allocate_cortex_use_id`) |
| Whole-journal restore obligation (`health/whole-journal-restore.json`) | `core/crates/solstone-core-journal-io/src/whole_journal_restore.rs` (`publish_whole_journal_restore`, `adopt_whole_journal_restore`, `clear_whole_journal_restore`) |
| What a hosted turn-off had shown before it deleted anything (`health/hosted-turn-off.json`) | `core/crates/solstone-core-backup/src/turn_off_proof.rs` (`TurnOffProof::keep`, `forget_turn_off_proof`), kept by the turn-off in `solstone-core-offload` and forgotten when it ends or another backup setup is saved; `COPY_EXCLUDES` keeps it out of backups and copies |
| Permanent Trash erasure epoch (`health/trash-erasure-epoch.json`) | `core/crates/solstone-core-trash/src/erasure_epoch.rs` (`bump_erasure_epoch`), called from `finish_erase` after `Event::Erased` commits; `solstone-core-convey-shell` export reads it fail-closed via `read_erasure_epoch` to invalidate staged copies |
| Awareness (`awareness/current.json`, `awareness/YYYYMMDD.jsonl`) | `core/crates/solstone-core-facets/src/store/awareness.rs` |
| Awareness activity state, one file per stream (`awareness/activity_state/<stream>.json`) | `core/crates/solstone-core-think-cli/src/segment.rs` (`persist_activity_state`, under the stream's turn from `state_turn`), which also removes the earlier shared `awareness/activity_state.json` once a stream has taken it over. The state machine itself lives in `solstone-core-system::activity_state`, but that module only models the state; it never writes a file. |
| Day talent-output accumulator (`chronicle/<day>/talents/<name>.jsonl`) | `core/crates/solstone-core-talent-runtime/src/writers.rs` (`append_day_record`, via the closed `WriteIntent::DayAccumulator` contract; see L8) |
| Weekly reflections (`reflections/weekly/<start>.{md,json}`) | `core/crates/solstone-core-talent-runtime/src/weekly_reflection.rs` (`write_page`, via `WriteIntent::WeeklyReflection`) |
| Hidden body days (`solstone/apps/body/hidden-days.json`) | `core/crates/solstone-core-location/src/body_hidden.rs` (`set_body_days_hidden`, `merge_hidden_body_days`), under its own lock with atomic replace, which queues the day's body files and activities for search on every call. Path, schema, strict reader and the rule for which day a row goes with live in `solstone-core-format` (`content::body_hidden_days`), so every reader and search read one store. A damaged file is left as it is; the owner's pages show everything, search and connections leave out body data, and a hide refuses |
| Unfinished model answers (`health/incomplete-answers/YYYYMMDD.jsonl`) | `core/crates/solstone-core-generate-wire/src/incomplete_answer.rs`, called only from `validation.rs::assess_provider_result` when a JSON answer is refused as incomplete, or a text answer stops at its output ceiling, and its text is not blank, so every lane and caller (CLI included) goes through it. Retention class `incomplete_answers` caps it at 7 days (`solstone-core-retention/src/logs.rs`, `max_days`); `COPY_EXCLUDES` keeps it out of backups and copies. |
| Weekly leave-outs (`health/week-left-out.json`) | `core/crates/solstone-core-home-web/src/week.rs` (`save_left_out`), which queues the week's page for search on every call. Path, schema and the strict reader live in `solstone-core-format` (`content::week_left_out`), so Home and search read one store. |
| Talent provenance sidecars (`chronicle/<day>/health/talent-provenance/**`) | `core/crates/solstone-core-think-cli/src/segment.rs` (`write_activity_provenance`), called by `activity_work.rs` under the activity claim. The activity input path lives in `solstone-core-system::activity_provenance`, which the activities day view reads for when an activity's talents last completed |
| Pending activity talent work (`health/activity-work/*.json`) | `core/crates/solstone-core-think-cli/src/activity_work.rs` (`ActivityWork`, `seed_activity_retries`); supervisor reads due identities and queues `solstone journal think --activity` |
| Daily unit records (`chronicle/<day>/health/daily-units/*.json`, `health/maintenance/daily_schedule.json`) | `core/crates/solstone-core-journal-io/src/daily_unit.rs` (`DailyUnitRecord`, `with_daily_unit_authority`, `with_locked_daily_unit_record`) |
| Config (`config/journal.json`) | `core/crates/solstone-core-journal-config-write/` (`config.rs::mutate_journal_config`, `commit.rs`). `solstone-core-journal-config` (no `-write` suffix) is read/schema-only, a deliberate two-crate split rather than drift. |
| Schedules (`config/schedules.json`) | `core/crates/solstone-core-system/src/schedule/config.rs` (`mutate_schedule_entries`, `set_schedule_metadata`) |
| Push devices (`config/push-registry.json`) | `core/crates/solstone-core-push/src/store.rs` |
| Push VAPID key (`config/push-vapid.json`) | `core/crates/solstone-core-push/src/vapid.rs` |
| Push presentation grants (`config/push-capabilities.json`) | `core/crates/solstone-core-push/src/capability.rs` (`write_capability_document`), under the registry lock in `store.rs` |
| Local inference operational telemetry (`health/local-inference/YYYYMMDD.jsonl`) | **No current writer — a real gap, not a doc error.** The only call site (`record_local_inference`, invoked from the Python `run_cogitate`'s cleanup path) was deleted with the rest of the Python tree, and nothing replaced it in Rust. `docs/conversion/strands.md` records an earlier disposition to retain the artifact and not restore a writer, but that disposition predates the Python deletion that actually zeroed out every writer; treat the current state as "nothing writes this file," full stop, rather than re-deriving a Rust owner. |
| Desktop local HTTP runtime (`journal.sock` and `journal.json` in the account runtime directory) | `core/crates/solstone-core-local-endpoint/` owns path selection, private socket binding, atomic runtime publication and cleanup; Convey serves the listener. |
| Direct-door operational record (`health/direct-door.json`) | `core/crates/solstone-core-system/src/direct_door.rs` (`publish_direct_door` / `withhold_direct_door`). `solstone-core-convey-shell` and the supervisor in `solstone-core` are callers only. |
| Admitted boot version (`health/boot-version.json`) | `core/crates/solstone-core/src/supervisor/admitted_boot.rs` (`record_admitted_boot`). Written only after an admitted supervisor `signal_ready` succeeds. Follow code does not read it. |
| Weekly heads-up once-record (`health/weekly-heads-up/<YYYYMMDD>.json`) | `core/crates/solstone-core-push/src/weekly.rs` |
| Hosted service parent-loss coordination (`health/parent-loss/**`) | `core/crates/solstone-core-system/src/lifecycle/parent_loss_ledger.rs` owns the active pointer, sealed ledgers, and generation records; `parent_loss_admission.rs` owns isolated per-launch admission drops and per-service witness drops; `parent_loss_closure.rs` owns abandoned-generation closure and delegates final publication to `parent_loss_closure_publication.rs`; its state is under `generations/*/closure-recovery/` and `generations/*/census-*.json`; `parent_loss_coordinator.rs` is the sole terminal adjudicator |
| Owner processing intent (`health/work-intent.json`) and discovery report (`health/work-inventory.json`) | `solstone-core-system::{work_intent,work_inventory}`. Intent authorizes a bounded owner request; inventory is read-only evidence for UI, never completion authority. |
| Owner asks to think a corrected day again (`health/owner-asks.json`) | `solstone-core-system::owner_ask` (`record`, `think_again`, `update`). A correction calls `think_again` after it commits (the activities owner update, lines answer and edit removal in `solstone-core-facets-web`, and the transcript line-label routes in `solstone-core-transcripts-web`); a committed naming, its undo, a propagated correction or a backfill that rewrote labels calls `ask_after_relabel`, which asks again, without a thaw, for the activities over those segments on today and the last seven days; work discovery (`solstone-core-think-cli` `owner_asks.rs`) changes an ask only through `update`, by id, against what it read. Separate from the owner processing intent, and never writes a daily unit record. |
| Work retry permissions (`health/work-retry/*.json`) | `solstone-core-system::work_retry` owns requests, input baselines, consumed causes, and held dispositions. Native analysis, daily execution, and talent-runtime consume under their execution claims and report their own outcomes. These records never establish output acceptance. |
| Screen-text record (`chronicle/**/<seg>/talents/screen_text.md`), private occurrences and folded state (`.screen-ocr-v3-*.json`) | `solstone-core-describe::screen_ocr`, under its input observation and segment commit. It recognizes retained non-ignored decoded frames, publishes safely quoted first-seen lines, and enqueues the record path. A terminal-only segment (every screen capture a tmux capture, no recognition state) has no frames: `solstone-core-think-cli` `terminal_screen_text` writes its record after Sense, from the same first-seen pane lines the terminal reading follows, with the shared masking in `solstone-core-format::content::screen_text`. The [helper](core/screen-ocr-helper/README.md) has an independent Cargo lock and private runtime; raw OCR never enters ordinary model inputs. A watched folder's lines in the same record come from `talents/folder_activity.json` through `solstone-core-format::folder`: folder ingest writes them, and daily housekeeping (`solstone-core-maintenance` `folder_text`) renders them again when they no longer match. Both hold the segment's mutation lock and keep the recognized text. |
| Possible names (`chronicle/**/<seg>/talents/possible_names.json`) | `core/crates/solstone-core-possible-names/src/lib.rs` (`write`, atomic and contract-checked), called only by the `entities:possible_names` talent stage (`core/crates/solstone-core-talent-runtime/src/possible_names/`, via the closed `WriteIntent::PossibleNames`), which then enqueues the path for search. Every reader shows an entry only through `live_entries`; nothing writes to hide one. Search holds only the canonical name, and `solstone-core-indexer-query` returns those rows only through a caller's in-query admission. |
| Segment saved-text publication (`chronicle/**/<seg>/talents/publication.json`) | `solstone-core-system::segment_publication`; `solstone-core-think-cli` `segment::publish_saved_outputs` invokes it after saved files have been queued for indexing, at the end of every run that leaves a segment thought (live, flush, direct, repair, batch) and for a day's thought but unpublished segments before its daily-only work. |
| Import thinking retirement (`imports/<id>/thinking.json`) | `solstone-core-import::thinking`; publication initializes it before admission, discovery retires completed scoped grants. Publication and retirement share `thinking.lock`. |
| Daylio imported occurrences (`config/daylio-imports/entries/*.json`, `config/daylio-imports/operation.json`) | `daylio_entries` (`write_daylio_entries` for the entry files, `write_daylio_operation_marker` for the marker) under `config/daylio-imports.lock` |
| LinkedIn connections' hashing key and the owner's "not them" answers (`config/linkedin-connections.json`) | `core/crates/solstone-core-entity/src/store/linkedin.rs` (`ensure_key`, `not_them`, `forget_person`, `forget_connections`). What a connection says about a person is read from the import's own segment and never written beside the person. |
| Task-queue holds (`health/task-queue/in-flight/**`, `health/task-queue/holds.jsonl`) | `core/crates/solstone-core-system` (`queue.rs` and `queue_hold_store.rs`). `solstone-core-doctor` reads in-flight records and does not write them. |
| Active-brain state (`health/brain.json`, `health/brain-fingerprint.key`, `health/brain-refresh.lease`) | `core/crates/solstone-core-brain/src/writer.rs` (the crate's own doc comment names it "the single native write authority" for `health/brain.json`) |
| Model-call line (`health/model-calls/`) | `solstone-core-local::admission::wait_for_model_call` owns one call at a time across every process, best priority first. Waiting has no deadline and does not spend the call's own timeout. Dispatch (`solstone-core-generate-wire::respond_config`) admits ordinary calls and own-endpoint provider tests; those tests use foreground priority. Own-endpoint health refresh holds its turn in `solstone-core-brain-owner::refresh_inner`, before capturing time, credentials or a checking lease, including prerequisite-renewal fallback. Its Generate child bypasses admission because the parent holds the turn. Other lanes' checks retain their bypass. The task queue (`take_ready`) runs one thinking task at a time; on own endpoints it starts a health check after running thinking finishes and before more thinking, so waiting behind that task does not spend the check's execution cap. Checks remain available with processing paused. The local device lock (`health/local-inference-admission/`) is separate: bundled inference, on-device transcription and model startup share it. |
| One confidential connection (`health/generate.sock`) | The supervisor starts `solstone-core-generate-wire::ConfidentialBroker`, which makes every confidential call on the process's shared channel pool. A Generate process that holds its turn hands its confidential call over that owner-only socket (`broker::forward`) instead of attesting its own channel. On Windows the same path names an authenticated private pipe (`solstone-core-callosum::private_pipe`): the owner's DACL with remote clients refused, and Callosum's pipe-secret challenge; without the socket it connects directly. A handed-over call is never repeated if no answer comes back. |
| Confidential transcription verification (`health/confidential-transcription.json`) | `core/crates/solstone-core-brain/src/transcription_verification.rs` (`record_transcription_verification`, `clear_transcription_verification`). `solstone-core-transcribe` `transcribe_with` is the only caller: it records on a refused attested channel and removes the file once a channel is established. Thinking and Home only read. The file is not `health/brain.json`, and `record_confidential_attestation_refusal` does not write it. |
| Provider install status records (`health/providers/{local,parakeet}.json`) | `core/crates/solstone-core-local/src/install/status.rs` (`write_status`) |
| Provider install proof cache (`health/providers/{local,parakeet}.proof-cache.json`) | **No current writer — a real gap.** The Python `artifact_proof.py` module was deleted with no Rust replacement; nothing in `core/crates` writes this path today. |
| Provider install leases (`health/providers/{local,parakeet}.lease`) | `core/crates/solstone-core-local/src/install/lease.rs` |
| Provider runtime health and retry-token records (`health/providers/runtime/{local,parakeet}.json`, `.retry-token.json`, `.operation.lock`) | Health: `core/crates/solstone-core-system/src/provider_runtime/store.rs` (`FileRuntimeStore`). Retry record codec, path, operation lock and publication: `core/crates/solstone-core-brain/src/runtime_health.rs` (`RuntimeRetryTransaction`). Owner requests enforce displayed-state admission there; internal requests and consumption retain their policy in `FileRuntimeStore`. Inspection is read-only; runtime corruption repair is explicit. |
| Native speakers-analyze install generation (`health/speakers-analyze/install-generation.json`, `.lock`) and its additive, content-free owner diagnostic (`health/speakers-analyze/owner.json`) | `core/crates/solstone-core-transcribe/src/speakers_installation.rs` (`enter_speakers_analyze_generation`; the owner file is written only on acquire, never consulted for acquire/borrow authorization) |
| Provider artifact manifests (`cache/providers/**/.solstone-provider-manifest.json`) | `core/crates/solstone-core-local/src/install/manifest.rs` |
| nvattest appraiser cache (`cache/providers/nvattest/**`) | **No current writer — a real gap.** Nothing writes this path. A previously downloaded tree is left on disk and is never executed. |
| Media offload ledger (`health/offload/<YYYYMMDD>.jsonl`, and `<YYYYMMDD>.wedged-<seconds>-cut.txt` beside it) | `core/crates/solstone-core-offload/src/ledger/writer.rs` (`append_archive_witness`, `append_restore_operation` and, for archives older releases made, `append_legacy_restore_binding` and `append_legacy_restore_operation`). `settle_unfinished_lines` copies a last line without its newline to the `.txt`, then cuts it, or finishes it when it is whole and may name the only copy. Every offload, restore, approval, turn-off and phone recovery calls it before its first read; no read does. While one is there, turn-off goes by what the backup holds, asks the owner about what no line names and refuses when it can't look (an iPhone, which doesn't look, always refuses), and the backup totals say they may be incomplete (`ledger/set_aside.rs`), so nothing may delete one. `ledger.rs` reads it, with the records releases through 2.0.41 wrote. |
| Explicit mobile offload receiving receipts (`.owner-offload-{request_id}.{received,accepted,outcome,result}.json` in the journal root) | `tools/mobile-serving/src/offload_receiving.rs`. Immutable receiving, runner diagnostic and queue-result facts; a runner diagnostic does not establish completion or native retirement. Repeated requests return the same reference without submitting again. Missing results remain unknown. |
| Raw-media offload audit (`chronicle/<day>/health/oplog--offload~tag--…--raw-media-offload~tag.jsonl`) | `core/crates/solstone-core-offload/src/pruning_audit.rs` opens one canonical `offload` / `raw-media-offload` oplog per invocation and appends one row per marked segment. Historical `health/pruning-runs/<YYYYMMDD>.jsonl` files have no current writer; `solstone-core-retention/` only ages them out under its retention policy. |
| Parakeet server placement record (`health/parakeet-cpp.placement`) | `publish_placement` in `core/crates/solstone-core-system/src/provider_runtime/parakeet.rs`, called from both `start_parakeet` paths. `core/crates/solstone-core-transcribe/src/backend/parakeet_cpp.rs` reads it. |
| An owner's request to keep Parakeet running for a while (`health/parakeet-asked-for`) | `ask_for_parakeet` in `core/crates/solstone-core-system/src/speech_routing/router.rs`, called by `solstone-core-transcribe` when a run names Parakeet. Empty; only its modification time counts, for 30 minutes. |
| Hosted backup binding (`backup/hosted/binding.json`) | `core/crates/solstone-core-backup/src/hosted.rs` (`save_hosted_binding`, `save_hosted_binding_with_isolation`, `replace_hosted_binding_if`), called from several orchestrators (`-backup-runtime`, `-backup-cli`, `-backup-web`, `-offload::restore`): one low-level writer, several legitimate callers |
| Teardown preparation and recovery (`backup/teardown-preparations/`, `backup/teardown-recovery.json`) | JournalIO `media::teardown_preparation::TeardownPreparation` owns the preparation marker and create-only directory publication. Backup `teardown_recovery::retained::Store` owns canonical record publication and exact observed claim/removal. The iOS offload teardown coordinator supplies the actual lease, config and native owners; persisted records contain nonsecret observations. There is no generic sweep or desktop writer. |
| ChatGPT sign-in credentials (`config/chatgpt-sign-in.json`, `config/chatgpt-sign-in.json.unreadable-*`) | `core/crates/solstone-core-chatgpt-auth/src/store.rs` |
| Sign-in custody: the journal's wrapped sign-in key (`config/custody-sign-in.json`) and the sealed form of every `config/*-sign-in.json*` file a sign-in store writes; mail sign-ins (`config/email-sign-in.json*`, `config/gmail-sign-in.json*`) held in memory on a computer with no key store | `core/crates/solstone-core-sign-in-custody/src/lib.rs` |
| Speaker labels (`chronicle/**/talents/speaker_labels.json`) | `core/crates/solstone-core-speaker-id/src/labels.rs` (`write_full_labels`, `write_stub_labels_checked`, `patch_labels`, `restore_label_rows`) (the lower-level crate that owns the file constant and every write function). `solstone-core-speaker-resolve` calls into it as an orchestration layer; it does not own the write itself. |
| Speaker corrections (`chronicle/**/talents/speaker_corrections.json`) | `core/crates/solstone-core-speaker-id/src/corrections.rs` (`append_correction`, `take_back_correction`, same split as speaker labels above) |
| Owner line labels (`chronicle/**/talents/owner_line_labels.json`: the owner's own answers to who said a line) | `core/crates/solstone-core-speaker-resolve/src/owner_line_labels.rs` (`set_owner_line_labels`, `set_owner_line_labels_checked_then`, `remove_owner_line_labels`, `revert_owner_line_labels_then`), under the entity trust lock, called by the activity lines answer and its removal (`solstone-core-facets-web` `activities/lines.rs`, which records each answer's token and replaced answer in an `owner:lines` activity edit) and the transcript line-label routes (`solstone-core-transcripts-web` `line_label.rs`); the file name, JSON form and `read_owner_line_labels` live in `core/crates/solstone-core-speaker-id/src/owner_line_labels.rs`. Entity merge (`solstone-core-entity` `store/merge.rs`) rewrites merged ids in it, as it does for labels and corrections. An answer that gives a line the owner had taught to someone else also takes that teaching back (`taught_lines.rs` in the same crate: the person's sample of the line, its label and a correction), or fails and puts it all back. Segment delete removes it with the segment; the speaker-artifact wipe leaves it. Readers that show who spoke get it only through `solstone-core-transcripts` `load_who_spoke` (`who_spoke.rs`); voice and evidence code never reads it. `solstone-core-repository-contracts` `owner_line_label_containment` lists the only code that may reach the file and the only readers that may call the loader. |
| Stream identity (`chronicle/**/<seg>/stream.json` marker + `streams/<name>.json` state) | `core/crates/solstone-core-segment` (`bind_stream` / `bind_named_stream` / `bind_paired_stream` / `advance_unbound_stream` / `advance_bound_stream`) |
| Private connection memory originals (`chronicle/<day>/agent-memory-<source>/<seg>/{note.txt,origin.json,ready.json}`) and nonsecret operation recovery (`config/agent-memory/<source>/*.json`) | `core/crates/solstone-core-mcp-endpoint/src/memory.rs` owns writes; `solstone-core-memory-original` is the shared read authority. Retention owns deletion. `solstone-core-format/src/agent_memory.rs` owns the shared immutable origin/readiness schema and validation. Stream markers remain segment-owned. |
| Stream continuity (`streams/continuity.json`) | `core/crates/solstone-core-segment` (`continuity.rs`) |
| The trash (`.trash/` at the journal root: each item's `item.json`, its `files/` and anything a recover set aside) | `core/crates/solstone-core-trash/` is the only writer, alongside a whole-journal restore. Each kind of thing brings its own hold and references through `Kind`; a recording's is `solstone-core-retention` `recording_trash`, an import's is `solstone-core-import` `import_trash`, and `trash_kinds` there is the one list of every kind, which every sweep and recover uses. A set the owner confirmed together waits in `.trash/sets/` until each thing in it is settled. The index and file readers share the check in `solstone-core-journal-io::paths` that refuses paths into the trash. Run `make ci-full PACKAGES=solstone-core-repository-contracts` for `journal_trash_hidden`, which checks for code that names the trash or lists the journal root outside the files it allows. |
| Location day documents (`chronicle/<day>/location.md`, search text with no coordinates, and its build record `chronicle/<day>/health/location.json`) | `core/crates/solstone-core-location/src/projection.rs` (`rebuild_day`, `Reconciler`), run by convey's background pass (`solstone-core-map-web::start_maintenance`). It rebuilds a day from its surviving segments when the day's `health/stream.updated` marker moves or the owner's place names or hides change, and removes both files when a day holds no location. Once the phone has reported leaving, a visit over several nights is on every day it covers, days that sent nothing included: `across.rs` finds it in the build records of the days its reports are kept under, and each pass writes again the days that gain, change or lose one. Read a day with `read_journal_day` or `read_journal_days`, which show such a visit on the same days. The document has to say what they say, because agent search leaves out a day whose document differs. Nothing recorded within reach of a place the owner hid is named, and while `places.json` can't be read no day is rendered. The captured `location.jsonl` in each segment stays capture-owned; nothing here writes it. |
| Location places (`solstone/apps/map/places.json`: places worked out from recurring stays, with the owner's optional name, home or work, and hide, which keeps the place off the map, out of the day documents, out of what sits beside an activity and out of the prompts that match photos to activities; `MustBeValid`, read strictly by the day documents, the activity's place and photo matching) | `core/crates/solstone-core-location/src/places.rs` (`PlaceStore::update`, the only writer, under the store's lock), called by the reconcile pass (`projection::recompute_places`, from the stays each day's build record lists) and by the map app's place edit (`solstone-core-map-web` `api/place/{id}`). A place lasts as long as a stay it rests on survives; with none left it is removed, with its owner name. A place the owner named, called home or work, or hid, whose stays are all gone waits dormant (unlisted) while one of its days is held in the trash or not yet rebuilt, so recovered stays rejoin it. |
| Location accuracy download (`cache/location/accuracy/<generation>/`, `installed.json`, removal generation `removal-generation.json`, and worker state `job.json`, the optional venue and containment packs) | `core/crates/solstone-core-location/src/install.rs` writes install, `refresh_installed`, removal, publication, and `job.json`; started from the map app (`solstone-core-map-web` `api/accuracy/download` and `api/accuracy/remove`), which also reads job status. Files are fetched from the update origin through the pinned runtime fetch; `installed.json` is replaced only after the replacement directory is in place, so an interrupted download leaves the previous version in use. Readers open them through `accuracy::installed_packs`; `installed_snapshot` keeps the record and open packs together under the short publication lock. |
| Last finished export size (`cache/export-size.json`, derived, for showing only and safe to lose) | `core/crates/solstone-core-convey-shell/src/export/measured_size.rs` (`MeasuredSize::save`) |
| Last finished media count (`cache/media-count.json`, derived, for showing only and safe to lose) | `core/crates/solstone-core-backup-web/src/last_counted.rs` (`LastCounted::save`). A read-only dashboard doesn't write it. |
| Observer ingest manifest (`chronicle/**/<seg>/ingest.json`) | `core/crates/solstone-core-ingest-resolve` (`write_ingest_manifest`) |
| SPL/2 generation records (`link/spl2.json`, lock `link/spl2.json.lock`) | `core/crates/solstone-core-sol-link/src/generations/storage/files.rs` and `publication.rs` own the single owner-only JSON record (mode `0o600` on Unix, inherited ACLs on Windows beside `link/root.key`). It lives inside `link/` so encrypted journal backups and restores carry authentic point-in-time state on every platform, while `.lock` and `.tmp*` files stay excluded. |
| Link CA and client authorization state (`link/ca/cert.pem`, `link/ca/private.pem`, `link/ca-staging/**`, `link/state.json`, `link/authorized_clients.json`) | `core/crates/solstone-core-sol-link/src/establish.rs` (CA, staging, state) and `.../src/ledger.rs` (`authorized_clients.json`). `solstone-core-convey-shell` never writes these paths itself: it reads via `read_authorized_clients` and routes every removal (`clients.rs::delete_client`, `network.rs::unpair`, `network_writes.rs::forget_device`) through the owner's `AuthorizationLedger`. |
| The journal's root secret (`link/root.key`: 32 random bytes as hex, owner-only, kept under `link/` so a backup, a restore and an export carry it) | `core/crates/solstone-core-journal-link/src/root.rs` (`sub_key`, the only reader and writer). It is made once, when something is first minted, and never rewritten: a file that is there and can't be read refuses. No caller uses the root itself. Each use takes its own HKDF sub-key under its own label: agent names' source codes (`solstone-core-mcp-endpoint` `names.rs`) and journal-link sealing (`seal.rs` in the same crate). Opening a link never makes it. |
| Link client descriptions (`link/client-descriptions.json`) | `core/crates/solstone-core-sol-link/src/client_description_store.rs` (`put_self_description`, `patch_owner_label`). HTTP routes in `solstone-core-convey-shell` are callers only. `AuthorizationLedger::remove` cascades deletions under the auth lock. |
| Link account token file (`link/tokens/account.json`) | `core/crates/solstone-core-spl/src/private_link.rs::save_service_token`; `link_state_files.rs` is its read-only consumer. |
| Link TOTP state (`link/totp.json`) | **No current writer at all.** No crate in `core/crates` references this path; the only remaining mention anywhere is a doc citing the deleted Python auth module. Do not assume TOTP state is maintained today. |
| Native pairing nonces (`link/nonces.json`) | `core/crates/solstone-core-sol-link/src/pairing/nonces.rs` |
| Device migration operations and decisions (`link/device-migrations/**`) | `core/crates/solstone-core-sol-link/src/device_migration.rs` |
| MCP endpoint owner identity, durable PoP key, bearer-token verifier ledger, OAuth ledger, and connection permissions (`mcp-endpoint/**`, including `tokens.json`, `oauth.json`, `permissions.json`, and `agent-state.json`) | `core/crates/solstone-core-mcp-endpoint/` (`lib.rs::bootstrap_mcp_endpoint_owner_identity`, `unix.rs`, `tokens.rs`, `oauth/store.rs`, `permissions.rs`) |
| Correction suggestions (`mcp-endpoint/correction-suggestions/**`) | `core/crates/solstone-core-mcp-endpoint/` (`suggestions::store`, the only writer). `solstone-core-speaker-resolve`'s `pair_answers.rs` reads which same-person suggestions the owner dismissed, so merging by voice leaves those people apart |
| Journal tiles registry, dismissed suggestions, manifests, blobs, and isolated per-tile stores (`tiles/**`, including `tiles/registry.json` `MustBeValid`) | `core/crates/solstone-core-tiles/` (`store`, `store::offers`, `kv`, the only writer) |
| ACME renewal schedule and issuance key state (`mcp-endpoint/tls/{renewal.json,issuance.json}`, `mcp-endpoint/byo/certs/<hostname>/<generation>/{renewal.json,issuance.json}`) | `core/crates/solstone-core-mcp-endpoint/` (`acme_lifecycle` publication through `unix.rs` `persist_tls_named_bytes` and `windows_state.rs` `persist_bounded`) |
| MCP agent interaction audit records (`chronicle/**/mcp.agent/<seg>/{interaction.json,outcome.json}`) | `core/crates/solstone-core-mcp-audit/` (`write_interaction_record` publishes the admission before the tool runs; `write_outcome_record` publishes its immutable sibling after the response is approved for release). Both are create-exclusive and neither is ever amended — an admission with no outcome means the call's end is genuinely unknown. The crate is a **write-only, dependency-pure leaf**: the owner's read is `solstone-core-mcp-endpoint/src/activity.rs`, and nothing else writes this stream. ⛔ The supervisor deliberately does **not** enrich it (`supervisor/tick.rs::is_mcp_audit_segment`). |
| Chronicle day content (`chronicle/YYYYMMDD/**`) | The capturing module (observer, importer) per its declared outputs |
| Segment durable events (`chronicle/**/<seg>/events.jsonl`) | Mixed durable log written through `solstone_core_callosum::append_durable_event` by ingest, sense, transcribe, the supervisor, and the retention crate's raw-original deletion (`core/crates/solstone-core-retention/src/door.rs`, `release_raw`). Only the supervisor's rows copy bus events; the other writers append directly. |
| Index (SQLite, `indexer/*`, except `indexer/bundles/` and `indexer/bundle-parts/`) | `solstone-core-indexer-store` owns schema, connections, classifications and SQLite writes. Its `todo::drain` is the production writer, with explicit indexer maintenance verbs and the mobile index host as the only other entry points. That includes the calendar listing (`calendar.rs`), derived from stored calendar notes and rebuilt with the index. `solstone-core-indexer` computes discovery, edges, entity search and metadata. `solstone-core-indexer-query` is read-only. |
| Search work list (`indexer/todo/<sha256>.json`, `claimed/`, `indexer/drain.lock`) | `solstone-core-indexer-todo` owns atomic create-only hints; `solstone-core-indexer-store::todo` re-exports `enqueue_path(journal, path)` and `enqueue_token(journal, token)`. Every producer enqueues after saving or removing content; ingest enqueues each kept calendar note file, and a calendar import enqueues the calendar note files it writes or removes, for search alone. No producer waits for the writer lease. `todo::drain` serializes claims and retries, releasing the SQLite lease between batches. The supervisor checks for due hints every 30 seconds; daily thinking forces a bounded drain before its talents. A scheduled daily light scan catches missed hints. |
| Observer registry and sync history (`apps/observer/observers/*.json`, `apps/observer/observers/*/hist/*.jsonl`) | **No current writer — a real, known gap.** Confirmed by explicit tests in `solstone-core-ingest` and `solstone-core-doctor` that assert this directory does not exist after ingest/cleanup. Do not attribute this to whichever crate happens to be nearby; nothing currently writes a registry or history record here. |
| Import ingest/resolve staging (`imports/**`, excluding native body state and `imports/oura.json`) | `core/crates/solstone-core-import/src/{allocate.rs,folder_admit.rs,granola.rs,publish.rs,snapshot.rs,staging.rs,strava_names.rs,strava_refile.rs}`. `solstone-core-import-web` (web-triggered flow) and the CLI/local-sync path are orchestration callers; `solstone-core-import-sources` (format parsers) and `solstone-core-import-host` (ffmpeg adapters) feed data in without writing `imports/` paths directly. |
| Body import state (Oura's sign-in, its tokens and the owner's app secret, at `config/oura-sign-in.json` through the sign-in custody store, with its held renewal at `config/oura-sign-in.json.renewal`; the app's client id in `config/journal.json`; `imports/oura.json` as the token lock, `imports/.apple_health*`, `imports/.oura*`, `imports/.strava*`, per-import `body-touched.jsonl` and `body-progress.json`) | `solstone-core-import-host` (`body_segments`, `oura_fetch`, `oura_coverage`, `strava_convert`) and the Oura connect, disconnect and refresh in `solstone-core-import` (`oura_http` carries a sign-in still in `config/journal.json` or `config/oura-renewal.json` over to the store on first read). Old `imports/body-*` bundles, `imports/health-dedupe.sqlite` and `imports/_approvals/**` are kept and unwritten. |
| Audio archive claims and indexed run lookup (`imports/audio-archive-claims.sqlite`) | `core/crates/solstone-core-import/src/audio_archive/claims.rs` |
| Audio archive run record and staging (`imports/<id>/audio-archive.sqlite`, `imports/<id>/staged/**`, `imports/<id>/tiles/*.intent.json`) | `core/crates/solstone-core-import/src/audio_archive/{record.rs, publish.rs}`; the stage is consumed by complete-tile publication and is never rebuilt after that consumption. |
| Audio archive processing frontier (pending tile rows in `imports/audio-archive-claims.sqlite`, per-part processing facts in the run record) | `core/crates/solstone-core-import/src/audio_archive/{claims.rs,frontier.rs,record.rs}` |
| Audio archive segment publication (`chronicle/YYYYMMDD/<stream>/HHMMSS_LEN/placement.json` and that tile's archive raws) | `core/crates/solstone-core-import/src/audio_archive/publish.rs` |
| Operational-log/cache pruning and root task-log compaction — deletion/compaction only, across the dated allowlist | `core/crates/solstone-core-retention/src/logs.rs` (`CLASSES`: `chronicle_health_logs`, `talent_run_logs`, `talent_day_index`, `cogitate_history_cache`, `tokens`, `local_inference`, `awareness_logs`, `config_actions`, `facet_logs`, `incomplete_answers` (capped at 7 days by `max_days`), `pruning_runs`; `COMPACTABLE`: `root_task_log`, `retention_log`), consumed by `core/crates/solstone-core-retention-cli/`. **This table has no row for `apps/observer/observers/*/hist/`** — consistent with that path having no writer at all right now (nothing to prune), but a fact worth knowing before anyone restores a writer there: it will not be pruned until this class table is updated too. |
| Route repair coordination lock (`<prefix>/.solstone-route.lock/**`) | **External shell callers only** (the future installer) create and remove the directory and owner file. `core/crates/solstone-core/src/journal_route/coordination_lock.rs` owns validation and the on-disk format contract only; `journal_route::repair` never creates, acquires, or removes this path. |

If you're about to write to a domain from a module not in this table, stop and route through the owner. If your change means a row above is now wrong, fix the row in the same commit — don't leave the next reader to rediscover it the way this rebuild had to.

**Native `solstone call <app> <verb>` handlers keep the HTTP boundary.** Each
journal-data command is declared by an app-local native authority and reaches the
journal through the generated native HTTP client. The positive native-sol
inventory, coverage, architecture, and conformance gates enforce that boundary.
The `solstone call journal` group is a native HTTP surface declared under
`core/native-sol/think/tools/native/journal/`.

### L3 — Naming is a contract

Function and CLI-subcommand verbs signal read vs. write intent.

**Read verbs** (functions and CLI subcommands): `load_*`, `get_*`, `read_*`, `scan_*`, `list_*`, `show_*`, `find_*`, `match_*`, `resolve_*`, `query_*`, `lookup_*`, `status_*`, `check_*`, `validate_*`, `discover_*`, `format_*`, `render_*`, `extract_*`, `parse_*`, `view_*`, `inspect_*`, `info_*`, `describe_*`, `search_*`.

A read-verb function must not mutate on-disk state. No exceptions for caches. No exceptions for "create on miss."

If a function needs create-on-miss semantics, split it:

```rust
let entity = match load_entity(eid)? {
    Some(existing) => existing,
    None => create_entity(eid, /* ... */)?,
};
```

This makes the write visible at every call site.

**Write verbs** are the ones allowed to write — choose the right one: `save_`, `create_`, `add_`, `insert_`, `append_`, `attach_`, `delete_`, `remove_`, `update_`, `rename_`, `move_`, `promote_`, `merge_`, `seed_`, `consolidate_`, `bootstrap_`, `backfill_`, `dispatch_`, `record_`, `ingest_`, `import_`, `rebuild_`.

### L4 — CLI read-verbs are read-only

CLI subcommands with read verbs (list, show, status, get, search, find, check, validate, discover, inspect, info, describe, read, view) must not write to journal domain state under any flag combination. If a command needs a write path, split it into two commands — a read-verb reader and a write-verb writer.

### L5 — Write-verb defaults

CLI subcommands with write verbs default to safe.

- Preferred: no default mutation; an explicit `--commit` (or `--apply`) flag is required to perform the write.
- Acceptable alternative: `--dry-run` defaulting to `False` *only if* the subcommand name is unambiguously a write verb AND the command's primary user journey is the write (e.g., `solstone call entities create`).

"Bootstrap", "backfill", and "resolve-names" are not unambiguous — default them to dry-run.

### L6 — Indexers never mutate source data

An indexer's job is to build indexes from source-of-truth data. Indexers may not mutate the source data they read. Re-running `solstone journal indexer --rescan` on an unchanged journal must be a no-op for domain state.

### L7 — Importers only write to imports/

Importers write source material to `imports/` and the raw-content areas of `chronicle/`. They may not create or modify entities, facets, observations, or other cross-cutting state. If an importer needs to create an entity for deduplication, it calls a domain-owned `seed_entity()`-equivalent in `core/crates/solstone-core-entity/` that surfaces the write explicitly.

### L8 — Hooks have declared outputs

Talent hook stages declare every write they can perform, and the runtime enforces this **at compile time**, not by convention. `core/crates/solstone-core-talent-runtime/src/contract.rs` defines a closed `StageId` enum and a `CommitFn` type whose own doc comment states the design directly: "Closed, static hook-stage contract. The runtime is not a plugin host." Every possible write is a variant of the `WriteIntent` enum in `core/crates/solstone-core-talent-runtime/src/writers.rs` (`DayAccumulator`, `Story`, `DailySchedule`, `Participation`, `Schedule`, `EntityDetection`, `EntitiesReview`, and the rest); a write that isn't modeled as a `WriteIntent` variant cannot be committed, because there is no code path that would accept it. This is a stronger version of the old Python contract (frontmatter declared paths, a runtime hook validated them at runtime): the write surface is closed and enumerated in source, checked by the compiler, rather than declared in prose and checked after the fact.

### L9 — Event handlers are idempotent

Any function that handles a callosum event, a scheduled tick, or a supervisor-started automation is idempotent w.r.t. on-disk state. Append-only history records dedupe by a natural key (usually `(day, segment)` or `(day, segment, ts)`). Before adding a write to an event handler, ask: "what happens if this event fires twice?"

## 8. Coding invariants

The rules above govern *where* code lives. The rules below govern *how* code behaves. They exist because we got burned.

- **No backwards-compatibility shims.** Never add fallback aliases, re-exports for moved symbols, deprecated-parameter handling, or legacy support code. When renaming or removing something, update every in-repository usage directly. For journal data-format changes, update the owning writer; do not add a compatibility layer. One-time `journal maint` migrations are retired — new journals are clean installs.
- **Trust journal resolution.** `solstone-core-journal::resolve_journal_path` is the resolver. Application code, agent prompts, subprocess environments, and service files must not set `SOLSTONE_JOURNAL`. Use `solstone journal config journal <path>` to rewrite the wrapper path. See `docs/environment.md`.
- **SPDX header on every source file.** Rust files begin with:

  ```
  // SPDX-License-Identifier: AGPL-3.0-only
  // Copyright (c) 2026 sol pbc
  ```

  (`//` for JavaScript.) Markdown, text, and prompt files don't need it.
- **Fail loudly, not silently.** Raise specific errors with clear messages; log through `log`, not ad hoc printing — see `docs/LOGGING.md` for the output-vs-diagnostic test, level definitions, and why a binary needs its own logger installed before a `log::` call does anything. Validate inputs at module boundaries. A silent swallow in production costs days of forensics — an error at the boundary is free.
- **A release binary never reads its build checkout.** `env!("CARGO_MANIFEST_DIR")` is the path the binary was built in, which on a build host can be a shared temporary directory another account can write to. Outside tests and build tools, gate a runtime use behind `#[cfg(any(debug_assertions, test))]` and resolve shipped files from the installed location only.
- **Trust internal code.** Don't add defensive validation for things internal callers can't violate. Validate at system boundaries (user input, external APIs, imported files) — not between modules you control.
- **Declare the fix for work the journal sets aside.** A step that keeps failing is held in `health/work-retry` and comes back only when its input changes, the owner asks, or a release declares that reason fixed. A change that fixes such a failure adds a `DeclaredFix` for its reason code to `work_retry::DECLARED_FIXES` in the same change. Without one, the work it fixed stays set aside on every journal.
- **Keep `make ci` unit-only.** A new routine test checks code correctness or a contract (a wire format, a schema, a function's documented output). A test that starts a process, opens a socket, reads host state or waits on the wall clock goes behind its crate's `full-tests` feature, which `make ci-full` runs. The CI topology check refuses a direct process spawn or socket constructor in routine test code, but it cannot see one behind a helper, so the rule is yours to keep. Keep each routine test well under a second: use the smallest input that proves the property, build an expensive fixture once per process, and put a test that stages a real release artifact behind `full-tests`. Unit tests run in parallel threads of one process, so a test that uses process-wide state (a global logger, a static hook, an environment variable) keys it by something it owns or holds a lock every such test takes. Put a test that walks the whole repository in `make ci-full`, and prefer a visibility boundary the compiler enforces to a scan. Do not write a test that pins Makefile or CI text, or one that enforces copy, casing, punctuation, color or other design choices. Mechanics: §5 Rust test topology and `docs/testing.md`.

Generic software principles (DRY, KISS, YAGNI, single responsibility, small focused commits) apply; see `docs/coding-standards.md` for the full list.

### Journal window and setup strings

The Windows journal app keeps its native and WebView messages in
`i18n/windows-app`. Add each owner-facing message there and regenerate both
readers with `make windows-app-catalog`. Keep setup event names, command
arguments and journal responses in their existing contracts.

Use `i18n/catalog/source/en-US.ftl` for copy in `solstone-core-convey-shell`,
`solstone-core-archive-web`, `solstone-core-backup-web`, `solstone-core-facets-web`,
`solstone-core-health-web`, `solstone-core-home-web`, `solstone-core-import-web`,
`solstone-core-map-web`, `solstone-core-records-web`, `solstone-core-settings-web`,
`solstone-core-stats-web`, `solstone-core-support-web` and
`solstone-core-transcripts-web`.
This includes Entities window responses from `solstone-core-entities` and
`solstone-core-entity`, status copy from `solstone-core-system-health` and
`solstone-core-system`, Home window responses from `solstone-core-home`, and
Home and Map display copy from `solstone-core-location`. The same catalog
supplies the Describe category names shown in Settings and the live notices
from `solstone-core-describe`. It also supplies Thinking capability copy and
Home speech repair guidance and pairing refusals from `solstone-core-sol-link`. Setup uses the same
catalog for its native screen copy, events and HTTP responses. Read
`SOLSTONE_LOCALE` in the CLI process and use the request locale in HTTP
handlers. Keep protocol fields stable and render display fields for the caller.
Reference messages from workspace markup with `{{journal.window.…}}` markers.
For localized copy, use `JournalI18n.render` for JavaScript text,
`JournalI18n.renderHtml` for text inserted into HTML and
`JournalI18n.renderMarkup` for messages with inline DOM elements. Keep only
`legal` and `statutory` messages in source English with `{{!journal.window.…}}`,
`JournalI18n.renderEnglish`, `JournalI18n.renderEnglishHtml` or
`JournalI18n.renderEnglishMarkup`. Render `consent` and `payment` messages
through the normal localized path; their sidecars keep `auto_merge: false`. A
translation ships only after a model from a different family than the one that
drafted it has checked its meaning against the English, and sol pbc keeps a record
of that check.

Keep each sentence whole in one catalog message. Pass named arguments directly
and describe them in the message's sidecar. Use Fluent cardinal selectors for
[plural forms](core/crates/solstone-core-import-web/assets/workspace.html). Check that the noun, verb and pronouns agree when the count is one.
When two counts affect the wording, [pass both quantities](core/crates/solstone-core-home-web/assets/home.js) and select each form independently.
Keep punctuation and word order in the catalog. A render call
supplies the whole sentence without joining rendered messages, appending
literal fragments, or filling tokens afterward.

Give new messages stable IDs and sidecars in `i18n/catalog/meta/`. Follow the
[catalog compiler guide's steps for adding or editing a message](tools/i18n/README.md#adding-or-editing-a-message)
in order: `lock`, copy the source hash into the sidecar, then `history` for a
new message (`cargo run --locked --manifest-path tools/i18n/Cargo.toml -- <command> i18n/catalog`).
When you edit English prose, run `lock` without `--acknowledge` for any draft locale so existing draft translations stay marked stale until updated; production targets exclude draft locales and keep passing. Run
`make journal-window-catalog` and commit the generated resources.

Translators work from a sidecar's `description` and `context`. Write both from where and when the code shows that message, not from a neighboring message's sidecar. When a code change alters where or when a message shows, update both and check its existing translations, because editing those two fields doesn't mark them stale.

Use the window catalog for stored backup diagnostics and for notices about backup, agent access, device access and updates. Render the English text when writing a backup record or broadcasting a notice on Callosum. Keep the English detail in saved agent service and activity records for older readers. On the OAuth authorization page, render consent and status messages in the language of the request.

Use the window catalog for device ingest notices and for journal-written labels in calendar and Obsidian entries. Keep the source event and the note text as received. For a new Obsidian transcript, store its display receipt in the segment’s `talents/note_transcript.md.display`. Read older transcripts as written.

Use the window catalog for `missing.txt`, which says what’s missing from a folder taken out of a bundle. Keep the names and paths it lists untranslated.

Use the window catalog for labels the journal adds to a briefing, Pulse, a Story or a weekly reflection. Keep model text and quotations as received. For a clipped Markdown result, mark only the notice the writer appended. In Thinking, show localized Markdown in the document view and the saved content under “stored text.”

Keep the English error in a saved installer status so older journals can read it. When rendering setup errors, preserve details supplied by the operating system or an external installer.

Keep the saved text of location.md and body.md available to prompts and exports. When showing a day document to its owner, render the journal’s headings, counts and attributions from the window catalog if the display metadata matches the saved text. Preserve the words the owner, device or imported source supplied.

Keep the English evidence summary in saved merge suggestions generated from meeting photos. When Curation shows a suggestion from meeting photos, render the summary from the window catalog if the journal recorded its origin. Show evidence supplied by a person or a model as written.

Keep stored JSON, JSONL and Markdown in source English for older readers, search indexing and agents. For structured records and imported Markdown (`document_transcript.md`, `event_transcript.md`, `image_transcript.md`, `screenshot_transcript.md`, `note_transcript.md` and `imports/<id>/summary.md`), verify the matching `.display` receipt or source digest before translating only the writer-owned framing. Strip optional `display` metadata from HTTP responses after projection, and normalize request locales through `packaged_locale` before catalog lookups.

### Journal command-line strings

Put command-line help, progress and human-readable errors in
`i18n/cli/source/en-US.ftl`. Use the existing window message when the command
shows the same copy. When you rename an owner-visible noun, change it in both
`i18n/catalog/source/en-US.ftl` and `i18n/cli/source/en-US.ftl` in the same commit. Keep machine output stable, including JSON keys, codes
and values. Run `make journal-cli-catalog` after changing the CLI catalog.
It also updates the messages the Unix launcher prints when it cannot start the native command.

For command help, keep command names, flags, argument syntax, authority paths and operation IDs intact. Render descriptions and option labels for the terminal from the CLI catalog.

For native Sol commands, render terminal messages in the caller's language. Keep JSON responses and request bodies in their original form, including commands that return JSON by default. Preserve device labels, journal marks and server-provided details as received.

The journal host chooses the terminal language after it identifies the command and its option values. Keep service receipts, supervisor logs and machine output in their canonical form. For `journal check`, render the terminal report in the caller’s language. Keep the JSON report in English, including its diagnostic details.

For maintenance commands, render routine descriptions and terminal reports in the caller’s language. Keep schedule files, embedded receipts and speaker statistics in their original form.

Keep the English Markdown that Think and Describe write readable on its own. Store the message identities and argument ranges in the matching `.md.display` file. When reading it, check that it still matches the Markdown before translating only the marked messages.

Render `grab`, `top`, `schedule`, `importer`, local provider diagnostics, setup, clean uninstall and speaker-pool CLI output from the CLI catalog in the invoking terminal's language. Keep `--json` payloads, persisted state files and machine tokens in canonical English.

Converted crates: `solstone-core`, `solstone-core-about`, `solstone-core-backfill-cli`, `solstone-core-backup-cli`, `solstone-core-brain`, `solstone-core-brain-owner`, `solstone-core-check`, `solstone-core-cli`, `solstone-core-convey-shell`, `solstone-core-depict`, `solstone-core-describe`, `solstone-core-doctor`, `solstone-core-entity`, `solstone-core-facets`, `solstone-core-format`, `solstone-core-grab`, `solstone-core-import`, `solstone-core-import-host`, `solstone-core-import-sources`, `solstone-core-indexer`, `solstone-core-indexer-store`, `solstone-core-installation-identity`, `solstone-core-journal`, `solstone-core-journal-archive`, `solstone-core-journal-cli`, `solstone-core-journal-config`, `solstone-core-journal-io`, `solstone-core-journal-stats-cli`, `solstone-core-linked-share`, `solstone-core-local`, `solstone-core-maintenance`, `solstone-core-observe-audio`, `solstone-core-offload`, `solstone-core-reprocess-cli`, `solstone-core-retention`, `solstone-core-segment`, `solstone-core-segment-cli`, `solstone-core-sense`, `solstone-core-setup`, `solstone-core-skill-state`, `solstone-core-social-memory`, `solstone-core-sol`, `solstone-core-sol-client`, `solstone-core-sol-client-cli`, `solstone-core-sound-tags`, `solstone-core-speaker-id`, `solstone-core-speaker-resolve`, `solstone-core-speakers`, `solstone-core-streams-cli`, `solstone-core-system`, `solstone-core-system-health`, `solstone-core-talent-cli`, `solstone-core-talent-config`, `solstone-core-talent-runtime`, `solstone-core-think-cli`, `solstone-core-top`, `solstone-core-transcribe`, `solstone-core-transcripts-web`, `solstone-core-trash`, `solstone-core-update`, `solstone-core-user-skill`.

## 9. File headers, naming, dependencies

- **SPDX header** as above — mandatory on source code files.
- **Naming:** modules / functions / variables `snake_case`; types `PascalCase`; constants `UPPER_SNAKE_CASE`. Full table in `docs/coding-standards.md`.
- **Dependencies:** workspace crates inherit from `core/Cargo.toml`. `make install` is retired.

## 10. Commit hygiene

- Small, focused commits with descriptive messages.
- Validate each commit with focused checks appropriate to its diff. Use efficient `make ci` for routine validation. The full `make ci-full` gate belongs on the exact release tree, not on each landing.
- Run `git` commands directly — not `git -C` — you're already in the repo.
- Don't commit runtime artifacts written under `tests/fixtures/journal/` (`.gitignore` covers the known ones; verify with `git status` anyway).

## 11. Where to go deeper

Bare links don't motivate clicking. Each entry below says when you actually need the doc.

| Doc | When to read |
|-----|--------------|
| `docs/APPS.md` | **Required before adding or moving a Convey app** — native registry, `*-web` crates, journal `solstone/apps/` storage |
| `docs/THINK.md` | Understanding the think-layer pipeline (importers, indexer, segment/stream processing). § Talent schedule says which talents run when, what each feeds, and how to test one: start there when changing or evaluating a talent's behavior |
| `docs/CORTEX.md` | Modifying talent execution, cortex lifecycle, talent process management |
| `docs/GENERATE.md` | The `generate` contract — the record vocabulary for asking the model boundary for one completion, its two framings, and the invariants it guarantees. Read before writing anything that calls a model, or that consumes a completion's outcome. |
| `docs/SOURCE_PASSAGES.md` | Using or changing source passages: exact, bounded copies of an activity's source with offsets and hashes, the one-completion rule, and what a passage does not claim |
| `docs/STORY_INPUTS.md` | Work's raw/processed input routing, literal screen notes, provenance and bounded-context limits |
| `docs/CALLOSUM.md` | Adding a new tract/event, debugging message flow |
| `docs/CONVEY.md` | Framework-level web changes (as opposed to an individual app) |
| `docs/CONVEY-FRONTEND.md` | Binding client-side conventions for any Convey workspace, shell chrome, or shared client helper — static shell + per-app workspace architecture, the `/api/shell` contract |
| `docs/OBSERVE.md` | Capture-side work: new modalities, transcription, sensing |
| `docs/SOLCLI.md` | Adding a new `solstone <cmd>` or `solstone call <app> <verb>` |
| `docs/PORTING.md` | Rust workspace rules: edition, iOS cross-build, native-dep proof, the per-target evidence matrix |
| `docs/conversion/README.md` | The architectural map (plates, strands, cables) underlying the Rust workspace — read for "why is it shaped this way," not "how do I port X" (there's nothing left to port) |
| `docs/PROMPT_TEMPLATES.md` | Modifying talent prompt format or frontmatter |
| `docs/PROVIDERS.md` | The provider architecture: one active-brain resolver, four dispatch lanes (three cloud vendors plus local, where local also covers arbitrary OpenAI-compatible endpoints and confidential processing), and honest no-fallback failure semantics |
| `docs/testing.md` | Test structure, fixtures, debugging test isolation |
| `docs/environment.md` | Journal path resolution, managed-wrapper behavior, service install details, and `SOLSTONE_JOURNAL` rules |
| `docs/release-evidence-contract.md` | **Required before changing release publication or its evidence**: `solstone-distribution publish`, the pinned transparency tools, the v2 origin release registry, and the per-release origin pins |
| `docs/journal-format-contract-maintenance.md` | Changing a committed journal at-rest format (observer ingest envelopes, `stream.json`, `audio.jsonl`, `screen.jsonl`) — schema floor vs producer-local requirements, and which relaxations are safe |
| `docs/JOURNAL_FILESYSTEM_CONTRACT.md` | The shared vocabulary for a journal root, its identity, entry kinds, and refusals — not a generic VFS |
| `docs/coding-standards.md` | Full naming conventions, dep-management details — reference for everything not promoted into this file |
| `docs/project-structure.md` | Canonical directory layout; resolving "where does this file go" debates |
| `docs/LOGGING.md` | Choosing between `println!`/`eprintln!` and `log::`, picking a level, or adding a new diagnostic — the output-vs-diagnostic test, level definitions, and why a binary needs its own logger installed before a `log::` call site does anything |
| `docs/DOCTOR.md` | Diagnostics and debugging a running system |
| `docs/SCREEN_CATEGORIES.md` | Screen-understanding classifier taxonomy (observe side) |
| `docs/VENDOR.md` | Vendor-level integrations |
| `docs/design/` | Per-subsystem design docs |
| `docs/JOURNAL.md` | **Breadcrumb only** — redirects to `core/payload/solstone/talent/journal/SKILL.md`, the progressive-disclosure journal-layout reference |
| `core/payload/solstone/talent/journal/SKILL.md` | Journal layout, vocabulary, and `solstone call journal` CLI for an agent working in a journal |
| `core/payload/solstone/talent/journal/references/cli.md` | Full `solstone call journal` reference for journal data operations |

The checkout's dev journal carries `journal/AGENTS.md`, a short orientation for an agent working inside a journal directory.

`docs/BACKLOG.md` and `docs/ROADMAP.md` are not the product SOT.

## 12. What this file is NOT

- **Not a talent execution guide.** Use `docs/GENERATE.md`, `docs/CORTEX.md` and `docs/THINK.md` for completion, preparation, hooks and publication.
- **Not the journal-layout reference.** `core/payload/solstone/talent/journal/SKILL.md` and its references describe the journal layout and command surface for an agent working there.
- **Not an operations manual.** For debugging a live system see `docs/DOCTOR.md`; for setup and service lifecycle, see [INSTALL.md](INSTALL.md) (owner install), [CONTRIBUTING.md](CONTRIBUTING.md) (developer install), `solstone journal setup`, and `solstone journal service`.
