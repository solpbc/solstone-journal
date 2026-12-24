// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Pure resource-aware STT backend selection.
//!
//! A faithful port of `solstone.observe.transcribe.resource.resolve_stt_backend_choice`
//! (Python). Two in-scope supervisor call sites -- the admission latch and
//! `linux_stt_uses_parakeet_cpp` -- depend on this decision at runtime, so a
//! Rust supervisor that re-derives it independently would silently fork an
//! already-shared decision a fourth way.

pub const STT_SURFACE: &str = "surface";
pub const STT_BACKENDS: [&str; 3] = ["parakeet", "parakeet-cpp", "confidential"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SttRuntimeKind {
    MacosCoreml,
    LinuxCpp,
    WindowsCpp,
    MobileEmbeddedCpp,
}

/// Local STT host facts, independent of memory probes and backend overrides.
/// A supported zero floor is distinct from an unsupported host's absent floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SttHostPolicy {
    pub local_backend: Option<&'static str>,
    pub local_floor_bytes: Option<u64>,
    pub runtime_kind: Option<SttRuntimeKind>,
}

impl SttHostPolicy {
    pub fn uses_parakeet_cpp(self) -> bool {
        matches!(
            self.runtime_kind,
            Some(SttRuntimeKind::LinuxCpp | SttRuntimeKind::WindowsCpp)
        )
    }
}

/// Resolve asset platform aliases, with the separately shipped Windows runtime.
/// CoreML support does not imply that a host can run the C++ server.
pub fn stt_host_policy(os: &str, arch: &str) -> SttHostPolicy {
    use solstone_core_assets::{Platform, resolve_host_platform};

    let runtime_kind = match resolve_host_platform(os, arch) {
        Ok(Platform::MacosArm64) => Some(SttRuntimeKind::MacosCoreml),
        Ok(Platform::LinuxX64 | Platform::LinuxArm64) => Some(SttRuntimeKind::LinuxCpp),
        Err(_) if matches!((os, arch), ("windows", "x86_64" | "aarch64")) => {
            Some(SttRuntimeKind::WindowsCpp)
        }
        Err(_) if matches!((os, arch), ("android" | "ios", "aarch64" | "arm64")) => {
            Some(SttRuntimeKind::MobileEmbeddedCpp)
        }
        Err(_) => None,
    };
    SttHostPolicy {
        local_backend: runtime_kind.map(|_| "parakeet"),
        local_floor_bytes: runtime_kind.map(|runtime| match runtime {
            SttRuntimeKind::MacosCoreml | SttRuntimeKind::MobileEmbeddedCpp => 0,
            SttRuntimeKind::LinuxCpp | SttRuntimeKind::WindowsCpp => 4 * 1024 * 1024 * 1024,
        }),
        runtime_kind,
    }
}

/// Whether a configured or CLI-supplied backend names a supported STT lane.
pub fn is_known_stt_backend(backend: &str) -> bool {
    STT_BACKENDS.contains(&backend)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidSttBackend;

/// Read the configured STT backend from an already-loaded journal config.
///
/// Invalid values remain distinct from an unset value so callers fail closed
/// instead of selecting a different lane than the journal names.
pub fn configured_stt_backend(
    config: &serde_json::Map<String, serde_json::Value>,
) -> Result<Option<&str>, InvalidSttBackend> {
    let Some(value) = config
        .get("transcribe")
        .and_then(serde_json::Value::as_object)
        .and_then(|transcribe| transcribe.get("backend"))
    else {
        return Ok(None);
    };
    value
        .as_str()
        .filter(|backend| is_known_stt_backend(backend))
        .map(Some)
        .ok_or(InvalidSttBackend)
}

/// Whether the owner picked an engine on this machine. That keeps audio here
/// whatever `transcribe.confidential_audio` says, as
/// [`resolve_stt_backend_choice`] does.
pub fn local_stt_engine_chosen(config: &serde_json::Map<String, serde_json::Value>) -> bool {
    matches!(
        configured_stt_backend(config),
        Ok(Some("parakeet" | "parakeet-cpp"))
    )
}

/// Whether confidential processing is set up, so speech can go to it.
pub fn confidential_speech_configured(config: &serde_json::Map<String, serde_json::Value>) -> bool {
    use solstone_core_local::endpoint::{LocalEndpointResolution, resolve_local_endpoint};

    config
        .get("services")
        .and_then(serde_json::Value::as_object)
        .and_then(|services| services.get("confidential"))
        .is_some_and(serde_json::Value::is_object)
        && matches!(
            resolve_local_endpoint(config),
            LocalEndpointResolution::Byo(endpoint)
                if endpoint.is_confidential && endpoint.credential.is_some()
        )
}

/// Mirrors Python's `resolve_stt_backend_choice` field-for-field and
/// branch-for-branch. No config, environment, or machine state is read here
/// -- every input is a parameter, exactly like the Python original's own
/// contract ("Resolve STT backend choice without reading config, env, or
/// machine state").
pub fn resolve_stt_backend_choice(
    explicit_backend: Option<&str>,
    available_bytes: Option<u64>,
    floor_bytes: Option<u64>,
    local_backend: Option<&str>,
    confidential_lane_active: bool,
    confidential_audio_enabled: bool,
) -> String {
    if matches!(explicit_backend, Some("parakeet") | Some("parakeet-cpp")) {
        return explicit_backend.expect("checked Some above").to_owned();
    }
    if explicit_backend == Some("confidential") {
        if confidential_lane_active && confidential_audio_enabled {
            return "confidential".to_owned();
        }
        return local_backend_or_surface(local_backend);
    }

    if confidential_lane_active && confidential_audio_enabled {
        return "confidential".to_owned();
    }
    if confidential_lane_active {
        return local_backend_or_surface(local_backend);
    }

    let local_fits = local_backend.is_some()
        && floor_bytes.is_some()
        && available_bytes.is_some()
        && available_bytes.expect("checked Some above") >= floor_bytes.expect("checked Some above");
    if local_fits {
        return local_backend.expect("checked Some above").to_owned();
    }
    STT_SURFACE.to_owned()
}

fn local_backend_or_surface(local_backend: Option<&str>) -> String {
    local_backend
        .map(str::to_owned)
        .unwrap_or_else(|| STT_SURFACE.to_owned())
}

/// One row per backend-selection branch, named for the branch it exercises.
#[cfg(test)]
#[allow(clippy::type_complexity)]
fn decision_table() -> Vec<(
    &'static str,
    Option<&'static str>,
    Option<u64>,
    Option<u64>,
    Option<&'static str>,
    bool,
    bool,
    &'static str,
)> {
    vec![
        (
            "explicit_parakeet_wins_outright",
            Some("parakeet"),
            None,
            None,
            None,
            false,
            false,
            "parakeet",
        ),
        (
            "explicit_parakeet_cpp_wins_even_with_confidential_active",
            Some("parakeet-cpp"),
            None,
            None,
            Some("parakeet"),
            true,
            true,
            "parakeet-cpp",
        ),
        (
            "explicit_confidential_selected_when_lane_active_and_enabled",
            Some("confidential"),
            None,
            None,
            Some("parakeet"),
            true,
            true,
            "confidential",
        ),
        (
            "explicit_confidential_falls_back_to_local_when_audio_disabled",
            Some("confidential"),
            None,
            None,
            Some("parakeet"),
            true,
            false,
            "parakeet",
        ),
        (
            "explicit_confidential_falls_back_to_surface_when_no_local_backend",
            Some("confidential"),
            None,
            None,
            None,
            true,
            false,
            STT_SURFACE,
        ),
        (
            "explicit_confidential_falls_back_when_lane_inactive",
            Some("confidential"),
            None,
            None,
            Some("parakeet"),
            false,
            false,
            "parakeet",
        ),
        (
            "no_explicit_backend_confidential_lane_and_audio_enabled",
            None,
            None,
            None,
            Some("parakeet"),
            true,
            true,
            "confidential",
        ),
        (
            "no_explicit_backend_confidential_lane_active_audio_disabled_falls_back_to_local",
            None,
            Some(0),
            Some(u64::MAX),
            Some("parakeet"),
            true,
            false,
            "parakeet",
        ),
        (
            "no_explicit_backend_confidential_lane_active_audio_disabled_falls_back_to_surface",
            None,
            None,
            None,
            None,
            true,
            false,
            STT_SURFACE,
        ),
        (
            "local_fits_when_available_meets_floor",
            None,
            Some(8 * 1024 * 1024 * 1024),
            Some(4 * 1024 * 1024 * 1024),
            Some("parakeet"),
            false,
            false,
            "parakeet",
        ),
        (
            "local_fits_at_exact_floor_boundary",
            None,
            Some(4 * 1024 * 1024 * 1024),
            Some(4 * 1024 * 1024 * 1024),
            Some("parakeet"),
            false,
            false,
            "parakeet",
        ),
        (
            "local_does_not_fit_below_floor",
            None,
            Some(1),
            Some(4 * 1024 * 1024 * 1024),
            Some("parakeet"),
            false,
            false,
            STT_SURFACE,
        ),
        (
            "local_backend_absent_falls_back_to_surface",
            None,
            Some(8 * 1024 * 1024 * 1024),
            Some(4 * 1024 * 1024 * 1024),
            None,
            false,
            false,
            STT_SURFACE,
        ),
        (
            "floor_bytes_unknown_falls_back_to_surface",
            None,
            Some(8 * 1024 * 1024 * 1024),
            None,
            Some("parakeet"),
            false,
            false,
            STT_SURFACE,
        ),
        (
            "available_bytes_unknown_falls_back_to_surface",
            None,
            None,
            Some(4 * 1024 * 1024 * 1024),
            Some("parakeet"),
            false,
            false,
            STT_SURFACE,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn decision_table_matches_expected_choice() {
        for (name, explicit, available, floor, local, lane_active, audio_enabled, expected) in
            decision_table()
        {
            assert_eq!(
                resolve_stt_backend_choice(
                    explicit,
                    available,
                    floor,
                    local,
                    lane_active,
                    audio_enabled
                ),
                expected,
                "{name}"
            );
        }
    }

    #[test]
    fn configured_backend_distinguishes_unset_known_and_invalid_values() {
        assert_eq!(configured_stt_backend(&serde_json::Map::new()), Ok(None));
        assert_eq!(
            configured_stt_backend(
                json!({"transcribe":{"backend":"parakeet"}})
                    .as_object()
                    .expect("object")
            ),
            Ok(Some("parakeet"))
        );
        for invalid in [json!("paid-cloud"), json!(7)] {
            let root = json!({"transcribe":{"backend":invalid}});
            assert_eq!(
                configured_stt_backend(root.as_object().expect("object")),
                Err(InvalidSttBackend)
            );
        }
    }
}
