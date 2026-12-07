// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::sync::OnceLock;

use axum::http::HeaderMap;
use serde_json::Value;

pub(crate) use solstone_core_convey_http::window_catalog::packaged_locale;
pub(crate) use solstone_core_convey_http::window_catalog::{
    ENGLISH, MissingPage, Value as CopyValue, escape_html, html, language_tag, not_found, render,
    response_locale, strings, text,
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
    }
}
