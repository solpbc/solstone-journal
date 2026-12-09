// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! One fresh production RA-TLS attestation attempt shared by confidential callers.

use std::path::Path;
use std::time::{Duration, SystemTime};

use crate::{
    AdmissionClock, AttestationFailure, AttestationSession, AttestationStateStore, AttestedChannel,
    ChannelAdmission, CompositeVerdict, NvattestEnsureStatus, RatlsEndpoint, SystemAdmissionClock,
    classify_channel_failure, classify_nvattest_prerequisite,
    establish_production_attested_channel_with_clock,
};

pub struct FreshAttestedChannel {
    pub host: String,
    pub stream: AttestedChannel,
    pub session: AttestationSession,
}

#[doc(hidden)]
pub struct FreshAttestedChannelWith<S> {
    pub host: String,
    pub stream: S,
    pub session: AttestationSession,
}

#[doc(hidden)]
pub struct FreshAdmittedChannelWith<S> {
    pub host: String,
    pub stream: S,
    pub session: AttestationSession,
    pub admission: ChannelAdmission,
}

#[doc(hidden)]
pub fn establish_fresh_production_channel(
    endpoint: &RatlsEndpoint,
    nvattest_dir: &Path,
    socket_timeout: Duration,
) -> Result<(CompositeVerdict, AttestedChannel), &'static str> {
    establish_fresh_production_channel_with_clock(
        endpoint,
        nvattest_dir,
        socket_timeout,
        &SystemAdmissionClock,
    )
    .map(|(verdict, _, channel)| (verdict, channel))
}

#[doc(hidden)]
pub fn establish_fresh_production_channel_with_clock(
    endpoint: &RatlsEndpoint,
    nvattest_dir: &Path,
    socket_timeout: Duration,
    clock: &dyn AdmissionClock,
) -> Result<(CompositeVerdict, ChannelAdmission, AttestedChannel), &'static str> {
    establish_production_attested_channel_with_clock(
        endpoint,
        nvattest_dir,
        socket_timeout,
        0,
        clock,
    )
    .map(|channel| {
        let verdict = channel.verified.verdict.clone();
        let admission = channel.admission;
        (verdict, admission, channel)
    })
    .map_err(|error| error.reason_code)
}

fn prepare_fresh_reattest<R>(
    state: &AttestationStateStore,
    endpoint_url: &str,
    nvattest_dir: &Path,
    readiness: R,
) -> Result<(RatlsEndpoint, String), AttestationFailure>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
{
    if let Some(failure) = classify_nvattest_prerequisite(readiness(nvattest_dir)) {
        state.record_attestation_failed(failure.kind, failure.reason_code);
        return Err(failure);
    }
    resolve_ratls_target(endpoint_url).ok_or_else(|| {
        let failure = AttestationFailure {
            kind: classify_channel_failure("tls_handshake_failed"),
            reason_code: "tls_handshake_failed",
        };
        state.record_attestation_failed(failure.kind, failure.reason_code);
        failure
    })
}

#[doc(hidden)]
pub fn perform_fresh_reattest_with<R, E, S>(
    state: &AttestationStateStore,
    endpoint_url: &str,
    nvattest_dir: &Path,
    socket_timeout: Duration,
    readiness: R,
    establish: E,
) -> Result<FreshAttestedChannelWith<S>, AttestationFailure>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    E: FnOnce(&RatlsEndpoint, &Path, Duration) -> Result<(CompositeVerdict, S), &'static str>,
{
    let (endpoint, host) = prepare_fresh_reattest(state, endpoint_url, nvattest_dir, readiness)?;
    let (verdict, stream) = match establish(&endpoint, nvattest_dir, socket_timeout) {
        Ok(established) => established,
        Err(reason_code) => {
            let failure = AttestationFailure {
                kind: classify_channel_failure(reason_code),
                reason_code,
            };
            state.record_attestation_failed(failure.kind, failure.reason_code);
            return Err(failure);
        }
    };
    let now = SystemTime::now();
    let session = AttestationSession {
        verdict,
        started_at: now,
        tpm_heartbeat_at: now,
        gpu_reattest_at: now,
    };
    state.record_attestation_verified(session.clone());
    Ok(FreshAttestedChannelWith {
        host,
        stream,
        session,
    })
}

#[doc(hidden)]
pub fn perform_fresh_reattest_admitted_with_clock<R, E, S>(
    state: &AttestationStateStore,
    endpoint_url: &str,
    nvattest_dir: &Path,
    socket_timeout: Duration,
    clock: &dyn AdmissionClock,
    readiness: R,
    establish: E,
) -> Result<FreshAdmittedChannelWith<S>, AttestationFailure>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
    E: FnOnce(
        &RatlsEndpoint,
        &Path,
        Duration,
        &dyn AdmissionClock,
    ) -> Result<(CompositeVerdict, ChannelAdmission, S), &'static str>,
{
    let (endpoint, host) = prepare_fresh_reattest(state, endpoint_url, nvattest_dir, readiness)?;
    let (verdict, admission, stream) =
        match establish(&endpoint, nvattest_dir, socket_timeout, clock) {
            Ok(established) => established,
            Err(reason_code) => {
                let failure = AttestationFailure {
                    kind: classify_channel_failure(reason_code),
                    reason_code,
                };
                state.record_attestation_failed(failure.kind, failure.reason_code);
                return Err(failure);
            }
        };
    let verified_at = admission.at_system;
    let session = AttestationSession {
        verdict,
        started_at: verified_at,
        tpm_heartbeat_at: verified_at,
        gpu_reattest_at: verified_at,
    };
    let now_sys = clock.now_system();
    let now_mono = clock.now_monotonic();
    if session.status(now_sys) == "verified" && admission.permits_new_request(now_sys, now_mono) {
        state.record_attestation_verified(session.clone());
    } else {
        state.clear_active_session();
    }
    Ok(FreshAdmittedChannelWith {
        host,
        stream,
        session,
        admission,
    })
}

pub fn perform_fresh_reattest<R>(
    state: &AttestationStateStore,
    endpoint_url: &str,
    nvattest_dir: &Path,
    socket_timeout: Duration,
    readiness: R,
) -> Result<FreshAttestedChannel, AttestationFailure>
where
    R: FnOnce(&Path) -> NvattestEnsureStatus,
{
    perform_fresh_reattest_admitted_with_clock(
        state,
        endpoint_url,
        nvattest_dir,
        socket_timeout,
        &SystemAdmissionClock,
        readiness,
        establish_fresh_production_channel_with_clock,
    )
    .map(|channel| FreshAttestedChannel {
        host: channel.host,
        stream: channel.stream,
        session: channel.session,
    })
}

pub fn resolve_ratls_target(base_url: &str) -> Option<(RatlsEndpoint, String)> {
    let authority = base_url
        .strip_prefix("https://")
        .or_else(|| base_url.strip_prefix("http://"))?
        .split('/')
        .next()?;
    if authority.is_empty() {
        return None;
    }
    let (host, port) = authority
        .rsplit_once(':')
        .and_then(|(host, port)| port.parse::<u16>().ok().map(|port| (host, port)))
        .unwrap_or((authority, 443));
    (!host.is_empty()).then(|| (RatlsEndpoint::new(host, port), authority.to_owned()))
}

#[cfg(windows)]
pub fn resolve_nvattest_dir(
    config: Option<&serde_json::Map<String, serde_json::Value>>,
    journal_path: &Path,
) -> std::path::PathBuf {
    let _ = (config, journal_path);
    // The verifier belongs to the installed signed program.
    // Neither journal state nor environment can select an executable.
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let bin = exe.parent()?;
            (bin.file_name()? == "bin").then(|| bin.parent().map(Path::to_path_buf))?
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
    #[cfg(unix)]
    use std::{fs, path::Path};

    use solstone_core_spp_attest::{
        nvgpu::{GpuStatusAuthorization, claims::GpuAppraisal},
        snp::{CpuAppraisal, CpuTcb, TcbVersion},
    };

    use super::{perform_fresh_reattest, perform_fresh_reattest_admitted_with_clock};
    #[cfg(unix)]
    use crate::check_nvattest_readiness;
    use crate::{
        AdmissionClock, AttestationFailure, AttestationFailureKind, AttestationSession,
        AttestationStateStore, ChannelAdmission, CompositeVerdict, NvattestEnsureStatus,
        OFFLINE_STATUS_REQUEST_WINDOW, TPM_HEARTBEAT_INTERVAL, test_support::TempDir,
    };

    #[test]
    fn target_refuses_an_empty_host_and_defaults_to_port_443() {
        for refused in ["https://:443", "https://", "https:///v1", "not-a-url"] {
            assert!(super::resolve_ratls_target(refused).is_none(), "{refused}");
        }
        let (endpoint, host) =
            super::resolve_ratls_target("https://confidential.example/v1").unwrap();
        assert_eq!(
            endpoint,
            crate::RatlsEndpoint::new("confidential.example", 443)
        );
        assert_eq!(host, "confidential.example");
        let (endpoint, host) =
            super::resolve_ratls_target("https://confidential.example:8443/v1").unwrap();
        assert_eq!(
            endpoint,
            crate::RatlsEndpoint::new("confidential.example", 8443)
        );
        assert_eq!(host, "confidential.example:8443");
    }

    #[cfg(unix)]
    fn assert_prerequisite_failure(
        nvattest_dir: &Path,
        reason_code: &'static str,
        expected_kind: AttestationFailureKind,
    ) {
        let state = AttestationStateStore::new();
        let failure = match perform_fresh_reattest(
            &state,
            "not-a-channel-target",
            nvattest_dir,
            Duration::from_millis(1),
            check_nvattest_readiness,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("readiness refusal must not establish a channel"),
        };
        assert_eq!(failure.kind, expected_kind);
        assert_eq!(failure.reason_code, reason_code);
        assert_eq!(state.get_attestation_state().failure, Some(failure));
    }

    // This is a Unix bin/lib package fixture; Windows verifies its signed worker closure.
    #[cfg(unix)]
    #[test]
    fn fresh_reattest_records_the_locator_cause_before_channel_establishment() {
        let root = TempDir::new("fresh");
        assert_prerequisite_failure(
            &root.path().join("missing"),
            "nvattest_unavailable",
            AttestationFailureKind::Unreachable,
        );
        assert_prerequisite_failure(
            root.path(),
            "nvattest_unavailable",
            AttestationFailureKind::Unreachable,
        );

        fs::create_dir_all(root.path().join("bin")).expect("create binary directory");
        fs::create_dir_all(root.path().join("lib")).expect("create library directory");
        fs::write(root.path().join("bin/nvattest"), "placeholder").expect("write binary");
        assert_prerequisite_failure(
            root.path(),
            "nvattest_integrity_failed",
            AttestationFailureKind::Failed,
        );
    }

    #[test]
    fn fresh_reattest_honors_an_injected_readiness_status() {
        let root = TempDir::new("fresh-inject");
        let state = AttestationStateStore::new();
        let failure = match perform_fresh_reattest(
            &state,
            "not-a-channel-target",
            root.path(),
            Duration::from_millis(1),
            |_| NvattestEnsureStatus::PlatformUnsupported,
        ) {
            Err(failure) => failure,
            Ok(_) => panic!("injected status must not establish a channel"),
        };
        assert_eq!(failure.kind, AttestationFailureKind::Failed);
        assert_eq!(failure.reason_code, "nvattest_platform_unsupported");
        assert_eq!(state.get_attestation_state().failure, Some(failure));
    }

    const FIXED_BASE_UNIX_SECS: u64 = 1_700_000_000;

    #[derive(Clone)]
    struct FixedClock {
        sys: Arc<Mutex<SystemTime>>,
        mono: Arc<Mutex<Instant>>,
    }

    impl FixedClock {
        fn new() -> Self {
            Self {
                sys: Arc::new(Mutex::new(
                    UNIX_EPOCH + Duration::from_secs(FIXED_BASE_UNIX_SECS),
                )),
                mono: Arc::new(Mutex::new(Instant::now())),
            }
        }

        fn advance_system(&self, delta: Duration) {
            *self.sys.lock().unwrap() += delta;
        }

        fn rewind_system(&self, delta: Duration) {
            *self.sys.lock().unwrap() -= delta;
        }

        fn advance_monotonic(&self, delta: Duration) {
            *self.mono.lock().unwrap() += delta;
        }
    }

    impl AdmissionClock for FixedClock {
        fn now_system(&self) -> SystemTime {
            *self.sys.lock().unwrap()
        }

        fn now_monotonic(&self) -> Instant {
            *self.mono.lock().unwrap()
        }
    }

    fn test_verdict(status: GpuStatusAuthorization) -> CompositeVerdict {
        let tcb = TcbVersion {
            boot_loader: None,
            tee: None,
            snp: None,
            microcode: None,
            fmc: None,
        };
        CompositeVerdict {
            verified: true,
            legs: ["cpu", "gpu"],
            substrate: "test".into(),
            checked_at: UNIX_EPOCH,
            cpu: CpuAppraisal {
                steps: Vec::new(),
                hcla_version: 0,
                report_version: 0,
                cpuid_family: None,
                cpuid_model: None,
                cpuid_step: None,
                tcb: CpuTcb {
                    current: tcb.clone(),
                    reported: tcb.clone(),
                    committed: tcb.clone(),
                    launch: tcb,
                },
                pcr_sha256: "a".repeat(64),
                host_data_hex: String::new(),
                measurement_hex: String::new(),
                chip_id_hex: String::new(),
            },
            gpu: GpuAppraisal {
                steps: Vec::new(),
                driver_version: String::new(),
                vbios_version: String::new(),
                hwmodel: "H100".into(),
                ueid: String::new(),
                oemid: String::new(),
                eat_nonce: String::new(),
                claims_version: String::new(),
                arch: String::new(),
                envelope_gpu_uuid: String::new(),
                status,
            },
        }
    }

    fn test_session(at: SystemTime, status: GpuStatusAuthorization) -> AttestationSession {
        AttestationSession {
            verdict: test_verdict(status),
            started_at: at,
            tpm_heartbeat_at: at,
            gpu_reattest_at: at,
        }
    }

    #[test]
    fn admitted_reattest_stamps_from_verifier_admission_on_fixed_clock() {
        let root = TempDir::new("fresh-admitted-live");
        let state = AttestationStateStore::new();
        let clock = FixedClock::new();
        let t0 = clock.now_system();
        let m0 = clock.now_monotonic();
        let aged = t0 - Duration::from_secs(5 * 60);
        let expected_admission =
            ChannelAdmission::admit(GpuStatusAuthorization::OnlineNonce, aged, m0).unwrap();

        let channel = perform_fresh_reattest_admitted_with_clock(
            &state,
            "https://confidential.example/v1",
            root.path(),
            Duration::from_secs(5),
            &clock,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _, _| {
                Ok((
                    test_verdict(GpuStatusAuthorization::OnlineNonce),
                    expected_admission,
                    (),
                ))
            },
        )
        .expect("aged-but-current verification succeeds");

        assert_eq!(channel.admission, expected_admission);
        assert_eq!(channel.session.started_at, aged);
        assert_eq!(channel.session.tpm_heartbeat_at, aged);
        assert_eq!(channel.session.gpu_reattest_at, aged);
        let snapshot = state.get_attestation_state();
        assert_eq!(snapshot.session, Some(channel.session.clone()));
        assert_eq!(snapshot.last_verified, Some(channel.session));
        assert_eq!(snapshot.failure, None);
    }

    #[test]
    fn admitted_reattest_rejects_malformed_target_and_clears_prior_session() {
        let root = TempDir::new("fresh-admitted-target");
        let state = AttestationStateStore::new();
        let clock = FixedClock::new();
        let prior = test_session(clock.now_system(), GpuStatusAuthorization::OnlineNonce);
        state.record_attestation_verified(prior.clone());
        let calls = AtomicUsize::new(0);

        let failure = perform_fresh_reattest_admitted_with_clock(
            &state,
            "not-a-url",
            root.path(),
            Duration::from_secs(5),
            &clock,
            |_| NvattestEnsureStatus::AlreadyInstalled,
            |_, _, _, _| -> Result<(CompositeVerdict, ChannelAdmission, ()), &'static str> {
                calls.fetch_add(1, Ordering::SeqCst);
                panic!("malformed target must not invoke establish")
            },
        )
        .err()
        .expect("malformed target must fail");

        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(
            failure,
            AttestationFailure {
                kind: AttestationFailureKind::Failed,
                reason_code: "tls_handshake_failed",
            }
        );
        let snapshot = state.get_attestation_state();
        assert_eq!(snapshot.session, None);
        assert_eq!(snapshot.failure, Some(failure));
        assert_eq!(snapshot.last_verified, Some(prior));
    }

    #[test]
    fn admitted_reattest_expired_verification_or_admission_keeps_store_honest() {
        let root = TempDir::new("fresh-admitted-expired");
        #[derive(Clone, Copy)]
        enum ExpiredCase {
            OnlineHeartbeat,
            OfflineWall,
            OfflineMonotonic,
            OfflineBackwardWall,
        }

        for case in [
            ExpiredCase::OnlineHeartbeat,
            ExpiredCase::OfflineWall,
            ExpiredCase::OfflineMonotonic,
            ExpiredCase::OfflineBackwardWall,
        ] {
            for seed_failure in [false, true] {
                let clock = FixedClock::new();
                let t0 = clock.now_system();
                let m0 = clock.now_monotonic();
                let state = AttestationStateStore::new();
                let prior_verified = test_session(t0, GpuStatusAuthorization::OnlineNonce);
                state.record_attestation_verified(prior_verified.clone());
                let expected_failure = if seed_failure {
                    state.record_attestation_failed(
                        AttestationFailureKind::Failed,
                        "certificate_invalid",
                    );
                    Some(AttestationFailure {
                        kind: AttestationFailureKind::Failed,
                        reason_code: "certificate_invalid",
                    })
                } else {
                    None
                };
                let state_before = state.get_attestation_state();

                let (status, admission) = match case {
                    ExpiredCase::OnlineHeartbeat => {
                        let status = GpuStatusAuthorization::OnlineNonce;
                        let adm = ChannelAdmission::admit(status, t0 - TPM_HEARTBEAT_INTERVAL, m0)
                            .unwrap();
                        (status, adm)
                    }
                    ExpiredCase::OfflineWall => {
                        let status = GpuStatusAuthorization::OfflineSignedAge {
                            verified_at: t0,
                            deadline: t0 + Duration::from_secs(240),
                        };
                        let adm = ChannelAdmission::admit(status, t0, m0).unwrap();
                        clock
                            .advance_system(OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1));
                        (status, adm)
                    }
                    ExpiredCase::OfflineMonotonic => {
                        let status = GpuStatusAuthorization::OfflineSignedAge {
                            verified_at: t0,
                            deadline: t0 + Duration::from_secs(240),
                        };
                        let adm = ChannelAdmission::admit(status, t0, m0).unwrap();
                        clock.advance_monotonic(
                            OFFLINE_STATUS_REQUEST_WINDOW + Duration::from_secs(1),
                        );
                        (status, adm)
                    }
                    ExpiredCase::OfflineBackwardWall => {
                        let status = GpuStatusAuthorization::OfflineSignedAge {
                            verified_at: t0,
                            deadline: t0 + Duration::from_secs(240),
                        };
                        let adm = ChannelAdmission::admit(status, t0, m0).unwrap();
                        clock.rewind_system(Duration::from_secs(1));
                        (status, adm)
                    }
                };

                let channel = perform_fresh_reattest_admitted_with_clock(
                    &state,
                    "https://confidential.example/v1",
                    root.path(),
                    Duration::from_secs(5),
                    &clock,
                    |_| NvattestEnsureStatus::AlreadyInstalled,
                    |_, _, _, _| Ok((test_verdict(status), admission, ())),
                )
                .expect("expired verification still returns unmodified evidence to caller");

                assert_eq!(channel.admission, admission);
                assert_eq!(channel.session.started_at, admission.at_system);
                assert_eq!(channel.session.tpm_heartbeat_at, admission.at_system);
                assert_eq!(channel.session.gpu_reattest_at, admission.at_system);

                let snapshot = state.get_attestation_state();
                if seed_failure {
                    assert_eq!(snapshot, state_before);
                } else {
                    assert_eq!(snapshot.session, None);
                    assert_eq!(snapshot.failure, expected_failure);
                    assert_eq!(snapshot.last_verified, Some(prior_verified));
                }
            }
        }
    }
}
