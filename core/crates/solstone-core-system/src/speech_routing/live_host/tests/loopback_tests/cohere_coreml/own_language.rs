// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A journal that speaks a language Parakeet covers and a pack does better asks for that pack by
//! itself, without waiting for a recording.

use super::*;
use crate::speech_routing::SpeechRouteDecision;

const NEW: &str = sp::COHERE_NANO_COREML_FAMILY_ID;

fn settings(transcribe: Value, more: Value) -> String {
    let mut config = json!({"setup": {"completed_at": 1}, "transcribe": transcribe});
    config
        .as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    config.to_string()
}

#[test]
fn a_finished_journal_asks_once_for_the_pack_of_the_language_it_speaks() {
    let host = Mac::new();
    for (name, config) in [
        ("english", settings(json!({}), json!({}))),
        ("greek", settings(json!({"language": "el"}), json!({}))),
    ] {
        let journal = host.journal(name, &config);
        let (service, first) = host.start(&journal);
        assert!(first.asked_for_journal_language, "{name}");
        let language = if name == "greek" { "el" } else { "en-US" };
        assert_ready(&service, language, name);

        let requests = host.origin.requests();
        let (_, again) = host.start(&journal);
        assert!(!again.asked_for_journal_language, "{name}");
        assert_eq!(host.origin.requests(), requests, "{name}");
    }
    // The second journal found the first one's files.
    let fetched = host.origin.requested();
    let once: std::collections::BTreeSet<_> = fetched.iter().collect();
    assert_eq!(once.len(), fetched.len(), "{fetched:?}");
}

#[test]
fn a_journal_that_wants_no_pack_asks_for_none() {
    let host = Mac::new();
    for (name, config) in [
        (
            "setup isn't complete",
            json!({"transcribe": {}}).to_string(),
        ),
        (
            "downloads are off",
            settings(json!({"speech_packs": {"auto_download": false}}), json!({})),
        ),
        (
            "the owner turned it off",
            settings(
                json!({"speech_packs": {"suppressed_languages": ["en-US"]}}),
                json!({}),
            ),
        ),
        (
            "confidential processing takes the speech",
            settings(
                json!({}),
                json!({
                    "services": {"confidential": {}},
                    "providers": {"local": {
                        "endpoint_url": "https://processing.example",
                        "served_model_id": "example-model",
                        "credential": "example-credential"
                    }}
                }),
            ),
        ),
        (
            "only Parakeet hears Swedish",
            settings(json!({"language": "sv"}), json!({})),
        ),
        (
            "Hindi waits for a recording",
            settings(json!({"language": "hi"}), json!({})),
        ),
    ] {
        let journal = host.journal(name, &config);
        let (_, report) = host.start(&journal);
        assert!(!report.asked_for_journal_language, "{name}");
        assert_eq!(host.origin.requests(), 0, "{name}");
    }
    assert!(!host.generation(NEW).exists());

    let journal = host.journal("metered", &settings(json!({}), json!({})));
    let service = host.new_build_on(&journal, sp::MeteredConnectionState::Metered, PLENTY);
    reconcile(&service);
    settle(&service);
    assert_eq!(host.origin.requests(), 0);
}

#[test]
fn a_download_the_owner_cancelled_does_not_start_again() {
    let host = Mac::new();
    let journal = host.journal("journal", &settings(json!({}), json!({})));
    host.origin.stalled.store(true, Ordering::Release);
    let service = host.new_build(&journal);
    assert!(reconcile(&service).asked_for_journal_language);
    wait_until("a partial file", || host.fetched_bytes() > 0);
    let english = demand(&service, "en-US");
    let operation = service.probe(&english).operation_id.unwrap();
    service
        .cancel(service.journal_binding_id(), &english, &operation)
        .unwrap();
    host.origin.stalled.store(false, Ordering::Release);
    settle(&service);

    let requests = host.origin.requests();
    let (service, report) = host.start(&journal);
    let config: Value =
        serde_json::from_slice(&fs::read(journal.join("config/journal.json")).unwrap()).unwrap();
    assert_eq!(
        config["transcribe"]["speech_packs"]["suppressed_languages"],
        json!(["en-US"])
    );
    assert!(!report.asked_for_journal_language);
    assert_eq!(host.origin.requests(), requests);
    assert_eq!(
        state_of(&service, "en-US"),
        HostPackReadinessState::Suppressed
    );
}

#[test]
fn turning_german_off_gives_it_to_parakeet_and_turning_it_on_takes_it_back() {
    let host = Mac::new();
    let journal = host.journal("journal", &settings(json!({"language": "de"}), json!({})));
    let (service, _) = host.start(&journal);
    let engine = |service: &Service| {
        let read = solstone_core_journal_config::read_journal_config(&journal).unwrap();
        let catalog = mac_catalog();
        let (_, route) = SpeechRouter {
            config: read.config.as_ref(),
            catalog: &catalog,
            readiness: service.as_ref(),
            hosted_caps: &HostedSpeechCapabilities::production_default(),
            os: "macos",
            arch: "aarch64",
        }
        .route(None);
        match route {
            SpeechRouteDecision::AdditionalLocal { .. } => "pack",
            SpeechRouteDecision::BaselineLocal { .. } => "parakeet",
            other => panic!("{other:?}"),
        }
    };
    assert_eq!(engine(&service), "pack");

    let german = |suppressed: Value| {
        let transcribe = json!({
            "language": "de",
            "language_check": {"version": 1, "found": null},
            "speech_packs": {"suppressed_languages": suppressed}
        });
        setup_journal(&journal, Some(&settings(transcribe, json!({}))));
    };
    german(json!(["de"]));
    let (service, report) = host.start(&journal);
    assert!(!report.asked_for_journal_language);
    assert_eq!(engine(&service), "parakeet");

    german(json!([]));
    let (service, _) = host.start(&journal);
    assert_eq!(engine(&service), "pack");
}

/// Nothing announces that a folder can be read again or that Parakeet has arrived, so the service
/// has to look again by itself. Its ten-minute pass only wakes recordings: a language check left to
/// that would wait for a restart.
#[test]
fn an_unfinished_language_check_or_a_wait_for_parakeet_is_looked_at_again_soon() {
    let host = Mac::new();
    let quiet = json!({"speech_packs": {"auto_download": false}});
    let journal = host.journal("unfinished", &settings(quiet.clone(), json!({})));
    let chronicle = journal.join("chronicle");
    fs::write(&chronicle, b"not a folder").unwrap();
    let service = host.new_build(&journal);
    reconcile(&service);
    assert!(service.has_pending_retry_or_wake());
    fs::remove_file(&chronicle).unwrap();
    reconcile(&service);
    assert!(!service.has_pending_retry_or_wake());

    // Elsewhere the answer depends on whether this computer has Parakeet.
    if cfg!(target_os = "linux") {
        let swedish = json!({"language": "sv", "speech_packs": {"auto_download": false}});
        let journal = host.journal("swedish", &settings(swedish, json!({})));
        let service = host.new_build(&journal);
        reconcile(&service);
        assert!(!service.has_pending_retry_or_wake());
        seed_waiting_intent(&journal, "mic_audio.wav", "sv");
        reconcile(&service);
        assert!(service.has_pending_retry_or_wake());
    }
}

/// Settings wakes recordings through the live service and everything else through a read-only view
/// of it. On Windows Parakeet is always installed, so only its server can be missing.
#[test]
fn neither_way_to_wake_a_recording_spends_a_run_while_parakeet_is_not_up() {
    let host = Mac::new();
    let swedish = json!({"language": "sv", "speech_packs": {"auto_download": false}});
    let journal = host.journal("starting", &settings(swedish, json!({})));
    let mut service = host.new_build(&journal);
    let (os, arch) = ("windows", "x86_64");
    {
        let service = Arc::get_mut(&mut service).expect("nothing else holds the service yet");
        (service.os, service.arch) = (os, arch);
    }
    seed_waiting_intent(&journal, "mic_audio.wav", "sv");

    assert!(service.wake_waiting_recordings());
    assert!(service.wake_coordinator().waits_for_parakeet());

    let read = solstone_core_journal_config::read_journal_config(&journal).unwrap();
    let report = service.wake_coordinator().wake_runnable(
        &journal,
        read.config.as_ref(),
        &service.catalog,
        service.as_ref(),
        &service.hosted_caps,
        service.wake_sink().as_ref(),
        os,
        arch,
    );
    assert_eq!((report.dispatched_files, report.waiting_files), (0, 1));
    assert!(service.has_pending_retry_or_wake());
    assert_eq!(host.wakes.count(), 0);
}
