// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What Settings and Health say about a language that a pack and Parakeet both hear.

use super::test_computer::{
    ALL_STATES, Computer, DESKTOPS, checked, on_confidential_processing, write_config,
};
use super::*;

fn settings(
    config: &Value,
    computer: &Computer,
    (os, arch): (&str, &str),
) -> SettingsSpeechProjections {
    let journal = tempfile::tempdir().unwrap();
    write_config(journal.path(), config);
    read_settings_speech_projections(
        journal.path(),
        config.as_object(),
        &ReleaseCatalog::for_target(os, arch),
        computer,
        &HostedSpeechCapabilities::production_default(),
        os,
        arch,
    )
}

fn health(config: &Value, computer: &Computer, (os, arch): (&str, &str)) -> Value {
    let journal = tempfile::tempdir().unwrap();
    write_config(journal.path(), config);
    read_speech_packs_projection(
        journal.path(),
        config.as_object(),
        &ReleaseCatalog::for_target(os, arch),
        computer,
        &HostedSpeechCapabilities::production_default(),
        os,
        arch,
    )
}

#[test]
fn settings_says_when_parakeet_stands_in_and_what_it_still_has_to_fetch() {
    for desktop in DESKTOPS {
        for state in ALL_STATES {
            for parakeet in [true, false] {
                let case = format!("{desktop:?} {state:?} parakeet: {parakeet}");
                let page = settings(&checked("en-US"), &Computer { state, parakeet }, desktop);
                let language = page.speech_language.unwrap();
                assert_eq!(language["offer_state"], "ga", "{case}");
                let card = &language["readiness"];
                let coming = state.is_on_its_way();
                let stands_in = state != HostPackReadinessState::Ready && (!coming || parakeet);
                assert_eq!(card["parakeet_stands_in"], stands_in, "{case}");
                assert_eq!(
                    card["parakeet_download_bytes"].as_u64(),
                    (stands_in && !parakeet)
                        .then(|| parakeet_download_bytes(desktop.0, desktop.1))
                        .flatten(),
                    "{case}"
                );
                let packs = page.speech_packs.unwrap();
                let english = packs["packs"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|pack| pack["tag"] == "en-US")
                    .unwrap();
                assert_eq!(english["parakeet_covers"], true, "{case}");
                assert_eq!(english["parakeet_stands_in"], stands_in, "{case}");
            }
        }
    }
}

#[test]
fn settings_says_a_language_only_parakeet_hears_still_needs_its_files() {
    let pack = HostPackReadinessState::Ready;
    for desktop in DESKTOPS {
        for parakeet in [true, false] {
            let computer = Computer {
                state: pack,
                parakeet,
            };
            let page = settings(&checked("sv"), &computer, desktop);
            let card = &page.speech_language.unwrap()["readiness"];
            assert_eq!(card["parakeet_stands_in"], false);
            assert_eq!(
                card["parakeet_download_bytes"].as_u64(),
                (!parakeet)
                    .then(|| parakeet_download_bytes(desktop.0, desktop.1))
                    .flatten()
            );
        }
    }
    // Korean waits for its pack, and nothing stands in.
    let computer = Computer {
        state: HostPackReadinessState::NotInstalledManual,
        parakeet: true,
    };
    let page = settings(&checked("ko"), &computer, DESKTOPS[0]);
    assert_eq!(
        page.speech_language.unwrap()["readiness"]["parakeet_stands_in"],
        false
    );
}

#[test]
fn health_mentions_english_only_when_something_is_going_on() {
    use HostPackReadinessState as State;
    for desktop in DESKTOPS {
        for state in ALL_STATES {
            let computer = Computer {
                state,
                parakeet: true,
            };
            let page = health(&checked("en-US"), &computer, desktop);
            let listed = page["items"].as_array().unwrap();
            let quiet = matches!(
                state,
                State::Suppressed | State::NotInstalledManual | State::TargetUnsupported
            );
            assert_eq!(listed.is_empty(), quiet, "{desktop:?} {state:?}");
            assert!(listed.iter().all(|pack| pack["tag"] == "en-US"));
            if matches!(state, State::Ready | State::NotInstalledAuto) || quiet {
                assert_eq!(page["visible"], false, "{desktop:?} {state:?}");
            }

            let hosted = on_confidential_processing(checked("en-US"));
            assert_eq!(health(&hosted, &computer, desktop)["visible"], false);
            let swedish = health(&checked("sv"), &computer, desktop);
            assert_eq!(swedish["items"], json!([]));
        }
    }
}

/// Removing a pack left from before confidential processing sends nothing to Parakeet.
#[test]
fn a_pack_left_behind_isnt_covered_by_parakeet_on_confidential_processing() {
    let computer = Computer {
        state: HostPackReadinessState::Ready,
        parakeet: false,
    };
    let hosted = on_confidential_processing(checked("ko"));
    let packs = settings(&hosted, &computer, DESKTOPS[0])
        .speech_packs
        .unwrap();
    for pack in packs["packs"].as_array().unwrap() {
        assert_eq!(pack["parakeet_covers"], false, "{pack}");
        assert_eq!(pack["parakeet_stands_in"], false, "{pack}");
    }
}

#[test]
fn turning_confidential_processing_off_shows_what_the_language_would_download() {
    for (os, arch) in DESKTOPS {
        for (language, parakeet, bytes) in [
            ("en-US", false, Some(1_000)),
            ("ko", false, Some(1_000)),
            ("sv", false, parakeet_download_bytes(os, arch)),
            ("sv", true, Some(0)),
        ] {
            let computer = Computer {
                state: HostPackReadinessState::NotInstalledAuto,
                parakeet,
            };
            let config = on_confidential_processing(checked(language));
            let local = read_thinking_speech_fallback(
                config.as_object().unwrap(),
                &ReleaseCatalog::for_target(os, arch),
                &computer,
                os,
                arch,
            );
            assert_eq!(
                local.local_speech_model_bytes, bytes,
                "{os}/{arch} {language}"
            );
        }
    }
}
