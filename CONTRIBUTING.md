# Contributing to solstone

Thank you for your interest in contributing to solstone. This guide covers developing on solstone from a source checkout. If you just want to run the software, see [INSTALL.md](INSTALL.md).

## Prerequisites

The journal itself is Rust; building and running it needs no Python and no package manager of its own. The repo's own hygiene scripts under `scripts/` still use Python via `uv`, which the Make targets that need it provision on demand. `make preflight` checks the build tools among the items below and says how to fix what's missing.

Required everywhere:

- a Rust toolchain via [rustup](https://rustup.rs) (the pinned version installs itself from `rust-toolchain.toml`)
- Python 3.12 or later and [uv](https://docs.astral.sh/uv/), for the repo's hygiene scripts under `scripts/`
- Git, curl, `make` and a C compiler
- ripgrep (`rg`)
- Node.js, which `make ci` uses to check the journal app's scripts
- ffmpeg for audio processing
- minisign 0.12 exactly

Linux is the primary development platform. macOS is supported. Source-checkout installs on Apple Silicon need Xcode command line tools to build the CoreML parakeet helper. Owner-facing installs are the relocatable tree in [INSTALL.md](INSTALL.md), not a pip/uv/pipx package.

`make ci` on Linux also needs bubblewrap.

Linux source builds additionally require Clang development headers. Linux/x86_64
also requires NASM; omit `nasm` from the commands below on Linux/aarch64.
Install the exact minisign 0.12 binary from the
[upstream 0.12 release](https://github.com/jedisct1/minisign/releases/tag/0.12)
rather than relying on an unpinned distro package, then confirm `minisign -v`
prints `minisign 0.12`.

Fedora/RHEL:

```bash
sudo dnf install make gcc gcc-c++ curl bubblewrap nodejs python3 git ripgrep ffmpeg nasm libgomp pipewire gstreamer1-plugins-base pipewire-gstreamer pulseaudio-utils  # omit nasm on aarch64
curl -LsSf https://astral.sh/uv/install.sh | sh
```

Ubuntu/Debian:

```bash
sudo apt install build-essential curl bubblewrap nodejs python3 git ripgrep ffmpeg nasm libgomp1 pipewire gstreamer1.0-tools gstreamer1.0-pipewire pulseaudio-utils  # omit nasm on aarch64
curl -LsSf https://astral.sh/uv/install.sh | sh
```

Arch:

```bash
sudo pacman -S base-devel curl bubblewrap nodejs python git ripgrep ffmpeg nasm clang libgomp pipewire gstreamer gst-plugin-pipewire libpulse  # omit nasm on aarch64
curl -LsSf https://astral.sh/uv/install.sh | sh
```

macOS:

```bash
xcode-select --install
brew install node python git ripgrep ffmpeg uv
```

Then, from the checkout, run `make preflight` to check the build tools before your first build.

## Source-checkout development

`make install` is retired and exits with an error. The journal itself is Rust and has no Python environment; develop in the checkout with Cargo, via the Makefile targets in [AGENTS.md](AGENTS.md). The remaining `scripts/` hygiene tooling still uses `uv`, and the targets that need it build that environment on demand.

```bash
git clone https://github.com/solpbc/solstone-journal.git
cd solstone-journal
make preflight
make ci-full-prep-cargo    # after cloning or a dependency change: make test and make ci build offline
make test
make ci
```

To try a change against test data, run `make dev`. To run a real journal from this checkout, run `make build build-sandbox-processing`, then `core/target/debug/solstone-core-sol journal setup`: it writes the `solstone` wrapper into `~/.local/bin` pointing at this build, then behaves like setup on an installed tree ([README.md § Building from source](README.md#building-from-source)). Installing from the distribution tree instead, as described in [INSTALL.md](INSTALL.md), gives you a release build rather than your checkout's code. Either way, `solstone journal setup` configures the journal path, installs local transcription models, installs the agent skills, and starts the background service.

Provider keys are configured in the web interface under settings → API keys, as described in [INSTALL.md](INSTALL.md).

### Seeding a dev/test journal from public media

If you want a journal seeded with public-domain audio and screen media instead of your own journal material — useful for contributors who shouldn't be exposed to a maintainer's personal journal, integration-test scenarios, or a clean dev environment — see [docs/FIELD_JOURNAL.md](docs/FIELD_JOURNAL.md). The `setup_field_journal.sh` script at the repo root populates the checkout's dev journal at `journal/chronicle/` from a local clone of [solpbc/field_journal](https://github.com/solpbc/field_journal). It is opt-in and deliberately not part of `solstone journal setup`.

## Repo layout

Start with [AGENTS.md](AGENTS.md) or [CLAUDE.md](CLAUDE.md) for the developer-facing repo map, layer hygiene rules, make targets, and coding invariants. Most implementation work lives in `core/crates/`, `core/payload/solstone/talent/`, and `core/native-sol/`.

For app work, read [docs/APPS.md](docs/APPS.md) before changing convey-shell or a `*-web` crate. For provider work, read [docs/PROVIDERS.md](docs/PROVIDERS.md). For journal layout, use `core/payload/solstone/talent/journal/SKILL.md`.

## Running the test suite

Use the Makefile targets. The high-signal commands are:

```bash
make test
make ci
make ci-full              # full operator final-tree gate
```

`make test` runs the selected Rust library/binary unit harnesses and prints its
source-derived omission boundary. The [Makefile](Makefile) is authoritative:
`make ci` is the efficient routine gate with formatting,
topology validation, library/binary Clippy, and
library/binary unit tests. It does not run Cargo integration-test
targets or heavyweight native, platform, and policy legs. An operator runs the
selectable, registry-driven `make ci-full` gate on the exact final-tree SHA
after `make ci-full-prep`.

⚠ **There is no Python test suite.** It was removed with the Python reference tree, along with the `make test-*` targets that drove it. Run focused Rust tests directly. In the four behavior-classified packages, a default-feature `--lib`/`--bins` selection contains only routine same-crate evidence; run the matching classified full-test and full-Clippy Make targets for broader `full-tests` same-crate evidence. For example:

```bash
cargo test --manifest-path core/Cargo.toml -p solstone-core-facets --lib
make check-rust-classified-full-tests-facets
make check-rust-classified-full-clippy-facets
```

⚠ **`make verify-api` and `make verify-schemathesis` are also gone**, because each drove
a deleted Python file, so nothing checks API baselines automatically today. For
user-visible web changes, review the live UI:

```bash
make dev           # run the journal on test data (Ctrl-C to stop)
```

See [AGENTS.md](AGENTS.md) for the full Makefile command table and [docs/testing.md](docs/testing.md) for test isolation details.

## Developing on AI features

### macOS Apple Silicon: CoreML-accelerated parakeet

Packaged installs of solstone on Apple Silicon Macs running macOS 15 or newer ship the CoreML transcription helper as a pre-built, signed, and notarized binary. No build step is required for owners using a packaged install.

Source-checkout installs build the helper locally so you can iterate on the Swift source:

```bash
make parakeet-helper
```

The built binary lives at:

```text
core/crates/solstone-core-transcribe/parakeet-helper/.build/release/parakeet-helper
```

If you change the helper source, rebuild it before testing the CoreML parakeet path. The runtime resolver prefers a `_bin/parakeet-helper` next to the package (a locally staged signed copy) over `.build/release/`. Installed trees look next to the running `solstone-core` binary, then `bin/parakeet-helper` and `lib/parakeet-helper/parakeet-helper`. Override with `SOLSTONE_PARAKEET_HELPER`.

### Skills and talents

Talent prompts live under `core/payload/solstone/talent/<name>.md`; apps may add app-specific talent files under `core/payload/solstone/apps/<app>/talent/`. Talent frontmatter declares type, schedule, provider/model behavior, hooks, priority, and output expectations. Which talents run when, and what each one feeds: [`docs/THINK.md`](docs/THINK.md) § Talent schedule.

The installed project skills are the two router skills under `core/payload/solstone/talent/solstone/` and `core/payload/solstone/talent/journal/`. App command fragments under `core/payload/solstone/apps/<app>/talent/<app>/SKILL.md` carry extra guidance, but are not installed as top-level skills. The router skills use live CLI help for command lists.

After changing a router skill, run:

```bash
make skills
```

That target refreshes the `solstone` + `journal` router skill symlinks inside the journal. Update the router's short app map when adding an app that agents should use; `solstone call <app> --help` is the current command reference.

## Migrating from a source install to a tree install

A tree install puts `solstone` and `journal` on PATH directly. See [INSTALL.md](INSTALL.md). It does not use a source-checkout wrapper.

`make uninstall` is disabled by design. To migrate cleanly from a source checkout to a tree install, remove user-runtime artifacts explicitly:

```bash
solstone journal service uninstall
solstone skills uninstall
```

Then install the tree from [INSTALL.md](INSTALL.md) and run `solstone journal setup`.

Your journal is preserved at `~/journal`; solstone does not remove it during install or uninstall. Do not add backwards-compatibility shims for the old source-checkout layout. This migration is a clean break.

## License of Contributions

By contributing to this repository, you agree that your contributions are
licensed under the GNU Affero General Public License v3.0 (AGPL-3.0-only),
the same license as the project.

You represent that you have the right to submit the contribution and that it
does not include proprietary, confidential, or third-party code that is
incompatible with the AGPL.

## Developer Certificate of Origin (DCO)

All contributions must be signed off using:

    git commit -s

This certifies compliance with the Developer Certificate of Origin (DCO).
