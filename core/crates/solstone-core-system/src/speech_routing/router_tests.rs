// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which engine transcribes what, and when this computer needs Parakeet.

use serde_json::json;
use solstone_core_journal_config::speech_language::{
    COHERE_NANO_COREML_FAMILY_ID, COHERE_NANO_EXT_FAMILY_ID, PICKER_EUROPEAN_TAGS,
};

use super::super::intent::{bind_intent_at_admission, hash_raw_file, unit_for_segment_raw};
use super::super::test_computer::{
    ALL_STATES, Computer, DESKTOPS, checked, on_confidential_processing, with_router, write_config,
};
use super::*;

use HostPackReadinessState as State;

const PHONES_AND_INTEL_MAC: [(&str, &str); 3] = [
    ("ios", "aarch64"),
    ("android", "aarch64"),
    ("macos", "x86_64"),
];

fn ready() -> Computer {
    Computer {
        state: State::Ready,
        parakeet: true,
    }
}

/// A short name for where a recording goes.
fn place(route: &SpeechRouteDecision) -> String {
    match route {
        SpeechRouteDecision::AdditionalLocal { demand, .. } => demand.family_id.clone(),
        SpeechRouteDecision::BaselineLocal { pack: None } => "parakeet".into(),
        SpeechRouteDecision::BaselineLocal { pack: Some(_) } => "parakeet for now".into(),
        SpeechRouteDecision::BaselineConfidential => "confidential".into(),
        SpeechRouteDecision::Wait(wait) => format!("waits: {}", wait.state.as_str()),
        other => format!("{other:?}"),
    }
}

fn place_for(config: &Value, computer: &Computer, target: (&str, &str)) -> String {
    with_router(config, computer, target, |router| {
        place(&router.route(None).1)
    })
}

#[test]
fn nine_european_languages_use_the_pack_on_desktops_and_sixteen_use_parakeet() {
    for target in DESKTOPS {
        let pack = if target.0 == "macos" {
            COHERE_NANO_COREML_FAMILY_ID
        } else {
            COHERE_NANO_EXT_FAMILY_ID
        };
        for tag in PICKER_EUROPEAN_TAGS {
            let expected = if only_parakeet_hears(tag) {
                "parakeet"
            } else {
                pack
            };
            assert_eq!(
                place_for(&checked(tag), &ready(), target),
                expected,
                "{target:?} {tag}"
            );
        }
        // With nothing saved the journal speaks English, and no engine has to be chosen.
        let unset = json!({"transcribe": {"language_check": {"found": null}}});
        assert_eq!(place_for(&unset, &ready(), target), pack, "{target:?}");
        // Settings may still name the engine every journal once had.
        let mut named = checked("en-US");
        named["transcribe"]["backend"] = "parakeet".into();
        assert_eq!(place_for(&named, &ready(), target), pack, "{target:?}");
    }
    for target in PHONES_AND_INTEL_MAC {
        for tag in PICKER_EUROPEAN_TAGS {
            let route = with_router(&checked(tag), &ready(), target, |router| {
                let language = router.journal_language();
                router.route_on(ActiveSpeechLane::Local, &language, None)
            });
            assert_eq!(place(&route), "parakeet", "{target:?} {tag}");
        }
    }
}

#[test]
fn confidential_processing_keeps_all_twenty_five_whatever_the_pack_is() {
    for target in DESKTOPS {
        for tag in PICKER_EUROPEAN_TAGS {
            for packs in [
                json!({}),
                json!({"auto_download": false}),
                json!({"suppressed_languages": [tag]}),
            ] {
                // The stored choice and its absence: these languages go there either way.
                for audio in [json!(true), Value::Null] {
                    let mut config = on_confidential_processing(checked(tag));
                    config["transcribe"]["speech_packs"] = packs.clone();
                    if !audio.is_null() {
                        config["transcribe"]["confidential_audio"] = audio;
                    }
                    for state in [State::Ready, State::NotInstalledAuto] {
                        let computer = Computer {
                            state,
                            parakeet: false,
                        };
                        assert_eq!(
                            place_for(&config, &computer, target),
                            "confidential",
                            "{target:?} {config} {state:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn parakeet_takes_english_whenever_the_pack_cannot() {
    for state in ALL_STATES {
        let on_its_way = state.is_on_its_way();
        for (parakeet, expected) in [
            (
                true,
                if on_its_way {
                    "parakeet for now"
                } else {
                    "parakeet"
                }
                .to_owned(),
            ),
            (
                false,
                if on_its_way {
                    format!("waits: {}", state.as_str())
                } else {
                    "parakeet".to_owned()
                },
            ),
        ] {
            let expected = if state == State::Ready {
                COHERE_NANO_EXT_FAMILY_ID.to_owned()
            } else {
                expected
            };
            let computer = Computer { state, parakeet };
            for tag in ["en-US", "el"] {
                assert_eq!(
                    place_for(&checked(tag), &computer, ("linux", "x86_64")),
                    expected,
                    "{state:?} parakeet={parakeet}"
                );
            }
            // Parakeet never stands in for a language it doesn't cover.
            assert!(
                !place_for(&checked("ko"), &computer, ("linux", "x86_64")).contains("parakeet")
            );
        }
    }
    // Nothing is coming, so nothing waits.
    let computer = Computer {
        state: State::NotInstalledAuto,
        parakeet: false,
    };
    for packs in [
        json!({"auto_download": false}),
        json!({"suppressed_languages": ["en-US"]}),
    ] {
        let mut config = checked("en-US");
        config["transcribe"]["speech_packs"] = packs;
        assert_eq!(
            place_for(&config, &computer, ("linux", "x86_64")),
            "parakeet",
            "{config}"
        );
    }
}

#[test]
fn a_journal_nobody_looked_into_stays_on_the_parakeet_it_has() {
    let unchecked = json!({"transcribe": {"language": "en-US"}});
    for target in DESKTOPS {
        assert_eq!(
            place_for(&unchecked, &ready(), target),
            "parakeet",
            "{target:?}"
        );
    }
    // A new computer has no Parakeet to stay on, and a language with only a pack never waits for it.
    let new = Computer {
        state: State::Ready,
        parakeet: false,
    };
    let linux = ("linux", "x86_64");
    assert_eq!(
        place_for(&unchecked, &new, linux),
        COHERE_NANO_EXT_FAMILY_ID
    );
    let korean = json!({"transcribe": {"language": "ko"}});
    assert_eq!(
        place_for(&korean, &ready(), linux),
        COHERE_NANO_EXT_FAMILY_ID
    );
    // The owner said what this one recording is in.
    with_router(&unchecked, &ready(), linux, |router| {
        let chosen = Some(("en-US", SpeechLanguageOrigin::OwnerCorrection));
        assert_eq!(place(&router.route(chosen).1), COHERE_NANO_EXT_FAMILY_ID);
    });
}

#[test]
fn a_waiting_recording_follows_the_journal_to_a_language_only_parakeet_hears() {
    let language_of = |journal: &str, bound: &str, origin| {
        with_router(&checked(journal), &ready(), ("linux", "x86_64"), |router| {
            router
                .language_of(Some((bound, origin)))
                .tag_str()
                .to_owned()
        })
    };
    use SpeechLanguageOrigin::{ExplicitSetting, JournalFollow, OwnerCorrection};
    for origin in [ExplicitSetting, JournalFollow] {
        assert_eq!(language_of("sv", "en-US", origin), "sv");
        assert_eq!(language_of("de", "en-US", origin), "en-US");
        assert_eq!(language_of("sv", "ko", origin), "ko");
    }
    assert_eq!(language_of("sv", "en-US", OwnerCorrection), "en-US");
}

#[test]
fn english_and_korean_recordings_each_get_their_own_lane() {
    // Confidential processing takes the languages Parakeet covers unless told not to, and the
    // others only when told to.
    let config =
        on_confidential_processing(json!({"transcribe": {"language_check": {"found": null}}}));
    with_router(&config, &ready(), ("linux", "x86_64"), |router| {
        let route = |tag| {
            place(
                &router
                    .route(Some((tag, SpeechLanguageOrigin::JournalFollow)))
                    .1,
            )
        };
        assert_eq!(route("en-US"), "confidential");
        assert_eq!(route("ko"), COHERE_NANO_EXT_FAMILY_ID);
    });
}

#[test]
fn parakeet_is_needed_only_by_a_journal_that_sends_it_speech() {
    let journal = tempfile::tempdir().unwrap();
    let needed = |config: &Value, state, parakeet| {
        with_router(
            config,
            &Computer { state, parakeet },
            ("linux", "x86_64"),
            |router| router.sends_speech_to_parakeet(journal.path()),
        )
    };
    let mut turned_off = checked("en-US");
    turned_off["transcribe"]["speech_packs"] = json!({"suppressed_languages": ["en-US"]});
    let confidential = on_confidential_processing(checked("en-US"));

    assert!(needed(&checked("sv"), State::Ready, false));
    assert!(needed(&turned_off, State::NotInstalledAuto, false));
    assert!(
        needed(&checked("en-US"), State::Downloading, true),
        "an upgrade"
    );

    assert!(!needed(&checked("en-US"), State::Ready, true));
    assert!(
        !needed(&checked("en-US"), State::NotInstalledAuto, false),
        "a new journal"
    );
    assert!(!needed(&checked("ko"), State::NotInstalledAuto, true));
    assert!(!needed(&confidential, State::NotInstalledAuto, true));
}

#[test]
fn a_waiting_recording_needs_parakeet_only_while_it_has_no_words() {
    let journal = tempfile::tempdir().unwrap();
    let segment = journal.path().join("chronicle/20260812/field/120000_60");
    std::fs::create_dir_all(&segment).unwrap();
    let raw = segment.join("mic_audio.wav");
    std::fs::write(&raw, b"a recording").unwrap();
    let digest = hash_raw_file(&raw).unwrap();
    bind_intent_at_admission(
        journal.path(),
        &unit_for_segment_raw("20260812", "field", "120000_60", "mic_audio.wav", false).unwrap(),
        "mic_audio.wav",
        &digest.sha256,
        digest.size,
        "sv",
        SpeechLanguageOrigin::OwnerCorrection,
    )
    .unwrap();
    let needed = || {
        with_router(&checked("en-US"), &ready(), ("linux", "x86_64"), |router| {
            router.sends_speech_to_parakeet(journal.path())
        })
    };
    assert!(needed(), "one Swedish recording in an English journal");

    std::fs::remove_file(&raw).unwrap();
    assert!(!needed(), "its recording is gone");
}

#[test]
fn parakeet_stays_for_settings_nobody_can_read_for_phones_and_for_an_owner_who_named_it() {
    let journal = tempfile::tempdir().unwrap();
    let linux = || parakeet_needed_on(journal.path(), "linux", "x86_64");
    write_config(journal.path(), &checked("ja"));
    assert!(!linux());
    for (os, arch) in [("ios", "aarch64"), ("android", "aarch64")] {
        assert!(parakeet_needed_on(journal.path(), os, arch), "{os}");
    }

    ask_for_parakeet(journal.path()).unwrap();
    assert!(linux());
    let mark = std::fs::File::options()
        .write(true)
        .open(asked_for_parakeet_mark(journal.path()))
        .unwrap();
    let now = std::time::SystemTime::now();
    for (age, stands) in [(29, true), (31, false)] {
        mark.set_modified(now - Duration::from_secs(age * 60))
            .unwrap();
        assert_eq!(linux(), stands, "{age} minutes");
    }
    // A clock that moved back doesn't keep it for longer.
    mark.set_modified(now + Duration::from_secs(3_600)).unwrap();
    assert!(!linux());

    std::fs::write(journal.path().join("config/journal.json"), b"{").unwrap();
    assert!(linux());
}
