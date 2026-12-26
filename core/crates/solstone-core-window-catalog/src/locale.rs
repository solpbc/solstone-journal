// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use icu_locale_core::{Locale, subtags::language};
use icu_locale_fallback::LocaleFallbacker;

use crate::ENGLISH;

// These pairs apply only to the original preference, never to a parent
// encountered while walking another region's fallback chain.
const SIBLING_LOCALES: &[(&str, &str)] = &[("es", "es-419"), ("es-ES", "es-419")];

pub fn negotiate_locale(requested: Option<&str>, packaged: &[&'static str]) -> &'static str {
    let Some(tag) = requested else { return ENGLISH };
    let find = |tag: &str| {
        packaged
            .iter()
            .copied()
            .find(|p| p.eq_ignore_ascii_case(tag))
    };
    if let Some(exact) = find(tag) {
        return exact;
    }
    if packaged == [ENGLISH] {
        return ENGLISH;
    }
    let Ok(mut locale) = tag.parse::<Locale>() else {
        return ENGLISH;
    };
    if locale.id.language.is_unknown() {
        return ENGLISH;
    }
    // Indonesian is `in` in older Java, Android and system settings.
    if locale.id.language == language!("in") {
        locale.id.language = language!("id");
    }
    if let Some(exact) = packaged
        .iter()
        .copied()
        .find(|p| locale.id.strict_cmp(p.as_bytes()).is_eq())
    {
        return exact;
    }
    let language = locale.id.language;
    // Brazilian Portuguese is the only Portuguese we write, so every
    // Latin-script Portuguese preference reads it unless a closer one is packaged.
    let brazilian_portuguese = language.as_str() == "pt"
        && locale
            .id
            .script
            .is_none_or(|script| script.as_str() == "Latn");
    let mut parents = LocaleFallbacker::new()
        .for_config(Default::default())
        .fallback_for(locale.id.into());
    // Check sibling pairs on the initial fallback locale so explicit default
    // scripts (such as `es-Latn` and `es-Latn-ES`) match while variants (such
    // as `es-1996` and `es-ES-1996`) and non-default scripts do not.
    let sibling = SIBLING_LOCALES
        .iter()
        .find(|(source, _)| parents.get().strict_cmp(source.as_bytes()).is_eq());
    while !parents.get().is_unknown() && parents.get().language == language {
        if let Some(parent) = packaged
            .iter()
            .copied()
            .find(|p| parents.get().strict_cmp(p.as_bytes()).is_eq())
        {
            return parent;
        }
        // icu_locale_fallback clears the default `Hans` script on Chinese tags
        // (so `zh-Hans-CN`, `zh-Hans-US`, `zh-CN`, `zh-SG`, and `zh` visit bare
        // `zh` without ever visiting `zh-Hans`). Traditional Chinese (`zh-TW`,
        // `zh-HK`, `zh-MO`, `zh-Hant*`) and `zh-Latn` never visit bare `zh`.
        if parents.get().strict_cmp(b"zh").is_eq()
            && let Some(simplified) = find("zh-Hans")
        {
            return simplified;
        }
        parents.step();
    }
    sibling
        .and_then(|(_, target)| find(target))
        .or_else(|| brazilian_portuguese.then(|| find("pt-BR")).flatten())
        .unwrap_or(ENGLISH)
}

pub fn message_locale_from_env<S: AsRef<str>>(
    get: impl Fn(&str) -> Option<S>,
    resolve: impl FnOnce(Option<&str>) -> &'static str,
) -> &'static str {
    let setting = ["SOLSTONE_LOCALE", "LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|key| get(key).filter(|value| !value.as_ref().is_empty()));
    let tag = setting.as_ref().map(|s| {
        s.as_ref()
            .split(['.', '@'])
            .next()
            .unwrap_or_default()
            .replace('_', "-")
    });
    resolve(tag.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    const DRAFT: &[&str] = &["en-US", "de", "it", "te", "es-419"];

    #[test]
    fn matches_packaged_parents_and_only_named_siblings() {
        for (tag, expected) in [
            ("es-MX", "es-419"),
            ("es-US", "es-419"),
            ("es-AR", "es-419"),
            ("es-Latn-MX-u-nu-latn", "es-419"),
            ("es", "es-419"),
            ("ES-es", "es-419"),
            ("Es-419", "es-419"),
            ("de-AT", "de"),
            ("de-CH", "de"),
            ("de", "de"),
            ("it-CH", "it"),
            ("te-IN", "te"),
            ("en-GB", ENGLISH),
            ("en-US", ENGLISH),
            ("es-GQ", ENGLISH),
            ("es-Cyrl-MX", ENGLISH),
            ("fr-CA", ENGLISH),
            ("es-MX, de", ENGLISH),
            ("", ENGLISH),
        ] {
            assert_eq!(negotiate_locale(Some(tag), DRAFT), expected, "{tag}");
            assert_eq!(negotiate_locale(Some(tag), &[ENGLISH]), ENGLISH, "{tag}");
        }
        assert_eq!(
            negotiate_locale(Some("es-MX"), &["es", "es-419", "es-MX"]),
            "es-MX"
        );
        assert_eq!(negotiate_locale(Some("es-MX"), &["es", "es-419"]), "es-419");
        assert_eq!(negotiate_locale(Some("es-ES"), &["es", "es-419"]), "es");
        assert_eq!(negotiate_locale(Some("hi-Latn"), &["en-IN"]), ENGLISH);
        assert_eq!(negotiate_locale(Some("zh-Hant-TW"), &["zh-Hans"]), ENGLISH);
        assert_eq!(negotiate_locale(None, DRAFT), ENGLISH);
    }

    #[test]
    fn first_nonempty_message_setting_wins_even_if_unsupported() {
        let resolve = |vars: &[(&str, &str)]| {
            message_locale_from_env(
                |key| vars.iter().find(|(k, _)| *k == key).map(|(_, v)| *v),
                |tag| negotiate_locale(tag, DRAFT),
            )
        };
        let mut vars = vec![("LANG", "es_MX.UTF-8")];
        assert_eq!(resolve(&vars), "es-419");
        vars.push(("LC_MESSAGES", "te_IN.UTF-8"));
        assert_eq!(resolve(&vars), "te");
        vars.push(("LC_ALL", "C.UTF-8"));
        assert_eq!(resolve(&vars), ENGLISH);
        vars.push(("SOLSTONE_LOCALE", "de-AT"));
        assert_eq!(resolve(&vars), "de");
        assert_eq!(resolve(&[("LC_ALL", ""), ("LANG", "it_CH.UTF-8")]), "it");
    }

    #[test]
    fn negotiates_all_prepared_locales_and_keeps_traditional_chinese_separate() {
        let supported = &[
            "en-US", "es-419", "de", "it", "te", "th", "hi", "my", "zh-Hans", "fr",
        ];
        for (tag, expected) in [
            ("zh", "zh-Hans"),
            ("zh-CN", "zh-Hans"),
            ("zh-SG", "zh-Hans"),
            ("zh-MY", "zh-Hans"),
            ("zh-Hans", "zh-Hans"),
            ("zh-Hans-CN", "zh-Hans"),
            ("zh-Hans-SG", "zh-Hans"),
            ("zh-Hans-US", "zh-Hans"),
            ("zh-Hans-MY", "zh-Hans"),
            ("zh-Hans-HK", "zh-Hans"),
            ("zh-Hans-TW", "zh-Hans"),
            ("zh-TW", ENGLISH),
            ("zh-HK", ENGLISH),
            ("zh-MO", ENGLISH),
            ("zh-Hant", ENGLISH),
            ("zh-Hant-TW", ENGLISH),
            ("zh-Hant-CN", ENGLISH),
            ("zh-Latn", ENGLISH),
            ("es-MX", "es-419"),
            ("es-AR", "es-419"),
            ("es-US", "es-419"),
            ("es", "es-419"),
            ("es-ES", "es-419"),
            ("de-AT", "de"),
            ("de-CH", "de"),
            ("it-CH", "it"),
            ("fr-CA", "fr"),
            ("fr-FR", "fr"),
            ("fr-CH", "fr"),
            ("hi-IN", "hi"),
            ("te-IN", "te"),
            ("th-TH", "th"),
            ("my-MM", "my"),
            ("en-GB", ENGLISH),
            ("en-US", ENGLISH),
        ] {
            assert_eq!(negotiate_locale(Some(tag), supported), expected, "{tag}");
            assert_eq!(negotiate_locale(Some(tag), &[ENGLISH]), ENGLISH, "{tag}");
        }
        // When both bare `zh` and `zh-Hans` are packaged, exact parent `zh` still wins.
        assert_eq!(
            negotiate_locale(Some("zh-CN"), &["en-US", "zh", "zh-Hans"]),
            "zh"
        );
    }

    #[test]
    fn any_latin_portuguese_reads_brazilian_unless_a_closer_catalog_is_packaged() {
        let supported = &["en-US", "es-419", "pt-BR"];
        for (tag, expected) in [
            ("pt", "pt-BR"),
            ("pt-BR", "pt-BR"),
            ("pt-PT", "pt-BR"),
            ("pt-AO", "pt-BR"),
            ("pt-MZ", "pt-BR"),
            ("pt-Latn-PT", "pt-BR"),
            ("pt-Cyrl", ENGLISH),
        ] {
            assert_eq!(negotiate_locale(Some(tag), supported), expected, "{tag}");
        }
        assert_eq!(
            negotiate_locale(Some("pt-PT"), &["en-US", "pt-BR", "pt-PT"]),
            "pt-PT"
        );
        assert_eq!(negotiate_locale(Some("pt-PT"), &["en-US"]), ENGLISH);
    }

    #[test]
    fn shared_single_tag_vectors_and_es_419_regions_match_fixture() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!(
            "../../../../tools/i18n/fixtures/locale-negotiation-vectors.json"
        ))
        .expect("locale negotiation vector fixture parses");

        let sets = fixture["packaged_sets"]
            .as_object()
            .expect("packaged_sets object");
        let leaked_sets: std::collections::HashMap<&str, Vec<&'static str>> = sets
            .iter()
            .map(|(name, value)| {
                let items = value
                    .as_array()
                    .expect("packaged array")
                    .iter()
                    .map(|item| {
                        let tag = item.as_str().expect("locale string").to_owned();
                        Box::leak(tag.into_boxed_str()) as &'static str
                    })
                    .collect();
                (name.as_str(), items)
            })
            .collect();

        let vectors = fixture["single_tag"].as_array().expect("single_tag array");
        assert!(!vectors.is_empty());
        for row in vectors {
            let tag = row["tag"].as_str();
            let set_name = row["packaged"].as_str().expect("packaged set name");
            let expected = row["expected"].as_str().expect("expected locale");
            let packaged = &leaked_sets[set_name];
            assert_eq!(
                negotiate_locale(tag, packaged),
                expected,
                "single_tag vector failed: tag={tag:?} set={set_name}"
            );
        }

        // Exhaustively verify every ISO 3166-1 alpha-2 territory whose Spanish
        // fallback chain visits `es-419` matches the fixture's `es_419_regions`.
        let fallbacker = LocaleFallbacker::new();
        let configured = fallbacker.for_config(Default::default());
        let mut actual_regions = Vec::new();
        for first in b'A'..=b'Z' {
            for second in b'A'..=b'Z' {
                let region = [first, second];
                let region_str = std::str::from_utf8(&region).unwrap();
                let candidate = format!("es-{region_str}");
                let Ok(locale) = candidate.parse::<Locale>() else {
                    continue;
                };
                let mut parents = configured.fallback_for(locale.id.into());
                let mut visits_419 = false;
                while !parents.get().is_unknown() {
                    if parents.get().strict_cmp(b"es-419").is_eq() {
                        visits_419 = true;
                        break;
                    }
                    parents.step();
                }
                if visits_419 {
                    actual_regions.push(region_str.to_owned());
                }
            }
        }
        let expected_regions: Vec<String> = fixture["es_419_regions"]
            .as_array()
            .expect("es_419_regions array")
            .iter()
            .map(|item| item.as_str().expect("region code").to_owned())
            .collect();
        assert_eq!(
            actual_regions, expected_regions,
            "icu_locale_fallback es-419 regions must match shared fixture"
        );
    }
}
