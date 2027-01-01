// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How the window catalog is cut into parts, on a small catalog in the exact
//! generated form, and what the shell serves of it.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::assets;

mod parts {
    include!("../../../build-support/convey_message_parts.rs");
}

const LOCALES: &[&str] = &["en-US", "fr"];

/// A generated script with these messages, in the compiler's form: texts are
/// numbered across the whole catalog, in name order.
fn generated(messages: &[(&str, [&str; 2])]) -> String {
    let engine = include_str!("../../../../i18n/generated/window/classic/journal-window/api.js");
    let after_table = &engine[engine.find("\nconst BUNDLES = new Map();\n").unwrap()..];
    let mut catalogs = [String::new(), String::new()];
    let mut table = String::new();
    for (index, (id, texts)) in messages.iter().enumerate() {
        let status = id.ends_with(".status");
        let argument = "      { name: \"state\", type: \"string\", min: null, max: null, numericStyle: \"ungrouped\" },\n";
        let shape = if status {
            for (catalog, text) in catalogs.iter_mut().zip(texts) {
                catalog.push_str(&format!(
                    "k{index}v0 = {text} on\n\nk{index}v1 = {text}\n\n"
                ));
            }
            format!(
                "    formatIntent: \"enum\",\n    selectorVar: \"state\",\n    enumValues: [\"on\", \"other\"],\n    \
                 enumDefault: \"other\",\n    variantKeys: {{\n      \"on\": \"k{index}v0\",\n      \"other\": \"k{index}v1\",\n    }},\n    \
                 defaultKey: \"k{index}v1\",\n    arguments: [\n{argument}    ],\n"
            )
        } else {
            for (catalog, text) in catalogs.iter_mut().zip(texts) {
                catalog.push_str(&format!("k{index} = {text}\n\n"));
            }
            "    formatIntent: \"text\",\n    arguments: [\n    ],\n".to_owned()
        };
        table.push_str(&format!(
            "  \"{id}\": {{\n    resourceKey: \"k{index}\",\n{shape}  }},\n"
        ));
    }
    let source = format!(
        "// head\nconst CATALOGS = {{\n\"en-US\": {},\n\"fr\": {},\n}};\n// between\nconst MESSAGES = {{\n{table}}};\n{after_table}",
        Value::from(catalogs[0].as_str()),
        Value::from(catalogs[1].as_str()),
    );
    // The generated catalog is ASCII, with every other character escaped.
    source
        .chars()
        .map(|c| match c {
            c if c.is_ascii() => c.to_string(),
            c => format!("\\u{:04x}", u32::from(c)),
        })
        .collect()
}

const SMALL: &[(&str, [&str; 2])] = &[
    ("journal.window.chrome.menu", ["menu", "menu"]),
    ("journal.window.map.empty", ["no places", "aucun lieu"]),
    (
        "journal.window.map.empty.hint",
        ["add one", "ajoutez-en un"],
    ),
    ("journal.window.map.sync.status", ["map", "carte"]),
    ("journal.window.year.title", ["year", "ann\u{e9}e"]),
];

fn split_fixture(source: &str) -> (String, BTreeMap<String, String>) {
    let (start, rest) = source.split_once("\nconst CATALOGS = {\n").unwrap();
    let (body, end) = rest.split_once("\n};\n").unwrap();
    let resources = serde_json::from_str(&format!("{{{}}}", body.trim_end_matches(','))).unwrap();
    let runtime = format!(
        "{start}\nconst CATALOGS = ((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))[\"journal-window\"] ??= Object.create(null));\n{end}"
    );
    (runtime, resources)
}

fn parse_fixture(source: &str) -> Result<parts::MessageCatalog, String> {
    let (runtime, resources) = split_fixture(source);
    parts::read_message_catalog(&runtime, &resources, LOCALES)
}

fn read(source: &str) -> parts::MessageCatalog {
    parse_fixture(source).unwrap_or_else(|error| panic!("{error}"))
}

/// Every part's file, by language and part, for views that draw their own group.
fn files(source: &str) -> BTreeMap<(String, String), String> {
    let catalog = read(source);
    let views = ["map", "year"].map(|view| {
        let ids = catalog.ids_under(&format!("journal.window.{view}."));
        (view.to_owned(), ids)
    });
    let core = catalog.ids_under("journal.window.chrome.");
    let cut = parts::message_parts(&catalog, core, BTreeMap::from(views)).unwrap();
    LOCALES
        .iter()
        .flat_map(|locale| cut.iter().map(move |(part, ids)| (locale, part, ids)))
        .map(|(locale, part, ids)| {
            (
                ((*locale).to_owned(), part.clone()),
                catalog.part_file(locale, part, ids),
            )
        })
        .collect()
}

fn changed(before: &str, after: &str) -> Vec<(String, String)> {
    let (before, after) = (files(before), files(after));
    assert!(before.keys().eq(after.keys()));
    before
        .into_iter()
        .filter(|(key, text)| after[key] != *text)
        .map(|(key, _)| key)
        .collect()
}

#[test]
fn a_change_reaches_only_the_part_and_language_it_is_in() {
    let owned = |list: &[(&str, &str)]| -> Vec<(String, String)> {
        list.iter()
            .map(|(locale, part)| ((*locale).to_owned(), (*part).to_owned()))
            .collect()
    };
    let before = generated(SMALL);
    assert!(changed(&before, &before).is_empty());

    let mut reworded = SMALL.to_vec();
    reworded[1].1[1] = "aucun endroit";
    assert_eq!(
        changed(&before, &generated(&reworded)),
        owned(&[("fr", "map")])
    );

    // A message ahead of all the others renumbers every generated key after
    // it. Only the part that gains the message may change.
    let mut added = vec![("journal.window.map.area", ["area", "zone"])];
    added.extend_from_slice(SMALL);
    let after = generated(&added);
    assert!(before.contains("resourceKey: \"k0\"") && after.contains("k5 = "));
    assert_eq!(
        changed(&before, &after),
        owned(&[("en-US", "map"), ("fr", "map")])
    );
}

#[test]
fn a_part_names_texts_by_message_and_only_english_carries_arguments() {
    let files = files(&generated(SMALL));
    let part = |locale: &str, name: &str| -> Value {
        serde_json::from_str(&files[&(locale.to_owned(), name.to_owned())]).unwrap()
    };
    let english = part("en-US", "map");
    assert_eq!(
        english["text"]["journal.window.map.sync.status/on"],
        "map on"
    );
    assert_eq!(
        english["text"]["journal.window.map.sync.status/other"],
        "map"
    );
    let listed: Vec<&String> = english["messages"].as_object().unwrap().keys().collect();
    assert_eq!(listed, ["journal.window.map.sync.status"]);
    let french = part("fr", "map");
    assert_eq!(french["locale"], "fr");
    assert!(french.get("messages").is_none());
    assert_eq!(french["text"]["journal.window.map.empty"], "aucun lieu");
    assert!(files.values().all(|text| text.is_ascii()));
    assert_eq!(
        part("fr", "year")["text"]["journal.window.year.title"],
        "ann\u{e9}e"
    );
    assert!(
        files[&("fr".to_owned(), "core".to_owned())]
            .starts_with("(globalThis.__SOLSTONE_I18N_PARTS ??= []).push({")
    );
    assert_eq!(part("fr", "rest")["text"], serde_json::json!({}));
}

#[test]
fn a_file_draws_the_names_it_writes_and_everything_under_them() {
    let catalog = read(&generated(SMALL));
    let named = |source: &str| -> Result<Vec<String>, String> {
        catalog
            .named_in("view.js", source)
            .map(|ids| ids.into_iter().collect())
    };
    assert_eq!(
        named("render('journal.window.map.empty')").unwrap(),
        ["journal.window.map.empty", "journal.window.map.empty.hint"]
    );
    assert_eq!(
        named("render(`journal.window.map.sync.${kind}`)").unwrap(),
        ["journal.window.map.sync.status"]
    );
    assert_eq!(
        named("<h2>{{journal.window.year.title}}</h2>").unwrap(),
        ["journal.window.year.title"]
    );
    assert!(
        named("id.startsWith('journal.window.') ? 1 : 2")
            .unwrap()
            .is_empty()
    );
    for source in [
        "render('journal.window.' + key)",
        "render(['journal.window', key].join('.'))",
        "const PREFIX = 'journal.window.';",
        "render(`journal.window.${view}.title`)",
    ] {
        let error = named(source).unwrap_err();
        assert!(
            error.contains("view.js") && error.contains("alone"),
            "{error}"
        );
    }
    let error = named("render('journal.window.map.gone')").unwrap_err();
    assert!(error.contains("journal.window.map.gone"), "{error}");
}

#[test]
fn a_catalog_in_any_other_form_is_refused() {
    let valid = generated(SMALL);
    read(&valid);
    // Quoted text that looks like a reference is text.
    read(&valid.replacen("k1 = no places", "k1 = { \\\"{k1}\\\" } places", 1));
    let (runtime, resources) = split_fixture(&valid);
    for (from, to, says) in [
        ("const CATALOGS =", "const CATALOG =", "CATALOGS"),
        ("// head", "// héad", "ASCII"),
    ] {
        let broken = runtime.replacen(from, to, 1);
        assert_ne!(broken, runtime);
        let error = parts::read_message_catalog(&broken, &resources, LOCALES).unwrap_err();
        assert!(error.contains(says), "{from} -> {to}: {error}");
    }
    for (from, to, says) in [
        ("\nconst MESSAGES = {\n", "\nlet MESSAGES = {\n", "MESSAGES"),
        (
            "k1 = no places",
            "k9 = no places",
            "don't match the message table",
        ),
        ("k1 = no places", "k0 = no places", "appears twice"),
        (
            "k1 = no places",
            "k1 = { k0 } places",
            "refers to another message",
        ),
        (
            "k1 = no places",
            "k1 = { -term }",
            "refers to another message",
        ),
        ("k1 = no places", "stray places", "unexpected line"),
        ("\"fr\": \"", "\"de\": \"", "not the packaged"),
        (
            "resourceKey: \"k1\"",
            "resourceKey: \"k0\"",
            "belongs to another",
        ),
        (
            "formatIntent: \"text\"",
            "formatIntent: \"html\"",
            "format intent",
        ),
        (
            "formatIntent: \"text\"",
            "formatIntent: textual",
            "bare `textual`",
        ),
        ("formatIntent: \"text\"", "tone: \"calm\"", "doesn't parse"),
        (
            "enumDefault: \"other\"",
            "enumDefault: \"off\"",
            "enum default",
        ),
        (
            "journal.window.map.empty\"",
            "journal.window.chrome.menu\"",
            "twice",
        ),
        (
            "function getBundle(",
            "function getBundles(",
            "message engine",
        ),
        (
            "messageIds: Object.freeze(",
            "ids: Object.freeze(",
            "message engine",
        ),
    ] {
        let broken = valid.replacen(from, to, 1);
        assert_ne!(broken, valid, "{from} is in the catalog");
        let error = parse_fixture(&broken).unwrap_err();
        assert!(error.contains(says), "{from} -> {to}: {error}");
    }
    let catalog = read(&valid);
    for name in ["core", "rest"] {
        let views = BTreeMap::from([(name.to_owned(), BTreeSet::new())]);
        assert!(parts::message_parts(&catalog, BTreeSet::new(), views).is_err());
    }
}

/// The entry table a served shell page carries.
fn table_of(page: &str) -> Value {
    let start =
        page.find("window.__SOL_ENTRY_TABLE__ = ").unwrap() + "window.__SOL_ENTRY_TABLE__ = ".len();
    let end = start + page[start..].find(";\n").unwrap();
    serde_json::from_str(&page[start..end]).unwrap()
}

#[test]
fn a_page_names_its_own_languages_parts_and_no_others() {
    let english = String::from_utf8(assets::served_bytes("/static/shell.html")).unwrap();
    let pages = std::iter::once(("en-US", english.as_str())).chain(
        assets::LOCALIZED_SHELL_PAGES
            .iter()
            .chain(assets::PROTECTED_SHELL_PAGES)
            .map(|(locale, bytes)| (*locale, std::str::from_utf8(bytes).unwrap())),
    );
    let mut seen = 0;
    for (locale, page) in pages {
        seen += 1;
        let own: Vec<&str> = if locale == "en-US" {
            vec!["en-US"]
        } else {
            vec!["en-US", locale]
        };
        assert!(!page.contains("journal-catalog"), "{locale}: whole catalog");
        let table = table_of(page);
        let views = table["views"].as_object().unwrap();
        assert_eq!(views["home"]["messages"], serde_json::json!([]), "{locale}");
        let mut addresses = vec![(parts::REST_PART, &table["restMessages"])];
        addresses.extend(
            views
                .iter()
                .map(|(name, row)| (name.as_str(), &row["messages"])),
        );
        let mut named = 0;
        for (part, row) in addresses {
            let row = row.as_array().unwrap();
            if row.is_empty() {
                continue;
            }
            named += 1;
            assert_eq!(row.len(), own.len(), "{locale} {part}");
            for (address, tag) in row.iter().zip(&own) {
                let record = assets::hashed_record(address.as_str().unwrap()).unwrap();
                assert_eq!(
                    record.path,
                    parts::message_part_route(tag, part),
                    "{locale}"
                );
                assert_eq!(record.content_type, "application/json");
            }
        }
        assert!(named > 20, "{locale}: {named} parts");
    }
    assert_eq!(
        seen,
        2 * solstone_core_journal_config::packaged_locales().len()
    );
}

#[test]
fn every_packaged_language_has_every_part_and_no_other_language_has_one() {
    let mut served: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for record in assets::INVENTORY {
        if let Some(rest) = record.path.strip_prefix("/static/messages/") {
            let (locale, file) = rest.split_once('/').unwrap();
            assert!(served.entry(locale).or_default().insert(file));
        }
    }
    let packaged: BTreeSet<&str> = solstone_core_journal_config::packaged_locales()
        .iter()
        .copied()
        .collect();
    assert_eq!(served.keys().copied().collect::<BTreeSet<_>>(), packaged);
    let english = &served["en-US"];
    assert!(english.contains("core.js") && english.contains("rest.json"));
    for (locale, files) in &served {
        assert_eq!(files, english, "{locale}");
    }
}

/// The point of the parts: a page starts with a small share of the messages.
#[test]
fn a_page_starts_with_a_small_share_of_the_messages() {
    let count = |path: &str| {
        let bytes = assets::served_bytes(path);
        let text = String::from_utf8(bytes).unwrap();
        let json = &text[text.find("{\"").unwrap()..=text.rfind('}').unwrap()];
        let part: Value = serde_json::from_str(json).unwrap();
        part["text"].as_object().unwrap().len()
    };
    let all: usize = assets::INVENTORY
        .iter()
        .filter(|record| record.path.starts_with("/static/messages/en-US/"))
        .map(|record| count(record.path))
        .sum();
    let core = count("/static/messages/en-US/core.js");
    assert!(all > 14_000, "{all} texts in every part");
    assert!(core * 10 < all, "{core} of {all} texts come with the page");
}

/// The build reads each view's own files. A script or fragment it never
/// reaches would draw messages no part was given.
#[test]
fn every_file_that_names_a_message_belongs_to_the_shell_or_a_view() {
    let shell: BTreeSet<&str> = assets::shell_bundle_segments()
        .iter()
        .map(|(_, file)| *file)
        .collect();
    let mut reached: BTreeSet<String> = shell.iter().map(|file| (*file).to_owned()).collect();
    let mut waiting: Vec<String> = crate::registry::shell_registry()
        .apps
        .iter()
        .map(|app| app.workspace_url.clone())
        .chain(["/static/shell.html".to_owned()])
        .collect();
    while let Some(path) = waiting.pop() {
        if !reached.insert(path.clone()) {
            continue;
        }
        let bytes = assets::record(&path).unwrap().source_bytes();
        let text = std::str::from_utf8(&bytes).unwrap();
        waiting.extend(
            crate::asset_cache::reference_spans(text)
                .into_iter()
                .filter_map(|(start, end)| {
                    crate::asset_cache::resolve_reference(&path, &text[start..end])
                })
                .filter(|target| target.ends_with(".js") && assets::record(target).is_some()),
        );
    }
    let generated = |path: &str| {
        path.starts_with("/static/journal-catalog")
            || path.starts_with("/static/messages")
            || path.starts_with("/static/shell.js")
            || path.starts_with("/static/shell-rest.js")
            || path.starts_with("/static/tests/")
    };
    let missed: Vec<&str> = assets::INVENTORY
        .iter()
        .filter(|record| !generated(record.path) && !reached.contains(record.path))
        .filter(|record| {
            std::str::from_utf8(&record.source_bytes())
                .is_ok_and(|text| text.contains("journal.window."))
        })
        .map(|record| record.path)
        // The server fills these in for the reader's language as it sends them.
        .filter(|path| !path.starts_with("/app/import/api/guide/"))
        .collect();
    // Setup loads the complete catalog itself. A page open since before
    // Memories took the transcripts address reads that markup only to see that
    // the journal is another build, and draws none of it.
    assert_eq!(
        missed,
        ["/app/transcripts/workspace", "/init"],
        "files no part covers"
    );
}

/// The build reads a view's files, and a reader gets what the server sends.
/// Markup the server adds to a view as it goes out would name messages that
/// no part was given, so this asks for each view as its page does.
#[tokio::test]
async fn every_view_as_the_server_sends_it_names_only_messages_its_page_has() {
    use tower::ServiceExt;

    let journal = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(journal.path().join("config")).unwrap();
    std::fs::write(
        journal.path().join("config/journal.json"),
        br#"{"setup":{"completed_at":1700000000000},"bundles":{"released":true}}"#,
    )
    .unwrap();
    // Agents is served only where its own routes are, as in the desktop journal.
    let router = crate::router_with_hosted_parent(
        journal.path().to_path_buf(),
        None,
        Some(crate::test_agent_views()),
    );
    let messages = |path: &str| -> BTreeSet<String> {
        if assets::record(path).is_none() {
            return BTreeSet::new();
        }
        let text = String::from_utf8(assets::served_bytes(path)).unwrap();
        let json = &text[text.find("{\"").unwrap()..=text.rfind('}').unwrap()];
        let part: Value = serde_json::from_str(json).unwrap();
        part["text"]
            .as_object()
            .unwrap()
            .keys()
            .map(|key| key.split('/').next().unwrap().to_owned())
            .collect()
    };
    let core = messages("/static/messages/en-US/core.js");
    let marker = regex::Regex::new(r"\{\{!?(journal\.window\.[a-z0-9_.]+)").unwrap();
    let (mut drawn, mut missed) = (0, Vec::new());
    for app in &crate::registry::shell_registry().apps {
        let response = router
            .clone()
            .oneshot(
                axum::http::Request::get(app.workspace_url.as_str())
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), 200, "{}", app.workspace_url);
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        let own = messages(&format!("/static/messages/en-US/{}.json", app.name));
        for name in marker.captures_iter(std::str::from_utf8(&body).unwrap()) {
            drawn += 1;
            if !core.contains(&name[1]) && !own.contains(&name[1]) {
                missed.push(format!("{}: {}", app.name, &name[1]));
            }
        }
    }
    assert!(drawn > 500, "{drawn} messages in the views' markup");
    assert!(missed.is_empty(), "{missed:?}");
}
