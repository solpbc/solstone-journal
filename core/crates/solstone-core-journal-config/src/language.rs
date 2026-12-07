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
    (resolved != ENGLISH && !ENGLISH_ONLY_OUTPUT_LOCALES.contains(&resolved)).then_some(resolved)
}

/// Read `config/journal.json` and return the journal's active non-English
/// output language for the build's packaged locales.
pub fn read_output_language(journal: &Path) -> Option<&'static str> {
    read_output_language_for(journal, packaged_locales())
}

/// Read `config/journal.json` and resolve its output language against an
/// explicit list of packaged locales.
pub fn read_output_language_for(journal: &Path, packaged: &[&'static str]) -> Option<&'static str> {
    match crate::read_journal_config(journal) {
        Ok(read) => read
            .config
            .as_ref()
            .and_then(|config| output_language_from_config_for(config, packaged)),
        Err(error) => {
            log::warn!("could not read journal config for output language: {error}");
            None
        }
    }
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
        assert_eq!(format_language_label("ja"), "ja");
    }
}
