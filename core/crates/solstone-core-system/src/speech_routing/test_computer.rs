// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A computer whose packs are all in one scripted state, and journals to ask it about.

use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};
use solstone_core_journal_config::speech_language::ReleaseCatalog;

use super::readiness::{
    GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechReadiness,
    InstalledPackGeneration, PackDemand, PackTransferEstimate,
};
use super::{HostedSpeechCapabilities, SpeechRouter};

pub(super) const DESKTOPS: [(&str, &str); 5] = [
    ("linux", "x86_64"),
    ("linux", "aarch64"),
    ("macos", "aarch64"),
    ("windows", "x86_64"),
    ("windows", "aarch64"),
];

pub(super) const ALL_STATES: [HostPackReadinessState; 16] = [
    HostPackReadinessState::Ready,
    HostPackReadinessState::NotInstalledAuto,
    HostPackReadinessState::NotInstalledManual,
    HostPackReadinessState::Downloading,
    HostPackReadinessState::Verifying,
    HostPackReadinessState::OfflineRetrying,
    HostPackReadinessState::MeteredHold,
    HostPackReadinessState::Suppressed,
    HostPackReadinessState::LowDisk,
    HostPackReadinessState::FailedIntegrity,
    HostPackReadinessState::FailedRuntime,
    HostPackReadinessState::HostedUnavailable,
    HostPackReadinessState::TargetUnsupported,
    HostPackReadinessState::LaneDisabled,
    HostPackReadinessState::NotOfferedYet,
    HostPackReadinessState::Unknown,
];

pub(super) struct Computer {
    pub state: HostPackReadinessState,
    pub parakeet: bool,
}

impl HostSpeechReadiness for Computer {
    fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
        let transfer = PackTransferEstimate::partial_model_only(Some(1_000));
        if self.state == HostPackReadinessState::Ready {
            return HostPackSnapshot::ready(
                InstalledPackGeneration {
                    generation_id: "r1".into(),
                    family_id: demand.family_id.clone(),
                    profile_id: demand.profile_id.clone(),
                    host_bundle_path: None,
                    revision: None,
                    verified_members: Vec::new(),
                },
                transfer,
            );
        }
        HostPackSnapshot {
            state: self.state,
            ..HostPackSnapshot::dark_unsupported(Some(1_000))
        }
    }

    fn ensure_demand(&self, demand: &PackDemand, _claimant_id: &str) -> HostPackSnapshot {
        self.probe(demand)
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        Err(self.probe(demand))
    }

    fn parakeet_installed(&self) -> bool {
        self.parakeet
    }
}

/// Ask `question` of the router for `config` on this computer.
pub(super) fn with_router<T>(
    config: &Value,
    computer: &Computer,
    (os, arch): (&str, &str),
    question: impl FnOnce(SpeechRouter<'_>) -> T,
) -> T {
    question(SpeechRouter {
        config: config.as_object(),
        catalog: &ReleaseCatalog::for_target(os, arch),
        readiness: computer,
        hosted_caps: &HostedSpeechCapabilities::production_default(),
        os,
        arch,
    })
}

/// Settings of a journal whose spoken language has been looked into.
pub(super) fn checked(language: &str) -> Value {
    json!({"transcribe": {"language": language, "language_check": {"found": null}}})
}

/// The same settings with confidential processing turned on.
pub(super) fn on_confidential_processing(mut config: Value) -> Value {
    config["services"] = json!({"confidential": {}});
    config["providers"] = json!({"local": {
        "endpoint_url": "https://processing.example",
        "served_model_id": "example-model",
        "credential": "example-credential"
    }});
    config
}

pub(super) fn write_config(journal: &Path, config: &Value) {
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        serde_json::to_vec(config).unwrap(),
    )
    .unwrap();
}

pub(super) fn read_config(journal: &Path) -> Map<String, Value> {
    solstone_core_journal_config::read_journal_config(journal)
        .unwrap()
        .config
        .unwrap_or_default()
}
