// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Per-journal output language resolved against packaged window-catalog locales.

use std::path::Path;

use serde_json::{Map, Value};
use solstone_core_window_catalog::{ENGLISH, negotiate_locale, packaged_locales};

/// Key under `config/journal.json` -> `identity` holding the journal's BCP 47 tag.
///
/// Omitted from generated defaults so English journals stay unchanged on disk.
pub const IDENTITY_LANGUAGE_KEY: &str = "language";

/// Packaged interface locales whose generated text stays English until a
/// stronger model is available.
///
/// Setup and settings still persist these tags under `identity.language` so the
/// journal keeps its configured language for interface notices and future model
/// upgrades, while callers of [`output_language_from_config_for`] treat them as
/// English (`None`).
const ENGLISH_ONLY_OUTPUT_LOCALES: &[&str] = &["my"];

/// Packaged interface locales the services portal has no pages in. Links to the
/// portal never name them.
pub const ENGLISH_ONLY_PORTAL_LOCALES: &[&str] = &["vi"];

/// Resolve the journal's configured non-English interface language against the
/// locales packaged in this build's window catalog.
///
/// Unlike [`output_language_from_config`], this keeps packaged interface
/// locales whose generated text stays English (such as `my`).
pub fn configured_language_from_config(config: &Map<String, Value>) -> Option<&'static str> {
    configured_language_from_config_for(config, packaged_locales())
}

/// Resolve `identity.language` against an explicit list of packaged locales,
/// retaining interface locales held back from non-English generated text.
pub fn configured_language_from_config_for(
    config: &Map<String, Value>,
    packaged: &[&'static str],
) -> Option<&'static str> {
    let raw = config
        .get("identity")?
        .as_object()?
        .get(IDENTITY_LANGUAGE_KEY)?
        .as_str()?
        .trim();
    if raw.is_empty() {
        return None;
    }
    let resolved = negotiate_locale(Some(raw), packaged);
    (resolved != ENGLISH).then_some(resolved)
}

/// Read `config/journal.json` and return the journal's configured non-English
/// interface language for the build's packaged locales.
pub fn read_configured_language(journal: &Path) -> Option<&'static str> {
    read_configured_language_for(journal, packaged_locales())
}

/// Read `config/journal.json` and resolve its configured non-English interface
/// language against an explicit list of packaged locales.
pub fn read_configured_language_for(
    journal: &Path,
    packaged: &[&'static str],
) -> Option<&'static str> {
    match crate::read_journal_config(journal) {
        Ok(read) => read
            .config
            .as_ref()
            .and_then(|config| configured_language_from_config_for(config, packaged)),
        Err(error) => {
            log::warn!("could not read journal config for configured language: {error}");
            None
        }
    }
}

/// Resolve the journal's active non-English output language against the locales
/// packaged in this build's window catalog.
///
/// Returns `None` while only `en-US` is packaged, when `identity.language` is
/// absent/blank/non-string, when it resolves to `en-US`, or when the locale is
/// held back to English output (currently `my`).
pub fn output_language_from_config(config: &Map<String, Value>) -> Option<&'static str> {
    output_language_from_config_for(config, packaged_locales())
}

/// Resolve `identity.language` against an explicit list of packaged locales.
pub fn output_language_from_config_for(
    config: &Map<String, Value>,
    packaged: &[&'static str],
) -> Option<&'static str> {
    let resolved = configured_language_from_config_for(config, packaged)?;
    (!ENGLISH_ONLY_OUTPUT_LOCALES.contains(&resolved)).then_some(resolved)
}

/// Read `config/journal.json` and return the journal's active non-English
/// output language for the build's packaged locales.
pub fn read_output_language(journal: &Path) -> Option<&'static str> {
    read_output_language_for(journal, packaged_locales())
}

/// Read `config/journal.json` and resolve its output language against an
/// explicit list of packaged locales.
pub fn read_output_language_for(journal: &Path, packaged: &[&'static str]) -> Option<&'static str> {
    let resolved = read_configured_language_for(journal, packaged)?;
    (!ENGLISH_ONLY_OUTPUT_LOCALES.contains(&resolved)).then_some(resolved)
}

const PORTAL_HOST: &str = "services.solstone.app";
const PORTAL_HOST_WITH_DEFAULT_PORT: &str = "services.solstone.app:443";
const PORTAL_API_FIRST_SEGMENTS: &[&str] = &[
    "handoff", "spp", "reach", "stripe", "api", "internal", "admin", "push",
];

fn is_owner_portal_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    if !authority.eq_ignore_ascii_case(PORTAL_HOST)
        && !authority.eq_ignore_ascii_case(PORTAL_HOST_WITH_DEFAULT_PORT)
    {
        return false;
    }
    let after_authority = &rest[authority_end..];
    if let Some(after_slash) = after_authority.strip_prefix('/') {
        let path_end = after_slash.find(['?', '#']).unwrap_or(after_slash.len());
        let path = &after_slash[..path_end];
        let first_segment = path.split('/').next().unwrap_or("");
        if PORTAL_API_FIRST_SEGMENTS
            .iter()
            .any(|denied| first_segment.eq_ignore_ascii_case(denied))
        {
            return false;
        }
    }
    true
}

fn query_has_lang_param(query: &str) -> bool {
    query
        .split('&')
        .filter(|part| !part.is_empty())
        .any(|part| {
            let key = part.split_once('=').map_or(part, |(name, _)| name);
            key.eq_ignore_ascii_case("lang")
        })
}

/// Append `lang=<slug>` to an owner-facing `https://services.solstone.app` URL
/// without re-encoding existing query parameters or fragments.
///
/// Leaves English, unset, unsupported, [`ENGLISH_ONLY_PORTAL_LOCALES`],
/// already-parameterized (`lang`), API,
/// non-`https://` (strict lowercase), userinfo, non-443, and third-party URLs
/// byte-identical.
pub fn portal_url_with_language(url: &str, language: Option<&str>) -> String {
    portal_url_with_language_for(url, language, packaged_locales())
}

/// Same as [`portal_url_with_language`], resolving `language` against an
/// explicit list of packaged locales.
pub fn portal_url_with_language_for(
    url: &str,
    language: Option<&str>,
    packaged: &[&'static str],
) -> String {
    let Some(raw_lang) = language.map(str::trim).filter(|value| !value.is_empty()) else {
        return url.to_owned();
    };
    let resolved = negotiate_locale(Some(raw_lang), packaged);
    if resolved == ENGLISH
        || ENGLISH_ONLY_PORTAL_LOCALES.contains(&resolved)
        || !is_owner_portal_url(url)
    {
        return url.to_owned();
    }
    let slug = resolved.to_ascii_lowercase();
    let (before_hash, fragment) = match url.find('#') {
        Some(idx) => (&url[..idx], &url[idx..]),
        None => (url, ""),
    };
    match before_hash.find('?') {
        None => format!("{before_hash}?lang={slug}{fragment}"),
        Some(q_idx) => {
            let query = &before_hash[q_idx + 1..];
            if query_has_lang_param(query) {
                return url.to_owned();
            }
            if query.is_empty() || before_hash.ends_with('&') {
                format!("{before_hash}lang={slug}{fragment}")
            } else {
                format!("{before_hash}&lang={slug}{fragment}")
            }
        }
    }
}

/// Read the journal's configured interface language and apply it to `url` via
/// [`portal_url_with_language`].
pub fn portal_url_for_journal(url: &str, journal: &Path) -> String {
    portal_url_with_language(url, read_configured_language(journal))
}

/// Canonical English display name for prepared journal locales, or `None` for
/// unknown/future tags (callers fall back to the raw BCP 47 tag).
pub fn language_display_name(tag: &str) -> Option<&'static str> {
    match tag {
        "es-419" => Some("Spanish"),
        "de" => Some("German"),
        "it" => Some("Italian"),
        "te" => Some("Telugu"),
        "th" => Some("Thai"),
        "hi" => Some("Hindi"),
        "my" => Some("Burmese"),
        "zh-Hans" => Some("Simplified Chinese"),
        "fr" => Some("French"),
        "pt-BR" => Some("Brazilian Portuguese"),
        "id" => Some("Indonesian"),
        "ja" => Some("Japanese"),
        "ko" => Some("Korean"),
        "mr" => Some("Marathi"),
        "vi" => Some("Vietnamese"),
        _ => None,
    }
}

/// Format a language label for English system instructions, e.g. `Thai (th)`.
pub fn format_language_label(tag: &str) -> String {
    match language_display_name(tag) {
        Some(name) => format!("{name} ({tag})"),
        None => tag.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ALL_TEN: &[&str] = &[
        "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
    ];

    fn with_language(value: Value) -> Map<String, Value> {
        json!({ "identity": { "language": value } })
            .as_object()
            .unwrap()
            .clone()
    }

    #[test]
    fn every_packaged_language_has_a_name_for_the_model() {
        for tag in packaged_locales().iter().filter(|tag| **tag != ENGLISH) {
            assert!(language_display_name(tag).is_some(), "{tag}");
        }
    }

    #[test]
    fn production_english_only_gate_stays_inert() {
        for tag in ["th", "hi", "es-419", "zh-Hans", "en-US"] {
            let config = with_language(json!(tag));
            assert_eq!(output_language_from_config_for(&config, &[ENGLISH]), None);
        }
    }

    #[test]
    fn resolves_packaged_non_english_and_rejects_blank_english_and_non_strings() {
        assert_eq!(output_language_from_config_for(&Map::new(), ALL_TEN), None);
        for inactive in [
            json!(""),
            json!("   "),
            json!("en"),
            json!("en-US"),
            json!("en-GB"),
            json!("zh-TW"),
            json!("zh-HK"),
            json!("zh-Hant"),
            json!("my"),
            json!("my-MM"),
            json!("MY"),
            json!(null),
            json!(true),
            json!(42),
            json!([]),
            json!({}),
        ] {
            let config = with_language(inactive.clone());
            assert_eq!(
                output_language_from_config_for(&config, ALL_TEN),
                None,
                "{inactive:?}"
            );
        }
        for (raw, expected) in [
            ("th", "th"),
            (" th ", "th"),
            ("th-TH", "th"),
            ("hi", "hi"),
            ("hi-IN", "hi"),
            ("te-IN", "te"),
            ("es-MX", "es-419"),
            ("es-ES", "es-419"),
            ("de-AT", "de"),
            ("it-CH", "it"),
            ("fr-CA", "fr"),
            ("zh-Hans", "zh-Hans"),
            ("zh-Hans-CN", "zh-Hans"),
            ("zh-CN", "zh-Hans"),
            ("zh-SG", "zh-Hans"),
            ("zh", "zh-Hans"),
        ] {
            let config = with_language(json!(raw));
            assert_eq!(
                output_language_from_config_for(&config, ALL_TEN),
                Some(expected),
                "{raw}"
            );
        }
    }

    #[test]
    fn defaults_omit_identity_language() {
        for defaults in [crate::plain_defaults(), crate::materialized_defaults()] {
            let language = defaults
                .get("identity")
                .and_then(Value::as_object)
                .and_then(|identity| identity.get(IDENTITY_LANGUAGE_KEY));
            assert_eq!(language, None);
        }
    }

    #[test]
    fn read_output_language_handles_valid_missing_and_corrupt_files() {
        let dir = crate::test_support::TempDir::new();
        assert_eq!(read_output_language_for(dir.path(), ALL_TEN), None);
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"th"}}"#,
        )
        .unwrap();
        assert_eq!(read_output_language_for(dir.path(), ALL_TEN), Some("th"));
        assert_eq!(read_output_language_for(dir.path(), &[ENGLISH]), None);
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"my"}}"#,
        )
        .unwrap();
        assert_eq!(read_output_language_for(dir.path(), ALL_TEN), None);
        std::fs::write(dir.path().join("config/journal.json"), "{not-json").unwrap();
        assert_eq!(read_output_language_for(dir.path(), ALL_TEN), None);
    }

    #[test]
    fn formats_known_and_unknown_language_labels() {
        assert_eq!(format_language_label("th"), "Thai (th)");
        assert_eq!(format_language_label("hi"), "Hindi (hi)");
        assert_eq!(
            format_language_label("zh-Hans"),
            "Simplified Chinese (zh-Hans)"
        );
        assert_eq!(format_language_label("es-419"), "Spanish (es-419)");
        assert_eq!(format_language_label("ja"), "Japanese (ja)");
        assert_eq!(format_language_label("ko"), "Korean (ko)");
        assert_eq!(format_language_label("mr"), "Marathi (mr)");
        assert_eq!(format_language_label("vi"), "Vietnamese (vi)");
        assert_eq!(language_display_name("zz"), None);
        assert_eq!(format_language_label("zz"), "zz");
    }

    #[test]
    fn configured_language_keeps_burmese_while_output_language_holds_it_back() {
        for raw in ["my", "my-MM", "MY", " my "] {
            let config = with_language(json!(raw));
            assert_eq!(
                configured_language_from_config_for(&config, ALL_TEN),
                Some("my"),
                "{raw}"
            );
            assert_eq!(
                output_language_from_config_for(&config, ALL_TEN),
                None,
                "{raw}"
            );
            assert_eq!(
                configured_language_from_config_for(&config, &[ENGLISH]),
                None
            );
        }
        let dir = crate::test_support::TempDir::new();
        std::fs::create_dir_all(dir.path().join("config")).unwrap();
        std::fs::write(
            dir.path().join("config/journal.json"),
            r#"{"identity":{"language":"my"}}"#,
        )
        .unwrap();
        assert_eq!(
            read_configured_language_for(dir.path(), ALL_TEN),
            Some("my")
        );
        assert_eq!(read_output_language_for(dir.path(), ALL_TEN), None);
        std::fs::write(dir.path().join("config/journal.json"), "{not-json").unwrap();
        assert_eq!(read_configured_language_for(dir.path(), ALL_TEN), None);
    }

    #[test]
    fn portal_url_appends_lang_slug_preserving_signed_bytes_and_skipping_non_portal_targets() {
        for (input, lang, expected) in [
            (
                "https://services.solstone.app",
                Some("my"),
                "https://services.solstone.app?lang=my",
            ),
            (
                "https://services.solstone.app/",
                Some("de"),
                "https://services.solstone.app/?lang=de",
            ),
            (
                "https://services.solstone.app:443/support",
                Some("zh-Hans"),
                "https://services.solstone.app:443/support?lang=zh-hans",
            ),
            (
                "https://SERVICES.solstone.app/support",
                Some("es-MX"),
                "https://SERVICES.solstone.app/support?lang=es-419",
            ),
            (
                "https://services.solstone.app/support#faq",
                Some("my"),
                "https://services.solstone.app/support?lang=my#faq",
            ),
            (
                "https://services.solstone.app/enable/spp?nonce=abc&assertion=a%2Fb%3D&next=%2Fx%3Fy%3D1&next_sig=sig%2B2#top",
                Some("my"),
                "https://services.solstone.app/enable/spp?nonce=abc&assertion=a%2Fb%3D&next=%2Fx%3Fy%3D1&next_sig=sig%2B2&lang=my#top",
            ),
            (
                "https://services.solstone.app/support?",
                Some("fr"),
                "https://services.solstone.app/support?lang=fr",
            ),
            (
                "https://services.solstone.app/support?a=1&",
                Some("fr"),
                "https://services.solstone.app/support?a=1&lang=fr",
            ),
            (
                "https://services.solstone.app/support?language=en",
                Some("my"),
                "https://services.solstone.app/support?language=en&lang=my",
            ),
            (
                "https://services.solstone.app/support?erlang=1&x_lang=2",
                Some("my"),
                "https://services.solstone.app/support?erlang=1&x_lang=2&lang=my",
            ),
            (
                "https://services.solstone.app/handoff-help",
                Some("my"),
                "https://services.solstone.app/handoff-help?lang=my",
            ),
            (
                "https://services.solstone.app/admin-guide",
                Some("my"),
                "https://services.solstone.app/admin-guide?lang=my",
            ),
        ] {
            assert_eq!(
                portal_url_with_language_for(input, lang, ALL_TEN),
                expected,
                "input={input} lang={lang:?}"
            );
        }

        // Unchanged (byte-identical) cases: unset, English, unsupported/zh-TW,
        // already having `lang`, API segments, wrong scheme/host/port/userinfo.
        let unchanged = [
            ("https://services.solstone.app/support", None),
            ("https://services.solstone.app/support", Some("")),
            ("https://services.solstone.app/support", Some("   ")),
            ("https://services.solstone.app/support", Some("en")),
            ("https://services.solstone.app/support", Some("en-US")),
            ("https://services.solstone.app/support", Some("en-GB")),
            ("https://services.solstone.app/support", Some("zh-TW")),
            ("https://services.solstone.app/support", Some("zh-Hant")),
            ("https://services.solstone.app/support", Some("ja")),
            ("https://services.solstone.app/support?lang=fr", Some("my")),
            ("https://services.solstone.app/support?LANG=fr", Some("my")),
            ("https://services.solstone.app/support?lang", Some("my")),
            ("https://services.solstone.app/support?lang=", Some("my")),
            (
                "https://services.solstone.app/support?a=1&lang=de#f",
                Some("my"),
            ),
            ("https://services.solstone.app/handoff", Some("my")),
            (
                "https://services.solstone.app/handoff/spp?nonce=1",
                Some("my"),
            ),
            (
                "https://services.solstone.app/HANDOFF/spl?nonce=1",
                Some("my"),
            ),
            ("https://services.solstone.app/spp", Some("my")),
            ("https://services.solstone.app/spp/access", Some("my")),
            ("https://services.solstone.app/reach", Some("my")),
            ("https://services.solstone.app/reach/enroll", Some("my")),
            ("https://services.solstone.app/stripe", Some("my")),
            ("https://services.solstone.app/stripe/webhook", Some("my")),
            ("https://services.solstone.app/api", Some("my")),
            ("https://services.solstone.app/api/status", Some("my")),
            ("https://services.solstone.app/internal", Some("my")),
            ("https://services.solstone.app/internal/health", Some("my")),
            ("https://services.solstone.app/admin", Some("my")),
            ("https://services.solstone.app/admin/users", Some("my")),
            ("https://services.solstone.app/push", Some("my")),
            ("https://services.solstone.app/push/dispatch", Some("my")),
            ("HTTPS://services.solstone.app/support", Some("my")),
            ("http://services.solstone.app/support", Some("my")),
            ("https://services.solstone.app:8443/support", Some("my")),
            ("https://user@services.solstone.app/support", Some("my")),
            (
                "https://services.solstone.app.evil.example/support",
                Some("my"),
            ),
            ("https://support.solstone.app/", Some("my")),
            ("https://solstone.app/", Some("my")),
            ("https://example.com/support", Some("my")),
        ];
        for (input, lang) in unchanged {
            assert_eq!(
                portal_url_with_language_for(input, lang, ALL_TEN),
                input,
                "expected unchanged: input={input} lang={lang:?}"
            );
        }
        // The portal has no Vietnamese, so a Vietnamese journal's links don't ask for it.
        for lang in ["vi", "vi-VN", "VI"] {
            let url = "https://services.solstone.app/support?a=1#faq";
            assert_eq!(
                portal_url_with_language_for(url, Some(lang), &[ENGLISH, "fr", "vi"]),
                url,
                "{lang}"
            );
            assert_eq!(portal_url_with_language(url, Some(lang)), url, "{lang}");
        }
        assert_eq!(
            portal_url_with_language_for(
                "https://services.solstone.app/support",
                Some("my"),
                &[ENGLISH],
            ),
            "https://services.solstone.app/support"
        );
    }
}
