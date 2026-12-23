// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use sha2::{Digest, Sha256};

include!("../../build-support/convey_asset_refs.rs");
include!("../../build-support/convey_journal_catalog.rs");
include!("../../build-support/convey_message_parts.rs");
include!("../../build-support/convey_shell_bundle.rs");
include!("../../build-support/convey_entry_table.rs");

// The app table is generated from the same source the shell serves from.
#[allow(dead_code)]
#[path = "src/registry.rs"]
mod registry;

#[allow(clippy::all, dead_code)]
mod window_catalog {
    include!("../../../i18n/generated/window/rust/journal-window/api.rs");
}

const SOURCE_LOCALE: &str = "en-US";

fn collect_files(directory: &Path, files: &mut Vec<PathBuf>) {
    println!("cargo:rerun-if-changed={}", directory.display());
    let mut entries: Vec<_> = fs::read_dir(directory)
        .expect("embedded asset directory is readable")
        .map(|entry| entry.expect("embedded asset directory entry is readable"))
        .collect();
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            println!("cargo:rerun-if-changed={}", path.display());
            files.push(path);
        }
    }
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("ico") => "image/x-icon",
        Some("jpeg") | Some("jpg") => "image/jpeg",
        Some("js") => "text/javascript; charset=utf-8",
        Some("json") | Some("map") => "application/json",
        Some("png") => "image/png",
        Some("svg") => "image/svg+xml",
        Some("webp") => "image/webp",
        Some("woff2") => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn read_json(path: &Path) -> Value {
    let source = fs::read_to_string(path).unwrap_or_else(|error| {
        panic!("convey data asset {} is readable: {error}", path.display())
    });
    serde_json::from_str(&source).unwrap_or_else(|error| {
        panic!(
            "convey data asset {} is valid JSON: {error}",
            path.display()
        )
    })
}

fn read_object(path: &Path) -> serde_json::Map<String, Value> {
    match read_json(path) {
        Value::Object(value) => value,
        _ => panic!("convey data asset {} is a JSON object", path.display()),
    }
}

fn prefixed_object(
    values: &serde_json::Map<String, Value>,
    prefix: &str,
) -> serde_json::Map<String, Value> {
    values
        .iter()
        .filter(|(name, _)| name.starts_with(prefix))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

fn required_string<'a>(
    path: &Path,
    values: &'a serde_json::Map<String, Value>,
    name: &str,
) -> &'a str {
    values
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("convey data asset {} has string {name}", path.display()))
}

fn main() {
    println!("cargo::rustc-check-cfg=cfg(pseudo_locale_window)");
    println!("cargo:rerun-if-env-changed=SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR");
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest dir"));
    let root = manifest
        .join("../../..")
        .canonicalize()
        .expect("repository root resolves");
    let static_root = manifest.join("assets/static");
    let window_catalog = if let Some(dir) = env::var_os("SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
    {
        assert!(
            env::var("PROFILE").as_deref() != Ok("release"),
            "SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR is forbidden in release builds"
        );
        println!("cargo:rustc-cfg=pseudo_locale_window");
        dir
    } else {
        root.join("i18n/generated/window")
    };
    let window_classic = window_catalog.join("classic/journal-window");
    let window_rust = window_catalog.join("rust/journal-window");
    if env::var_os("SOLSTONE_PSEUDO_WINDOW_CATALOG_DIR").is_some_and(|v| !v.is_empty()) {
        load_pseudo_english_bundle(&window_rust.join("en-US.ftl"));
    }
    let speakers_root = manifest.join("assets/speakers");
    let speakers_copy = speakers_root.join("copy.json");
    let network_copy = manifest.join("assets/network_copy.json");
    let outcomes = manifest.join("assets/outcomes.json");
    let pairing_config = manifest.join("assets/pairing_config.json");
    let entities_workspace = manifest.join("assets/entities/workspace.html");
    let body_workspace = manifest.join("assets/body/workspace.html");
    let favicon = root.join("favicon.ico");
    let workspace = speakers_root.join("workspace.html");
    let speakers_static = speakers_root.join("who_is_this.js");
    let thinking_root = manifest.join("assets/thinking");
    let thinking_workspace = thinking_root.join("workspace.html");
    let mut thinking_static_files = Vec::new();
    collect_files(&thinking_root, &mut thinking_static_files);
    thinking_static_files.retain(|path| {
        path.file_name()
            .is_some_and(|name| name != "workspace.html")
    });
    let network_root = manifest.join("assets/network");
    let network_workspace = network_root.join("workspace.html");
    let network_static = network_root.join("network.js");
    let atmosphere_workspace = manifest.join("assets/atmosphere/workspace.html");
    let agents_workspace = manifest.join("assets/agents/workspace.html");
    let more_workspace = manifest.join("assets/more/workspace.html");
    let more_static = manifest.join("assets/more/more.js");
    let sources_workspace = manifest.join("assets/sources/workspace.html");
    let sources_static = manifest.join("assets/sources/sources.js");
    let sources_frame_static = manifest.join("assets/sources/selective_sync_frame.js");
    let sources_email_static = manifest.join("assets/sources/email_source.js");
    let sources_lunch_static = manifest.join("assets/sources/lunchmoney.js");
    let sources_home_static = manifest.join("assets/sources/home_assistant.js");
    let sources_bluesky_static = manifest.join("assets/sources/bluesky_source.js");
    let sources_photos_static = manifest.join("assets/sources/photos_source.js");
    let sources_folder_photos_static = manifest.join("assets/sources/folder_photos_source.js");
    let sources_granola_static = manifest.join("assets/sources/granola_source.js");
    let sources_plaud_static = manifest.join("assets/sources/plaud_source.js");
    let sources_oura_static = manifest.join("assets/sources/oura_source.js");
    let sources_garmin_static = manifest.join("assets/sources/garmin_source.js");
    let year_workspace = manifest.join("assets/year/workspace.html");
    let year_static = manifest.join("assets/year/year.js");
    let notifications_workspace = manifest.join("assets/notifications/workspace.html");
    let notifications_static = manifest.join("assets/notifications/notifications.js");
    let items_workspace = manifest.join("assets/items/workspace.html");
    let items_static = manifest.join("assets/items/items.js");
    let export_workspace = manifest.join("assets/export/workspace.html");
    let export_static = manifest.join("assets/export/export.js");
    #[cfg(feature = "tiles-dev")]
    let tiles_workspace = manifest.join("assets/tiles/workspace.html");
    #[cfg(feature = "tiles-dev")]
    let tiles_static = manifest.join("assets/tiles/tiles.js");

    let mut files = Vec::new();
    collect_files(&static_root, &mut files);
    for path in [
        &favicon,
        &workspace,
        &speakers_static,
        &speakers_copy,
        &network_copy,
        &outcomes,
        &pairing_config,
        &body_workspace,
        &entities_workspace,
        &thinking_workspace,
        &network_workspace,
        &network_static,
        &agents_workspace,
        &atmosphere_workspace,
        &more_workspace,
        &more_static,
        &sources_workspace,
        &sources_static,
        &sources_frame_static,
        &sources_email_static,
        &sources_home_static,
        &sources_lunch_static,
        &sources_bluesky_static,
        &sources_photos_static,
        &sources_folder_photos_static,
        &sources_granola_static,
        &sources_plaud_static,
        &sources_oura_static,
        &sources_garmin_static,
        &year_workspace,
        &year_static,
        &notifications_workspace,
        &notifications_static,
        &items_workspace,
        &items_static,
        &export_workspace,
        &export_static,
    ] {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    #[cfg(feature = "tiles-dev")]
    for path in [&tiles_workspace, &tiles_static] {
        println!("cargo:rerun-if-changed={}", path.display());
    }

    // The icon catalogues and the source-link script are built into what uses
    // them and never fetched by a page. The manual test pages are served to
    // development builds only.
    let release = env::var("PROFILE").as_deref() == Ok("release");
    let mut assets = Vec::new();
    for path in files {
        let relative = path
            .strip_prefix(&static_root)
            .expect("static asset is under static root")
            .to_string_lossy()
            .replace('\\', "/");
        if (relative.starts_with("icons/") && relative.ends_with(".json"))
            || relative == "source_link_back.js"
            || relative == "vendor/VENDOR.md"
        {
            continue;
        }
        if release && relative.starts_with("tests/") {
            continue;
        }
        assets.push((format!("/static/{relative}"), path));
    }
    assets.push(("/favicon.ico".to_owned(), favicon));
    assets.push(("/app/body/workspace".to_owned(), body_workspace));
    assets.push(("/app/entities/workspace".to_owned(), entities_workspace));
    assets.push(("/app/speakers/workspace".to_owned(), workspace));
    assets.push((
        "/app/speakers/static/who_is_this.js".to_owned(),
        speakers_static,
    ));
    assets.push(("/app/thinking/workspace".to_owned(), thinking_workspace));
    // The two SVGs are OpenAI's sign-in button assets, used as OpenAI's guidelines direct.
    for path in thinking_static_files {
        let name = path
            .file_name()
            .expect("thinking static file has a name")
            .to_string_lossy();
        assets.push((format!("/app/thinking/static/{name}"), path));
    }
    assets.push(("/app/network/workspace".to_owned(), network_workspace));
    assets.push(("/app/network/static/network.js".to_owned(), network_static));
    #[cfg(all(feature = "journal-pds", not(target_os = "ios")))]
    assets.push(("/app/atmosphere/workspace".to_owned(), atmosphere_workspace));
    assets.push(("/app/agents/workspace".to_owned(), agents_workspace));
    assets.push(("/app/more/workspace".to_owned(), more_workspace));
    assets.push(("/app/more/static/more.js".to_owned(), more_static));
    assets.push(("/app/sources/workspace".to_owned(), sources_workspace));
    assets.push(("/app/sources/static/sources.js".to_owned(), sources_static));
    assets.push((
        "/app/sources/static/selective_sync_frame.js".to_owned(),
        sources_frame_static,
    ));
    assets.push((
        "/app/sources/static/email_source.js".to_owned(),
        sources_email_static,
    ));
    assets.push((
        "/app/sources/static/home_assistant.js".to_owned(),
        sources_home_static,
    ));
    assets.push((
        "/app/sources/static/lunchmoney.js".to_owned(),
        sources_lunch_static,
    ));
    assets.push((
        "/app/sources/static/bluesky_source.js".to_owned(),
        sources_bluesky_static,
    ));
    assets.push((
        "/app/sources/static/photos_source.js".to_owned(),
        sources_photos_static,
    ));
    assets.push((
        "/app/sources/static/folder_photos_source.js".to_owned(),
        sources_folder_photos_static,
    ));
    assets.push((
        "/app/sources/static/granola_source.js".to_owned(),
        sources_granola_static,
    ));
    assets.push((
        "/app/sources/static/plaud_source.js".to_owned(),
        sources_plaud_static,
    ));
    assets.push((
        "/app/sources/static/oura_source.js".to_owned(),
        sources_oura_static,
    ));
    assets.push((
        "/app/sources/static/garmin_source.js".to_owned(),
        sources_garmin_static,
    ));
    assets.push(("/app/year/workspace".to_owned(), year_workspace));
    assets.push(("/app/year/static/year.js".to_owned(), year_static));
    assets.push((
        "/app/notifications/workspace".to_owned(),
        notifications_workspace,
    ));
    assets.push((
        "/app/notifications/static/notifications.js".to_owned(),
        notifications_static,
    ));
    assets.push(("/app/items/workspace".to_owned(), items_workspace));
    assets.push(("/app/items/static/items.js".to_owned(), items_static));
    assets.push(("/app/export/workspace".to_owned(), export_workspace));
    assets.push(("/app/export/static/export.js".to_owned(), export_static));
    #[cfg(feature = "tiles-dev")]
    {
        assets.push(("/app/tiles/workspace".to_owned(), tiles_workspace));
        assets.push(("/app/tiles/static/tiles.js".to_owned(), tiles_static));
    }
    let mut window_resources = Vec::new();
    collect_files(&window_rust, &mut window_resources);
    let locales: Vec<_> = window_resources
        .iter()
        .filter(|path| path.extension().is_some_and(|suffix| suffix == "ftl"))
        .map(|path| {
            path.file_stem()
                .and_then(|tag| tag.to_str())
                .expect("locale tag")
        })
        .collect();
    assert!(
        locales.contains(&SOURCE_LOCALE),
        "window catalog requires en-US"
    );

    let output = PathBuf::from(env::var_os("OUT_DIR").expect("output dir"));
    let catalog_source =
        write_split_journal_catalog(&window_classic, &output, &locales, &mut assets);

    let shell_page_path = static_root.join("shell.html");
    let shell_tags = shell_bundles(&shell_page_path, &output, &mut assets);
    let message_parts =
        write_message_parts(&catalog_source, &shell_tags, &output, &locales, &mut assets);
    assets.sort_by(|left, right| left.0.cmp(&right.0));

    let speakers = read_object(&speakers_copy);
    let speaker_copy = Value::Object(prefixed_object(&speakers, "SPK_"));
    let network_copy = Value::Object(read_object(&network_copy));
    // Handoff guidance is rendered from its ID and facts when the operation is read.
    let mut outcome_labels = read_object(&outcomes);
    outcome_labels.retain(|_, value| value.is_string());
    let outcomes = Value::Object(outcome_labels);
    let home_address = Value::Object(read_object(&pairing_config));
    let not_in_new_voices = required_string(&speakers_copy, &speakers, "TR_NOT_IN_NEW_VOICES");

    let (shared_statics, inventory_code, compressed_own) = inventory(
        &assets,
        &shell_tags,
        &message_parts,
        &output,
        &locales,
        release,
    );

    let mut generated = shared_statics;
    generated.push_str("pub(super) static GENERATED_ASSETS: &[EmbeddedAsset] = &[\n");
    for (route, path) in &assets {
        let payload_expr = if let Some((gzip_ident, uncompressed_len)) = compressed_own.get(route) {
            format!(
                "AssetPayload::Gzip {{ gzip: {gzip_ident}, uncompressed_len: {uncompressed_len} }}"
            )
        } else {
            format!("AssetPayload::Raw(include_bytes!({path:?}))")
        };
        generated.push_str(&format!(
            "    EmbeddedAsset {{ path: {route:?}, content_type: {:?}, payload: {payload_expr} }},\n",
            content_type(path),
        ));
    }
    generated.push_str("];\n");
    generated.push_str(&inventory_code);
    generated.push_str("pub(super) static SHELL_BUNDLE_SEGMENTS: &[(&str, &str)] = &[\n");
    for tag in &shell_tags.styles {
        generated.push_str(&format!("    ({SHELL_STYLE_BUNDLE:?}, {:?}),\n", tag.path));
    }
    for tag in &shell_tags.scripts {
        generated.push_str(&format!(
            "    ({:?}, {:?}),\n",
            script_bundle_of(tag),
            tag.path
        ));
    }
    generated.push_str("];\n");

    generated.push_str("pub(super) static COPY_TABLES: &[(&str, CopyTables)] = &[\n");
    for locale in &locales {
        let table = |value: &Value| {
            serde_json::to_string(&copy_messages(value, locale)).expect("copy table serializes")
        };
        generated.push_str(&format!(
            "    ({locale:?}, CopyTables {{ speakers: {:?}, network: {:?}, outcomes: {:?}, home_address: {:?}, not_in_new_voices: {:?} }}),\n",
            table(&speaker_copy),
            table(&network_copy),
            table(&outcomes),
            table(&home_address),
            window_message(locale, not_in_new_voices),
        ));
    }
    generated.push_str("];\n");

    write_if_changed(&output.join("embedded_assets.rs"), generated.as_bytes());
}

fn write_if_changed(path: &Path, bytes: &[u8]) {
    if fs::read(path).ok().as_deref() != Some(bytes) {
        fs::write(path, bytes)
            .unwrap_or_else(|error| panic!("generated file {} writes: {error}", path.display()));
    }
}

/// Split `i18n/generated/window/classic/journal-window/api.js` into a shared
/// runtime script and one static script per packaged locale under
/// `OUT_DIR/journal-catalog/`.
fn write_split_journal_catalog(
    window_classic: &Path,
    output: &Path,
    locales: &[&str],
    assets: &mut Vec<(String, PathBuf)>,
) -> String {
    let api_file = window_classic.join("api.js");
    let license_file = window_classic.join("LICENSE.fluent");
    println!("cargo:rerun-if-changed={}", api_file.display());
    println!("cargo:rerun-if-changed={}", license_file.display());
    assets.push(("/static/LICENSE.fluent".to_owned(), license_file));

    let source = fs::read_to_string(&api_file).unwrap_or_else(|error| {
        panic!(
            "journal catalog source {} is readable: {error}",
            api_file.display()
        )
    });
    let split = split_journal_catalog(&source, locales)
        .unwrap_or_else(|error| panic!("cannot split {}: {error}", api_file.display()));

    let directory = output.join("journal-catalog");
    fs::create_dir_all(&directory).expect("journal catalog directory");
    let mut expected_files = BTreeSet::new();

    let runtime_name = "journal-catalog.js".to_owned();
    let runtime_path = directory.join(&runtime_name);
    write_if_changed(&runtime_path, split.runtime_js.as_bytes());
    expected_files.insert(runtime_name);
    assets.push((JOURNAL_CATALOG_RUNTIME.to_owned(), runtime_path));

    for (locale, locale_js) in split.locales {
        let filename = format!("{locale}.js");
        let path = directory.join(&filename);
        write_if_changed(&path, locale_js.as_bytes());
        expected_files.insert(filename);
        assets.push((journal_catalog_locale_route(&locale), path));
    }

    if let Ok(entries) = fs::read_dir(&directory) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) == Some("js")
                && let Some(name) = path.file_name().and_then(|name| name.to_str())
                && !expected_files.contains(name)
            {
                let _ = fs::remove_file(&path);
            }
        }
    }
    source
}

/// Write the message engine and every part of the catalog, for every packaged
/// language, and return the parts that hold messages.
fn write_message_parts(
    source: &str,
    shell_tags: &ShellPageTags,
    output: &Path,
    locales: &[&str],
    assets: &mut Vec<(String, PathBuf)>,
) -> BTreeSet<String> {
    let catalog = read_message_catalog(source, locales)
        .unwrap_or_else(|error| panic!("cannot cut the window catalog into parts: {error}"));
    let mut files: BTreeMap<String, PathBuf> = assets.iter().cloned().collect();
    files.extend(
        sibling_records()
            .into_iter()
            .map(|(_, route, _, file)| (route, file)),
    );
    let read = |route: &str| -> String {
        let file = files
            .get(route)
            .unwrap_or_else(|| panic!("{route} is an embedded asset"));
        fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("{} is readable: {error}", file.display()))
    };
    let named = |route: &str, text: &str| {
        catalog
            .named_in(route, text)
            .unwrap_or_else(|error| panic!("{error}"))
    };

    // The shell: its page, every script it bundles and the app table.
    let shell_files: BTreeSet<&str> = shell_tags
        .scripts
        .iter()
        .map(|tag| tag.path.as_str())
        .collect();
    let mut core = catalog.ids_under("journal.window.chrome.");
    core.extend(named("/static/shell.html", &read("/static/shell.html")));
    for route in &shell_files {
        core.extend(named(route, &read(route)));
    }
    let registry = registry::shell_registry_using(str::to_owned);
    core.extend(named(
        "the app registry",
        &serde_json::to_string(&registry).expect("registry serializes"),
    ));

    // A view: its fragment, and every script that or another of its scripts names.
    let mut views = BTreeMap::new();
    for app in &registry.apps {
        let mut ids = BTreeSet::new();
        let mut seen = BTreeSet::from([app.workspace_url.clone()]);
        let mut waiting = vec![app.workspace_url.clone()];
        while let Some(route) = waiting.pop() {
            let text = read(&route);
            ids.extend(named(&route, &text));
            for (start, end) in reference_spans(&text) {
                let Some(target) = resolve_reference(&route, &text[start..end]) else {
                    continue;
                };
                let is_view_code = target.ends_with(".js")
                    && !target.starts_with("/static/vendor/")
                    && !shell_files.contains(target.as_str())
                    && files.contains_key(&target);
                if is_view_code && seen.insert(target.clone()) {
                    waiting.push(target);
                }
            }
        }
        if app.name == CORE_VIEW {
            core.extend(ids);
        } else {
            views.insert(app.name.to_owned(), ids);
        }
    }
    let mut parts = message_parts(&catalog, core, views).unwrap_or_else(|error| panic!("{error}"));
    parts.retain(|_, ids| !ids.is_empty());

    let directory = output.join("messages");
    fs::create_dir_all(&directory).expect("messages directory");
    let engine = directory.join("messages.js");
    write_if_changed(&engine, catalog.engine_js.as_bytes());
    assets.push((MESSAGE_ENGINE.to_owned(), engine));
    for locale in locales {
        let locale_directory = directory.join(locale);
        fs::create_dir_all(&locale_directory).expect("messages language directory");
        for (part, ids) in &parts {
            let route = message_part_route(locale, part);
            let name = route.rsplit('/').next().expect("message part file name");
            let path = locale_directory.join(name);
            write_if_changed(&path, catalog.part_file(locale, part, ids).as_bytes());
            assets.push((route, path));
        }
    }
    for tag in &shell_tags.catalog {
        assert!(
            assets.iter().any(|(route, _)| route == &tag.path),
            "{} is an embedded message file",
            tag.path
        );
    }
    parts.into_keys().collect()
}

/// Concatenate the shell page's stylesheets into one file and its scripts into
/// a boot file and a rest file (and each script file's source map), add them
/// to the shell's assets, and return the page's tags so the served page can
/// name the bundles instead.
fn shell_bundles(
    page_path: &Path,
    output: &Path,
    assets: &mut Vec<(String, PathBuf)>,
) -> ShellPageTags {
    let page = fs::read_to_string(page_path).expect("shell page is readable");
    let tags = shell_page_tags(&page).unwrap_or_else(|error| panic!("{error}"));
    validate_shell_catalog_tags(&tags.catalog).unwrap_or_else(|error| panic!("{error}"));
    let read = |tag: &BundledTag| -> (BundledTag, String) {
        let (_, file) = assets
            .iter()
            .find(|(route, _)| route == &tag.path)
            .unwrap_or_else(|| panic!("{} is an embedded shell asset", tag.path));
        let source = fs::read_to_string(file)
            .unwrap_or_else(|error| panic!("{} is readable: {error}", file.display()));
        (tag.clone(), source)
    };
    let styles: Vec<_> = tags.styles.iter().map(read).collect();
    let scripts: Vec<_> = tags.scripts.iter().map(read).collect();
    // Each bundle checks its own files. A name declared in both is still one
    // global, so the page is checked whole before the split.
    refuse_shared_top_level_names(&scripts)
        .unwrap_or_else(|error| panic!("the shell's scripts can't be bundled: {error}"));
    let (boot, rest): (Vec<_>, Vec<_>) = scripts
        .into_iter()
        .partition(|(tag, _)| script_bundle_of(tag) == SHELL_SCRIPT_BUNDLE);
    if boot.is_empty() || rest.is_empty() {
        panic!("the shell page needs scripts in both the boot file and the rest file");
    }

    let registry = serde_json::to_string(&registry::shell_registry_using(str::to_owned))
        .expect("registry serializes");
    let registry = format!("globalThis.SOL_SHELL_REGISTRY = {registry};\n");

    let map_name = SHELL_SCRIPT_MAP.rsplit('/').next().expect("map file name");
    let rest_map_name = SHELL_REST_MAP
        .rsplit('/')
        .next()
        .expect("rest map file name");
    let script_name = SHELL_SCRIPT_BUNDLE
        .rsplit('/')
        .next()
        .expect("script file name");
    let rest_name = SHELL_REST_BUNDLE
        .rsplit('/')
        .next()
        .expect("rest script file name");
    let style_name = SHELL_STYLE_BUNDLE
        .rsplit('/')
        .next()
        .expect("style file name");
    let script = script_bundle(&boot, &registry, map_name)
        .unwrap_or_else(|error| panic!("the shell's boot scripts can't be bundled: {error}"));
    let rest_script = script_bundle(&rest, "", rest_map_name)
        .unwrap_or_else(|error| panic!("the shell's rest scripts can't be bundled: {error}"));
    let style = style_bundle(&styles)
        .unwrap_or_else(|error| panic!("the shell's stylesheets can't be bundled: {error}"));
    let map = line_source_map(&script, &boot, script_name);
    let rest_map = line_source_map(&rest_script, &rest, rest_name);

    let directory = output.join("shell-bundle");
    fs::create_dir_all(&directory).expect("bundle directory");
    for (route, name, text) in [
        (SHELL_SCRIPT_BUNDLE, script_name, &script.text),
        (SHELL_REST_BUNDLE, rest_name, &rest_script.text),
        (SHELL_STYLE_BUNDLE, style_name, &style.text),
        (SHELL_SCRIPT_MAP, map_name, &map),
        (SHELL_REST_MAP, rest_map_name, &rest_map),
    ] {
        let path = directory.join(name);
        // Rewrite only on change, so an unchanged bundle keeps its timestamp.
        if fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
            fs::write(&path, text).expect("bundle writes");
        }
        assert!(
            !assets.iter().any(|(existing, _)| existing == route),
            "{route} is a generated bundle; no file may be served at it"
        );
        assets.push((route.to_owned(), path));
    }
    tags
}

enum ShellScriptMode<'a> {
    Standard {
        catalog: &'a [String],
        boot_js: &'a str,
        rest_js: &'a str,
    },
    Protected {
        host_js: &'a str,
        lock_js: &'a str,
        before: &'a [String],
        boot_js: &'a str,
        rest_js: &'a str,
    },
}

/// The edits that make the served shell page load the catalog scripts and
/// bundles: the first stylesheet becomes the style bundle, the catalog slot
/// becomes either the per-locale deferred catalog scripts or the lock-screen
/// bootstrap tags, the first boot script becomes the boot bundle (or empty on
/// a protected page), and the first rest script becomes a placeholder whose
/// address the boot script fetches when the first view is ready, or about
/// three seconds after boot, whichever is first.
fn bundle_edits(
    page: &str,
    tags: &ShellPageTags,
    css: &str,
    mode: ShellScriptMode<'_>,
) -> Vec<(usize, usize, String)> {
    let indent = |tag: &BundledTag| -> String {
        page[tag.start..tag.end]
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect()
    };
    let newline = |tag: &BundledTag| {
        if page[..tag.end].ends_with('\n') {
            "\n"
        } else {
            ""
        }
    };
    let mut edits = Vec::new();
    for (index, tag) in tags.styles.iter().enumerate() {
        let text = if index == 0 {
            format!(
                "{}<link rel=\"stylesheet\" href=\"{css}\">{}",
                indent(tag),
                newline(tag)
            )
        } else {
            String::new()
        };
        edits.push((tag.start, tag.end, text));
    }
    for (index, tag) in tags.catalog.iter().enumerate() {
        let text = if index == 0 {
            match mode {
                ShellScriptMode::Standard { catalog, .. } => {
                    let prefix = indent(tag);
                    let suffix = newline(tag);
                    let mut out = String::new();
                    for url in catalog {
                        out.push_str(&format!(
                            "{prefix}<script src=\"{url}\" defer data-shell-part=\"catalog\"></script>{suffix}"
                        ));
                    }
                    out
                }
                ShellScriptMode::Protected {
                    host_js,
                    lock_js,
                    before,
                    boot_js,
                    ..
                } => {
                    let mut out = format!(
                        "{}<script src=\"{host_js}\" defer></script><script src=\"{lock_js}\" defer></script>",
                        indent(tag)
                    );
                    for url in before {
                        out.push_str(&format!(
                            "<script data-dashboard-boot-before=\"{url}\"></script>"
                        ));
                    }
                    out.push_str(&format!(
                        "<script data-dashboard-boot=\"{boot_js}\"></script>{}",
                        newline(tag)
                    ));
                    out
                }
            }
        } else {
            String::new()
        };
        edits.push((tag.start, tag.end, text));
    }
    let rest_js = match mode {
        ShellScriptMode::Standard { rest_js, .. } | ShellScriptMode::Protected { rest_js, .. } => {
            rest_js
        }
    };
    let mut boot_placed = false;
    let mut rest_placed = false;
    for tag in &tags.scripts {
        let text = if script_bundle_of(tag) == SHELL_REST_BUNDLE {
            if rest_placed {
                String::new()
            } else {
                rest_placed = true;
                format!(
                    "{}<script data-shell-part=\"rest\" data-src=\"{rest_js}\"></script>{}",
                    indent(tag),
                    newline(tag)
                )
            }
        } else {
            match mode {
                ShellScriptMode::Standard { boot_js, .. } => {
                    if boot_placed {
                        String::new()
                    } else {
                        boot_placed = true;
                        format!(
                            "{}<script src=\"{boot_js}\" defer data-shell-part=\"boot\"></script>{}",
                            indent(tag),
                            newline(tag)
                        )
                    }
                }
                ShellScriptMode::Protected { .. } => String::new(),
            }
        };
        edits.push((tag.start, tag.end, text));
    }
    edits.sort();
    edits
}

/// Whether a response of this content type is one the server gzips: the same
/// allowlist as the server's compression layer.
fn compressible(content_type: &str) -> bool {
    let essence = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    match essence.as_str() {
        "text/event-stream" => false,
        "application/json"
        | "application/javascript"
        | "application/manifest+json"
        | "image/svg+xml" => true,
        other => other.starts_with("text/") || other.ends_with("+json"),
    }
}

/// Below this the server sends a response as it is (its compression layer's
/// threshold).
const GZIP_MIN_BYTES: usize = 1024;
/// Unedited compressible files at or above this threshold embed only their
/// shared build-time gzip artifact instead of repeating multi-megabyte raw
/// buffers across `GENERATED_ASSETS` and `#[cfg(test)]` `INVENTORY`. So does
/// every message part, whatever its size: there are hundreds of them.
const COMPRESSED_ONLY_MIN_BYTES: usize = 65_536;

fn gzip(bytes: &[u8], release: bool) -> Vec<u8> {
    use std::io::Write;
    let level = if release {
        flate2::Compression::best()
    } else {
        flate2::Compression::fast()
    };
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), level);
    encoder.write_all(bytes).expect("gzip writes");
    encoder.finish().expect("gzip finishes")
}

// These files carry most of the cold Home transfer. Limit the extra copies to
// this path and leave dynamic responses and other static assets on gzip.
const BROTLI_ASSETS: &[&str] = &[
    SHELL_SCRIPT_BUNDLE,
    SHELL_STYLE_BUNDLE,
    "/app/home/static/home.js",
    "/app/home/workspace",
    "/static/vendor/marked/marked.min.js",
    "/static/vendor/dompurify/dompurify.min.js",
];

fn brotli(mut bytes: &[u8], release: bool) -> Vec<u8> {
    let params = brotli::enc::BrotliEncoderParams {
        quality: if release { 11 } else { 1 },
        size_hint: bytes.len(),
        ..Default::default()
    };
    let mut packed = Vec::new();
    brotli::BrotliCompress(&mut bytes, &mut packed, &params).expect("Brotli copy compresses");
    packed
}

fn write_compressed_asset(file: &Path, packed: &[u8]) {
    if fs::read(file).ok().as_deref() != Some(packed) {
        fs::write(file, packed).expect("compressed asset copy writes");
    }
}

fn compressed_asset_field(file: PathBuf, packed: Vec<u8>) -> String {
    write_compressed_asset(&file, &packed);
    format!("include_bytes!({file:?})")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    File,
    Template,
    Dynamic,
}

struct Record {
    route: String,
    content_type: String,
    file: PathBuf,
    kind: Kind,
    bytes: Vec<u8>,
    tree: Option<String>,
    /// (start, end, target path): a reference to rewrite to the target's hashed path.
    edits: Vec<(usize, usize, String)>,
}

fn is_text(content_type: &str) -> bool {
    ["text/html", "text/javascript", "text/css"]
        .iter()
        .any(|kind| content_type.starts_with(kind))
}

/// Every crate that serves dashboard assets hands its list over through its
/// `links` metadata; this shell's own assets are the embedded table above.
fn sibling_records() -> Vec<(Kind, String, String, PathBuf)> {
    let mut lists: Vec<(String, String)> = env::vars()
        .filter(|(name, _)| {
            name.starts_with("DEP_SOLSTONE_CONVEY_ASSETS_") && name.ends_with("_RECORDS")
        })
        .collect();
    lists.sort();
    let mut records = Vec::new();
    for (_, path) in lists {
        println!("cargo:rerun-if-changed={path}");
        let list = fs::read_to_string(&path).expect("sibling asset records readable");
        for line in list.lines().filter(|line| !line.is_empty()) {
            let fields: Vec<_> = line.split('\t').collect();
            let [kind, route, content_type, file] = fields[..] else {
                panic!("asset record line {line:?} has four fields");
            };
            let kind = match kind {
                "asset" => Kind::File,
                "template" => Kind::Template,
                "dynamic" => Kind::Dynamic,
                _ => panic!("asset record {route} has unknown kind {kind}"),
            };
            records.push((
                kind,
                route.to_owned(),
                content_type.to_owned(),
                PathBuf::from(file),
            ));
        }
    }
    records
}

/// What each view needs at the start of a page, read from its fragment. Views
/// come from the registry; each fragment from the asset records, by the address
/// the registry gives it, whichever crate carries the file.
fn entry_table_json(
    records: &[Record],
    index: &BTreeMap<String, usize>,
    hashed: &dyn Fn(&str) -> Option<String>,
    message_parts: &BTreeSet<String>,
    locale: &str,
) -> String {
    // A part's address in English, and in the page's own language. Never in
    // any other.
    let messages = |part: &str| -> Vec<String> {
        if !message_parts.contains(part) {
            return Vec::new();
        }
        let mut tags = vec![SOURCE_LOCALE];
        if locale != SOURCE_LOCALE {
            tags.push(locale);
        }
        tags.into_iter()
            .map(|tag| {
                let route = message_part_route(tag, part);
                hashed(&route).unwrap_or_else(|| panic!("{route} is a hashed asset"))
            })
            .collect()
    };
    let payload = registry::shell_registry_using(str::to_owned);
    let mut views = serde_json::Map::new();
    let mut date_code: BTreeSet<String> = BTreeSet::new();
    for app in &payload.apps {
        let record = &records[*index.get(&app.workspace_url).unwrap_or_else(|| {
            panic!("view {} has no fragment at {}", app.name, app.workspace_url)
        })];
        let text = std::str::from_utf8(&record.bytes).expect("a view fragment is UTF-8");
        let facts =
            fragment_facts(&app.workspace_url, text).unwrap_or_else(|error| panic!("{error}"));
        if app.date_nav.is_some() {
            let shared = |path: &String| {
                path.starts_with("/static/") && !path.starts_with("/static/vendor/")
            };
            date_code.extend(
                facts
                    .styles
                    .iter()
                    .filter(|p| shared(p))
                    .filter_map(|p| hashed(p)),
            );
            date_code.extend(
                facts
                    .scripts
                    .iter()
                    .map(|s| &s.src)
                    .filter(|p| shared(p))
                    .filter_map(|p| hashed(p)),
            );
        }
        let mut row = entry_row(&app.workspace_url, &facts, hashed);
        // The core view's messages come with the page.
        row["messages"] = messages(app.name).into();
        views.insert(app.name.to_owned(), row);
    }
    entry_table_text(&serde_json::json!({
        "views": views,
        "dateViewCode": date_code,
        "restMessages": messages(REST_PART),
    }))
}

/// Hash every asset tree in dependency order, rewrite each reference to a tree
/// file to its hashed path, and emit the inventory the shell serves from.
fn inventory(
    own: &[(String, PathBuf)],
    shell_tags: &ShellPageTags,
    message_parts: &BTreeSet<String>,
    output: &Path,
    locales: &[&str],
    release: bool,
) -> (String, String, BTreeMap<String, (String, usize)>) {
    let own_routes: BTreeSet<&str> = own.iter().map(|(route, _)| route.as_str()).collect();
    let mut sources: Vec<(Kind, String, String, PathBuf)> = own
        .iter()
        .map(|(route, path)| {
            (
                Kind::File,
                route.clone(),
                content_type(path).to_owned(),
                path.clone(),
            )
        })
        .collect();
    sources.extend(sibling_records());
    sources.sort_by(|a, b| a.1.cmp(&b.1));
    for pair in sources.windows(2) {
        assert!(pair[0].1 != pair[1].1, "two crates serve {}", pair[0].1);
    }
    let mut records: Vec<Record> = sources
        .into_iter()
        .map(|(kind, route, content_type, file)| {
            // The bundles are written by this run into its own output. Watching
            // them makes Cargo see a file newer than the run that wrote it and
            // build this crate, and everything over it, a second time.
            if !file.starts_with(output) {
                println!("cargo:rerun-if-changed={}", file.display());
            }
            let bytes = fs::read(&file)
                .unwrap_or_else(|error| panic!("asset {} readable: {error}", file.display()));
            let tree = tree_root(&route);
            assert!(
                tree.is_none() || kind == Kind::File,
                "{route} is filled in at response time, so it can't be part of a hashed tree"
            );
            Record {
                route,
                content_type,
                file,
                kind,
                bytes,
                tree,
                edits: Vec::new(),
            }
        })
        .collect();
    let index: BTreeMap<String, usize> = records
        .iter()
        .enumerate()
        .map(|(position, record)| (record.route.clone(), position))
        .collect();

    // Find each reference to a tree file, and the tree-to-tree edges they make.
    let mut depends: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for record in &records {
        if let Some(tree) = &record.tree {
            depends.entry(tree.clone()).or_default();
        }
    }
    for position in 0..records.len() {
        let record = &records[position];
        if record.kind == Kind::Dynamic || !is_text(&record.content_type) {
            continue;
        }
        let source = std::str::from_utf8(&record.bytes)
            .unwrap_or_else(|_| panic!("text asset {} is UTF-8", record.route));
        let mut edits = Vec::new();
        for (start, end) in reference_spans(source) {
            let reference = &source[start..end];
            let Some(target) = resolve_reference(&record.route, reference) else {
                continue;
            };
            let Some(target_tree) = index
                .get(&target)
                .and_then(|found| records[*found].tree.clone())
            else {
                continue;
            };
            let path_end = start + reference.find(['?', '#']).unwrap_or(reference.len());
            let relative = !reference.starts_with('/');
            match &record.tree {
                // Relative inside one tree already resolves under the hashed path.
                // Absolute inside one tree can't name its own hash, so it stays
                // on the stable path, which keeps being served.
                Some(tree) if *tree == target_tree => {}
                Some(tree) => {
                    assert!(
                        !relative,
                        "{} refers to {reference} relatively, outside its tree {tree}; \
                         under a hashed path that would not resolve. Use an absolute path.",
                        record.route
                    );
                    depends.entry(tree.clone()).or_default().insert(target_tree);
                    edits.push((start, path_end, target));
                }
                None => edits.push((start, path_end, target)),
            }
        }
        records[position].edits = edits;
    }

    // Hash trees so that every tree a tree refers to is hashed before it.
    let mut order = Vec::new();
    let mut state: BTreeMap<String, u8> = BTreeMap::new();
    fn visit(
        tree: &str,
        depends: &BTreeMap<String, BTreeSet<String>>,
        state: &mut BTreeMap<String, u8>,
        stack: &mut Vec<String>,
        order: &mut Vec<String>,
    ) {
        match state.get(tree) {
            Some(2) => return,
            Some(1) => {
                let from = stack
                    .iter()
                    .position(|item| item == tree)
                    .expect("on stack");
                let mut cycle = stack[from..].to_vec();
                cycle.push(tree.to_owned());
                panic!(
                    "dashboard asset trees refer to each other in a cycle, so none can be \
                     hashed first: {}",
                    cycle.join(" -> ")
                );
            }
            _ => {}
        }
        state.insert(tree.to_owned(), 1);
        stack.push(tree.to_owned());
        for next in &depends[tree] {
            visit(next, depends, state, stack, order);
        }
        stack.pop();
        state.insert(tree.to_owned(), 2);
        order.push(tree.to_owned());
    }
    for tree in depends.keys() {
        visit(tree, &depends, &mut state, &mut Vec::new(), &mut order);
    }

    let build = server_build(&records);
    let mut hashes: BTreeMap<String, String> = BTreeMap::new();
    // One table per language, set once every tree is hashed; only the shell
    // page reads them, and the shell page is in no tree.
    let entry_tables: std::cell::OnceCell<BTreeMap<&str, String>> = std::cell::OnceCell::new();
    let hashed_of = |target: &str, hashes: &BTreeMap<String, String>| -> String {
        let tree = records[index[target]]
            .tree
            .as_deref()
            .expect("target is a tree file");
        hashed_path(tree, &hashes[tree], target)
    };
    let catalog_urls_of = |locale: &str, hashes: &BTreeMap<String, String>| -> Vec<String> {
        let mut urls = Vec::with_capacity(if locale == SOURCE_LOCALE { 2 } else { 3 });
        urls.push(hashed_of(
            &message_part_route(SOURCE_LOCALE, CORE_PART),
            hashes,
        ));
        if locale != SOURCE_LOCALE {
            urls.push(hashed_of(&message_part_route(locale, CORE_PART), hashes));
        }
        urls.push(hashed_of(MESSAGE_ENGINE, hashes));
        urls
    };
    // Every edit to a record's source, with each reference's hashed path. The
    // shell page also loads the per-locale catalog scripts and bundles in place
    // of the files they hold.
    let edits_of = |record: &Record,
                    hashes: &BTreeMap<String, String>,
                    locale: &str,
                    protected: bool|
     -> Vec<(usize, usize, String)> {
        let mut edits: Vec<(usize, usize, String)> = record
            .edits
            .iter()
            .map(|(start, end, target)| (*start, *end, hashed_of(target, hashes)))
            .collect();
        if record.route == "/static/shell.html" {
            let page = std::str::from_utf8(&record.bytes).expect("shell page is UTF-8");
            let css = hashed_of(SHELL_STYLE_BUNDLE, hashes);
            let js = hashed_of(SHELL_SCRIPT_BUNDLE, hashes);
            let rest = hashed_of(SHELL_REST_BUNDLE, hashes);
            let catalog = catalog_urls_of(locale, hashes);
            let replaced = if protected {
                let host_js = hashed_of("/static/journal-web-host.js", hashes);
                let lock_js = hashed_of("/static/dashboard-lock.js", hashes);
                bundle_edits(
                    page,
                    shell_tags,
                    &css,
                    ShellScriptMode::Protected {
                        host_js: &host_js,
                        lock_js: &lock_js,
                        before: &catalog,
                        boot_js: &js,
                        rest_js: &rest,
                    },
                )
            } else {
                bundle_edits(
                    page,
                    shell_tags,
                    &css,
                    ShellScriptMode::Standard {
                        catalog: &catalog,
                        boot_js: &js,
                        rest_js: &rest,
                    },
                )
            };
            edits.retain(|(start, end, _)| {
                !replaced
                    .iter()
                    .any(|(from, to, _)| start < to && from < end)
            });
            edits.extend(replaced);
            if let Some(table) = entry_tables.get().map(|tables| &tables[locale]) {
                let at = page
                    .find(ENTRY_TABLE_MARKER)
                    .expect("the shell page has the entry table's marker");
                edits.push((at, at + ENTRY_TABLE_MARKER.len(), table.clone()));
            }
            edits.extend(shell_message_edits(page, locale));
            const BUILD_ATTR: &str = "data-build=\"\"";
            let build_at = page
                .find(BUILD_ATTR)
                .expect("the shell page has a place for its build");
            edits.push((
                build_at,
                build_at + BUILD_ATTR.len(),
                format!("data-build={build:?}"),
            ));
            if protected {
                const SPA_ATTR: &str = r#"data-solstone-shell="spa""#;
                let spa_at = page
                    .find(SPA_ATTR)
                    .expect("the shell page has data-solstone-shell=\"spa\"");
                edits.push((
                    spa_at,
                    spa_at + SPA_ATTR.len(),
                    r#"data-solstone-shell="spa" data-dashboard-covered"#.to_owned(),
                ));
                const VIEW_TRANSITION: &str = "@view-transition { navigation: auto; }";
                let vt_at = page
                    .find(VIEW_TRANSITION)
                    .expect("the shell page has view-transition opt-in");
                edits.push((
                    vt_at,
                    vt_at + VIEW_TRANSITION.len(),
                    "@view-transition { navigation: none; }".to_owned(),
                ));
            }
            edits.sort();
            for pair in edits.windows(2) {
                assert!(
                    pair[0].1 <= pair[1].0,
                    "overlapping edits on /static/shell.html: {:?} vs {:?}",
                    pair[0],
                    pair[1]
                );
            }
        }
        edits
    };
    let served_of = |record: &Record,
                     hashes: &BTreeMap<String, String>,
                     locale: &str,
                     protected: bool|
     -> Vec<u8> {
        let edits = edits_of(record, hashes, locale, protected);
        let borrowed: Vec<(usize, usize, &str)> =
            edits.iter().map(|(s, e, t)| (*s, *e, t.as_str())).collect();
        apply_edits(&record.bytes, &borrowed)
    };
    for tree in &order {
        let served: Vec<(String, Vec<u8>)> = records
            .iter()
            .filter(|record| record.tree.as_deref() == Some(tree.as_str()))
            .map(|record| {
                (
                    record.route.clone(),
                    served_of(record, &hashes, SOURCE_LOCALE, false),
                )
            })
            .collect();
        let hash = tree_hash(
            tree,
            served
                .iter()
                .map(|(route, bytes)| (route.as_str(), bytes.as_slice())),
        );
        hashes.insert(tree.clone(), hash);
    }
    let hashed_name = |target: &str| {
        index
            .get(target)
            .filter(|found| records[**found].tree.is_some())
            .map(|_| hashed_of(target, &hashes))
    };
    let tables = locales
        .iter()
        .map(|locale| {
            let table = entry_table_json(&records, &index, &hashed_name, message_parts, locale);
            (*locale, table)
        })
        .collect();
    entry_tables
        .set(tables)
        .expect("the entry tables are set once");

    let gzip_directory = output.join("gzip");
    fs::create_dir_all(&gzip_directory).expect("gzip directory");
    let brotli_directory = output.join("brotli");
    fs::create_dir_all(&brotli_directory).expect("Brotli directory");
    let mut shared_statics = String::new();
    let mut compressed_own: BTreeMap<String, (String, usize)> = BTreeMap::new();
    let mut generated = format!("pub static SERVER_BUILD: &str = {build:?};\n");
    generated.push_str("pub static INVENTORY: &[AssetRecord] = &[\n");
    let mut hashed_index = Vec::new();
    for (position, record) in records.iter().enumerate() {
        let raw = format!("{:x}", Sha256::digest(&record.bytes));
        let hashed = record
            .tree
            .as_ref()
            .map(|tree| hashed_path(tree, &hashes[tree], &record.route));
        if let Some(hashed) = &hashed {
            hashed_index.push((hashed.clone(), position));
        }
        let emitted_edits = edits_of(record, &hashes, SOURCE_LOCALE, false);
        let mut gzip_ident: Option<String> = None;
        let mut brotli_field = "&[]".to_owned();
        let etag = match record.kind {
            Kind::File => {
                let served = served_of(record, &hashes, SOURCE_LOCALE, false);
                // Compressed once here, so no request spends a worker on it.
                if compressible(&record.content_type) && served.len() >= GZIP_MIN_BYTES {
                    let gz_path = gzip_directory.join(format!("{position}.gz"));
                    let packed = gzip(&served, release);
                    write_compressed_asset(&gz_path, &packed);
                    let ident = format!("GZIP_{position}");
                    shared_statics.push_str(&format!(
                        "static {ident}: &[u8] = include_bytes!({gz_path:?});\n"
                    ));
                    gzip_ident = Some(ident);
                    if BROTLI_ASSETS.contains(&record.route.as_str()) {
                        brotli_field = compressed_asset_field(
                            brotli_directory.join(format!("{position}.br")),
                            brotli(&served, release),
                        );
                    }
                }
                format!("\"{}\"", &format!("{:x}", Sha256::digest(&served))[..32])
            }
            Kind::Template | Kind::Dynamic => String::new(),
        };
        let gzip_field = gzip_ident.as_deref().unwrap_or("&[]");
        let compressed_only = record.kind == Kind::File
            && emitted_edits.is_empty()
            && (record.bytes.len() >= COMPRESSED_ONLY_MIN_BYTES
                || record.route.starts_with("/static/messages/"))
            && gzip_ident.is_some();
        if compressed_only && own_routes.contains(record.route.as_str()) {
            compressed_own.insert(
                record.route.clone(),
                (
                    gzip_ident.clone().expect("compressed_only requires gzip"),
                    record.bytes.len(),
                ),
            );
        }
        let test_source_field = if compressed_only {
            format!(
                "AssetTestSource::Gzip({})",
                gzip_ident
                    .as_deref()
                    .expect("compressed_only requires gzip")
            )
        } else {
            format!("AssetTestSource::Raw(include_bytes!({:?}))", record.file)
        };
        let edits: Vec<String> = emitted_edits
            .iter()
            .map(|(start, end, text)| format!("({start}, {end}, {text:?})"))
            .collect();
        let kind = match record.kind {
            Kind::File => "AssetKind::File",
            Kind::Template => "AssetKind::Template",
            Kind::Dynamic => "AssetKind::Dynamic",
        };
        generated.push_str(&format!(
            "    AssetRecord {{ path: {:?}, content_type: {:?}, byte_len: {}, sha256: {raw:?}, kind: {kind}, tree: {:?}, hashed: {:?}, etag: {etag:?}, edits: &[{}], gzip: {gzip_field}, brotli: {brotli_field}, #[cfg(test)] source: {test_source_field} }},\n",
            record.route,
            record.content_type,
            record.bytes.len(),
            record.tree,
            hashed,
            edits.join(", "),
        ));
    }
    generated.push_str("];\n");
    hashed_index.sort();
    generated.push_str("pub static HASHED: &[(&str, usize)] = &[\n");
    for (hashed, position) in hashed_index {
        generated.push_str(&format!("    ({hashed:?}, {position}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub static TREES: &[(&str, &str)] = &[\n");
    for (tree, hash) in &hashes {
        generated.push_str(&format!("    ({tree:?}, {hash:?}),\n"));
    }
    generated.push_str("];\n");
    generated.push_str("pub(super) static LOCALIZED_SHELL_PAGES: &[(&str, &[u8])] = &[\n");
    let shell = &records[index["/static/shell.html"]];
    for locale in locales.iter().filter(|locale| **locale != SOURCE_LOCALE) {
        let file = output.join(format!("shell-{locale}.html"));
        let served = served_of(shell, &hashes, locale, false);
        write_if_changed(&file, &served);
        generated.push_str(&format!("    ({locale:?}, include_bytes!({file:?})),\n"));
    }
    generated.push_str("];\n");
    // A protected page runs the data-only host declarations before the native
    // DOMContentLoaded handshake, then the lock controller. Its catalog scripts
    // and regular shell bundle (including the live stream) start after local
    // admission.
    generated.push_str("pub(super) static PROTECTED_SHELL_PAGES: &[(&str, &[u8])] = &[\n");
    for locale in locales {
        let served = served_of(shell, &hashes, locale, true);
        let page = std::str::from_utf8(&served).expect("protected shell is UTF-8");
        assert!(page.contains("data-dashboard-covered"));
        assert!(page.contains("<script data-dashboard-boot-before="));
        assert!(page.contains("<script data-dashboard-boot="));
        assert!(!page.contains(r#"data-shell-part="catalog""#));
        assert!(!page.contains(r#"data-shell-part="boot""#));
        let file = output.join(format!("protected-shell-{locale}.html"));
        write_if_changed(&file, &served);
        generated.push_str(&format!("    ({locale:?}, include_bytes!({file:?})),\n"));
    }
    generated.push_str("];\n");
    (shared_statics, generated, compressed_own)
}

/// One name for this build of the dashboard: the journal's version and every
/// embedded shell asset's own hash.
fn server_build(records: &[Record]) -> String {
    let mut digest = Sha256::new();
    digest.update(env!("CARGO_PKG_VERSION").as_bytes());
    digest.update(b"\n");
    for record in records {
        digest.update(record.route.as_bytes());
        digest.update(b"\0");
        digest.update(format!("{:x}", Sha256::digest(&record.bytes)).as_bytes());
        digest.update(b"\n");
    }
    format!("{:x}", digest.finalize())[..16].to_owned()
}

fn shell_message_edits(page: &str, locale: &str) -> Vec<(usize, usize, String)> {
    let hint = "{{journal.window.";
    let mut edits = Vec::new();
    for (start, _) in page.match_indices(hint) {
        let open = start + 2;
        let end = open + page[open..].find("}}").expect("shell message is closed");
        let id = &page[open..end];
        let message = window_message(locale, id);
        let escaped = message
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('…', "&hellip;");
        edits.push((start, end + 2, escaped));
    }
    if locale != SOURCE_LOCALE {
        let start = page.find("<html lang=\"en\"").expect("shell language") + "<html lang=\"".len();
        edits.push((start, start + "en".len(), locale.to_owned()));
    }
    edits
}

fn english_window_message(id: &str) -> String {
    window_message(SOURCE_LOCALE, id)
}

static PSEUDO_EN_FTL: std::sync::OnceLock<String> = std::sync::OnceLock::new();

thread_local! {
    static PSEUDO_EN_BUNDLE: std::cell::RefCell<
        Option<fluent_bundle::FluentBundle<fluent_bundle::FluentResource>>,
    > = const { std::cell::RefCell::new(None) };
}

fn load_pseudo_english_bundle(ftl_path: &Path) {
    let source = fs::read_to_string(ftl_path).unwrap_or_else(|error| {
        panic!(
            "pseudo window en-US.ftl {} is readable: {error}",
            ftl_path.display()
        )
    });
    // Validate syntax immediately so malformed input fails fast at startup.
    let _ = fluent_bundle::FluentResource::try_new(source.clone())
        .unwrap_or_else(|_| panic!("pseudo window en-US.ftl {} parses", ftl_path.display()));
    let _ = PSEUDO_EN_FTL.set(source);
}

fn dotted_to_resource_key(id: &str) -> String {
    let mut out = String::with_capacity(1 + id.len() * 2);
    out.push('m');
    for byte in id.as_bytes() {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

fn window_message(locale: &str, id: &str) -> String {
    let locale = match id {
        "journal.window.network.private.link.portal.cta"
        | "journal.window.network.private.link.needs.subscription.detail" => SOURCE_LOCALE,
        _ => locale,
    };
    if locale == SOURCE_LOCALE
        && let Some(source) = PSEUDO_EN_FTL.get()
    {
        return PSEUDO_EN_BUNDLE.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                let resource = fluent_bundle::FluentResource::try_new(source.clone())
                    .expect("validated pseudo window en-US.ftl parses");
                let lang = "und".parse().expect("und locale parses");
                let mut bundle = fluent_bundle::FluentBundle::new(vec![lang]);
                bundle.set_use_isolating(false);
                bundle
                    .add_resource(resource)
                    .expect("pseudo window resource adds cleanly");
                *slot = Some(bundle);
            }
            let bundle = slot.as_ref().expect("pseudo window bundle initialized");
            let key = dotted_to_resource_key(id);
            let msg = bundle
                .get_message(&key)
                .unwrap_or_else(|| panic!("pseudo window message {id} ({key}) missing"));
            let pattern = msg
                .value()
                .unwrap_or_else(|| panic!("pseudo window message {id} ({key}) has no value"));
            let mut errors = Vec::new();
            let value = bundle.format_pattern(pattern, None, &mut errors);
            assert!(
                errors.is_empty(),
                "pseudo window message {id} format errors: {errors:?}"
            );
            value.into_owned()
        });
    }
    window_catalog::render_dotted_with_options(locale, id, &[], locale != SOURCE_LOCALE)
        .unwrap_or_else(|error| panic!("window catalog message {id} for {locale}: {error:?}"))
}

fn copy_messages(template: &Value, locale: &str) -> Value {
    match template {
        Value::Object(entries) => Value::Object(
            entries
                .iter()
                .map(|(key, value)| (key.clone(), copy_messages(value, locale)))
                .collect(),
        ),
        Value::String(id) if id.starts_with("journal.window.") => {
            Value::String(window_message(locale, id))
        }
        Value::String(id) if id.starts_with("!journal.window.") => {
            Value::String(window_message(SOURCE_LOCALE, &id[1..]))
        }
        Value::Array(values) => Value::Array(
            values
                .iter()
                .map(|value| copy_messages(value, locale))
                .collect(),
        ),
        value => value.clone(),
    }
}
