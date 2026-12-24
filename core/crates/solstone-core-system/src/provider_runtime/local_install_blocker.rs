// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What still stands between a bundled engine's install and its launch.

use serde_json::Value;
use solstone_core_local::install::status::is_in_flight;

use super::model::RuntimePhase;

/// Where a platform's bundled engine comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EngineSource {
    /// The installer downloads it (Linux).
    Download,
    /// It ships inside the app's own package (Windows and phones).
    AppPackage,
}

/// The phase and reason that block a launch, or `None` when the install is
/// ready. A running install wins over everything else the reply says.
///
/// A reply that isn't an object reads as missing files. A caller that reports
/// one differently has to check before it uses this answer.
pub(super) fn local_install_blocker(
    readiness: &Value,
    engine: EngineSource,
) -> Option<(RuntimePhase, &'static str)> {
    let text = |key: &str| readiness.get(key).and_then(Value::as_str);
    if readiness
        .get("install")
        .and_then(|install| install.get("install_state"))
        .and_then(Value::as_str)
        .is_some_and(is_in_flight)
    {
        return Some((RuntimePhase::ArtifactNotReady, "install-in-progress"));
    }
    if readiness.get("ready").and_then(Value::as_bool) == Some(true) {
        return None;
    }
    Some(match text("reason_code").unwrap_or("") {
        "platform_unsupported" | "unsupported_platform" => {
            (RuntimePhase::HostBlocked, "platform-unsupported")
        }
        "package_unavailable" => (RuntimePhase::HostBlocked, "package-unavailable"),
        // A downloaded engine has no app package, so there the code is unnamed.
        "package_invalid" if engine == EngineSource::AppPackage => {
            (RuntimePhase::HostBlocked, "package-invalid")
        }
        "manifest_pin_mismatch"
        | "sha256_mismatch"
        | "inventory_member_missing"
        | "inventory_size_mismatch" => (RuntimePhase::ArtifactNotReady, "artifact-stale"),
        "manifest_missing" => (RuntimePhase::ArtifactNotReady, "manifest-missing"),
        _ if text("status") == Some("proof-unavailable") => {
            (RuntimePhase::ArtifactNotReady, "artifact-proof-failed")
        }
        _ => (RuntimePhase::ArtifactNotReady, "artifact-missing"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SOURCES: [EngineSource; 2] = [EngineSource::Download, EngineSource::AppPackage];

    fn not_ready(reason: &str, status: &str) -> Value {
        json!({
            "ready": false,
            "status": status,
            "reason_code": reason,
            "install": {"install_state": "idle"},
        })
    }

    #[test]
    fn a_running_install_blocks_even_when_the_files_are_ready() {
        for engine in SOURCES {
            for state in ["resolving", "downloading", "verifying", "installing"] {
                for ready in [true, false] {
                    let reply = json!({
                        "ready": ready,
                        "status": "missing-or-mismatched",
                        "reason_code": "manifest_missing",
                        "install": {"install_state": state},
                    });
                    assert_eq!(
                        local_install_blocker(&reply, engine),
                        Some((RuntimePhase::ArtifactNotReady, "install-in-progress")),
                        "{state} {ready} {engine:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn ready_files_are_not_blocked_once_no_install_is_running() {
        for engine in SOURCES {
            for install in [
                json!({"install_state": "idle"}),
                json!({"install_state": "installed"}),
                json!({"install_state": "failed"}),
                Value::Null,
            ] {
                let reply = json!({
                    "ready": true,
                    "status": "ready",
                    "reason_code": "ready",
                    "install": install,
                });
                assert_eq!(local_install_blocker(&reply, engine), None, "{reply}");
            }
        }
    }

    #[test]
    fn named_failures_keep_their_reason_whatever_the_proof_status() {
        let host = RuntimePhase::HostBlocked;
        let files = RuntimePhase::ArtifactNotReady;
        for (code, expected) in [
            ("platform_unsupported", (host, "platform-unsupported")),
            ("unsupported_platform", (host, "platform-unsupported")),
            ("package_unavailable", (host, "package-unavailable")),
            ("manifest_pin_mismatch", (files, "artifact-stale")),
            ("sha256_mismatch", (files, "artifact-stale")),
            ("inventory_member_missing", (files, "artifact-stale")),
            ("inventory_size_mismatch", (files, "artifact-stale")),
            ("manifest_missing", (files, "manifest-missing")),
        ] {
            for engine in SOURCES {
                for status in ["missing-or-mismatched", "proof-unavailable"] {
                    assert_eq!(
                        local_install_blocker(&not_ready(code, status), engine),
                        Some(expected),
                        "{code} {status} {engine:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn an_invalid_package_blocks_the_host_only_where_the_engine_ships_in_one() {
        for (status, downloaded) in [
            ("missing-or-mismatched", "artifact-missing"),
            ("proof-unavailable", "artifact-proof-failed"),
        ] {
            let reply = not_ready("package_invalid", status);
            assert_eq!(
                local_install_blocker(&reply, EngineSource::AppPackage),
                Some((RuntimePhase::HostBlocked, "package-invalid"))
            );
            assert_eq!(
                local_install_blocker(&reply, EngineSource::Download),
                Some((RuntimePhase::ArtifactNotReady, downloaded))
            );
        }
    }

    #[test]
    fn an_unnamed_failure_is_unproven_or_missing_files() {
        for engine in SOURCES {
            for (status, reason) in [
                ("proof-unavailable", "artifact-proof-failed"),
                ("missing-or-mismatched", "artifact-missing"),
            ] {
                let mut reply = not_ready("manifest_malformed", status);
                let expected = Some((RuntimePhase::ArtifactNotReady, reason));
                assert_eq!(local_install_blocker(&reply, engine), expected);
                reply.as_object_mut().unwrap().remove("reason_code");
                assert_eq!(local_install_blocker(&reply, engine), expected);
            }
        }
    }
}
