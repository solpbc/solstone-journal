# catalog and source tools

These standalone build tools prepare localization resources and review source literals. They are outside the application Cargo workspace and install payload. The fixtures are synthetic; the tools do not declare application language support. [Dependency notices](licenses/NOTICES.md).

## catalog compiler

Prepare the compiler's pinned Cargo dependencies during an explicit setup step. Build and run it offline afterward:

```sh
cargo fetch --manifest-path tools/i18n/Cargo.toml --locked
cargo build --manifest-path tools/i18n/Cargo.toml --locked --offline
cargo test --manifest-path tools/i18n/Cargo.toml --locked --offline
cargo clippy --manifest-path tools/i18n/Cargo.toml --locked --offline --all-targets -- -D warnings
cargo fmt --manifest-path tools/i18n/Cargo.toml --check
tools/i18n/target/debug/i18n-catalog compile tools/i18n/fixtures/synth --channel production
tools/i18n/target/debug/i18n-catalog coverage tools/i18n/fixtures/synth --channel production
```

Each catalog contains `catalog.json`, `source/<source_locale>.ftl`, `meta/<dotted-id>.json`, `translations/<locale>.ftl` (or sharded files under `translations/<locale>/*.ftl`, never both for one locale), `history.json` and `source-lock.json`. The [synthetic catalog](fixtures/synth) is an executable example. [Sidecar schema](schema/metadata.v1.json), [IR schema](schema/ir.v1.json) and compiler admission checks define the format together.

Author message identities as stable dotted IDs. These are compiler input: stock Fluent readers cannot read them directly. Runtime resource keys are the persisted `m` prefix followed by the lowercase UTF-8 hex encoding of the identity. Keep history in version control; retired identities remain tombstones. Argument contracts, namespace owners and protected-token values cannot change under an existing identity. Create a new identity for those changes.

The portable profile admits plain text, named typed arguments, one top-level cardinal select, or an enum select with an explicit default. Rust and JavaScript bundles also support inline cardinal selects within the branches of a top-level cardinal select. Declare each independent quantity as a cardinal argument and give each inline select an `other` default. Functions, terms, message references and rich markup refuse admission. Scalar contracts distinguish strings, booleans, integers and cardinal quantities. Integers stay within JavaScript's exact-integer range; cardinal quantities also stay within signed 32-bit range. Numeric style is explicit. `max_length` is a layout hint.

Put commands, flags, accepted input, URLs, mark words and meaningful whitespace in `protected_slots`. Refer to them with the same named-variable syntax as arguments, but keep their names disjoint from runtime argument names. The compiler injects their exact sidecar bytes; callers cannot supply them. Translations preserve each branch's slot multiplicity and may reorder slots. Pseudolocalization changes prose while preserving these slots and runtime argument identities.

Every sidecar names its logical `surfaces` and compiled `bundles` separately. Coverage checks required message × locale × bundle cells, plus branch and slot populations. The source locale uses canonical source directly. Test locales require an explicit current translation for every cell. Draft and ordinary `release` locales fall back to `source/<source_locale>.ftl` for absent cells (including absent `legal` and `statutory` entries), and English fallback never satisfies their coverage.

A `draft` locale (such as `es-419`, `de`, `it` or `te`, development released and production withheld) is excluded from production output. Cells with no translation stay absent from `translations/<locale>` rather than copying English under another locale tag: `legal` and `statutory` entries refuse any draft translation without a matching approval, and absent cells in draft or ordinary `release` locales fall back to `source/<source_locale>.ftl` when lowering targets. On `--channel production`, stale or unacknowledged non-`legal`/`statutory` translations in ordinary `release` locales also fall back silently to current source English without clearing staleness in `source-lock.json`; present `legal` and `statutory` entries always fail closed if invalid, stale, or unacknowledged, and supplied `approval` revisions fail closed when mismatched for eligible locales. `emit` and `coverage` report only present current translations.

The [locale registry](locales.json) is compiled into this tool. It owns namespaces (by exact match or root prefix), bundle locale membership, locale purpose, tier and channel state. Production excludes draft, test and pseudo locales even when a contradictory release flag says released. A consuming repository pins the reviewed compiler source and registry bytes together; adding its real namespaces, bundles or supported languages is an explicit integration change.

For a new catalog, bootstrap history explicitly with `history: false` in `catalog.json`, run `history <catalog>`, then set `history: true`. Compiled output requires history; a catalog claiming existing history cannot recreate a missing registry. Use `retire <catalog> --id <id> [--replacement <id>]` to keep a permanent retirement record.

After changing source prose, run `lock <catalog>`. Copy each changed message's compiler-produced `source` hash from `source-lock.json` into its sidecar `source_revision`; do not hash FTL text yourself. **Do not run `--acknowledge` for a locale whose translation you have not updated:** leaving its prior acknowledgment untouched is how `source-lock.json` marks the edited message stale until a translator updates it. Use `status` or strict `--channel development` (without `--fallback-stale`) to gate staleness; production builds render current source English for stale non-`legal`/`statutory` rows in ordinary `release` locales, and fail closed on stale present `legal`/`statutory` rows or mismatched approvals.

### adding or editing a message

Run these in order. Each step reads the previous step's output.

1. Edit `source/<source_locale>.ftl`. A message ID is dotted, starts with the catalog's namespace, and each part is a lowercase letter followed by lowercase letters or digits: no `_` or `-` (`invalid-id-syntax`).
2. For a new message, add `meta/<id>.json`. Set `source_revision` to 64 zeros for now: an empty or non-hex value fails every command that reads the sidecar with `hash-syntax`.
3. Run `lock <catalog>` (without `--acknowledge` for a locale whose translation you have not updated; see above).
4. Copy the message's `source` hash from `source-lock.json` into the sidecar's `source_revision`. Until it matches, builds fail with `source-revision-mismatch`.
5. For a new message, run `history <catalog>` to register its identity. An edit to existing prose skips this step.
6. Regenerate the consuming repository's target resources and commit them with the catalog.

The compiler finds its vendored Fluent runtime through the source path it was built from. Build it on the host where you run it: a binary copied from another host fails the `esm` and `classic` targets with `io-error`.

When landing or updating a translation slice, pass `--ids-file <path>` (or repeatable `--id <id>`) to `lock <catalog> --acknowledge <locale>` so only the messages you translated are acknowledged and unrelated stale entries remain stale. Use `status <catalog> --locale <tag> [--ids-file <path>] [--json]` to inspect fresh, stale, missing and restricted cells. Development target builds accept `--fallback-stale` (refused on `--channel production`) to substitute English for stale non-`legal`/`statutory` cells in draft and ordinary `release` locales without clearing their staleness in `source-lock.json`. [`land_drafts.py`](land_drafts.py) wraps manifest verification, sharded writes, scoped acknowledgment and git push retries for concurrent draft updates; test it with `I18N_COMPILER=tools/i18n/target/debug/i18n-catalog python3 -m unittest discover -s tools/i18n -p "test_land_drafts.py"`. Withdraw obsolete content approvals; a supplied approval binds its exact locale, source revision and translation revision. Payment, legal, statutory and consent entries reject `auto_merge: true`.

`emit <catalog> --channel <channel> --out <file>` writes deterministic validated IR. `pseudo <catalog> --out <absent-directory>` creates en-XA/ar-XB authoring catalogs and reports their coverage denominator. These catalogs go through the compiler before any runtime reader.

`export <catalog> --out <absent-directory>` creates a shared catalog bundle with a deterministic `import-lock.json`. `import <bundle> --dest <absent-directory>` verifies the exact manifest and member digests before publishing a staged tree and retaining the lock. Commit the imported bytes and lock with the consuming repository's source pin. Import verifies transport integrity; run normal catalog compilation afterward to validate semantics and current coverage. Local build and CI routes need no network or localization service. The tools use Rust and Swift, so a consuming repository need not introduce Python.

## target resources

Use `targets` to lower a validated catalog. Repeat `--target` to request more than one format:

```sh
tools/i18n/target/debug/i18n-catalog targets tools/i18n/fixtures/runtime-contract \
  --channel production --target rust --target esm --target apple --target android --target gettext \
  --out /var/tmp/i18n-target-resources
```

The target names are `rust`, `esm`, `classic`, `apple`, `android`, `webextension` and `gettext`. Each output cell follows the registry's bundle and locale membership. Test locales fail before publication on missing or stale translations; draft and ordinary `release` locales fall back to current source English for absent cells and for stale non-`legal`/`statutory` cells (on `--channel production`, or `--channel development --fallback-stale`). Invalid present translations and stale present `legal`/`statutory` translations always fail before publication. An unsupported target contract produces an error; it does not fall back to a different locale, numeric style or argument type. All requested targets are staged together. A target refusal preserves the previous output tree; successful regeneration replaces it, removing locales excluded by the new channel selection. Use an absent destination or a directory previously produced by this command.

Canonical FTL remains compiler input. Use the emitted resource keys and adapters at runtime. Enum variants share the parent semantic identity and use its declared default for an unmatched string value. A missing argument or a value of the wrong scalar type remains an error.

Rust output includes `MessageId`, typed scalar values, and `render`/`render_dotted` entry points. The ESM API exports `render`, `integer` and `cardinal`; pass named argument pairs, preserving the declared scalar types. Strings and booleans keep their ordinary JavaScript types. Displayed runtime arguments retain interpolation isolation. Protected payloads remain literal data.

The `classic` target emits a self-contained `classic/<bundle>/api.js` and its Fluent license. Load it as a classic script before its callers, including through `importScripts` or an ordered background script list. It exposes `globalThis.SolstoneI18nBundles[<bundle>]` with the same `render`, `integer` and `cardinal` functions as ESM, plus `messageIds`. The pinned Fluent modules retain separate scopes; no module loader, eval, dynamic import, fetch or npm runtime is required. Both JavaScript targets accept a fourth render argument, `{ useIsolating: false }`, for an explicit byte-preserving source-language adoption. Isolation defaults to true; the bundle cache separates the two settings. Keep isolation enabled for future right-to-left language callers.

WebExtension resources are for explicitly eligible static manifest messages. Dynamic UI messages use the Fluent runtime. The ESM output includes its pinned local runtime and license; serve those files with the generated module, without a CDN or bundler.

Native resource compilation and runtime rendering are separate checks. Compile xcstrings with Xcode, link Android resources with AAPT2 and the platform jar, and check PO files with GNU gettext. Then run the emitted call contract in the adopting target and compare arguments, selected branches, protected tokens and meaningful whitespace. A parser written alongside the generator does not replace its platform reader.

The output's `cases.json` supplies synthetic inputs and a structured `call_contract` with the selected resource key and ordered native argument types. `own_reader_call` is an internal parser description, not executable platform code. `logical_expected` records scalar text; `expected` is null when native number formatting or ESM rendering still needs an independent golden. Its platform-reader status remains pending until that reader runs. Preserve the native call's argument order and display types, including the original numeric plural quantity and any separate display string. Literal percent signs are escaped for one native formatting pass, including messages with no runtime arguments.

Rust and gettext refuse locale-formatted numbers. ESM uses native Intl; Apple uses Foundation; Android supplies an ICU number-format helper.

Each registry locale's `cardinal` names a plural family from [`src/plural.rs`](src/plural.rs): `en`, `ar`, `other`, `one-zero`, `one-many`, `one-zero-many`, `east-slavic`, `pl`, `cs`, `ro`, `he` or `fil`. One rule table selects the category for the Rust and ESM readers and writes the gettext header, so no reader depends on the plural data its host or the pinned Rust crate carries. Apple and Android select with their own platform rules.

An ordinary locale must declare a family its language is listed for, so a language can't borrow a family that compiles and selects the wrong form. `fixtures/plural-goldens/cldr.json` holds each listed language to a CLDR reader's categories; [`generate.mjs`](fixtures/plural-goldens/generate.mjs) writes it. Adding a language is a table row, a golden and a registry row. Private-use tags may declare any family. Vietnamese stays on `other`, its rule through CLDR 48, though CLDR 49 moves 0 and 1 to `one`: a platform on that rule finds no `one` in the message and shows `other`.

A translation writes every category its locale's family can select, plus the required `other` default: a missing one would fall to the default and read wrong. It doesn't carry a source category its family can't select, and a branch its family can't select refuses: the sentence would never show. An exact-number branch such as `[0]` refuses in every locale, because gettext, Android and Apple have nothing to carry it. A sentence for zero alone is its own message, chosen by the caller.

Android writes the catalog's source locale into `values/` when that locale is selected for the bundle and channel. Otherwise it uses the selected locale that sorts first by tag. Each selected locale also gets its own qualified table. Coverage still requires every declared cell; the default table cannot satisfy a missing translation. Private-use tags require an explicit native projection. Android accepts canonical lowercase two- or three-letter languages (`car` needs `b+car` because the bare name is a UI-mode qualifier), traditional `ll-rRR` regions, and `b+language[+Script][+REGION][+variant]`: title-case four-letter scripts, uppercase two-letter or three-digit regions, and one alphanumeric variant (five to eight characters, or four starting with a digit). Empty or reordered subtags, extensions and private-use suffixes are refused. Ordinary tags derive traditional folders where possible and `b+` folders otherwise, including `es-419` → `b+es+419` and `zh-Hans` → `b+zh+Hans`. Equivalent native projections collide even across traditional and `b+` spelling. See [Android's resource qualifiers](https://developer.android.com/guide/topics/resources/providing-resources#AlternativeResources) and [resource-locale parser](https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/libs/androidfw/Locale.cpp).

WebExtension output requires an explicit native locale folder from [Chrome's documented locale list](https://developer.chrome.com/docs/extensions/reference/api/i18n#locales), including `es_419`, `pt_BR`, `zh_CN` and `zh_TW`. Other numeric regions and script folders such as `zh_Hant` are refused because Chrome ignores unsupported locales. Withheld `draft` locales outside Chrome's list, and ordinary `release` locales allowlisted in `src/locale.rs` (`my`, currently `draft` in `locales.json`), omit `_locales/<folder>` while keeping runtime extension translations in `classic` bundles; when declared at `tier: "release"`, alias-mapped locales such as `zh-Hans` still fail closed if `webextension_folder` is omitted. This shared target uses Chrome's list even though [Firefox](https://developer.mozilla.org/en-US/docs/Mozilla/Add-ons/WebExtensions/Internationalization#providing_localized_strings_in__locales) and [Safari](https://developer.apple.com/documentation/safariservices/creating-a-safari-web-extension) can support additional locales; it does not create browser-specific folder mappings. These folder names describe resource selection, not language-launch approval. Android's resource guide documents BCP 47 resolution from API 24; consumers supporting older versions must qualify their fallback separately.

InfoPlist/AppShortcuts catalogs, desktop/AppStream, winget and store-listing publication are outside these generators. Test locale declarations and generated fixtures must stay out of application packaging.

The committed [runtime contract fixture](fixtures/runtime-contract) includes independent exact Rust and ESM goldens for signed quantities, integer bounds, reordered arguments, enum defaults, protected tokens and whitespace. After the example generation above, run its ESM cases under Node:

```sh
node tools/i18n/verify-esm.mjs /var/tmp/i18n-target-resources \
  tools/i18n/fixtures/runtime-contract/expected-esm.json
```

`make check-rust-i18n-catalog` (which runs in `make ci`) keeps compiler tests in process. The process-based generated API checks sit behind a feature:

```sh
cargo test --manifest-path tools/i18n/Cargo.toml --locked --offline --features full-tests
```

## source review

The [extractor](extract/README.md) uses Rust `syn` and an installed SwiftSyntax parser. Prepare dependencies explicitly, then run its locked, offline checks:

```sh
make -C tools/i18n/extract prepare
make -C tools/i18n/extract ci
make -C tools/i18n/extract verify
cargo build --manifest-path tools/i18n/extract/Cargo.toml --locked --offline
```

Use the `.` discovery root to cover new top-level source directories. A narrower directory root covers new files only within that directory. On a Mac, build the Swift helper and pass its absolute path when the tree contains Swift:

```sh
make -C tools/i18n/extract swift-parser
make -C tools/i18n/extract verify-swift
tools/i18n/extract/target/debug/i18n-extract discover "$PWD" /var/tmp/inventory.json . \
  --swift-parser "$PWD/tools/i18n/extract/swift-discover"
```

Every discovered occurrence needs an explicit classification and reason. Presentation occurrences also name a stable dotted message ID. Keep the complete inventory with those decisions and run `lint` against the current source. It refuses new files, changed files and unreviewed literals, including strings returned by helpers or nested in formatting macros. Reviewers still decide which expressions are presentation and how typed message calls should replace them.

Use `reconcile` to compare presentation IDs with the catalog's ID set. Generate a plan from reviewed replacement expressions, then apply it explicitly. A stale file or byte span refuses the entire plan before source writes. Publication is not a crash-atomic transaction across files; use an exclusive source checkout during apply. Command timings are written separately from deterministic artifacts.

## locale tests

The [locale harnesses](locale/README.md) reject a run unless its requested locale canary succeeds. On glibc, the runner builds private locales and starts the command with the verified environment. Rust standard formatting ignores that environment; check the localization adapter's rendered output separately.

Apple tests must call the canary inside the actual test process and declare test localizations in the test target. The disposable Foundation check covers the harness; it does not qualify simulator or SwiftUI rendering. Test declarations and fixtures must stay out of application packaging.

## shared push catalog

The journal owns [`i18n/push`](../../i18n/push), a small shared message set for phone notifications and synthetic rendering tests. `en-US` supplies English. `en-GB` is a labelled test locale, excluded by production channel selection even though its release flag is set. It is not a supported product language.

Export the catalog with `export`, then import that bundle into each client with `import`. Commit the retained import lock and generated native resources with the client. Pin the compiler revision and registry with the bundle. Generate production resources with `--channel production`; generate test resources separately with `--channel development`. Test resources belong only in local test artifacts and never in a store upload.
