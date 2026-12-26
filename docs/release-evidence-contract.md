# Release Evidence

Scope: what this repository uses to publish a journal release and to record
the evidence for it. Read this before changing `solstone-distribution publish`,
the transparency tool pin, the v2 origin release registry, or the per-release
origin pins.

## Publishing a release set

`solstone-distribution publish`
(`core/crates/solstone-core-distribution/src/publish.rs`) copies a built release
set into one lane: `release`, `staging` or `dev`. Before it writes anything it
verifies the manifest signature and validates every member of the release set
against the manifest. It refuses a set whose product is not `solstone-journal`
or that has no `solstone-journal-<version>-<target>.release` member.

In `release` and `staging`, an object that is already published is left as it
is; only `dev` overwrites. The lane's `latest` file names a version and never
moves to an older one.

## Transparency

Release records live on the shared transparency rail,
[solpbc/solstone-transparency](https://github.com/solpbc/solstone-transparency),
at `software/journal/<version>/release-record.json`. This repository runs that
rail's tools only at a pinned revision.
`core/distribution/solstone-transparency-pin.json` names the repository commit
and the SHA-256 of each executable, and
`core/crates/solstone-core-distribution/src/transparency.rs` checks both before
it runs anything.

- `solstone-distribution journal-artifacts --transparency-repo DIR -- ARGS...`
  runs the pinned `journal-artifacts` adapter with `ARGS`.
- `solstone-distribution register-v2-origin --transparency-repo DIR --root FILE
  --version VERSION --store FILE --apply` runs the pinned `verify-release`
  against the published record. Only when it verifies does the command record
  the version, the record's path and its SHA-256 in
  `core/crates/solstone-core-origin/v2-release-registry.json`.

`core/crates/solstone-core-origin/src/v2_registry.rs` reads that registry and
refuses an unknown schema, an unsafe version, a malformed digest or a repeated
version.

### Public OAuth client IDs

The command `solstone-distribution produce` clears inherited OAuth settings
before running Cargo. To configure a target, append `--build-inputs FILE`
with an absolute path to a JSON object smaller than 1 MiB. The release path
currently accepts only Microsoft's public client ID (`SOLSTONE_MICROSOFT_CLIENT_ID`,
required when `--build-inputs` is supplied) and the optional boolean switch
`SOLSTONE_MICROSOFT_SIGN_IN_OFFERED` (defaults to `false`). Google OAuth keys
(`SOLSTONE_GMAIL_CLIENT_ID`, `SOLSTONE_GMAIL_CLIENT_SECRET`,
`SOLSTONE_GMAIL_SIGN_IN_OFFERED`), empty objects, unknown keys, and secrets are
refused without echoing values. Use 1 to 256 printable ASCII characters without
spaces. Never put secrets in this file. On every product build (configured and
unconfigured), the producer checks Cargo's email compiler dependencies for the
exact Microsoft ID and offer-switch state (with zero Google variables set) and
checks for any configured ID in the built executable.

Keep `solstone-journal-<version>-<target>.build-inputs.json` beside the
components file in the evidence directory. On Windows,
`windows-component-evidence` reads the public IDs from the verified payload's
Cargo receipt. Each sidecar contains `product`, `version`, `target` and
`build_inputs`, an array of `{name, value}` rows sorted by name, empty if
no IDs were supplied. Offer switches never appear in `.build-inputs.json` or
`cargo-evidence.json`. Keep sidecars out of the release set and origin uploads.

Pass one `--build-inputs FILE` per manifest to the pinned adapter. If any
target embeds an ID, also pass `--declared-build-inputs FILE` with the
publisher's independent JSON array of `{target, name, value}` rows sorted by
target and name. The adapter requires an exact match. With no IDs, it omits
`build_inputs` from the signed predicate.

## Origin pins

`core/crates/solstone-core-origin/pins/v<version>.json` lists, for one release,
each origin artifact it depends on: the origin key, its SHA-256, and the unit it
belongs to. The crate's build script (`core/crates/solstone-core-origin/build.rs`)
discovers every `v<major>.<minor>.<patch>.json` file under `pins/` at compile
time and embeds its contents into the crate, so runtime checks do not depend on
the `pins/` directory being present on disk. The retention guard (`guard.rs`)
refuses by default to prune an origin artifact that a supported release still
pins. Its one explicit exception permits the operator-approved removal of the
`sol.1` Linux x86_64 nvattest archive pinned only by pre-v2 releases. Other
historical pins remain protected, including the `sol.2` macOS artifact pinned
by pre-v2 releases.

A test (`snapshot_files_and_transparency_log_are_bijective` in
`core/crates/solstone-core-origin/src/tests.rs`) requires the pinned versions to
equal the release inventory: the versions in `transparency-head-log.jsonl` plus
the versions in the v2 origin release registry. This inventory remains complete
when a specific retention decision narrows support for one artifact. Independent
ownership expectations for tracked origin keys live in
`core/crates/solstone-core-origin/pin-owner-expectations.json`, which separates
released owners from `HEAD`. A new release adds its pin file and registry entry
together, and updates `pin-owner-expectations.json` only when the release pins a
tracked key; no Rust source files change during routine admission.

## Related

- `AGENTS.md` § Release and transparency
- `docs/journal-format-contract-maintenance.md`: the sibling discipline for
  journal at-rest formats
