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
use solstone_core_journal_config::read_journal_config;
use solstone_core_journal_config::speech_language::{
    ActiveSpeechLane, LanguageNoteDecision, LanguageNoteKind, ReleaseCatalog,
    catalog_with_optional_journal_pilots, desktop_local_target_supported, raw_identity_language,
};
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::LockOptions;

const SEEN_KEY: &str = "language_note_seen";

fn active_lane_for_home_note(
    config: Option<&Map<String, Value>>,
    os: &str,
    arch: &str,
) -> ActiveSpeechLane {
    let transcribe = config
        .and_then(|c| c.get("transcribe"))
        .and_then(Value::as_object);
    let explicit_backend = transcribe
        .and_then(|t| t.get("backend"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let confidential_audio = transcribe
        .and_then(|t| t.get("confidential_audio"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let has_confidential = config
        .and_then(|c| c.get("services"))
        .and_then(Value::as_object)
        .and_then(|s| s.get("confidential"))
        .and_then(Value::as_object)
        .is_some();
    if explicit_backend == Some("confidential")
        || (explicit_backend.is_none() && has_confidential && confidential_audio)
    {
        ActiveSpeechLane::Confidential
    } else if matches!(explicit_backend, Some("parakeet" | "parakeet-cpp"))
        || desktop_local_target_supported(os, arch)
    {
        ActiveSpeechLane::Local
    } else if has_confidential && confidential_audio {
        ActiveSpeechLane::Confidential
    } else {
        ActiveSpeechLane::Disabled
    }
}

fn seen(config: &Map<String, Value>) -> bool {
    config
        .get("convey")
        .and_then(|convey| convey.get(SEEN_KEY))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// Pure decision driven by [`ReleaseCatalog`]: journal raw `identity.language` wins over the
/// viewer's interface language without silently passing through UI locale negotiation.
pub(crate) fn note_decision_with(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    hosted_admits_language: impl Fn(&str) -> bool,
    os: &str,
    arch: &str,
) -> Option<LanguageNoteDecision> {
    if config.is_some_and(seen) {
        return None;
    }
    let effective_catalog = catalog_with_optional_journal_pilots(catalog, config);
    let catalog = &effective_catalog;
    let active_lane = active_lane_for_home_note(config, os, arch);
    let from_journal = config.and_then(raw_identity_language).and_then(|raw| {
        catalog.language_note_for(raw, os, arch, active_lane, hosted_admits_language(raw))
    });
    from_journal.or_else(|| {
        catalog.language_note_for(
            interface_locale,
            os,
            arch,
            active_lane,
            hosted_admits_language(interface_locale),
        )
    })
}

/// Pure decision: the language the note names on the default release catalog, or `None` when it
/// stays away.
#[cfg(test)]
pub(crate) fn note_language(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
) -> Option<(&'static str, &'static str)> {
    let decision = note_decision_with(
        config,
        interface_locale,
        &ReleaseCatalog::default(),
        |_| false,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )?;
    Some((decision.tag, decision.name))
}

/// Serialize the Today Note A value for a given catalog and optional complete transfer size.
#[allow(clippy::too_many_arguments)]
pub(crate) fn language_note_value_with(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    hosted_admits_language: impl Fn(&str) -> bool,
    complete_incremental_bytes: Option<u64>,
    os: &str,
    arch: &str,
) -> Value {
    let Some(decision) = note_decision_with(
        config,
        interface_locale,
        catalog,
        hosted_admits_language,
        os,
        arch,
    ) else {
        return Value::Null;
    };
    match decision.kind {
        LanguageNoteKind::Unsupported => json!({
            "tag": decision.tag,
            "name": decision.name,
        }),
        LanguageNoteKind::LocalPilot | LanguageNoteKind::HostedUnavailableLocalPilot => {
            json!({
                "tag": decision.tag,
                "name": decision.name,
                "kind": decision.kind.as_str(),
                "offer_state": decision.offer_state.as_str(),
                "active_lane": decision.active_lane.as_str(),
                "model_bytes": decision.model_bytes,
                "incremental_bytes": complete_incremental_bytes,
                "total_bytes_complete": complete_incremental_bytes.is_some(),
                "settings_href": "/app/settings/#transcription",
            })
        }
    }
}

/// The value the pulse payload carries as `language_note` using an injected [`ReleaseCatalog`].
pub(crate) fn pulse_value_with(
    journal_root: &Path,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
) -> Value {
    let read = read_journal_config(journal_root).ok();
    let config = read.as_ref().and_then(|read| read.config.as_ref());
    language_note_value_with(
        config,
        interface_locale,
        catalog,
        |_| false,
        None,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

/// The value the pulse payload carries as `language_note`.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn pulse_value(journal_root: &Path, interface_locale: &str) -> Value {
    pulse_value_with(journal_root, interface_locale, &ReleaseCatalog::default())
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

    #[test]
    fn raw_identity_language_and_pilot_catalog_drive_today_note_shape() {
        use solstone_core_journal_config::speech_language::{PilotAdmission, ReleaseCatalog};

        let stored_te = config(json!({ "identity": { "language": "te" } }));
        let dark_val = super::language_note_value_with(
            Some(&stored_te),
            "en-US",
            &ReleaseCatalog::default(),
            |_| false,
            None,
            "macos",
            "aarch64",
        );
        assert_eq!(dark_val, json!({ "tag": "te", "name": "తెలుగు" }));

        let pilot_catalog = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled);
        let pilot_local = super::language_note_value_with(
            Some(&stored_te),
            "en-US",
            &pilot_catalog,
            |_| false,
            None,
            "macos",
            "aarch64",
        );
        assert_eq!(pilot_local["tag"], "te");
        assert_eq!(pilot_local["name"], "తెలుగు");
        assert_eq!(pilot_local["kind"], "local_pilot");
        assert_eq!(pilot_local["offer_state"], "pilot_enrolled");
        assert_eq!(pilot_local["active_lane"], "local");
        assert_eq!(pilot_local["model_bytes"], 660_678_093);
        assert!(pilot_local["incremental_bytes"].is_null());
        assert_eq!(pilot_local["total_bytes_complete"], false);
        assert_eq!(pilot_local["settings_href"], "/app/settings/#transcription");

        let stored_conf = config(json!({
            "identity": { "language": "te" },
            "transcribe": { "confidential_audio": true },
            "services": { "confidential": { "device": "abc" } }
        }));
        let pilot_hosted = super::language_note_value_with(
            Some(&stored_conf),
            "en-US",
            &pilot_catalog,
            |_| false,
            None,
            "macos",
            "aarch64",
        );
        assert_eq!(pilot_hosted["kind"], "hosted_unavailable_local_pilot");
        assert_eq!(pilot_hosted["active_lane"], "confidential");
    }
}
