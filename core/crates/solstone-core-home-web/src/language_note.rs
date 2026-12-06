// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The one-time today note for a language the speech model can't transcribe.
//!
//! The note reaches a journal whose own language, or whose viewer's interface
//! language, is one the speech model has no support for. It shows once per
//! journal: dismissing it records `convey.language_note_seen` in
//! `config/journal.json`, beside the shell's one-time pin offers. Both
//! languages resolve through the packaged window locales, so a build that
//! packages only English never shows it.

use std::path::{Path, PathBuf};

use axum::{
    Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};
use solstone_core_convey_http::window_catalog::{ENGLISH, packaged_locale};
use solstone_core_journal_config::read_journal_config;
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::LockOptions;

const SEEN_KEY: &str = "language_note_seen";
const IDENTITY_LANGUAGE_KEY: &str = "language";

/// Interface languages the speech model can't transcribe, each with its own
/// name in its own script. The note names the language this way in every
/// interface language.
const UNTRANSCRIBED: [(&str, &str); 5] = [
    ("zh-Hans", "中文"),
    ("hi", "हिन्दी"),
    ("th", "ไทย"),
    ("te", "తెలుగు"),
    ("my", "မြန်မာ"),
];

fn untranscribed(locale: &str) -> Option<(&'static str, &'static str)> {
    UNTRANSCRIBED
        .iter()
        .copied()
        .find(|(tag, _)| *tag == locale)
}

/// The journal's own language, resolved through the packaged locales.
fn journal_language(config: &Map<String, Value>) -> Option<&'static str> {
    let tag = config
        .get("identity")?
        .as_object()?
        .get(IDENTITY_LANGUAGE_KEY)?
        .as_str()?
        .trim();
    if tag.is_empty() {
        return None;
    }
    let resolved = packaged_locale(Some(tag));
    (resolved != ENGLISH).then_some(resolved)
}

fn seen(config: &Map<String, Value>) -> bool {
    config
        .get("convey")
        .and_then(|convey| convey.get(SEEN_KEY))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Pure decision: the language the note names, or `None` when it stays away.
/// The journal's language wins over the viewer's interface language.
pub(crate) fn note_language(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
) -> Option<(&'static str, &'static str)> {
    if config.is_some_and(seen) {
        return None;
    }
    config
        .and_then(journal_language)
        .and_then(untranscribed)
        .or_else(|| untranscribed(interface_locale))
}

/// The value the pulse payload carries as `language_note`.
pub(crate) fn pulse_value(journal_root: &Path, interface_locale: &str) -> Value {
    let read = read_journal_config(journal_root).ok();
    let config = read.as_ref().and_then(|read| read.config.as_ref());
    match note_language(config, interface_locale) {
        Some((tag, name)) => json!({ "tag": tag, "name": name }),
        None => Value::Null,
    }
}

fn mark_seen(config: &mut Map<String, Value>) -> Result<bool, ()> {
    if config
        .get("convey")
        .is_some_and(|convey| !convey.is_object())
    {
        return Err(());
    }
    if seen(config) {
        return Ok(false);
    }
    config
        .entry("convey".to_owned())
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .expect("convey is an object")
        .insert(SEEN_KEY.to_owned(), Value::Bool(true));
    Ok(true)
}

/// `PUT /app/home/api/language-note`: the owner dismissed the note.
pub(crate) async fn dismiss(State(journal_root): State<PathBuf>) -> Response {
    let saved = tokio::task::spawn_blocking(move || {
        mutate_journal_config(
            &journal_root,
            LockOptions::default(),
            |config| match mark_seen(config) {
                Ok(changed) => JournalConfigMutation {
                    changed,
                    value: Ok(()),
                },
                Err(()) => JournalConfigMutation {
                    changed: false,
                    value: Err(()),
                },
            },
        )
    })
    .await;
    match saved {
        Ok(Ok(transaction)) if transaction.value.is_ok() => {
            (StatusCode::OK, Json(json!({ "seen": true }))).into_response()
        }
        Ok(Ok(_)) => StatusCode::CONFLICT.into_response(),
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use super::{mark_seen, note_language};
    use serde_json::{Map, Value, json};

    fn config(value: Value) -> Map<String, Value> {
        value.as_object().expect("object").clone()
    }

    #[test]
    fn interface_language_alone_reaches_the_note_only_when_packaged() {
        // The interface locale arrives already negotiated against the
        // packaged locales, so English never matches.
        assert_eq!(note_language(None, "en-US"), None);
        assert_eq!(note_language(None, "th").map(|(tag, _)| tag), Some("th"));
        assert_eq!(note_language(None, "es-419"), None);
    }

    #[test]
    fn every_untranscribed_language_has_its_own_name() {
        for tag in ["zh-Hans", "hi", "th", "te", "my"] {
            let (found, name) = note_language(None, tag).expect("untranscribed");
            assert_eq!(found, tag);
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn dismissal_is_once_per_journal_whatever_the_language() {
        let mut stored = config(json!({ "identity": { "language": "th" } }));
        assert!(mark_seen(&mut stored).expect("marks"));
        assert!(!mark_seen(&mut stored).expect("idempotent"));
        assert_eq!(stored["convey"]["language_note_seen"], json!(true));
        assert_eq!(note_language(Some(&stored), "hi"), None);
    }

    #[test]
    fn mark_seen_keeps_sibling_convey_keys_and_refuses_a_corrupt_convey() {
        let mut stored = config(json!({ "convey": { "pin_offers_seen": ["home"] } }));
        mark_seen(&mut stored).expect("marks");
        assert_eq!(stored["convey"]["pin_offers_seen"], json!(["home"]));
        let mut corrupt = config(json!({ "convey": "nope" }));
        assert!(mark_seen(&mut corrupt).is_err());
    }

    #[test]
    fn unusable_journal_language_falls_back_to_the_interface() {
        for value in [
            json!(""),
            json!("   "),
            json!(null),
            json!(42),
            json!("xx-unknown"),
        ] {
            let stored = config(json!({ "identity": { "language": value } }));
            assert_eq!(note_language(Some(&stored), "en-US"), None);
            assert_eq!(
                note_language(Some(&stored), "hi").map(|(tag, _)| tag),
                Some("hi")
            );
        }
    }
}
