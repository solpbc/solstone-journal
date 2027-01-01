// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the journal's own language still has to fetch, for setup and for the pages that follow it.

use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_journal_config::computer_languages::computer_languages;
use solstone_core_journal_config::speech_language::{
    LanguageFoundIn, ReleaseCatalog, TRANSCRIBE_LANGUAGE_CHECK_KEY, TRANSCRIBE_LANGUAGE_KEY,
    explicit_transcribe_language, first_only_parakeet_hears, language_check_mark,
    language_is_checked, raw_identity_language,
};
use solstone_core_journal_config_write::{
    JournalConfigMutation, LockOptions, mutate_journal_config,
};

use super::readiness::{HostPackSnapshot, HostSpeechReadiness};
use super::router::{SpeechRouter, language_check_is_due};
use super::{
    HostedSpeechCapabilities, PackDemand, SpeechRouteDecision, ask_for_pack,
    ask_to_recheck_waiting_speech, setup_is_complete, this_computers_packs,
};

/// The engine new recordings in the journal's own language go to, and what it still needs.
#[derive(Clone, Debug)]
pub enum JournalSpeech {
    Parakeet,
    Pack {
        demand: PackDemand,
        snapshot: Box<HostPackSnapshot>,
        /// Parakeet transcribes until the pack is here.
        parakeet_stands_in: bool,
    },
    /// Nothing is fetched for it now: the speech goes to confidential processing, or to a pack
    /// that is asked for with the first recording.
    NothingToFetch,
}

/// The engine this journal's own language uses. `setup_language` is the one that finishing setup
/// will save, for a journal that hasn't yet.
pub fn journal_speech(journal_root: &Path, setup_language: &str) -> JournalSpeech {
    let Ok(read) = solstone_core_journal_config::read_journal_config(journal_root) else {
        return JournalSpeech::Parakeet;
    };
    let config = as_setup_will_leave(read.config.unwrap_or_default(), setup_language);
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let catalog = ReleaseCatalog::for_target(os, arch);
    let readiness = this_computers_packs(journal_root, &catalog);
    journal_speech_with(&config, &catalog, readiness.as_ref(), os, arch)
}

fn journal_speech_with(
    config: &Map<String, Value>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    os: &str,
    arch: &str,
) -> JournalSpeech {
    let router = SpeechRouter {
        config: Some(config),
        catalog,
        readiness,
        hosted_caps: &HostedSpeechCapabilities::production_default(),
        os,
        arch,
    };
    let (language, route) = router.route(None);
    let pack = |demand: PackDemand, parakeet_stands_in| JournalSpeech::Pack {
        snapshot: Box::new(readiness.probe(&demand)),
        demand,
        parakeet_stands_in,
    };
    match route {
        SpeechRouteDecision::BaselineLocal { pack: Some(demand) } => pack(demand, true),
        SpeechRouteDecision::BaselineLocal { pack: None } => JournalSpeech::Parakeet,
        // Parakeet isn't here either, and the language has no pack on its way.
        SpeechRouteDecision::Wait(wait) if language.is_baseline() => match wait.demand {
            Some(demand) => pack(demand, false),
            None => JournalSpeech::Parakeet,
        },
        SpeechRouteDecision::AdditionalLocal { demand, .. } if language.is_baseline() => {
            pack(demand, false)
        }
        _ => JournalSpeech::NothingToFetch,
    }
}

/// The settings this journal will have once setup saves its language, which it does at the end and
/// only for one that isn't English.
fn with_setup_language(mut config: Map<String, Value>, setup_language: &str) -> Map<String, Value> {
    if !setup_is_complete(&config) && raw_identity_language(&config).is_none() {
        let identity = config
            .entry("identity".to_owned())
            .or_insert_with(|| json!({}));
        if let Some(identity) = identity.as_object_mut() {
            identity.insert("language".to_owned(), setup_language.into());
        }
    }
    config
}

/// Those settings, for a journal [`keep_on_parakeet`] has already had its say about. What setup
/// finishes with has nothing to look through, so its pack can be fetched right away.
fn as_setup_will_leave(config: Map<String, Value>, setup_language: &str) -> Map<String, Value> {
    let mut config = with_setup_language(config, setup_language);
    if !setup_is_complete(&config) && !language_is_checked(&config) {
        let transcribe = config
            .entry("transcribe".to_owned())
            .or_insert_with(|| json!({}));
        if let Some(transcribe) = transcribe.as_object_mut() {
            transcribe.insert(
                TRANSCRIBE_LANGUAGE_CHECK_KEY.to_owned(),
                language_check_mark(None),
            );
        }
    }
    config
}

/// Setup's first step that saves something: keep a journal on Parakeet when this computer is also
/// set to a language only Parakeet hears, then ask for what its speech needs. `browser_languages`
/// are those of the page setup runs in. Returns what to fetch when that isn't a pack, which is
/// asked for here.
pub fn prepare_setup_speech(
    journal_root: &Path,
    setup_language: &str,
    browser_languages: &[String],
) -> JournalSpeech {
    let languages = || {
        let mut languages = computer_languages();
        languages.extend_from_slice(browser_languages);
        languages
    };
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    let catalog = ReleaseCatalog::for_target(os, arch);
    if let Err(error) = keep_on_parakeet(journal_root, setup_language, &catalog, languages) {
        log::warn!("setup couldn't save the spoken language: {error:?}");
    }
    let speech = journal_speech(journal_root, setup_language);
    if let JournalSpeech::Pack { demand, .. } = &speech {
        ask_for_journal_pack(journal_root, demand);
    }
    speech
}

/// Have the running service fetch the pack for the journal's own language.
pub fn ask_for_journal_pack(journal_root: &Path, demand: &PackDemand) {
    let catalog = ReleaseCatalog::for_target(std::env::consts::OS, std::env::consts::ARCH);
    ask_for_pack(journal_root, &catalog, demand, "setup");
}

fn keep_on_parakeet(
    journal_root: &Path,
    setup_language: &str,
    catalog: &ReleaseCatalog,
    languages: impl FnOnce() -> Vec<String>,
) -> Result<(), solstone_core_journal_config_write::ConfigMutationError> {
    let applies = |config: &Map<String, Value>| {
        let planned = with_setup_language(config.clone(), setup_language);
        let language = super::router::journal_language(Some(&planned));
        !setup_is_complete(config)
            && explicit_transcribe_language(config).is_none()
            && language_check_is_due(Some(&planned), catalog, &language)
    };
    let current = solstone_core_journal_config::read_journal_config(journal_root)
        .ok()
        .map(|read| read.config.unwrap_or_default());
    if !current.as_ref().is_some_and(applies) {
        return Ok(());
    }
    let languages = languages();
    let Some(found) = first_only_parakeet_hears(languages.iter().map(String::as_str)) else {
        return Ok(());
    };
    mutate_journal_config(journal_root, LockOptions::default(), |config| {
        let transcribe = applies(config).then(|| {
            config
                .entry("transcribe".to_owned())
                .or_insert_with(|| json!({}))
        });
        let Some(transcribe) = transcribe.and_then(Value::as_object_mut) else {
            return JournalConfigMutation {
                changed: false,
                value: (),
            };
        };
        transcribe.insert(TRANSCRIBE_LANGUAGE_KEY.to_owned(), found.into());
        transcribe.insert(
            TRANSCRIBE_LANGUAGE_CHECK_KEY.to_owned(),
            language_check_mark(Some((found, LanguageFoundIn::Computer))),
        );
        JournalConfigMutation {
            changed: true,
            value: (),
        }
    })
    .map(drop)
}

/// Setup just finished, so the running service can ask for the journal's pack by itself.
pub fn setup_speech_is_settled(journal_root: &Path) {
    if let Err(error) = ask_to_recheck_waiting_speech(journal_root) {
        log::debug!("the speech service will look again when it next starts: {error}");
    }
}

#[cfg(test)]
mod tests {
    use super::super::readiness::HostPackReadinessState;
    use super::super::test_computer::{
        Computer, checked, on_confidential_processing, read_config, write_config,
    };
    use super::*;

    fn catalog() -> ReleaseCatalog {
        ReleaseCatalog::for_target("linux", "x86_64")
    }

    #[test]
    fn setup_fetches_the_one_engine_the_journal_will_use() {
        let speech = |config: &Value, setup_language, state, parakeet| {
            let config = as_setup_will_leave(config.as_object().unwrap().clone(), setup_language);
            let computer = Computer { state, parakeet };
            match journal_speech_with(&config, &catalog(), &computer, "linux", "x86_64") {
                JournalSpeech::Parakeet => "parakeet".to_owned(),
                JournalSpeech::Pack {
                    demand,
                    parakeet_stands_in,
                    ..
                } => format!(
                    "{} pack, stands in: {parakeet_stands_in}",
                    demand.language_tag
                ),
                JournalSpeech::NothingToFetch => "nothing".to_owned(),
            }
        };
        use HostPackReadinessState::{Downloading, NotInstalledAuto, Ready, Suppressed};
        let new = json!({});
        for (setup_language, expected) in [
            ("en-US", "en-US pack, stands in: false"),
            ("de", "de pack, stands in: false"),
            ("sv", "parakeet"),
            ("hi", "nothing"),
            ("ko", "nothing"),
        ] {
            assert_eq!(
                speech(&new, setup_language, NotInstalledAuto, false),
                expected,
                "{setup_language}"
            );
        }
        // Windows comes with Parakeet, and a Mac may have it already. The pack is still fetched.
        for (setup_language, expected) in [
            ("en-US", "en-US pack, stands in: true"),
            ("de", "de pack, stands in: true"),
            ("sv", "parakeet"),
        ] {
            assert_eq!(
                speech(&new, setup_language, NotInstalledAuto, true),
                expected,
                "{setup_language}"
            );
        }
        // Once setup is done, its recordings are looked through before that.
        let done = json!({"setup": {"completed_at": 1_790_000_000.0}});
        assert_eq!(speech(&done, "en-US", NotInstalledAuto, true), "parakeet");
        // A saved language wins over the one setup runs in.
        assert_eq!(speech(&checked("sv"), "en-US", Ready, false), "parakeet");
        // An upgrade keeps its Parakeet until the pack is here.
        let english = checked("en-US");
        assert_eq!(
            speech(&english, "en-US", Downloading, true),
            "en-US pack, stands in: true"
        );
        assert_eq!(
            speech(&english, "en-US", Ready, true),
            "en-US pack, stands in: false"
        );
        assert_eq!(speech(&english, "en-US", Suppressed, false), "parakeet");
        let confidential = on_confidential_processing(json!({}));
        assert_eq!(
            speech(&confidential, "en-US", NotInstalledAuto, false),
            "nothing"
        );
    }

    #[test]
    fn setup_keeps_a_journal_on_parakeet_when_the_computer_also_speaks_swedish() {
        let journal = tempfile::tempdir().unwrap();
        let after = |config: &Value, setup_language, computer: &[&str]| {
            write_config(journal.path(), config);
            keep_on_parakeet(journal.path(), setup_language, &catalog(), || {
                computer.iter().map(ToString::to_string).collect()
            })
            .unwrap();
            Value::Object(read_config(journal.path()))
        };
        let new = json!({});
        let swedish = json!({"transcribe": {
            "language": "sv",
            "language_check": {"version": 1, "found": "sv", "from": "computer"}
        }});
        assert_eq!(after(&new, "en-US", &["sv-SE"]), swedish);
        assert_eq!(after(&new, "en-US", &["en-US", "sv-SE"]), swedish);
        assert_eq!(after(&new, "de", &["de-DE", "en", "sv"]), swedish);

        for (config, setup_language, computer) in [
            (&new, "en-US", &["en-US", "de-DE"][..]),
            (&new, "en-US", &[]),
            // Korean has only its pack, so the other languages of the computer change nothing.
            (&new, "ko", &["ko-KR", "en-US", "ru-RU"]),
            // The owner already chose.
            (&json!({"transcribe": {"language": "de"}}), "en-US", &["sv"]),
            (&checked("en-US"), "en-US", &["sv"]),
            // Past setup, the recordings say more than the computer does.
            (
                &json!({"setup": {"completed_at": 1_790_000_000.0}}),
                "en-US",
                &["sv"],
            ),
        ] {
            assert_eq!(
                after(config, setup_language, computer),
                *config,
                "{config} {setup_language} {computer:?}"
            );
        }
    }
}
