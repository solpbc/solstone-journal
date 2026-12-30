// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::OnceLock;

use axum::http::HeaderMap;
use serde_json::Value;

pub(crate) use solstone_core_convey_http::window_catalog::packaged_locale;
pub(crate) use solstone_core_convey_http::window_catalog::{
    ENGLISH, MissingPage, Value as CopyValue, escape_html, figure, html, language_tag, not_found,
    render, response_locale, strings, text,
};

pub(crate) const LOCALE_HEADER: &str = "x-solstone-locale";

/// Operations outlive their initiating request. Keep the reference in the
/// registry and fill the response for the client reading the operation.
pub(crate) fn handoff_guidance(group: &str, code: &str, status: Option<u16>) -> Option<String> {
    static IDS: OnceLock<Value> = OnceLock::new();
    let ids = IDS.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/outcomes.json"))
            .expect("handoff copy table parses")
    });
    let id = ids.get(group)?.get(code)?.as_str()?;
    Some(match status {
        Some(status) => format!("{id} {status}"),
        None => id.to_owned(),
    })
}

pub(crate) fn with_portal_language(mut operation: Value, portal_language: Option<&str>) -> Value {
    let Some(language) = portal_language else {
        return operation;
    };
    if let Some(object) = operation.as_object_mut() {
        for field in ["portal_url", "subscribe_url"] {
            if let Some(Value::String(url)) = object.get_mut(field) {
                *url = solstone_core_journal_config::portal_url_with_language(url, Some(language));
            }
        }
    }
    operation
}

pub(crate) fn localize_handoff(
    mut operation: Value,
    locale: &str,
    portal_language: Option<&str>,
) -> Value {
    operation = with_portal_language(operation, portal_language);
    let Some(guidance) = operation.get_mut("guidance") else {
        return operation;
    };
    let Some(reference) = guidance.as_str().filter(|value| {
        value
            .trim_start_matches('!')
            .starts_with("journal.window.handoff.")
    }) else {
        return operation;
    };
    let (id, status) = reference.split_once(' ').unwrap_or((reference, ""));
    *guidance = Value::String(match id {
        // Existing operation records can carry the retired identifier.
        "journal.window.handoff.spl.outcome.guidance.relay.rejected"
        | "journal.window.handoff.spl.relay.rejected.with.status" => strings(
            locale,
            "journal.window.handoff.spl.relay.rejected.with.status",
            [("http_status", status)],
        ),
        _ => text(locale, id),
    });
    operation
}

/// Resolve the client preference within the locales packaged in this binary.
pub(crate) fn request_locale(headers: &HeaderMap) -> &'static str {
    let mut values = headers.get_all(LOCALE_HEADER).iter();
    let Some(value) = values.next().and_then(|value| value.to_str().ok()) else {
        return ENGLISH;
    };
    if values.next().is_some() {
        return ENGLISH;
    }
    packaged_locale(Some(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn with_portal_language_rewrites_operation_and_access_portal_urls_for_burmese() {
        let operation = json!({
            "phase": "subscribing",
            "portal_url": "https://services.solstone.app/enable/spp?nonce=abc&assertion=a%2Fb%3D",
            "subscribe_url": "https://services.solstone.app/confidential-processing",
            "api_url": "https://services.solstone.app/handoff/spp?nonce=abc"
        });
        let burmese = localize_handoff(operation.clone(), ENGLISH, Some("my"));
        assert_eq!(
            burmese["portal_url"],
            "https://services.solstone.app/enable/spp?nonce=abc&assertion=a%2Fb%3D&lang=my"
        );
        assert_eq!(
            burmese["subscribe_url"],
            "https://services.solstone.app/confidential-processing?lang=my"
        );
        assert_eq!(
            burmese["api_url"],
            "https://services.solstone.app/handoff/spp?nonce=abc"
        );

        let english = localize_handoff(operation.clone(), ENGLISH, None);
        assert_eq!(english, operation);

        let journal_limit = json!({
            "phase": "journal_limit",
            "subscribe_url": "https://services.solstone.app/limit?tier=pro"
        });
        assert_eq!(
            localize_handoff(journal_limit, ENGLISH, Some("zh-Hans"))["subscribe_url"],
            "https://services.solstone.app/limit?tier=pro&lang=zh-hans"
        );

        let ended_access = json!({
            "state": "ended",
            "subscribe_url": "https://services.solstone.app/confidential-processing"
        });
        assert_eq!(
            with_portal_language(ended_access.clone(), Some("de"))["subscribe_url"],
            "https://services.solstone.app/confidential-processing?lang=de"
        );
        assert_eq!(
            with_portal_language(ended_access.clone(), Some("en-US")),
            ended_access
        );
        assert_eq!(
            localize_handoff(operation.clone(), "vi", Some("vi")),
            operation
        );
        assert_eq!(
            with_portal_language(ended_access.clone(), Some("vi")),
            ended_access
        );
    }

    fn parse_js_string_map(
        source: &str,
        const_name: &str,
    ) -> std::collections::BTreeMap<String, String> {
        let anchor = format!("const {const_name} = {{");
        let start = source
            .find(&anchor)
            .unwrap_or_else(|| panic!("{const_name} missing from date_format.js"))
            + anchor.len();
        let end = source[start..]
            .find("};")
            .unwrap_or_else(|| panic!("{const_name} closing brace missing in date_format.js"));
        let mut map = std::collections::BTreeMap::new();
        for line in source[start..start + end].lines() {
            let trimmed = line.trim().trim_end_matches(',');
            if trimmed.is_empty() || trimmed.starts_with("//") {
                continue;
            }
            let (raw_key, raw_val) = trimmed
                .split_once(':')
                .unwrap_or_else(|| panic!("unexpected entry in {const_name}: {trimmed}"));
            let key = raw_key.trim().trim_matches('\'').trim_matches('"');
            let val = raw_val.trim().trim_matches('\'').trim_matches('"');
            assert!(
                !key.is_empty() && !val.is_empty(),
                "empty key or value in {const_name}: {trimmed}"
            );
            map.insert(key.to_owned(), val.to_owned());
        }
        map
    }

    #[test]
    fn the_portal_language_list_covers_every_packaged_language_the_portal_has() {
        let script = include_str!("../assets/static/external-navigation.js");
        let anchor = "const SUPPORTED_PORTAL_LANGUAGES = new Set([";
        let start = script.find(anchor).expect("portal language list") + anchor.len();
        let end = start
            + script[start..]
                .find("]);")
                .expect("portal language list end");
        let listed: std::collections::BTreeSet<String> = script[start..end]
            .split(',')
            .map(|item| item.trim().trim_matches('\'').to_owned())
            .filter(|item| !item.is_empty())
            .collect();
        let packaged: std::collections::BTreeSet<String> =
            solstone_core_journal_config::packaged_locales()
                .iter()
                .filter(|tag| **tag != ENGLISH)
                .filter(|tag| {
                    !solstone_core_journal_config::ENGLISH_ONLY_PORTAL_LOCALES.contains(tag)
                })
                .map(|tag| tag.to_ascii_lowercase())
                .collect();
        assert_eq!(listed, packaged);
    }

    #[test]
    fn every_entity_type_has_a_word_in_every_packaged_language() {
        let words = parse_js_string_map(
            include_str!("../assets/static/date_format.js"),
            "ENTITY_TYPE_WORDS",
        );
        for entity_type in solstone_core_entity::ENTITY_TYPES {
            let word = words
                .get(&entity_type.to_lowercase())
                .unwrap_or_else(|| panic!("missing ENTITY_TYPE_WORDS entry for {entity_type}"));
            for locale in solstone_core_journal_config::packaged_locales() {
                let shown = text(locale, &format!("journal.window.shared.entity.type.{word}"));
                assert!(
                    !shown.trim().is_empty(),
                    "blank {entity_type} word in {locale}"
                );
            }
        }
        // A company is any organized group, and an older entry can be stored as
        // an organization. Both read the same.
        assert_eq!(words["organization"], words["company"]);
        assert_eq!(
            text(ENGLISH, "journal.window.shared.entity.type.company"),
            "organization"
        );
    }

    #[test]
    fn dashboard_import_items_map_to_packaged_window_catalog_messages() {
        let registered =
            solstone_core_format::content::kinds::DashboardImportItem::all_registered();
        assert!(
            !registered.is_empty(),
            "DashboardImportItem::all_registered() returned empty"
        );
        let date_format_js = include_str!("../assets/static/date_format.js");
        let kinds = parse_js_string_map(date_format_js, "IMPORT_ITEM_KINDS");
        let sources = parse_js_string_map(date_format_js, "IMPORT_ITEM_SOURCES");
        assert!(!kinds.is_empty(), "IMPORT_ITEM_KINDS parsed empty");
        assert!(!sources.is_empty(), "IMPORT_ITEM_SOURCES parsed empty");

        let mut rendered_by_source = std::collections::BTreeMap::new();
        for item in &registered {
            let kind_suffix = kinds.get(item.kind).unwrap_or_else(|| {
                panic!("missing IMPORT_ITEM_KINDS entry for kind {:?}", item.kind)
            });
            let source_suffix = sources.get(item.source).unwrap_or_else(|| {
                panic!(
                    "missing IMPORT_ITEM_SOURCES entry for source {:?}",
                    item.source
                )
            });
            let kind_text = text(
                ENGLISH,
                &format!("journal.window.shared.import.item.kind.{kind_suffix}"),
            );
            let source_text = text(
                ENGLISH,
                &format!("journal.window.shared.import.item.source.{source_suffix}"),
            );
            assert!(!kind_text.trim().is_empty(), "blank kind for {item:?}");
            assert!(!source_text.trim().is_empty(), "blank source for {item:?}");
            let label = strings(
                ENGLISH,
                "journal.window.shared.import.item.label",
                [
                    ("kind", kind_text.as_str()),
                    ("source", source_text.as_str()),
                ],
            );
            assert!(!label.trim().is_empty(), "blank label for {item:?}");
            rendered_by_source.insert(item.source, source_text);
        }

        let unique_labels: std::collections::BTreeSet<&str> =
            rendered_by_source.values().map(String::as_str).collect();
        assert_eq!(
            unique_labels.len(),
            rendered_by_source.len(),
            "distinct DashboardImportItem sources must render distinct labels: {rendered_by_source:?}"
        );
    }
}
