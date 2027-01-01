// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Parakeet truth observation and launch-plan staging.
//!
//! Derives pinned paths and checks that the resolved backend binary and model
//! are regular files. When this seam has an installer, Linux also does a
//! presence check of the current CPU server, Vulkan server, and model
//! manifests and starts that installer once if a current pin is missing or
//! mismatched, including for a journal that never installed a Parakeet model
//! (see `parakeet_follow`). Presence
//! checks do not hash artifact bytes or probe the binary. The seam runs the
//! shared decision when `auto` has a selected GPU. `placement_decision`
//! describes that decision. `placement` is the final backend, still `cpu`
//! when the Vulkan binary is missing. Resolved backend, device and environment
//! join the desired fingerprint so placement changes replace a Ready process. File checks
//! and the CPU fallback stay the runtime-readiness decision. Starting the
//! installer does not mark the runtime ready.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::thread;

use serde_json::{Map, Value, json};
use solstone_core_brain::{CanonicalInput, canonical_json, fingerprint_sha256};
use solstone_core_journal_config::read_journal_config;
#[cfg(windows)]
use solstone_core_local::install::parakeet_readiness::verified_windows_parakeet_package;
#[cfg(not(windows))]
use solstone_core_local::install::pins;
use solstone_core_local::plan::VulkanDevice;
#[cfg(not(windows))]
use solstone_core_local::select_device;

use crate::stt_backend_choice::{configured_stt_backend, stt_host_policy};

use super::admission::{ParakeetAdmissionInput, parakeet_stt_admission_latch};
use super::local_follow::LocalInstallerLauncher;
use super::model::{
    ProviderFence, ProviderName, ProviderRuntimeState, ProviderTruthObservation, ReasonCode,
    RuntimePhase,
};
use super::parakeet::{ParakeetLaunchConfig, ParakeetPlacement, ParakeetRuntimeShared};
use super::parakeet_follow::ParakeetFollow;
use super::parakeet_truth::{
    admission_blocked_observation, admission_not_desired_observation, parakeet_platform_can_host,
    platform_cannot_host_not_desired,
};
#[cfg(not(windows))]
use super::placement::{ParakeetPlacementDecision, parakeet_placement_for_devices};
use super::seams::{RuntimeStoreError, TruthObservationSeam};

const PARAKEET_ATT_CONTEXT_ENV: &str = "PARAKEET_ATT_CONTEXT";
const PARAKEET_ATT_CONTEXT: &str = "128";

/// Bound the CPU subsampling convolution buffers without splitting decoding.
/// Both pinned engines support overlapped tiles of 256 subsampled frames.
pub(super) fn parakeet_cpu_environment() -> BTreeMap<String, String> {
    BTreeMap::from([
        (
            PARAKEET_ATT_CONTEXT_ENV.to_owned(),
            PARAKEET_ATT_CONTEXT.to_owned(),
        ),
        ("PARAKEET_DEVICE".to_owned(), "cpu".to_owned()),
        ("PARAKEET_SUBSAMPLING_TILE".to_owned(), "256".to_owned()),
    ])
}

#[allow(dead_code)]
pub(super) fn windows_artifact_key(
    arch: solstone_core_installed_payload::WindowsArchitecture,
) -> &'static str {
    arch.rust_triple()
}

#[derive(Clone)]
pub struct ParakeetTruthConfig {
    pub journal_path: PathBuf,
    pub platform: String,
    pub machine: String,
    pub vulkan_devices: Vec<VulkanDevice>,
    #[cfg(not(windows))]
    pub nvidia_probe:
        Option<std::sync::Arc<dyn Fn() -> solstone_core_local::nvidia::NvidiaProbe + Send + Sync>>,
}

pub struct ParakeetTruthSeam {
    shared: Arc<ParakeetRuntimeShared>,
    config: ParakeetTruthConfig,
    #[cfg(target_os = "linux")]
    gpu_access: Option<Arc<super::gpu_access::GpuAccess>>,
    follow: Option<Arc<ParakeetFollow>>,
    #[cfg(not(windows))]
    helper_bin_dir: Option<PathBuf>,
}

struct ResolvedParakeetPaths {
    binary_path: PathBuf,
    #[cfg(not(windows))]
    library_path: PathBuf,
    model_path: PathBuf,
    package_root: Option<PathBuf>,
}

struct ParakeetLaunchMetadata {
    journal_path: PathBuf,
    threads: u32,
    desired_fingerprint_json: String,
    desired_fingerprint_sha256: String,
}

impl ParakeetTruthSeam {
    pub fn new(shared: Arc<ParakeetRuntimeShared>, journal_path: impl Into<PathBuf>) -> Self {
        #[cfg(target_os = "linux")]
        {
            let known = crate::vulkan_observe::observe_vulkan_devices();
            let mut seam = Self::new_with(
                shared,
                journal_path,
                std::env::consts::OS,
                std::env::consts::ARCH,
                || known.clone(),
            );
            seam.gpu_access = Some(Arc::new(super::gpu_access::GpuAccess::of_this_computer(
                known,
            )));
            seam
        }
        #[cfg(not(target_os = "linux"))]
        Self::new_with(
            shared,
            journal_path,
            std::env::consts::OS,
            std::env::consts::ARCH,
            crate::vulkan_observe::observe_vulkan_devices,
        )
    }

    pub fn new_with<V>(
        shared: Arc<ParakeetRuntimeShared>,
        journal_path: impl Into<PathBuf>,
        platform: &str,
        machine: &str,
        vulkan_observe: V,
    ) -> Self
    where
        V: FnOnce() -> crate::vulkan_observe::VulkanObservation,
    {
        let vulkan_devices = if platform.eq_ignore_ascii_case("windows") {
            Vec::new()
        } else {
            vulkan_observe().devices
        };
        Self::with_config(
            shared,
            ParakeetTruthConfig {
                journal_path: journal_path.into(),
                platform: platform.to_owned(),
                machine: machine.to_owned(),
                vulkan_devices,
                #[cfg(not(windows))]
                nvidia_probe: None,
            },
        )
    }

    pub fn with_config(shared: Arc<ParakeetRuntimeShared>, config: ParakeetTruthConfig) -> Self {
        Self {
            shared,
            config,
            #[cfg(target_os = "linux")]
            gpu_access: None,
            follow: None,
            #[cfg(not(windows))]
            helper_bin_dir: None,
        }
    }

    #[cfg(not(windows))]
    #[must_use]
    pub fn with_helper_bin_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.helper_bin_dir = Some(dir.into());
        self
    }

    #[must_use]
    pub fn with_installer(mut self, launcher: LocalInstallerLauncher) -> Self {
        self.follow = Some(Arc::new(ParakeetFollow::new(launcher)));
        self
    }
}

#[allow(dead_code)]
pub fn windows_parakeet_placement() -> (&'static str, &'static str) {
    ("cpu", "cpu")
}

impl TruthObservationSeam for ParakeetTruthSeam {
    #[cfg_attr(not(target_os = "linux"), expect(unused_mut, unused_variables))]
    fn dispatch_truth(&mut self, state: &ProviderRuntimeState, fence: &ProviderFence) {
        let shared = Arc::clone(&self.shared);
        let mut config = self.config.clone();
        #[cfg(target_os = "linux")]
        let gpu_access = self.gpu_access.clone();
        #[cfg(target_os = "linux")]
        let running = super::model::is_running(state.latest_phase);
        let follow = self.follow.clone();
        #[cfg(not(windows))]
        let helper_bin_dir = self.helper_bin_dir.clone();
        #[cfg(windows)]
        let helper_bin_dir: Option<PathBuf> = None;
        let fence = fence.clone();
        thread::spawn(move || {
            #[cfg(target_os = "linux")]
            if let Some(access) = gpu_access {
                config.vulkan_devices = access.look(running).vulkan.devices;
            }
            let outcome = observe_parakeet_truth_in(
                &shared,
                &config,
                follow.as_deref(),
                helper_bin_dir.as_deref(),
                &crate::memory_admission::available_physical_bytes,
            );
            shared.results().record_truth(&fence, outcome);
        });
    }
}

pub fn resolve_parakeet_backend(
    config_device: &str,
    selected_gpu: Option<&VulkanDevice>,
) -> (String, BTreeMap<String, String>, Option<u32>) {
    debug_assert!(matches!(config_device, "auto" | "cpu"));
    let mut env_updates = BTreeMap::from([(
        PARAKEET_ATT_CONTEXT_ENV.to_owned(),
        PARAKEET_ATT_CONTEXT.to_owned(),
    )]);
    if config_device == "cpu" {
        return ("cpu".to_owned(), parakeet_cpu_environment(), None);
    }
    let Some(gpu) = selected_gpu else {
        return ("cpu".to_owned(), parakeet_cpu_environment(), None);
    };
    env_updates.insert("GGML_VK_VISIBLE_DEVICES".to_owned(), gpu.index.to_string());
    ("vulkan".to_owned(), env_updates, Some(gpu.index))
}

#[cfg(not(windows))]
fn parakeet_backend_plan(
    config_device: &str,
    selected_gpu: Option<&VulkanDevice>,
    decision: Option<&ParakeetPlacementDecision>,
) -> (String, BTreeMap<String, String>, Option<u32>) {
    if decision.is_some_and(|d| d.force_cpu) {
        resolve_parakeet_backend(config_device, None)
    } else {
        resolve_parakeet_backend(config_device, selected_gpu)
    }
}

pub fn parakeet_physical_thread_count() -> u32 {
    if cfg!(target_os = "linux")
        && let Ok(cpuinfo) = fs::read_to_string("/proc/cpuinfo")
        && let Some(count) = physical_core_count_from_cpuinfo(&cpuinfo)
    {
        return count;
    }
    u32::try_from(
        std::thread::available_parallelism()
            .map(std::num::NonZeroUsize::get)
            .unwrap_or(1),
    )
    .unwrap_or(u32::MAX)
    .max(1)
}

fn physical_core_count_from_cpuinfo(cpuinfo: &str) -> Option<u32> {
    let mut pairs = BTreeSet::new();
    for stanza in cpuinfo.split("\n\n") {
        let mut physical_id = None;
        let mut core_id = None;
        for line in stanza.lines() {
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            match key.trim() {
                "physical id" => physical_id = Some(value.trim()),
                "core id" => core_id = Some(value.trim()),
                _ => {}
            }
        }
        if let (Some(physical_id), Some(core_id)) = (physical_id, core_id)
            && !physical_id.is_empty()
            && !core_id.is_empty()
        {
            pairs.insert((physical_id.to_owned(), core_id.to_owned()));
        }
    }
    u32::try_from(pairs.len()).ok().filter(|count| *count > 0)
}

fn observe_parakeet_truth_in(
    shared: &ParakeetRuntimeShared,
    config: &ParakeetTruthConfig,
    follow: Option<&ParakeetFollow>,
    helper_bin_dir: Option<&Path>,
    available: &dyn super::AvailableBytesReader,
) -> ProviderTruthObservation {
    if !parakeet_platform_can_host(&config.platform, &config.machine) {
        return platform_cannot_host_not_desired(&config.platform);
    }
    if !config.journal_path.is_dir() {
        return unavailable_observation("record-unavailable");
    }

    let journal_config = match read_journal_config(&config.journal_path) {
        Ok(read) => read.config.unwrap_or_default(),
        Err(_) => return unavailable_observation("record-unavailable"),
    };
    let transcribe = journal_config
        .get("transcribe")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let configured_backend = match configured_stt_backend(&journal_config) {
        Ok(backend) => backend.map(ToOwned::to_owned),
        Err(_) => return unavailable_observation("truth-observation-failed"),
    };
    let admission_input = ParakeetAdmissionInput {
        platform: config.platform.clone(),
        machine: config.machine.clone(),
        backend: configured_backend,
        local_backend: local_stt_backend(&config.platform, &config.machine).map(ToOwned::to_owned),
        floor_bytes: platform_floor_bytes(&config.platform, &config.machine),
        confidential_lane_active: crate::stt_backend_choice::confidential_speech_configured(
            &journal_config,
        ),
        confidential_audio_enabled: confidential_audio_enabled(&transcribe),
        speech_needs_parakeet: crate::speech_routing::parakeet_needed_on(
            &config.journal_path,
            &config.platform,
            &config.machine,
        ),
    };
    let latch =
        match parakeet_stt_admission_latch(&config.journal_path, &admission_input, available) {
            Ok(latch) => latch,
            Err(RuntimeStoreError::Corrupt) => return corrupt_observation(),
            Err(RuntimeStoreError::Unavailable | RuntimeStoreError::Conflict) => {
                return unavailable_observation("record-unavailable");
            }
        };
    if latch.blocked {
        return admission_blocked_observation(&latch);
    }
    if !latch.desired {
        return admission_not_desired_observation(&latch);
    }

    #[cfg(windows)]
    {
        let _ = (follow, helper_bin_dir);
        observe_windows_parakeet_truth(shared, config, &latch)
    }

    #[cfg(not(windows))]
    {
        let Ok(artifact_key) = pins::parakeet_artifact_key(&config.platform, &config.machine)
        else {
            return platform_cannot_host_not_desired(&config.platform);
        };

        let follow_decision = follow.map(|f| f.observe(&config.journal_path, &artifact_key));
        let attach_pin_follow = |mut obs: ProviderTruthObservation| {
            if let Some(decision) = &follow_decision {
                let follow_str = match decision {
                    super::parakeet_follow::ParakeetFollowDecision::Launch => "launch",
                    super::parakeet_follow::ParakeetFollowDecision::Hold(reason) => reason.as_str(),
                };
                let mut detail_map = obs
                    .detail
                    .and_then(|v| match v {
                        Value::Object(map) => Some(map),
                        _ => None,
                    })
                    .unwrap_or_default();
                detail_map.insert(
                    "pin_follow".to_owned(),
                    Value::String(follow_str.to_owned()),
                );
                obs.detail = Some(Value::Object(detail_map));
            }
            obs
        };

        let Some((fingerprint_json, fingerprint_sha256)) =
            parakeet_target_fingerprint_in(&config.journal_path, &artifact_key, helper_bin_dir)
        else {
            return attach_pin_follow(unavailable_observation("truth-observation-failed"));
        };
        let (config_device, invalid_device) = configured_parakeet_device(&transcribe);
        if let Some(value) = invalid_device {
            eprintln!("{}", invalid_device_warning(&value));
        }
        let override_index = journal_config
            .get("providers")
            .and_then(Value::as_object)
            .and_then(|providers| providers.get("local"))
            .and_then(Value::as_object)
            .and_then(|local| local.get("vulkan_device_index"))
            .and_then(solstone_core_local::vulkan::local_vulkan_device_index);

        let selection = selected_gpu(&config_device, &config.vulkan_devices, override_index);
        let selected_gpu = match selection {
            ParakeetGpuSelection::OverrideUnusable => {
                return attach_pin_follow(ProviderTruthObservation {
                    provider: ProviderName::Parakeet,
                    phase: RuntimePhase::HostBlocked,
                    reason_code: Some(ReasonCode::known("gpu-unavailable")),
                    desired_fingerprint: None,
                    has_plan: false,
                    boot_required: true,
                    detail: None,
                });
            }
            ParakeetGpuSelection::ExplicitCpu => None,
            ParakeetGpuSelection::Selected(dev) => Some(dev),
            ParakeetGpuSelection::AutoWithoutGpu => {
                eprintln!("{}", auto_without_gpu_warning());
                None
            }
        };
        let (decision, placement_decision_json) = if config_device == "auto"
            && let Some(selected_dev) = selected_gpu
        {
            let active_local = solstone_core_local::active_provider_is_local(&journal_config);
            let brain = solstone_core_local::bundled_local_model_holds_gpu(&journal_config);
            let dec = if !brain {
                parakeet_placement_for_devices(
                    &config.vulkan_devices,
                    Some(selected_dev),
                    false,
                    false,
                )
            } else {
                let provisional = parakeet_placement_for_devices(
                    &config.vulkan_devices,
                    Some(selected_dev),
                    false,
                    true,
                );
                if !provisional.force_cpu {
                    provisional
                } else {
                    let probe = if let Some(injected) = &config.nvidia_probe {
                        injected()
                    } else {
                        solstone_core_local::nvidia::probe_nvidia_gpu()
                    };
                    let unified =
                        probe.memory_source() == solstone_core_local::MemorySource::SystemAvailable;
                    parakeet_placement_for_devices(
                        &config.vulkan_devices,
                        Some(selected_dev),
                        unified,
                        true,
                    )
                }
            };

            let decision_json = json!({
                "reason_code": dec.reason_code,
                "vram_mib": dec.vram_mib,
                "required_mib": dec.required_mib,
                "active_provider_local": active_local,
            });
            (Some(dec), Some(decision_json))
        } else {
            (None, None)
        };

        let (mut backend, mut env_updates, mut gpu_index) =
            parakeet_backend_plan(&config_device, selected_gpu, decision.as_ref());
        let mut paths = resolved_parakeet_paths_in(
            &config.journal_path,
            &artifact_key,
            &backend,
            helper_bin_dir,
        );
        if backend == "vulkan" {
            let vulkan_ready = paths.as_ref().is_some_and(|candidate| {
                executable_file_exists(&candidate.binary_path).unwrap_or(false)
                    && regular_file_exists(&candidate.library_path).unwrap_or(false)
                    && cached_vulkan_probe_ok(&candidate.binary_path, &candidate.library_path)
            });
            if !vulkan_ready {
                if override_index.is_some() {
                    return attach_pin_follow(ProviderTruthObservation {
                        provider: ProviderName::Parakeet,
                        phase: RuntimePhase::HostBlocked,
                        reason_code: Some(ReasonCode::known("gpu-unavailable")),
                        desired_fingerprint: None,
                        has_plan: false,
                        boot_required: true,
                        detail: None,
                    });
                }
                // A GPU is present, but the bundled Vulkan library or loader is
                // unavailable. Stay on CPU in `auto` mode without an explicit index.
                let cpu = resolve_parakeet_backend("cpu", None);
                backend = cpu.0;
                env_updates = cpu.1;
                gpu_index = cpu.2;
                paths = resolved_parakeet_paths_in(
                    &config.journal_path,
                    &artifact_key,
                    &backend,
                    helper_bin_dir,
                );
            }
        }
        let Some(paths) = paths else {
            return attach_pin_follow(unavailable_observation("truth-observation-failed"));
        };
        match (
            executable_file_exists(&paths.binary_path),
            regular_file_exists(&paths.library_path),
            regular_file_exists(&paths.model_path),
        ) {
            (Ok(true), Ok(true), Ok(true)) => {}
            (Ok(false), _, _) | (_, Ok(false), _) | (_, _, Ok(false)) => {
                return attach_pin_follow(artifact_missing_observation(
                    &fingerprint_json,
                    &fingerprint_sha256,
                    placement_decision_json.as_ref(),
                ));
            }
            (Err(_), _, _) | (_, Err(_), _) | (_, _, Err(_)) => {
                return attach_pin_follow(unavailable_observation("record-unavailable"));
            }
        }

        let Ok(launch_fingerprint_json) = canonical_json(&CanonicalInput::Json(json!({
            "target_fingerprint_sha256": fingerprint_sha256,
            "binary_backend": backend,
            "gpu_index": gpu_index,
            "launch_env": env_updates,
        }))) else {
            return attach_pin_follow(unavailable_observation("truth-observation-failed"));
        };
        let launch_fingerprint_sha256 =
            solstone_core_brain::fingerprint_sha256(&launch_fingerprint_json);
        let launch = build_parakeet_launch_config(
            backend.clone(),
            env_updates,
            gpu_index,
            paths,
            ParakeetLaunchMetadata {
                journal_path: config.journal_path.clone(),
                threads: parakeet_physical_thread_count(),
                desired_fingerprint_json: launch_fingerprint_json,
                desired_fingerprint_sha256: launch_fingerprint_sha256.clone(),
            },
        );
        shared.record_launch_request(Some(launch_fingerprint_sha256.clone()), launch);
        let Some((after_json, after_sha256)) =
            parakeet_target_fingerprint_in(&config.journal_path, &artifact_key, helper_bin_dir)
        else {
            return attach_pin_follow(unavailable_observation("truth-observation-failed"));
        };
        if after_sha256 != fingerprint_sha256 {
            return attach_pin_follow(ProviderTruthObservation {
                provider: ProviderName::Parakeet,
                phase: RuntimePhase::StateUnavailable,
                reason_code: Some(ReasonCode::known("observation-raced")),
                desired_fingerprint: None,
                has_plan: false,
                boot_required: true,
                detail: Some(json!({"before": fingerprint_sha256, "after": after_sha256})),
            });
        }
        let mut launch_detail = json!({
            "backend": backend,
            "placement": if backend == "vulkan" { "gpu" } else { "cpu" },
            "stt_admission_latch": latch.to_json(),
            "target_fingerprint_json": after_json,
        });
        if let Some(decision_json) = &placement_decision_json {
            launch_detail["placement_decision"] = decision_json.clone();
        }
        attach_pin_follow(ProviderTruthObservation {
            provider: ProviderName::Parakeet,
            phase: RuntimePhase::Starting,
            reason_code: Some(ReasonCode::known("launch-requested")),
            desired_fingerprint: Some(launch_fingerprint_sha256),
            has_plan: true,
            boot_required: true,
            detail: Some(launch_detail),
        })
    }
}

#[cfg(not(windows))]
fn configured_parakeet_device(transcribe: &Map<String, Value>) -> (String, Option<String>) {
    let value = transcribe
        .get("parakeet-cpp")
        .and_then(Value::as_object)
        .and_then(|parakeet| parakeet.get("device"));
    match value {
        None => ("auto".to_owned(), None),
        Some(Value::String(device)) if matches!(device.as_str(), "auto" | "cpu") => {
            (device.clone(), None)
        }
        Some(value) => ("auto".to_owned(), Some(value.to_string())),
    }
}

#[cfg(not(windows))]
fn invalid_device_warning(value: &str) -> String {
    format!(
        "supervisor: WARN: invalid transcribe.parakeet-cpp.device={value}; defaulting to \"auto\""
    )
}

#[cfg(not(windows))]
fn auto_without_gpu_warning() -> &'static str {
    "supervisor: WARN: transcribe.parakeet-cpp.device=\"auto\" has no Vulkan GPU available; falling back to \"cpu\""
}

#[cfg(not(windows))]
#[derive(Debug, PartialEq, Eq)]
enum ParakeetGpuSelection<'a> {
    ExplicitCpu,
    Selected(&'a VulkanDevice),
    AutoWithoutGpu,
    OverrideUnusable,
}

#[cfg(not(windows))]
fn selected_gpu<'a>(
    config_device: &str,
    vulkan_devices: &'a [VulkanDevice],
    override_index: Option<u32>,
) -> ParakeetGpuSelection<'a> {
    if config_device != "auto" {
        return ParakeetGpuSelection::ExplicitCpu;
    }
    match select_device(vulkan_devices, override_index) {
        Some(picked) => {
            let found = vulkan_devices
                .iter()
                .find(|device| device.index == picked.index)
                .expect("select_device picked device from slice");
            ParakeetGpuSelection::Selected(found)
        }
        None => {
            if override_index.is_some() {
                ParakeetGpuSelection::OverrideUnusable
            } else {
                ParakeetGpuSelection::AutoWithoutGpu
            }
        }
    }
}

fn build_parakeet_launch_config(
    binary_backend: String,
    env_updates: BTreeMap<String, String>,
    gpu_index: Option<u32>,
    paths: ResolvedParakeetPaths,
    metadata: ParakeetLaunchMetadata,
) -> ParakeetLaunchConfig {
    let placement = if binary_backend == "vulkan" {
        ParakeetPlacement::Gpu
    } else {
        ParakeetPlacement::Cpu
    };
    ParakeetLaunchConfig {
        binary_backend,
        env_updates,
        gpu_index,
        binary_path: paths.binary_path,
        model_path: paths.model_path,
        package_root: paths.package_root,
        journal_path: metadata.journal_path,
        threads: metadata.threads,
        desired_fingerprint_json: metadata.desired_fingerprint_json,
        desired_fingerprint_sha256: metadata.desired_fingerprint_sha256,
        placement,
    }
}

#[cfg(not(windows))]
fn parakeet_target_fingerprint_in(
    journal_path: &Path,
    artifact_key: &str,
    helper_bin_dir: Option<&Path>,
) -> Option<(String, String)> {
    let bin_dir = pins::parakeet_bundled_bin_dir(helper_bin_dir)?;
    let helper_path = pins::parakeet_bundled_helper_path(&bin_dir);
    let cpu_lib = pins::parakeet_bundled_library_path(&bin_dir, "cpu");
    let vulkan_lib = pins::parakeet_bundled_library_path(&bin_dir, "vulkan");
    let target = json!({
        "provider": "parakeet",
        "runtime": "parakeet.cpp",
        "package_version": env!("CARGO_PKG_VERSION"),
        "artifact_key": artifact_key,
        "helper_path": helper_path.display().to_string(),
        "library_cpu_present": cpu_lib.is_file(),
        "library_vulkan_present": vulkan_lib.is_file(),
        "model_pin": pins::parakeet_model_identity(),
        "cache_root": pins::parakeet_cache_root(journal_path).display().to_string(),
        "launch_env": {PARAKEET_ATT_CONTEXT_ENV: PARAKEET_ATT_CONTEXT},
        "cpu_launch_env": parakeet_cpu_environment(),
    });
    let input_json = canonical_json(&CanonicalInput::Json(target)).ok()?;
    let input_sha256 = fingerprint_sha256(&input_json);
    Some((input_json, input_sha256))
}

#[cfg(all(test, not(windows)))]
fn parakeet_target_fingerprint(
    journal_path: &Path,
    artifact_key: &str,
) -> Option<(String, String)> {
    parakeet_target_fingerprint_in(journal_path, artifact_key, None)
}

#[cfg(not(windows))]
fn path_from_value(paths: &Value, key: &str) -> Option<PathBuf> {
    paths.get(key)?.as_str().map(PathBuf::from)
}

#[cfg(not(windows))]
fn resolved_parakeet_paths_in(
    journal_path: &Path,
    artifact_key: &str,
    backend: &str,
    helper_bin_dir: Option<&Path>,
) -> Option<ResolvedParakeetPaths> {
    let bin_dir = pins::parakeet_bundled_bin_dir(helper_bin_dir)?;
    let paths = pins::parakeet_paths(journal_path, artifact_key);
    Some(ResolvedParakeetPaths {
        binary_path: pins::parakeet_bundled_helper_path(&bin_dir),
        library_path: pins::parakeet_bundled_library_path(&bin_dir, backend),
        model_path: path_from_value(&paths, "model_path")?,
        package_root: None,
    })
}

#[cfg(all(test, not(windows)))]
fn resolved_parakeet_paths(
    journal_path: &Path,
    artifact_key: &str,
    backend: &str,
) -> Option<ResolvedParakeetPaths> {
    resolved_parakeet_paths_in(journal_path, artifact_key, backend, None)
}

#[cfg(not(windows))]
fn file_stamp(path: &Path) -> Option<(u64, u128)> {
    let meta = fs::metadata(path).ok()?;
    let modified = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some((meta.len(), modified))
}

#[cfg(not(windows))]
fn cached_vulkan_probe_ok(helper_path: &Path, library_path: &Path) -> bool {
    use std::sync::{Mutex, OnceLock};

    type CacheKey = (PathBuf, PathBuf, Option<(u64, u128)>, Option<(u64, u128)>);
    static CACHE: OnceLock<Mutex<BTreeMap<CacheKey, bool>>> = OnceLock::new();

    let key = (
        helper_path.to_path_buf(),
        library_path.to_path_buf(),
        file_stamp(helper_path),
        file_stamp(library_path),
    );
    let cache = CACHE.get_or_init(|| Mutex::new(BTreeMap::new()));
    if let Ok(guard) = cache.lock()
        && let Some(&cached) = guard.get(&key)
    {
        return cached;
    }
    let ok = matches!(
        super::readiness::probe_parakeet_cpp_backend(
            helper_path,
            "vulkan",
            super::readiness::PARAKEET_CPP_PROBE_TIMEOUT,
        ),
        super::readiness::ParakeetCppReadiness::Ready
    );
    if let Ok(mut guard) = cache.lock() {
        if guard.len() > 64 {
            guard.clear();
        }
        guard.insert(key, ok);
    }
    ok
}

#[cfg(not(windows))]
fn regular_file_exists(path: &Path) -> Result<bool, std::io::Error> {
    match fs::metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(not(windows))]
fn executable_file_exists(path: &Path) -> Result<bool, std::io::Error> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.is_file() => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                Ok(metadata.permissions().mode() & 0o111 != 0)
            }
            #[cfg(not(unix))]
            {
                Ok(true)
            }
        }
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

#[cfg(windows)]
fn observe_windows_parakeet_truth(
    shared: &ParakeetRuntimeShared,
    config: &ParakeetTruthConfig,
    latch: &super::admission::ParakeetAdmissionLatch,
) -> ProviderTruthObservation {
    let package = match verified_windows_parakeet_package() {
        Ok(package) => package,
        Err(_) => return unavailable_observation("artifact-missing"),
    };
    let paths = ResolvedParakeetPaths {
        binary_path: package.helper,
        model_path: package.model,
        package_root: Some(package.package_root),
    };
    match (
        regular_files_exist(&paths.binary_path, &paths.model_path),
        regular_files_exist(&package.library, &paths.model_path),
    ) {
        (Ok(true), Ok(true)) => {}
        (Ok(false), _) | (_, Ok(false)) => return unavailable_observation("artifact-missing"),
        (Err(_), _) | (_, Err(_)) => return unavailable_observation("record-unavailable"),
    }
    let target = json!({
        "provider": "parakeet",
        "runtime": "parakeet.cpp",
        "artifact_key": windows_artifact_key(
            solstone_core_installed_payload::compiled_windows_architecture()
        ),
        "package_root": paths.package_root.as_ref().map(|path| path.display().to_string()),
        "server": paths.binary_path.display().to_string(),
        "library": package.library.display().to_string(),
        "model": paths.model_path.display().to_string(),
        "launch_env": parakeet_cpu_environment(),
    });
    let Some((fingerprint_json, fingerprint_sha256)) =
        canonical_json(&CanonicalInput::Json(target))
            .ok()
            .map(|json| {
                let sha256 = fingerprint_sha256(&json);
                (json, sha256)
            })
    else {
        return unavailable_observation("truth-observation-failed");
    };
    let (backend, placement) = windows_parakeet_placement();
    let launch = build_parakeet_launch_config(
        backend.to_owned(),
        parakeet_cpu_environment(),
        None,
        paths,
        ParakeetLaunchMetadata {
            journal_path: config.journal_path.clone(),
            threads: parakeet_physical_thread_count(),
            desired_fingerprint_json: fingerprint_json.clone(),
            desired_fingerprint_sha256: fingerprint_sha256.clone(),
        },
    );
    shared.record_launch_request(Some(fingerprint_sha256.clone()), launch);
    ProviderTruthObservation {
        provider: ProviderName::Parakeet,
        phase: RuntimePhase::Starting,
        reason_code: Some(ReasonCode::known("launch-requested")),
        desired_fingerprint: Some(fingerprint_sha256),
        has_plan: true,
        boot_required: true,
        detail: Some(json!({
            "backend": backend,
            "placement": placement,
            "stt_admission_latch": latch.to_json(),
            "target_fingerprint_json": fingerprint_json,
        })),
    }
}

#[cfg(windows)]
fn regular_files_exist(binary_path: &Path, model_path: &Path) -> Result<bool, std::io::Error> {
    for path in [binary_path, model_path] {
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => {}
            Ok(_) => return Ok(false),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        }
    }
    Ok(true)
}

fn platform_floor_bytes(platform: &str, machine: &str) -> Option<u64> {
    stt_host_policy(platform, machine).local_floor_bytes
}

fn local_stt_backend(platform: &str, machine: &str) -> Option<&'static str> {
    stt_host_policy(platform, machine).local_backend
}

fn confidential_audio_enabled(transcribe: &Map<String, Value>) -> bool {
    transcribe
        .get("confidential_audio")
        .is_none_or(|value| value.as_bool().unwrap_or(false))
}

#[cfg(not(windows))]
fn artifact_missing_observation(
    fingerprint_json: &str,
    fingerprint_sha256: &str,
    placement_decision: Option<&Value>,
) -> ProviderTruthObservation {
    let mut detail_map = Map::from_iter([(
        "target_fingerprint_json".to_owned(),
        Value::String(fingerprint_json.to_owned()),
    )]);
    if let Some(decision) = placement_decision {
        detail_map.insert("placement_decision".to_owned(), decision.clone());
    }
    ProviderTruthObservation {
        provider: ProviderName::Parakeet,
        phase: RuntimePhase::ArtifactNotReady,
        reason_code: Some(ReasonCode::known("artifact-missing")),
        desired_fingerprint: Some(fingerprint_sha256.to_owned()),
        has_plan: false,
        boot_required: true,
        detail: Some(Value::Object(detail_map)),
    }
}

fn corrupt_observation() -> ProviderTruthObservation {
    ProviderTruthObservation {
        provider: ProviderName::Parakeet,
        phase: RuntimePhase::StateCorrupt,
        reason_code: Some(ReasonCode::known("record-malformed")),
        desired_fingerprint: None,
        has_plan: false,
        boot_required: true,
        detail: None,
    }
}

fn unavailable_observation(reason_code: &'static str) -> ProviderTruthObservation {
    ProviderTruthObservation {
        provider: ProviderName::Parakeet,
        phase: RuntimePhase::StateUnavailable,
        reason_code: Some(ReasonCode::known(reason_code)),
        desired_fingerprint: None,
        has_plan: false,
        boot_required: true,
        detail: None,
    }
}

#[cfg(test)]
mod windows_stt_selection_tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn admission_host_facts_do_not_enable_cpp_hosting_on_coreml_macs() {
        for (os, arch, floor) in [
            ("macos", "aarch64", Some(0)),
            ("darwin", "arm64", Some(0)),
            ("linux", "amd64", Some(4 * GIB)),
            ("linux", "arm64", Some(4 * GIB)),
            ("windows", "x86_64", Some(4 * GIB)),
            ("windows", "aarch64", Some(4 * GIB)),
            ("windows", "armv7l", None),
            ("windows", "arm64ec", None),
            ("darwin", "x86_64", None),
            ("linux", "armv7l", None),
            ("unknown", "x86_64", None),
        ] {
            assert_eq!(platform_floor_bytes(os, arch), floor, "{os}/{arch}");
            assert_eq!(local_stt_backend(os, arch), floor.map(|_| "parakeet"));
            if floor == Some(0) || floor.is_none() {
                assert!(!parakeet_platform_can_host(os, arch), "{os}/{arch}");
            } else {
                assert!(parakeet_platform_can_host(os, arch), "{os}/{arch}");
            }
        }
    }

    #[test]
    fn windows_default_latch_uses_cpu_floor_and_preserves_memory_refusal() {
        for arch in ["x86_64", "aarch64"] {
            let input = ParakeetAdmissionInput {
                platform: "windows".to_owned(),
                machine: arch.to_owned(),
                backend: None,
                local_backend: local_stt_backend("windows", arch).map(ToOwned::to_owned),
                floor_bytes: platform_floor_bytes("windows", arch),
                confidential_lane_active: false,
                confidential_audio_enabled: false,
                speech_needs_parakeet: true,
            };
            assert_eq!(input.local_backend.as_deref(), Some("parakeet"));
            assert_eq!(input.floor_bytes, Some(4 * GIB));
            for (available, desired, blocked) in [
                (Some(4 * GIB), true, false),
                (Some(4 * GIB - 1), false, true),
                (Some(0), false, true),
                (None, false, true),
            ] {
                let journal = tempfile::tempdir().unwrap();
                let latch =
                    parakeet_stt_admission_latch(journal.path(), &input, &|| available).unwrap();
                assert_eq!((latch.desired, latch.blocked), (desired, blocked));
            }
            for backend in ["parakeet", "parakeet-cpp"] {
                let journal = tempfile::tempdir().unwrap();
                let mut explicit = input.clone();
                explicit.backend = Some(backend.to_owned());
                let latch = parakeet_stt_admission_latch(journal.path(), &explicit, &|| {
                    panic!("explicit backend must preserve the existing memory-read bypass")
                })
                .unwrap();
                assert!(latch.desired);
                assert!(!latch.blocked);
            }
        }
    }
    #[test]
    fn windows_artifact_key_matches_target_architecture() {
        use solstone_core_installed_payload::WindowsArchitecture;
        assert_eq!(
            windows_artifact_key(WindowsArchitecture::X86_64),
            "x86_64-pc-windows-msvc"
        );
        assert_eq!(
            windows_artifact_key(WindowsArchitecture::Aarch64),
            "aarch64-pc-windows-msvc"
        );
    }
}

#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
fn test_bundled_bin_dir(journal: &Path) -> PathBuf {
    journal.join(".test-install").join("bin")
}

#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
fn stage_bundled_helper_with_script(
    journal: &Path,
    write_cpu: bool,
    write_vulkan: bool,
    script: &str,
) -> PathBuf {
    let bin_dir = test_bundled_bin_dir(journal);
    let root = bin_dir.parent().unwrap();
    std::fs::create_dir_all(&bin_dir).unwrap();
    let helper = bin_dir.join(pins::PARAKEET_SERVE_HELPER_NAME);
    std::fs::write(&helper, script).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&helper, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    if write_cpu {
        let cpu_lib = root
            .join("lib")
            .join(pins::PARAKEET_LIB_DIR_NAME)
            .join("cpu")
            .join(if cfg!(target_os = "macos") {
                "libparakeet.dylib"
            } else {
                "libparakeet.so"
            });
        std::fs::create_dir_all(cpu_lib.parent().unwrap()).unwrap();
        std::fs::write(&cpu_lib, b"cpu lib fixture").unwrap();
    }
    if write_vulkan {
        let vk_lib = root
            .join("lib")
            .join(pins::PARAKEET_LIB_DIR_NAME)
            .join("vulkan")
            .join(if cfg!(target_os = "macos") {
                "libparakeet.dylib"
            } else {
                "libparakeet.so"
            });
        std::fs::create_dir_all(vk_lib.parent().unwrap()).unwrap();
        std::fs::write(&vk_lib, b"vulkan lib fixture").unwrap();
    }
    bin_dir
}

#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
fn stage_bundled_helper(journal: &Path, write_cpu: bool, write_vulkan: bool) -> PathBuf {
    stage_bundled_helper_with_script(
        journal,
        write_cpu,
        write_vulkan,
        "#!/bin/sh\nprintf '%s\\n' '{\"ok\":true,\"abi_version\":10,\"lib_version\":\"0.6.1\",\"backend\":\"vulkan\"}'\n",
    )
}

#[cfg(all(test, not(windows)))]
#[allow(dead_code)]
fn observe_parakeet_truth(
    shared: &ParakeetRuntimeShared,
    config: &ParakeetTruthConfig,
    follow: Option<&ParakeetFollow>,
) -> ProviderTruthObservation {
    let candidate = test_bundled_bin_dir(&config.journal_path);
    let override_dir = candidate.is_dir().then_some(candidate.as_path());
    observe_parakeet_truth_in(
        shared,
        config,
        follow,
        override_dir,
        &crate::memory_admission::available_physical_bytes,
    )
}

#[cfg(all(test, not(windows)))]
mod tests {
    use super::*;

    fn gpu(index: u32) -> VulkanDevice {
        VulkanDevice {
            index,
            name: "fixture".to_owned(),
            device_type: None,
            vram_mib: 8_000,
        }
    }

    #[test]
    fn cpu_backend_ignores_an_injected_gpu() {
        let (backend, env, index) = resolve_parakeet_backend("cpu", Some(&gpu(2)));
        assert_eq!(backend, "cpu");
        assert_eq!(
            env,
            BTreeMap::from([
                ("PARAKEET_ATT_CONTEXT".to_owned(), "128".to_owned()),
                ("PARAKEET_DEVICE".to_owned(), "cpu".to_owned()),
                ("PARAKEET_SUBSAMPLING_TILE".to_owned(), "256".to_owned()),
            ])
        );
        assert_eq!(index, None);
    }

    #[test]
    fn auto_backend_uses_an_injected_gpu() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4090".into(),
            device_type: Some(2),
            vram_mib: 24576,
        };
        let devices = vec![dev.clone()];
        let keep = parakeet_placement_for_devices(&devices, Some(&dev), false, true);
        let (backend, env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&keep));
        assert_eq!(backend, "vulkan");
        assert_eq!(
            env,
            BTreeMap::from([
                (
                    PARAKEET_ATT_CONTEXT_ENV.to_owned(),
                    PARAKEET_ATT_CONTEXT.to_owned(),
                ),
                ("GGML_VK_VISIBLE_DEVICES".to_owned(), "2".to_owned()),
            ])
        );
        assert_eq!(index, Some(2));
    }

    #[test]
    fn backend_plan_forces_cpu_when_decision_requires_cpu() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        let devices = vec![dev.clone()];
        let force = parakeet_placement_for_devices(&devices, Some(&dev), false, true);
        assert!(force.force_cpu);
        let (backend, env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&force));
        assert_eq!(backend, "cpu");
        assert_eq!(env, parakeet_cpu_environment());
        assert_eq!(index, None);
    }

    #[test]
    fn backend_plan_keeps_gpu_on_capable_tier() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4090".into(),
            device_type: Some(2),
            vram_mib: 24576,
        };
        let devices = vec![dev.clone()];
        let keep = parakeet_placement_for_devices(&devices, Some(&dev), false, true);
        assert!(!keep.force_cpu);
        let (backend, env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&keep));
        assert_eq!(backend, "vulkan");
        assert_eq!(
            env,
            BTreeMap::from([
                (
                    PARAKEET_ATT_CONTEXT_ENV.to_owned(),
                    PARAKEET_ATT_CONTEXT.to_owned(),
                ),
                ("GGML_VK_VISIBLE_DEVICES".to_owned(), "2".to_owned()),
            ])
        );
        assert_eq!(index, Some(2));
    }

    #[test]
    fn backend_plan_keeps_gpu_when_brain_inactive() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        let devices = vec![dev.clone()];
        let keep = parakeet_placement_for_devices(&devices, Some(&dev), false, false);
        assert!(!keep.force_cpu);
        let (backend, _env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&keep));
        assert_eq!(backend, "vulkan");
        assert_eq!(index, Some(2));
    }

    #[test]
    fn backend_plan_explicit_cpu_ignores_gpu_with_no_decision() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        let (backend, env, index) = parakeet_backend_plan("cpu", Some(&dev), None);
        assert_eq!(backend, "cpu");
        assert_eq!(env, parakeet_cpu_environment());
        assert_eq!(index, None);
    }

    #[test]
    fn backend_plan_keeps_gpu_on_unified_memory() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 8192,
        };
        let devices = vec![dev.clone()];
        let keep = parakeet_placement_for_devices(&devices, Some(&dev), true, true);
        assert!(!keep.force_cpu);
        let (backend, _env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&keep));
        assert_eq!(backend, "vulkan");
        assert_eq!(index, Some(2));
    }

    #[test]
    fn backend_plan_keeps_gpu_on_zero_vram() {
        let dev = VulkanDevice {
            index: 2,
            name: "RTX 4070".into(),
            device_type: Some(2),
            vram_mib: 0,
        };
        let devices = vec![dev.clone()];
        let keep = parakeet_placement_for_devices(&devices, Some(&dev), false, true);
        assert!(!keep.force_cpu);
        assert_eq!(keep.reason_code, "vram_unknown");
        let (backend, _env, index) = parakeet_backend_plan("auto", Some(&dev), Some(&keep));
        assert_eq!(backend, "vulkan");
        assert_eq!(index, Some(2));
    }

    #[test]
    fn auto_backend_without_an_injected_gpu_uses_cpu() {
        let (backend, env, index) = resolve_parakeet_backend("auto", None);
        assert_eq!(backend, "cpu");
        assert_eq!(
            env,
            BTreeMap::from([
                ("PARAKEET_ATT_CONTEXT".to_owned(), "128".to_owned()),
                ("PARAKEET_DEVICE".to_owned(), "cpu".to_owned()),
                ("PARAKEET_SUBSAMPLING_TILE".to_owned(), "256".to_owned()),
            ])
        );
        assert_eq!(index, None);
    }

    #[test]
    fn target_fingerprint_carries_the_forced_attention_context() {
        let (fingerprint_json, _) =
            parakeet_target_fingerprint(Path::new("/fixture-journal"), "x86_64-unknown-linux-gnu")
                .expect("fingerprint");
        let fingerprint: Value = serde_json::from_str(&fingerprint_json).expect("json");
        assert_eq!(
            fingerprint["package_version"].as_str(),
            Some(env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(fingerprint["cpu_launch_env"]["PARAKEET_DEVICE"], "cpu");
        assert_eq!(
            fingerprint["launch_env"][PARAKEET_ATT_CONTEXT_ENV].as_str(),
            Some(PARAKEET_ATT_CONTEXT)
        );
        assert_eq!(
            fingerprint["cpu_launch_env"]["PARAKEET_SUBSAMPLING_TILE"],
            "256"
        );
        assert!(
            fingerprint["launch_env"]
                .get("PARAKEET_SUBSAMPLING_TILE")
                .is_none()
        );
    }

    #[test]
    fn invalid_device_is_normalized_and_marked_for_warning() {
        let config = Map::from_iter([("parakeet-cpp".to_owned(), json!({"device": "bogus"}))]);
        let (device, warning_value) = configured_parakeet_device(&config);
        assert_eq!(device, "auto");
        assert_eq!(warning_value.as_deref(), Some("\"bogus\""));
        assert_eq!(
            invalid_device_warning(warning_value.as_deref().expect("warning value")),
            "supervisor: WARN: invalid transcribe.parakeet-cpp.device=\"bogus\"; defaulting to \"auto\""
        );
    }

    #[test]
    fn auto_without_gpu_is_marked_for_warning() {
        assert_eq!(
            selected_gpu("auto", &[], None),
            ParakeetGpuSelection::AutoWithoutGpu
        );
        assert_eq!(
            auto_without_gpu_warning(),
            "supervisor: WARN: transcribe.parakeet-cpp.device=\"auto\" has no Vulkan GPU available; falling back to \"cpu\""
        );
    }

    #[test]
    fn selected_gpu_prefers_hardware_over_software() {
        let devices = [
            VulkanDevice {
                index: 0,
                name: "llvmpipe (LLVM 19.1.7, 256 bits)".to_owned(),
                device_type: Some(4),
                vram_mib: 31_752,
            },
            VulkanDevice {
                index: 1,
                name: "Intel(R) Graphics (RKL GT1)".to_owned(),
                device_type: Some(1),
                vram_mib: 15_876,
            },
        ];
        assert_eq!(
            selected_gpu("auto", &devices, None),
            ParakeetGpuSelection::Selected(&devices[1])
        );
        assert_eq!(
            selected_gpu("cpu", &devices, Some(99)),
            ParakeetGpuSelection::ExplicitCpu
        );
        assert_eq!(
            selected_gpu("auto", &devices, Some(99)),
            ParakeetGpuSelection::OverrideUnusable
        );
        assert_eq!(
            selected_gpu("auto", &devices, Some(0)),
            ParakeetGpuSelection::OverrideUnusable
        );
    }

    #[test]
    fn physical_core_parser_distinguishes_sockets() {
        let cpuinfo = "physical id : 0\ncore id : 0\n\nphysical id : 0\ncore id : 1\n\nphysical id : 1\ncore id : 0\n";
        assert_eq!(physical_core_count_from_cpuinfo(cpuinfo), Some(3));
    }

    #[test]
    fn physical_core_parser_deduplicates_logical_processors_on_one_socket() {
        let cpuinfo = "physical id : 0\ncore id : 0\n\nphysical id : 0\ncore id : 0\n\nphysical id : 0\ncore id : 1\n";
        assert_eq!(physical_core_count_from_cpuinfo(cpuinfo), Some(2));
    }

    #[test]
    fn physical_core_parser_rejects_incomplete_input() {
        assert_eq!(physical_core_count_from_cpuinfo("processor : 0\n"), None);
    }

    #[test]
    fn plan_builder_maps_vulkan_backend_to_gpu_placement_and_cpu_to_cpu_placement() {
        let journal = PathBuf::from("/fixture-journal");
        let vulkan_paths = resolved_parakeet_paths(&journal, "x86_64-unknown-linux-gnu", "vulkan")
            .expect("pinned vulkan paths");
        let vulkan_launch = build_parakeet_launch_config(
            "vulkan".to_owned(),
            BTreeMap::from([("GGML_VK_VISIBLE_DEVICES".to_owned(), "0".to_owned())]),
            Some(0),
            vulkan_paths,
            ParakeetLaunchMetadata {
                journal_path: journal.clone(),
                threads: 8,
                desired_fingerprint_json: "{}".to_owned(),
                desired_fingerprint_sha256: "fingerprint".to_owned(),
            },
        );
        assert_eq!(vulkan_launch.placement, ParakeetPlacement::Gpu);

        let cpu_paths = resolved_parakeet_paths(&journal, "x86_64-unknown-linux-gnu", "cpu")
            .expect("pinned cpu paths");
        let cpu_launch = build_parakeet_launch_config(
            "cpu".to_owned(),
            BTreeMap::new(),
            None,
            cpu_paths,
            ParakeetLaunchMetadata {
                journal_path: journal.clone(),
                threads: 8,
                desired_fingerprint_json: "{}".to_owned(),
                desired_fingerprint_sha256: "fingerprint".to_owned(),
            },
        );
        assert_eq!(cpu_launch.placement, ParakeetPlacement::Cpu);
    }

    #[test]
    fn dispatch_truth_re_fires_and_records_two_independent_results() {
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: PathBuf::from("/nonexistent-journal-for-unhosted-platform-test"),
                platform: "plan9".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        );
        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        let fence_of = |attempt: u32| ProviderFence {
            incarnation: "incarnation".to_owned(),
            generation: 4,
            fingerprint: None,
            attempt,
        };

        // Two independent dispatch cycles on the same real (non-fixture) seam,
        // matching how the reconciler re-fires truth observation on its
        // cadence. An unhosted platform short-circuits to a fast, host-independent
        // result so this test does not depend on real host state.
        let first_fence = fence_of(0);
        seam.dispatch_truth(&state, &first_fence);
        let first = shared.results().wait_for_truth(&first_fence);
        assert_eq!(first.phase, RuntimePhase::NotDesired);
        assert_eq!(
            first.reason_code.as_ref().map(ReasonCode::as_str),
            Some("provider-not-needed")
        );

        let second_fence = fence_of(1);
        seam.dispatch_truth(&state, &second_fence);
        let second = shared.results().wait_for_truth(&second_fence);
        assert_eq!(second.phase, RuntimePhase::NotDesired);
        assert_eq!(
            second.reason_code.as_ref().map(ReasonCode::as_str),
            Some("provider-not-needed")
        );

        // Each cycle's result was recorded and retrieved independently under
        // its own fence -- proving the seam and its shared result channel
        // support re-firing, not a single one-shot dispatch.
        assert!(shared.results().is_empty());
    }

    #[test]
    fn plan_builder_uses_injected_threads_and_pinned_paths() {
        let journal = PathBuf::from("/fixture-journal");
        let paths = resolved_parakeet_paths(&journal, "x86_64-unknown-linux-gnu", "cpu")
            .expect("pinned paths");
        let binary_path = paths.binary_path.clone();
        let model_path = paths.model_path.clone();
        let launch = build_parakeet_launch_config(
            "cpu".to_owned(),
            BTreeMap::new(),
            None,
            paths,
            ParakeetLaunchMetadata {
                journal_path: PathBuf::from("/fixture-journal"),
                threads: 37,
                desired_fingerprint_json: "{}".to_owned(),
                desired_fingerprint_sha256: "fingerprint".to_owned(),
            },
        );
        assert_eq!(launch.threads, 37);
        assert_eq!(launch.binary_path, binary_path);
        assert_eq!(launch.model_path, model_path);
        assert_eq!(
            launch.binary_path.file_name().and_then(|n| n.to_str()),
            Some(pins::PARAKEET_SERVE_HELPER_NAME)
        );
        assert!(launch.binary_path.is_absolute());
        assert!(
            launch
                .model_path
                .starts_with(journal.join("cache/providers/parakeet"))
        );
        assert_ne!(launch.binary_path, PathBuf::from("parakeet-server"));
        assert_ne!(launch.model_path, PathBuf::from("parakeet"));
    }

    #[test]
    fn windows_parakeet_skips_vulkan_observation_and_forces_cpu_placement() {
        let mut vulkan_called = 0;
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let seam =
            ParakeetTruthSeam::new_with(shared, "/fixture-journal", "windows", "x86_64", || {
                vulkan_called += 1;
                crate::vulkan_observe::VulkanObservation {
                    devices: Vec::new(),
                    succeeded: true,
                }
            });
        assert_eq!(vulkan_called, 0);
        assert!(seam.config.vulkan_devices.is_empty());
        assert_eq!(windows_parakeet_placement(), ("cpu", "cpu"));
    }

    #[test]
    #[cfg(all(test, feature = "full-tests"))]
    fn routine_parakeet_truth_observes_configured_gpu_override() {
        let temp = tempfile::tempdir().unwrap();
        let journal = temp.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();

        let discrete = VulkanDevice {
            index: 1,
            name: "RTX 4090".into(),
            device_type: Some(2),
            vram_mib: 24576,
        };
        let software = VulkanDevice {
            index: 0,
            name: "llvmpipe".into(),
            device_type: Some(4),
            vram_mib: 1024,
        };

        // 1. device: "auto", vulkan_device_index: 99, discrete in vulkan_devices
        // -> HostBlocked / gpu-unavailable / has_plan: false / no launch request
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"language": "sv", "backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "local"}, "local": {"vulkan_device_index": 99}}}"#,
        )
        .unwrap();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete.clone()],
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::HostBlocked);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("gpu-unavailable")
        );
        assert!(!obs.has_plan);
        assert!(
            shared
                .launch_request_for(&obs.desired_fingerprint)
                .is_none()
        );

        // 2. device: "auto", override index of an llvmpipe device while another device is discrete hardware
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"language": "sv", "backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "local"}, "local": {"vulkan_device_index": 0}}}"#,
        )
        .unwrap();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![software.clone(), discrete.clone()],
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::HostBlocked);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("gpu-unavailable")
        );
        assert!(!obs.has_plan);
        assert!(
            shared
                .launch_request_for(&obs.desired_fingerprint)
                .is_none()
        );

        // 3. device: "cpu" plus vulkan_device_index: 99 and a discrete device
        // Explicit CPU ignores override; with no CPU binary this is artifact-missing (not gpu-unavailable)
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"language": "sv", "backend": "parakeet", "parakeet-cpp": {"device": "cpu"}}, "providers": {"active": {"provider": "local"}, "local": {"vulkan_device_index": 99}}}"#,
        )
        .unwrap();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete.clone()],
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );

        // 4. device: "auto", no override, only llvmpipe
        // Fallback to CPU ran, missing CPU binary is artifact-missing (not gpu-unavailable)
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"language": "sv", "backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "local"}}}"#,
        )
        .unwrap();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![software],
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
    }
}

#[cfg(all(test, feature = "full-tests", not(windows)))]
mod composition_tests {
    use super::*;
    use solstone_core_local::install::manifest::{
        artifact_manifest_path, build_manifest, write_manifest,
    };
    use std::sync::atomic::{AtomicU32, Ordering};

    /// A journal in a language only Parakeet hears.
    fn setup_journal_with_config(device_auto: bool) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        let config_dir = dir.path().join("config");
        std::fs::create_dir_all(&config_dir).expect("create config dir");
        let config_val = if device_auto {
            json!({
                "transcribe": {
                    "language": "sv",
                    "backend": "parakeet",
                    "parakeet-cpp": {
                        "device": "auto"
                    }
                }
            })
        } else {
            json!({
                "transcribe": {
                    "language": "sv",
                    "backend": "parakeet"
                }
            })
        };
        std::fs::write(
            config_dir.join("journal.json"),
            serde_json::to_vec(&config_val).expect("serialize config"),
        )
        .expect("write journal.json");
        dir
    }

    fn write_manifest_and_member(
        manifest_dir: &Path,
        unit: &str,
        pin_identity: Value,
        member_name: &str,
        content: &[u8],
    ) {
        std::fs::create_dir_all(manifest_dir).expect("manifest dir");
        let member_file = manifest_dir.join(member_name);
        std::fs::write(&member_file, content).expect("write member");

        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(content);
        let sha256_hex = format!("{:02x}", hasher.finalize());

        let inventory = vec![json!({
            "relative_path": member_name,
            "role": "binary",
            "size": content.len() as u64,
            "sha256": sha256_hex,
        })];

        let manifest_val = build_manifest(
            "parakeet",
            unit,
            "test-fingerprint",
            json!({"pin_identity": pin_identity}),
            inventory,
            None,
            None,
        )
        .expect("build manifest");

        write_manifest(&artifact_manifest_path(manifest_dir), &manifest_val)
            .expect("write manifest");
    }

    fn write_old_revision_opt_in(journal: &Path) {
        let (repo, ..) = pins::PARAKEET_MODEL;
        let old_rev_dir = pins::parakeet_cache_root(journal)
            .join("models")
            .join(repo.replace('/', "__"))
            .join("old-revision-not-current");
        std::fs::create_dir_all(&old_rev_dir).expect("create old rev dir");
        let manifest_path = artifact_manifest_path(&old_rev_dir);
        std::fs::write(
            manifest_path,
            json!({
                "schema_version": 1,
                "provider": "parakeet",
                "unit": "parakeet-model",
                "inventory": []
            })
            .to_string(),
        )
        .expect("write opt-in manifest");
    }

    #[test]
    fn case_a_opt_in_only_repeated_dispatch_single_launch_then_backoff() {
        let dir = setup_journal_with_config(false);
        let journal = dir.path();
        write_old_revision_opt_in(journal);

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let called = Arc::new(AtomicU32::new(0));
        let called_clone = called.clone();

        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            called_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        let fence1 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam.dispatch_truth(&state, &fence1);
        let obs1 = shared.results().wait_for_truth(&fence1);
        assert_eq!(called.load(Ordering::SeqCst), 1);
        assert_eq!(obs1.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs1.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        assert_eq!(
            obs1.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("launch")
        );

        let fence2 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 2,
        };
        seam.dispatch_truth(&state, &fence2);
        let obs2 = shared.results().wait_for_truth(&fence2);
        assert_eq!(obs2.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs2.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        assert_eq!(
            obs2.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("backoff")
        );
        assert_eq!(called.load(Ordering::SeqCst), 1);
    }

    /// This asks as a Linux computer, and a Mac is never offered the pack English uses there.
    #[cfg(not(target_os = "macos"))]
    #[test]
    fn parakeet_is_fetched_once_the_language_needs_it_and_not_before() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let speak = |language: &str| {
            let config = json!({"transcribe": {
                "backend": "parakeet",
                "language": language,
                "language_check": {"version": 1, "found": null}
            }});
            std::fs::write(journal.join("config/journal.json"), config.to_string()).unwrap();
        };
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let called = Arc::new(AtomicU32::new(0));
        let counted = called.clone();
        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));
        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        for (attempt, (language, phase, installs)) in (1..).zip([
            ("en-US", RuntimePhase::NotDesired, 0),
            ("de", RuntimePhase::NotDesired, 0),
            ("sv", RuntimePhase::ArtifactNotReady, 1),
        ]) {
            speak(language);
            let fence = ProviderFence {
                incarnation: "inc".to_owned(),
                generation: 1,
                fingerprint: None,
                attempt,
            };
            seam.dispatch_truth(&state, &fence);
            let observed = shared.results().wait_for_truth(&fence);
            assert_eq!(observed.phase, phase, "{language}");
            assert_eq!(called.load(Ordering::SeqCst), installs, "{language}");
        }
    }

    #[test]
    fn case_b_runtime_ready_model_absent_then_present() {
        let dir = setup_journal_with_config(false);
        let journal = dir.path();
        write_old_revision_opt_in(journal);

        let bin_dir = stage_bundled_helper(journal, true, true);
        let key = "x86_64-unknown-linux-gnu";
        let paths = pins::parakeet_paths(journal, key);
        let model_path = PathBuf::from(paths["model_path"].as_str().unwrap());

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let called = Arc::new(AtomicU32::new(0));
        let called_clone = called.clone();

        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_helper_bin_dir(bin_dir)
        .with_installer(Arc::new(move |_| {
            called_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        let fence1 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam.dispatch_truth(&state, &fence1);
        let obs1 = shared.results().wait_for_truth(&fence1);
        assert_eq!(obs1.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs1.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        assert_eq!(
            obs1.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("launch")
        );
        assert_eq!(called.load(Ordering::SeqCst), 1);

        // Write only model file at model_path (no current model manifest)
        std::fs::create_dir_all(model_path.parent().unwrap()).expect("create model dir");
        std::fs::write(&model_path, b"model file bytes").expect("write model file");

        let fence2 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 2,
        };
        seam.dispatch_truth(&state, &fence2);
        let obs2 = shared.results().wait_for_truth(&fence2);
        assert_eq!(obs2.phase, RuntimePhase::Starting);
        assert_eq!(
            obs2.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        assert!(obs2.has_plan);
        assert_eq!(
            obs2.detail
                .as_ref()
                .and_then(|d| d.get("placement"))
                .and_then(Value::as_str),
            Some("cpu")
        );
        assert_eq!(
            obs2.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("backoff")
        );
        assert_eq!(called.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn case_c_cpu_and_model_ready_vulkan_absent_device_auto() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        write_old_revision_opt_in(journal);

        let bin_dir = stage_bundled_helper(journal, true, false);
        let (repo, filename, revision, ..) = pins::PARAKEET_MODEL;

        let model_dir = pins::parakeet_cache_root(journal)
            .join("models")
            .join(repo.replace('/', "__"))
            .join(revision);
        write_manifest_and_member(
            &model_dir,
            "parakeet-model",
            pins::parakeet_model_identity(),
            filename,
            b"model bytes",
        );

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let called = Arc::new(AtomicU32::new(0));
        let called_clone = called.clone();

        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_helper_bin_dir(bin_dir)
        .with_installer(Arc::new(move |_| {
            called_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        let fence = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam.dispatch_truth(&state, &fence);
        let obs = shared.results().wait_for_truth(&fence);

        assert_eq!(obs.phase, RuntimePhase::Starting);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        assert_eq!(
            obs.detail
                .as_ref()
                .and_then(|d| d.get("placement"))
                .and_then(Value::as_str),
            Some("cpu")
        );
        assert!(obs.has_plan);
        assert_eq!(
            obs.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("ready")
        );
        assert_eq!(called.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn case_d_malformed_and_size_mismatched_manifests() {
        let key = "x86_64-unknown-linux-gnu";
        let (_, model_filename, ..) = pins::PARAKEET_MODEL;

        // Subcase 1: model manifest is "{"
        let dir1 = setup_journal_with_config(false);
        let j1 = dir1.path();
        write_old_revision_opt_in(j1);
        let paths1 = pins::parakeet_paths(j1, key);
        let model_path1 = PathBuf::from(paths1["model_path"].as_str().unwrap());
        let manifest_dir1 = model_path1.parent().unwrap();
        std::fs::create_dir_all(manifest_dir1).expect("create dir");
        std::fs::write(artifact_manifest_path(manifest_dir1), b"{").expect("write malformed");

        let shared1 = Arc::new(ParakeetRuntimeShared::default());
        let called1 = Arc::new(AtomicU32::new(0));
        let called1_clone = called1.clone();
        let mut seam1 = ParakeetTruthSeam::with_config(
            shared1.clone(),
            ParakeetTruthConfig {
                journal_path: j1.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            called1_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let state = ProviderRuntimeState::new(ProviderName::Parakeet);
        let fence1 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam1.dispatch_truth(&state, &fence1);
        let obs1 = shared1.results().wait_for_truth(&fence1);
        assert_eq!(obs1.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs1.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        assert_eq!(
            obs1.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("manifest_malformed")
        );
        assert_eq!(called1.load(Ordering::SeqCst), 0);
        assert!(!j1.join("health/providers/parakeet.json").exists());
        assert!(!j1.join("health/providers/parakeet.lease").exists());

        // Subcase 2: model size mismatch
        let dir2 = setup_journal_with_config(false);
        let j2 = dir2.path();
        write_old_revision_opt_in(j2);
        let paths2 = pins::parakeet_paths(j2, key);
        let model_path2 = PathBuf::from(paths2["model_path"].as_str().unwrap());
        let manifest_dir2 = model_path2.parent().unwrap();
        std::fs::create_dir_all(manifest_dir2).expect("create dir");
        std::fs::write(manifest_dir2.join(model_filename), b"actual bytes 12")
            .expect("write model");

        let inventory = vec![json!({
            "relative_path": model_filename,
            "role": "model",
            "size": 99999u64, // mismatched size
            "sha256": "fakehash",
        })];
        let manifest_val2 = build_manifest(
            "parakeet",
            "parakeet-model",
            "test-fingerprint",
            json!({"pin_identity": pins::parakeet_model_identity()}),
            inventory,
            None,
            None,
        )
        .expect("build manifest");
        write_manifest(&artifact_manifest_path(manifest_dir2), &manifest_val2)
            .expect("write manifest");

        let shared2 = Arc::new(ParakeetRuntimeShared::default());
        let called2 = Arc::new(AtomicU32::new(0));
        let called2_clone = called2.clone();
        let mut seam2 = ParakeetTruthSeam::with_config(
            shared2.clone(),
            ParakeetTruthConfig {
                journal_path: j2.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            called2_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let fence2 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam2.dispatch_truth(&state, &fence2);
        let obs2 = shared2.results().wait_for_truth(&fence2);
        assert_eq!(obs2.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs2.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        assert_eq!(
            obs2.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("inventory_size_mismatch")
        );
        assert_eq!(called2.load(Ordering::SeqCst), 0);
        assert!(!j2.join("health/providers/parakeet.json").exists());
        assert!(!j2.join("health/providers/parakeet.lease").exists());
    }

    #[test]
    fn case_e_never_installed_launches_and_owner_cancelled_holds() {
        let state = ProviderRuntimeState::new(ProviderName::Parakeet);

        // Subcase 1: no model manifest (bin only)
        let dir1 = setup_journal_with_config(false);
        let j1 = dir1.path();
        let bin_dir = pins::parakeet_cache_root(j1).join("bin");
        std::fs::create_dir_all(&bin_dir).expect("create bin dir");
        std::fs::write(bin_dir.join("some_binary"), b"bin only").expect("write file");

        let shared1 = Arc::new(ParakeetRuntimeShared::default());
        let called1 = Arc::new(AtomicU32::new(0));
        let called1_clone = called1.clone();
        let mut seam1 = ParakeetTruthSeam::with_config(
            shared1.clone(),
            ParakeetTruthConfig {
                journal_path: j1.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            called1_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let fence1 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam1.dispatch_truth(&state, &fence1);
        let obs1 = shared1.results().wait_for_truth(&fence1);
        assert_eq!(
            obs1.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("launch")
        );
        assert_eq!(obs1.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(called1.load(Ordering::SeqCst), 1);

        // Subcase 2: old opt-in, missing manifests, failed + install_cancelled status
        let dir2 = setup_journal_with_config(false);
        let j2 = dir2.path();
        write_old_revision_opt_in(j2);

        let status_dir = j2.join("health/providers");
        std::fs::create_dir_all(&status_dir).expect("create status dir");
        let status_content = r#"{"schema_version":1,"provider":"parakeet","revision":1,"install_state":"failed","attempt_id":null,"target_fingerprint_json":null,"target_fingerprint_sha256":null,"started_at":null,"last_transition_at":"2026-09-01T12:00:00Z","last_progress_at":null,"completed_at":"2026-09-01T12:00:00Z","progress_bytes_received":null,"progress_bytes_total":null,"install_error":null,"error_code":"install_cancelled","owner":null}"#;
        std::fs::write(status_dir.join("parakeet.json"), status_content.as_bytes())
            .expect("write status");

        let shared2 = Arc::new(ParakeetRuntimeShared::default());
        let called2 = Arc::new(AtomicU32::new(0));
        let called2_clone = called2.clone();
        let mut seam2 = ParakeetTruthSeam::with_config(
            shared2.clone(),
            ParakeetTruthConfig {
                journal_path: j2.to_path_buf(),
                platform: "linux".to_owned(),
                machine: "x86_64".to_owned(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_installer(Arc::new(move |_| {
            called2_clone.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }));

        let fence2 = ProviderFence {
            incarnation: "inc".to_owned(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        seam2.dispatch_truth(&state, &fence2);
        let obs2 = shared2.results().wait_for_truth(&fence2);
        assert_eq!(
            obs2.detail
                .as_ref()
                .and_then(|d| d.get("pin_follow"))
                .and_then(Value::as_str),
            Some("owner-cancelled")
        );
        assert_eq!(called2.load(Ordering::SeqCst), 0);

        let read_back =
            std::fs::read_to_string(status_dir.join("parakeet.json")).expect("read status");
        assert_eq!(read_back, status_content);
        assert!(!status_dir.join("parakeet.lease").exists());
    }

    fn write_parakeet_model_and_binaries(journal: &Path, write_cpu: bool, write_vulkan: bool) {
        let (repo, filename, revision, ..) = pins::PARAKEET_MODEL;

        let model_dir = pins::parakeet_cache_root(journal)
            .join("models")
            .join(repo.replace('/', "__"))
            .join(revision);
        write_manifest_and_member(
            &model_dir,
            "parakeet-model",
            pins::parakeet_model_identity(),
            filename,
            b"model bytes",
        );

        let _ = stage_bundled_helper(journal, write_cpu, write_vulkan);
    }

    #[test]
    fn explicit_vulkan_device_index_fails_closed_when_vulkan_loader_is_unavailable() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        let (repo, filename, revision, ..) = pins::PARAKEET_MODEL;
        let model_dir = pins::parakeet_cache_root(journal)
            .join("models")
            .join(repo.replace('/', "__"))
            .join(revision);
        write_manifest_and_member(
            &model_dir,
            "parakeet-model",
            pins::parakeet_model_identity(),
            filename,
            b"model bytes",
        );
        let _ = stage_bundled_helper_with_script(
            journal,
            true,
            true,
            "#!/bin/sh\nif [ \"$3\" = \"vulkan\" ]; then printf '%s\\n' '{\"ok\":false,\"error_code\":\"vulkan_loader_unavailable\",\"backend\":\"vulkan\",\"detail\":\"libvulkan.so.1 missing\"}'; exit 69; fi\nprintf '%s\\n' '{\"ok\":true,\"abi_version\":10,\"lib_version\":\"0.6.1\",\"backend\":\"cpu\"}'\n",
        );
        let devices = vec![VulkanDevice {
            index: 0,
            name: "RTX 4090".into(),
            device_type: Some(2),
            vram_mib: 24576,
        }];
        let shared = Arc::new(ParakeetRuntimeShared::default());

        // Explicit vulkan_device_index must fail closed (HostBlocked / gpu-unavailable).
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "google"}, "local": {"vulkan_device_index": 0}}}"#,
        )
        .unwrap();
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: devices.clone(),
            nvidia_probe: None,
        };
        let blocked = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(blocked.phase, RuntimePhase::HostBlocked);
        assert_eq!(
            blocked.reason_code.as_ref().map(ReasonCode::as_str),
            Some("gpu-unavailable")
        );

        // Auto without explicit vulkan_device_index falls back cleanly to cpu.
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "google"}}}"#,
        )
        .unwrap();
        let fallback = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(fallback.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&fallback.desired_fingerprint)
            .expect("cpu fallback launch");
        assert_eq!(launch.binary_backend, "cpu");
        assert_eq!(launch.placement, ParakeetPlacement::Cpu);
    }

    #[test]
    fn parakeet_auto_records_configured_vulkan_device() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "local"}, "local": {"vulkan_device_index": 1}}}"#,
        )
        .unwrap();

        write_parakeet_model_and_binaries(journal, true, true);

        let devices = vec![
            VulkanDevice {
                index: 0,
                name: "RTX 3060".into(),
                device_type: Some(2),
                vram_mib: 12288,
            },
            VulkanDevice {
                index: 1,
                name: "RTX 4090".into(),
                device_type: Some(2),
                vram_mib: 24576,
            },
        ];

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: devices,
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.gpu_index, Some(1));
        assert_eq!(launch.binary_backend, "vulkan");
        assert_eq!(
            launch.env_updates.get("GGML_VK_VISIBLE_DEVICES"),
            Some(&"1".to_string())
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn transcription_moves_to_the_gpu_when_it_opens_and_stays_when_it_closes() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "google"}}}"#,
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);
        let gpu = crate::provider_runtime::gpu_access::TestGpu::closed();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let mut seam = ParakeetTruthSeam::with_config(
            shared.clone(),
            ParakeetTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: "linux".into(),
                machine: "x86_64".into(),
                vulkan_devices: Vec::new(),
                nvidia_probe: None,
            },
        )
        .with_helper_bin_dir(test_bundled_bin_dir(journal));
        seam.gpu_access = gpu.access();
        let mut attempt = 0;
        let mut backend = |phase| {
            attempt += 1;
            let fence = ProviderFence {
                incarnation: "test".to_owned(),
                generation: 0,
                fingerprint: None,
                attempt,
            };
            let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
            state.latest_phase = phase;
            seam.dispatch_truth(&state, &fence);
            let seen = shared.results().wait_for_truth(&fence);
            shared
                .launch_request_for(&seen.desired_fingerprint)
                .expect("launch recorded")
                .binary_backend
        };

        assert_eq!(backend(RuntimePhase::Stopped), "cpu");
        gpu.open();
        assert_eq!(backend(RuntimePhase::Ready), "vulkan");
        gpu.close();
        assert_eq!(backend(RuntimePhase::Ready), "vulkan");
        assert_eq!(backend(RuntimePhase::Stopped), "cpu");
    }

    #[test]
    fn parakeet_explicit_cpu_records_cpu_without_visible_devices() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "cpu"}}, "providers": {"active": {"provider": "local"}, "local": {"vulkan_device_index": 99}}}"#,
        )
        .unwrap();

        write_parakeet_model_and_binaries(journal, true, false);

        let devices = vec![VulkanDevice {
            index: 0,
            name: "RTX 4090".into(),
            device_type: Some(2),
            vram_mib: 24576,
        }];

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: devices,
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.binary_backend, "cpu");
        assert_eq!(launch.gpu_index, None);
        assert!(!launch.env_updates.contains_key("GGML_VK_VISIBLE_DEVICES"));
    }

    #[test]
    fn parakeet_auto_without_gpu_records_cpu() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        std::fs::create_dir_all(journal.join("config")).unwrap();
        std::fs::write(
            journal.join("config/journal.json"),
            br#"{"transcribe": {"backend": "parakeet", "parakeet-cpp": {"device": "auto"}}, "providers": {"active": {"provider": "local"}}}"#,
        )
        .unwrap();

        write_parakeet_model_and_binaries(journal, true, false);

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: Vec::new(),
            nvidia_probe: None,
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.binary_backend, "cpu");
        assert!(!launch.env_updates.contains_key("GGML_VK_VISIBLE_DEVICES"));
    }

    fn discrete_device(index: u32, vram_mib: u64) -> VulkanDevice {
        VulkanDevice {
            index,
            name: "Test Discrete GPU".into(),
            device_type: Some(2),
            vram_mib,
        }
    }

    fn undetected_probe() -> solstone_core_local::nvidia::NvidiaProbe {
        solstone_core_local::nvidia::NvidiaProbe {
            schema: "test".to_owned(),
            detected: false,
            gpu_index: None,
            gpu_name: None,
            compute_cap: None,
            arch: None,
            driver_cuda_major: None,
            vram_mib: None,
            unified_memory_mib: None,
            probe_error: Some("no NVIDIA GPU detected".into()),
        }
    }

    fn cuda_eligible_probe() -> solstone_core_local::nvidia::NvidiaProbe {
        solstone_core_local::nvidia::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("RTX 4090".into()),
            compute_cap: Some("8.9".into()),
            arch: Some("sm_89".into()),
            driver_cuda_major: Some(13),
            vram_mib: Some(8192),
            unified_memory_mib: None,
            probe_error: None,
        }
    }

    fn unified_probe() -> solstone_core_local::nvidia::NvidiaProbe {
        solstone_core_local::nvidia::NvidiaProbe {
            schema: "test".to_owned(),
            detected: true,
            gpu_index: Some(0),
            gpu_name: Some("Jetson".into()),
            compute_cap: Some("8.7".into()),
            arch: Some("sm_87".into()),
            driver_cuda_major: Some(12),
            vram_mib: None,
            unified_memory_mib: Some(16384),
            probe_error: None,
        }
    }

    #[test]
    fn case_active_local_bundled_forces_cpu_placement() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "local" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let probe = cuda_eligible_probe();
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Cpu);
        assert_eq!(launch.gpu_index, None);
        let expected_helper = test_bundled_bin_dir(journal).join(pins::PARAKEET_SERVE_HELPER_NAME);
        assert_eq!(launch.binary_path, expected_helper);
        let detail = obs.detail.expect("detail");
        assert_eq!(detail["placement"], "cpu");
        assert_eq!(
            detail["placement_decision"]["reason_code"],
            "co_location_requires_cpu"
        );
    }

    #[test]
    fn scheduled_speech_truth_dispatches_a_helper_after_memory_recovers() {
        use crate::provider_runtime::{
            FileRuntimeStore, NoopWorkers, ProviderRuntimeCoordinator, ProviderRuntimeNow,
            ReconcileContext, SystemRuntimeClock, VecEventSink,
        };
        for first in [None, Some(1024)] {
            let dir = setup_journal_with_config(false);
            let journal = dir.path();
            fs::write(journal.join("config/journal.json"), b"{}").unwrap();
            write_parakeet_model_and_binaries(journal, true, true);
            let shared = Arc::new(ParakeetRuntimeShared::default());
            let config = ParakeetTruthConfig {
                journal_path: journal.to_owned(),
                platform: "linux".into(),
                machine: "x86_64".into(),
                vulkan_devices: vec![discrete_device(2, 8192)],
                nvidia_probe: Some(Arc::new(cuda_eligible_probe)),
            };
            let mut store = FileRuntimeStore::new(
                journal,
                ProviderName::Parakeet,
                shared.clone(),
                Arc::new(SystemRuntimeClock::default()),
            );
            let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
            let coordinator = ProviderRuntimeCoordinator::with_incarnation("speech");
            let mut processes = Vec::new();
            let mut tick = |state: &mut ProviderRuntimeState, time| {
                coordinator.reconcile(
                    ProviderRuntimeNow {
                        monotonic_seconds: time,
                    },
                    state,
                    &mut processes,
                    &mut ReconcileContext {
                        truth: &mut NoopWorkers,
                        lifecycle: &mut NoopWorkers,
                        probe: &mut NoopWorkers,
                        store: &mut store,
                        sink: &mut VecEventSink::default(),
                        gate: None,
                    },
                );
            };
            for memory in [first, Some(1), Some(4u64 << 30)] {
                let time = state.next_truth_at;
                tick(&mut state, time);
                let observation = observe_parakeet_truth_in(
                    &shared,
                    &config,
                    None,
                    Some(&test_bundled_bin_dir(journal)),
                    &|| memory,
                );
                state.truth.as_mut().unwrap().result = Some(observation);
                tick(&mut state, time);
                if memory == Some(4u64 << 30) {
                    assert!(state.start.is_some(), "{:?}", state.latest_reason_code);
                    assert!(
                        shared
                            .launch_request_for(&state.desired_fingerprint)
                            .is_some()
                    );
                } else {
                    assert_eq!(state.latest_phase, RuntimePhase::HostBlocked);
                    assert!(state.start.is_none());
                }
            }
        }
    }

    #[test]
    fn provider_switch_replaces_ready_transcription_when_placement_changes() {
        use crate::provider_runtime::{
            InFlight, InMemoryRuntimeStore, ManagedProcess, NoopWorkers, ProviderFence,
            ProviderRuntimeCoordinator, ProviderRuntimeNow, ReconcileContext, VecEventSink,
        };
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        write_parakeet_model_and_binaries(journal, true, true);
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(cuda_eligible_probe)),
        };
        let mut observations = Vec::new();
        for (provider, expected) in [
            ("google", ParakeetPlacement::Gpu),
            ("local", ParakeetPlacement::Cpu),
            ("google", ParakeetPlacement::Gpu),
        ] {
            fs::write(
                journal.join("config/journal.json"),
                json!({
                    "transcribe":{"backend":"parakeet","parakeet-cpp":{"device":"auto"}},
                    "providers":{"active":{"provider":provider}}
                })
                .to_string(),
            )
            .unwrap();
            let observed = observe_parakeet_truth(&shared, &config, None);
            assert_eq!(observed.phase, RuntimePhase::Starting);
            assert_eq!(
                shared
                    .launch_request_for(&observed.desired_fingerprint)
                    .unwrap()
                    .placement,
                expected
            );
            observations.push(observed);
        }
        assert_eq!(
            observations[0].desired_fingerprint,
            observations[2].desired_fingerprint
        );
        for pair in observations.windows(2) {
            assert_ne!(pair[0].desired_fingerprint, pair[1].desired_fingerprint);
            let coordinator = ProviderRuntimeCoordinator::with_incarnation("placement-test");
            let mut state = ProviderRuntimeState::new(ProviderName::Parakeet);
            state.latest_phase = RuntimePhase::Ready;
            state.has_plan = true;
            state.desired_fingerprint = pair[0].desired_fingerprint.clone();
            state.next_truth_at = 1000.0;
            state.next_probe_at = 1000.0;
            let fence = ProviderFence {
                incarnation: "placement-test".into(),
                generation: state.generation,
                fingerprint: state.desired_fingerprint.clone(),
                attempt: 0,
            };
            let mut processes = vec![ManagedProcess {
                id: "old-transcription".into(),
                pid: 9999,
                name: super::super::parakeet::PARAKEET_SERVER_PROCESS_NAME.into(),
                running: true,
                fence: Some(fence.clone()),
            }];
            state.truth = Some(InFlight {
                fence,
                result: Some(pair[1].clone()),
            });
            coordinator.reconcile(
                ProviderRuntimeNow {
                    monotonic_seconds: 1.0,
                },
                &mut state,
                &mut processes,
                &mut ReconcileContext {
                    truth: &mut NoopWorkers,
                    lifecycle: &mut NoopWorkers,
                    probe: &mut NoopWorkers,
                    store: &mut InMemoryRuntimeStore::default(),
                    sink: &mut VecEventSink::default(),
                    gate: None,
                },
            );
            assert_ne!(state.latest_phase, RuntimePhase::Ready);
            assert_eq!(state.desired_fingerprint, pair[1].desired_fingerprint);
            assert_eq!(
                state.pending_stop_request.as_ref().unwrap().managed.id,
                "old-transcription"
            );
            assert_eq!(state.pending_stop_target_phase, RuntimePhase::Starting);
            assert!(state.stop_cleanup.is_some());
        }
    }

    #[test]
    fn case_active_cloud_no_local_model_tree_stays_on_gpu_without_nvidia_probes() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "google", "model": "google/gemini-3.5-flash" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);

        let shared = Arc::new(ParakeetRuntimeShared::default());
        let probe_calls = Arc::new(AtomicU32::new(0));
        let probe_calls_clone = probe_calls.clone();
        let probe = undetected_probe();
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || {
                probe_calls_clone.fetch_add(1, Ordering::SeqCst);
                probe.clone()
            })),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));
        let detail = obs.detail.expect("detail");
        assert_eq!(detail["placement"], "gpu");
        assert_eq!(probe_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn case_active_cloud_with_local_model_tree_stays_on_gpu_and_local_is_not_desired() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "google", "model": "google/gemini-3.5-flash" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);
        crate::provider_runtime::launch::write_linux_runtime_tree_in_module(journal);

        let probe = undetected_probe();
        let probe_clone = probe.clone();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe_clone.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));

        // Verify LocalTruthSeam over same journal is not desired
        let local_shared = Arc::new(crate::provider_runtime::LocalRuntimeShared::default());
        let mut local_seam = crate::provider_runtime::LocalTruthSeam::with_config(
            local_shared.clone(),
            crate::provider_runtime::LocalTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: crate::provider_runtime::LocalHost::Linux,
                arch: "x86_64",
                nvidia_probe: Some(probe),
                vulkan: crate::vulkan_observe::VulkanObservation {
                    devices: vec![discrete_device(2, 8192)],
                    succeeded: true,
                },
                windows_package: None,
            },
        );
        let fence = ProviderFence {
            incarnation: "test".into(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        let local_state = ProviderRuntimeState::new(ProviderName::Local);
        local_seam.dispatch_truth(&local_state, &fence);
        let local_obs = local_shared.results().wait_for_truth(&fence);
        assert_eq!(local_obs.phase, RuntimePhase::NotDesired);
        assert_eq!(
            local_obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("provider-not-needed")
        );
        assert!(!local_obs.has_plan);
        assert!(!local_obs.boot_required);
        assert!(
            local_shared
                .launch_request_for(&local_obs.desired_fingerprint)
                .is_none()
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn case_active_cloud_with_unmatched_model_pin_identity_keeps_gpu() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "google", "model": "google/gemini-3.5-flash" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);
        crate::provider_runtime::launch::write_linux_runtime_tree_in_module(journal);

        // Tamper with the model manifest pin_identity so it does not match current identity
        let model_dir = solstone_core_local::install::pins::cache_root(journal)
            .join("models/local__qwen3.5-4b");
        let manifest_path =
            solstone_core_local::install::manifest::artifact_manifest_path(&model_dir);
        let manifest_bytes = std::fs::read(&manifest_path).unwrap();
        let mut manifest_val: Value = serde_json::from_slice(&manifest_bytes).unwrap();
        manifest_val["source"]["pin_identity"] = json!("old-identity-not-matching");
        std::fs::write(manifest_path, serde_json::to_vec(&manifest_val).unwrap()).unwrap();

        let probe = undetected_probe();
        let probe_clone = probe.clone();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe_clone.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));

        // Verify LocalTruthSeam over same journal does not report launch-requested
        let local_shared = Arc::new(crate::provider_runtime::LocalRuntimeShared::default());
        let mut local_seam = crate::provider_runtime::LocalTruthSeam::with_config(
            local_shared.clone(),
            crate::provider_runtime::LocalTruthConfig {
                journal_path: journal.to_path_buf(),
                platform: crate::provider_runtime::LocalHost::Linux,
                arch: "x86_64",
                nvidia_probe: Some(probe),
                vulkan: crate::vulkan_observe::VulkanObservation {
                    devices: vec![discrete_device(2, 8192)],
                    succeeded: true,
                },
                windows_package: None,
            },
        );
        let fence = ProviderFence {
            incarnation: "test".into(),
            generation: 1,
            fingerprint: None,
            attempt: 1,
        };
        let local_state = ProviderRuntimeState::new(ProviderName::Local);
        local_seam.dispatch_truth(&local_state, &fence);
        let local_obs = local_shared.results().wait_for_truth(&fence);
        assert_ne!(
            local_obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("launch-requested")
        );
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn case_active_cloud_cuda_eligible_probe_without_cuda_runtime_keeps_gpu() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "google", "model": "google/gemini-3.5-flash" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);
        crate::provider_runtime::launch::write_linux_runtime_tree_in_module(journal);

        let probe = cuda_eligible_probe();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));
    }

    #[test]
    fn case_active_local_unified_memory_probe_keeps_gpu() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "local" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);

        let probe = unified_probe();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));
    }

    #[test]
    fn case_active_local_cpu_binary_absent_yields_artifact_missing_with_placement_decision() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "local" }
                }
            })
            .to_string(),
        )
        .unwrap();
        // CPU binary is absent; Vulkan binary and model are present
        write_parakeet_model_and_binaries(journal, false, true);

        let probe = cuda_eligible_probe();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || probe.clone())),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::ArtifactNotReady);
        assert_eq!(
            obs.reason_code.as_ref().map(ReasonCode::as_str),
            Some("artifact-missing")
        );
        let detail = obs.detail.expect("detail");
        assert_eq!(
            detail["placement_decision"]["reason_code"],
            "co_location_requires_cpu"
        );
        assert!(
            shared
                .launch_request_for(&obs.desired_fingerprint)
                .is_none()
        );
    }

    #[test]
    fn probe_economy_byo_endpoint_makes_zero_probe_calls() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "local" },
                    "local": {
                        "endpoint_url": "http://127.0.0.1:8080",
                        "served_model_id": "custom-model"
                    }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);

        let probe_calls = Arc::new(AtomicU32::new(0));
        let probe_calls_clone = probe_calls.clone();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 8192)],
            nvidia_probe: Some(Arc::new(move || {
                probe_calls_clone.fetch_add(1, Ordering::SeqCst);
                cuda_eligible_probe()
            })),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));
        assert_eq!(probe_calls.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn probe_economy_capable_tier_makes_zero_probe_calls() {
        let dir = setup_journal_with_config(true);
        let journal = dir.path();
        std::fs::write(
            journal.join("config/journal.json"),
            json!({
                "transcribe": {
                    "backend": "parakeet",
                    "parakeet-cpp": { "device": "auto" }
                },
                "providers": {
                    "active": { "provider": "local" }
                }
            })
            .to_string(),
        )
        .unwrap();
        write_parakeet_model_and_binaries(journal, true, true);

        let probe_calls = Arc::new(AtomicU32::new(0));
        let probe_calls_clone = probe_calls.clone();
        let shared = Arc::new(ParakeetRuntimeShared::default());
        let config = ParakeetTruthConfig {
            journal_path: journal.to_path_buf(),
            platform: "linux".into(),
            machine: "x86_64".into(),
            vulkan_devices: vec![discrete_device(2, 24576)],
            nvidia_probe: Some(Arc::new(move || {
                probe_calls_clone.fetch_add(1, Ordering::SeqCst);
                cuda_eligible_probe()
            })),
        };
        let obs = observe_parakeet_truth(&shared, &config, None);
        assert_eq!(obs.phase, RuntimePhase::Starting);
        let launch = shared
            .launch_request_for(&obs.desired_fingerprint)
            .expect("launch recorded");
        assert_eq!(launch.placement, ParakeetPlacement::Gpu);
        assert_eq!(launch.gpu_index, Some(2));
        assert_eq!(probe_calls.load(Ordering::SeqCst), 0);
    }
}
