// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Spoken-language routing, portable per-source bindings, host-pack readiness contracts,
//! hosted capability gates, coalesced wakes, and read-only Convey projections.

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod bundled_helper;
pub mod hosted_caps;
pub mod intent;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub mod live_host;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub mod native_runtime;
#[cfg(test)]
mod projection_tests;
pub mod readiness;
pub mod router;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod setup_speech;
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
mod spoken_check;
#[cfg(test)]
mod test_computer;
pub mod wake;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use solstone_core_journal_config::speech_language::{
    ADDITIONAL_LANGUAGE_TAGS, ActiveSpeechLane, CanonicalizeOutcome, LanguageFoundIn, OfferState,
    PARAKEET_LANGUAGES_WITH_A_PACK, ReleaseCatalog, ReleaseOfferState, ResolvedSpeechLanguage,
    RouteTier, SPEECH_PACKS_AUTO_DOWNLOAD_KEY, SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY,
    SpeechLanguageOrigin, SpeechSelectionInput, TRANSCRIBE_SPEECH_PACKS_KEY,
    canonicalize_speech_language, desktop_local_target_supported, explicit_transcribe_language,
    is_parakeet_language, raw_identity_language, resolve_speech_language, spoken_language_found_in,
};
use solstone_core_journal_config_write::{
    ConfigMutationError, JournalConfigMutation, LockError, LockOptions, mutate_journal_config,
};
use solstone_core_journal_io::file_stamp::FileStamp;
use solstone_core_journal_io::{FileLock, JournalRoot, hold_lock_bound_checked};

pub use solstone_core_journal_config::speech_language::{
    JournalSpeechPackPolicy, PICKER_EUROPEAN_TAGS, apply_journal_speech_pack_policy,
    read_journal_speech_pack_policy,
};

pub use hosted_caps::{
    COMPILED_HOSTED_SPEECH_CAPABILITIES, HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
    HOSTED_SPEECH_V2_MAX_WINDOW_SAMPLES, HOSTED_SPEECH_V2_PROTOCOL, HOSTED_SPEECH_V2_SAMPLE_RATE,
    HostedSpeechCapabilities, HostedSpeechCapability, HostedSpeechCapabilityTuple,
    HostedV2Precision, HostedV2SampleInput, is_lowercase_hex, is_valid_hosted_capability_tuple,
};
pub use intent::{
    RawFileDigest, RetargetError, RetargetOutcome, RetargetRequest, SPEECH_INTENT_DIR,
    SPEECH_INTENT_VERSION, SPEECH_JOURNAL_BINDING_DOMAIN, SpeechIntentError, SpeechIntentRecord,
    any_intent_saved, bind_intent_at_admission, bound_intent, claimant_id_for, format_cas_revision,
    hash_raw_file, hold_intent_shard_lock, intent_dir, intent_dir_exists, intent_path,
    is_safe_filename, journal_binding_id_for, list_intents, read_intent_strict,
    remove_intent_locked, retarget_pending_source, segment_dir_for_unit, segment_is_tombstoned,
    source_is_analyzed, source_is_exhausted_failed, unit_for_segment_raw, write_intent_locked,
};
pub use readiness::{
    DarkHostSpeechPackControl, DarkHostSpeechReadiness, GenerationLease, HostPackReadinessState,
    HostPackSnapshot, HostSpeechPackControl, HostSpeechReadiness, InstalledPackGeneration,
    MeteredConnectionState, PackDemand, PackTransferEstimate, PackUpdateStatus,
    PendingColdCancelReceipt, SpeechPackCancelResult, SpeechPackControlError,
    SpeechPackNoticeBundle, SpeechPackRemoveResult, VerifiedPackMember,
    thinking_local_speech_state,
};
pub use router::{
    BoundLanguage, PARAKEET_NOT_INSTALLED, SpeechRouter, ask_for_parakeet, parakeet_needed,
    parakeet_needed_on,
};
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use setup_speech::{
    JournalSpeech, ask_for_journal_pack, journal_speech, prepare_setup_speech,
    setup_speech_is_settled,
};
pub use wake::{
    CallosumSpeechWakeSink, SpeechWakeCoordinator, SpeechWakeEnvelope, SpeechWakeSink, WakeReport,
};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use bundled_helper::{COHERE_COREML_HELPER_ENV_KEY, resolve_cohere_coreml_helper};
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use native_runtime::{
    COMPONENT_DISK_HEADROOM_BYTES, ComponentInstallOutcome, ComponentInstallPhase,
    ComponentInstallProgress, ComponentInstallRequest, ComponentMissingPlan, ComponentUseGuard,
    HostSpeechComponentInstaller, NativeSpeechRuntimeProbe, SpeechComponentInstallerAdapter,
    SpeechComponentPin, SpeechComponentPins, SpeechComponentStatus, SpeechRuntimeVerifyError,
    host_speech_component_target, is_repairable_component_integrity_code, map_adapter_kind,
    map_helper_protocol, runs_in_bundled_helper, speech_component_data_root,
};

#[cfg(any(target_os = "linux", target_os = "macos", windows))]
pub use live_host::{
    DarkRuntimeReadinessProbe, LiveHostSpeechPackService, SPEECH_PACK_DEMAND_EVENT,
    SPEECH_PACK_DEMAND_TRACT, SpeechPackReconcileReport, ask_to_recheck_waiting_speech,
    derive_speech_pack_installation_id, derive_speech_pack_installation_id_for_executable_dir,
    emit_speech_pack_demand, materialize_pending_cold_cancel_receipts,
    reconcile_journal_speech_state,
};

/// Bound lock name inside `<journal_root>/health/`.
/// `derive_sidecar_path` appends `.lock` once → `health/speech-pack-policy.lock` (`0o600`).
pub const SPEECH_PACK_POLICY_LOCK_NAME: &str = "speech-pack-policy";

/// Structured error returned when acquiring the bound `health/speech-pack-policy.lock`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechPolicyLockError {
    JournalBindingMismatch,
    Busy,
    Unavailable,
}

/// Acquire `health/speech-pack-policy.lock` (`0o600`) strictly inside the retained [`JournalRoot`]
/// so a swapped-in journal never receives a lock file, shared across Settings HTTP handlers,
/// `LiveHostSpeechPackService::ensure_demand`, and `reconcile_journal_speech_state`.
pub fn hold_speech_pack_policy_lock_bound(
    root: &Arc<JournalRoot>,
    lock_options: LockOptions,
) -> Result<FileLock, SpeechPolicyLockError> {
    if root.revalidate_canonical_binding().is_err() {
        return Err(SpeechPolicyLockError::JournalBindingMismatch);
    }
    #[cfg(unix)]
    let health_dir = solstone_core_journal_io::create_or_open_flat_directory_bound(
        &**root,
        OsStr::new("health"),
        0o777,
        root.canonical_path(),
    )
    .map_err(|_| {
        if root.revalidate_canonical_binding().is_err() {
            SpeechPolicyLockError::JournalBindingMismatch
        } else {
            SpeechPolicyLockError::Unavailable
        }
    })?;
    #[cfg(windows)]
    let health_dir = solstone_core_journal_io::create_or_open_windows_flat_directory_bound(
        &**root,
        OsStr::new("health"),
        root.canonical_path(),
    )
    .map_err(|_| {
        if root.revalidate_canonical_binding().is_err() {
            SpeechPolicyLockError::JournalBindingMismatch
        } else {
            SpeechPolicyLockError::Unavailable
        }
    })?;
    if root.revalidate_canonical_binding().is_err() {
        return Err(SpeechPolicyLockError::JournalBindingMismatch);
    }
    let policy_lock_options = LockOptions {
        mode: Some(0o600),
        ..lock_options
    };
    let diagnostic_parent = root.canonical_path().join("health");
    let root_for_checkpoint = Arc::clone(root);
    let checkpoint = move || {
        root_for_checkpoint
            .revalidate_canonical_binding()
            .map_err(|_| "journal_binding_mismatch".to_owned())
    };
    hold_lock_bound_checked(
        &health_dir,
        OsStr::new(SPEECH_PACK_POLICY_LOCK_NAME),
        &diagnostic_parent,
        policy_lock_options,
        false,
        &checkpoint,
    )
    .map_err(|error| {
        if root.revalidate_canonical_binding().is_err() {
            return SpeechPolicyLockError::JournalBindingMismatch;
        }
        match error {
            LockError::Timeout(_) => SpeechPolicyLockError::Busy,
            _ => SpeechPolicyLockError::Unavailable,
        }
    })
}

/// Strictly validate and parse portable `transcribe.speech_packs` policy from `config/journal.json`.
///
/// Fails closed with `Err("corrupt_journal_config")` whenever `transcribe` is non-object,
/// `transcribe.speech_packs` is non-object, `auto_download` is non-boolean, or
/// `suppressed_languages` is not an array of non-empty strings — preventing malformed config from
/// silently falling back to `auto_download: true, opted_out: false` or being overwritten.
pub fn read_journal_speech_pack_policy_strict(
    config: &Map<String, Value>,
) -> Result<JournalSpeechPackPolicy, &'static str> {
    let Some(transcribe_val) = config.get("transcribe") else {
        return Ok(JournalSpeechPackPolicy::default());
    };
    if transcribe_val.is_null() {
        return Ok(JournalSpeechPackPolicy::default());
    }
    let Some(transcribe) = transcribe_val.as_object() else {
        return Err("corrupt_journal_config");
    };
    let Some(speech_packs_val) = transcribe.get(TRANSCRIBE_SPEECH_PACKS_KEY) else {
        return Ok(JournalSpeechPackPolicy::default());
    };
    if speech_packs_val.is_null() {
        return Ok(JournalSpeechPackPolicy::default());
    }
    let Some(speech_packs) = speech_packs_val.as_object() else {
        return Err("corrupt_journal_config");
    };
    if let Some(auto_val) = speech_packs.get(SPEECH_PACKS_AUTO_DOWNLOAD_KEY)
        && auto_val.as_bool().is_none()
    {
        return Err("corrupt_journal_config");
    }
    if let Some(suppressed_val) = speech_packs.get(SPEECH_PACKS_SUPPRESSED_LANGUAGES_KEY) {
        let Some(items) = suppressed_val.as_array() else {
            return Err("corrupt_journal_config");
        };
        for item in items {
            let Some(raw) = item.as_str() else {
                return Err("corrupt_journal_config");
            };
            if raw.trim().is_empty() {
                return Err("corrupt_journal_config");
            }
        }
    }
    Ok(read_journal_speech_pack_policy(config))
}
/// Check whether any admitted hosted image supports `canonical_tag`'s exact compiled
/// `ReleaseCatalog` profile on v2+.
pub fn hosted_admits_catalog_tag(
    catalog: &ReleaseCatalog,
    hosted_caps: &HostedSpeechCapabilities,
    canonical_tag: &str,
) -> bool {
    let Some(offer) = catalog.offer_for(canonical_tag) else {
        return false;
    };
    // Confidential processing runs Parakeet for these, whatever this computer uses.
    if is_parakeet_language(offer.tag) {
        return true;
    }
    hosted_caps.is_offered_by_any_admitted_profile(
        offer.tag,
        offer.profile_id,
        HOSTED_SPEECH_V2_PROTOCOL,
    )
}

/// Build the [`PackDemand`] for a cataloged optional language (returns `None` for baseline or
/// languages without a physical pack family).
pub fn pack_demand_for_language(
    catalog: &ReleaseCatalog,
    canonical_tag: &str,
) -> Option<PackDemand> {
    let offer = catalog.offer_for(canonical_tag)?;
    let family_id = offer.family_id?;
    Some(PackDemand {
        language_tag: offer.tag.to_owned(),
        family_id: family_id.to_owned(),
        profile_id: offer.profile_id.to_owned(),
    })
}

/// Whether a recording is already bound to a language that can't become words until something
/// changes ([`HostPackReadinessState::waits_for_a_change`]). Trying it again before then only puts
/// it off again, so nothing should start work for it, and nothing that can be done without its
/// words should wait for them.
pub fn recording_waits_for_a_change(journal_root: &Path, raw_path: &Path) -> bool {
    language_waited_for(journal_root, raw_path).is_some()
}

/// Why transcribing a recording now would only put it off, a pack still downloading included.
/// Finished words may be removed on a `None`, so what can't be read counts as waiting.
pub fn transcribing_would_wait(
    journal_root: &Path,
    raw_path: &Path,
) -> Option<HostPackReadinessState> {
    match recording_wait(journal_root, raw_path) {
        Ok(wait) => wait.map(|wait| wait.state),
        Err(()) => Some(HostPackReadinessState::Unknown),
    }
}

/// Ask for the packs these recordings would need, for an owner who wants them transcribed again.
/// The owner's download and language choices still hold.
pub fn ask_for_speech_packs<'a>(
    journal_root: &Path,
    recordings: impl IntoIterator<Item = &'a Path>,
) {
    let mut asked = Vec::new();
    for raw_path in recordings {
        let Ok(Some(wait)) = recording_wait(journal_root, raw_path) else {
            continue;
        };
        let Some(demand) = wait.demand.filter(|_| wait.eligible_for_local_demand) else {
            continue;
        };
        if !asked.contains(&demand) {
            let claimant = claimant_id_for(journal_root, "transcribe-again");
            ask_for_pack(journal_root, &ReleaseCatalog::default(), &demand, &claimant);
            asked.push(demand);
        }
    }
}

fn recording_wait(journal_root: &Path, raw_path: &Path) -> Result<Option<SpeechWait>, ()> {
    let bound = match intent::bound_intent_strict(journal_root, raw_path) {
        Ok(bound) => bound,
        Err(SpeechIntentError::InvalidIdentity { .. }) => None,
        Err(_) => return Err(()),
    };
    let read = solstone_core_journal_config::read_journal_config(journal_root).map_err(|_| ())?;
    Ok(speech_wait(
        journal_root,
        read.config.as_ref(),
        bound
            .as_ref()
            .map(|record| (record.language.as_str(), record.origin)),
    ))
}

/// How a recording waits on this computer under these settings, if it does: one bound to a
/// language, or a new one. That includes speech for Parakeet on a computer that doesn't have
/// Parakeet yet.
pub fn speech_wait(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
    bound: Option<BoundLanguage<'_>>,
) -> Option<SpeechWait> {
    let catalog = ReleaseCatalog::default();
    let readiness = this_computers_packs(journal_root, &catalog);
    speech_wait_with(
        config,
        bound,
        &catalog,
        readiness.as_ref(),
        std::env::consts::OS,
        std::env::consts::ARCH,
    )
}

fn speech_wait_with(
    config: Option<&Map<String, Value>>,
    bound: Option<BoundLanguage<'_>>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    os: &str,
    arch: &str,
) -> Option<SpeechWait> {
    let router = SpeechRouter {
        config,
        catalog,
        readiness,
        hosted_caps: &HostedSpeechCapabilities::production_default(),
        os,
        arch,
    };
    router.wait_for(&router.route(bound).1)
}

/// Whether Parakeet's model is on this computer and complete. Windows ships it with the journal.
pub fn parakeet_installed_here(journal_root: &Path, os: &str, arch: &str) -> bool {
    use crate::stt_backend_choice::{SttRuntimeKind, stt_host_policy};

    match stt_host_policy(os, arch).runtime_kind {
        Some(SttRuntimeKind::LinuxCpp) => {
            solstone_core_local::install::parakeet_manifests_ready(journal_root, os, arch)
        }
        Some(SttRuntimeKind::MacosCoreml) => {
            let Some(home) = std::env::home_dir().filter(|home| home.is_absolute()) else {
                return false;
            };
            solstone_core_journal_config::read_journal_config(journal_root).is_ok_and(|config| {
                let cache =
                    solstone_core_journal_config::parakeet_coreml::parakeet_coreml_cache_dir(
                        &config, &home,
                    );
                solstone_core_local::install::coreml_install::parakeet_coreml_installed(
                    &home, &cache,
                )
            })
        }
        _ => true,
    }
}

/// Whether the server that runs Parakeet for this journal is up and has loaded its model. It starts
/// up to a minute after Parakeet was installed.
fn parakeet_answers_here(journal_root: &Path, os: &str, arch: &str) -> bool {
    use crate::stt_backend_choice::{SttRuntimeKind, stt_host_policy};

    !matches!(
        stt_host_policy(os, arch).runtime_kind,
        Some(SttRuntimeKind::LinuxCpp | SttRuntimeKind::WindowsCpp)
    ) || crate::provider_runtime::probe_parakeet_cpp_server(
        journal_root,
        std::time::Duration::from_secs(1),
    )
    .is_ok()
}

/// How much a computer without Parakeet downloads to get it. `None` where it isn't downloaded.
pub fn parakeet_download_bytes(os: &str, arch: &str) -> Option<u64> {
    use solstone_core_assets::{Platform, resolve, resolve_host_platform};

    let platform = resolve_host_platform(os, arch).ok()?;
    let files = match platform {
        Platform::MacosArm64 => resolve("parakeet-coreml", Some(platform), None),
        Platform::LinuxX64 | Platform::LinuxArm64 => resolve("parakeet-model", None, None)
            .into_iter()
            .filter(|file| file.filename == solstone_core_local::install::pins::PARAKEET_MODEL.1)
            .collect(),
    };
    (!files.is_empty()).then(|| files.iter().map(|file| file.size_bytes).sum())
}

/// The packs on this computer, read without starting or claiming anything, and without waiting
/// for a running setup. A computer whose packs can't be read, or that can't have any, has none.
fn this_computers_packs(
    journal_root: &Path,
    catalog: &ReleaseCatalog,
) -> Arc<dyn HostSpeechReadiness> {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Ok(service) = live_host::LiveHostSpeechPackService::production_reader(
        journal_root.to_path_buf(),
        catalog.clone(),
    ) {
        return service;
    }
    let _ = (journal_root, catalog);
    Arc::new(DarkHostSpeechReadiness)
}

/// Record that this journal wants a pack, for the running service to fetch.
fn ask_for_pack(
    journal_root: &Path,
    catalog: &ReleaseCatalog,
    demand: &PackDemand,
    claimant: &str,
) {
    #[cfg(any(target_os = "linux", target_os = "macos", windows))]
    if let Ok(service) = live_host::LiveHostSpeechPackService::production_worker(
        journal_root.to_path_buf(),
        catalog.clone(),
    ) {
        service.ensure_demand(demand, claimant);
    }
    let _ = (journal_root, catalog, demand, claimant);
}

/// The language a recording waits for. See [`recording_waits_for_a_change`].
pub fn language_waited_for(journal_root: &Path, raw_path: &Path) -> Option<&'static str> {
    change_waited_for(journal_root, raw_path).map(|(tag, _)| tag)
}

/// The language a recording waits for and why. See [`recording_waits_for_a_change`].
pub fn change_waited_for(
    journal_root: &Path,
    raw_path: &Path,
) -> Option<(&'static str, HostPackReadinessState)> {
    let intent = bound_intent(journal_root, raw_path)?;
    // Most recordings are in a language Parakeet covers. Those never wait for a change, since
    // Parakeet takes them when their pack can't, and that needs no settings to know.
    if !ADDITIONAL_LANGUAGE_TAGS.contains(&intent.language.as_str()) {
        return None;
    }
    languages_waited_for(journal_root)
        .into_iter()
        .find(|(tag, _)| *tag == intent.language.as_str())
}

/// Whether new recordings in this journal wait like that: it follows, or its owner chose, a
/// language that can't become words until something changes.
pub fn journal_speech_waits_for_a_change(journal_root: &Path) -> bool {
    let read = solstone_core_journal_config::read_journal_config(journal_root).ok();
    let config = read.as_ref().and_then(|read| read.config.as_ref());
    let spoken = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: config.and_then(explicit_transcribe_language),
        raw_configured_journal_language: config.and_then(raw_identity_language),
        ..Default::default()
    });
    if spoken.is_baseline() {
        return false;
    }
    speech_wait(journal_root, config, None).is_some_and(|wait| {
        journal_waits_on(wait.state, std::env::consts::OS, std::env::consts::ARCH)
    })
}

/// A phone has no packs. Wherever audio is set to go, its standard engine hears every language
/// except the ones held until the phone offers them, so only those wait there.
fn journal_waits_on(state: HostPackReadinessState, os: &str, arch: &str) -> bool {
    use crate::stt_backend_choice::{SttRuntimeKind, stt_host_policy};

    let phone = stt_host_policy(os, arch).runtime_kind == Some(SttRuntimeKind::MobileEmbeddedCpp);
    if phone {
        state == HostPackReadinessState::NotOfferedYet
    } else {
        state.waits_for_a_change()
    }
}

type WaitedFor = Vec<(&'static str, HostPackReadinessState)>;

/// The languages whose recordings can't become words under this journal's settings and with the
/// packs on this computer until something changes.
fn languages_waited_for(journal_root: &Path) -> WaitedFor {
    static LAST: LastAnswer = LastAnswer(Mutex::new(None));
    let work_out = |config: Option<&Map<String, Value>>| {
        let catalog = ReleaseCatalog::default();
        let readiness = this_computers_packs(journal_root, &catalog);
        languages_waited_for_with(
            config,
            &catalog,
            readiness.as_ref(),
            std::env::consts::OS,
            std::env::consts::ARCH,
        )
    };
    LAST.until_changed(&journal_root.join("config/journal.json"), || {
        let read = solstone_core_journal_config::read_journal_config(journal_root).ok()?;
        Some(work_out(read.config.as_ref()))
    })
    .unwrap_or_else(|| work_out(None))
}

fn languages_waited_for_with(
    config: Option<&Map<String, Value>>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    os: &str,
    arch: &str,
) -> WaitedFor {
    ADDITIONAL_LANGUAGE_TAGS
        .into_iter()
        .filter_map(|tag| {
            let bound = (tag, SpeechLanguageOrigin::ExplicitSetting);
            let wait = speech_wait_with(config, Some(bound), catalog, readiness, os, arch)?;
            wait.state.waits_for_a_change().then_some((tag, wait.state))
        })
        .collect()
}

/// What was last worked out for a journal. A scan asks once for every waiting recording, and there
/// may be thousands, so an answer stands while the settings stay the same. The packs on this
/// computer can change without them, so it never stands for longer than a scan needs.
struct LastAnswer(Mutex<Option<KeptAnswer>>);

struct KeptAnswer {
    settings: PathBuf,
    stamp: FileStamp,
    until: Instant,
    waited_for: WaitedFor,
}

const ANSWER_STANDS: Duration = Duration::from_secs(5);

impl LastAnswer {
    /// `None` when `work_out` couldn't read the settings, which is never kept.
    fn until_changed(
        &self,
        settings: &Path,
        work_out: impl FnOnce() -> Option<WaitedFor>,
    ) -> Option<WaitedFor> {
        // Settings that aren't there or can't be looked at are worked out every time.
        let Ok(Some(stamp)) = FileStamp::at(settings) else {
            return work_out();
        };
        let mut last = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = last.as_ref()
            && kept.stamp == stamp
            && kept.settings == settings
            && Instant::now() < kept.until
        {
            return Some(kept.waited_for.clone());
        }
        let waited_for = work_out()?;
        *last = Some(KeptAnswer {
            settings: settings.to_path_buf(),
            stamp,
            until: Instant::now() + ANSWER_STANDS,
            waited_for: waited_for.clone(),
        });
        Some(waited_for)
    }
}

/// Where speech in this language, in any spelling, is transcribed under these settings. Every
/// caller that routes, shows or fetches for a language asks here, with that language.
pub fn speech_lane(
    config: Option<&Map<String, Value>>,
    language: &str,
    os: &str,
    arch: &str,
) -> ActiveSpeechLane {
    if canonicalize_speech_language(language)
        .canonical_tag()
        .is_some_and(is_parakeet_language)
    {
        standard_speech_lane(config, os, arch)
    } else {
        active_speech_lane_from_config(config, os, arch)
    }
}

/// The lane for a language Parakeet doesn't cover, strictly from existing `config/journal.json`
/// audio policy and host target capability. Ask [`speech_lane`] instead.
fn active_speech_lane_from_config(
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
    let audio_choice = transcribe
        .and_then(|t| t.get("confidential_audio"))
        .and_then(Value::as_bool);
    let confidential_audio = audio_choice.unwrap_or(false);
    let has_confidential_provenance = config
        .and_then(|c| c.get("services"))
        .and_then(Value::as_object)
        .and_then(|s| s.get("confidential"))
        .and_then(Value::as_object)
        .is_some();

    let has_local_engine = crate::stt_backend_choice::stt_host_policy(os, arch)
        .local_backend
        .is_some();
    // The stored engine outlives the service and the audio switch, and neither clears it.
    let left_confidential =
        has_local_engine && (!has_confidential_provenance || audio_choice == Some(false));

    if (explicit_backend == Some("confidential") && !left_confidential)
        || (explicit_backend.is_none() && has_confidential_provenance && confidential_audio)
    {
        return ActiveSpeechLane::Confidential;
    }
    if matches!(explicit_backend, Some("parakeet" | "parakeet-cpp")) {
        return ActiveSpeechLane::Local;
    }
    if has_local_engine {
        ActiveSpeechLane::Local
    } else if has_confidential_provenance && confidential_audio {
        ActiveSpeechLane::Confidential
    } else {
        ActiveSpeechLane::Disabled
    }
}

/// The lane for a language Parakeet covers. Ask [`speech_lane`] instead. The lane above has no say
/// in that: the transcriber chooses, and confidential processing that is set up gets the audio
/// unless an engine here is chosen or the owner turned it off.
fn standard_speech_lane(
    config: Option<&Map<String, Value>>,
    os: &str,
    arch: &str,
) -> ActiveSpeechLane {
    use crate::stt_backend_choice as choice;

    let transcribe = config
        .and_then(|c| c.get("transcribe"))
        .and_then(Value::as_object);
    let explicit_backend = transcribe
        .and_then(|t| t.get("backend"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let host = choice::stt_host_policy(os, arch);
    // A phone holds speech for the service even while its credential is missing.
    let service = if host.runtime_kind == Some(choice::SttRuntimeKind::MobileEmbeddedCpp) {
        solstone_core_local::endpoint::confidential_provisioned
    } else {
        choice::confidential_speech_configured
    };
    let chosen = choice::resolve_stt_backend_choice(
        explicit_backend,
        None,
        None,
        host.local_backend,
        config.is_some_and(service),
        transcribe
            .and_then(|t| t.get("confidential_audio"))
            .is_none_or(|value| value.as_bool().unwrap_or(false)),
    );
    if chosen == "confidential" {
        ActiveSpeechLane::Confidential
    } else if host.local_backend.is_some() || Some(chosen.as_str()) == explicit_backend {
        ActiveSpeechLane::Local
    } else {
        ActiveSpeechLane::Disabled
    }
}

/// Typed wait classification returned when a recording cannot run yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpeechWait {
    pub state: HostPackReadinessState,
    pub reason_code: &'static str,
    pub demand: Option<PackDemand>,
    /// True only when active lane is local and the language is release/target eligible,
    /// authorizing `HostSpeechReadiness::ensure_demand` on first admission.
    pub eligible_for_local_demand: bool,
}

/// Route decision produced by [`evaluate_speech_route`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpeechRouteDecision {
    /// Parakeet on this computer (also used for dark follow-mode legacy behavior).
    BaselineLocal {
        /// The pack this language uses by default, when it is on its way and Parakeet only stands
        /// in for it. The caller asks for it.
        pack: Option<PackDemand>,
    },
    /// Existing confidential hosted European path (preserves full attestation/entitlement).
    BaselineConfidential,
    /// Local additional-language route with an admitted usable generation ready to lease.
    AdditionalLocal {
        language_tag: &'static str,
        profile_id: &'static str,
        demand: PackDemand,
        generation: InstalledPackGeneration,
    },
    /// Hosted additional-language route offered by at least one admitted sealed image (still
    /// subject to real RA-TLS attestation and post-attestation image capability verification).
    HostedAdditional {
        language_tag: &'static str,
        profile_id: &'static str,
    },
    /// Recoverable prerequisite wait (exit 69, zero decode attempts spent, zero audio egress).
    Wait(SpeechWait),
}

/// Redacted, journal-scoped receipt returned by portable speech-pack policy mutations.
///
/// Carries zero secrets, host filesystem paths, or foreign journal identifiers.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpeechPolicyReceipt {
    pub journal_binding_id: String,
    pub auto_download: bool,
    pub suppressed_languages: Vec<String>,
    pub changed: bool,
}

impl SpeechPolicyReceipt {
    pub fn policy(&self) -> JournalSpeechPackPolicy {
        JournalSpeechPackPolicy {
            auto_download: self.auto_download,
            suppressed_languages: self.suppressed_languages.iter().cloned().collect(),
        }
    }

    pub fn is_default(&self) -> bool {
        self.auto_download && self.suppressed_languages.is_empty()
    }

    pub fn is_suppressed(&self, tag: &str) -> bool {
        self.policy().is_suppressed(tag)
    }
}

/// Errors returned by sibling-preserving portable speech-pack policy writes.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SpeechPolicyWriteError {
    #[error("journal config lock timed out")]
    LockTimeout,
    #[error("transcribe config section is not a JSON object")]
    CorruptTranscribeSection,
    #[error("language tag has no speech pack")]
    InvalidLanguage,
    #[error("failed to mutate journal config: {0}")]
    ConfigMutation(String),
}

/// Atomically mutate portable `config/journal.json` → `transcribe.speech_packs` under the single
/// journal config lock while preserving every sibling section and every sibling `transcribe` key
/// (including `language`, `backend`, `parakeet`, `parakeet-cpp`, `preserve_all`,
/// `confidential_audio`, `owner_voice_only`).
///
/// The closure always operates on the live persisted policy inside the lock so concurrent clients
/// scoping different languages never overwrite each other's `suppressed_languages` entries.
/// Prunes `transcribe.speech_packs` automatically when the resulting policy returns to defaults
/// and carries no unknown future sibling keys. Returns a redacted journal-scoped receipt.
pub fn mutate_journal_speech_pack_policy<F>(
    journal_root: &Path,
    lock_options: LockOptions,
    mutate: F,
) -> Result<SpeechPolicyReceipt, SpeechPolicyWriteError>
where
    F: FnOnce(&mut JournalSpeechPackPolicy) -> Result<(), SpeechPolicyWriteError>,
{
    let mut mutate = Some(mutate);
    let tx = mutate_journal_config(journal_root, lock_options, |config| {
        if config
            .get("transcribe")
            .is_some_and(|value| !value.is_object())
        {
            return JournalConfigMutation {
                changed: false,
                value: Err(SpeechPolicyWriteError::CorruptTranscribeSection),
            };
        }
        if config
            .get("transcribe")
            .and_then(Value::as_object)
            .and_then(|t| t.get(TRANSCRIBE_SPEECH_PACKS_KEY))
            .is_some_and(|value| !value.is_object())
        {
            return JournalConfigMutation {
                changed: false,
                value: Err(SpeechPolicyWriteError::CorruptTranscribeSection),
            };
        }
        let mut policy = match read_journal_speech_pack_policy_strict(config) {
            Ok(policy) => policy,
            Err(_) => {
                return JournalConfigMutation {
                    changed: false,
                    value: Err(SpeechPolicyWriteError::CorruptTranscribeSection),
                };
            }
        };
        let callback = mutate.take().expect("mutation closure runs once");
        if let Err(error) = callback(&mut policy) {
            return JournalConfigMutation {
                changed: false,
                value: Err(error),
            };
        }
        if policy.is_default() && !config.contains_key("transcribe") {
            return JournalConfigMutation {
                changed: false,
                value: Ok((policy, false)),
            };
        }
        let transcribe = config
            .entry("transcribe".to_owned())
            .or_insert_with(|| Value::Object(Map::new()))
            .as_object_mut()
            .expect("transcribe checked as object");
        let changed = apply_journal_speech_pack_policy(transcribe, &policy);
        JournalConfigMutation {
            changed,
            value: Ok((policy, changed)),
        }
    })
    .map_err(|error| match error {
        ConfigMutationError::Lock(LockError::Timeout(_)) => SpeechPolicyWriteError::LockTimeout,
        other => SpeechPolicyWriteError::ConfigMutation(other.to_string()),
    })?;
    let (policy, changed) = tx.value?;
    Ok(SpeechPolicyReceipt {
        journal_binding_id: journal_binding_id_for(journal_root),
        auto_download: policy.auto_download,
        suppressed_languages: policy.suppressed_list(),
        changed,
    })
}

/// Persist the journal's portable automatic-download preference (`transcribe.speech_packs.auto_download`)
/// while preserving per-language opt-outs and all sibling config keys.
pub fn set_journal_auto_download(
    journal_root: &Path,
    lock_options: LockOptions,
    auto_download: bool,
) -> Result<SpeechPolicyReceipt, SpeechPolicyWriteError> {
    mutate_journal_speech_pack_policy(journal_root, lock_options, |policy| {
        policy.auto_download = auto_download;
        Ok(())
    })
}

/// Record a scoped portable per-language opt-out (`transcribe.speech_packs.suppressed_languages`)
/// under the journal config lock when the owner cancels an initial download or removes a pack,
/// preserving `language`, `auto_download`, other opt-outs, and all sibling config keys.
pub fn suppress_journal_speech_language(
    journal_root: &Path,
    lock_options: LockOptions,
    language_tag: &str,
) -> Result<SpeechPolicyReceipt, SpeechPolicyWriteError> {
    let Some(canonical) = canonicalize_speech_language(language_tag).pack_tag() else {
        return Err(SpeechPolicyWriteError::InvalidLanguage);
    };
    mutate_journal_speech_pack_policy(journal_root, lock_options, |policy| {
        policy.suppress(canonical);
        Ok(())
    })
}

/// Clear a single language's scoped portable opt-out under the journal config lock (invoked ONLY
/// by an explicit owner install action; changing `transcribe.language` must never call this).
/// Preserves `auto_download`, other opted-out languages, `language`, and all sibling config keys.
pub fn clear_journal_speech_language_suppression(
    journal_root: &Path,
    lock_options: LockOptions,
    language_tag: &str,
) -> Result<SpeechPolicyReceipt, SpeechPolicyWriteError> {
    let Some(canonical) = canonicalize_speech_language(language_tag).pack_tag() else {
        return Err(SpeechPolicyWriteError::InvalidLanguage);
    };
    mutate_journal_speech_pack_policy(journal_root, lock_options, |policy| {
        policy.clear_suppression(canonical);
        Ok(())
    })
}

/// Combine portable journal policy (`auto_download` and `suppressed_languages`) with a
/// machine-local [`HostPackSnapshot`].
///
/// Portable opt-out takes precedence even when another journal on the same computer already has
/// the shared physical pack installed; manual mode (`auto_download == false`) holds uninstalled
/// packs in [`HostPackReadinessState::NotInstalledManual`] while allowing already-installed
/// verified packs to keep running offline.
pub fn apply_portable_policy_to_snapshot(
    canonical_tag: &str,
    policy: &JournalSpeechPackPolicy,
    mut snapshot: HostPackSnapshot,
) -> HostPackSnapshot {
    // Never mask a fail-closed corrupt-config verdict into Suppressed when mixed-validity
    // portable config had a parseable suppressed_languages alongside a malformed field.
    if snapshot.state == HostPackReadinessState::Unknown
        && snapshot.reason_code.as_deref() == Some("corrupt_journal_config")
    {
        snapshot.usable_generation = None;
        snapshot.predecessor_usable = false;
        return snapshot;
    }
    if policy.is_suppressed(canonical_tag) {
        snapshot.state = HostPackReadinessState::Suppressed;
        snapshot.usable_generation = None;
        snapshot.predecessor_usable = false;
        if snapshot.reason_code.is_none() {
            snapshot.reason_code = Some("suppressed_by_journal".to_owned());
        }
        return snapshot;
    }
    if !policy.auto_download
        && snapshot.usable_generation.is_none()
        && snapshot.state == HostPackReadinessState::NotInstalledAuto
    {
        snapshot.state = HostPackReadinessState::NotInstalledManual;
    }
    snapshot
}

/// Pure routing decision enforcing lane policy, dark follow-mode legacy behavior, four-axis
/// eligibility, hosted image capability gate, portable journal policy, and read-only host readiness.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_speech_route(
    catalog: &ReleaseCatalog,
    resolved: &ResolvedSpeechLanguage,
    active_lane: ActiveSpeechLane,
    os: &str,
    arch: &str,
    policy: &JournalSpeechPackPolicy,
    readiness: &dyn HostSpeechReadiness,
    hosted_caps: &HostedSpeechCapabilities,
    has_existing_bound_intent: bool,
) -> SpeechRouteDecision {
    // Preserve legacy pre-release behavior for dark/unenrolled languages in follow mode when no
    // explicit setting or existing per-source intent exists.
    if !has_existing_bound_intent && catalog.keeps_legacy_dark_follow_mode(resolved) {
        return match active_lane {
            ActiveSpeechLane::Confidential => SpeechRouteDecision::BaselineConfidential,
            ActiveSpeechLane::Local => SpeechRouteDecision::BaselineLocal { pack: None },
            ActiveSpeechLane::Disabled => SpeechRouteDecision::Wait(SpeechWait {
                state: HostPackReadinessState::LaneDisabled,
                reason_code: HostPackReadinessState::LaneDisabled.defer_reason(),
                demand: None,
                eligible_for_local_demand: false,
            }),
        };
    }

    let ResolvedSpeechLanguage::Known {
        tag, is_baseline, ..
    } = resolved
    else {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::TargetUnsupported,
            reason_code: "speech_language_unsupported",
            demand: None,
            eligible_for_local_demand: false,
        });
    };

    if *is_baseline
        && (active_lane != ActiveSpeechLane::Local
            || catalog.offer_for(tag).is_none_or(|offer| {
                offer.release_state == ReleaseOfferState::Baseline || offer.family_id.is_none()
            }))
    {
        return match active_lane {
            ActiveSpeechLane::Local => SpeechRouteDecision::BaselineLocal { pack: None },
            ActiveSpeechLane::Confidential => SpeechRouteDecision::BaselineConfidential,
            ActiveSpeechLane::Disabled => SpeechRouteDecision::Wait(SpeechWait {
                state: HostPackReadinessState::LaneDisabled,
                reason_code: HostPackReadinessState::LaneDisabled.defer_reason(),
                demand: None,
                eligible_for_local_demand: false,
            }),
        };
    }

    // No lane can transcribe it yet, so this comes before the lane is looked at.
    if catalog.waits_until_offered(tag) {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::NotOfferedYet,
            reason_code: HostPackReadinessState::NotOfferedYet.defer_reason(),
            demand: None,
            eligible_for_local_demand: false,
        });
    }

    let hosted_admits = hosted_admits_catalog_tag(catalog, hosted_caps, tag);
    let Some(availability) = catalog.evaluate(tag, os, arch, active_lane, hosted_admits) else {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::TargetUnsupported,
            reason_code: "speech_language_unsupported",
            demand: None,
            eligible_for_local_demand: false,
        });
    };

    match active_lane {
        ActiveSpeechLane::Disabled => SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::LaneDisabled,
            reason_code: HostPackReadinessState::LaneDisabled.defer_reason(),
            demand: None,
            eligible_for_local_demand: false,
        }),
        ActiveSpeechLane::Confidential => {
            if availability.offer_state == OfferState::Ga
                && hosted_caps.is_offered_by_any_admitted_profile(
                    tag,
                    availability.profile_id,
                    HOSTED_SPEECH_V2_PROTOCOL,
                )
            {
                SpeechRouteDecision::HostedAdditional {
                    language_tag: availability.tag,
                    profile_id: availability.profile_id,
                }
            } else {
                // Zero audio egress, zero local fallback download.
                SpeechRouteDecision::Wait(SpeechWait {
                    state: HostPackReadinessState::HostedUnavailable,
                    reason_code: HostPackReadinessState::HostedUnavailable.defer_reason(),
                    demand: None,
                    eligible_for_local_demand: false,
                })
            }
        }
        ActiveSpeechLane::Local => {
            let route = local_pack_route(catalog, &availability, policy, readiness);
            match route {
                SpeechRouteDecision::Wait(wait) if *is_baseline => {
                    parakeet_instead_of_waiting(wait, readiness)
                }
                route => route,
            }
        }
    }
}

/// Parakeet hears this language too, so it takes the recording whenever the pack can't. The one
/// exception is a pack on its way to a computer without Parakeet: fetching both would cost the
/// owner a second download for a few recordings.
fn parakeet_instead_of_waiting(
    wait: SpeechWait,
    readiness: &dyn HostSpeechReadiness,
) -> SpeechRouteDecision {
    if !wait.state.is_on_its_way() {
        return SpeechRouteDecision::BaselineLocal { pack: None };
    }
    if !readiness.parakeet_installed() {
        return SpeechRouteDecision::Wait(wait);
    }
    SpeechRouteDecision::BaselineLocal {
        pack: wait.demand.filter(|_| wait.eligible_for_local_demand),
    }
}

/// The pack for a language on this computer, or why it can't be used yet.
fn local_pack_route(
    catalog: &ReleaseCatalog,
    availability: &solstone_core_journal_config::speech_language::LanguageAvailability,
    policy: &JournalSpeechPackPolicy,
    readiness: &dyn HostSpeechReadiness,
) -> SpeechRouteDecision {
    let tag = availability.tag;
    if !availability.target_eligible {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::TargetUnsupported,
            reason_code: HostPackReadinessState::TargetUnsupported.defer_reason(),
            demand: None,
            eligible_for_local_demand: false,
        });
    }
    if availability.offer_state != OfferState::Ga {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::TargetUnsupported,
            reason_code: "speech_release_unsupported",
            demand: None,
            eligible_for_local_demand: false,
        });
    }
    let Some(demand) = pack_demand_for_language(catalog, tag) else {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::TargetUnsupported,
            reason_code: "speech_pack_family_missing",
            demand: None,
            eligible_for_local_demand: false,
        });
    };
    let raw_snapshot = readiness.probe(&demand);
    if raw_snapshot.state == HostPackReadinessState::Unknown
        && raw_snapshot.reason_code.as_deref() == Some("corrupt_journal_config")
    {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::Unknown,
            reason_code: "corrupt_journal_config",
            demand: Some(demand),
            eligible_for_local_demand: false,
        });
    }
    if policy.is_suppressed(tag) {
        return SpeechRouteDecision::Wait(SpeechWait {
            state: HostPackReadinessState::Suppressed,
            reason_code: HostPackReadinessState::Suppressed.defer_reason(),
            demand: Some(demand),
            eligible_for_local_demand: false,
        });
    }
    let snapshot = apply_portable_policy_to_snapshot(tag, policy, raw_snapshot);
    if let Some(generation) = snapshot.usable_generation {
        SpeechRouteDecision::AdditionalLocal {
            language_tag: availability.tag,
            profile_id: availability.profile_id,
            demand,
            generation,
        }
    } else {
        let eligible_for_local_demand = policy.auto_download
            && !matches!(
                snapshot.state,
                HostPackReadinessState::Suppressed
                    | HostPackReadinessState::NotInstalledManual
                    | HostPackReadinessState::TargetUnsupported
                    | HostPackReadinessState::LaneDisabled
                    | HostPackReadinessState::Unknown
            );
        SpeechRouteDecision::Wait(SpeechWait {
            state: snapshot.state,
            reason_code: snapshot.state.defer_reason(),
            demand: Some(demand),
            eligible_for_local_demand,
        })
    }
}

/// Whether this journal's owner has finished setting it up.
#[cfg(any(target_os = "linux", target_os = "macos", windows))]
fn setup_is_complete(config: &Map<String, Value>) -> bool {
    config
        .get("setup")
        .and_then(|setup| setup.get("completed_at"))
        .and_then(Value::as_f64)
        .is_some_and(|at| at > 0.0)
}

/// Count pending intents in THIS journal only, keyed by canonical spoken-language tag.
pub fn current_journal_waiting_counts(journal_root: &Path) -> BTreeMap<String, u64> {
    let (records, _) = list_intents(journal_root);
    let mut counts = BTreeMap::new();
    for record in records {
        if pending_recording(journal_root, &record).is_some() {
            *counts.entry(record.language).or_insert(0) += 1;
        }
    }
    counts
}

/// The size of the recording an intent waits for, unless it was deleted or already has words.
fn pending_recording(journal_root: &Path, record: &SpeechIntentRecord) -> Option<u64> {
    let segment_dir = segment_dir_for_unit(journal_root, &record.unit)?;
    let size = std::fs::symlink_metadata(segment_dir.join(&record.raw_name))
        .ok()
        .filter(|m| m.file_type().is_file())?
        .len();
    (!segment_is_tombstoned(&segment_dir)
        && !source_is_analyzed(&segment_dir, &record.raw_name, size))
    .then_some(size)
}

/// Read-only `GET /app/health/api/speech-packs` projection (strictly uses `probe()`, zero
/// downloads, journal-scoped waiting counts only).
pub fn read_speech_packs_projection(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    hosted_caps: &HostedSpeechCapabilities,
    os: &str,
    arch: &str,
) -> Value {
    let waiting_counts = current_journal_waiting_counts(journal_root);
    let explicit_lang = config.and_then(explicit_transcribe_language);
    let raw_journal_lang = config.and_then(raw_identity_language);
    let policy = config
        .map(read_journal_speech_pack_policy)
        .unwrap_or_default();
    let resolved = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: explicit_lang,
        raw_configured_journal_language: raw_journal_lang,
        ..Default::default()
    });

    let mut relevant_tags: BTreeSet<String> = waiting_counts.keys().cloned().collect();
    if let ResolvedSpeechLanguage::Known { tag, .. } = &resolved
        && (!catalog.keeps_legacy_dark_follow_mode(&resolved) || explicit_lang.is_some())
    {
        relevant_tags.insert((*tag).to_owned());
    }

    if !catalog.has_any_additional_offer() && relevant_tags.is_empty() {
        return json!({
            "schema_version": 1,
            "applicable": false,
            "visible": false,
            "overall_tone": "ok",
            "items": [],
        });
    }

    let mut items = Vec::new();
    let mut visible = false;
    let mut overall_tone = "ok";

    for tag in relevant_tags {
        let Some(offer) = catalog.offer_for(&tag) else {
            continue;
        };
        let active_lane = speech_lane(config, offer.tag, os, arch);
        let hosted_admits = hosted_admits_catalog_tag(catalog, hosted_caps, offer.tag);
        let Some(avail) = catalog.evaluate(offer.tag, os, arch, active_lane, hosted_admits) else {
            continue;
        };
        // Parakeet's own state is shown elsewhere.
        if avail.offer_state == OfferState::Baseline {
            continue;
        }
        let demand = pack_demand_for_language(catalog, offer.tag);
        let raw_snapshot = if let Some(d) = &demand {
            readiness.probe(d)
        } else {
            HostPackSnapshot::dark_unsupported(offer.model_bytes)
        };
        let snapshot = apply_portable_policy_to_snapshot(offer.tag, &policy, raw_snapshot);
        let state = effective_pack_state(catalog, &avail, active_lane, &snapshot);
        let tone = state.tone();
        let waiting = waiting_counts.get(offer.tag).copied().unwrap_or(0);
        // This pack is off or can't run here, and Parakeet hears the language, so nothing is amiss.
        if is_parakeet_language(offer.tag)
            && matches!(
                state,
                HostPackReadinessState::Suppressed
                    | HostPackReadinessState::NotInstalledManual
                    | HostPackReadinessState::TargetUnsupported
            )
        {
            continue;
        }
        let item_visible = !(matches!(
            state,
            HostPackReadinessState::Ready | HostPackReadinessState::NotInstalledAuto
        ) && waiting == 0
            && snapshot.update_status == PackUpdateStatus::None);
        visible |= item_visible;
        overall_tone = merge_tone(overall_tone, tone);

        let transfer = snapshot.transfer.clone().normalized();
        let model_bytes = transfer.model_bytes.or(offer.model_bytes);

        items.push(json!({
            "tag": offer.tag,
            "autonym": offer.autonym,
            "family_id": offer.family_id,
            "state": state.as_str(),
            "usable_now": snapshot.usable_now(),
            "predecessor_usable": snapshot.predecessor_usable,
            "update_status": snapshot.update_status.as_str(),
            "upgrade_error_code": snapshot.upgrade_error_code,
            "tone": tone,
            "waiting_count": waiting,
            "model_bytes": model_bytes,
            "runtime_bytes": transfer.runtime_bytes,
            "notices_bytes": transfer.notices_bytes,
            "incremental_bytes": transfer.incremental_bytes,
            "bytes_received": transfer.bytes_received,
            "bytes_total": transfer.bytes_total,
            "total_bytes_complete": transfer.total_bytes_complete,
            "free_space_bytes": transfer.free_space_bytes,
            "required_space_bytes": transfer.required_space_bytes,
            "reason_code": snapshot.reason_code,
            "next_action": state.next_action(avail.is_optional_local_eligible()),
        }));
    }

    json!({
        "schema_version": 1,
        "applicable": !items.is_empty(),
        "visible": visible,
        "overall_tone": overall_tone,
        "items": items,
    })
}

/// Combined read-only projections attached to `GET /app/settings/api/transcribe`.
///
/// Both fields stay `None` when the catalog is dark, `transcribe.language` is unset,
/// `JournalSpeechPackPolicy` is at defaults, and this journal has zero pending speech intents
/// (preserving 100% of frozen settings corpus digests).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SettingsSpeechProjections {
    pub speech_language: Option<Value>,
    pub speech_packs: Option<Value>,
}

/// Read-only `GET /app/settings/api/transcribe` additive `speech_language` + `speech_packs`
/// projections (strictly `probe()` only — zero download side effects).
#[allow(clippy::too_many_arguments)]
pub fn read_settings_speech_projections(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    hosted_caps: &HostedSpeechCapabilities,
    os: &str,
    arch: &str,
) -> SettingsSpeechProjections {
    let explicit_lang = config.and_then(explicit_transcribe_language);
    let raw_journal_lang = config.and_then(raw_identity_language);
    let resolved = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: explicit_lang,
        raw_configured_journal_language: raw_journal_lang,
        ..Default::default()
    });
    let policy = config
        .map(read_journal_speech_pack_policy)
        .unwrap_or_default();
    let waiting_counts = current_journal_waiting_counts(journal_root);
    if !catalog.has_any_additional_offer()
        && explicit_lang.is_none()
        && policy.is_default()
        && waiting_counts.is_empty()
        && !catalog.waits_until_offered(resolved.tag_str())
    {
        return SettingsSpeechProjections::default();
    }

    let configured_mode = if explicit_lang.is_some() {
        "explicit"
    } else {
        "follow"
    };
    let spoken_lane = speech_lane(config, resolved.tag_str(), os, arch);

    let mut selected_raw_probe: Option<(PackDemand, HostPackSnapshot)> = None;
    let (
        effective_tag,
        effective_autonym,
        target_eligible,
        offer_state,
        route_tier,
        local_status,
        confidential_status,
        timing_precision,
        family_id,
        model_bytes_fallback,
        snapshot,
        state,
    ) = match &resolved {
        ResolvedSpeechLanguage::Known { tag, autonym, .. } => {
            let hosted_admits = hosted_admits_catalog_tag(catalog, hosted_caps, tag);
            let avail = catalog
                .evaluate(tag, os, arch, spoken_lane, hosted_admits)
                .expect("known canonical tag exists in ReleaseCatalog");
            let snapshot = if avail.offer_state == OfferState::Baseline {
                HostPackSnapshot {
                    state: if avail.target_eligible || spoken_lane == ActiveSpeechLane::Confidential
                    {
                        HostPackReadinessState::Ready
                    } else {
                        HostPackReadinessState::TargetUnsupported
                    },
                    usable_generation: (avail.target_eligible
                        || spoken_lane == ActiveSpeechLane::Confidential)
                        .then(|| InstalledPackGeneration {
                            generation_id: "baseline".to_owned(),
                            family_id: "parakeet-v3".to_owned(),
                            profile_id: avail.profile_id.to_owned(),
                            host_bundle_path: None,
                            revision: None,
                            verified_members: Vec::new(),
                        }),
                    predecessor_usable: false,
                    update_status: PackUpdateStatus::None,
                    upgrade_error_code: None,
                    metered_connection: MeteredConnectionState::Unknown,
                    metered_detection_supported: false,
                    transfer: PackTransferEstimate::zero_complete(),
                    disk_used_bytes: 0,
                    reclaimable_bytes: 0,
                    peak_install_bytes: None,
                    shared_with_other_languages: false,
                    shared_with_other_journals: false,
                    rollback_available: false,
                    notices_available: false,
                    operation_id: None,
                    operation_epoch: 0,
                    claim_epoch: None,
                    reason_code: None,
                }
            } else if let Some(demand) = pack_demand_for_language(catalog, tag) {
                let raw = readiness.probe(&demand);
                selected_raw_probe = Some((demand, raw.clone()));
                apply_portable_policy_to_snapshot(tag, &policy, raw)
            } else {
                apply_portable_policy_to_snapshot(
                    tag,
                    &policy,
                    HostPackSnapshot::dark_unsupported(avail.model_bytes),
                )
            };
            let state = effective_pack_state(catalog, &avail, spoken_lane, &snapshot);
            (
                (*tag).to_owned(),
                Some((*autonym).to_owned()),
                avail.target_eligible,
                avail.offer_state,
                avail.route_tier,
                avail.local_status,
                avail.confidential_status,
                avail.timing_precision.as_str(),
                avail.family_id,
                avail.model_bytes,
                snapshot,
                state,
            )
        }
        ResolvedSpeechLanguage::Unsupported { raw, .. } => {
            let snapshot = HostPackSnapshot::dark_unsupported(None);
            (
                raw.clone(),
                None,
                false,
                OfferState::NotOffered,
                RouteTier::UnsupportedRelease,
                "unsupported_release",
                "unsupported_release",
                "word_bounds",
                None,
                None,
                snapshot,
                HostPackReadinessState::TargetUnsupported,
            )
        }
    };

    // Whether new recordings go to Parakeet, and whether that is because their pack can't take them.
    let uses_parakeet = resolved.is_baseline()
        && matches!(
            SpeechRouter {
                config,
                catalog,
                readiness,
                hosted_caps,
                os,
                arch,
            }
            .route(None)
            .1,
            SpeechRouteDecision::BaselineLocal { .. }
        );
    let parakeet_stands_in = uses_parakeet && offer_state == OfferState::Ga;
    let parakeet_bytes_to_fetch = (uses_parakeet && !readiness.parakeet_installed())
        .then(|| parakeet_download_bytes(os, arch))
        .flatten();
    let transfer = snapshot.transfer.clone().normalized();
    let model_bytes = transfer.model_bytes.or(model_bytes_fallback);
    let waiting_count = waiting_counts.get(&effective_tag).copied().unwrap_or(0);
    let family_json = family_id.map(|fid| {
        json!({
            "id": fid,
            "shared_with_offered_tags": catalog.family_shared_offered_tags(fid, None),
            "installed_generation": snapshot.usable_generation.as_ref().map(|g| g.generation_id.as_str()),
        })
    });

    // Every European language Parakeet v3 covers, followed by any offered or admitted additional
    // language. The ones with a pack on this computer are filled in with the packs below.
    let mut options = Vec::new();
    for baseline_tag in PICKER_EUROPEAN_TAGS {
        let baseline_avail = catalog
            .evaluate(
                baseline_tag,
                os,
                arch,
                speech_lane(config, baseline_tag, os, arch),
                true,
            )
            .expect("European picker tag in catalog");
        options.push(json!({
            "tag": baseline_avail.tag,
            "autonym": baseline_avail.autonym,
            "tier": "baseline",
            "offer_state": "baseline",
            "local_status": baseline_avail.local_status,
            "confidential_status": baseline_avail.confidential_status,
            "model_bytes": 0,
            "runtime_bytes": 0,
            "notices_bytes": 0,
            "incremental_bytes": 0,
            "total_bytes_complete": true,
            "installed_on_host": baseline_avail.target_eligible,
            "suppressed": false,
            "shared_with_offered_tags": [],
        }));
    }

    // Probe relevant optional packs once for both `speech_language.options` and `speech_packs.packs`.
    let mut packs_json = Vec::new();
    let mut overall_metered = MeteredConnectionState::Unknown;
    let mut metered_detection_supported = false;

    for tag in PARAKEET_LANGUAGES_WITH_A_PACK
        .into_iter()
        .chain(ADDITIONAL_LANGUAGE_TAGS)
    {
        // Nothing to choose, install or remove until it is offered.
        if catalog.waits_until_offered(tag) {
            continue;
        }
        let active_lane = speech_lane(config, tag, os, arch);
        let hosted_admits = hosted_admits_catalog_tag(catalog, hosted_caps, tag);
        let Some(avail) = catalog.evaluate(tag, os, arch, active_lane, hosted_admits) else {
            continue;
        };
        let offered = avail.offer_state == OfferState::Ga;
        let waiting = waiting_counts.get(tag).copied().unwrap_or(0);
        let suppressed = policy.is_suppressed(tag);
        let raw_snap = if offered || waiting > 0 || suppressed {
            match pack_demand_for_language(catalog, tag) {
                Some(d) => match &selected_raw_probe {
                    Some((probed_demand, probed_raw)) if probed_demand == &d => probed_raw.clone(),
                    _ => readiness.probe(&d),
                },
                None => HostPackSnapshot::dark_unsupported(avail.model_bytes),
            }
        } else {
            continue;
        };
        let snap = apply_portable_policy_to_snapshot(tag, &policy, raw_snap.clone());
        let pack_state = effective_pack_state(catalog, &avail, active_lane, &snap);
        let t = snap.transfer.clone().normalized();
        let pack_incremental_bytes =
            if snap.usable_now() && snap.update_status == PackUpdateStatus::None {
                Some(0)
            } else {
                t.incremental_bytes
            };
        let shared_offered = avail
            .family_id
            .map(|fid| catalog.family_shared_offered_tags(fid, Some(tag)))
            .unwrap_or_default();

        if offered {
            let option = json!({
                "tag": avail.tag,
                "autonym": avail.autonym,
                "tier": avail.route_tier.as_str(),
                "offer_state": avail.offer_state.as_str(),
                "local_status": avail.local_status,
                "confidential_status": avail.confidential_status,
                "model_bytes": t.model_bytes.or(avail.model_bytes),
                "runtime_bytes": t.runtime_bytes,
                "notices_bytes": t.notices_bytes,
                "incremental_bytes": pack_incremental_bytes,
                "total_bytes_complete": t.total_bytes_complete,
                "installed_on_host": snap.usable_now(),
                "suppressed": suppressed,
                "shared_with_offered_tags": shared_offered,
            });
            match options.iter_mut().find(|known| known["tag"] == avail.tag) {
                Some(known) => *known = option,
                None => options.push(option),
            }
        }

        // Parakeet hears these, so the pack is only worth a row when it concerns this journal.
        if is_parakeet_language(tag)
            && tag != effective_tag
            && waiting == 0
            && !suppressed
            && !snap.usable_now()
            && snap.operation_id.is_none()
            && !matches!(
                snap.state,
                HostPackReadinessState::Downloading
                    | HostPackReadinessState::Verifying
                    | HostPackReadinessState::FailedIntegrity
            )
        {
            continue;
        }

        if raw_snap.metered_detection_supported {
            metered_detection_supported = true;
        }
        if overall_metered == MeteredConnectionState::Unknown
            && raw_snap.metered_connection != MeteredConnectionState::Unknown
        {
            overall_metered = raw_snap.metered_connection;
        }

        let reclaimable_bytes =
            if snap.shared_with_other_journals || snap.shared_with_other_languages {
                0
            } else {
                snap.reclaimable_bytes
            };

        packs_json.push(json!({
            "tag": avail.tag,
            "autonym": avail.autonym,
            "tier": avail.route_tier.as_str(),
            "offer_state": avail.offer_state.as_str(),
            "family_id": avail.family_id,
            "parakeet_covers": is_parakeet_language(tag)
                && active_lane == ActiveSpeechLane::Local,
            "parakeet_stands_in": is_parakeet_language(tag)
                && active_lane == ActiveSpeechLane::Local
                && !snap.usable_now()
                && (!pack_state.is_on_its_way() || readiness.parakeet_installed()),
            "shared_with_offered_tags": shared_offered,
            "shared_with_other_languages": snap.shared_with_other_languages,
            "shared_with_other_journals": snap.shared_with_other_journals,
            "state": pack_state.as_str(),
            "usable_now": snap.usable_now(),
            "predecessor_usable": snap.predecessor_usable,
            "update_status": snap.update_status.as_str(),
            "upgrade_error_code": snap.upgrade_error_code,
            "suppressed": suppressed,
            "waiting_count": waiting,
            "model_bytes": t.model_bytes.or(avail.model_bytes),
            "runtime_bytes": t.runtime_bytes,
            "notices_bytes": t.notices_bytes,
            "incremental_bytes": pack_incremental_bytes,
            "bytes_received": t.bytes_received,
            "bytes_total": t.bytes_total,
            "total_bytes_complete": t.total_bytes_complete,
            "resumable_bytes": t.resumable_bytes,
            "disk_used_bytes": snap.disk_used_bytes,
            "reclaimable_bytes": reclaimable_bytes,
            "peak_install_bytes": snap.peak_install_bytes,
            "free_space_bytes": t.free_space_bytes,
            "required_space_bytes": t.required_space_bytes,
            "rollback_available": snap.rollback_available,
            "notices_available": snap.notices_available,
            "operation_id": snap.operation_id,
        }));
    }

    let summary = catalog.availability_summary(os, arch, |tag| {
        hosted_admits_catalog_tag(catalog, hosted_caps, tag)
    });
    let journal_language_autonym =
        raw_journal_lang.and_then(|raw| match canonicalize_speech_language(raw) {
            CanonicalizeOutcome::Known { autonym, .. } => Some(autonym),
            CanonicalizeOutcome::Unsupported { .. } => None,
        });

    let speech_language = Some(json!({
        "schema_version": 1,
        "configured_mode": configured_mode,
        "configured_tag": explicit_lang,
        "journal_language_raw": raw_journal_lang,
        "journal_language_autonym": journal_language_autonym,
        "effective_tag": effective_tag,
        "effective_autonym": effective_autonym,
        "effective_source": resolved.origin().as_str(),
        "found_in": config.and_then(spoken_language_found_in).map(LanguageFoundIn::as_str),
        "active_lane": spoken_lane.as_str(),
        "target_eligible": target_eligible,
        "offer_state": offer_state.as_str(),
        "route_tier": route_tier.as_str(),
        "route_eligibility": {
            "local": local_status,
            "confidential": confidential_status,
        },
        "timing_precision": timing_precision,
        "readiness": {
            "state": state.as_str(),
            "usable_now": snapshot.usable_now(),
            "predecessor_usable": snapshot.predecessor_usable,
            "update_status": snapshot.update_status.as_str(),
            "upgrade_error_code": snapshot.upgrade_error_code,
            "tone": state.tone(),
            "auto_download": policy.auto_download,
            "metered_connection": snapshot.metered_connection.as_str(),
            "waiting_count": waiting_count,
            "parakeet_stands_in": parakeet_stands_in,
            "parakeet_download_bytes": parakeet_bytes_to_fetch,
            "transfer": {
                "model_bytes": model_bytes,
                "runtime_bytes": transfer.runtime_bytes,
                "notices_bytes": transfer.notices_bytes,
                "incremental_bytes": transfer.incremental_bytes,
                "bytes_received": transfer.bytes_received,
                "bytes_total": transfer.bytes_total,
                "total_bytes_complete": transfer.total_bytes_complete,
                "resumable_bytes": transfer.resumable_bytes,
                "free_space_bytes": transfer.free_space_bytes,
                "required_space_bytes": transfer.required_space_bytes,
            },
            "family": family_json,
            "reason_code": snapshot.reason_code,
            "next_action": state.next_action(target_eligible && offer_state == OfferState::Ga),
        },
        "options": options,
        "availability_summary": summary,
    }));

    let speech_packs = (!packs_json.is_empty() || !policy.is_default()).then(|| {
        json!({
            "schema_version": 1,
            "journal_binding_id": journal_binding_id_for(journal_root),
            "auto_download": policy.auto_download,
            "suppressed_languages": policy.suppressed_list(),
            "metered_connection": overall_metered.as_str(),
            "metered_detection_supported": metered_detection_supported,
            "total_disk_used_bytes": readiness.total_disk_used_bytes(),
            "packs": packs_json,
        })
    });

    SettingsSpeechProjections {
        speech_language,
        speech_packs,
    }
}

/// Read-only `GET /app/settings/api/transcribe` additive `speech_language` projection.
#[allow(clippy::too_many_arguments)]
pub fn read_settings_speech_language_projection(
    journal_root: &Path,
    config: Option<&Map<String, Value>>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    hosted_caps: &HostedSpeechCapabilities,
    os: &str,
    arch: &str,
) -> Option<Value> {
    read_settings_speech_projections(
        journal_root,
        config,
        catalog,
        readiness,
        hosted_caps,
        os,
        arch,
    )
    .speech_language
}

/// Evaluated Thinking `confidential_fallback` local-speech fields (strictly read-only `probe()`).
///
/// `local_speech_available` and `local_speech_usable_now` stay conservative (`true` ONLY when
/// usable right now — baseline Parakeet on a supported host, or an optional language with an
/// admitted `usable_generation` even while a background upgrade failed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThinkingSpeechFallback {
    pub local_speech_available: bool,
    pub local_speech_usable_now: bool,
    pub local_speech_predecessor_usable: bool,
    pub local_speech_update_status: &'static str,
    pub local_speech_upgrade_error_code: Option<String>,
    pub local_speech_state: &'static str,
    pub local_speech_language_tag: String,
    pub local_speech_language_autonym: Option<String>,
    pub local_speech_model_bytes: Option<u64>,
    pub local_speech_download_bytes: Option<u64>,
    pub local_speech_total_bytes_complete: bool,
}

pub fn read_thinking_speech_fallback(
    config: &Map<String, Value>,
    catalog: &ReleaseCatalog,
    readiness: &dyn HostSpeechReadiness,
    os: &str,
    arch: &str,
) -> ThinkingSpeechFallback {
    let explicit_lang = explicit_transcribe_language(config);
    let raw_journal_lang = raw_identity_language(config);
    let resolved = resolve_speech_language(SpeechSelectionInput {
        explicit_transcribe_language: explicit_lang,
        raw_configured_journal_language: raw_journal_lang,
        ..Default::default()
    });
    let baseline_host_ok = crate::stt_backend_choice::stt_host_policy(os, arch)
        .runtime_kind
        .is_some();

    // Preserve legacy dark follow-mode behavior when journal follows an unenabled language.
    if catalog.keeps_legacy_dark_follow_mode(&resolved) {
        return ThinkingSpeechFallback {
            local_speech_available: baseline_host_ok,
            local_speech_usable_now: baseline_host_ok,
            local_speech_predecessor_usable: false,
            local_speech_update_status: PackUpdateStatus::None.as_str(),
            local_speech_upgrade_error_code: None,
            local_speech_state: if baseline_host_ok {
                "ready"
            } else {
                "unsupported_host"
            },
            local_speech_language_tag: resolved.tag_str().to_owned(),
            local_speech_language_autonym: resolved.autonym().map(str::to_owned),
            local_speech_model_bytes: Some(0),
            local_speech_download_bytes: Some(0),
            local_speech_total_bytes_complete: true,
        };
    }

    let parakeet = |tag: &str, autonym: Option<&str>| {
        let installed = baseline_host_ok && readiness.parakeet_installed();
        let bytes = if installed {
            Some(0)
        } else {
            parakeet_download_bytes(os, arch)
        };
        ThinkingSpeechFallback {
            local_speech_available: baseline_host_ok,
            local_speech_usable_now: installed,
            local_speech_predecessor_usable: false,
            local_speech_update_status: PackUpdateStatus::None.as_str(),
            local_speech_upgrade_error_code: None,
            local_speech_state: if !baseline_host_ok {
                "unsupported_host"
            } else if installed {
                "ready"
            } else {
                "will_download_on_first_recording"
            },
            local_speech_language_tag: tag.to_owned(),
            local_speech_language_autonym: autonym.map(str::to_owned),
            local_speech_model_bytes: bytes,
            local_speech_download_bytes: bytes,
            local_speech_total_bytes_complete: bytes.is_some(),
        }
    };

    match &resolved {
        ResolvedSpeechLanguage::Known {
            tag,
            autonym,
            is_baseline,
            ..
        } => {
            let Some(avail) = catalog.evaluate(tag, os, arch, ActiveSpeechLane::Local, false)
            else {
                return ThinkingSpeechFallback {
                    local_speech_available: false,
                    local_speech_usable_now: false,
                    local_speech_predecessor_usable: false,
                    local_speech_update_status: PackUpdateStatus::None.as_str(),
                    local_speech_upgrade_error_code: None,
                    local_speech_state: "unsupported_for_language",
                    local_speech_language_tag: (*tag).to_owned(),
                    local_speech_language_autonym: Some((*autonym).to_owned()),
                    local_speech_model_bytes: None,
                    local_speech_download_bytes: None,
                    local_speech_total_bytes_complete: false,
                };
            };
            if avail.offer_state == OfferState::Baseline {
                return parakeet(tag, Some(autonym));
            }
            let target_eligible = avail.target_eligible && desktop_local_target_supported(os, arch);
            let waits = catalog.waits_until_offered(tag);
            let policy = read_journal_speech_pack_policy(config);
            let raw_snapshot = if target_eligible && avail.offer_state == OfferState::Ga {
                pack_demand_for_language(catalog, tag)
                    .map(|d| readiness.probe(&d))
                    .unwrap_or_else(|| HostPackSnapshot::dark_unsupported(avail.model_bytes))
            } else {
                HostPackSnapshot::dark_unsupported(avail.model_bytes)
            };
            let snapshot = apply_portable_policy_to_snapshot(tag, &policy, raw_snapshot);
            // Parakeet takes these recordings unless the pack is here or about to be.
            if *is_baseline
                && !snapshot.usable_now()
                && snapshot.state != HostPackReadinessState::NotInstalledAuto
                && (!snapshot.state.is_on_its_way() || readiness.parakeet_installed())
            {
                return parakeet(tag, Some(autonym));
            }
            let state_str = if waits {
                "unsupported_for_language"
            } else {
                thinking_local_speech_state(avail.offer_state, target_eligible, &snapshot)
            };
            let usable_now =
                target_eligible && avail.offer_state == OfferState::Ga && snapshot.usable_now();
            let transfer = snapshot.transfer.clone().normalized();
            ThinkingSpeechFallback {
                local_speech_available: usable_now,
                local_speech_usable_now: usable_now,
                local_speech_predecessor_usable: snapshot.predecessor_usable,
                local_speech_update_status: snapshot.update_status.as_str(),
                local_speech_upgrade_error_code: snapshot.upgrade_error_code,
                local_speech_state: state_str,
                local_speech_language_tag: (*tag).to_owned(),
                local_speech_language_autonym: Some((*autonym).to_owned()),
                local_speech_model_bytes: transfer.model_bytes.or(avail.model_bytes),
                local_speech_download_bytes: transfer.incremental_bytes,
                local_speech_total_bytes_complete: transfer.total_bytes_complete,
            }
        }
        ResolvedSpeechLanguage::Unsupported { raw, .. } => ThinkingSpeechFallback {
            local_speech_available: false,
            local_speech_usable_now: false,
            local_speech_predecessor_usable: false,
            local_speech_update_status: PackUpdateStatus::None.as_str(),
            local_speech_upgrade_error_code: None,
            local_speech_state: "unsupported_for_language",
            local_speech_language_tag: raw.clone(),
            local_speech_language_autonym: None,
            local_speech_model_bytes: None,
            local_speech_download_bytes: None,
            local_speech_total_bytes_complete: false,
        },
    }
}

/// Effective [`HostPackReadinessState`] combining lane, offer eligibility, and host snapshot.
pub fn effective_pack_state(
    catalog: &ReleaseCatalog,
    avail: &solstone_core_journal_config::speech_language::LanguageAvailability,
    active_lane: ActiveSpeechLane,
    snapshot: &HostPackSnapshot,
) -> HostPackReadinessState {
    if catalog.waits_until_offered(avail.tag) {
        return HostPackReadinessState::NotOfferedYet;
    }
    match active_lane {
        ActiveSpeechLane::Disabled => HostPackReadinessState::LaneDisabled,
        ActiveSpeechLane::Confidential => {
            if matches!(avail.route_tier, RouteTier::Baseline | RouteTier::Ga) {
                HostPackReadinessState::Ready
            } else {
                HostPackReadinessState::HostedUnavailable
            }
        }
        ActiveSpeechLane::Local => {
            if !avail.target_eligible {
                return HostPackReadinessState::TargetUnsupported;
            }
            if avail.offer_state == OfferState::Baseline {
                return HostPackReadinessState::Ready;
            }
            if avail.offer_state != OfferState::Ga {
                return HostPackReadinessState::TargetUnsupported;
            }
            snapshot.effective_state()
        }
    }
}

fn merge_tone(current: &'static str, candidate: &'static str) -> &'static str {
    fn rank(tone: &str) -> u8 {
        match tone {
            "ok" => 0,
            "calm" => 1,
            "neutral" => 2,
            "attention" => 3,
            "unavailable" => 4,
            _ => 0,
        }
    }
    if rank(candidate) > rank(current) {
        candidate
    } else {
        current
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::PathBuf;
    use std::sync::{Arc, Mutex};

    use solstone_core_journal_config::speech_language::{
        INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_MODEL_BYTES, INDIC_600M_EXT2_TE_PROFILE_ID,
        SpeechLanguageOrigin,
    };

    use super::*;

    struct TestReadiness {
        snapshot: Mutex<HostPackSnapshot>,
        per_language: Mutex<BTreeMap<String, HostPackSnapshot>>,
        probe_calls: Mutex<Vec<PackDemand>>,
        ensure_calls: Mutex<Vec<(PackDemand, String)>>,
        active_claimants: Mutex<BTreeMap<PackDemand, BTreeSet<String>>>,
        lease_drops: Arc<Mutex<usize>>,
    }

    /// Thousands of recordings ask in one scan, and the first answer after a change is the new one.
    #[test]
    fn an_answer_from_the_settings_stands_until_they_change() {
        let journals = [tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap()];
        let [one, other] =
            [&journals[0], &journals[1]].map(|root| root.path().join("journal.json"));
        let last = LastAnswer(Mutex::new(None));
        let worked_out = std::cell::Cell::new(0);
        let ask = |settings: &Path, answer: &'static str| {
            last.until_changed(settings, || {
                worked_out.set(worked_out.get() + 1);
                Some(vec![(answer, HostPackReadinessState::NotOfferedYet)])
            })
            .unwrap()
            .into_iter()
            .map(|(tag, _)| tag)
            .collect::<Vec<_>>()
        };
        // Nothing is kept for settings that aren't there.
        assert_eq!(ask(&one, "ko"), ["ko"]);
        assert_eq!(ask(&one, "ja"), ["ja"]);
        assert_eq!(worked_out.get(), 2);
        std::fs::write(&one, "{}").unwrap();
        std::fs::write(&other, "{}").unwrap();
        // Nor is a read that failed, which says nothing about the settings.
        assert_eq!(last.until_changed(&one, || None), None);
        for _ in 0..3 {
            assert_eq!(ask(&one, "ko"), ["ko"]);
        }
        assert_eq!(worked_out.get(), 3);
        std::fs::write(&one, r#"{"transcribe": {}}"#).unwrap();
        assert_eq!(ask(&one, "ja"), ["ja"]);
        assert_eq!(ask(&other, "ko"), ["ko"]);
        assert_eq!(worked_out.get(), 5);
        // A pack can arrive or fail while the settings stay the same.
        last.0.lock().unwrap().as_mut().unwrap().until = Instant::now();
        assert_eq!(ask(&other, "ja"), ["ja"]);
        assert_eq!(worked_out.get(), 6);
    }

    #[test]
    fn a_phone_still_hears_a_language_only_a_computer_has_a_pack_for() {
        use HostPackReadinessState as State;
        for (state, os, arch, waits) in [
            (State::TargetUnsupported, "ios", "aarch64", false),
            (State::TargetUnsupported, "android", "aarch64", false),
            (State::HostedUnavailable, "ios", "aarch64", false),
            (State::NotOfferedYet, "ios", "aarch64", true),
            (State::TargetUnsupported, "macos", "x86_64", true),
            (State::HostedUnavailable, "linux", "x86_64", true),
            (State::Downloading, "linux", "x86_64", false),
        ] {
            assert_eq!(
                journal_waits_on(state, os, arch),
                waits,
                "{state:?} {os}/{arch}"
            );
        }
    }

    #[test]
    fn a_recording_is_settled_only_while_its_words_need_a_change() {
        use HostPackReadinessState as State;
        let config = |raw: Value| raw.as_object().unwrap().clone();
        let on_the_service = config(json!({
            "services": {"confidential": {}},
            "transcribe": {"backend": "confidential", "confidential_audio": true},
        }));
        let waited_for = |config: Option<&Map<String, Value>>, state: State, os, arch| {
            let readiness = TestReadiness::new(HostPackSnapshot {
                state,
                ..HostPackSnapshot::dark_unsupported(None)
            });
            languages_waited_for_with(
                config,
                &ReleaseCatalog::for_target(os, arch),
                &readiness,
                os,
                arch,
            )
        };
        let offered = |state: State| {
            solstone_core_journal_config::speech_language::OFFERED_LANGUAGE_TAGS
                .map(|tag| (tag, state))
                .to_vec()
        };
        let with_not_offered = |mut waits: WaitedFor| {
            waits.push(("mr", State::NotOfferedYet));
            waits.sort_by_key(|(tag, _)| *tag);
            waits
        };
        let sorted = |mut waits: WaitedFor| {
            waits.sort_by_key(|(tag, _)| *tag);
            waits
        };
        // On its way, or able to come by itself.
        for state in [
            State::NotInstalledAuto,
            State::Downloading,
            State::Verifying,
            State::OfflineRetrying,
            State::MeteredHold,
            State::LowDisk,
        ] {
            assert_eq!(
                sorted(waited_for(None, state, "linux", "x86_64")),
                with_not_offered(Vec::new()),
                "{state:?}"
            );
        }
        for state in [State::FailedIntegrity, State::FailedRuntime] {
            assert_eq!(
                sorted(waited_for(None, state, "linux", "x86_64")),
                with_not_offered(offered(state)),
                "{state:?}"
            );
        }
        assert_eq!(
            sorted(waited_for(
                Some(&on_the_service),
                State::NotInstalledAuto,
                "linux",
                "x86_64"
            )),
            with_not_offered(offered(State::HostedUnavailable)),
        );
        let off = config(json!({"transcribe": {"speech_packs": {"suppressed_languages": ["hi"]}}}));
        assert_eq!(
            sorted(waited_for(
                Some(&off),
                State::NotInstalledAuto,
                "linux",
                "x86_64"
            )),
            with_not_offered(vec![("hi", State::Suppressed)]),
        );
        let by_hand = config(json!({"transcribe": {"speech_packs": {"auto_download": false}}}));
        assert_eq!(
            sorted(waited_for(
                Some(&by_hand),
                State::NotInstalledAuto,
                "linux",
                "x86_64"
            )),
            with_not_offered(offered(State::NotInstalledManual)),
        );
        // A journal moved to a device these languages aren't offered on. Korean, Japanese,
        // Vietnamese and Arabic say so themselves.
        let not_offered_there = |state: State| {
            let mut waits = with_not_offered(offered(state));
            for (tag, state) in &mut waits {
                if ["ko", "ja", "vi", "ar"].contains(tag) {
                    *state = State::NotOfferedYet;
                }
            }
            waits
        };
        assert_eq!(
            sorted(waited_for(None, State::NotInstalledAuto, "ios", "aarch64")),
            not_offered_there(State::TargetUnsupported),
        );
        assert_eq!(
            sorted(waited_for(
                Some(&on_the_service),
                State::NotInstalledAuto,
                "macos",
                "x86_64"
            )),
            not_offered_there(State::HostedUnavailable),
        );
    }

    /// Turning the service or its audio off leaves the stored engine behind.
    #[test]
    fn a_stored_confidential_engine_counts_only_while_audio_goes_there() {
        use ActiveSpeechLane::{Confidential, Disabled, Local};
        for (services, transcribe, here, without_an_engine) in [
            (
                json!({"confidential": {}}),
                json!({"backend": "confidential", "confidential_audio": true}),
                Confidential,
                Confidential,
            ),
            (
                json!({"confidential": {}}),
                json!({"backend": "confidential"}),
                Confidential,
                Confidential,
            ),
            (
                json!({"confidential": {}}),
                json!({"backend": "confidential", "confidential_audio": false}),
                Local,
                Confidential,
            ),
            (
                json!({}),
                json!({"backend": "confidential", "confidential_audio": true}),
                Local,
                Confidential,
            ),
            (json!({}), json!({}), Local, Disabled),
        ] {
            let config = json!({"services": services, "transcribe": transcribe});
            let lane = |os, arch| active_speech_lane_from_config(config.as_object(), os, arch);
            assert_eq!(lane("linux", "x86_64"), here, "{config}");
            assert_eq!(lane("macos", "x86_64"), without_an_engine, "{config}");
        }
    }

    impl TestReadiness {
        fn new(snapshot: HostPackSnapshot) -> Self {
            Self {
                snapshot: Mutex::new(snapshot),
                per_language: Mutex::new(BTreeMap::new()),
                probe_calls: Mutex::new(Vec::new()),
                ensure_calls: Mutex::new(Vec::new()),
                active_claimants: Mutex::new(BTreeMap::new()),
                lease_drops: Arc::new(Mutex::new(0)),
            }
        }
        fn set_snapshot(&self, snapshot: HostPackSnapshot) {
            *self.snapshot.lock().unwrap() = snapshot;
        }
        fn set_language_snapshot(&self, tag: &str, snapshot: HostPackSnapshot) {
            self.per_language
                .lock()
                .unwrap()
                .insert(tag.to_owned(), snapshot);
        }
        fn take_probe_calls(&self) -> Vec<PackDemand> {
            std::mem::take(&mut *self.probe_calls.lock().unwrap())
        }
        fn active_count(&self, demand: &PackDemand) -> usize {
            self.active_claimants
                .lock()
                .unwrap()
                .get(demand)
                .map_or(0, BTreeSet::len)
        }
    }

    struct DropCounter(Arc<Mutex<usize>>);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            *self.0.lock().unwrap() += 1;
        }
    }

    impl HostSpeechReadiness for TestReadiness {
        fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
            self.probe_calls.lock().unwrap().push(demand.clone());
            if let Some(snap) = self.per_language.lock().unwrap().get(&demand.language_tag) {
                return snap.clone();
            }
            self.snapshot.lock().unwrap().clone()
        }
        fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
            self.ensure_calls
                .lock()
                .unwrap()
                .push((demand.clone(), claimant_id.to_owned()));
            self.active_claimants
                .lock()
                .unwrap()
                .entry(demand.clone())
                .or_default()
                .insert(claimant_id.to_owned());
            self.probe(demand)
        }
        fn withdraw_demand(&self, demand: &PackDemand, claimant_id: &str) {
            let mut map = self.active_claimants.lock().unwrap();
            if let Some(set) = map.get_mut(demand) {
                set.remove(claimant_id);
                if set.is_empty() {
                    map.remove(demand);
                }
            }
        }
        fn acquire_generation_lease(
            &self,
            demand: &PackDemand,
        ) -> Result<GenerationLease, HostPackSnapshot> {
            let snap = self.probe(demand);
            if let Some(generation) = snap.usable_generation {
                Ok(GenerationLease::new(
                    generation,
                    Arc::new(DropCounter(Arc::clone(&self.lease_drops))),
                ))
            } else {
                Err(snap)
            }
        }
    }

    struct RecordingSink(Mutex<Vec<SpeechWakeEnvelope>>);
    impl RecordingSink {
        fn new() -> Self {
            Self(Mutex::new(Vec::new()))
        }
        fn take(&self) -> Vec<SpeechWakeEnvelope> {
            std::mem::take(&mut *self.0.lock().unwrap())
        }
    }
    impl SpeechWakeSink for RecordingSink {
        fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
            self.0.lock().unwrap().push(envelope.clone());
            Ok(())
        }
    }

    fn make_raw(
        root: &Path,
        day: &str,
        stream: Option<&str>,
        seg: &str,
        name: &str,
        bytes: &[u8],
    ) -> PathBuf {
        let dir = match stream {
            Some(s) => root.join("chronicle").join(day).join(s).join(seg),
            None => root.join("chronicle").join(day).join(seg),
        };
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join(name);
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn equal_filenames_across_streams_and_flat_vs_named_have_distinct_ids_and_cas_tokens() {
        let root = tempfile::tempdir().unwrap();
        let bytes = b"identical-audio-payload";
        let _a = make_raw(
            root.path(),
            "20260812",
            Some("stream_a"),
            "120000_60",
            "audio.wav",
            bytes,
        );
        let _b = make_raw(
            root.path(),
            "20260812",
            Some("stream_b"),
            "120000_60",
            "audio.wav",
            bytes,
        );
        let _flat = make_raw(
            root.path(),
            "20260812",
            None,
            "120000_60",
            "audio.wav",
            bytes,
        );

        let unit_a =
            unit_for_segment_raw("20260812", "stream_a", "120000_60", "audio.wav", false).unwrap();
        let unit_b =
            unit_for_segment_raw("20260812", "stream_b", "120000_60", "audio.wav", false).unwrap();
        let unit_flat = unit_for_segment_raw(
            "20260812",
            solstone_core_journal_io::DEFAULT_STREAM,
            "120000_60",
            "audio.wav",
            true,
        )
        .unwrap();
        let id_a = unit_a.id().unwrap();
        let id_b = unit_b.id().unwrap();
        let id_flat = unit_flat.id().unwrap();
        assert_ne!(id_a, id_b);
        assert_ne!(id_a, id_flat);
        assert_ne!(id_b, id_flat);

        let digest = hash_raw_file(&_a).unwrap();
        let (rec_a, _) = bind_intent_at_admission(
            root.path(),
            &unit_a,
            "audio.wav",
            &digest.sha256,
            digest.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        let (rec_b, _) = bind_intent_at_admission(
            root.path(),
            &unit_b,
            "audio.wav",
            &digest.sha256,
            digest.size,
            "en-US",
            SpeechLanguageOrigin::JournalFollow,
        )
        .unwrap();
        let cas_a = rec_a.cas_revision().unwrap();
        let cas_b = rec_b.cas_revision().unwrap();
        assert_ne!(
            cas_a, cas_b,
            "byte-identical sources must carry distinct unit-bound CAS tokens"
        );

        let catalog = ReleaseCatalog::with_offered(&["te"]);
        // Submitting source A's token against source B must fail with RevisionMismatch.
        let err = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_b",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "te",
                expected_revision: &cas_a,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap_err();
        assert!(matches!(err, RetargetError::RevisionMismatch));

        // Submitting source A's own token succeeds, exact duplicate replays without double increment,
        // competing stale request fails, and delayed duplicate after rev 2 fails.
        let r1 = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_a",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "en-US",
                expected_revision: &cas_a,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap();
        assert!(!r1.is_idempotent_replay());
        assert_eq!(r1.record().correction_revision, 1);

        // Exact duplicate retry returns IdempotentReplay without incrementing to 2.
        let r1_dup = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_a",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "en-US",
                expected_revision: &cas_a,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap();
        assert!(r1_dup.is_idempotent_replay());
        assert_eq!(r1_dup.record().correction_revision, 1);

        // Stale competing request with rev 0 and different language fails.
        let competing = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_a",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "te",
                expected_revision: &cas_a,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap_err();
        assert!(matches!(competing, RetargetError::RevisionMismatch));

        // Second accepted retarget advances 1 -> 2.
        let cas_a_1 = r1.record().cas_revision().unwrap();
        let r2 = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_a",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "te",
                expected_revision: &cas_a_1,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap();
        assert_eq!(r2.record().correction_revision, 2);

        // Delayed duplicate of r1 (rev 0) MUST NOT overwrite r2 (rev 2).
        let delayed = retarget_pending_source(
            root.path(),
            &catalog,
            RetargetRequest {
                day: "20260812",
                stream: "stream_a",
                segment: "120000_60",
                raw_name: "audio.wav",
                direct: false,
                requested_language: "en-US",
                expected_revision: &cas_a,
                os: "linux",
                arch: "x86_64",
                active_lane: ActiveSpeechLane::Local,
                hosted_admits_language: false,
            },
        )
        .unwrap_err();
        assert!(matches!(delayed, RetargetError::RevisionMismatch));
        assert_eq!(
            read_intent_strict(root.path(), &id_a)
                .unwrap()
                .unwrap()
                .language,
            "te"
        );
    }

    #[test]
    fn corrupt_and_zero_byte_intents_fail_closed_and_are_isolated_by_wake_coordinator() {
        let root = tempfile::tempdir().unwrap();
        let good_raw = make_raw(
            root.path(),
            "20260812",
            Some("field"),
            "120000_60",
            "good.wav",
            b"hello",
        );
        let good_unit =
            unit_for_segment_raw("20260812", "field", "120000_60", "good.wav", false).unwrap();
        let good_digest = hash_raw_file(&good_raw).unwrap();
        bind_intent_at_admission(
            root.path(),
            &good_unit,
            "good.wav",
            &good_digest.sha256,
            good_digest.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();

        let zero_id = "0".repeat(64);
        let corrupt_id = "1".repeat(64);
        let bad_schema_id = "2".repeat(64);
        std::fs::write(intent_path(root.path(), &zero_id), b"").unwrap();
        std::fs::write(intent_path(root.path(), &corrupt_id), b"{not-json").unwrap();
        std::fs::write(
            intent_path(root.path(), &bad_schema_id),
            serde_json::to_vec(&json!({
                "version": 99,
                "unit": good_unit,
                "raw_name": "../escape.wav",
                "input_sha256": good_digest.sha256,
                "input_size": good_digest.size,
                "language": "follow",
                "origin": "explicit_setting",
                "correction_revision": 0,
                "bound_at": "2026-08-12T12:00:00Z"
            }))
            .unwrap(),
        )
        .unwrap();

        for bad in [&zero_id, &corrupt_id, &bad_schema_id] {
            assert!(
                matches!(
                    read_intent_strict(root.path(), bad),
                    Err(SpeechIntentError::Corrupt { .. })
                ),
                "bad intent {bad} must fail closed"
            );
        }

        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let ready = TestReadiness::new(HostPackSnapshot::ready(
            InstalledPackGeneration {
                generation_id: "r1".into(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.into(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.into(),
                host_bundle_path: Some(PathBuf::from("/fake/gen/r1")),
                revision: Some("r1".into()),
                verified_members: Vec::new(),
            },
            PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
        ));
        let sink = RecordingSink::new();
        let wake = SpeechWakeCoordinator::new();
        let report = wake.wake_runnable(
            root.path(),
            None,
            &catalog,
            &ready,
            &HostedSpeechCapabilities::production_default(),
            &sink,
            "linux",
            "x86_64",
        );
        assert_eq!(report.errors.len(), 3, "three bad intent files reported");
        assert_eq!(
            report.dispatched_segments, 1,
            "healthy recording still wakes"
        );
        assert_eq!(report.dispatched_files, 1);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let good_id = good_unit.id().unwrap();
            let mode = std::fs::metadata(intent_path(root.path(), &good_id))
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o600, "intent file must be written with mode 0600");
            let nibble = good_id.chars().next().unwrap();
            assert!(
                intent_dir(root.path())
                    .join(format!(".shard-{nibble}.lock"))
                    .is_file()
            );
            assert!(
                !intent_dir(root.path())
                    .join(format!(".shard-{nibble}.lock.lock"))
                    .exists()
            );
        }
    }

    #[test]
    fn wake_groups_multi_file_segments_coalesces_duplicates_and_respects_claimant_refcounts() {
        let root = tempfile::tempdir().unwrap();
        let a_path = make_raw(
            root.path(),
            "20260812",
            Some("field"),
            "120000_60",
            "mic_a.wav",
            b"aaa",
        );
        let b_path = make_raw(
            root.path(),
            "20260812",
            Some("field"),
            "120000_60",
            "mic_b.wav",
            b"bbb",
        );
        let unit_a =
            unit_for_segment_raw("20260812", "field", "120000_60", "mic_a.wav", false).unwrap();
        let unit_b =
            unit_for_segment_raw("20260812", "field", "120000_60", "mic_b.wav", false).unwrap();
        let id_a = unit_a.id().unwrap();
        let id_b = unit_b.id().unwrap();
        let da = hash_raw_file(&a_path).unwrap();
        let db = hash_raw_file(&b_path).unwrap();

        bind_intent_at_admission(
            root.path(),
            &unit_a,
            "mic_a.wav",
            &da.sha256,
            da.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        bind_intent_at_admission(
            root.path(),
            &unit_b,
            "mic_b.wav",
            &db.sha256,
            db.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();

        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let demand = pack_demand_for_language(&catalog, "te").unwrap();
        let claim_a = claimant_id_for(root.path(), &id_a);
        let claim_b = claimant_id_for(root.path(), &id_b);

        let readiness = TestReadiness::new(HostPackSnapshot {
            state: HostPackReadinessState::NotInstalledAuto,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            metered_connection: MeteredConnectionState::Unmetered,
            metered_detection_supported: true,
            transfer: PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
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
        });
        // Replay admission for A does not double count; A + B both hold demand.
        readiness.ensure_demand(&demand, &claim_a);
        readiness.ensure_demand(&demand, &claim_a);
        assert_eq!(readiness.active_count(&demand), 1);
        readiness.ensure_demand(&demand, &claim_b);
        assert_eq!(readiness.active_count(&demand), 2);

        // Deleting mic_a withdraws ONLY claim_a; claim_b keeps demand active!
        std::fs::remove_file(&a_path).unwrap();
        let sink = RecordingSink::new();
        let wake = SpeechWakeCoordinator::new();
        let r_wait = wake.wake_runnable(
            root.path(),
            None,
            &catalog,
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            &sink,
            "linux",
            "x86_64",
        );
        assert_eq!(r_wait.pruned_intents, 1);
        assert_eq!(r_wait.waiting_files, 1);
        assert_eq!(
            readiness.active_count(&demand),
            1,
            "B's demand must survive A's deletion"
        );

        // Re-add mic_a and flip pack to Ready -> both files grouped in ONE observe.observing envelope.
        std::fs::write(&a_path, b"aaa").unwrap();
        bind_intent_at_admission(
            root.path(),
            &unit_a,
            "mic_a.wav",
            &da.sha256,
            da.size,
            "te",
            SpeechLanguageOrigin::ExplicitSetting,
        )
        .unwrap();
        readiness.set_snapshot(HostPackSnapshot::ready(
            InstalledPackGeneration {
                generation_id: "r1".into(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.into(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.into(),
                host_bundle_path: Some(PathBuf::from("/fake/r1")),
                revision: Some("r1".into()),
                verified_members: Vec::new(),
            },
            PackTransferEstimate::complete(
                INDIC_600M_EXT2_MODEL_BYTES,
                10_000_000,
                12_000,
                0,
                None,
                Some(0),
            ),
        ));

        let r1 = wake.wake_runnable(
            root.path(),
            None,
            &catalog,
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            &sink,
            "linux",
            "x86_64",
        );
        assert_eq!(
            r1.dispatched_segments, 1,
            "two files in same segment must group into one Sense envelope"
        );
        assert_eq!(r1.dispatched_files, 2);
        let envelopes = sink.take();
        assert_eq!(envelopes.len(), 1);
        assert_eq!(envelopes[0].files.len(), 2);

        // Duplicate wake coalesces to zero dispatches.
        let r2 = wake.wake_runnable(
            root.path(),
            None,
            &catalog,
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            &sink,
            "linux",
            "x86_64",
        );
        assert_eq!(r2.dispatched_segments, 0);
        assert_eq!(r2.coalesced_files, 2);
        assert!(sink.take().is_empty());

        // Settling mic_b (e.g. after exit 69 deferral) lets mic_b wake again cleanly.
        wake.mark_settled("20260812", Some("field"), "120000_60", "mic_b.wav", 0);
        let r3 = wake.wake_runnable(
            root.path(),
            None,
            &catalog,
            &readiness,
            &HostedSpeechCapabilities::production_default(),
            &sink,
            "linux",
            "x86_64",
        );
        assert_eq!(r3.dispatched_segments, 1);
        assert_eq!(r3.dispatched_files, 1);
        assert_eq!(sink.take()[0].files, vec!["mic_b.wav"]);
    }

    #[test]
    fn thinking_fallback_keeps_legacy_flag_conservative_and_honors_usable_predecessor() {
        let cfg = serde_json::from_value::<Map<String, Value>>(json!({
            "transcribe": { "language": "te" }
        }))
        .unwrap();
        let catalog = ReleaseCatalog::with_offered(&["te"]);

        for (state, expected_str) in [
            (
                HostPackReadinessState::NotInstalledAuto,
                "will_download_on_first_recording",
            ),
            (
                HostPackReadinessState::NotInstalledManual,
                "manual_install_required",
            ),
            (HostPackReadinessState::MeteredHold, "metered_hold"),
            (HostPackReadinessState::Suppressed, "suppressed_on_host"),
            (HostPackReadinessState::LowDisk, "low_disk"),
            (HostPackReadinessState::FailedIntegrity, "failed_integrity"),
            (HostPackReadinessState::FailedRuntime, "failed_runtime"),
            (
                HostPackReadinessState::TargetUnsupported,
                "unsupported_host",
            ),
            (HostPackReadinessState::Unknown, "unknown"),
        ] {
            let readiness = TestReadiness::new(HostPackSnapshot {
                state,
                usable_generation: None,
                predecessor_usable: false,
                update_status: PackUpdateStatus::None,
                upgrade_error_code: None,
                metered_connection: MeteredConnectionState::Unknown,
                metered_detection_supported: false,
                transfer: PackTransferEstimate::partial_model_only(Some(
                    INDIC_600M_EXT2_MODEL_BYTES,
                )),
                disk_used_bytes: 0,
                reclaimable_bytes: 0,
                peak_install_bytes: None,
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: false,
                notices_available: false,
                operation_id: None,
                operation_epoch: 0,
                claim_epoch: None,
                reason_code: None,
            });
            let fb = read_thinking_speech_fallback(&cfg, &catalog, &readiness, "macos", "aarch64");
            assert!(
                !fb.local_speech_available,
                "state={state:?} must keep legacy flag conservative"
            );
            assert!(!fb.local_speech_usable_now);
            assert_eq!(fb.local_speech_state, expected_str);
            assert_eq!(
                fb.local_speech_model_bytes,
                Some(INDIC_600M_EXT2_MODEL_BYTES)
            );
            assert_eq!(fb.local_speech_download_bytes, None);
            assert!(!fb.local_speech_total_bytes_complete);
            assert!(
                readiness.ensure_calls.lock().unwrap().is_empty(),
                "preview GET must never invoke ensure_demand"
            );
        }

        // Usable admitted predecessor stays ready even when an upgrade failed, and complete totals populate.
        let readiness = TestReadiness::new(HostPackSnapshot {
            state: HostPackReadinessState::FailedIntegrity,
            usable_generation: Some(InstalledPackGeneration {
                generation_id: "r1".into(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.into(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.into(),
                host_bundle_path: Some(PathBuf::from("/fake/r1")),
                revision: Some("r1".into()),
                verified_members: Vec::new(),
            }),
            predecessor_usable: true,
            update_status: PackUpdateStatus::Failed,
            upgrade_error_code: Some("hash_mismatch".into()),
            metered_connection: MeteredConnectionState::Unmetered,
            metered_detection_supported: true,
            transfer: PackTransferEstimate::complete(
                INDIC_600M_EXT2_MODEL_BYTES,
                7_321_275,
                18_400,
                668_017_768,
                None,
                Some(668_017_768),
            ),
            disk_used_bytes: INDIC_600M_EXT2_MODEL_BYTES,
            reclaimable_bytes: INDIC_600M_EXT2_MODEL_BYTES,
            peak_install_bytes: Some(1_400_000_000),
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: true,
            notices_available: true,
            operation_id: None,
            operation_epoch: 0,
            claim_epoch: None,
            reason_code: None,
        });
        let fb = read_thinking_speech_fallback(&cfg, &catalog, &readiness, "macos", "aarch64");
        assert!(fb.local_speech_available);
        assert!(fb.local_speech_usable_now);
        assert!(fb.local_speech_predecessor_usable);
        assert_eq!(fb.local_speech_state, "ready");
        assert_eq!(fb.local_speech_update_status, "failed");
        assert_eq!(
            fb.local_speech_upgrade_error_code.as_deref(),
            Some("hash_mismatch")
        );
        assert_eq!(fb.local_speech_download_bytes, Some(668_017_768));
        assert!(fb.local_speech_total_bytes_complete);

        // Portable manual mode and per-language opt-out govern Thinking fallback even when the host
        // reports NotInstalledAuto or has the family installed for another journal.
        let manual_cfg = serde_json::from_value::<Map<String, Value>>(json!({
            "transcribe": {
                "language": "te",
                "speech_packs": { "auto_download": false, "suppressed_languages": [] }
            }
        }))
        .unwrap();
        let auto_snap = TestReadiness::new(HostPackSnapshot {
            state: HostPackReadinessState::NotInstalledAuto,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            metered_connection: MeteredConnectionState::Unmetered,
            metered_detection_supported: true,
            transfer: PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
            disk_used_bytes: 0,
            reclaimable_bytes: 0,
            peak_install_bytes: None,
            shared_with_other_languages: false,
            shared_with_other_journals: false,
            rollback_available: false,
            notices_available: false,
            operation_id: None,
            operation_epoch: 0,
            claim_epoch: None,
            reason_code: None,
        });
        let fb_manual =
            read_thinking_speech_fallback(&manual_cfg, &catalog, &auto_snap, "macos", "aarch64");
        assert!(!fb_manual.local_speech_available);
        assert_eq!(fb_manual.local_speech_state, "manual_install_required");

        let suppressed_cfg = serde_json::from_value::<Map<String, Value>>(json!({
            "transcribe": {
                "language": "te",
                "speech_packs": { "auto_download": true, "suppressed_languages": ["te"] }
            }
        }))
        .unwrap();
        let fb_suppressed = read_thinking_speech_fallback(
            &suppressed_cfg,
            &catalog,
            &readiness,
            "macos",
            "aarch64",
        );
        assert!(!fb_suppressed.local_speech_available);
        assert!(!fb_suppressed.local_speech_usable_now);
        assert_eq!(fb_suppressed.local_speech_state, "suppressed_on_host");
    }

    #[test]
    fn portable_policy_writer_survives_relocation_preserves_siblings_and_explicit_install_lifts_one_opt_out()
     {
        let host_a = tempfile::tempdir().unwrap();
        let cfg_dir = host_a.path().join("config");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        std::fs::write(
            cfg_dir.join("journal.json"),
            serde_json::to_vec_pretty(&json!({
                "identity": { "name": "Demo", "language": "en-US" },
                "transcribe": {
                    "backend": "parakeet",
                    "language": "te",
                    "owner_voice_only": true,
                    "parakeet": { "device": "cpu" }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let p1 = set_journal_auto_download(host_a.path(), LockOptions::default(), false).unwrap();
        assert!(!p1.auto_download);
        let p2 = suppress_journal_speech_language(host_a.path(), LockOptions::default(), "te-IN")
            .unwrap();
        assert!(!p2.auto_download);
        assert!(p2.is_suppressed("te"));
        let p3 =
            suppress_journal_speech_language(host_a.path(), LockOptions::default(), "hi").unwrap();
        assert_eq!(
            p3.suppressed_languages,
            vec!["hi".to_owned(), "te".to_owned()]
        );
        assert_eq!(p3.journal_binding_id, journal_binding_id_for(host_a.path()));
        assert!(p3.changed);

        // A language that only Parakeet covers has no pack to turn off.
        assert_eq!(
            suppress_journal_speech_language(host_a.path(), LockOptions::default(), "sv"),
            Err(SpeechPolicyWriteError::InvalidLanguage)
        );

        // Relocate portable config/journal.json to a fresh host with zero host-local cache.
        let host_b = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(host_b.path().join("config")).unwrap();
        std::fs::copy(
            host_a.path().join("config/journal.json"),
            host_b.path().join("config/journal.json"),
        )
        .unwrap();
        assert_ne!(
            journal_binding_id_for(host_a.path()),
            journal_binding_id_for(host_b.path()),
            "distinct journal paths must produce distinct opaque host bindings"
        );

        let moved_cfg = solstone_core_journal_config::read_journal_config(host_b.path())
            .unwrap()
            .config
            .unwrap();
        assert_eq!(moved_cfg["identity"]["name"], "Demo");
        assert_eq!(moved_cfg["transcribe"]["backend"], "parakeet");
        assert_eq!(moved_cfg["transcribe"]["language"], "te");
        assert_eq!(moved_cfg["transcribe"]["owner_voice_only"], true);
        assert_eq!(moved_cfg["transcribe"]["parakeet"]["device"], "cpu");
        let moved_policy = read_journal_speech_pack_policy(&moved_cfg);
        assert!(!moved_policy.auto_download);
        assert!(moved_policy.is_suppressed("te"));
        assert!(moved_policy.is_suppressed("hi"));

        // On host B, routing honors portable opt-out even if host B reports the pack ready or auto-downloadable.
        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let resolved = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: Some("te"),
            ..Default::default()
        });
        let ready_on_host_b = TestReadiness::new(HostPackSnapshot::ready(
            InstalledPackGeneration {
                generation_id: "r1".into(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.into(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.into(),
                host_bundle_path: Some(PathBuf::from("/host-b/cache/r1")),
                revision: Some("r1".into()),
                verified_members: Vec::new(),
            },
            PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
        ));
        match evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Local,
            "linux",
            "x86_64",
            &moved_policy,
            &ready_on_host_b,
            &HostedSpeechCapabilities::production_default(),
            false,
        ) {
            SpeechRouteDecision::Wait(wait) => {
                assert_eq!(wait.state, HostPackReadinessState::Suppressed);
                assert!(!wait.eligible_for_local_demand);
            }
            other => {
                panic!("expected Suppressed wait on relocated opted-out journal, got {other:?}")
            }
        }

        // Explicit install lifts ONLY `te` opt-out while keeping `hi` opted out and `auto_download: false`.
        let p4 =
            clear_journal_speech_language_suppression(host_b.path(), LockOptions::default(), "te")
                .unwrap();
        assert!(!p4.auto_download);
        assert!(!p4.is_suppressed("te"));
        assert!(p4.is_suppressed("hi"));
        let p4_policy = p4.policy();

        // With `te` lifted and `auto_download: false`, an uninstalled host stays NotInstalledManual
        // with eligible_for_local_demand == false!
        let uninstalled = TestReadiness::new(HostPackSnapshot {
            state: HostPackReadinessState::NotInstalledAuto,
            usable_generation: None,
            predecessor_usable: false,
            update_status: PackUpdateStatus::None,
            upgrade_error_code: None,
            metered_connection: MeteredConnectionState::Unmetered,
            metered_detection_supported: true,
            transfer: PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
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
        });
        match evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Local,
            "linux",
            "x86_64",
            &p4_policy,
            &uninstalled,
            &HostedSpeechCapabilities::production_default(),
            false,
        ) {
            SpeechRouteDecision::Wait(wait) => {
                assert_eq!(wait.state, HostPackReadinessState::NotInstalledManual);
                assert!(!wait.eligible_for_local_demand);
            }
            other => panic!("expected NotInstalledManual wait in manual mode, got {other:?}"),
        }

        // Settings projections carry Picker Variant B options, portable policy, opaque binding ID,
        // empty shared_with_offered_tags while Hindi is dark, and zero host paths.
        let moved_cfg2 = solstone_core_journal_config::read_journal_config(host_b.path())
            .unwrap()
            .config
            .unwrap();
        let proj = read_settings_speech_projections(
            host_b.path(),
            Some(&moved_cfg2),
            &catalog,
            &uninstalled,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        );
        let sl = proj.speech_language.expect("speech_language projected");
        let option_tags: Vec<&str> = sl["options"]
            .as_array()
            .unwrap()
            .iter()
            .map(|o| o["tag"].as_str().unwrap())
            .collect();
        let mut offered = PICKER_EUROPEAN_TAGS.to_vec();
        offered.push("te");
        assert_eq!(option_tags, offered);
        assert_eq!(sl["readiness"]["auto_download"], false);
        assert_eq!(sl["readiness"]["state"], "not_installed_manual");
        assert_eq!(sl["readiness"]["next_action"], "open_settings");
        assert!(sl.get("host_surface_hint").is_none());

        let sp = proj.speech_packs.expect("speech_packs projected");
        assert_eq!(sp["auto_download"], false);
        assert_eq!(sp["suppressed_languages"], json!(["hi"]));
        assert_eq!(
            sp["journal_binding_id"],
            journal_binding_id_for(host_b.path())
        );
        let te_pack = sp["packs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["tag"] == "te")
            .expect("te pack present");
        assert_eq!(te_pack["shared_with_offered_tags"], json!([]));
        assert_eq!(te_pack["state"], "not_installed_manual");
        assert_eq!(te_pack["reclaimable_bytes"], 0);
        assert!(
            !sp.to_string().contains("/host-b/"),
            "no host filesystem path may appear in settings projection"
        );

        // Returning policy to defaults prunes transcribe.speech_packs cleanly.
        clear_journal_speech_language_suppression(host_b.path(), LockOptions::default(), "hi")
            .unwrap();
        let back_to_default =
            set_journal_auto_download(host_b.path(), LockOptions::default(), true).unwrap();
        assert!(back_to_default.is_default());
        let cleaned_cfg = solstone_core_journal_config::read_journal_config(host_b.path())
            .unwrap()
            .config
            .unwrap();
        assert!(
            !cleaned_cfg["transcribe"]
                .as_object()
                .unwrap()
                .contains_key(TRANSCRIBE_SPEECH_PACKS_KEY),
            "default policy must omit transcribe.speech_packs for absence compatibility"
        );
        assert_eq!(cleaned_cfg["transcribe"]["language"], "te");
    }

    #[test]
    fn concurrent_settings_clients_scoping_different_languages_never_clobber_suppressed_list() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec_pretty(&json!({
                "env": { "PLAUD_ACCESS_TOKEN": "TOP_SECRET_SHOULD_NEVER_LEAK" },
                "transcribe": { "backend": "parakeet", "language": "te" }
            }))
            .unwrap(),
        )
        .unwrap();

        let barrier = Arc::new(std::sync::Barrier::new(3));
        let r1 = root.clone();
        let b1 = Arc::clone(&barrier);
        let t1 = std::thread::spawn(move || {
            b1.wait();
            suppress_journal_speech_language(&r1, LockOptions::default(), "te").unwrap()
        });
        let r2 = root.clone();
        let b2 = Arc::clone(&barrier);
        let t2 = std::thread::spawn(move || {
            b2.wait();
            suppress_journal_speech_language(&r2, LockOptions::default(), "hi").unwrap()
        });
        let r3 = root.clone();
        let b3 = Arc::clone(&barrier);
        let t3 = std::thread::spawn(move || {
            b3.wait();
            set_journal_auto_download(&r3, LockOptions::default(), false).unwrap()
        });

        let rec1 = t1.join().unwrap();
        let rec2 = t2.join().unwrap();
        let rec3 = t3.join().unwrap();
        for rec in [&rec1, &rec2, &rec3] {
            let serialized = serde_json::to_string(rec).unwrap();
            assert!(!serialized.contains("TOP_SECRET_SHOULD_NEVER_LEAK"));
            assert!(!serialized.contains(&root.to_string_lossy().to_string()));
            assert_eq!(rec.journal_binding_id, journal_binding_id_for(&root));
        }

        let final_cfg = solstone_core_journal_config::read_journal_config(&root)
            .unwrap()
            .config
            .unwrap();
        let final_policy = read_journal_speech_pack_policy(&final_cfg);
        assert!(!final_policy.auto_download);
        assert_eq!(
            final_policy.suppressed_list(),
            vec!["hi".to_owned(), "te".to_owned()],
            "concurrent scoped writes on distinct languages must both survive"
        );
        assert_eq!(final_cfg["transcribe"]["language"], "te");
        assert_eq!(
            final_cfg["env"]["PLAUD_ACCESS_TOKEN"],
            "TOP_SECRET_SHOULD_NEVER_LEAK"
        );
    }

    #[test]
    fn journal_binding_derivation_matches_shared_2a_domain_and_canonicalizes_spellings() {
        use sha2::{Digest, Sha256};

        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("journal_alpha");
        std::fs::create_dir_all(&real).unwrap();

        let canonical = std::fs::canonicalize(&real).unwrap();
        let token =
            solstone_core_installation_identity::journal_token_from_path(&canonical).unwrap();
        let mut expected = Sha256::new();
        expected.update(b"solstone-speech-pack-journal-v1\0");
        expected.update(token.as_bytes());
        let expected_hex = format!("{:x}", expected.finalize());

        assert_eq!(journal_binding_id_for(&real), expected_hex);
        assert_eq!(journal_binding_id_for(&real.join(".")), expected_hex);

        #[cfg(unix)]
        {
            let link = tmp.path().join("journal_alpha_symlink");
            std::os::unix::fs::symlink(&real, &link).unwrap();
            assert_eq!(
                journal_binding_id_for(&link),
                expected_hex,
                "symlink and canonical path must yield identical journal_binding_id"
            );
        }
    }

    #[test]
    fn executable_settings_speech_packs_cancel_fixture_covers_stale_duplicate_cold_and_update() {
        struct ReferencePackHost {
            expected_binding: String,
            inner: Mutex<ReferenceHostState>,
        }
        struct ReferenceHostState {
            snapshot: HostPackSnapshot,
            active_op_id: Option<String>,
            last_cancel: Option<(String, bool)>,
            next_seq: u64,
        }
        impl ReferencePackHost {
            fn new(expected_binding: String, snapshot: HostPackSnapshot) -> Self {
                let active_op_id = snapshot.operation_id.clone();
                Self {
                    expected_binding,
                    inner: Mutex::new(ReferenceHostState {
                        snapshot,
                        active_op_id,
                        last_cancel: None,
                        next_seq: 1,
                    }),
                }
            }
            fn start_job(&self, is_update: bool) -> String {
                let mut st = self.inner.lock().unwrap();
                st.next_seq += 1;
                let op_id = format!(
                    "{}_{}",
                    if is_update { "op_upd" } else { "op_cold" },
                    st.next_seq
                );
                st.active_op_id = Some(op_id.clone());
                st.last_cancel = None;
                st.snapshot.operation_id = Some(op_id.clone());
                if is_update {
                    st.snapshot.state = HostPackReadinessState::Ready;
                    st.snapshot.predecessor_usable = true;
                    st.snapshot.update_status = PackUpdateStatus::Downloading;
                } else {
                    st.snapshot.state = HostPackReadinessState::Downloading;
                    st.snapshot.usable_generation = None;
                    st.snapshot.update_status = PackUpdateStatus::None;
                }
                op_id
            }
        }
        impl HostSpeechReadiness for ReferencePackHost {
            fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
                self.inner.lock().unwrap().snapshot.clone()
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
            fn total_disk_used_bytes(&self) -> u64 {
                self.inner.lock().unwrap().snapshot.disk_used_bytes
            }
        }
        impl HostSpeechPackControl for ReferencePackHost {
            fn install(
                &self,
                journal_binding_id: &str,
                demand: &PackDemand,
                _allow_metered: bool,
            ) -> Result<HostPackSnapshot, SpeechPackControlError> {
                if journal_binding_id != self.expected_binding {
                    return Err(SpeechPackControlError::JournalBindingMismatch);
                }
                let is_update = self.inner.lock().unwrap().snapshot.usable_now();
                let _ = self.start_job(is_update);
                Ok(self.probe(demand))
            }
            fn cancel(
                &self,
                journal_binding_id: &str,
                _demand: &PackDemand,
                expected_operation_id: &str,
            ) -> Result<SpeechPackCancelResult, SpeechPackControlError> {
                if journal_binding_id != self.expected_binding {
                    return Err(SpeechPackControlError::JournalBindingMismatch);
                }
                if expected_operation_id.trim().is_empty() {
                    return Err(SpeechPackControlError::InvalidOperationId);
                }
                let mut st = self.inner.lock().unwrap();
                if let Some((ref cancelled_op, update_only)) = st.last_cancel
                    && cancelled_op == expected_operation_id
                    && st.active_op_id.is_none()
                {
                    return Ok(SpeechPackCancelResult {
                        snapshot: st.snapshot.clone(),
                        cancelled_update_only: update_only,
                        idempotent_replay: true,
                        operation_epoch: None,
                    });
                }
                if st.active_op_id.as_deref() != Some(expected_operation_id) {
                    return Err(SpeechPackControlError::StaleOperation);
                }
                let update_only = st.snapshot.usable_now()
                    && st.snapshot.update_status == PackUpdateStatus::Downloading;
                st.active_op_id = None;
                st.last_cancel = Some((expected_operation_id.to_owned(), update_only));
                st.snapshot.operation_id = None;
                if update_only {
                    st.snapshot.update_status = PackUpdateStatus::None;
                    st.snapshot.state = HostPackReadinessState::Ready;
                } else {
                    st.snapshot.state = HostPackReadinessState::Suppressed;
                }
                Ok(SpeechPackCancelResult {
                    snapshot: st.snapshot.clone(),
                    cancelled_update_only: update_only,
                    idempotent_replay: false,
                    operation_epoch: None,
                })
            }
            fn retry(
                &self,
                journal_binding_id: &str,
                demand: &PackDemand,
                allow_metered: bool,
            ) -> Result<HostPackSnapshot, SpeechPackControlError> {
                self.install(journal_binding_id, demand, allow_metered)
            }
            fn remove(
                &self,
                journal_binding_id: &str,
                _demand: &PackDemand,
            ) -> Result<SpeechPackRemoveResult, SpeechPackControlError> {
                if journal_binding_id != self.expected_binding {
                    return Err(SpeechPackControlError::JournalBindingMismatch);
                }
                let st = self.inner.lock().unwrap();
                let reclaimed = if st.snapshot.shared_with_other_journals {
                    0
                } else {
                    st.snapshot.reclaimable_bytes
                };
                Ok(SpeechPackRemoveResult {
                    reclaimed_bytes: reclaimed,
                    deferred_reclaim: false,
                    suppressed: true,
                })
            }
            fn rollback(
                &self,
                journal_binding_id: &str,
                _demand: &PackDemand,
            ) -> Result<HostPackSnapshot, SpeechPackControlError> {
                if journal_binding_id != self.expected_binding {
                    return Err(SpeechPackControlError::JournalBindingMismatch);
                }
                Err(SpeechPackControlError::RollbackUnavailable)
            }
            fn read_notices(
                &self,
                _demand: &PackDemand,
            ) -> Result<SpeechPackNoticeBundle, SpeechPackControlError> {
                Err(SpeechPackControlError::NoticesUnavailable)
            }
        }

        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        std::fs::create_dir_all(root.join("config")).unwrap();
        std::fs::write(
            root.join("config/journal.json"),
            json!({ "transcribe": { "backend": "parakeet", "language": "te" } }).to_string(),
        )
        .unwrap();
        let binding = journal_binding_id_for(root);
        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let demand = pack_demand_for_language(&catalog, "te").unwrap();

        // 1. Cold install in progress on a host where another journal on the same installation
        //    shares the family: GET projects opaque operation_id, shared_with_other_journals:true,
        //    and reclaimable_bytes:0.
        let cold_host = ReferencePackHost::new(
            binding.clone(),
            HostPackSnapshot {
                state: HostPackReadinessState::Downloading,
                usable_generation: None,
                predecessor_usable: false,
                update_status: PackUpdateStatus::None,
                upgrade_error_code: None,
                metered_connection: MeteredConnectionState::Unmetered,
                metered_detection_supported: true,
                transfer: PackTransferEstimate {
                    model_bytes: Some(INDIC_600M_EXT2_MODEL_BYTES),
                    bytes_received: Some(148_000_000),
                    resumable_bytes: 148_000_000,
                    ..PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES))
                },
                disk_used_bytes: INDIC_600M_EXT2_MODEL_BYTES,
                reclaimable_bytes: INDIC_600M_EXT2_MODEL_BYTES,
                peak_install_bytes: Some(1_400_000_000),
                shared_with_other_languages: false,
                shared_with_other_journals: true,
                rollback_available: false,
                notices_available: false,
                operation_id: Some("op_cold_1".to_owned()),
                operation_epoch: 0,
                claim_epoch: None,
                reason_code: None,
            },
        );
        let cfg = solstone_core_journal_config::read_journal_config(root)
            .unwrap()
            .config
            .unwrap();
        let get1 = read_settings_speech_projections(
            root,
            Some(&cfg),
            &catalog,
            &cold_host,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .speech_packs
        .unwrap();
        assert_eq!(get1["journal_binding_id"], binding);
        assert_eq!(get1["packs"][0]["state"], "downloading");
        assert_eq!(get1["packs"][0]["operation_id"], "op_cold_1");
        assert_eq!(get1["packs"][0]["shared_with_other_journals"], true);
        assert_eq!(get1["packs"][0]["reclaimable_bytes"], 0);

        // Stale binding & blank/wrong operation_id fail closed with zero portable policy mutation.
        assert_eq!(
            cold_host.cancel("0".repeat(64).as_str(), &demand, "op_cold_1"),
            Err(SpeechPackControlError::JournalBindingMismatch)
        );
        assert_eq!(
            cold_host.cancel(&binding, &demand, "   "),
            Err(SpeechPackControlError::InvalidOperationId)
        );
        assert_eq!(
            cold_host.cancel(&binding, &demand, "op_wrong"),
            Err(SpeechPackControlError::StaleOperation)
        );

        // Matching cold cancel succeeds, records portable opt-out, and duplicate cancel replays idempotently.
        let cold_cancel = cold_host.cancel(&binding, &demand, "op_cold_1").unwrap();
        assert!(!cold_cancel.cancelled_update_only);
        assert!(!cold_cancel.idempotent_replay);
        let receipt = suppress_journal_speech_language(root, LockOptions::default(), "te").unwrap();
        assert!(receipt.is_suppressed("te"));
        let cold_dup = cold_host.cancel(&binding, &demand, "op_cold_1").unwrap();
        assert!(cold_dup.idempotent_replay);
        assert!(!cold_dup.cancelled_update_only);

        // Starting a newer install lifts opt-out; delayed stale cancel for op_cold_1 returns
        // StaleOperation and leaves the newer op running & unsuppressed!
        clear_journal_speech_language_suppression(root, LockOptions::default(), "te").unwrap();
        let new_snap = cold_host.install(&binding, &demand, false).unwrap();
        let new_op = new_snap.operation_id.clone().expect("active op_id");
        assert_ne!(new_op, "op_cold_1");
        assert_eq!(
            cold_host.cancel(&binding, &demand, "op_cold_1"),
            Err(SpeechPackControlError::StaleOperation)
        );
        let cfg_after_stale = solstone_core_journal_config::read_journal_config(root)
            .unwrap()
            .config
            .unwrap();
        assert!(!read_journal_speech_pack_policy(&cfg_after_stale).is_suppressed("te"));
        assert_eq!(
            cold_host.probe(&demand).operation_id.as_deref(),
            Some(new_op.as_str())
        );

        // 2. Update over usable predecessor: cancel returns cancelled_update_only:true, predecessor
        //    stays Ready & usable_now:true, and caller MUST NOT record portable opt-out.
        let update_host = ReferencePackHost::new(
            binding.clone(),
            HostPackSnapshot {
                state: HostPackReadinessState::Ready,
                usable_generation: Some(InstalledPackGeneration {
                    generation_id: "gen-r1".to_owned(),
                    family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                    profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.to_owned(),
                    host_bundle_path: None,
                    revision: Some("r1".to_owned()),
                    verified_members: Vec::new(),
                }),
                predecessor_usable: true,
                update_status: PackUpdateStatus::Downloading,
                upgrade_error_code: None,
                metered_connection: MeteredConnectionState::Unmetered,
                metered_detection_supported: true,
                transfer: PackTransferEstimate::partial_model_only(Some(
                    INDIC_600M_EXT2_MODEL_BYTES,
                )),
                disk_used_bytes: INDIC_600M_EXT2_MODEL_BYTES,
                reclaimable_bytes: INDIC_600M_EXT2_MODEL_BYTES,
                peak_install_bytes: Some(1_400_000_000),
                shared_with_other_languages: false,
                shared_with_other_journals: false,
                rollback_available: true,
                notices_available: true,
                operation_id: Some("op_upd_1".to_owned()),
                operation_epoch: 0,
                claim_epoch: None,
                reason_code: None,
            },
        );
        let get_upd = read_settings_speech_projections(
            root,
            Some(&cfg_after_stale),
            &catalog,
            &update_host,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .speech_packs
        .unwrap();
        assert_eq!(get_upd["packs"][0]["state"], "ready");
        assert_eq!(get_upd["packs"][0]["usable_now"], true);
        assert_eq!(get_upd["packs"][0]["update_status"], "downloading");
        assert_eq!(get_upd["packs"][0]["operation_id"], "op_upd_1");

        let upd_cancel = update_host.cancel(&binding, &demand, "op_upd_1").unwrap();
        assert!(upd_cancel.cancelled_update_only);
        assert!(!upd_cancel.idempotent_replay);
        assert!(upd_cancel.snapshot.usable_now());
        assert_eq!(upd_cancel.snapshot.update_status, PackUpdateStatus::None);
        assert!(upd_cancel.snapshot.operation_id.is_none());
        // Duplicate update cancel replays cleanly; portable policy remains unsuppressed.
        let upd_dup = update_host.cancel(&binding, &demand, "op_upd_1").unwrap();
        assert!(upd_dup.idempotent_replay);
        assert!(upd_dup.cancelled_update_only);
        let cfg_final = solstone_core_journal_config::read_journal_config(root)
            .unwrap()
            .config
            .unwrap();
        assert!(!read_journal_speech_pack_policy(&cfg_final).is_suppressed("te"));

        // Newer update starts -> delayed stale cancel of op_upd_1 returns StaleOperation.
        let next_upd_op = update_host.start_job(true);
        assert_eq!(
            update_host.cancel(&binding, &demand, "op_upd_1"),
            Err(SpeechPackControlError::StaleOperation)
        );
        assert_eq!(
            update_host.probe(&demand).operation_id.as_deref(),
            Some(next_upd_op.as_str())
        );
    }

    #[test]
    fn evaluate_route_and_projections_enforce_exact_profile_and_fail_closed_unverified_pins() {
        let root = tempfile::tempdir().unwrap();
        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let policy = JournalSpeechPackPolicy::default();
        let readiness = DarkHostSpeechReadiness;
        let resolved = resolve_speech_language(SpeechSelectionInput {
            explicit_transcribe_language: Some("te"),
            ..Default::default()
        });
        let pcr_pinned = "1111111111111111111111111111111111111111111111111111111111111111";
        let pcr_unpinned = "2222222222222222222222222222222222222222222222222222222222222222";
        let te_tuple = |pcr: &'static str, profile: &'static str| HostedSpeechCapabilityTuple {
            image_pcr_sha256: pcr,
            language_tag: "te",
            profile_id: profile,
            protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
            sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
            max_window_samples: HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
            overlap_samples: 24_000,
            precision: HostedV2Precision::TokenOnset,
            sample_input: HostedV2SampleInput::Pcm16OrF32Le,
        };

        // 1. Unverified production-pinned table fails closed in evaluate_speech_route and projections.
        let unverified = HostedSpeechCapabilities::from_compiled_tuples(
            &[te_tuple(pcr_pinned, INDIC_600M_EXT2_TE_PROFILE_ID)],
            true,
        );
        let wait_unverified = evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Confidential,
            "linux",
            "x86_64",
            &policy,
            &readiness,
            &unverified,
            false,
        );
        assert!(matches!(
            wait_unverified,
            SpeechRouteDecision::Wait(ref w)
                if w.state == HostPackReadinessState::HostedUnavailable
                    && w.reason_code == "hosted_language_unavailable"
        ));

        // 2. Wrong profile_id for "te" is rejected by BOTH catalog.evaluate (hosted_admits_catalog_tag)
        //    and evaluate_speech_route -> Wait(HostedUnavailable), confidential_status == "unsupported_image".
        let wrong_profile = HostedSpeechCapabilities::with_capability(
            HostedSpeechCapability::from(te_tuple(pcr_pinned, "wrong-profile")),
        );
        assert!(!hosted_admits_catalog_tag(&catalog, &wrong_profile, "te"));
        let wait_wrong = evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Confidential,
            "linux",
            "x86_64",
            &policy,
            &readiness,
            &wrong_profile,
            false,
        );
        assert!(matches!(
            wait_wrong,
            SpeechRouteDecision::Wait(ref w) if w.state == HostPackReadinessState::HostedUnavailable
        ));
        let conf_cfg = json!({
            "transcribe": {"language": "te", "confidential_audio": true},
            "services": {"confidential": {"device": "d1"}}
        });
        let conf_map = conf_cfg.as_object().unwrap();
        let proj_wrong = read_settings_speech_projections(
            root.path(),
            Some(conf_map),
            &catalog,
            &readiness,
            &wrong_profile,
            "linux",
            "x86_64",
        );
        let sl_wrong = proj_wrong.speech_language.unwrap();
        assert_eq!(
            sl_wrong["route_eligibility"]["confidential"],
            "unsupported_image"
        );
        let te_wrong = sl_wrong["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["tag"] == "te")
            .unwrap();
        assert_eq!(te_wrong["confidential_status"], "unsupported_image");

        // 3. Pin-enforced mixed table admits pinned tuple across route and projections, drops unpinned,
        //    and re-enforcement against an empty pin slice fails closed again.
        let mixed = HostedSpeechCapabilities::from_compiled_tuples(
            &[
                te_tuple(pcr_pinned, INDIC_600M_EXT2_TE_PROFILE_ID),
                te_tuple(pcr_unpinned, INDIC_600M_EXT2_TE_PROFILE_ID),
            ],
            true,
        );
        let enforced = mixed.enforcing_production_pins(&[pcr_pinned]);
        let admitted = evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Confidential,
            "linux",
            "x86_64",
            &policy,
            &readiness,
            &enforced,
            false,
        );
        assert_eq!(
            admitted,
            SpeechRouteDecision::HostedAdditional {
                language_tag: "te",
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID,
            }
        );
        assert!(!enforced.is_admitted_by_attested_image(
            pcr_unpinned,
            "te",
            INDIC_600M_EXT2_TE_PROFILE_ID,
            HOSTED_SPEECH_V2_PROTOCOL
        ));
        let proj_ok = read_settings_speech_projections(
            root.path(),
            Some(conf_map),
            &catalog,
            &readiness,
            &enforced,
            "linux",
            "x86_64",
        );
        let sl_ok = proj_ok.speech_language.unwrap();
        assert_eq!(sl_ok["route_eligibility"]["confidential"], "ga");
        let te_ok = sl_ok["options"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["tag"] == "te")
            .unwrap();
        assert_eq!(te_ok["confidential_status"], "ga");

        let re_enforced_empty = enforced.enforcing_production_pins(&[]);
        let wait_re = evaluate_speech_route(
            &catalog,
            &resolved,
            ActiveSpeechLane::Confidential,
            "linux",
            "x86_64",
            &policy,
            &readiness,
            &re_enforced_empty,
            false,
        );
        assert!(matches!(
            wait_re,
            SpeechRouteDecision::Wait(ref w) if w.state == HostPackReadinessState::HostedUnavailable
        ));
    }

    #[test]
    fn a_journal_whose_language_waits_is_told_so_and_no_other_journal_is() {
        let registered =
            ReleaseCatalog::dark().with_language_pack("ko", "ko-family", "ko-family-r1-ko");
        let root = tempfile::tempdir().unwrap();
        let caps = HostedSpeechCapabilities::production_default();
        let readiness = DarkHostSpeechReadiness;
        let service = json!({"services": {"confidential": {"device": "d1"}}});
        let lanes = [
            ("local", json!({}), json!({})),
            ("confidential", service, json!({"confidential_audio": true})),
        ];
        for catalog in [&ReleaseCatalog::dark(), &registered] {
            for (lane, base, transcribe) in &lanes {
                let journal = |language: &str| {
                    let mut config = base.clone();
                    config["identity"] = json!({"language": language});
                    config["transcribe"] = transcribe.clone();
                    config
                };
                let settings = |config: &Value| {
                    read_settings_speech_projections(
                        root.path(),
                        config.as_object(),
                        catalog,
                        &readiness,
                        &caps,
                        "linux",
                        "x86_64",
                    )
                };
                let health = |config: &Value| {
                    read_speech_packs_projection(
                        root.path(),
                        config.as_object(),
                        catalog,
                        &readiness,
                        &caps,
                        "linux",
                        "x86_64",
                    )
                };

                for tag in ["ko", "ja", "mr", "vi", "ar"] {
                    let waits = journal(tag);
                    let shown = settings(&waits);
                    let spoken = shown.speech_language.expect("its own line");
                    assert_eq!(spoken["effective_tag"], tag, "{lane}");
                    assert_eq!(spoken["readiness"]["state"], "not_offered_yet", "{lane}");
                    assert_eq!(spoken["readiness"]["next_action"], "none", "{lane}");
                    let choices = spoken["options"].as_array().unwrap();
                    assert!(choices.iter().all(|choice| choice["tag"] != tag), "{lane}");
                    assert!(choices.iter().any(|choice| choice["tag"] == "en-US"));
                    assert!(shown.speech_packs.is_none(), "{lane}");
                    let item = &health(&waits)["items"][0];
                    assert_eq!(item["state"], "not_offered_yet", "{lane}");
                    assert_eq!(item["tone"], "calm", "{lane}");
                    let thinking = read_thinking_speech_fallback(
                        waits.as_object().unwrap(),
                        catalog,
                        &readiness,
                        "linux",
                        "x86_64",
                    );
                    assert_eq!(thinking.local_speech_state, "unsupported_for_language");
                    assert!(!thinking.local_speech_available, "{lane}");
                }

                for other in ["id", "te", "de", "en-US"] {
                    assert_eq!(
                        settings(&journal(other)),
                        SettingsSpeechProjections::default(),
                        "{lane}: {other}"
                    );
                    assert_eq!(health(&journal(other))["applicable"], false, "{other}");
                }
            }
        }
    }

    #[test]
    fn settings_show_the_lane_the_transcriber_uses_and_leave_added_languages_alone() {
        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let root = tempfile::tempdir().unwrap();
        let record = json!({"services": {"confidential": {"device": "d1"}}});
        let mut service = record.clone();
        service["providers"] = json!({"local": {
            "endpoint_url": "https://service.example",
            "served_model_id": "service-model",
            "credential": "synthetic",
        }});
        let shown = |config: &Value, transcribe: Value, (os, arch): (&str, &str)| {
            let mut config = config.clone();
            config["transcribe"] = transcribe;
            let spoken = read_settings_speech_projections(
                root.path(),
                config.as_object(),
                &catalog,
                &DarkHostSpeechReadiness,
                &HostedSpeechCapabilities::production_default(),
                os,
                arch,
            )
            .speech_language
            .unwrap();
            if spoken["route_tier"] == "baseline" {
                assert_eq!(spoken["readiness"]["state"], "ready");
            }
            spoken["active_lane"].as_str().unwrap().to_owned()
        };
        let linux = ("linux", "x86_64");
        for (config, transcribe, host, lane) in [
            (&service, json!({}), linux, "confidential"),
            (&service, json!({}), ("freebsd", "x86_64"), "confidential"),
            (
                &service,
                json!({"backend": "confidential"}),
                linux,
                "confidential",
            ),
            (
                &service,
                json!({"confidential_audio": false}),
                linux,
                "local",
            ),
            (&service, json!({"backend": "parakeet"}), linux, "local"),
            (
                &service,
                json!({"backend": "confidential", "confidential_audio": false}),
                linux,
                "local",
            ),
            (&record, json!({}), linux, "local"),
            (&record, json!({}), ("ios", "arm64"), "confidential"),
            (&json!({}), json!({}), linux, "local"),
        ] {
            let mut french = transcribe.clone();
            french["language"] = json!("fr");
            assert_eq!(
                shown(config, french, host),
                lane,
                "{config} {transcribe} {host:?}"
            );
        }
        // An added language stays here until the owner turns the service on for audio.
        for (transcribe, lane) in [
            (json!({"language": "te"}), "local"),
            (
                json!({"language": "te", "confidential_audio": true}),
                "confidential",
            ),
        ] {
            assert_eq!(shown(&service, transcribe, linux), lane);
        }
    }

    #[test]
    fn wake_runnable_preserves_exhausted_failed_intents_only_for_valid_owner_retries() {
        use crate::work_retry;
        use solstone_core_processing_record::vocab;

        let catalog = ReleaseCatalog::with_offered(&["te"]);
        let readiness = DarkHostSpeechReadiness;
        let pcr_v2 = "3333333333333333333333333333333333333333333333333333333333333333";
        let conf_cfg = json!({
            "transcribe": {"language": "te", "confidential_audio": true},
            "services": {"confidential": {"device": "d1"}}
        });
        let conf_map = conf_cfg.as_object().unwrap();

        let seed_exhausted = |root: &Path, raw_name: &str, bytes: &[u8]| {
            let raw_path = make_raw(
                root,
                "20260812",
                Some("field"),
                "140000_60",
                raw_name,
                bytes,
            );
            let jsonl_path = raw_path.with_extension("jsonl");
            let header = json!({
                "raw": raw_name,
                "_solstone_processing": {
                    "schema": vocab::SCHEMA,
                    "handler": vocab::HANDLER_TRANSCRIBE,
                    "state": vocab::STATE_FAILED,
                    "reason_code": "hosted_transcribe_unreachable",
                    "attempts": 3,
                    "input_size": bytes.len(),
                    "attempted_at": "2026-08-12T14:00:05Z"
                }
            });
            std::fs::write(&jsonl_path, format!("{header}\n")).unwrap();
            let unit =
                unit_for_segment_raw("20260812", "field", "140000_60", raw_name, false).unwrap();
            let unit_id = unit.id().unwrap();
            let digest = hash_raw_file(&raw_path).unwrap();
            bind_intent_at_admission(
                root,
                &unit,
                raw_name,
                &digest.sha256,
                digest.size,
                "te",
                SpeechLanguageOrigin::ExplicitSetting,
            )
            .unwrap();
            (raw_path, jsonl_path, unit, unit_id)
        };

        // 1. Negative twin: exhausted-failed with NO owner retry -> pruned.
        {
            let tmp = tempfile::tempdir().unwrap();
            let (_, _, _, unit_id) = seed_exhausted(tmp.path(), "no_retry.wav", b"audio-no-retry");
            let wake = SpeechWakeCoordinator::new();
            let sink = RecordingSink::new();
            let report = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(report.pruned_intents, 1);
            assert_eq!(report.waiting_files, 0);
            assert!(!intent_path(tmp.path(), &unit_id).exists());
        }

        // 2. Active uncommitted owner retry -> preserved while unavailable/unverified, wakes once eligible.
        {
            let tmp = tempfile::tempdir().unwrap();
            let (_, jsonl, _, unit_id) = seed_exhausted(tmp.path(), "retry.wav", b"audio-retry");
            let evidence = work_retry::raw::inspect_output(tmp.path(), &jsonl)
                .unwrap()
                .expect("exhausted evidence");
            work_retry::raw::observe(tmp.path(), &evidence).unwrap();
            let _ = work_retry::request(tmp.path(), &evidence.unit).unwrap();

            let wake = SpeechWakeCoordinator::new();
            let sink = RecordingSink::new();
            // Dark default -> waits, never prunes.
            let r_dark = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_dark.pruned_intents, 0);
            assert_eq!(r_dark.waiting_files, 1);
            assert_eq!(r_dark.dispatched_files, 0);
            assert!(intent_path(tmp.path(), &unit_id).exists());

            // Unverified production-pinned table -> fails closed, waits, never prunes.
            let unverified = HostedSpeechCapabilities::from_compiled_tuples(
                &[HostedSpeechCapabilityTuple {
                    image_pcr_sha256: pcr_v2,
                    language_tag: "te",
                    profile_id: INDIC_600M_EXT2_TE_PROFILE_ID,
                    protocol_version: HOSTED_SPEECH_V2_PROTOCOL,
                    sample_rate: HOSTED_SPEECH_V2_SAMPLE_RATE,
                    max_window_samples: HOSTED_SPEECH_V2_INDIC_MAX_WINDOW_SAMPLES,
                    overlap_samples: 24_000,
                    precision: HostedV2Precision::TokenOnset,
                    sample_input: HostedV2SampleInput::Pcm16OrF32Le,
                }],
                true,
            );
            let r_unverified = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &unverified,
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_unverified.pruned_intents, 0);
            assert_eq!(r_unverified.waiting_files, 1);
            assert_eq!(r_unverified.dispatched_files, 0);

            // Pin-enforced table admitting pcr_v2 -> wakes cleanly without pruning.
            let eligible = unverified.enforcing_production_pins(&[pcr_v2]);
            let r_wake = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &eligible,
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_wake.pruned_intents, 0);
            assert_eq!(r_wake.dispatched_files, 1);
            let envelopes = sink.take();
            assert_eq!(envelopes.len(), 1);
            assert_eq!(envelopes[0].files, vec!["retry.wav".to_owned()]);
        }

        // 3. Held in-flight retry matching input_sha256 -> preserved; stale held retry -> pruned.
        {
            let tmp = tempfile::tempdir().unwrap();
            let (_, jsonl, _, unit_id) = seed_exhausted(tmp.path(), "held.wav", b"audio-held");
            let evidence = work_retry::raw::inspect_output(tmp.path(), &jsonl)
                .unwrap()
                .expect("exhausted evidence");
            work_retry::raw::observe(tmp.path(), &evidence).unwrap();
            let _ = work_retry::request(tmp.path(), &evidence.unit).unwrap();
            let ctx =
                work_retry::raw::context_for_output(tmp.path(), &jsonl, vocab::HANDLER_TRANSCRIBE)
                    .unwrap()
                    .unwrap();
            let consumed = work_retry::raw::consume_context(
                tmp.path(),
                &jsonl,
                vocab::HANDLER_TRANSCRIBE,
                &ctx,
            )
            .unwrap();
            assert!(consumed.is_some());

            let wake = SpeechWakeCoordinator::new();
            let sink = RecordingSink::new();
            let r_held = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_held.pruned_intents, 0);
            assert_eq!(r_held.waiting_files, 1);
            assert!(intent_path(tmp.path(), &unit_id).exists());

            // Corrupt the held retry's attempt/input digest to simulate a stale held attempt for
            // different bytes (while keeping valid work_retry record invariants) -> must prune!
            let retry_path = tmp
                .path()
                .join("health/work-retry")
                .join(format!("{unit_id}.json"));
            let mut rec: Value =
                serde_json::from_slice(&std::fs::read(&retry_path).unwrap()).unwrap();
            let old_input = rec["input"].as_str().unwrap().to_owned();
            let stale_input = "f".repeat(64);
            assert_ne!(old_input, stale_input);
            rec["input"] = json!(stale_input);
            rec["attempt"]["input"] = json!(stale_input);
            let stale_cause = format!("input:{stale_input}");
            rec["attempt"]["cause"] = json!(stale_cause);
            // Keep the live input cause consumed (no new permission) while adding the stale
            // held attempt's cause so the record satisfies work_retry invariants.
            if let Some(consumed_arr) = rec["consumed"].as_array_mut() {
                consumed_arr.push(json!(stale_cause));
            }
            std::fs::write(&retry_path, serde_json::to_vec(&rec).unwrap()).unwrap();
            let parsed_stale = work_retry::read(tmp.path(), &unit_id)
                .expect("stale held retry fixture must remain structurally valid")
                .expect("retry present");
            assert!(parsed_stale.held && parsed_stale.attempt.is_some());
            let r_stale = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_stale.pruned_intents, 1);
            assert!(!intent_path(tmp.path(), &unit_id).exists());
        }

        // 4. Size-changed raw file even with an active owner retry -> pruned as size_changed.
        {
            let tmp = tempfile::tempdir().unwrap();
            let (raw_path, jsonl, _, unit_id) =
                seed_exhausted(tmp.path(), "resized.wav", b"audio-orig");
            let evidence = work_retry::raw::inspect_output(tmp.path(), &jsonl)
                .unwrap()
                .expect("exhausted evidence");
            work_retry::raw::observe(tmp.path(), &evidence).unwrap();
            let _ = work_retry::request(tmp.path(), &evidence.unit).unwrap();
            // Replace raw bytes with different size.
            std::fs::write(&raw_path, b"audio-orig-extended-bytes").unwrap();

            let wake = SpeechWakeCoordinator::new();
            let sink = RecordingSink::new();
            let r_resized = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_resized.pruned_intents, 1);
            assert!(!intent_path(tmp.path(), &unit_id).exists());
        }

        // 5. Transient work_retry read error -> fail safe (do NOT prune, push error).
        {
            let tmp = tempfile::tempdir().unwrap();
            let (_, _, _, unit_id) = seed_exhausted(tmp.path(), "err.wav", b"audio-err");
            let retry_dir = tmp.path().join("health/work-retry");
            std::fs::create_dir_all(&retry_dir).unwrap();
            std::fs::write(retry_dir.join(format!("{unit_id}.json")), b"{corrupt-json").unwrap();

            let wake = SpeechWakeCoordinator::new();
            let sink = RecordingSink::new();
            let r_err = wake.wake_runnable(
                tmp.path(),
                Some(conf_map),
                &catalog,
                &readiness,
                &HostedSpeechCapabilities::production_default(),
                &sink,
                "linux",
                "x86_64",
            );
            assert_eq!(r_err.pruned_intents, 0);
            assert!(!r_err.errors.is_empty());
            assert!(intent_path(tmp.path(), &unit_id).exists());
        }
    }

    #[test]
    fn settings_projection_reclaimable_bytes_honors_claimed_sibling_not_offered_sibling() {
        struct PerLanguageReadiness {
            snaps: std::collections::HashMap<String, HostPackSnapshot>,
        }
        impl HostSpeechReadiness for PerLanguageReadiness {
            fn probe(&self, demand: &PackDemand) -> HostPackSnapshot {
                self.snaps
                    .get(&demand.language_tag)
                    .cloned()
                    .unwrap_or_else(|| {
                        HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES))
                    })
            }
            fn ensure_demand(&self, demand: &PackDemand, _claimant_id: &str) -> HostPackSnapshot {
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
        let cfg = serde_json::from_value::<Map<String, Value>>(json!({
            "transcribe": { "language": "te" }
        }))
        .unwrap();
        let dual_catalog = ReleaseCatalog::with_offered(&["te"])
            .with_language_release_state("hi", ReleaseOfferState::Available);

        let make_ready = |tag: &str, profile: &str, shared_lang: bool, shared_journal: bool| {
            let mut snap = HostPackSnapshot::ready(
                InstalledPackGeneration {
                    generation_id: "gen-r1".to_owned(),
                    family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                    profile_id: profile.to_owned(),
                    host_bundle_path: None,
                    revision: Some("r1".to_owned()),
                    verified_members: Vec::new(),
                },
                PackTransferEstimate::complete(
                    INDIC_600M_EXT2_MODEL_BYTES,
                    0,
                    2_121,
                    0,
                    None,
                    Some(0),
                ),
            );
            // Intentionally keep non-zero reclaimable_bytes on the raw snapshot so the projection
            // gate itself is proved to enforce shared_with_other_languages / shared_with_other_journals.
            snap.reclaimable_bytes = INDIC_600M_EXT2_MODEL_BYTES;
            snap.shared_with_other_languages = shared_lang;
            snap.shared_with_other_journals = shared_journal;
            (tag.to_owned(), snap)
        };

        let mut unclaimed_hi =
            HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES));
        unclaimed_hi.state = HostPackReadinessState::NotInstalledAuto;
        unclaimed_hi.reclaimable_bytes = 0;

        // 1. Both te and hi offered; only te is claimed (shared_with_other_languages == false)
        //    while hi is unclaimed and unsuppressed -> te MUST project full reclaimable_bytes!
        let r_single = PerLanguageReadiness {
            snaps: std::collections::HashMap::from([
                make_ready("te", INDIC_600M_EXT2_TE_PROFILE_ID, false, false),
                ("hi".to_owned(), unclaimed_hi.clone()),
            ]),
        };
        let proj_single = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg),
            &dual_catalog,
            &r_single,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .speech_packs
        .expect("speech_packs projected");
        let packs_single = proj_single["packs"].as_array().unwrap();
        let te_single = packs_single.iter().find(|p| p["tag"] == "te").unwrap();
        let hi_single = packs_single.iter().find(|p| p["tag"] == "hi").unwrap();
        assert_eq!(te_single["shared_with_offered_tags"], json!(["hi"]));
        assert_eq!(te_single["shared_with_other_languages"], false);
        assert_eq!(te_single["shared_with_other_journals"], false);
        assert_eq!(te_single["reclaimable_bytes"], INDIC_600M_EXT2_MODEL_BYTES);
        assert_eq!(hi_single["state"], "not_installed_auto");
        assert_eq!(hi_single["reclaimable_bytes"], 0);

        // 2. Both te and hi claimed (shared_with_other_languages == true) even with non-zero raw
        //    reclaimable_bytes -> projection MUST force reclaimable_bytes to 0 for both.
        let r_dual = PerLanguageReadiness {
            snaps: std::collections::HashMap::from([
                make_ready("te", INDIC_600M_EXT2_TE_PROFILE_ID, true, false),
                make_ready("hi", "indic-600m-ext2-r1-hi", true, false),
            ]),
        };
        let proj_dual = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg),
            &dual_catalog,
            &r_dual,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .speech_packs
        .expect("speech_packs projected dual");
        for tag in ["te", "hi"] {
            let p = proj_dual["packs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| p["tag"] == tag)
                .unwrap();
            assert_eq!(p["reclaimable_bytes"], 0, "claimed sibling must zero {tag}");
            assert_eq!(
                p["shared_with_other_languages"], true,
                "claimed sibling must report shared_with_other_languages=true for {tag}"
            );
            assert_eq!(p["shared_with_other_journals"], false);
        }

        // 3. Single language on this journal shared with another journal (shared_with_other_journals == true)
        //    even with non-zero raw reclaimable_bytes -> projection MUST force reclaimable_bytes to 0.
        let r_other_j = PerLanguageReadiness {
            snaps: std::collections::HashMap::from([
                make_ready("te", INDIC_600M_EXT2_TE_PROFILE_ID, false, true),
                ("hi".to_owned(), unclaimed_hi),
            ]),
        };
        let proj_other_j = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg),
            &dual_catalog,
            &r_other_j,
            &HostedSpeechCapabilities::production_default(),
            "linux",
            "x86_64",
        )
        .speech_packs
        .expect("speech_packs projected other journal");
        let te_other_j = proj_other_j["packs"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["tag"] == "te")
            .unwrap();
        assert_eq!(te_other_j["shared_with_other_languages"], false);
        assert_eq!(te_other_j["shared_with_other_journals"], true);
        assert_eq!(te_other_j["reclaimable_bytes"], 0);
    }

    #[test]
    fn settings_projections_probe_selected_demand_once_and_keep_tags_policy_and_freshness_separate()
    {
        let tmp = tempfile::tempdir().unwrap();
        let caps = HostedSpeechCapabilities::production_default();
        let mut te_ready = HostPackSnapshot::ready(
            InstalledPackGeneration {
                generation_id: "gen-te-r1".to_owned(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.to_owned(),
                host_bundle_path: Some(PathBuf::from("/fake/gen-te-r1")),
                revision: Some("r1".to_owned()),
                verified_members: Vec::new(),
            },
            PackTransferEstimate::complete(
                INDIC_600M_EXT2_MODEL_BYTES,
                0,
                0,
                0,
                None,
                Some(INDIC_600M_EXT2_MODEL_BYTES),
            ),
        );
        te_ready.metered_connection = MeteredConnectionState::Metered;
        te_ready.metered_detection_supported = true;
        let mut hi_missing = HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES));
        hi_missing.state = HostPackReadinessState::NotInstalledAuto;

        let readiness = TestReadiness::new(te_ready);
        readiness.set_language_snapshot("hi", hi_missing);
        let te_catalog = ReleaseCatalog::with_offered(&["te"]);
        let dual_catalog = te_catalog
            .clone()
            .with_language_release_state("hi", ReleaseOfferState::Available);

        // 1. Selected `te` alone -> probed once across speech_language + speech_packs.
        let cfg_te: Map<String, Value> =
            serde_json::from_value(json!({"transcribe": {"language": "te"}})).unwrap();
        let p1 = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg_te),
            &te_catalog,
            &readiness,
            &caps,
            "linux",
            "x86_64",
        );
        let c1 = readiness.take_probe_calls();
        assert_eq!(c1.len(), 1);
        assert_eq!(c1[0].language_tag, "te");
        assert_eq!(p1.speech_language.unwrap()["readiness"]["state"], "ready");
        assert_eq!(p1.speech_packs.unwrap()["packs"][0]["state"], "ready");

        // 2. Dual `te` (suppressed, raw Metered) + `hi` (same family, NotInstalledAuto):
        //    probed once per language; raw metering survives suppression; distinct pack states kept.
        let cfg_sup: Map<String, Value> = serde_json::from_value(json!({
            "transcribe": {
                "language": "te",
                "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}
            }
        }))
        .unwrap();
        let p2 = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg_sup),
            &dual_catalog,
            &readiness,
            &caps,
            "linux",
            "x86_64",
        );
        let c2 = readiness.take_probe_calls();
        assert_eq!(c2.len(), 2);
        assert_eq!(c2.iter().filter(|d| d.language_tag == "te").count(), 1);
        assert_eq!(c2.iter().filter(|d| d.language_tag == "hi").count(), 1);
        assert_eq!(
            p2.speech_language.unwrap()["readiness"]["state"],
            "suppressed"
        );
        let sp2 = p2.speech_packs.unwrap();
        assert_eq!(sp2["metered_connection"], "metered");
        assert_eq!(sp2["metered_detection_supported"], true);
        let packs2 = sp2["packs"].as_array().unwrap();
        assert_eq!(
            packs2.iter().find(|p| p["tag"] == "te").unwrap()["state"],
            "suppressed"
        );
        assert_eq!(
            packs2.iter().find(|p| p["tag"] == "hi").unwrap()["state"],
            "not_installed_auto"
        );

        // 3. Consecutive read probes freshly and immediately sees updated readiness.
        let mut te_failed = HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES));
        te_failed.state = HostPackReadinessState::FailedRuntime;
        readiness.set_snapshot(te_failed);
        let p3 = read_settings_speech_projections(
            tmp.path(),
            Some(&cfg_te),
            &te_catalog,
            &readiness,
            &caps,
            "linux",
            "x86_64",
        );
        assert_eq!(readiness.take_probe_calls().len(), 1);
        assert_eq!(
            p3.speech_language.unwrap()["readiness"]["state"],
            "failed_runtime"
        );
        assert_eq!(
            p3.speech_packs.unwrap()["packs"][0]["state"],
            "failed_runtime"
        );
    }

    #[test]
    fn settings_speech_projection_emits_canonical_journal_language_autonym_in_explicit_mode() {
        let tmp = tempfile::tempdir().unwrap();
        let catalog = ReleaseCatalog::default();
        let readiness = DarkHostSpeechReadiness;
        let hosted = HostedSpeechCapabilities::production_default();

        for (raw, expected) in [
            ("ko", Some("한국어")),
            ("ko-KR", Some("한국어")),
            ("ko-Hang", Some("한국어")),
            ("ja", Some("日本語")),
            ("ja-JP", Some("日本語")),
            ("ja-Jpan", Some("日本語")),
            ("mr", Some("मराठी")),
            ("mr-IN", Some("मराठी")),
            ("mr-Deva", Some("मराठी")),
            ("vi", Some("tiếng Việt")),
            ("vi-VN", Some("tiếng Việt")),
            ("vi-Latn", Some("tiếng Việt")),
            ("ar", Some("العربية")),
            ("ar-EG", Some("العربية")),
            ("ko-Latn", None),
            ("ja-Latn", None),
            ("mr-Latn", None),
            ("vi-Hani", None),
            ("ar-Latn", None),
        ] {
            let cfg = json!({
                "identity": { "language": raw },
                "transcribe": { "language": "en-US" }
            })
            .as_object()
            .unwrap()
            .clone();
            let proj = read_settings_speech_projections(
                tmp.path(),
                Some(&cfg),
                &catalog,
                &readiness,
                &hosted,
                "linux",
                "x86_64",
            )
            .speech_language
            .expect("speech_language projected with explicit transcribe.language");
            assert_eq!(proj["configured_mode"], "explicit", "raw={raw}");
            assert_eq!(proj["journal_language_raw"], raw, "raw={raw}");
            assert_eq!(
                proj["journal_language_autonym"].as_str(),
                expected,
                "raw={raw}"
            );
        }
    }
}
