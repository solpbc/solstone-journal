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
    ActiveSpeechLane, LanguageNoteDecision, LanguageNoteKind, ReleaseCatalog, SpeechSelectionInput,
    catalog_with_optional_journal_pilots, desktop_local_target_supported,
    explicit_transcribe_language, raw_identity_language, resolve_speech_language,
};
use solstone_core_journal_config_write::{JournalConfigMutation, mutate_journal_config};
use solstone_core_journal_io::LockOptions;

const SEEN_KEY: &str = "language_note_seen";

/// Read-only transfer estimate for Today's optional local speech-pack note.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpeechNoteTransfer {
    pub model_bytes: Option<u64>,
    pub incremental_bytes: Option<u64>,
    pub total_bytes_complete: bool,
}

/// Read-only host readiness probe injected by the dashboard shell so Today's
/// `language_note` reflects exact cold or warm-reused (`0 B`) transfer sizes
/// without mutating host state or starting downloads.
pub type SpeechNoteReadinessProbe =
    std::sync::Arc<dyn Fn(&str, &str, &str) -> SpeechNoteTransfer + Send + Sync>;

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
        let mut note =
            catalog.language_note_for(raw, os, arch, active_lane, hosted_admits_language(raw))?;
        // Recordings follow the spoken language, which can be chosen apart from the journal's.
        let spoken = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: config.and_then(explicit_transcribe_language),
            raw_configured_journal_language: Some(raw),
            ..Default::default()
        });
        if catalog.waits_until_offered(spoken.tag_str()) {
            note.kind = LanguageNoteKind::WaitsUntilOffered;
        }
        Some(note)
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
#[cfg(test)]
pub(crate) fn language_note_value_with(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    hosted_admits_language: impl Fn(&str) -> bool,
    complete_incremental_bytes: Option<u64>,
    os: &str,
    arch: &str,
) -> Value {
    language_note_value_with_probe(
        config,
        interface_locale,
        catalog,
        hosted_admits_language,
        complete_incremental_bytes,
        None,
        os,
        arch,
    )
}

/// Serialize the Today Note A value using an optional read-only host readiness probe.
#[allow(clippy::too_many_arguments)]
pub(crate) fn language_note_value_with_probe(
    config: Option<&Map<String, Value>>,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    hosted_admits_language: impl Fn(&str) -> bool,
    complete_incremental_bytes: Option<u64>,
    probe: Option<&SpeechNoteReadinessProbe>,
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
        LanguageNoteKind::WaitsUntilOffered => json!({
            "tag": decision.tag,
            "name": decision.name,
            "kind": decision.kind.as_str(),
        }),
        LanguageNoteKind::LocalPilot | LanguageNoteKind::HostedUnavailableLocalPilot => {
            let (model_bytes, incremental_bytes, total_bytes_complete) = match probe {
                Some(probe) => {
                    let transfer = catalog
                        .offer_for(decision.tag)
                        .and_then(|offer| {
                            offer
                                .family_id
                                .map(|family_id| probe(decision.tag, family_id, offer.profile_id))
                        })
                        .unwrap_or_default();
                    let complete =
                        transfer.total_bytes_complete && transfer.incremental_bytes.is_some();
                    (
                        transfer.model_bytes,
                        complete.then_some(transfer.incremental_bytes).flatten(),
                        complete,
                    )
                }
                None => (
                    decision.model_bytes,
                    complete_incremental_bytes,
                    complete_incremental_bytes.is_some(),
                ),
            };
            json!({
                "tag": decision.tag,
                "name": decision.name,
                "kind": decision.kind.as_str(),
                "offer_state": decision.offer_state.as_str(),
                "active_lane": decision.active_lane.as_str(),
                "model_bytes": model_bytes,
                "incremental_bytes": incremental_bytes,
                "total_bytes_complete": total_bytes_complete,
                "settings_href": "/app/settings/#transcription",
            })
        }
    }
}

/// The value the pulse payload carries as `language_note` using an injected [`ReleaseCatalog`]
/// and optional read-only [`SpeechNoteReadinessProbe`].
pub(crate) fn pulse_value_with(
    journal_root: &Path,
    interface_locale: &str,
    catalog: &ReleaseCatalog,
    probe: Option<&SpeechNoteReadinessProbe>,
) -> Value {
    let read = read_journal_config(journal_root).ok();
    let config = read.as_ref().and_then(|read| read.config.as_ref());
    language_note_value_with_probe(
        config,
        interface_locale,
        catalog,
        |_| false,
        None,
        probe,
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

/// The value the pulse payload carries as `language_note`.
#[cfg(test)]
#[allow(dead_code)]
pub(crate) fn pulse_value(journal_root: &Path, interface_locale: &str) -> Value {
    pulse_value_with(
        journal_root,
        interface_locale,
        &ReleaseCatalog::default(),
        None,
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
    fn indonesian_note_follows_the_journal_language_over_the_interface() {
        let release = super::ReleaseCatalog::default();
        let decide = |stored: &Map<String, Value>, locale| {
            super::note_decision_with(Some(stored), locale, &release, |_| false, "linux", "x86_64")
                .expect("a note")
        };
        let unenrolled = config(json!({ "identity": { "language": "id" } }));
        for locale in ["en-US", "th"] {
            let note = decide(&unenrolled, locale);
            assert_eq!(note.tag, "id");
            assert_eq!(note.kind, super::LanguageNoteKind::Unsupported);
        }
        let enrolled = config(json!({
            "identity": { "language": "id" },
            "transcribe": { "pilots": ["id"] }
        }));
        assert_eq!(
            decide(&enrolled, "en-US").kind,
            super::LanguageNoteKind::LocalPilot
        );
    }

    #[test]
    fn a_korean_journal_hears_that_its_recordings_wait_unless_it_speaks_another_language() {
        let release = super::ReleaseCatalog::default();
        let kind = |stored: Value| {
            super::note_decision_with(
                Some(&config(stored)),
                "ko",
                &release,
                |_| false,
                "linux",
                "x86_64",
            )
            .expect("a note")
            .kind
        };
        assert_eq!(
            kind(json!({ "identity": { "language": "ko" } })),
            super::LanguageNoteKind::WaitsUntilOffered
        );
        // These recordings are transcribed today, so the note must not say they wait.
        for transcribed in [
            json!({}),
            json!({ "identity": { "language": "ko" }, "transcribe": { "language": "en-US" } }),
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

    #[test]
    fn readiness_probe_projects_cold_warm_zero_and_unknown_without_probing_dark() {
        use solstone_core_journal_config::speech_language::{PilotAdmission, ReleaseCatalog};
        use std::sync::Arc;
        use std::sync::atomic::{AtomicUsize, Ordering};

        // Dark/unenrolled journal never calls the readiness probe.
        let dark_calls = Arc::new(AtomicUsize::new(0));
        let dark_probe: super::SpeechNoteReadinessProbe = {
            let calls = Arc::clone(&dark_calls);
            Arc::new(move |_, _, _| {
                calls.fetch_add(1, Ordering::SeqCst);
                super::SpeechNoteTransfer {
                    model_bytes: Some(123),
                    incremental_bytes: Some(0),
                    total_bytes_complete: true,
                }
            })
        };
        let dark_cfg = config(json!({ "identity": { "language": "hi" } }));
        let dark_note = super::language_note_value_with_probe(
            Some(&dark_cfg),
            "en-US",
            &ReleaseCatalog::default(),
            |_| false,
            None,
            Some(&dark_probe),
            "linux",
            "x86_64",
        );
        assert_eq!(dark_note, json!({ "tag": "hi", "name": "हिन्दी" }));
        assert_eq!(dark_calls.load(Ordering::SeqCst), 0);

        // Warm shared-family reuse (e.g. Telugu already installed, Hindi enrolled) projects 0 B complete.
        let enrolled_hi = config(json!({
            "identity": { "language": "hi" },
            "transcribe": { "pilots": ["hi"] }
        }));
        let warm_probe: super::SpeechNoteReadinessProbe = Arc::new(|tag, family, profile| {
            assert_eq!(tag, "hi");
            assert_eq!(family, "indic-600m-ext2");
            assert_eq!(profile, "indic-600m-ext2-r1-hi");
            super::SpeechNoteTransfer {
                model_bytes: Some(660_678_093),
                incremental_bytes: Some(0),
                total_bytes_complete: true,
            }
        });
        let warm_note = super::language_note_value_with_probe(
            Some(&enrolled_hi),
            "en-US",
            &ReleaseCatalog::default(),
            |_| false,
            None,
            Some(&warm_probe),
            "linux",
            "x86_64",
        );
        assert_eq!(warm_note["tag"], "hi");
        assert_eq!(warm_note["kind"], "local_pilot");
        assert_eq!(warm_note["model_bytes"], 660_678_093);
        assert_eq!(warm_note["incremental_bytes"], 0);
        assert_eq!(warm_note["total_bytes_complete"], true);

        // Cold enrolled journal projects exact measured complete total.
        let cold_probe: super::SpeechNoteReadinessProbe =
            Arc::new(|_, _, _| super::SpeechNoteTransfer {
                model_bytes: Some(660_678_093),
                incremental_bytes: Some(671_532_237),
                total_bytes_complete: true,
            });
        let cold_note = super::language_note_value_with_probe(
            Some(&enrolled_hi),
            "en-US",
            &ReleaseCatalog::default(),
            |_| false,
            None,
            Some(&cold_probe),
            "linux",
            "x86_64",
        );
        assert_eq!(cold_note["incremental_bytes"], 671_532_237);
        assert_eq!(cold_note["total_bytes_complete"], true);

        // Malformed or error/unknown probe (complete=true with incremental_bytes=None, model_bytes=None)
        // fails closed and preserves model_bytes: null so Today shows no-estimate copy.
        let bad_probe: super::SpeechNoteReadinessProbe =
            Arc::new(|_, _, _| super::SpeechNoteTransfer {
                model_bytes: None,
                incremental_bytes: None,
                total_bytes_complete: true,
            });
        let bad_note = super::language_note_value_with_probe(
            Some(&enrolled_hi),
            "en-US",
            &ReleaseCatalog::default(),
            |_| false,
            None,
            Some(&bad_probe),
            "linux",
            "x86_64",
        );
        assert!(bad_note["model_bytes"].is_null());
        assert!(bad_note["incremental_bytes"].is_null());
        assert_eq!(bad_note["total_bytes_complete"], false);

        // Target-ineligible pilot family stays on the generic unsupported note without probing.
        let unqualified_te_catalog =
            ReleaseCatalog::with_telugu_local_pilot_for_targets(PilotAdmission::Enrolled, &[]);
        let te_cfg = config(json!({
            "identity": { "language": "te" },
            "transcribe": { "pilots": ["te"] }
        }));
        let te_note = super::language_note_value_with_probe(
            Some(&te_cfg),
            "en-US",
            &unqualified_te_catalog,
            |_| false,
            None,
            Some(&dark_probe),
            "linux",
            "x86_64",
        );
        assert_eq!(te_note, json!({ "tag": "te", "name": "తెలుగు" }));
        assert_eq!(dark_calls.load(Ordering::SeqCst), 0);
    }
}
