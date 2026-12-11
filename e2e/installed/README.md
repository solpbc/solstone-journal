# Installed-Candidate End-to-End Suite

This directory holds the standing installed-candidate end-to-end checks for
`solstone-journal` distribution artifacts (Linux and Windows). Running these
checks when packaging, distribution, locale, update, CLI, or daemon-lifecycle
changes land catches artifact-level regressions early instead of waiting for a
release build.

## Checks

- **`package-integrity`** — Validates the platform distribution manifest
  (`solstone-journal-*-<target>.manifest.json`), SHA-256 parity for every listed
  artifact and `.sha256` sidecar, in-stream archive hygiene (rejecting absolute
  paths, `..` traversal, hardlinks, device/FIFO nodes, and escaping symlinks),
  and optional `.deb` metadata when `dpkg-deb` is available.
- **`update-boundary`** — Validates `packaging/keys/solstone-journal-release.pub`
  (minisign Ed25519 format), `.release` metadata parity and commit binding on
  Linux, default `ORIGIN_HOST=updates.solstone.app` on `-install.sh` without
  build-host path leaks, and Windows installer/package version parity.
- **`locale-withholding`** — Reads `tools/i18n/locales.json` dynamically (no
  hardcoded locale lists), verifies exact route parity for embedded
  `/static/journal-catalog/<tag>.js` entries inside `bin/solstone-core` /
  `lib/app/bin/solstone-core.exe` (positive control for `en-US` and every
  released ordinary locale; zero withheld, pseudo, or test locale routes),
  checks Linux `bin/solstone` launcher language tags, and checks Windows
  `lib/app/bin/journal-app.exe` strings when present.
- **`cli-surface`** — When host-runnable binaries are provided
  (`--installed-bin-dir` or Linux `--extract-live`), exercises `solstone --version`,
  `solstone --help`, `solstone-core --version`, `solstone-core doctor --help`,
  and `solstone-core supervisor --help` in an isolated temporary `HOME` and
  `SOLSTONE_JOURNAL`.
- **`daemon-health`** — Allocates two distinct ephemeral loopback ports
  (unconditionally refusing ports `5015` and `7657`), launches `solstone-core
  supervisor` with `--direct-port`, `--no-spl`, `--no-daily`, `--no-cortex`,
  and `--no-schedule` against a fresh synthetic journal directory, verifies
  loopback HTTP readiness and live `/static/journal-catalog/en-US.js` (200)
  versus a withheld locale probe (404), and tears down cleanly.
- **`upgrade-safety`** — Compares `--served-dist-dir` predecessor manifest
  version against candidate version (rejecting downgrades) and, when live
  binaries are available, runs a two-cycle start/stop/restart check on the same
  synthetic journal directory.

## Suites

- `--suite smoke` (default): `package-integrity`, `update-boundary` (plus
  `cli-surface` and `daemon-health` when `--installed-bin-dir` or
  `--extract-live` is set).
- `--suite diff --changed-since <ref>`: `smoke` plus any checks triggered by
  paths changed since `<ref>`.
- `--suite full`: all six checks.
- `--plan`: prints the JSON execution plan without touching artifacts.

## Usage

Offline self-contained unit tests (no built artifacts or Docker required):

```sh
make check-installed-e2e-unit
```

Running against built distribution artifacts:

```sh
SOLSTONE_DIST_DIR=/path/to/dist \
INSTALLED_E2E_RECEIPT_DIR=/var/tmp/installed-e2e-receipt \
make check-installed-e2e
```

Optional overrides: `INSTALLED_E2E_PLATFORM=linux|windows`,
`INSTALLED_E2E_TARGET=linux-x86_64|linux-aarch64|windows-x86_64|windows-aarch64`,
`INSTALLED_E2E_SUITE=smoke|full|diff`, and `INSTALLED_E2E_ARGS="--extract-live"`.
