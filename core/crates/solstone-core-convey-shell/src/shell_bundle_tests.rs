// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The two-file shell: the bundles, the app table they carry, the build-time
//! compressed copies, and `/api/shell`'s per-request part. Answers go through the
//! same layers a connection serves them with, compression included.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::io::Read;

use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Request, StatusCode, header};
use serde_json::Value;
use tower::ServiceExt;

use crate::assets::{self, AssetKind};
use crate::registry::{served_apps, shell_payload_using, shell_registry, shell_registry_using};

mod bundle {
    include!("../../../build-support/convey_journal_catalog.rs");
    include!("../../../build-support/convey_message_parts.rs");
    include!("../../../build-support/convey_shell_bundle.rs");
    include!("../../../build-support/convey_entry_table.rs");
}

fn established_journal() -> tempfile::TempDir {
    journal_with(br#"{"setup":{"completed_at":1}}"#)
}

/// A journal that shows every view there is, the hidden archive too.
fn released_journal() -> tempfile::TempDir {
    journal_with(br#"{"setup":{"completed_at":1},"bundles":{"released":true}}"#)
}

fn journal_with(settings: &[u8]) -> tempfile::TempDir {
    let journal = tempfile::tempdir().unwrap();
    std::fs::create_dir(journal.path().join("config")).unwrap();
    std::fs::write(journal.path().join("config/journal.json"), settings).unwrap();
    journal
}

fn served(journal: &std::path::Path) -> Router {
    solstone_core_convey_http::serve::common_layers(crate::router(journal.to_owned()))
}

async fn get(
    app: &Router,
    path: &str,
    headers: &[(&str, &str)],
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let mut request =
        Request::get(path).extension(solstone_core_convey_http::identity::AccessBasis::Localhost);
    for (name, value) in headers {
        request = request.header(*name, *value);
    }
    let response = app
        .clone()
        .oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let headers = response.headers().clone();
    let body = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (status, headers, body)
}

fn gunzip(bytes: &[u8]) -> Vec<u8> {
    let mut plain = Vec::new();
    flate2::read::GzDecoder::new(bytes)
        .read_to_end(&mut plain)
        .expect("a gzip body");
    plain
}

fn one_line_per_header(path: &str, headers: &HeaderMap) {
    for name in headers.keys() {
        let lines: Vec<_> = headers.get_all(name).iter().collect();
        assert_eq!(lines.len(), 1, "{path} repeats {name}: {lines:?}");
    }
}

fn source(path: &str) -> Cow<'static, str> {
    match assets::record(path).unwrap().source_bytes() {
        Cow::Borrowed(bytes) => Cow::Borrowed(std::str::from_utf8(bytes).unwrap()),
        Cow::Owned(bytes) => Cow::Owned(String::from_utf8(bytes).unwrap()),
    }
}

/// The served address of the messages a page starts with, in one language.
fn core_messages(locale: &str) -> &'static str {
    assets::record(&bundle::message_part_route(locale, bundle::CORE_PART))
        .unwrap()
        .hashed
        .unwrap()
}

fn message_engine() -> &'static str {
    assets::record(bundle::MESSAGE_ENGINE)
        .unwrap()
        .hashed
        .unwrap()
}

fn files_of<'a>(tags: &'a [bundle::BundledTag], which: &str) -> Vec<&'a bundle::BundledTag> {
    tags.iter()
        .filter(|tag| bundle::script_bundle_of(tag) == which)
        .collect()
}

fn assert_bundle_holds(text: &str, files: &[&bundle::BundledTag]) {
    let mut cursor = 0;
    for tag in files {
        let banner = format!("/* file: {} */\n", tag.path);
        assert_eq!(text.matches(&banner).count(), 1, "{}", tag.path);
        let at = text[cursor..]
            .find(&banner)
            .unwrap_or_else(|| panic!("{} is out of order", tag.path))
            + cursor;
        let body = bundle::bundled_script(&tag.path, &source(&tag.path)).unwrap();
        let body_at = text[at..]
            .find(&body)
            .unwrap_or_else(|| panic!("{} isn't in the bundle whole", tag.path))
            + at;
        cursor = body_at + body.len();
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let table_start = text.find("var segments = [").unwrap() + "var segments = ".len();
    let table_end = table_start + text[table_start..].find("];").unwrap() + 1;
    let table: Vec<(usize, String)> = serde_json::from_str(&text[table_start..table_end]).unwrap();
    assert_eq!(table.len(), files.len());
    for ((line, name), tag) in table.iter().zip(files) {
        assert_eq!(format!("/{name}"), tag.path);
        // Every line of code is on the line the file has it on.
        let segment = source(&tag.path);
        let mut kept = 0;
        for (offset, own) in segment.split('\n').enumerate() {
            let bundled = lines[line - 1 + offset];
            if bundled == own {
                kept += usize::from(!own.trim().is_empty());
            } else {
                assert!(bundled.is_empty() || offset + 1 == segment.split('\n').count());
            }
        }
        assert!(kept > 0, "{name}");
    }
}

#[test]
fn the_bundles_hold_the_shell_page_files_in_order_one_banner_each() {
    let page = source("/static/shell.html");
    let tags = bundle::shell_page_tags(&page).unwrap();
    bundle::validate_shell_catalog_tags(&tags.catalog).unwrap();
    let boot = files_of(&tags.scripts, bundle::SHELL_SCRIPT_BUNDLE);
    let rest = files_of(&tags.scripts, bundle::SHELL_REST_BUNDLE);
    assert!(boot.len() >= 20 && !rest.is_empty() && tags.styles.len() == 3);
    let script = source("/static/shell.js");
    let rest_script = source("/static/shell-rest.js");
    assert_bundle_holds(&script, &boot);
    assert_bundle_holds(&rest_script, &rest);
    assert!(script.contains("SOL_SHELL_REGISTRY"));
    assert!(!rest_script.contains("SOL_SHELL_REGISTRY"));
    assert!(!script.contains("/* file: /static/journal-catalog.js */"));
    assert!(!script.contains("/* file: /static/journal-catalog/"));
    assert!(!script.contains("/* file: /static/messages"));
    for (_, file) in assets::shell_bundle_segments() {
        assert!(
            !file.starts_with("/static/journal-catalog") && !file.starts_with("/static/messages"),
            "split catalog asset {file} must not be embedded in shell bundles"
        );
    }
    assert!(!script.contains("/* file: /static/sunarc.js */"));
    assert!(rest_script.contains("/* file: /static/sunarc.js */"));
    let mut cursor = 0;
    let style = source("/static/shell.css");
    for tag in &tags.styles {
        let banner = format!("/* file: {} */\n", tag.path);
        assert_eq!(style.matches(&banner).count(), 1, "{}", tag.path);
        let at = style[cursor..]
            .find(&banner)
            .unwrap_or_else(|| panic!("{} is out of order", tag.path))
            + cursor;
        let body = bundle::bundled_stylesheet(&tag.path, &source(&tag.path)).unwrap();
        let body_at = style[at..]
            .find(&body)
            .unwrap_or_else(|| panic!("{} isn't in the bundle whole", tag.path))
            + at;
        cursor = body_at + body.len();
    }
}

#[test]
fn a_bundled_file_loses_its_comment_lines_and_nothing_else() {
    let script = "// SPDX-License-Identifier: X\n// why\nlet a = 1; // beside\n  /* one\n\n     two */  \n\
         const t = `\n// text\n/* text */\n${ /* in */ a}`;\n/*! notice */\nconst r = /\\/\\/ x/;\n\
         const s = '// text'; /* a */ let b = a /* b\n */ + 1;\n// last";
    assert_eq!(
        bundle::bundled_script("a.js", script).unwrap(),
        "// SPDX-License-Identifier: X\n\nlet a = 1; // beside\n\n\n\n\
         const t = `\n// text\n/* text */\n${ /* in */ a}`;\n/*! notice */\nconst r = /\\/\\/ x/;\n\
         const s = '// text'; /* a */ let b = a /* b\n */ + 1;\n"
    );
    let style = "/* Copyright X */\n/* why\n   so */\n.a { color: red; /* beside */ }\n  /* b */\n\
         .b::after { content: '/* text */'; }\n";
    assert_eq!(
        bundle::bundled_stylesheet("a.css", style).unwrap(),
        "/* Copyright X */\n\n\n.a { color: red; /* beside */ }\n\n\
         .b::after { content: '/* text */'; }\n"
    );
}

#[test]
fn the_served_shell_page_loads_the_two_bundles_and_keeps_its_inline_scripts() {
    let page = String::from_utf8(assets::served_bytes("/static/shell.html")).unwrap();
    let en_catalog = core_messages("en-US");
    let catalog_runtime = message_engine();
    let script = assets::record("/static/shell.js").unwrap().hashed.unwrap();
    let rest = assets::record("/static/shell-rest.js")
        .unwrap()
        .hashed
        .unwrap();
    let style = assets::record("/static/shell.css").unwrap().hashed.unwrap();
    assert_eq!(page.matches("<script src=").count(), 3, "{page}");
    assert_eq!(page.matches("rel=\"stylesheet\"").count(), 1, "{page}");
    let en_tag =
        format!("<script src=\"{en_catalog}\" defer data-shell-part=\"catalog\"></script>");
    let runtime_tag =
        format!("<script src=\"{catalog_runtime}\" defer data-shell-part=\"catalog\"></script>");
    let boot_tag = format!("<script src=\"{script}\" defer data-shell-part=\"boot\"></script>");
    let en_at = page.find(&en_tag).expect("en-US catalog tag");
    let runtime_at = page.find(&runtime_tag).expect("catalog runtime tag");
    let boot_at = page.find(&boot_tag).expect("boot script tag");
    assert!(en_at < runtime_at && runtime_at < boot_at);
    for locale in solstone_core_journal_config::packaged_locales()
        .iter()
        .copied()
        .filter(|locale| *locale != "en-US")
    {
        assert!(
            !page.contains(&format!("/messages/{locale}/")),
            "English shell must not name {locale} messages"
        );
    }
    assert!(!page.contains("{{journal.window."));
    assert!(page.contains("data-boot-error-heading="));
    assert!(page.contains("data-boot-error-desc="));
    assert!(page.contains("data-boot-error-retry="));
    let rest_tag = format!("<script data-shell-part=\"rest\" data-src=\"{rest}\"></script>");
    assert!(page.contains(&rest_tag), "{page}");
    assert!(!rest_tag.contains(" src="));
    assert!(page.contains(&format!("<link rel=\"stylesheet\" href=\"{style}\">")));
    // The cross-document opt-in stays in the document, ahead of the bundled
    // sheet. A sheet that is parsed but not yet active is not seen when the
    // new page is revealed, and the transition then rejects with no object.
    let opt_in = page.find("@view-transition { navigation: auto; }").unwrap();
    let sheet = page.find("rel=\"stylesheet\"").unwrap();
    assert!(page[..opt_in].contains("<style>"));
    assert!(opt_in < sheet);
    let source = source("/static/shell.html");
    assert_eq!(
        page.matches("<script>").count(),
        source.matches("<script>").count(),
        "every inline script stays"
    );
    // The stylesheet bundle sits where the first stylesheet was, and the
    // catalog + script bundle where the scripts were.
    assert!(page.find(style).unwrap() < page.find("rel=\"icon\"").unwrap());
    assert!(boot_at < page.find("</head>").unwrap());
}

#[tokio::test]
async fn localized_shell_pages_load_only_english_and_their_own_catalog_over_http() {
    let en_catalog = core_messages("en-US");
    let catalog_runtime = message_engine();
    let boot_js = assets::record("/static/shell.js").unwrap().hashed.unwrap();
    let rest_js = assets::record("/static/shell-rest.js")
        .unwrap()
        .hashed
        .unwrap();
    let all_locales = solstone_core_journal_config::packaged_locales();
    let english_shell = String::from_utf8(assets::served_bytes("/static/shell.html")).unwrap();
    let english_heading_attr = english_shell
        .split("data-boot-error-heading=\"")
        .nth(1)
        .and_then(|s| s.split('"').next())
        .expect("English shell has boot error heading");

    for (locale, bytes) in assets::LOCALIZED_SHELL_PAGES {
        let page = std::str::from_utf8(bytes).expect("localized shell UTF-8");
        let locale_hashed = core_messages(locale);
        assert_eq!(page.matches("<script src=").count(), 4, "{locale}");
        let en_at = page
            .find(&format!(
                "<script src=\"{en_catalog}\" defer data-shell-part=\"catalog\"></script>"
            ))
            .unwrap_or_else(|| panic!("{locale} missing en-US catalog"));
        let loc_at = page
            .find(&format!(
                "<script src=\"{locale_hashed}\" defer data-shell-part=\"catalog\"></script>"
            ))
            .unwrap_or_else(|| panic!("{locale} missing {locale} catalog"));
        let runtime_at = page
            .find(&format!(
                "<script src=\"{catalog_runtime}\" defer data-shell-part=\"catalog\"></script>"
            ))
            .unwrap_or_else(|| panic!("{locale} missing catalog runtime"));
        let boot_at = page
            .find(&format!(
                "<script src=\"{boot_js}\" defer data-shell-part=\"boot\"></script>"
            ))
            .unwrap_or_else(|| panic!("{locale} missing boot bundle"));
        assert!(
            en_at < loc_at && loc_at < runtime_at && runtime_at < boot_at,
            "{locale} script order"
        );
        assert!(
            page.contains(&format!(
                "<script data-shell-part=\"rest\" data-src=\"{rest_js}\"></script>"
            )),
            "{locale} missing rest placeholder"
        );
        for other in all_locales
            .iter()
            .copied()
            .filter(|other| *other != "en-US" && other != locale)
        {
            assert!(
                !page.contains(&format!("/messages/{other}/")),
                "{locale} must not load {other}"
            );
        }
        assert!(
            !page.contains("{{journal.window."),
            "{locale} has unresolved template token"
        );
        for attr in [
            "data-boot-error-heading=\"",
            "data-boot-error-desc=\"",
            "data-boot-error-retry=\"",
        ] {
            let value = page
                .split(attr)
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("");
            assert!(!value.is_empty(), "{locale} missing {attr}");
        }
        let heading = page
            .split("data-boot-error-heading=\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap();
        assert_ne!(
            heading, english_heading_attr,
            "{locale} boot error heading should be localized"
        );
    }

    let journal = established_journal();
    let app = served(journal.path());
    let (status, _, body) = get(&app, "/app/home/", &[("x-solstone-locale", "my")]).await;
    assert_eq!(status, StatusCode::OK);
    let page = std::str::from_utf8(&body).unwrap();
    let my_hashed = core_messages("my");
    let expected = [en_catalog, my_hashed, catalog_runtime, boot_js];
    let positions: Vec<usize> = expected
        .iter()
        .map(|url| {
            page.find(url)
                .unwrap_or_else(|| panic!("served my shell missing {url}"))
        })
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{positions:?}");
    for url in expected {
        let (status, headers, _) = get(&app, url, &[("accept-encoding", "gzip")]).await;
        assert_eq!(status, StatusCode::OK, "GET {url}");
        assert_eq!(
            headers[header::CACHE_CONTROL],
            "public, max-age=31536000, immutable",
            "{url}"
        );
    }
}

#[tokio::test]
async fn unestablished_init_page_scripts_are_served_without_session_redirect() {
    let unestablished = tempfile::tempdir().unwrap();
    let app = served(unestablished.path());
    let (status, _, body) = get(&app, "/init", &[("x-solstone-locale", "my")]).await;
    assert_eq!(status, StatusCode::OK);
    let html = std::str::from_utf8(&body).unwrap();
    let en_at = html
        .find(r#"<script src="/static/journal-catalog/en-US.js"></script>"#)
        .expect("/init loads en-US catalog");
    let my_at = html
        .find(r#"<script src="/static/journal-catalog/my.js"></script>"#)
        .expect("/init loads my catalog");
    let runtime_at = html
        .find(r#"<script src="/static/journal-catalog.js"></script>"#)
        .expect("/init loads catalog runtime");
    assert!(en_at < my_at && my_at < runtime_at);
    let script_tag = regex::Regex::new(r#"(?i)<script\b[^>]*\bsrc="([^"]+)""#).unwrap();
    let srcs: Vec<&str> = script_tag
        .captures_iter(html)
        .map(|capture| capture.get(1).unwrap().as_str())
        .collect();
    assert!(srcs.len() >= 7, "expected /init scripts, got {srcs:?}");
    for src in srcs {
        let (status, _, script_bytes) = get(&app, src, &[]).await;
        assert_eq!(status, StatusCode::OK, "unestablished GET {src}");
        assert!(!script_bytes.is_empty(), "{src} is non-empty");
    }
}

#[test]
fn journal_catalog_assets_are_ascii_compressed_only_and_split_fails_closed() {
    use crate::assets::AssetPayload;

    let packaged: BTreeSet<&str> = solstone_core_journal_config::packaged_locales()
        .iter()
        .copied()
        .collect();
    let embedded_locale_routes: BTreeSet<&str> = assets::INVENTORY
        .iter()
        .filter_map(|record| {
            record
                .path
                .strip_prefix("/static/journal-catalog/")
                .and_then(|rest| rest.strip_suffix(".js"))
        })
        .collect();
    assert_eq!(embedded_locale_routes, packaged);

    for path in std::iter::once("/static/journal-catalog.js".to_owned()).chain(
        packaged
            .iter()
            .map(|locale| bundle::journal_catalog_locale_route(locale)),
    ) {
        let record = assets::record(&path).unwrap_or_else(|| panic!("{path} in INVENTORY"));
        assert_eq!(record.tree, Some("/static#journal-catalog"), "{path}");
        let embedded = assets::lookup(&path).unwrap_or_else(|| panic!("{path} embedded"));
        assert!(
            matches!(embedded.payload, AssetPayload::Gzip { .. }),
            "{path} must use compressed-only storage"
        );
        let plain = embedded.bytes();
        assert!(
            plain.is_ascii(),
            "{path} must remain strictly ASCII for Safari admission"
        );
    }

    let script = "((globalThis.__SOLSTONE_I18N_CATALOGS ??= Object.create(null))[\"journal-window\"] ??= Object.create(null))[\"fr\"] = \"k0 = salut\";\n";
    assert_eq!(
        bundle::catalog_resource("fr", script).unwrap(),
        "k0 = salut"
    );
    assert!(bundle::catalog_resource("en-US", script).is_err());
    assert!(bundle::catalog_resource("fr", &script.replace("salut", "été")).is_err());

    // shell_page_tags must reject catalog scripts placed after boot or rest.
    let catalog_after_boot = "<link rel=\"stylesheet\" href=\"/static/app.css\">\n\
        <script src=\"/static/error-handler.js\" defer data-shell-part=\"boot\"></script>\n\
        <script src=\"/static/journal-catalog.js\" defer data-shell-part=\"catalog\"></script>\n";
    assert!(bundle::shell_page_tags(catalog_after_boot).is_err());
    let catalog_after_rest = "<link rel=\"stylesheet\" href=\"/static/app.css\">\n\
        <script src=\"/static/sunarc.js\" defer data-shell-part=\"rest\"></script>\n\
        <script src=\"/static/journal-catalog.js\" defer data-shell-part=\"catalog\"></script>\n";
    assert!(bundle::shell_page_tags(catalog_after_rest).is_err());

    // validate_shell_catalog_tags must reject extra or reordered catalog tags.
    let mk_tag = |path: &str| bundle::BundledTag {
        start: 0,
        end: 0,
        path: path.to_owned(),
        media: None,
        part: "catalog".to_owned(),
    };
    assert!(
        bundle::validate_shell_catalog_tags(&[
            mk_tag("/static/messages/en-US/core.js"),
            mk_tag("/static/messages.js"),
            mk_tag("/static/extra.js"),
        ])
        .is_err()
    );
    assert!(
        bundle::validate_shell_catalog_tags(&[
            mk_tag("/static/messages.js"),
            mk_tag("/static/messages/en-US/core.js"),
        ])
        .is_err()
    );
}

// A host opens a page out of sight, or draws its window buttons over it, only
// when the document itself says it can. It is the build's word, so every form of
// the document has it and nothing else does. A `304` has no type: the page the
// host keeps has its own.
#[tokio::test]
async fn every_form_of_the_dashboard_document_says_what_a_host_can_do_with_it() {
    let contracts: Vec<serde_json::Value> = [
        include_str!("../../../../contracts/journal-web-host/continuity.json"),
        include_str!("../../../../contracts/journal-web-host/window.json"),
    ]
    .into_iter()
    .map(|contract| serde_json::from_str(contract).unwrap())
    .collect();
    let names: Vec<&str> = contracts
        .iter()
        .map(|contract| contract["shellParameter"].as_str().unwrap())
        .collect();
    let marked = contracts.iter().zip(&names).fold(
        "text/html; charset=utf-8".to_owned(),
        |marked, (contract, name)| {
            let value = contract["shellParameterValue"].as_str().unwrap();
            format!("{marked}; {name}={value}")
        },
    );
    let journal = established_journal();
    let app = served(journal.path());
    let says = |headers: &HeaderMap| {
        headers
            .get_all(header::CONTENT_TYPE)
            .iter()
            .map(|value| value.to_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };

    let (_, headers, _) = get(&app, "/app/home/", &[]).await;
    let tag = headers[header::ETAG].to_str().unwrap().to_owned();
    for path in [
        "/",
        "/app/home/",
        "/app/settings/",
        "/app/memories/20260101",
    ] {
        for (locale, _) in assets::PROTECTED_SHELL_PAGES {
            let (status, headers, _) = get(&app, path, &[("x-solstone-locale", *locale)]).await;
            assert_eq!(status, StatusCode::OK, "{path} {locale}");
            assert_eq!(says(&headers), [marked.as_str()], "{path} {locale}");
        }
        for encoding in ["gzip", "br"] {
            let (_, headers, _) = get(&app, path, &[("accept-encoding", encoding)]).await;
            assert_eq!(says(&headers), [marked.as_str()], "{path} {encoding}");
        }
        let (status, headers, _) = get(&app, path, &[("if-none-match", &tag)]).await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{path}");
        assert_eq!(says(&headers), [marked.as_str()], "{path} held");
    }
    for path in [
        "/app/home",
        "/app/home/workspace",
        "/static/app.js",
        "/api/shell",
        "/static/no-such-file.js",
    ] {
        let (_, headers, _) = get(&app, path, &[]).await;
        assert!(
            says(&headers)
                .iter()
                .all(|value| names.iter().all(|name| !value.contains(name))),
            "{path}"
        );
    }

    std::fs::write(
        journal.path().join("config/journal.json"),
        serde_json::json!({
            "setup": {"completed_at": 1},
            "dashboard_lock": {
                "revision": "0123456789abcdef0123456789abcdef",
                "timeout_seconds": 300,
                "verifier": format!("$argon2id$v=19$m=19456,t=2,p=1${}${}", "A".repeat(22), "A".repeat(43)),
            }
        })
        .to_string(),
    )
    .unwrap();
    for (locale, _) in assets::PROTECTED_SHELL_PAGES {
        let (status, headers, page) = get(&app, "/", &[("x-solstone-locale", *locale)]).await;
        assert_eq!(status, StatusCode::OK, "{locale}");
        assert!(
            std::str::from_utf8(&page)
                .unwrap()
                .contains("data-dashboard-covered"),
            "{locale}: the page that asks for the PIN"
        );
        assert_eq!(says(&headers), [marked.as_str()], "{locale} with a PIN");
    }
    // A journal that shows itself read-only refuses the page, and says nothing.
    let demo = crate::read_only_router(journal.path().to_owned(), None, vec![]);
    let (status, headers, _) = get(&demo, "/", &[("host", "localhost")]).await;
    assert_eq!(status, StatusCode::FORBIDDEN);
    assert!(
        says(&headers)
            .iter()
            .all(|value| names.iter().all(|name| !value.contains(name)))
    );
}

#[tokio::test]
async fn dashboard_documents_recheck_pin_policy_before_using_any_cached_shell() {
    let journal = established_journal();
    let config = journal.path().join("config/journal.json");
    let app = served(journal.path());
    let (_, previous, _) = get(&app, "/", &[("x-solstone-locale", "en-US")]).await;
    let old_tag = previous[header::ETAG].to_str().unwrap();
    // Check every packaged language and the existing fallback for an
    // unbundled preference. Only English is packaged in the source build.
    let mut languages: BTreeSet<&str> = assets::PROTECTED_SHELL_PAGES
        .iter()
        .map(|(language, _)| *language)
        .collect();
    languages.insert("fr");
    assert_eq!(assets::record("/static/shell.html").unwrap().hashed, None);

    // A valid policy shape with a synthetic verifier. No identifying data.
    let mut settings = serde_json::json!({
        "setup": {"completed_at": 1},
        "dashboard_lock": {
            "revision": "0123456789abcdef0123456789abcdef",
            "timeout_seconds": 300,
            "verifier": format!("$argon2id$v=19$m=19456,t=2,p=1${}${}", "A".repeat(22), "A".repeat(43)),
        }
    });
    std::fs::write(&config, settings.to_string()).unwrap();
    for path in [
        "/",
        "/app/import/?selected=one",
        "/app/settings/",
        "/static/shell.html",
    ] {
        for locale in &languages {
            let (status, headers, bytes) = get(
                &app,
                path,
                &[("if-none-match", old_tag), ("x-solstone-locale", *locale)],
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(
                headers[header::CACHE_CONTROL]
                    .to_str()
                    .unwrap()
                    .contains("no-store")
            );
            assert!(!headers.contains_key(header::ETAG));
            let page = std::str::from_utf8(&bytes).unwrap();
            let en_catalog = core_messages("en-US");
            let catalog_runtime = message_engine();
            let boot_js = assets::record("/static/shell.js").unwrap().hashed.unwrap();
            let rest_js = assets::record("/static/shell-rest.js")
                .unwrap()
                .hashed
                .unwrap();
            let host_js = assets::record("/static/journal-web-host.js")
                .unwrap()
                .hashed
                .unwrap();
            let lock_js = assets::record("/static/dashboard-lock.js")
                .unwrap()
                .hashed
                .unwrap();
            assert!(page.contains(r#"data-solstone-shell="spa" data-dashboard-covered"#));
            assert!(page.contains("@view-transition { navigation: none; }"));
            assert_eq!(page.matches("<script src=").count(), 2, "{path} {locale}");
            let host_at = page
                .find(&format!("<script src=\"{host_js}\" defer></script>"))
                .expect("protected host script");
            let lock_at = page
                .find(&format!("<script src=\"{lock_js}\" defer></script>"))
                .expect("protected lock script");
            assert!(host_at < lock_at);
            let mut expected_before = vec![en_catalog];
            let negotiated = crate::window_catalog::packaged_locale(Some(locale));
            if negotiated != "en-US" {
                expected_before.push(core_messages(negotiated));
            }
            expected_before.push(catalog_runtime);
            assert_eq!(
                page.matches("<script data-dashboard-boot-before=").count(),
                expected_before.len(),
                "{path} {locale}"
            );
            let mut cursor = lock_at;
            for url in &expected_before {
                let tag = format!("<script data-dashboard-boot-before=\"{url}\"></script>");
                let at = page
                    .find(&tag)
                    .unwrap_or_else(|| panic!("{path} {locale} missing {tag}"));
                assert!(at > cursor, "{path} {locale} ordering for {url}");
                cursor = at;
            }
            let boot_tag = format!("<script data-dashboard-boot=\"{boot_js}\"></script>");
            let boot_at = page
                .find(&boot_tag)
                .unwrap_or_else(|| panic!("{path} {locale} missing {boot_tag}"));
            assert!(boot_at > cursor);
            assert!(page.contains(&format!(
                "<script data-shell-part=\"rest\" data-src=\"{rest_js}\"></script>"
            )));
            assert!(!page.contains(r#"defer data-shell-part="catalog""#));
            assert!(!page.contains(r#"defer data-shell-part="boot""#));
        }
    }
    let demo = crate::read_only_router(journal.path().to_owned(), None, vec![]);
    assert_eq!(
        get(&demo, "/", &[("host", "localhost")]).await.0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        get(&demo, "/api/shell", &[("host", "localhost")]).await.0,
        StatusCode::OK
    );
    let write = demo
        .oneshot(
            Request::post("/api/shell/pins")
                .header(header::HOST, "localhost")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(write.status(), StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(write.headers()[header::ALLOW], "GET, HEAD");
    let reason: Value = serde_json::from_slice(
        &axum::body::to_bytes(write.into_body(), usize::MAX)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(reason["reason_code"], "read_only");
    // A malformed private section stays behind the cover and can be reset locally.
    settings["dashboard_lock"] = Value::Null;
    std::fs::write(&config, settings.to_string()).unwrap();
    let (_, _, bytes) = get(&app, "/", &[]).await;
    assert!(
        std::str::from_utf8(&bytes)
            .unwrap()
            .contains("<script data-dashboard-boot=")
    );
    settings.as_object_mut().unwrap().remove("dashboard_lock");
    std::fs::write(&config, settings.to_string()).unwrap();
    assert_eq!(
        get(&app, "/", &[("if-none-match", old_tag)]).await.0,
        StatusCode::NOT_MODIFIED
    );
}

#[test]
fn the_bundles_and_their_maps_are_files_of_the_shell_tree() {
    // Their bytes are in the tree's hash, so a changed bundle changes it.
    for path in [
        "/static/shell.js",
        "/static/shell-rest.js",
        "/static/shell.css",
        "/static/shell.js.map",
        "/static/shell-rest.js.map",
    ] {
        assert_eq!(
            assets::record(path).unwrap().tree,
            Some("/static"),
            "{path}"
        );
    }
}

#[test]
fn the_lexer_refuses_what_it_cannot_read_and_names_the_file_and_line() {
    for (source, says) in [
        ("var a = 'open;\n", "a.js:1: a string never ends"),
        (
            "function f() {\n  return 1;\n",
            "a.js:1: a bracket opened here never closes",
        ),
        (
            "var a = [1, 2);\n",
            "a.js:1: ')' closes the '[' opened on line 1",
        ),
        ("/* never closed\n", "a.js:1: a comment never ends"),
        ("var t = `a ${b\n", "a.js:1: a template"),
        ("var r = /abc\n", "a.js:1: a regular expression never ends"),
        ("if (a) {}\n/b/.test(c);\n", "a.js:2: can't tell"),
        ("a++ / 2;\n", "a.js:1: can't tell"),
        ("var \\u0061 = 1;\n", "a.js:1: a character"),
        ("const { a, b } = c;\n", "a.js:1: a top-level destructuring"),
    ] {
        let error = bundle::script_facts("a.js", source).unwrap_err();
        assert!(error.starts_with(says), "{source:?}: {error}");
    }
}

#[test]
fn the_lexer_finds_every_top_level_name_and_strictness() {
    let facts = bundle::script_facts(
        "a.js",
        "// note\n'use strict';\nfunction one() { var inner = 1; }\nasync function two() {}\n\
         class Three {}\nvar four = 4, five = { a: 1 }, six;\nlet seven = (x) => x / 2\n\
         const eight = /a\\/b/g;\nif (four) /x/.test('x');\n(function () { var hidden; })();\n\
         var nine = `t ${one()} ${`n ${2}`}`;\n",
    )
    .unwrap();
    assert!(facts.strict);
    assert_eq!(
        facts.top_level,
        [
            "one", "two", "Three", "four", "five", "six", "seven", "eight", "nine"
        ]
    );
    assert!(
        !bundle::script_facts("b.js", "(function(){ 'use strict'; })();\n")
            .unwrap()
            .strict
    );
}

#[test]
fn the_bundle_refuses_a_shared_or_reserved_top_level_name() {
    let tag = |path: &str| bundle::BundledTag {
        start: 0,
        end: 0,
        path: path.to_owned(),
        media: None,
        part: "boot".to_owned(),
    };
    let twice = [
        (tag("/static/a.js"), "var shared = 1;\n".to_owned()),
        (tag("/static/b.js"), "function shared() {}\n".to_owned()),
    ];
    let error = bundle::script_bundle(&twice, "", "m").err().unwrap();
    assert!(error.contains("shared"), "{error}");
    // Built apart, each file is fine. The page check is what still refuses
    // the name, which is how the two bundles are produced.
    assert!(bundle::script_bundle(&twice[..1], "", "m").is_ok());
    assert!(bundle::script_bundle(&twice[1..], "", "m").is_ok());
    let across = bundle::refuse_shared_top_level_names(&twice).err().unwrap();
    assert!(across.contains("shared"), "{across}");
    let reserved = [(tag("/static/a.js"), "var location = 1;\n".to_owned())];
    assert!(bundle::script_bundle(&reserved, "", "m").is_err());
}

#[test]
fn a_stylesheet_with_a_media_query_keeps_it_and_its_place() {
    let tags = bundle::shell_page_tags(&source("/static/shell.html")).unwrap();
    let dark = tags
        .styles
        .iter()
        .position(|tag| tag.path == "/static/tokens-dark.css")
        .unwrap();
    assert_eq!(
        tags.styles[dark].media.as_deref(),
        Some("(prefers-color-scheme: dark)")
    );
    let style = source("/static/shell.css");
    let tokens = style.find("/* file: /static/tokens.css */").unwrap();
    let wrapped = style
        .find("/* file: /static/tokens-dark.css */\n@media (prefers-color-scheme: dark) {\n")
        .unwrap();
    let app = style.find("/* file: /static/app.css */").unwrap();
    assert!(tokens < wrapped && wrapped < app);
    let error = bundle::check_stylesheet("a.css", "@import url(b.css);\n").unwrap_err();
    assert!(error.contains("@import"), "{error}");
    assert!(bundle::check_stylesheet("a.css", "a { color: red;\n").is_err());
}

fn assert_source_map(script_path: &str, map_path: &str, which: &str) {
    let map_text = source(map_path);
    let map: Value = serde_json::from_str(&map_text).unwrap();
    let sources: Vec<&str> = map["sources"]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| value.as_str().unwrap())
        .collect();
    let shell_html = source("/static/shell.html");
    let tags = bundle::shell_page_tags(&shell_html).unwrap();
    let paths: Vec<&str> = tags
        .scripts
        .iter()
        .filter(|tag| bundle::script_bundle_of(tag) == which)
        .map(|tag| tag.path.as_str())
        .collect();
    assert_eq!(sources, paths, "{map_path}");
    // Decode: every mapped line names a file and a line holding the same text.
    let script_text = source(script_path);
    let lines: Vec<&str> = script_text.split('\n').collect();
    let decode = |segment: &str| -> Vec<i64> {
        let mut values = Vec::new();
        let (mut value, mut shift) = (0i64, 0);
        for c in segment.bytes() {
            let digit = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"
                .iter()
                .position(|d| *d == c)
                .unwrap() as i64;
            value += (digit & 31) << shift;
            if digit & 32 == 0 {
                values.push(if value & 1 == 1 {
                    -(value >> 1)
                } else {
                    value >> 1
                });
                value = 0;
                shift = 0;
            } else {
                shift += 5;
            }
        }
        values
    };
    // Split each file once: looking a line up from the top of its file for
    // every mapped line made this the slowest unit test in the workspace.
    let original_texts: Vec<String> = sources
        .iter()
        .map(|path| bundle::bundled_script(path, &source(path)).unwrap())
        .collect();
    let originals: Vec<Vec<&str>> = original_texts
        .iter()
        .map(|text| text.split('\n').collect())
        .collect();
    let (mut file, mut line) = (0i64, 0i64);
    let mut mapped = 0;
    for (index, segment) in map["mappings"].as_str().unwrap().split(';').enumerate() {
        if segment.is_empty() {
            continue;
        }
        let values = decode(segment);
        file += values[1];
        line += values[2];
        let original = originals[file as usize][line as usize];
        assert_eq!(lines[index], original, "bundle line {}", index + 1);
        mapped += 1;
    }
    let source_lines: usize = original_texts
        .iter()
        .map(|text| text.matches('\n').count())
        .sum();
    assert!(
        mapped * 2 > source_lines,
        "{script_path} mapped {mapped} of {source_lines} source lines"
    );
}

#[test]
fn the_source_map_maps_each_bundle_line_to_its_file_line() {
    assert_source_map(
        "/static/shell.js",
        "/static/shell.js.map",
        bundle::SHELL_SCRIPT_BUNDLE,
    );
    assert_source_map(
        "/static/shell-rest.js",
        "/static/shell-rest.js.map",
        bundle::SHELL_REST_BUNDLE,
    );
}

#[test]
fn a_tags_part_chooses_its_bundle() {
    let page = source("/static/shell.html");
    let moved = page.replacen(
        "<script src=\"/static/sunarc.js\" defer data-shell-part=\"rest\"></script>",
        "<script src=\"/static/sunarc.js\" defer data-shell-part=\"boot\"></script>",
        1,
    );
    assert_ne!(moved, page.as_ref());
    let build = |page: &str| {
        let tags = bundle::shell_page_tags(page).unwrap();
        let files: Vec<_> = tags
            .scripts
            .iter()
            .map(|tag| (tag.clone(), source(&tag.path).into_owned()))
            .collect();
        let boot: Vec<_> = files
            .iter()
            .filter(|(tag, _)| bundle::script_bundle_of(tag) == bundle::SHELL_SCRIPT_BUNDLE)
            .cloned()
            .collect();
        let rest: Vec<_> = files
            .iter()
            .filter(|(tag, _)| bundle::script_bundle_of(tag) == bundle::SHELL_REST_BUNDLE)
            .cloned()
            .collect();
        (
            bundle::script_bundle(
                &boot,
                "globalThis.SOL_SHELL_REGISTRY = {};\n",
                "shell.js.map",
            )
            .unwrap()
            .text,
            bundle::script_bundle(&rest, "", "shell-rest.js.map")
                .unwrap()
                .text,
        )
    };
    let (boot, rest) = build(&page);
    assert!(rest.contains("/* file: /static/sunarc.js */"));
    assert!(!boot.contains("/* file: /static/sunarc.js */"));
    let (boot, rest) = build(&moved);
    assert!(boot.contains("/* file: /static/sunarc.js */"));
    assert!(!rest.contains("/* file: /static/sunarc.js */"));
    let bare = "<link rel=\"stylesheet\" href=\"/static/app.css\">\n\
                <script src=\"/static/error-handler.js\" defer></script>\n";
    let error = bundle::shell_page_tags(bare).unwrap_err();
    assert!(error.contains("data-shell-part"), "{error}");
}

// The app table in the bundle, with the names `/api/shell` gives, is exactly
// what each router serves: agents mounted or not.
#[tokio::test]
async fn the_shipped_app_table_and_the_served_names_match_each_router() {
    let script = source("/static/shell.js");
    let start = script.find("globalThis.SOL_SHELL_REGISTRY = ").unwrap()
        + "globalThis.SOL_SHELL_REGISTRY = ".len();
    let end = start + script[start..].find(";\n").unwrap();
    let table: Value = serde_json::from_str(&script[start..end]).unwrap();
    assert_eq!(
        table,
        serde_json::to_value(shell_registry_using(str::to_owned)).unwrap()
    );
    for include_agents in [false, true] {
        let expected =
            serde_json::to_value(shell_payload_using(include_agents, str::to_owned).apps).unwrap();
        let names: Vec<&str> = served_apps(include_agents).map(|app| app.name).collect();
        let joined: Vec<Value> = names
            .iter()
            .map(|name| {
                table["apps"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|app| app["name"] == *name)
                    .cloned()
                    .unwrap_or_else(|| panic!("{name} isn't in the table"))
            })
            .collect();
        assert_eq!(Value::Array(joined), expected, "agents: {include_agents}");
    }

    // A router without the agents routes names exactly its served apps, and
    // `/api/shell` carries only the per-request part.
    let journal = released_journal();
    let app = served(journal.path());
    let (status, headers, body) = get(&app, "/api/shell", &[]).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers[header::CACHE_CONTROL], "no-store");
    let state: Value = serde_json::from_slice(&body).unwrap();
    let keys: BTreeSet<&str> = state
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from([
            "app_names",
            "clock",
            "pin_offers_seen",
            "pinned",
            "portal_language",
            "version",
        ])
    );
    let names: Vec<&str> = served_apps(false).map(|app| app.name).collect();
    assert_eq!(state["app_names"], serde_json::json!(names));
    assert_eq!(state["version"], env!("CARGO_PKG_VERSION"));
    assert!(
        state["clock"]["today"]
            .as_str()
            .is_some_and(|day| day.len() == 8)
    );
}

// Nothing tells an owner that the archive exists until `bundles.released` is
// set: not its addresses, before setup or with damaged settings either, and
// not the shell's answer or the pins. Each answers as for a name nobody knows.
#[tokio::test]
async fn the_archive_answers_like_an_unknown_view_until_it_is_released() {
    for settings in [
        &br#"{"setup":{"completed_at":1}}"#[..],
        br#"{"setup":{"completed_at":1},"bundles":{"released":false}}"#,
        br#"{"setup":{"completed_at":1},"bundles":{"released":"true"}}"#,
        br#"{}"#,
        br#"{"setup":{"completed_at":1"#,
    ] {
        let journal = journal_with(settings);
        let app = served(journal.path());
        for rest in [
            "",
            "/",
            "/workspace",
            "/static/archive.js",
            "/api/now",
            "/api/out",
        ] {
            let (status, _, body) = get(&app, &format!("/app/archive{rest}"), &[]).await;
            let unknown = get(&app, &format!("/app/nothing{rest}"), &[]).await;
            let settings = String::from_utf8_lossy(settings);
            assert_eq!((status, body), (unknown.0, unknown.2), "{rest} {settings}");
            assert_eq!(status, StatusCode::NOT_FOUND, "{rest} {settings}");
            let post = async |path: String| {
                let request = Request::post(path)
                    .extension(solstone_core_convey_http::identity::AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap();
                let response = app.clone().oneshot(request).await.unwrap();
                let status = response.status();
                let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                    .await
                    .unwrap();
                (status, body)
            };
            let hidden = post(format!("/app/archive{rest}")).await;
            let unknown = post(format!("/app/nothing{rest}")).await;
            assert_eq!(hidden, unknown, "POST {rest} {settings}");
        }
    }

    async fn put(app: &Router, path: &str, body: Value) -> (StatusCode, Value) {
        let request = Request::put(path)
            .extension(solstone_core_convey_http::identity::AccessBasis::Localhost)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        let status = response.status();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }
    async fn shell(app: &Router) -> String {
        String::from_utf8(get(app, "/api/shell", &[]).await.2).unwrap()
    }
    async fn now(app: &Router) -> StatusCode {
        get(app, "/app/archive/api/now", &[]).await.0
    }
    // One that only shows itself asks no drive anything.
    let shown = released_journal();
    let demo = crate::read_only_router(shown.path().to_owned(), None, vec![]);
    for route in ["now", "drives", "browse", "key/test", "out"] {
        let path = format!("/app/archive/api/{route}");
        let (status, _, body) = get(&demo, &path, &[("host", "localhost")]).await;
        assert_ne!(status, StatusCode::OK, "{route}");
        let body = String::from_utf8_lossy(&body);
        assert!(!body.contains("can_turn_on") && !body.contains("no_recovery_key"));
    }
    let pin = |view: &str| serde_json::json!({ "view": view, "pinned": true });
    let seen = |view: &str| serde_json::json!({ "view": view });

    let journal = released_journal();
    let app = served(journal.path());
    assert_eq!(
        put(&app, "/api/shell/pins", pin("archive")).await.0,
        StatusCode::OK
    );
    assert_eq!(
        put(&app, "/api/shell/pin-offers", seen("archive")).await.0,
        StatusCode::OK
    );
    assert_eq!(shell(&app).await.matches("\"archive\"").count(), 3);
    assert_eq!(now(&app).await, StatusCode::OK);

    // A journal that only reads can't do anything it asks for.
    let reads = crate::read_only_router(journal.path().to_owned(), None, vec![]);
    assert!(!shell(&reads).await.contains("archive"));
    for rest in [
        "/",
        "/workspace",
        "/static/archive.js",
        "/api/now",
        "/api/out",
    ] {
        let hidden = get(&reads, &format!("/app/archive{rest}"), &[]).await;
        let unknown = get(&reads, &format!("/app/nothing{rest}"), &[]).await;
        assert_eq!((hidden.0, hidden.2), (unknown.0, unknown.2), "{rest}");
    }

    // Hidden again, in the same running journal.
    let file = journal.path().join("config/journal.json");
    let released = std::fs::read_to_string(&file).unwrap();
    let mut settings: Value = serde_json::from_str(&released).unwrap();
    settings["bundles"]["released"] = Value::Bool(false);
    std::fs::write(&file, settings.to_string()).unwrap();
    assert!(!shell(&app).await.contains("archive"));
    assert_eq!(now(&app).await, StatusCode::NOT_FOUND);
    for (path, body) in [
        ("/api/shell/pins", pin as fn(&str) -> Value),
        ("/api/shell/pin-offers", seen),
    ] {
        let hidden = put(&app, path, body("archive")).await;
        assert_eq!(hidden, put(&app, path, body("nothing")).await, "{path}");
        assert_eq!(hidden.0, StatusCode::BAD_REQUEST, "{path}");
    }
    // Another pin's change neither names it nor loses it.
    let (status, answer) = put(&app, "/api/shell/pins", pin("search")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(!answer.to_string().contains("archive"), "{answer}");
    let saved: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    assert!(
        saved["convey"]["pinned_views"]
            .as_array()
            .unwrap()
            .contains(&Value::String("archive".to_owned()))
    );
}

// Every compressible file is answered from its build-time gzip copy, and the
// answer is the plain answer gzipped, with the same validator rules as before.
#[tokio::test]
async fn every_precompressed_answer_is_the_plain_answer_with_its_validators() {
    let journal = released_journal();
    let app = served(journal.path());
    let mut checked = 0;
    let mut paths: Vec<(String, Option<&'static str>)> = Vec::new();
    for record in assets::INVENTORY {
        if record.gzip.is_empty() {
            continue;
        }
        assert_eq!(record.kind, AssetKind::File, "{}", record.path);
        if record.path == "/static/shell.html" {
            paths.push(("/app/home/".to_owned(), Some(record.etag)));
            paths.push(("/".to_owned(), Some(record.etag)));
        } else {
            paths.push((record.path.to_owned(), Some(record.etag)));
        }
        if let Some(hashed) = record.hashed {
            paths.push((hashed.to_owned(), None));
        }
    }
    for (path, etag) in &paths {
        let (status, plain_headers, plain) = get(&app, path, &[]).await;
        // The agents app's files are served only where its routes are mounted.
        if status == StatusCode::NOT_FOUND && path.starts_with("/app/agents/") {
            continue;
        }
        assert_eq!(status, StatusCode::OK, "{path}");
        assert!(
            plain_headers.get(header::CONTENT_ENCODING).is_none(),
            "{path}"
        );
        let has_brotli = assets::record(path)
            .or_else(|| assets::hashed_record(path))
            .is_some_and(|record| !record.brotli.is_empty());
        let offer = if has_brotli {
            "gzip, deflate"
        } else {
            "gzip, deflate, br"
        };
        let (status, headers, packed) = get(&app, path, &[("accept-encoding", offer)]).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(headers[header::CONTENT_ENCODING], "gzip", "{path}");
        assert_eq!(gunzip(&packed), plain, "{path}");
        assert_eq!(
            headers
                .get(header::CONTENT_LENGTH)
                .and_then(|length| length.to_str().ok()),
            Some(packed.len().to_string().as_str()),
            "{path}"
        );
        assert_eq!(headers[header::VARY], "accept-encoding", "{path}");
        assert_eq!(
            headers[header::CACHE_CONTROL],
            plain_headers[header::CACHE_CONTROL],
            "{path}"
        );
        one_line_per_header(path, &headers);
        if let Some(etag) = etag {
            let opaque = etag.trim_matches('"');
            assert_eq!(
                headers[header::ETAG],
                format!("\"{opaque}-gzip\"").as_str(),
                "{path}"
            );
            assert_eq!(plain_headers[header::ETAG], *etag, "{path}");
            let gzip_tag = format!("\"{opaque}-gzip\"");
            let mut held_tags = vec![gzip_tag];
            if !has_brotli {
                held_tags.push(etag.to_string());
            }
            for held in held_tags {
                let (status, headers, body) = get(
                    &app,
                    path,
                    &[("accept-encoding", "gzip"), ("if-none-match", &held)],
                )
                .await;
                assert_eq!(status, StatusCode::NOT_MODIFIED, "{path} with {held}");
                assert!(body.is_empty());
                assert!(headers.get(header::CONTENT_ENCODING).is_none(), "{path}");
                one_line_per_header(path, &headers);
            }
        } else {
            assert!(headers.get(header::ETAG).is_none(), "{path}");
        }
        checked += 1;
    }
    assert!(checked > 100, "{checked}");
}

#[tokio::test]
async fn home_assets_negotiate_brotli_without_changing_the_decoded_bytes() {
    let journal = established_journal();
    let app = served(journal.path());
    for stable in [
        "/static/shell.js",
        "/static/shell.css",
        "/app/home/static/home.js",
        "/app/home/workspace",
        "/static/vendor/marked/marked.min.js",
        "/static/vendor/dompurify/dompurify.min.js",
    ] {
        let record = assets::record(stable).unwrap();
        for path in [Some(stable), record.hashed].into_iter().flatten() {
            let (status, plain_headers, plain) = get(&app, path, &[]).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert!(
                !plain_headers.contains_key(header::CONTENT_ENCODING),
                "{path}"
            );
            let (status, headers, packed) =
                get(&app, path, &[("accept-encoding", "gzip, br")]).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert_eq!(headers[header::CONTENT_ENCODING], "br", "{path}");
            assert_eq!(headers[header::CONTENT_LENGTH], packed.len().to_string());
            assert_eq!(headers[header::VARY], "accept-encoding");
            assert_eq!(
                headers[header::CACHE_CONTROL],
                plain_headers[header::CACHE_CONTROL]
            );
            one_line_per_header(path, &headers);
            let mut decoded = Vec::new();
            brotli::Decompressor::new(packed.as_slice(), 4096)
                .read_to_end(&mut decoded)
                .unwrap();
            assert_eq!(decoded, plain, "{path}");
        }
    }
}

#[tokio::test]
async fn home_asset_validators_follow_the_negotiated_representation() {
    let journal = established_journal();
    let app = served(journal.path());
    let path = "/app/home/workspace";
    let mut tags = BTreeSet::new();
    for (offer, expected) in [
        ("gzip;q=1, br;q=0.5", Some("gzip")),
        ("gzip;q=0.5, br;q=0.5", Some("br")),
        ("gzip, br;q=0", Some("gzip")),
        ("br;q=0.5, gzip;q=0, identity", None),
        ("BR", Some("br")),
        ("*", None),
    ] {
        let (status, headers, _) = get(&app, path, &[("accept-encoding", offer)]).await;
        assert_eq!(status, StatusCode::OK, "{offer}");
        assert_eq!(
            headers
                .get(header::CONTENT_ENCODING)
                .map(|value| value.to_str().unwrap()),
            expected,
            "{offer}"
        );
        assert_eq!(headers[header::VARY], "accept-encoding", "{offer}");
        let tag = headers[header::ETAG].to_str().unwrap().to_owned();
        tags.insert(tag.clone());
        let weak_tag = format!("W/{tag}");
        let (status, revalidated, body) = get(
            &app,
            path,
            &[("accept-encoding", offer), ("if-none-match", &weak_tag)],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_MODIFIED, "{offer}");
        assert!(body.is_empty());
        assert_eq!(revalidated[header::ETAG], tag);
        assert_eq!(revalidated[header::VARY], "accept-encoding");
        assert!(!revalidated.contains_key(header::CONTENT_ENCODING));
        one_line_per_header(path, &revalidated);
        let other_offer = if expected == Some("br") { "gzip" } else { "br" };
        let (status, _, _) = get(
            &app,
            path,
            &[("accept-encoding", other_offer), ("if-none-match", &tag)],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{offer} changed to {other_offer}");
    }
    assert_eq!(tags.len(), 3);
}

// The answer to "would the server gzip this?" is the compression layer's own,
// for the forms of Accept-Encoding clients send and a few they shouldn't.
#[tokio::test]
async fn gzip_is_chosen_exactly_when_the_compression_layer_would_choose_it() {
    let text = "a".repeat(4096);
    let app = solstone_core_convey_http::serve::common_layers(Router::new().route(
        "/",
        axum::routing::get(move || {
            let text = text.clone();
            async move { ([(header::CONTENT_TYPE, "text/plain")], text) }
        }),
    ));
    for value in [
        "",
        "gzip",
        "x-gzip",
        "GZIP",
        "gzip, deflate, br, zstd",
        "br",
        "*",
        "identity",
        "gzip;q=0",
        "gzip;q=0.001",
        "gzip;q=0.5, identity",
        "gzip;q=0.5, identity;q=0.5",
        "gzip;q=0.5, identity;q=0.4",
        "identity;q=0, gzip;q=0.1",
        "gzip;q=1.0",
        "gzip;q=1.5",
        "gzip;q=0.5000",
        "gzip;q=abc",
        "gzip;q= 0.5",
        "gzip; q=0.5",
        "deflate;q=1, gzip;q=0.2",
        "gzip;q=0, gzip;q=1",
    ] {
        let mut headers = HeaderMap::new();
        if !value.is_empty() {
            headers.insert(header::ACCEPT_ENCODING, value.parse().unwrap());
        }
        let request_headers: Vec<(&str, &str)> = if value.is_empty() {
            vec![]
        } else {
            vec![("accept-encoding", value)]
        };
        let (_, response, _) = get(&app, "/", &request_headers).await;
        let layer = response.get(header::CONTENT_ENCODING).is_some();
        assert_eq!(
            crate::asset_cache::accepts_gzip(&headers),
            layer,
            "Accept-Encoding: {value:?}"
        );
    }
}

fn served_entry_table(page: &[u8]) -> Value {
    let page = std::str::from_utf8(page).unwrap();
    let start = page
        .find("window.__SOL_ENTRY_TABLE__ = ")
        .expect("the page carries the table")
        + "window.__SOL_ENTRY_TABLE__ = ".len();
    let end = start
        + page[start..]
            .find(";\n")
            .expect("the table ends its statement");
    serde_json::from_str(&page[start..end]).expect("the table is JSON")
}

fn stem(path: &str) -> String {
    // A hashed path is its stable path with one 16-hex directory added.
    path.split('/')
        .filter(|part| !(part.len() == 16 && part.chars().all(|c| c.is_ascii_hexdigit())))
        .collect::<Vec<_>>()
        .join("/")
}

#[tokio::test]
async fn the_entry_table_is_every_views_fragment_tags_at_names_the_journal_serves() {
    let journal = released_journal();
    let app = served(journal.path());
    let (status, _, page) = get(&app, "/app/home/", &[]).await;
    assert_eq!(status, StatusCode::OK);
    let table = served_entry_table(&page);
    let views = table["views"].as_object().unwrap();
    let registry = shell_registry();
    assert_eq!(
        views.len(),
        registry.apps.len(),
        "one row per registry view"
    );
    for view in &registry.apps {
        let row = &views[view.name];
        assert_eq!(row["fragment"], view.workspace_url.as_str());
        let (status, _, fragment) = get(&app, &view.workspace_url, &[]).await;
        // The agents app is mounted only on routers that carry its routes.
        if view.name == "agents" && status == StatusCode::NOT_FOUND {
            continue;
        }
        assert_eq!(status, StatusCode::OK, "{}", view.name);
        // The served fragment names hashed files; the table must name the same.
        let facts =
            bundle::fragment_facts(view.name, std::str::from_utf8(&fragment).unwrap()).unwrap();
        let scripts: Vec<&str> = row["scripts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|script| script["src"].as_str().unwrap())
            .collect();
        assert_eq!(
            scripts,
            facts
                .scripts
                .iter()
                .map(|s| s.src.as_str())
                .collect::<Vec<_>>(),
            "{} scripts",
            view.name
        );
        let styles: Vec<&str> = row["styles"]
            .as_array()
            .unwrap()
            .iter()
            .map(|style| style.as_str().unwrap())
            .collect();
        assert_eq!(
            styles,
            facts.styles.iter().map(String::as_str).collect::<Vec<_>>(),
            "{} styles",
            view.name
        );
        for path in scripts.iter().chain(styles.iter()) {
            assert_ne!(stem(path), *path, "{path} is a hashed name");
            let (status, _, _) = get(&app, path, &[]).await;
            assert_eq!(status, StatusCode::OK, "{path}");
        }
    }
    let date_code: Vec<String> = table["dateViewCode"]
        .as_array()
        .unwrap()
        .iter()
        .map(|path| stem(path.as_str().unwrap()))
        .collect();
    assert_eq!(
        date_code.iter().collect::<BTreeSet<_>>(),
        [
            "/static/date-nav.css",
            "/static/date-nav.js",
            "/static/day-grid.css",
            "/static/day-grid.js"
        ]
        .iter()
        .map(|path| path.to_string())
        .collect::<BTreeSet<_>>()
        .iter()
        .collect::<BTreeSet<_>>(),
    );
}

#[test]
fn a_fragment_change_changes_its_row() {
    let hashed = |path: &str| Some(format!("/hashed{path}"));
    let before = bundle::fragment_facts("v", "<script src=\"/a.js\"></script>").unwrap();
    let after = bundle::fragment_facts(
        "v",
        "<script src=\"/b.js\" data-route-prefix=\"/app/v/x/\"></script><link rel=\"stylesheet\" href=\"/c.css\">",
    )
    .unwrap();
    let before_row = bundle::entry_row("/app/v/workspace", &before, &hashed);
    let after_row = bundle::entry_row("/app/v/workspace", &after, &hashed);
    assert_ne!(before_row, after_row);
    assert_eq!(after_row["scripts"][0]["src"], "/hashed/b.js");
    assert_eq!(after_row["scripts"][0]["routePrefix"], "/app/v/x/");
    assert_eq!(after_row["styles"][0], "/hashed/c.css");
}

#[test]
fn a_fragment_reads_only_real_tags_and_its_declared_reads() {
    let facts = bundle::fragment_facts(
        "v",
        "<!-- first-read: /app/v/{day} -> /app/v/api/day/{day} /app/v/api/other -->\n\
         <script>const x = '<script src=\"/inline.js\"></' + 'script>';</script>\n\
         <template><script src=\"/template.js\"></script></template>\n\
         <style>/* <link rel=\"stylesheet\" href=\"/style.css\"> */</style>\n\
         <!-- a comment with <script src=\"/comment.js\"></script> inside -->\n\
         <script src=\"/real.js\"></script>\n\
         <!-- open-day: /app/v/ -> /app/v/api/open -->",
    )
    .unwrap();
    assert_eq!(
        facts.scripts,
        vec![bundle::FragmentScript {
            src: "/real.js".into(),
            route_prefix: None
        }]
    );
    assert!(facts.styles.is_empty());
    assert_eq!(facts.reads[0].route, "/app/v/{day}");
    assert_eq!(
        facts.reads[0].urls,
        ["/app/v/api/day/{day}", "/app/v/api/other"]
    );
    assert_eq!(facts.open_day.unwrap().urls, ["/app/v/api/open"]);
}

#[test]
fn a_declaration_a_page_could_not_honour_stops_the_build() {
    for text in [
        // A date the route doesn't carry would have to come from the page.
        "<!-- first-read: /app/v/ -> /app/v/api/day/{day} -->",
        "<!-- first-read: /app/v/{facet} -> /app/v/api/x -->",
        "<!-- first-read: app/v/ -> /app/v/api/x -->",
        "<!-- first-read: /app/v/ -> api/x -->",
        "<!-- first-read: /app/v/ -->",
        "<!-- open-day: /app/v/{day} -> /app/v/api/open -->",
        "<!-- open-day: /app/v -> /app/v/api/open -->",
    ] {
        assert!(bundle::fragment_facts("v", text).is_err(), "{text}");
    }
}

/// A declared first read that the view never sends would be a wasted server
/// run on every open, so each declared address has to be in the view's code.
#[tokio::test]
async fn every_declared_first_read_is_one_the_views_code_asks_for() {
    let journal = released_journal();
    let app = served(journal.path());
    let mut checked = 0;
    for view in &shell_registry().apps {
        let (_, _, fragment) = get(&app, &view.workspace_url, &[]).await;
        let fragment = String::from_utf8(fragment).unwrap();
        let facts = bundle::fragment_facts(view.name, &fragment).unwrap();
        if facts.reads.is_empty() {
            continue;
        }
        let mut code = fragment.clone();
        for script in &facts.scripts {
            if script.src.starts_with("/static/vendor/") {
                continue;
            }
            let (status, _, body) = get(&app, &script.src, &[]).await;
            assert_eq!(status, StatusCode::OK, "{}", script.src);
            code.push_str(&String::from_utf8_lossy(&body));
        }
        for row in &facts.reads {
            for url in &row.urls {
                // A query the view builds at run time is matched on its path
                // here; the lab's early-read counts prove the whole address.
                let asked = url
                    .split('?')
                    .next()
                    .unwrap_or_default()
                    .replace("{day}", "${day}");
                assert!(
                    code.contains(&asked),
                    "{}: nothing asks for {asked}",
                    view.name
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 6, "the declared reads were found");
}

#[tokio::test]
async fn compressed_assets_skip_decompression_on_precompressed_head_304_and_preserve_gates() {
    use crate::assets::{AssetPayload, DecompressionProbe};

    async fn send(
        app: &Router,
        method: axum::http::Method,
        path: &str,
        headers: &[(&str, &str)],
    ) -> (StatusCode, HeaderMap, Vec<u8>, Option<usize>) {
        let mut request = Request::builder()
            .method(method)
            .uri(path)
            .extension(solstone_core_convey_http::identity::AccessBasis::Localhost);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let response = app
            .clone()
            .oneshot(request.body(Body::empty()).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let headers = response.headers().clone();
        let probe = response.extensions().get::<DecompressionProbe>().cloned();
        let body = axum::body::to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec();
        (status, headers, body, probe.map(|p| p.count()))
    }

    // Confirm huge unedited files (including all split locale catalogs) use
    // compressed-only storage.
    let mut compressed_paths: Vec<String> = vec![
        "/static/shell.js".to_owned(),
        "/static/journal-catalog.js".to_owned(),
        "/app/thinking/static/thinking.js".to_owned(),
    ];
    for locale in solstone_core_journal_config::packaged_locales() {
        compressed_paths.push(bundle::journal_catalog_locale_route(locale));
    }
    // There are hundreds of message parts, so none is kept twice. One too
    // small to compress is kept as it is.
    let parts = assets::INVENTORY
        .iter()
        .filter(|record| record.byte_len >= 1024)
        .map(|record| record.path)
        .filter(|path| path.starts_with("/static/messages/"));
    compressed_paths.extend(parts.map(str::to_owned));
    for path in &compressed_paths {
        let asset = assets::lookup(path).unwrap_or_else(|| panic!("{path} embedded"));
        assert!(
            matches!(asset.payload, AssetPayload::Gzip { .. }),
            "{path} must be stored compressed-only"
        );
        assert_eq!(
            asset.bytes().as_ref(),
            assets::served_bytes(path).as_slice()
        );
    }
    // Dynamic (/init), Template, and small/edited files retain exact source bytes.
    let init = assets::record("/init").unwrap();
    assert_eq!(init.kind, AssetKind::Dynamic);
    assert_eq!(init.source_bytes().len(), init.byte_len);

    let journal = established_journal();
    let app = served(journal.path());

    let shell_record = assets::record("/static/shell.js").unwrap();
    let shell_hashed = shell_record.hashed.unwrap();
    let shell_plain = assets::served_bytes("/static/shell.js");
    let catalog_record = assets::record("/static/journal-catalog.js").unwrap();
    let en_catalog_record = assets::record("/static/journal-catalog/en-US.js").unwrap();
    let my_catalog_record = assets::record("/static/journal-catalog/my.js").unwrap();
    let my_catalog_plain = assets::served_bytes("/static/journal-catalog/my.js");
    let thinking_record = assets::record("/app/thinking/static/thinking.js").unwrap();
    let thinking_plain = assets::served_bytes("/app/thinking/static/thinking.js");

    // 1. Precompressed GET (gzip and brotli) -> 0 decompressions.
    let (status, headers, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/static/shell.js",
        &[("accept-encoding", "gzip")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(body, shell_record.gzip);
    assert_eq!(hits, Some(0));

    let (status, headers, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/static/shell.js",
        &[("accept-encoding", "br, gzip")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "br");
    assert_eq!(body, shell_record.brotli);
    assert_eq!(hits, Some(0));

    let (status, headers, body, hits) = send(
        &app,
        axum::http::Method::GET,
        shell_hashed,
        &[("accept-encoding", "gzip")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(body, shell_record.gzip);
    assert_eq!(hits, Some(0));

    for (path, record) in [
        ("/static/journal-catalog.js", catalog_record),
        ("/static/journal-catalog/en-US.js", en_catalog_record),
        ("/static/journal-catalog/my.js", my_catalog_record),
    ] {
        let (status, headers, body, hits) = send(
            &app,
            axum::http::Method::GET,
            path,
            &[("accept-encoding", "gzip")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "gzip GET {path}");
        assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
        assert_eq!(body, record.gzip);
        assert_eq!(
            hits,
            Some(0),
            "precompressed GET {path} must not decompress"
        );
    }

    // Authenticated gated asset inside session_gate/run_admitted (tokio::spawn):
    // precompressed gzip -> 0 decompressions.
    let (status, headers, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/app/thinking/static/thinking.js",
        &[("accept-encoding", "gzip")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(headers.get(header::CONTENT_ENCODING).unwrap(), "gzip");
    assert_eq!(body, thinking_record.gzip);
    assert_eq!(hits, Some(0));

    // 2. Identity HEAD -> 0 decompressions, empty body, exact Content-Length.
    for (path, expected_len) in [
        ("/static/shell.js", shell_record.byte_len),
        (shell_hashed, shell_record.byte_len),
        ("/static/journal-catalog.js", catalog_record.byte_len),
        (
            "/static/journal-catalog/en-US.js",
            en_catalog_record.byte_len,
        ),
        ("/static/journal-catalog/my.js", my_catalog_record.byte_len),
        ("/app/thinking/static/thinking.js", thinking_record.byte_len),
    ] {
        let (status, headers, body, hits) = send(&app, axum::http::Method::HEAD, path, &[]).await;
        assert_eq!(status, StatusCode::OK, "HEAD {path}");
        assert!(body.is_empty(), "HEAD {path} body must be empty");
        assert_eq!(
            headers
                .get(header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok())
                .and_then(|s| s.parse::<usize>().ok()),
            Some(expected_len),
            "HEAD {path} Content-Length"
        );
        assert_eq!(hits, Some(0), "HEAD {path} must not decompress");
    }

    // 3. Matching If-None-Match (304) -> 0 decompressions.
    let shell_gzip_etag = format!("\"{}-gzip\"", shell_record.etag.trim_matches('"'));
    let (status, _, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/static/shell.js",
        &[
            ("accept-encoding", "gzip"),
            ("if-none-match", &shell_gzip_etag),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(hits, Some(0));

    let (status, _, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/app/thinking/static/thinking.js",
        &[("if-none-match", thinking_record.etag)],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_MODIFIED);
    assert!(body.is_empty());
    assert_eq!(hits, Some(0));

    // 4. Identity GET -> 1 decompression and exact uncompressed bytes (including
    //    spawn-crossing authenticated route, hashed + If-None-Match, and Brotli
    //    stable path with mismatched encoded If-None-Match).
    let (status, _, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/app/thinking/static/thinking.js",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, thinking_plain);
    assert_eq!(
        hits,
        Some(1),
        "probe must observe decompression across session_gate tokio::spawn"
    );

    let (status, _, body, hits) = send(
        &app,
        axum::http::Method::GET,
        "/static/journal-catalog/my.js",
        &[],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, my_catalog_plain);
    assert_eq!(hits, Some(1));

    let (status, _, body, hits) = send(
        &app,
        axum::http::Method::GET,
        shell_hashed,
        &[("if-none-match", shell_record.etag)],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, shell_plain);
    assert_eq!(hits, Some(1));

    for mismatched in [
        shell_gzip_etag.as_str(),
        &format!("\"{}-br\"", shell_record.etag.trim_matches('"')),
    ] {
        let (status, _, body, hits) = send(
            &app,
            axum::http::Method::GET,
            "/static/shell.js",
            &[("if-none-match", mismatched)],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "identity GET with {mismatched}");
        assert_eq!(body, shell_plain);
        assert_eq!(hits, Some(1));
    }

    // 5. Direct asset_response outside asset_cache::apply decompresses cleanly.
    let direct = crate::asset_response("/static/shell.js");
    assert_eq!(direct.status(), StatusCode::OK);
    let direct_probe = direct.extensions().get::<DecompressionProbe>().cloned();
    let direct_body = axum::body::to_bytes(direct.into_body(), usize::MAX)
        .await
        .unwrap();
    assert_eq!(direct_body.as_ref(), shell_plain.as_slice());
    assert_eq!(direct_probe.map(|p| p.count()), Some(1));

    // 6. Session/mount gates stay intact and never invoke the handler (probe = None).
    let unestablished = tempfile::tempdir().unwrap();
    let gated_app = served(unestablished.path());
    for gated in [
        "/app/entities/workspace",
        "/app/thinking/static/thinking.js",
    ] {
        let (status, headers, _, hits) = send(
            &gated_app,
            axum::http::Method::GET,
            gated,
            &[("accept-encoding", "gzip")],
        )
        .await;
        assert_eq!(
            status,
            StatusCode::FOUND,
            "{gated} must redirect before setup"
        );
        assert_eq!(headers.get(header::LOCATION).unwrap(), "/init");
        assert_eq!(hits, None, "handler must not execute behind session gate");
    }
    let (status, _, _, hits) = send(
        &app,
        axum::http::Method::GET,
        "/app/agents/workspace",
        &[("accept-encoding", "gzip")],
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(hits, None);
}

/// What stands between a view's name and its mount where its code registers it.
fn registration<'a>(code: &'a str, view: &str) -> Option<&'a str> {
    ['\'', '"'].iter().find_map(|quote| {
        let (_, rest) = code.split_once(&format!("SolViews.register({quote}{view}{quote},"))?;
        Some(rest.split_once("mount")?.0)
    })
}

/// Whether the object has the property, not only the word in a comment.
fn says_needs(registration: &str) -> bool {
    registration.lines().any(|line| {
        let code = line.split("//").next().unwrap_or_default();
        code.split_once("needs").is_some_and(|(before, after)| {
            !before.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.')
                && after.trim_start().starts_with([':', '(', ','])
        })
    })
}

/// A move holds the page until the next view can draw. A view that doesn't say
/// what it draws from would open on nothing over a link that is gone.
#[test]
fn every_contract_view_says_what_it_needs_before_it_opens() {
    let mut silent = Vec::new();
    for view in &shell_registry().apps {
        let fragment = source(&view.workspace_url);
        let facts = bundle::fragment_facts(view.name, &fragment).unwrap();
        if !facts.contract {
            continue;
        }
        let said = std::iter::once(fragment)
            .chain(facts.scripts.iter().map(|script| source(&script.src)))
            .find_map(|code| registration(&code, view.name).map(says_needs))
            .unwrap_or_else(|| panic!("{} is registered nowhere in its own code", view.name));
        if !said {
            silent.push(view.name);
        }
    }
    assert!(silent.is_empty(), "no `needs`: {silent:?}");
}

#[test]
fn only_the_property_counts_as_saying_what_a_view_needs() {
    for said in [
        "{ needs: () => [],",
        "{ staged: true,\n  needs(ctx) {",
        "{ needs,",
    ] {
        assert!(says_needs(said), "{said}");
    }
    for silent in [
        "{ // needs: nothing",
        "{ staged: true, // what it needs",
        "{ view.needs(x)",
        "{ ",
    ] {
        assert!(!says_needs(silent), "{silent}");
    }
}
