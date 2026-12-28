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
    LanguageNoteDecision, LanguageNoteKind, ReleaseCatalog, SpeechSelectionInput,
    explicit_transcribe_language, raw_identity_language, resolve_speech_language,
};
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::LockOptions;
use solstone_core_system::speech_routing::active_speech_lane_from_config;

const SEEN_KEY: &str = "language_note_seen";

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
    let active_lane = active_speech_lane_from_config(config, os, arch);
    // Recordings follow the spoken language, which can be chosen apart from the journal's.
    let spoken = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: config.and_then(explicit_transcribe_language),
        raw_configured_journal_language: config.and_then(raw_identity_language),
        ..Default::default()
    });
    let note_for = |language: &str| {
        catalog.language_note_for(
            language,
            os,
            arch,
            active_lane,
            hosted_admits_language(language),
        )
    };
    // Says that recordings wait, so only the language they are in can bring it.
    let waits_on_hosted =
        |note: &LanguageNoteDecision| note.kind == LanguageNoteKind::HostedUnavailable;
    if let Some(note) = note_for(spoken.tag_str()).filter(waits_on_hosted) {
        return Some(note);
    }
    let from_journal = config.and_then(raw_identity_language).and_then(|raw| {
        let mut note = note_for(raw).filter(|note| !waits_on_hosted(note))?;
        if catalog.waits_until_offered(spoken.tag_str()) {
            note.kind = LanguageNoteKind::WaitsUntilOffered;
        }
        Some(note)
    });
    from_journal.or_else(|| note_for(interface_locale).filter(|note| !waits_on_hosted(note)))
}

/// Pure decision: the language the note names when no additional language is offered, or `None`
/// when it stays away.
#[cfg(test)]
pub(crate) fn note_language(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
) -> Option<(&'static str, &'static str)> {
    let decision = note_decision_with(
        config,
        interface_locale,
        &ReleaseCatalog::dark(),
        |_| false,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )?;
    Some((decision.tag, decision.name))
}

/// The value the pulse payload carries as `language_note`.
pub(crate) fn language_note_value(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    os: &str,
    arch: &str,
) -> Value {
    let Some(decision) = note_decision_with(config, interface_locale, catalog, |_| false, os, arch)
    else {
        return Value::Null;
    };
    let mut note = json!({ "tag": decision.tag, "name": decision.name });
    if decision.kind != LanguageNoteKind::Unsupported {
        note["kind"] = decision.kind.as_str().into();
    }
    note
}

/// [`language_note_value`] for the journal at `journal_root` on this computer.
pub(crate) fn pulse_value_with(
    journal_root: &Path,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
) -> Value {
    let read = read_journal_config(journal_root).ok();
    language_note_value(
        read.as_ref().and_then(|read| read.config.as_ref()),
        interface_locale,
        catalog,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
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
        for tag in ["zh-Hans", "hi", "th", "te", "my", "id"] {
            let (found, name) = note_language(None, tag).expect("untranscribed");
            assert_eq!(found, tag);
            assert!(!name.is_empty());
        }
    }

    #[test]
    fn the_journal_language_wins_over_the_interface() {
        let dark = super::ReleaseCatalog::dark();
        let stored = config(json!({ "identity": { "language": "id" } }));
        for locale in ["en-US", "th"] {
            let note = super::note_decision_with(
                Some(&stored),
                locale,
                &dark,
                |_| false,
                "linux",
                "x86_64",
            )
            .expect("a note");
            assert_eq!(note.tag, "id");
            assert_eq!(note.kind, super::LanguageNoteKind::Unsupported);
        }
    }

    #[test]
    fn a_japanese_journal_hears_that_its_recordings_wait_unless_it_speaks_another_language() {
        let release = super::ReleaseCatalog::default();
        let kind = |stored: Value| {
            super::note_decision_with(
                Some(&config(stored)),
                "ja",
                &release,
                |_| false,
                "linux",
                "x86_64",
            )
            .expect("a note")
            .kind
        };
        assert_eq!(
            kind(json!({ "identity": { "language": "ja" } })),
            super::LanguageNoteKind::WaitsUntilOffered
        );
        // These recordings are transcribed today, so the note must not say they wait.
        for transcribed in [
            json!({}),
            json!({ "identity": { "language": "ja" }, "transcribe": { "language": "en-US" } }),
        ] {
            assert_eq!(kind(transcribed), super::LanguageNoteKind::Unsupported);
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
    fn an_offered_language_is_named_only_where_confidential_processing_holds_its_recordings() {
        use solstone_core_journal_config::speech_language::OFFERED_LANGUAGE_TAGS;

        let release = super::ReleaseCatalog::default();
        let value = |stored: Value, os, arch| {
            super::language_note_value(Some(&config(stored)), "en-US", &release, os, arch)
        };
        for tag in OFFERED_LANGUAGE_TAGS {
            assert_eq!(
                value(
                    json!({ "identity": { "language": tag } }),
                    "linux",
                    "x86_64"
                ),
                Value::Null,
                "{tag} transcribes on this computer"
            );
            let hosted = json!({
                "identity": { "language": tag },
                "transcribe": { "confidential_audio": true },
                "services": { "confidential": { "device": "abc" } }
            });
            let note = value(hosted.clone(), "macos", "aarch64");
            assert_eq!(note["tag"], tag);
            assert_eq!(note["kind"], "hosted_unavailable");
            // Only recordings in the language wait, whatever the journal or its viewer reads.
            let spoken = json!({
                "identity": { "language": "en-US" },
                "transcribe": { "confidential_audio": true, "language": tag },
                "services": { "confidential": { "device": "abc" } }
            });
            assert_eq!(value(spoken, "macos", "aarch64")["tag"], tag);
            let another = json!({
                "identity": { "language": tag },
                "transcribe": { "confidential_audio": true, "language": "en-US" },
                "services": { "confidential": { "device": "abc" } }
            });
            assert_eq!(value(another, "macos", "aarch64"), Value::Null, "{tag}");
            let viewed = config(json!({
                "transcribe": { "confidential_audio": true },
                "services": { "confidential": { "device": "abc" } }
            }));
            assert_eq!(
                super::language_note_value(Some(&viewed), tag, &release, "macos", "aarch64"),
                Value::Null,
                "{tag} is only the viewer's language"
            );
            // The stored engine outlives the service and its audio switch. Nothing waits then.
            for left in [
                json!({ "transcribe": { "backend": "confidential" } }),
                json!({
                    "transcribe": { "backend": "confidential", "confidential_audio": false },
                    "services": { "confidential": { "device": "abc" } }
                }),
            ] {
                let mut left = left;
                left["identity"] = json!({ "language": tag });
                assert_eq!(value(left, "macos", "aarch64"), Value::Null, "{tag}");
            }
            // A computer that can't run the language has nothing to switch to.
            assert_eq!(value(hosted, "macos", "x86_64"), Value::Null, "{tag}");
        }
        assert_eq!(
            super::language_note_value(
                Some(&config(json!({ "identity": { "language": "te" } }))),
                "en-US",
                &super::ReleaseCatalog::dark(),
                "linux",
                "x86_64",
            ),
            json!({ "tag": "te", "name": "తెలుగు" })
        );
    }
}
