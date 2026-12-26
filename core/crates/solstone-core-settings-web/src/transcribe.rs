// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::PathBuf;

use solstone_core_convey_http::window_catalog::{figure, resolve_table, strings, text};

use axum::response::Response;
use serde_json::json;
use solstone_core_sense::memory::{MemoryProbe, SystemMemoryProbe};
use solstone_core_system::stt_backend_choice::{
    SttRuntimeKind, confidential_speech_configured, stt_host_policy,
};

use crate::{config, http::json_response, speech_packs::SpeechPacksService};

pub(crate) async fn get_with_speech_packs(
    locale: &str,
    journal_root: PathBuf,
    speech_packs: SpeechPacksService,
) -> Response {
    let available = SystemMemoryProbe.available_bytes();
    let response = get_payload_with_speech(
        locale,
        &journal_root,
        &speech_packs.catalog,
        speech_packs.readiness.as_ref(),
        &speech_packs.hosted_caps,
        speech_packs.os,
        speech_packs.arch,
        available,
    );
    json_response(response)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn get_payload_with_speech(
    locale: &str,
    journal_root: &std::path::Path,
    catalog: &solstone_core_journal_config::speech_language::ReleaseCatalog,
    readiness: &dyn solstone_core_system::speech_routing::HostSpeechReadiness,
    hosted_caps: &solstone_core_system::speech_routing::HostedSpeechCapabilities,
    os: &str,
    arch: &str,
    available: Option<u64>,
) -> serde_json::Value {
    let config_value = solstone_core_journal_config::read_journal_config(journal_root)
        .expect("session gate handled corrupt config")
        .config
        .unwrap_or_default();
    let transcribe = config::project_transcribe(
        config_value.get("transcribe").cloned().unwrap_or(json!({})),
        true,
    );
    let speech_projections = solstone_core_system::speech_routing::read_settings_speech_projections(
        journal_root,
        Some(&config_value),
        catalog,
        readiness,
        hosted_caps,
        os,
        arch,
    );
    let has_local_multilingual = speech_projections
        .speech_language
        .as_ref()
        .and_then(|sl| sl.get("availability_summary"))
        .and_then(|summary| summary.get("local_enabled_tags"))
        .and_then(serde_json::Value::as_array)
        .is_some_and(|tags| !tags.is_empty());
    let mut response = json!({
        "backends": backend_metadata(locale, os, arch, has_local_multilingual),
        "api_keys": {"parakeet": true, "parakeet-cpp": true},
        "config": transcribe,
        "runtime_label": runtime_label(locale, os, arch),
        "parakeet_uses_cpp": parakeet_uses_cpp(os, arch),
        "resource": transcribe_resource(locale, os, arch, available),
    });
    if parakeet_embedded(os, arch) {
        response["parakeet_embedded"] = json!(true);
    }
    // With confidential processing set up, speech can go there or stay here.
    if confidential_speech_configured(&config_value) {
        response["confidential_speech"] = json!(true);
    }
    // A mac cannot host the parakeet.cpp server, so the page stops offering that
    // backend there. On Windows the server and model come with the journal and
    // run on the CPU, so there is nothing to install and no device to pick.
    if !parakeet_uses_cpp(os, arch) {
        response["parakeet_cpp_unavailable"] = json!(true);
    }
    if parakeet_uses_cpp(os, arch) && parakeet_cpp_bundled_on(os) {
        response["parakeet_cpp_bundled"] = json!(true);
    }
    if let Some(speech_language) = speech_projections.speech_language {
        response["speech_language"] = speech_language;
    }
    if let Some(speech_packs) = speech_projections.speech_packs {
        response["speech_packs"] = speech_packs;
    }
    response
}

/// Whether the parakeet.cpp server and its model ship inside the journal
/// package on this OS, rather than being installed into the provider cache.
pub fn parakeet_cpp_bundled_on(os: &str) -> bool {
    os == "windows"
}

fn transcribe_resource(
    locale: &str,
    os: &str,
    arch: &str,
    available: Option<u64>,
) -> serde_json::Value {
    let available_gb =
        available.map(|bytes| (bytes as f64 / 1024_f64.powi(3) * 10.0).round() / 10.0);
    let floor = stt_host_policy(os, arch).local_floor_bytes;
    if floor.is_none_or(|bytes| bytes == 0) {
        return json!({
            "min_ram_gb": floor,
            "available_memory_gb": available_gb,
            "requirement": "",
            "detected": "",
            "needs_setup": false,
            "notice": "",
        });
    }
    let floor_bytes = floor.expect("nonzero supported floor");
    let floor_gb = floor_bytes / 1024_u64.pow(3);
    json!({
        "min_ram_gb": floor_gb,
        "available_memory_gb": available_gb,
        "requirement": strings(locale, "journal.window.settings.transcribe.memory.requirement", [("floor", &floor_gb.to_string())]),
        "detected": available_gb.map(|value| strings(locale, "journal.window.settings.transcribe.memory.detected", [("available", &figure(locale, &value.to_string()))])).unwrap_or_else(|| text(locale, "journal.window.settings.transcribe.memory.unknown")),
        "needs_setup": available.is_some_and(|value| value < floor_bytes),
        "notice": "",
    })
}

fn parakeet_embedded(os: &str, arch: &str) -> bool {
    stt_host_policy(os, arch).runtime_kind == Some(SttRuntimeKind::MobileEmbeddedCpp)
}

fn backend_metadata(
    locale: &str,
    os: &str,
    arch: &str,
    has_local_multilingual: bool,
) -> serde_json::Value {
    let mut backends = if parakeet_embedded(os, arch) {
        // Keep the legacy explicit C++ choice visible only when already saved;
        // both names reach the same embedded recognizer on mobile.
        json!([
            {"name": "parakeet", "label": "journal.window.settings.transcribe.backend.label.parakeet.local.processing", "description": "journal.window.settings.transcribe.backend.description.parakeet.tdt.runs.on.this.device.with", "env_key": null, "settings": []},
            {"name": "parakeet-cpp", "label": "journal.window.settings.transcribe.backend.label.local.on.this.device", "description": "journal.window.settings.transcribe.backend.description.parakeet.tdt.runs.on.this.device.with", "env_key": null, "settings": []},
        ])
    } else if has_local_multilingual {
        json!([
        {"name": "parakeet", "label": "journal.window.settings.transcribe.backend.label.parakeet.local.processing", "description": "journal.window.settings.transcribe.backend.description.local.multilingual", "env_key": null, "settings": ["model_version", "device", "timeout_sec"]},
        {"name": "parakeet-cpp", "label": "journal.window.settings.transcribe.backend.label.local.on.this.computer.linux.and.windows", "description": "journal.window.settings.transcribe.backend.description.local.multilingual", "env_key": null, "settings": ["device"]},
        ])
    } else {
        json!([
        {"name": "parakeet", "label": "journal.window.settings.transcribe.backend.label.parakeet.local.processing", "description": "journal.window.settings.transcribe.backend.description.on.device.speech.recognition.via.parakeet.tdt", "env_key": null, "settings": ["model_version", "device", "timeout_sec"]},
        {"name": "parakeet-cpp", "label": "journal.window.settings.transcribe.backend.label.local.on.this.computer.linux.and.windows", "description": "journal.window.settings.transcribe.backend.description.on.device.speech.recognition.via.the.parakeet", "env_key": null, "settings": ["device"]},
        ])
    };
    resolve_table(locale, &mut backends);
    backends
}

fn runtime_label(locale: &str, os: &str, arch: &str) -> String {
    let id = match stt_host_policy(os, arch).runtime_kind {
        Some(SttRuntimeKind::MacosCoreml) => {
            "journal.window.settings.transcribe.runtime.macos.coreml.helper"
        }
        Some(SttRuntimeKind::LinuxCpp) => {
            "journal.window.settings.transcribe.runtime.linux.parakeet.cpp"
        }
        Some(SttRuntimeKind::WindowsCpp) => {
            "journal.window.settings.transcribe.runtime.windows.parakeet.cpp"
        }
        Some(SttRuntimeKind::MobileEmbeddedCpp) => {
            "journal.window.settings.transcribe.runtime.on.device.parakeet.tdt"
        }
        None => "journal.window.settings.transcribe.runtime.unsupported",
    };
    text(locale, id)
}

/// Whether the `parakeet` backend runs the parakeet.cpp server on this host:
/// Linux on both architectures, and Windows from its bundled package.
pub fn parakeet_uses_cpp(os: &str, arch: &str) -> bool {
    stt_host_policy(os, arch).uses_parakeet_cpp()
}

#[cfg(test)]
mod tests {
    use super::{
        backend_metadata, parakeet_cpp_bundled_on, parakeet_embedded, parakeet_uses_cpp,
        runtime_label, transcribe_resource,
    };
    use solstone_core_convey_http::window_catalog::ENGLISH;

    #[test]
    fn mobile_projects_the_bundled_recognizer_without_desktop_controls() {
        for os in ["android", "ios"] {
            assert!(parakeet_embedded(os, "aarch64"));
            assert_eq!(
                runtime_label(ENGLISH, os, "aarch64"),
                "on-device Parakeet TDT"
            );
            assert!(!parakeet_uses_cpp(os, "aarch64"));
            assert_eq!(
                transcribe_resource(ENGLISH, os, "aarch64", None)["needs_setup"],
                false
            );
            for entry in backend_metadata(ENGLISH, os, "aarch64", false)
                .as_array()
                .unwrap()
            {
                assert_eq!(entry["settings"], serde_json::json!([]));
                assert!(matches!(
                    entry["name"].as_str(),
                    Some("parakeet" | "parakeet-cpp")
                ));
            }
        }
        assert!(!parakeet_embedded("android", "x86_64"));
    }

    #[test]
    fn parakeet_cpp_comes_with_the_journal_only_on_windows() {
        assert!(parakeet_cpp_bundled_on("windows"));
        assert!(!parakeet_cpp_bundled_on("linux"));
        assert!(!parakeet_cpp_bundled_on("macos"));
    }

    #[test]
    fn ac12_runtime_label_has_all_three_branches() {
        assert_eq!(
            runtime_label(ENGLISH, "darwin", "arm64"),
            "macOS CoreML helper"
        );
        assert_eq!(
            runtime_label(ENGLISH, "linux", "x86_64"),
            "Linux parakeet.cpp"
        );
        assert_eq!(
            runtime_label(ENGLISH, "windows", "x86_64"),
            "Windows parakeet.cpp"
        );
        assert_eq!(
            runtime_label(ENGLISH, "windows", "aarch64"),
            "Windows parakeet.cpp"
        );
        assert_eq!(runtime_label(ENGLISH, "windows", "armv7l"), "unsupported");
    }

    #[test]
    fn runtime_label_for_macos_aarch64_is_coreml_helper() {
        assert_eq!(
            runtime_label(ENGLISH, "macos", "aarch64"),
            "macOS CoreML helper"
        );
    }

    #[test]
    fn runtime_label_for_linux_aarch64_is_parakeet_cpp() {
        assert_eq!(
            runtime_label(ENGLISH, "linux", "aarch64"),
            "Linux parakeet.cpp"
        );
    }

    #[test]
    fn parakeet_uses_cpp_on_linux_and_windows() {
        assert!(parakeet_uses_cpp("linux", "x86_64"));
        assert!(parakeet_uses_cpp("linux", "aarch64"));
        assert!(parakeet_uses_cpp("windows", "x86_64"));
        assert!(parakeet_uses_cpp("windows", "aarch64"));
        assert!(!parakeet_uses_cpp("windows", "armv7l"));
        assert!(!parakeet_uses_cpp("macos", "aarch64"));
        assert!(!parakeet_uses_cpp("darwin", "arm64"));
    }

    #[test]
    fn linux_and_windows_ask_for_setup_only_below_the_admission_floor() {
        const GIB: u64 = 1024 * 1024 * 1024;
        for os in ["linux", "windows"] {
            assert_eq!(
                transcribe_resource(ENGLISH, os, "x86_64", Some(3 * GIB))["needs_setup"],
                true
            );
            assert_eq!(
                transcribe_resource(ENGLISH, os, "x86_64", Some(5 * GIB))["needs_setup"],
                false
            );
        }
    }

    #[test]
    fn apple_silicon_does_not_require_free_ram_setup() {
        let resource = transcribe_resource(ENGLISH, "darwin", "arm64", Some(1));
        assert_eq!(resource["min_ram_gb"], 0);
        assert_eq!(resource["needs_setup"], false);
        assert_eq!(resource["requirement"], "");
        let resource = transcribe_resource(ENGLISH, "macos", "aarch64", Some(1));
        assert_eq!(resource["needs_setup"], false);
    }

    #[test]
    fn host_projection_keeps_support_distinct_from_memory_warnings() {
        const GIB: u64 = 1024 * 1024 * 1024;
        for (os, arch, min_ram, cpp, label) in [
            ("darwin", "arm64", Some(0), false, "macOS CoreML helper"),
            ("macos", "aarch64", Some(0), false, "macOS CoreML helper"),
            ("linux", "amd64", Some(4), true, "Linux parakeet.cpp"),
            ("linux", "arm64", Some(4), true, "Linux parakeet.cpp"),
            ("windows", "x86_64", Some(4), true, "Windows parakeet.cpp"),
            ("windows", "aarch64", Some(4), true, "Windows parakeet.cpp"),
            ("windows", "armv7l", None, false, "unsupported"),
            ("darwin", "x86_64", None, false, "unsupported"),
            ("linux", "riscv64", None, false, "unsupported"),
            ("unknown", "x86_64", None, false, "unsupported"),
        ] {
            assert_eq!(runtime_label(ENGLISH, os, arch), label, "{os}/{arch}");
            assert_eq!(parakeet_uses_cpp(os, arch), cpp, "{os}/{arch}");
            for available in [None, Some(0), Some(4 * GIB - 1), Some(4 * GIB)] {
                let resource = transcribe_resource(ENGLISH, os, arch, available);
                assert_eq!(resource["min_ram_gb"], serde_json::json!(min_ram));
                assert_eq!(
                    resource["needs_setup"],
                    min_ram == Some(4) && available.is_some_and(|bytes| bytes < 4 * GIB),
                    "{os}/{arch}, {available:?}"
                );
            }
        }
    }

    #[test]
    fn free_memory_is_written_with_the_readers_own_decimal_mark() {
        const GIB: u64 = 1024 * 1024 * 1024;
        for (locale, figure) in [(ENGLISH, "5.5"), ("de", "5,5"), ("id", "5,5")] {
            let resource = transcribe_resource(locale, "linux", "x86_64", Some(11 * GIB / 2));
            let detected = resource["detected"].as_str().unwrap();
            assert!(detected.contains(figure), "{detected}");
            assert_eq!(resource["available_memory_gb"], serde_json::json!(5.5));
        }
    }

    #[test]
    fn dark_transcribe_omits_speech_language_and_pilot_matches_wire_contract() {
        use solstone_core_journal_config::speech_language::{PilotAdmission, ReleaseCatalog};
        use solstone_core_system::speech_routing::{
            DarkHostSpeechReadiness, GenerationLease, HostPackReadinessState, HostPackSnapshot,
            HostSpeechReadiness, HostedSpeechCapabilities, MeteredConnectionState, PackDemand,
            PackTransferEstimate, PackUpdateStatus,
        };
        use std::sync::atomic::{AtomicUsize, Ordering};

        struct RecordingReadiness {
            ensure_calls: AtomicUsize,
        }
        impl HostSpeechReadiness for RecordingReadiness {
            fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
                HostPackSnapshot {
                    state: HostPackReadinessState::NotInstalledAuto,
                    usable_generation: None,
                    predecessor_usable: false,
                    update_status: PackUpdateStatus::None,
                    upgrade_error_code: None,
                    metered_connection: MeteredConnectionState::Unmetered,
                    metered_detection_supported: true,
                    transfer: PackTransferEstimate::partial_model_only(Some(660_678_093)),
                    disk_used_bytes: 0,
                    reclaimable_bytes: 0,
                    peak_install_bytes: Some(1_400_000_000),
                    shared_with_other_languages: false,
                    shared_with_other_journals: false,
                    rollback_available: false,
                    notices_available: false,
                    operation_id: None,
                    operation_epoch: 0,
                    claim_epoch: None,
                    reason_code: None,
                }
            }
            fn ensure_demand(&self, demand: &PackDemand, _claimant_id: &str) -> HostPackSnapshot {
                self.ensure_calls.fetch_add(1, Ordering::SeqCst);
                self.probe(demand)
            }
            fn withdraw_demand(&self, _demand: &PackDemand, _claimant_id: &str) {}
            fn acquire_generation_lease(
                &self,
                demand: &PackDemand,
            ) -> Result<GenerationLease, HostPackSnapshot> {
                Err(self.probe(demand))
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(tmp.path().join("config")).unwrap();
        std::fs::write(
            tmp.path().join("config/journal.json"),
            serde_json::json!({"identity": {"language": "te"}}).to_string(),
        )
        .unwrap();

        // Dark build with unset transcribe.language and zero intents omits speech_language & speech_packs.
        let dark = super::get_payload_with_speech(
            ENGLISH,
            tmp.path(),
            &ReleaseCatalog::default(),
            &DarkHostSpeechReadiness,
            &HostedSpeechCapabilities::production_default(),
            "macos",
            "aarch64",
            None,
        );
        assert!(dark.get("speech_language").is_none());
        assert!(dark.get("speech_packs").is_none());
        let expected_dark_desc = solstone_core_convey_http::window_catalog::text(
            ENGLISH,
            "journal.window.settings.transcribe.backend.description.on.device.speech.recognition.via.parakeet.tdt",
        );
        assert_eq!(dark["backends"][0]["description"], expected_dark_desc);

        // Active Telugu pilot matches canonical wire contract and never calls ensure_demand.
        let readiness = RecordingReadiness {
            ensure_calls: AtomicUsize::new(0),
        };
        let pilot = super::get_payload_with_speech(
            ENGLISH,
            tmp.path(),
            &ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled),
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            "macos",
            "aarch64",
            None,
        );
        assert_eq!(readiness.ensure_calls.load(Ordering::SeqCst), 0);
        let sl = &pilot["speech_language"];
        assert_eq!(sl["schema_version"], 1);
        assert_eq!(sl["configured_mode"], "follow");
        assert_eq!(sl["effective_tag"], "te");
        assert_eq!(sl["offer_state"], "pilot_enrolled");
        assert_eq!(sl["route_tier"], "local_pilot");
        assert_eq!(sl["readiness"]["auto_download"], true);
        assert_eq!(
            sl["readiness"]["family"]["shared_with_offered_tags"],
            serde_json::json!(["te"])
        );
        assert!(sl["readiness"]["transfer"]["incremental_bytes"].is_null());
        assert!(sl["readiness"]["transfer"]["bytes_total"].is_null());
        assert_eq!(sl["readiness"]["transfer"]["total_bytes_complete"], false);
        assert!(sl.get("host_surface_hint").is_none());
        let option_tags: Vec<&str> = sl["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["tag"].as_str().unwrap())
            .collect();
        assert_eq!(
            option_tags,
            vec!["en-US", "de", "es-419", "fr", "it", "pt", "te"]
        );
        let te_opt = sl["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["tag"] == "te")
            .expect("te option");
        assert_eq!(te_opt["shared_with_offered_tags"], serde_json::json!([]));
        assert_eq!(te_opt["suppressed"], false);

        let sp = &pilot["speech_packs"];
        assert_eq!(sp["schema_version"], 1);
        assert_eq!(sp["auto_download"], true);
        assert_eq!(sp["suppressed_languages"], serde_json::json!([]));
        assert_eq!(sp["metered_connection"], "unmetered");
        assert_eq!(sp["metered_detection_supported"], true);
        assert_eq!(sp["total_disk_used_bytes"], 0);
        assert_eq!(sp["packs"].as_array().unwrap().len(), 1);
        assert_eq!(sp["packs"][0]["tag"], "te");
        assert_eq!(sp["packs"][0]["state"], "not_installed_auto");
        assert_eq!(
            sp["packs"][0]["shared_with_offered_tags"],
            serde_json::json!([])
        );
        let expected_multilingual_desc = solstone_core_convey_http::window_catalog::text(
            ENGLISH,
            "journal.window.settings.transcribe.backend.description.local.multilingual",
        );
        for backend in pilot["backends"].as_array().unwrap() {
            assert_eq!(backend["description"], expected_multilingual_desc);
        }

        // Mobile embedded keeps embedded description even when an enrolled catalog is supplied.
        let mobile_pilot = super::get_payload_with_speech(
            ENGLISH,
            tmp.path(),
            &ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled),
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            "ios",
            "aarch64",
            None,
        );
        let expected_embedded_desc = solstone_core_convey_http::window_catalog::text(
            ENGLISH,
            "journal.window.settings.transcribe.backend.description.parakeet.tdt.runs.on.this.device.with",
        );
        for backend in mobile_pilot["backends"].as_array().unwrap() {
            assert_eq!(backend["description"], expected_embedded_desc);
        }
    }
}
