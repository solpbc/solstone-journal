// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Barrier, Mutex};

use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use solstone_core_journal_config::speech_language::{
    INDIC_600M_EXT2_FAMILY_ID, INDIC_600M_EXT2_MODEL_BYTES, INDIC_600M_EXT2_TE_PROFILE_ID,
    PilotAdmission, ReleaseCatalog, ReleaseOfferState, SpeechLanguageOrigin,
};
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::whole_journal_restore::{TargetUseOwner, WHOLE_JOURNAL_RESTORE_FILE};
use solstone_core_system::speech_routing::{
    GenerationLease, HostPackReadinessState, HostPackSnapshot, HostSpeechPackControl,
    HostSpeechReadiness, HostedSpeechCapabilities, InstalledPackGeneration, MeteredConnectionState,
    PackDemand, PackTransferEstimate, PackUpdateStatus, PendingColdCancelReceipt,
    SpeechPackCancelResult, SpeechPackControlError, SpeechPackNoticeBundle, SpeechPackRemoveResult,
    SpeechWakeCoordinator, SpeechWakeEnvelope, SpeechWakeSink, bind_intent_at_admission,
    hash_raw_file, journal_binding_id_for, unit_for_segment_raw,
};
use tempfile::TempDir;
use tower::ServiceExt;

use crate::{SpeechPacksService, routes_with_speech_packs};

fn temp_journal(initial_config: Value) -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("tempdir");
    fs::create_dir_all(dir.path().join("config")).expect("config dir");
    fs::write(
        dir.path().join("config/journal.json"),
        serde_json::to_string_pretty(&initial_config).expect("json"),
    )
    .expect("write journal.json");
    dir
}

fn read_disk_config(root: &Path) -> Value {
    let raw = fs::read_to_string(root.join("config/journal.json")).expect("read config");
    serde_json::from_str(&raw).expect("parse config")
}

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let req_body = match body {
        Some(v) => Body::from(serde_json::to_vec(&v).expect("serialize")),
        None => Body::empty(),
    };
    let mut builder = Request::builder().method(method).uri(uri);
    if uri.starts_with("/app/settings/api/") {
        builder = builder.header("content-type", "application/json");
    }
    let response = app
        .clone()
        .oneshot(builder.body(req_body).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("bytes");
    let json = serde_json::from_slice(&bytes)
        .unwrap_or_else(|_| json!({ "_raw": String::from_utf8_lossy(&bytes).to_string() }));
    (status, json)
}

#[derive(Default)]
struct MockHostState {
    snapshot: Option<HostPackSnapshot>,
    pending_receipts: Vec<PendingColdCancelReceipt>,
    acknowledged_receipts: Vec<(String, String, u64)>,
    auto_download_events: Vec<(String, bool)>,
    ensure_demand_calls: Vec<(String, String)>,
    install_calls: usize,
    cancel_calls: Vec<String>,
    retry_calls: usize,
    remove_calls: usize,
    rollback_calls: usize,
    install_result: Option<Result<HostPackSnapshot, SpeechPackControlError>>,
    cancel_result: Option<Result<SpeechPackCancelResult, SpeechPackControlError>>,
    retry_result: Option<Result<HostPackSnapshot, SpeechPackControlError>>,
    remove_result: Option<Result<SpeechPackRemoveResult, SpeechPackControlError>>,
    rollback_result: Option<Result<HostPackSnapshot, SpeechPackControlError>>,
    notices_result: Option<Result<SpeechPackNoticeBundle, SpeechPackControlError>>,
    corrupt_config_on_install: Option<PathBuf>,
    cancel_on_rollback_returns_stale: bool,
    swap_before_install: Option<(PathBuf, PathBuf, PathBuf)>,
    #[cfg(windows)]
    windows_rename_refused: bool,
    barrier_in_install: Option<Arc<Barrier>>,
    barrier_in_auto_download: Option<Arc<Barrier>>,
}

struct MockHost {
    state: Mutex<MockHostState>,
    entered_install: AtomicBool,
    entered_auto_download: AtomicBool,
}

impl MockHost {
    fn new(snapshot: HostPackSnapshot) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(MockHostState {
                snapshot: Some(snapshot),
                ..Default::default()
            }),
            entered_install: AtomicBool::new(false),
            entered_auto_download: AtomicBool::new(false),
        })
    }
}

fn ready_gen(id: &str) -> InstalledPackGeneration {
    InstalledPackGeneration {
        generation_id: id.to_owned(),
        family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
        profile_id: INDIC_600M_EXT2_TE_PROFILE_ID.to_owned(),
        host_bundle_path: None,
        revision: Some("r1".to_owned()),
        verified_members: Vec::new(),
    }
}

fn sample_snapshot(state: HostPackReadinessState, op_id: Option<&str>) -> HostPackSnapshot {
    HostPackSnapshot {
        state,
        usable_generation: (state == HostPackReadinessState::Ready).then(|| ready_gen("gen-r1")),
        predecessor_usable: false,
        update_status: PackUpdateStatus::None,
        upgrade_error_code: None,
        metered_connection: MeteredConnectionState::Unmetered,
        metered_detection_supported: true,
        transfer: PackTransferEstimate::partial_model_only(Some(INDIC_600M_EXT2_MODEL_BYTES)),
        disk_used_bytes: if state == HostPackReadinessState::Ready {
            INDIC_600M_EXT2_MODEL_BYTES
        } else {
            0
        },
        reclaimable_bytes: if state == HostPackReadinessState::Ready {
            INDIC_600M_EXT2_MODEL_BYTES
        } else {
            0
        },
        peak_install_bytes: Some(1_400_000_000),
        shared_with_other_languages: false,
        shared_with_other_journals: false,
        rollback_available: false,
        notices_available: true,
        operation_id: op_id.map(str::to_owned),
        operation_epoch: 0,
        claim_epoch: None,
        reason_code: None,
    }
}

impl HostSpeechReadiness for MockHost {
    fn probe(&self, _demand: &PackDemand) -> HostPackSnapshot {
        let mut st = self.state.lock().unwrap();
        if let Some((orig, moved_aside, replacement)) = st.swap_before_install.take() {
            #[cfg(unix)]
            {
                fs::rename(&orig, &moved_aside).expect("move original root aside");
                fs::rename(&replacement, &orig).expect("move replacement into place");
            }
            #[cfg(windows)]
            {
                let _ = replacement;
                let err = fs::rename(&orig, &moved_aside)
                    .expect_err("Windows NTFS must refuse renaming a handle-pinned journal root");
                assert_eq!(err.kind(), std::io::ErrorKind::PermissionDenied);
                st.windows_rename_refused = true;
            }
        }
        st.snapshot.clone().unwrap_or_else(|| {
            HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES))
        })
    }

    fn ensure_demand(&self, demand: &PackDemand, claimant_id: &str) -> HostPackSnapshot {
        let mut st = self.state.lock().unwrap();
        st.ensure_demand_calls
            .push((demand.language_tag.clone(), claimant_id.to_owned()));
        st.snapshot.clone().unwrap_or_else(|| {
            HostPackSnapshot::dark_unsupported(Some(INDIC_600M_EXT2_MODEL_BYTES))
        })
    }

    fn acquire_generation_lease(
        &self,
        demand: &PackDemand,
    ) -> Result<GenerationLease, HostPackSnapshot> {
        Err(self.probe(demand))
    }
}

impl HostSpeechPackControl for MockHost {
    fn install(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        _allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        let (barrier, corrupt_path, result) = {
            let mut st = self.state.lock().unwrap();
            st.install_calls += 1;
            let barrier = st.barrier_in_install.take();
            let corrupt = st.corrupt_config_on_install.take();
            let res = st.install_result.take().unwrap_or_else(|| {
                Ok(sample_snapshot(
                    HostPackReadinessState::Downloading,
                    Some("op:1"),
                ))
            });
            (barrier, corrupt, res)
        };
        self.entered_install.store(true, Ordering::SeqCst);
        if let Some(barrier) = barrier {
            barrier.wait();
            barrier.wait();
        }
        if let Some(path) = corrupt_path {
            fs::write(&path, "{corrupt json").expect("corrupt config");
        }
        if let Ok(ref snap) = result {
            self.state.lock().unwrap().snapshot = Some(snap.clone());
        }
        result
    }

    fn cancel(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        expected_operation_id: &str,
    ) -> Result<SpeechPackCancelResult, SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.cancel_calls.push(expected_operation_id.to_owned());
        if st.cancel_on_rollback_returns_stale {
            return Err(SpeechPackControlError::StaleOperation);
        }
        if let Some(res) = st.cancel_result.take() {
            return res;
        }
        if expected_operation_id == "op:bogus" {
            return Err(SpeechPackControlError::InvalidOperationId);
        }
        if expected_operation_id == "op:999" {
            return Err(SpeechPackControlError::StaleOperation);
        }
        let snap = st
            .snapshot
            .clone()
            .unwrap_or_else(|| sample_snapshot(HostPackReadinessState::Suppressed, None));
        Ok(SpeechPackCancelResult {
            snapshot: snap,
            cancelled_update_only: false,
            idempotent_replay: false,
            operation_epoch: Some(1),
        })
    }

    fn retry(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
        _allow_metered: bool,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.retry_calls += 1;
        st.retry_result.take().unwrap_or_else(|| {
            Ok(sample_snapshot(
                HostPackReadinessState::Downloading,
                Some("op:5"),
            ))
        })
    }

    fn remove(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
    ) -> Result<SpeechPackRemoveResult, SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.remove_calls += 1;
        st.remove_result
            .take()
            .unwrap_or(Ok(SpeechPackRemoveResult {
                reclaimed_bytes: INDIC_600M_EXT2_MODEL_BYTES,
                deferred_reclaim: false,
                suppressed: true,
            }))
    }

    fn rollback(
        &self,
        _journal_binding_id: &str,
        _demand: &PackDemand,
    ) -> Result<HostPackSnapshot, SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.rollback_calls += 1;
        st.rollback_result
            .take()
            .unwrap_or_else(|| Ok(sample_snapshot(HostPackReadinessState::Ready, None)))
    }

    fn read_notices(
        &self,
        _demand: &PackDemand,
    ) -> Result<SpeechPackNoticeBundle, SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.notices_result
            .take()
            .unwrap_or(Ok(SpeechPackNoticeBundle {
                tag: "te".to_owned(),
                family_id: INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                generation_id: None,
                title: "IndicConformer 600M multilingual speech pack".to_owned(),
                text: "MIT License".to_owned(),
            }))
    }

    fn on_auto_download_changed(&self, journal_binding_id: &str, auto_download: bool) {
        let barrier = {
            let mut st = self.state.lock().unwrap();
            st.auto_download_events
                .push((journal_binding_id.to_owned(), auto_download));
            st.barrier_in_auto_download.take()
        };
        self.entered_auto_download.store(true, Ordering::SeqCst);
        if let Some(barrier) = barrier {
            barrier.wait();
            barrier.wait();
        }
    }

    fn pending_cold_cancel_receipts(
        &self,
        _journal_binding_id: &str,
    ) -> Result<Vec<PendingColdCancelReceipt>, SpeechPackControlError> {
        Ok(self.state.lock().unwrap().pending_receipts.clone())
    }

    fn acknowledge_cancel_receipt(
        &self,
        journal_binding_id: &str,
        language_tag: &str,
        operation_epoch: u64,
    ) -> Result<(), SpeechPackControlError> {
        let mut st = self.state.lock().unwrap();
        st.acknowledged_receipts.push((
            journal_binding_id.to_owned(),
            language_tag.to_owned(),
            operation_epoch,
        ));
        st.pending_receipts
            .retain(|r| !(r.language_tag == language_tag && r.operation_epoch == operation_epoch));
        Ok(())
    }
}

struct RecordingWakeSink {
    envelopes: Mutex<Vec<SpeechWakeEnvelope>>,
}

impl RecordingWakeSink {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            envelopes: Mutex::new(Vec::new()),
        })
    }
}

impl SpeechWakeSink for RecordingWakeSink {
    fn emit_wake(&self, envelope: &SpeechWakeEnvelope) -> Result<(), String> {
        self.envelopes.lock().unwrap().push(envelope.clone());
        Ok(())
    }
}

fn enrolled_telugu_service(host: Arc<MockHost>) -> SpeechPacksService {
    SpeechPacksService {
        catalog: ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::NotEnrolled),
        readiness: host.clone(),
        control: host,
        hosted_caps: HostedSpeechCapabilities::production_default(),
        wake_coordinator: Arc::new(SpeechWakeCoordinator::new()),
        wake_sink: Some(RecordingWakeSink::new()),
        os: "linux",
        arch: "x86_64",
    }
}

#[tokio::test]
async fn ac1_wire_parity_nullables_redaction_and_validation() {
    // 1. Dark default service: GET /notices/te -> 404 notices_unavailable, zero lock files created.
    let dark_dir = temp_journal(json!({"setup": {"completed_at": 1}}));
    let dark_app = crate::routes(dark_dir.path().to_path_buf());
    let (status, body) = send_json(
        &dark_app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason_code"], "notices_unavailable");
    assert!(
        !dark_dir
            .path()
            .join("health/speech-pack-policy.lock")
            .exists()
    );

    // 2. Enrolled Telugu journal: canonical wire shapes, nullables, validation, and redaction.
    let dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {"pilots": ["te"]}
    }));
    let binding = journal_binding_id_for(dir.path());
    let host = MockHost::new(sample_snapshot(HostPackReadinessState::Ready, None));
    let service = enrolled_telugu_service(host.clone());
    let target_use = TargetUseOwner::new(dir.path());
    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        target_use,
        LockOptions::default(),
        service,
    );

    // Nullable operation_id: null on 0-network local adoption install and intact retry.
    host.state.lock().unwrap().install_result =
        Some(Ok(sample_snapshot(HostPackReadinessState::Ready, None)));
    let (st, install_body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "allow_metered": false})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{install_body}");
    assert_eq!(install_body["status"], "ready");
    assert_eq!(install_body["tag"], "te");
    assert_eq!(install_body["suppressed"], false);
    assert_eq!(install_body["journal_binding_id"], binding);
    assert!(install_body["operation_id"].is_null());

    host.state.lock().unwrap().retry_result =
        Some(Ok(sample_snapshot(HostPackReadinessState::Ready, None)));
    let (st, retry_body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/retry",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{retry_body}");
    assert_eq!(retry_body["status"], "ready");
    assert_eq!(retry_body["usable_now"], true);
    assert_eq!(retry_body["update_status"], "none");
    assert!(retry_body["operation_id"].is_null());

    // Nullable generation_id: null in notices/{tag}.
    let (st, notices_body) = send_json(
        &app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{notices_body}");
    assert_eq!(notices_body["tag"], "te");
    assert_eq!(notices_body["family_id"], INDIC_600M_EXT2_FAMILY_ID);
    assert!(notices_body["generation_id"].is_null());
    assert_eq!(notices_body["text"], "MIT License");

    // Missing/blank expected_journal_binding_id across all 5 POST routes -> 400 invalid_request_value.
    for (route, payload) in [
        (
            "/app/settings/api/speech-packs/install",
            json!({"tag": "te", "expected_journal_binding_id": "  "}),
        ),
        (
            "/app/settings/api/speech-packs/cancel",
            json!({"tag": "te", "expected_journal_binding_id": "", "expected_operation_id": "op:1"}),
        ),
        (
            "/app/settings/api/speech-packs/retry",
            json!({"tag": "te", "expected_journal_binding_id": ""}),
        ),
        (
            "/app/settings/api/speech-packs/remove",
            json!({"tag": "te", "expected_journal_binding_id": "   "}),
        ),
        (
            "/app/settings/api/speech-packs/rollback",
            json!({"tag": "te", "expected_journal_binding_id": ""}),
        ),
    ] {
        let (st, body) = send_json(&app, Method::POST, route, Some(payload)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{route}: {body}");
        assert_eq!(body["reason_code"], "invalid_request_value", "{route}");
    }

    // Blank expected_operation_id on cancel -> 400 invalid_request_value.
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "  "})),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_request_value");

    // Baseline/unknown/dark tags -> 400 unsupported_language.
    for bad_tag in ["en-US", "zz", "hi", "id"] {
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({"tag": bad_tag, "expected_journal_binding_id": binding})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_tag}: {body}");
        assert_eq!(body["reason_code"], "unsupported_language", "{bad_tag}");
    }

    let (st, body) = send_json(
        &app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/id-ID",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "unsupported_language");

    // Redaction twin 1: HostSpeechPackControl::Unavailable containing secret path + foreign journal.
    let secret_path = "/Users/foreign-owner/PrivateJournalAlpha/cache/blob.bin";
    host.state.lock().unwrap().install_result = Some(Err(SpeechPackControlError::Unavailable(
        format!("failed reading {secret_path}"),
    )));
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "speech_pack_unavailable");
    let serialized = body.to_string();
    assert!(!serialized.contains("foreign-owner"), "{serialized}");
    assert!(!serialized.contains("PrivateJournalAlpha"), "{serialized}");

    // Redaction twin 2: Config/IO failure must never leak the real journal path into HTTP output.
    let leak_marker = dir.path().to_string_lossy().to_string();
    fs::write(dir.path().join("config/journal.json"), "{broken json").expect("corrupt config");
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/remove",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(body["reason_code"], "speech_pack_unavailable");
    assert!(!body.to_string().contains(&leak_marker), "{body}");
}

#[tokio::test]
async fn ac2_restore_mid_request_swap_fencing_and_read_only_convey() {
    // 1. Wrong expected_journal_binding_id across all 5 POST routes -> 409 journal_binding_mismatch.
    let dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {"pilots": ["te"]}
    }));
    let host = MockHost::new(sample_snapshot(
        HostPackReadinessState::Downloading,
        Some("op:1"),
    ));
    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        TargetUseOwner::new(dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host.clone()),
    );
    let wrong_binding = "0".repeat(64);
    for (route, payload) in [
        (
            "/app/settings/api/speech-packs/install",
            json!({"tag": "te", "expected_journal_binding_id": wrong_binding}),
        ),
        (
            "/app/settings/api/speech-packs/cancel",
            json!({"tag": "te", "expected_journal_binding_id": wrong_binding, "expected_operation_id": "op:1"}),
        ),
        (
            "/app/settings/api/speech-packs/retry",
            json!({"tag": "te", "expected_journal_binding_id": wrong_binding}),
        ),
        (
            "/app/settings/api/speech-packs/remove",
            json!({"tag": "te", "expected_journal_binding_id": wrong_binding}),
        ),
        (
            "/app/settings/api/speech-packs/rollback",
            json!({"tag": "te", "expected_journal_binding_id": wrong_binding}),
        ),
    ] {
        let (st, body) = send_json(&app, Method::POST, route, Some(payload)).await;
        assert_eq!(st, StatusCode::CONFLICT, "{route}: {body}");
        assert_eq!(body["reason_code"], "journal_binding_mismatch", "{route}");
    }
    assert!(!dir.path().join("health/speech-pack-policy.lock").exists());

    // 2. Pre-published whole-journal restore hold:
    //    - standalone routes_with_speech_packs -> 409 busy (zero writes)
    //    - convey-shell::router -> 302 /init (zero writes)
    let restore_dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {"pilots": ["te"]}
    }));
    let restore_binding = journal_binding_id_for(restore_dir.path());
    fs::create_dir_all(restore_dir.path().join("health")).unwrap();
    fs::write(
        restore_dir.path().join(WHOLE_JOURNAL_RESTORE_FILE),
        json!({"version": 1, "state": "restoring"}).to_string(),
    )
    .unwrap();
    let restore_app = routes_with_speech_packs(
        restore_dir.path().to_path_buf(),
        TargetUseOwner::new(restore_dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host.clone()),
    );
    let (st, body) = send_json(
        &restore_app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": restore_binding})),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "busy");
    assert!(
        !restore_dir
            .path()
            .join("health/speech-pack-policy.lock")
            .exists()
    );

    // Through convey-shell::router (import_route: None), session_gate intercepts with 302 /init.
    let shell_app = solstone_core_convey_shell::router(restore_dir.path().to_path_buf());
    let shell_resp = shell_app
        .oneshot(
            Request::post("/app/settings/api/speech-packs/install")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"tag": "te", "expected_journal_binding_id": restore_binding})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(shell_resp.status(), StatusCode::FOUND);
    assert_eq!(shell_resp.headers()["location"], "/init");

    // 3. Root swap with restore marker in swapped-in journal -> 409 journal_binding_mismatch
    //    (NEVER 409 busy!), zero control calls, zero writes/locks in swapped-in journal.
    let parent = tempfile::tempdir().unwrap();
    let live_path = parent.path().join("journal");
    let aside_path = parent.path().join("journal-old");
    let swapped_path = parent.path().join("journal-swapped");
    fs::create_dir_all(live_path.join("config")).unwrap();
    fs::write(
        live_path.join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(swapped_path.join("config")).unwrap();
    fs::create_dir_all(swapped_path.join("health")).unwrap();
    fs::write(
        swapped_path.join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    fs::write(
        swapped_path.join(WHOLE_JOURNAL_RESTORE_FILE),
        json!({"version": 1, "state": "restoring"}).to_string(),
    )
    .unwrap();
    let live_binding = journal_binding_id_for(&live_path);
    let swap_host = MockHost::new(sample_snapshot(
        HostPackReadinessState::Downloading,
        Some("op:1"),
    ));
    let swap_target = TargetUseOwner::new(&live_path);
    let swap_app = routes_with_speech_packs(
        live_path.clone(),
        swap_target,
        LockOptions::default(),
        enrolled_telugu_service(swap_host.clone()),
    );
    // Swap the canonical directory BEFORE hitting all 5 POST routes.
    fs::rename(&live_path, &aside_path).unwrap();
    fs::rename(&swapped_path, &live_path).unwrap();
    for (route, payload) in [
        (
            "/app/settings/api/speech-packs/install",
            json!({"tag": "te", "expected_journal_binding_id": live_binding}),
        ),
        (
            "/app/settings/api/speech-packs/cancel",
            json!({"tag": "te", "expected_journal_binding_id": live_binding, "expected_operation_id": "op:1"}),
        ),
        (
            "/app/settings/api/speech-packs/retry",
            json!({"tag": "te", "expected_journal_binding_id": live_binding}),
        ),
        (
            "/app/settings/api/speech-packs/remove",
            json!({"tag": "te", "expected_journal_binding_id": live_binding}),
        ),
        (
            "/app/settings/api/speech-packs/rollback",
            json!({"tag": "te", "expected_journal_binding_id": live_binding}),
        ),
    ] {
        let (st, body) = send_json(&swap_app, Method::POST, route, Some(payload)).await;
        assert_eq!(st, StatusCode::CONFLICT, "{route}: {body}");
        assert_eq!(
            body["reason_code"], "journal_binding_mismatch",
            "{route}: {body}"
        );
    }
    assert_eq!(swap_host.state.lock().unwrap().install_calls, 0);
    assert!(swap_host.state.lock().unwrap().cancel_calls.is_empty());
    assert_eq!(swap_host.state.lock().unwrap().retry_calls, 0);
    assert_eq!(swap_host.state.lock().unwrap().remove_calls, 0);
    assert_eq!(swap_host.state.lock().unwrap().rollback_calls, 0);
    assert!(!live_path.join("health/speech-pack-policy.lock").exists());

    // 4. Mid-request swap AFTER target_use.begin() and BEFORE control.install() -> 409 journal_binding_mismatch.
    let parent2 = tempfile::tempdir().unwrap();
    let live2 = parent2.path().join("journal");
    let aside2 = parent2.path().join("journal-old");
    let swapped2 = parent2.path().join("journal-swapped");
    for p in [&live2, &swapped2] {
        fs::create_dir_all(p.join("config")).unwrap();
        fs::write(
            p.join("config/journal.json"),
            json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
        )
        .unwrap();
    }
    let live2_binding = journal_binding_id_for(&live2);
    let mid_host = MockHost::new(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    mid_host.state.lock().unwrap().swap_before_install =
        Some((live2.clone(), aside2.clone(), swapped2.clone()));
    let mid_app = routes_with_speech_packs(
        live2.clone(),
        TargetUseOwner::new(&live2),
        LockOptions::default(),
        enrolled_telugu_service(mid_host.clone()),
    );
    let (st, body) = send_json(
        &mid_app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": live2_binding})),
    )
    .await;
    #[cfg(unix)]
    {
        assert_eq!(st, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "journal_binding_mismatch");
        assert_eq!(mid_host.state.lock().unwrap().install_calls, 0);
        assert!(
            !live2
                .join("health")
                .join("speech-pack-policy.lock")
                .exists()
        );
    }
    #[cfg(windows)]
    {
        assert!(mid_host.state.lock().unwrap().windows_rename_refused);
        assert_eq!(st, StatusCode::OK, "{body}");
        assert!(
            !swapped2
                .join("health")
                .join("speech-pack-policy.lock")
                .exists()
        );
    }

    // 5. Read-only Convey router: all 5 POST routes -> 405 read_only; GET notices stays read-only.
    let ro_dir = temp_journal(json!({"setup": {"completed_at": 1}}));
    let ro_binding = journal_binding_id_for(ro_dir.path());
    let ro_app =
        solstone_core_convey_shell::read_only_router(ro_dir.path().to_path_buf(), None, Vec::new());
    for route in [
        "/app/settings/api/speech-packs/install",
        "/app/settings/api/speech-packs/cancel",
        "/app/settings/api/speech-packs/retry",
        "/app/settings/api/speech-packs/remove",
        "/app/settings/api/speech-packs/rollback",
    ] {
        let resp = ro_app
            .clone()
            .oneshot(
                Request::post(route)
                    .header("host", "localhost")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"tag": "te", "expected_journal_binding_id": ro_binding, "expected_operation_id": "op:1"}).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::METHOD_NOT_ALLOWED, "{route}");
    }
    let notices_resp = ro_app
        .oneshot(
            Request::get("/app/settings/api/speech-packs/notices/te")
                .header("host", "localhost")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(notices_resp.status(), StatusCode::NOT_FOUND);
    assert!(
        !ro_dir
            .path()
            .join("health/speech-pack-policy.lock")
            .exists()
    );
}

#[tokio::test]
async fn ac3_cancel_correlation_update_race_interrupted_cold_cancel_and_lock_serialization() {
    let dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {
            "pilots": ["te"],
            "speech_packs": {"auto_download": true, "suppressed_languages": ["hi"]}
        }
    }));
    let binding = journal_binding_id_for(dir.path());
    let mut snap = sample_snapshot(HostPackReadinessState::Ready, Some("op:4"));
    snap.update_status = PackUpdateStatus::Downloading;
    let host = MockHost::new(snap.clone());
    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        TargetUseOwner::new(dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host.clone()),
    );

    // 1. Update cancel (Downloading & MeteredHold): 200 cancelled_update_only=true, suppressed=false,
    //    predecessor stays ready, suppressed_languages keeps only sibling "hi".
    for update_status in [PackUpdateStatus::Downloading, PackUpdateStatus::MeteredHold] {
        let mut s = sample_snapshot(HostPackReadinessState::Ready, None);
        s.update_status = PackUpdateStatus::None;
        host.state.lock().unwrap().snapshot = Some({
            let mut active = sample_snapshot(HostPackReadinessState::Ready, Some("op:4"));
            active.update_status = update_status;
            active
        });
        host.state.lock().unwrap().cancel_result = Some(Ok(SpeechPackCancelResult {
            snapshot: s,
            cancelled_update_only: true,
            idempotent_replay: false,
            operation_epoch: Some(4),
        }));
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/app/settings/api/speech-packs/cancel",
            Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:4"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{body}");
        assert_eq!(body["cancelled_update_only"], true);
        assert_eq!(body["suppressed"], false);
        let cfg = read_disk_config(dir.path());
        assert_eq!(
            cfg["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["hi"])
        );
    }

    // 2. Delayed update-cancel (op:4 vs op:6) -> 409 stale_operation, zero writes.
    //    Unparseable "op:bogus" -> 400 invalid_request_value; mismatched "op:999" -> 409 stale_operation.
    host.state.lock().unwrap().cancel_result = Some(Err(SpeechPackControlError::StaleOperation));
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:4"})),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["reason_code"], "stale_operation");

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:bogus"})),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_request_value");

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:999"})),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["reason_code"], "stale_operation");

    // 3. Cold cancel across Downloading, Verifying, OfflineRetrying, MeteredHold -> writes "te"
    //    preserving sibling "hi", and acknowledges receipt.
    for (idx, state) in [
        HostPackReadinessState::Downloading,
        HostPackReadinessState::Verifying,
        HostPackReadinessState::OfflineRetrying,
        HostPackReadinessState::MeteredHold,
    ]
    .into_iter()
    .enumerate()
    {
        let epoch = (idx + 10) as u64;
        fs::write(
            dir.path().join("config/journal.json"),
            json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "pilots": ["te"],
                    "speech_packs": {"auto_download": true, "suppressed_languages": ["hi"]}
                }
            })
            .to_string(),
        )
        .unwrap();
        host.state.lock().unwrap().snapshot =
            Some(sample_snapshot(state, Some(&format!("op:{epoch}"))));
        host.state.lock().unwrap().cancel_result = Some(Ok(SpeechPackCancelResult {
            snapshot: sample_snapshot(HostPackReadinessState::Suppressed, None),
            cancelled_update_only: false,
            idempotent_replay: false,
            operation_epoch: Some(epoch),
        }));
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/app/settings/api/speech-packs/cancel",
            Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": format!("op:{epoch}")})),
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{state:?}: {body}");
        assert_eq!(body["cancelled_update_only"], false);
        assert_eq!(body["suppressed"], true);
        let cfg = read_disk_config(dir.path());
        assert_eq!(
            cfg["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["hi", "te"])
        );
        assert!(host.state.lock().unwrap().acknowledged_receipts.contains(&(
            binding.clone(),
            "te".to_owned(),
            epoch
        )));
    }

    // 4. Interrupted cold-cancel duplicate replay finishes writing portable suppression + acks.
    fs::write(
        dir.path().join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().cancel_result = Some(Ok(SpeechPackCancelResult {
        snapshot: sample_snapshot(HostPackReadinessState::Suppressed, None),
        cancelled_update_only: false,
        idempotent_replay: true,
        operation_epoch: Some(21),
    }));
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:21"})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(body["idempotent_replay"], true);
    assert_eq!(body["suppressed"], true);
    assert_eq!(
        read_disk_config(dir.path())["transcribe"]["speech_packs"]["suppressed_languages"],
        json!(["te"])
    );

    // 5. Cross-store lock serialization twin: request A pauses inside control.install() holding
    //    real bound health/speech-pack-policy.lock; request B blocks BEFORE entering control.cancel().
    let barrier = Arc::new(Barrier::new(2));
    host.state.lock().unwrap().barrier_in_install = Some(barrier.clone());
    host.entered_install.store(false, Ordering::SeqCst);
    let cancel_count_before = host.state.lock().unwrap().cancel_calls.len();

    let app_a = app.clone();
    let binding_a = binding.clone();
    let task_a = tokio::spawn(async move {
        send_json(
            &app_a,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({"tag": "te", "expected_journal_binding_id": binding_a})),
        )
        .await
    });

    // Wait until A is inside control.install() (holding health/speech-pack-policy.lock).
    let barrier_wait = barrier.clone();
    tokio::task::spawn_blocking(move || barrier_wait.wait())
        .await
        .unwrap();
    assert!(host.entered_install.load(Ordering::SeqCst));

    let app_b = app.clone();
    let binding_b = binding.clone();
    let task_b = tokio::spawn(async move {
        send_json(
            &app_b,
            Method::POST,
            "/app/settings/api/speech-packs/cancel",
            Some(json!({"tag": "te", "expected_journal_binding_id": binding_b, "expected_operation_id": "op:1"})),
        )
        .await
    });

    // Give B time to reach the bound policy lock and verify it has NOT entered control.cancel().
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    assert_eq!(
        host.state.lock().unwrap().cancel_calls.len(),
        cancel_count_before,
        "request B must wait on health/speech-pack-policy.lock before entering control.cancel()"
    );

    // Release A so both complete cleanly.
    tokio::task::spawn_blocking(move || barrier.wait())
        .await
        .unwrap();
    let (st_a, _) = task_a.await.unwrap();
    let (st_b, _) = task_b.await.unwrap();
    assert_eq!(st_a, StatusCode::OK);
    assert_eq!(st_b, StatusCode::OK);
    assert_eq!(
        host.state.lock().unwrap().cancel_calls.len(),
        cancel_count_before + 1
    );
}

#[tokio::test]
async fn ac4_install_ordering_3case_rollback_pending_receipts_lane_switch_and_auto_download() {
    let dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {
            "pilots": ["te"],
            "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}
        }
    }));
    let binding = journal_binding_id_for(dir.path());
    let host = MockHost::new(sample_snapshot(HostPackReadinessState::MeteredHold, None));
    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        TargetUseOwner::new(dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host.clone()),
    );

    // 1. Refused POST /install leaves suppressed_languages intact AND materializes+acks pending receipt.
    host.state
        .lock()
        .unwrap()
        .pending_receipts
        .push(PendingColdCancelReceipt {
            language_tag: "te".to_owned(),
            operation_id: "op:3".to_owned(),
            operation_epoch: 3,
        });
    for (err, expected_status, expected_code) in [
        (
            SpeechPackControlError::MeteredHold,
            StatusCode::CONFLICT,
            "metered_hold",
        ),
        (
            SpeechPackControlError::LowDisk {
                free_space_bytes: Some(100),
                required_space_bytes: Some(1000),
            },
            StatusCode::CONFLICT,
            "low_disk",
        ),
        (SpeechPackControlError::Busy, StatusCode::CONFLICT, "busy"),
        (
            SpeechPackControlError::Unavailable("disk error".into()),
            StatusCode::SERVICE_UNAVAILABLE,
            "speech_pack_unavailable",
        ),
    ] {
        host.state.lock().unwrap().install_result = Some(Err(err));
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
        )
        .await;
        assert_eq!(st, expected_status, "{body}");
        assert_eq!(body["reason_code"], expected_code);
        assert_eq!(
            read_disk_config(dir.path())["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"])
        );
    }
    assert!(host.state.lock().unwrap().pending_receipts.is_empty());
    assert!(host.state.lock().unwrap().acknowledged_receipts.contains(&(
        binding.clone(),
        "te".to_owned(),
        3
    )));

    // 2. 3-case rollback on step-4 config-write failure after control.install commits:
    //    Case (a): pre_existing_usable == true + operation_id: Some("op:10") -> cancels ONLY op:10, NEVER removes!
    fs::write(
        dir.path().join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot =
        Some(sample_snapshot(HostPackReadinessState::Ready, None));
    host.state.lock().unwrap().remove_calls = 0;
    host.state.lock().unwrap().cancel_calls.clear();
    let mut update_snap = sample_snapshot(HostPackReadinessState::Ready, Some("op:10"));
    update_snap.update_status = PackUpdateStatus::Downloading;
    host.state.lock().unwrap().install_result = Some(Ok(update_snap));
    host.state.lock().unwrap().corrupt_config_on_install =
        Some(dir.path().join("config/journal.json"));
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{body}");
    assert_eq!(
        host.state.lock().unwrap().cancel_calls,
        vec!["op:10".to_owned()]
    );
    assert_eq!(
        host.state.lock().unwrap().remove_calls,
        0,
        "must NEVER remove pre-existing usable pack"
    );

    //    Case (b): !pre_existing_usable + operation_id: None (0-network adoption) -> removes new claim!
    fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"], "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}}
        })
        .to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot =
        Some(sample_snapshot(HostPackReadinessState::Suppressed, None));
    host.state.lock().unwrap().remove_calls = 0;
    host.state.lock().unwrap().cancel_calls.clear();
    host.state.lock().unwrap().install_result =
        Some(Ok(sample_snapshot(HostPackReadinessState::Ready, None)));
    host.state.lock().unwrap().corrupt_config_on_install =
        Some(dir.path().join("config/journal.json"));
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert!(host.state.lock().unwrap().cancel_calls.is_empty());
    assert_eq!(host.state.lock().unwrap().remove_calls, 1);

    //    Case (c): !pre_existing_usable + operation_id: Some("op:11") where cancel returns StaleOperation -> removes!
    fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"], "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}}
        })
        .to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot =
        Some(sample_snapshot(HostPackReadinessState::Suppressed, None));
    host.state.lock().unwrap().remove_calls = 0;
    host.state.lock().unwrap().cancel_calls.clear();
    host.state.lock().unwrap().cancel_on_rollback_returns_stale = true;
    host.state.lock().unwrap().install_result = Some(Ok(sample_snapshot(
        HostPackReadinessState::Downloading,
        Some("op:11"),
    )));
    host.state.lock().unwrap().corrupt_config_on_install =
        Some(dir.path().join("config/journal.json"));
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        host.state.lock().unwrap().cancel_calls,
        vec!["op:11".to_owned()]
    );
    assert_eq!(host.state.lock().unwrap().remove_calls, 1);
    host.state.lock().unwrap().cancel_on_rollback_returns_stale = false;

    // 3. POST /retry and POST /rollback materialize pending cold-cancel receipts first and refuse
    //    with zero host mutations.
    fs::write(
        dir.path().join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().retry_calls = 0;
    host.state.lock().unwrap().rollback_calls = 0;
    host.state
        .lock()
        .unwrap()
        .pending_receipts
        .push(PendingColdCancelReceipt {
            language_tag: "te".to_owned(),
            operation_id: "op:31".to_owned(),
            operation_epoch: 31,
        });
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/retry",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["reason_code"], "invalid_request_value");
    assert_eq!(host.state.lock().unwrap().retry_calls, 0);
    assert_eq!(
        read_disk_config(dir.path())["transcribe"]["speech_packs"]["suppressed_languages"],
        json!(["te"])
    );

    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/rollback",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT, "{body}");
    assert_eq!(body["reason_code"], "rollback_unavailable");
    assert_eq!(host.state.lock().unwrap().rollback_calls, 0);

    // 4. Lane-switch twin: on Confidential lane with existing pack, cancel/remove/rollback work
    //    while install/retry fail closed with 400 unsupported_language.
    fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": {"completed_at": 1},
            "providers": {"active": {"provider": "spp"}},
            "services": {"confidential": {"account_id": "acct-test"}},
            "transcribe": {"pilots": ["te"], "confidential_audio": true}
        })
        .to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot = Some(sample_snapshot(
        HostPackReadinessState::Downloading,
        Some("op:40"),
    ));
    for blocked in [
        "/app/settings/api/speech-packs/install",
        "/app/settings/api/speech-packs/retry",
    ] {
        let (st, body) = send_json(
            &app,
            Method::POST,
            blocked,
            Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{blocked}: {body}");
        assert_eq!(body["reason_code"], "unsupported_language");
    }
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/rollback",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/cancel",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "expected_operation_id": "op:40"})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // 5. POST /remove returns reclaimed_bytes: 0 when shared and deferred_reclaim: true when leased.
    host.state.lock().unwrap().remove_result = Some(Ok(SpeechPackRemoveResult {
        reclaimed_bytes: 0,
        deferred_reclaim: true,
        suppressed: true,
    }));
    let (st, body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/remove",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(body["reclaimed_bytes"], 0);
    assert_eq!(body["deferred_reclaim"], true);
    assert_eq!(body["suppressed"], true);

    // 6. GET /notices/te tamper returns 503 speech_pack_unavailable.
    host.state.lock().unwrap().notices_result = Some(Err(SpeechPackControlError::Unavailable(
        "sha256 mismatch".into(),
    )));
    let (st, body) = send_json(
        &app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["reason_code"], "speech_pack_unavailable");

    // 7. PUT and POST /app/settings/api/config auto_download wire-through + waiting intent demand.
    fs::write(
        dir.path().join("config/journal.json"),
        json!({"setup": {"completed_at": 1}, "transcribe": {"pilots": ["te"]}}).to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot = Some(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    host.state.lock().unwrap().auto_download_events.clear();
    host.state.lock().unwrap().ensure_demand_calls.clear();

    // true -> false via PUT triggers on_auto_download_changed(binding, false) and keeps suppressed empty.
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": false}}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        host.state.lock().unwrap().auto_download_events,
        vec![(binding.clone(), false)]
    );

    // false -> true via POST with ZERO waiting intents triggers on_auto_download_changed(true)
    // even though default policy prunes transcribe.speech_packs, and calls ZERO ensure_demand.
    let (st, _) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": true}}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        host.state.lock().unwrap().auto_download_events,
        vec![(binding.clone(), false), (binding.clone(), true)]
    );
    assert!(host.state.lock().unwrap().ensure_demand_calls.is_empty());

    // Now create a real waiting unsuppressed Telugu audio intent, flip off -> on, and verify ensure_demand fires!
    let seg_dir = dir.path().join("chronicle/20260812/field/120000_60");
    fs::create_dir_all(&seg_dir).unwrap();
    let wav_path = seg_dir.join("audio.wav");
    fs::write(&wav_path, b"RIFF0000WAVEfmt ").unwrap();
    let digest = hash_raw_file(&wav_path).unwrap();
    let unit = unit_for_segment_raw("20260812", "field", "120000_60", "audio.wav", false).unwrap();
    bind_intent_at_admission(
        dir.path(),
        &unit,
        "audio.wav",
        &digest.sha256,
        digest.size,
        "te",
        SpeechLanguageOrigin::ExplicitSetting,
    )
    .unwrap();

    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": false}}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": true}}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        host.state.lock().unwrap().ensure_demand_calls.len(),
        1,
        "unsuppressed waiting intent must trigger ensure_demand on false -> true"
    );
    assert_eq!(host.state.lock().unwrap().ensure_demand_calls[0].0, "te");

    // 8. POST /install (allow_metered: false) with "te" suppressed AND already-sealed local bytes
    //    on a Metered host lifts opt-out and adopts locally with 0 network bytes (operation_id: null).
    fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"], "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}}
        })
        .to_string(),
    )
    .unwrap();
    let mut metered_sealed = sample_snapshot(HostPackReadinessState::Ready, None);
    metered_sealed.metered_connection = MeteredConnectionState::Metered;
    host.state.lock().unwrap().snapshot = Some(metered_sealed.clone());
    host.state.lock().unwrap().install_result = Some(Ok(metered_sealed));
    let (st, adopt_body) = send_json(
        &app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": binding, "allow_metered": false})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{adopt_body}");
    assert_eq!(adopt_body["status"], "ready");
    assert_eq!(adopt_body["usable_now"], true);
    assert_eq!(adopt_body["suppressed"], false);
    assert!(adopt_body["operation_id"].is_null());
    assert!(
        read_disk_config(dir.path())["transcribe"]
            .get("speech_packs")
            .is_none(),
        "clearing sole opt-out on default auto_download prunes transcribe.speech_packs cleanly"
    );

    // 9. auto_download false -> true when the ONLY waiting intent is suppressed triggers ZERO ensure_demand.
    fs::write(
        dir.path().join("config/journal.json"),
        json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"], "speech_packs": {"auto_download": false, "suppressed_languages": ["te"]}}
        })
        .to_string(),
    )
    .unwrap();
    host.state.lock().unwrap().snapshot = Some(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    host.state.lock().unwrap().ensure_demand_calls.clear();
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": true}}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        host.state.lock().unwrap().ensure_demand_calls.is_empty(),
        "suppressed waiting intent must NOT trigger ensure_demand"
    );

    // 10. Concurrent auto_download false / true toggles serialize under health/speech-pack-policy.lock
    //     so the last host notification matches the final disk state.
    let barrier = Arc::new(Barrier::new(2));
    host.state.lock().unwrap().auto_download_events.clear();
    host.state.lock().unwrap().barrier_in_auto_download = Some(barrier.clone());
    host.entered_auto_download.store(false, Ordering::SeqCst);

    let app_off = app.clone();
    let task_off = tokio::spawn(async move {
        send_json(
            &app_off,
            Method::PUT,
            "/app/settings/api/config",
            Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": false}}})),
        )
        .await
    });
    let barrier_wait = barrier.clone();
    tokio::task::spawn_blocking(move || barrier_wait.wait())
        .await
        .unwrap();
    assert!(host.entered_auto_download.load(Ordering::SeqCst));

    let app_on = app.clone();
    let task_on = tokio::spawn(async move {
        send_json(
            &app_on,
            Method::POST,
            "/app/settings/api/config",
            Some(
                json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": true}}}),
            ),
        )
        .await
    });
    tokio::time::sleep(std::time::Duration::from_millis(80)).await;
    assert_eq!(
        host.state.lock().unwrap().auto_download_events.len(),
        1,
        "second auto_download toggle must wait on health/speech-pack-policy.lock"
    );

    tokio::task::spawn_blocking(move || barrier.wait())
        .await
        .unwrap();
    let (st_off, _) = task_off.await.unwrap();
    let (st_on, _) = task_on.await.unwrap();
    assert_eq!(st_off, StatusCode::OK);
    assert_eq!(st_on, StatusCode::OK);
    let final_disk_auto =
        read_disk_config(dir.path())["transcribe"]["speech_packs"]["auto_download"]
            .as_bool()
            .unwrap_or(true);
    let last_event_auto = host
        .state
        .lock()
        .unwrap()
        .auto_download_events
        .last()
        .unwrap()
        .1;
    assert_eq!(last_event_auto, final_disk_auto);
}

#[tokio::test]
async fn ac5_per_tag_pilots_atomic_config_refusal_and_multi_pilot_isolation() {
    let dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "identity": {"language": "en-US"},
        "transcribe": {"backend": "parakeet", "pilots": ["te"]}
    }));
    let host = MockHost::new(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    let mut service = enrolled_telugu_service(host);
    // Two compiled LocalPilot languages ("te" and "my"), neither globally enrolled.
    service.catalog = service
        .catalog
        .with_language_release_state("my", ReleaseOfferState::LocalPilot);

    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        TargetUseOwner::new(dir.path()),
        LockOptions::default(),
        service,
    );

    // 1. Atomic refusal on PUT and POST sending pilots alongside valid backend change.
    for method in [Method::PUT, Method::POST] {
        let (st, body) = send_json(
            &app,
            method.clone(),
            "/app/settings/api/config",
            Some(json!({
                "section": "transcribe",
                "data": {"pilots": ["te", "my"], "backend": "parakeet-cpp"}
            })),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{method:?}: {body}");
        assert_eq!(body["reason_code"], "invalid_config_value");
        let on_disk = read_disk_config(dir.path());
        assert_eq!(on_disk["transcribe"]["backend"], "parakeet");
        assert_eq!(on_disk["transcribe"]["pilots"], json!(["te"]));
    }

    // 2. GET /app/settings/api/config and GET /app/settings/api/transcribe omit `pilots` from config,
    //    while exposing "te" as selectable pilot_enrolled and keeping "my" strictly pilot_dark.
    let (st, cfg_body) = send_json(&app, Method::GET, "/app/settings/api/config", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(cfg_body["transcribe"].get("pilots").is_none());

    let (st, tr_body) = send_json(&app, Method::GET, "/app/settings/api/transcribe", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(tr_body["config"].get("pilots").is_none());
    let options = tr_body["speech_language"]["options"].as_array().unwrap();
    let option_tags: BTreeSet<&str> = options.iter().filter_map(|o| o["tag"].as_str()).collect();
    assert!(
        option_tags.contains("te"),
        "enrolled te must be selectable even with en-US identity"
    );
    assert!(
        !option_tags.contains("my"),
        "unenrolled my must stay pilot_dark"
    );

    // 3. Saving transcribe.language = "te" succeeds and preserves operator-seeded transcribe.pilots;
    //    saving transcribe.language = "my" is refused with 400 invalid_config_value.
    let (st, _) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"language": "te"}})),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let on_disk = read_disk_config(dir.path());
    assert_eq!(on_disk["transcribe"]["language"], "te");
    assert_eq!(on_disk["transcribe"]["pilots"], json!(["te"]));

    let (st, body) = send_json(
        &app,
        Method::PUT,
        "/app/settings/api/config",
        Some(json!({"section": "transcribe", "data": {"language": "my"}})),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    assert_eq!(body["reason_code"], "invalid_config_value");

    // 4. Absent transcribe.pilots keeps identity.language == "te" strictly dark!
    let unenrolled_dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "identity": {"language": "te"}
    }));
    let host2 = MockHost::new(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    let unenrolled_app = routes_with_speech_packs(
        unenrolled_dir.path().to_path_buf(),
        TargetUseOwner::new(unenrolled_dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host2),
    );
    let (st, tr_dark) = send_json(
        &unenrolled_app,
        Method::GET,
        "/app/settings/api/transcribe",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(tr_dark.get("speech_language").is_none());
    assert!(tr_dark.get("speech_packs").is_none());
}

#[tokio::test]
async fn part_b1_strict_corrupt_config_dark_notices_and_cold_immediate_failure_truthful_suppressed()
{
    // 1. Strict corrupt transcribe.speech_packs fails closed on install, retry, rollback, and PUT /config
    //    without overwriting the corrupt config file on disk.
    let corrupt_body = r#"{"setup":{"completed_at":1},"transcribe":{"pilots":["te"],"speech_packs":{"auto_download":"bad","suppressed_languages":["te"]}}}"#;
    let dir = TempDir::new().unwrap();
    fs::create_dir_all(dir.path().join("config")).unwrap();
    fs::create_dir_all(dir.path().join("health")).unwrap();
    fs::write(dir.path().join("config/journal.json"), corrupt_body).unwrap();
    let binding = journal_binding_id_for(dir.path());
    let host = MockHost::new(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    let app = routes_with_speech_packs(
        dir.path().to_path_buf(),
        TargetUseOwner::new(dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(host.clone()),
    );

    for (method, path, payload) in [
        (
            Method::POST,
            "/app/settings/api/speech-packs/install",
            json!({"tag": "te", "expected_journal_binding_id": binding}),
        ),
        (
            Method::POST,
            "/app/settings/api/speech-packs/retry",
            json!({"tag": "te", "expected_journal_binding_id": binding}),
        ),
        (
            Method::POST,
            "/app/settings/api/speech-packs/rollback",
            json!({"tag": "te", "expected_journal_binding_id": binding}),
        ),
        (
            Method::PUT,
            "/app/settings/api/config",
            json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": false}}}),
        ),
    ] {
        let (st, _) = send_json(&app, method, path, Some(payload)).await;
        assert!(
            !st.is_success(),
            "corrupt speech_packs must fail closed on {path}, got {st}"
        );
        assert_eq!(
            fs::read_to_string(dir.path().join("config/journal.json")).unwrap(),
            corrupt_body,
            "{path} must never overwrite corrupt journal.json"
        );
    }

    // 2. Dark and PilotDark journals both return 404 notices_unavailable on GET /notices/te,
    //    while enrolled PilotEnrolled returns 200.
    let dark_dir = temp_journal(json!({"setup": {"completed_at": 1}}));
    let dark_host = MockHost::new(sample_snapshot(
        HostPackReadinessState::NotInstalledAuto,
        None,
    ));
    let mut dark_service = enrolled_telugu_service(dark_host.clone());
    dark_service.catalog = ReleaseCatalog::default();
    let dark_app = routes_with_speech_packs(
        dark_dir.path().to_path_buf(),
        TargetUseOwner::new(dark_dir.path()),
        LockOptions::default(),
        dark_service,
    );
    let (st, body) = send_json(
        &dark_app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND, "dark notices: {body}");
    assert_eq!(body["reason_code"], "notices_unavailable");

    let pilot_dark_dir = temp_journal(json!({"setup": {"completed_at": 1}}));
    let pilot_dark_app = routes_with_speech_packs(
        pilot_dark_dir.path().to_path_buf(),
        TargetUseOwner::new(pilot_dark_dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(dark_host.clone()),
    );
    let (st, body) = send_json(
        &pilot_dark_app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND, "pilot_dark notices: {body}");
    assert_eq!(body["reason_code"], "notices_unavailable");

    let enrolled_dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {"pilots": ["te"]}
    }));
    let enrolled_app = routes_with_speech_packs(
        enrolled_dir.path().to_path_buf(),
        TargetUseOwner::new(enrolled_dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(dark_host),
    );
    let (st, body) = send_json(
        &enrolled_app,
        Method::GET,
        "/app/settings/api/speech-packs/notices/te",
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "enrolled notices: {body}");
    assert_eq!(body["tag"], "te");

    // 3. Cold immediate terminal failure on suppressed journal preserves suppressed_languages AND
    //    reports truthful "suppressed": true matching disk.
    let fail_dir = temp_journal(json!({
        "setup": {"completed_at": 1},
        "transcribe": {
            "pilots": ["te"],
            "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}
        }
    }));
    let fail_binding = journal_binding_id_for(fail_dir.path());
    let fail_host = MockHost::new(sample_snapshot(HostPackReadinessState::FailedRuntime, None));
    fail_host.state.lock().unwrap().install_result = Some(Ok(sample_snapshot(
        HostPackReadinessState::FailedRuntime,
        None,
    )));
    let fail_app = routes_with_speech_packs(
        fail_dir.path().to_path_buf(),
        TargetUseOwner::new(fail_dir.path()),
        LockOptions::default(),
        enrolled_telugu_service(fail_host),
    );
    let (st, body) = send_json(
        &fail_app,
        Method::POST,
        "/app/settings/api/speech-packs/install",
        Some(json!({"tag": "te", "expected_journal_binding_id": fail_binding})),
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(body["status"], "failed_runtime");
    assert_eq!(body["suppressed"], true);
    assert_eq!(
        read_disk_config(fail_dir.path())["transcribe"]["speech_packs"]["suppressed_languages"],
        json!(["te"])
    );
}

#[cfg(all(test, feature = "full-tests"))]
#[cfg(all(
    feature = "runtime-fetch-test",
    any(target_os = "linux", target_os = "macos", windows)
))]
mod part_b1_live_host_tests {
    use super::*;
    use std::collections::BTreeMap;
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::thread;
    use std::time::Duration;

    use sha2::{Digest, Sha256};
    use solstone_core_speech_packs as sp;
    use solstone_core_system::speech_routing::{
        LiveHostSpeechPackService, MeteredConnectionState, SpeechWakeEnvelope, SpeechWakeSink,
        reconcile_journal_speech_state,
    };

    struct StaticOrigin {
        base_url: String,
        stop: Arc<AtomicBool>,
        requests: Arc<std::sync::atomic::AtomicUsize>,
        handle: Option<thread::JoinHandle<()>>,
    }

    impl StaticOrigin {
        fn start(files: BTreeMap<String, Vec<u8>>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            listener.set_nonblocking(true).unwrap();
            let addr = listener.local_addr().unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let requests = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let st = Arc::clone(&stop);
            let reqs = Arc::clone(&requests);
            let handle = thread::spawn(move || {
                while !st.load(Ordering::Acquire) {
                    match listener.accept() {
                        Ok((mut stream, _)) => {
                            let files_c = files.clone();
                            let reqs_c = Arc::clone(&reqs);
                            thread::spawn(move || {
                                let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
                                let mut buf = [0u8; 4096];
                                let Ok(n) = stream.read(&mut buf) else {
                                    return;
                                };
                                reqs_c.fetch_add(1, Ordering::AcqRel);
                                let req = String::from_utf8_lossy(&buf[..n]);
                                let path = req
                                    .lines()
                                    .next()
                                    .unwrap_or("")
                                    .split_whitespace()
                                    .nth(1)
                                    .unwrap_or("/")
                                    .trim_start_matches('/')
                                    .to_owned();
                                let Some(body) = files_c.get(&path) else {
                                    let _ = stream.write_all(
                                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                                    );
                                    return;
                                };
                                let hdr = format!(
                                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                                    body.len()
                                );
                                let _ = stream.write_all(hdr.as_bytes());
                                let _ = stream.write_all(body);
                            });
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            thread::sleep(Duration::from_millis(10));
                        }
                        Err(_) => break,
                    }
                }
            });
            Self {
                base_url: format!("http://127.0.0.1:{}", addr.port()),
                stop,
                requests,
                handle: Some(handle),
            }
        }

        fn requests(&self) -> usize {
            self.requests.load(Ordering::Acquire)
        }
    }

    impl Drop for StaticOrigin {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            if let Some(h) = self.handle.take() {
                let _ = h.join();
            }
        }
    }

    struct NoopSink;
    impl SpeechWakeSink for NoopSink {
        fn emit_wake(&self, _envelope: &SpeechWakeEnvelope) -> Result<(), String> {
            Ok(())
        }
    }

    fn make_recipe(revision: &str, weights: &[u8]) -> (String, BTreeMap<String, Vec<u8>>) {
        let sha = |b: &[u8]| format!("{:x}", Sha256::digest(b));
        let notice = sp::INDIC_600M_EXT2_R1_NOTICE_BYTES.to_vec();
        let tokens = b"0 <blk>\n1 a\n".to_vec();
        let graph_te = format!("te-{revision}").into_bytes();
        let graph_hi = format!("hi-{revision}").into_bytes();
        let unit = "speech-pack-indic-600m-ext2";
        let mut files = BTreeMap::new();
        files.insert(
            format!("assets/{unit}/{revision}/weights.bin"),
            weights.to_vec(),
        );
        files.insert(
            format!("assets/{unit}/{revision}/te.onnx"),
            graph_te.clone(),
        );
        files.insert(
            format!("assets/{unit}/{revision}/hi.onnx"),
            graph_hi.clone(),
        );
        files.insert(
            format!("assets/{unit}/{revision}/tokens.txt"),
            tokens.clone(),
        );
        files.insert(
            format!("assets/{unit}/{revision}/NOTICE.txt"),
            notice.clone(),
        );
        let toml = format!(
            r#"
schema = 1
unit = "{unit}"
family_id = "indic-600m-ext2"
revision = "{revision}"
upstream_repo = "example/indic"
upstream_revision = "rev-{revision}"
adapter = "sherpa-nemo-ctc-v1"
helper_protocol = "speech-worker-v1"
sample_rate_hz = 16000
max_window_samples = 480000

[[profiles]]
profile_id = "indic-600m-ext2-r1-te"
language_tag = "te"
graph_member = "te.onnx"

[[profiles]]
profile_id = "indic-600m-ext2-r1-hi"
language_tag = "hi"
graph_member = "hi.onnx"

[[members]]
filename = "weights.bin"
role = "weights"
origin_key = "assets/{unit}/{revision}/weights.bin"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "te.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/te.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "hi.onnx"
role = "model_graph"
origin_key = "assets/{unit}/{revision}/hi.onnx"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "tokens.txt"
role = "tokenizer"
origin_key = "assets/{unit}/{revision}/tokens.txt"
size_bytes = {}
sha256 = "{}"

[[members]]
filename = "NOTICE.txt"
role = "notice"
origin_key = "assets/{unit}/{revision}/NOTICE.txt"
size_bytes = {}
sha256 = "{}"
"#,
            weights.len(),
            sha(weights),
            graph_te.len(),
            sha(&graph_te),
            graph_hi.len(),
            sha(&graph_hi),
            tokens.len(),
            sha(&tokens),
            notice.len(),
            sha(&notice),
        );
        (toml, files)
    }

    fn settings_service_from_live(
        live: Arc<LiveHostSpeechPackService>,
        catalog: ReleaseCatalog,
    ) -> SpeechPacksService {
        SpeechPacksService {
            catalog,
            readiness: live.clone(),
            control: live.clone(),
            hosted_caps: HostedSpeechCapabilities::production_default(),
            wake_coordinator: live.wake_coordinator().clone(),
            wake_sink: Some(live.wake_sink().clone()),
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
        }
    }

    #[tokio::test]
    async fn ac4_3_put_config_auto_download_false_to_true_no_deadlock_and_outbox_first() {
        let dir = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {
                "pilots": ["te", "hi"],
                "speech_packs": {"auto_download": false}
            }
        }));
        // Seed waiting intents for both "te" (has pending cold-cancel receipt) and "hi" (unsuppressed).
        for (raw, lang) in [("clip_te.wav", "te"), ("clip_hi.wav", "hi")] {
            let seg = dir.path().join("chronicle/20261208/field/090000_300");
            fs::create_dir_all(&seg).unwrap();
            let raw_path = seg.join(raw);
            fs::write(&raw_path, b"RIFF0000WAVEfmt ").unwrap();
            let digest = solstone_core_system::speech_routing::hash_raw_file(&raw_path).unwrap();
            let unit = solstone_core_system::speech_routing::unit_for_segment_raw(
                "20261208",
                "field",
                "090000_300",
                raw,
                false,
            )
            .unwrap();
            solstone_core_system::speech_routing::bind_intent_at_admission(
                dir.path(),
                &unit,
                raw,
                &digest.sha256,
                digest.size,
                lang,
                solstone_core_journal_config::speech_language::SpeechLanguageOrigin::ExplicitSetting,
            )
            .unwrap();
        }

        let (toml, files) = make_recipe("r1", b"weights-ac43");
        let server = StaticOrigin::start(files);
        let host_tmp = TempDir::new().unwrap();
        let catalog = ReleaseCatalog::default()
            .with_language_release_state("te", ReleaseOfferState::LocalPilot)
            .with_language_release_state("hi", ReleaseOfferState::LocalPilot);
        let live = LiveHostSpeechPackService::for_loopback_test(
            dir.path().to_path_buf(),
            host_tmp.path().join("cache"),
            host_tmp.path().join("state"),
            "inst-ac43",
            catalog.clone(),
            &toml,
            &server.base_url,
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );

        // Seed unacknowledged cold-cancel receipt for "te".
        let mut st = sp::RegistryState {
            epoch: 4,
            ..Default::default()
        };
        let rec = st.journal_mut(live.scope());
        rec.last_operation_epochs.insert("te".to_owned(), 4);
        rec.last_cancel_receipts.insert(
            "te".to_owned(),
            sp::CancelReceipt {
                operation_epoch: 4,
                language_tag: "te".to_owned(),
                family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
                kept_usable_active: false,
                cancelled_shared_transfer: true,
                portable_policy_acked: false,
            },
        );
        fs::create_dir_all(host_tmp.path().join("state")).unwrap();
        fs::write(
            live.manager().paths().state_file(),
            serde_json::to_vec_pretty(&st).unwrap(),
        )
        .unwrap();

        let app = routes_with_speech_packs(
            dir.path().to_path_buf(),
            TargetUseOwner::new(dir.path()),
            LockOptions::default(),
            settings_service_from_live(live.clone(), catalog),
        );

        // PUT auto_download: true must complete promptly (ZERO L2 deadlock!), suppress "te", and install "hi"!
        let (status, body) = tokio::time::timeout(
            Duration::from_secs(10),
            send_json(
                &app,
                Method::PUT,
                "/app/settings/api/config",
                Some(json!({"section": "transcribe", "data": {"speech_packs": {"auto_download": true}}})),
            ),
        )
        .await
        .expect("PUT /config must not deadlock on L2 policy lock");
        assert_eq!(status, StatusCode::OK, "{body}");
        live.manager().join_background_workers();

        let cfg = read_disk_config(dir.path());
        assert_eq!(
            cfg["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"])
        );
        let hi_demand = PackDemand {
            language_tag: "hi".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
        };
        let te_demand = PackDemand {
            language_tag: "te".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
        };
        assert_eq!(live.probe(&hi_demand).state, HostPackReadinessState::Ready);
        assert_eq!(
            live.probe(&te_demand).state,
            HostPackReadinessState::Suppressed
        );
    }

    #[tokio::test]
    async fn ac5_5_admission_before_low_disk_and_epoch_scoped_step4_compensation() {
        let (toml, files) = make_recipe("r1", b"weights-ac55");
        let server = StaticOrigin::start(files);
        let catalog = ReleaseCatalog::default()
            .with_language_release_state("te", ReleaseOfferState::LocalPilot);

        // 1. Unmintable pack on low-disk host returns 400 unsupported_language (NOT 409 low_disk).
        let dir1 = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"]}
        }));
        let tmp1 = TempDir::new().unwrap();
        let live_unmintable = LiveHostSpeechPackService::for_loopback_test(
            dir1.path().to_path_buf(),
            tmp1.path().join("cache"),
            tmp1.path().join("state"),
            "inst-unmint",
            catalog.clone(),
            &toml,
            &server.base_url,
            false,
            false,
            Some(1),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let app1 = routes_with_speech_packs(
            dir1.path().to_path_buf(),
            TargetUseOwner::new(dir1.path()),
            LockOptions::default(),
            settings_service_from_live(live_unmintable, catalog.clone()),
        );
        let (st, body) = send_json(
            &app1,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({"tag": "te", "expected_journal_binding_id": journal_binding_id_for(dir1.path())})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(body["reason_code"], "unsupported_language");

        // 2. Admitted suppressed pack on low-disk host returns synchronous 409 low_disk, preserves
        //    suppressed_languages, and writes zero claims.
        let dir2 = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {
                "pilots": ["te"],
                "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}
            }
        }));
        let tmp2 = TempDir::new().unwrap();
        let live_low_disk = LiveHostSpeechPackService::for_loopback_test(
            dir2.path().to_path_buf(),
            tmp2.path().join("cache"),
            tmp2.path().join("state"),
            "inst-lowdisk",
            catalog.clone(),
            &toml,
            &server.base_url,
            true,
            false,
            Some(1),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let app2 = routes_with_speech_packs(
            dir2.path().to_path_buf(),
            TargetUseOwner::new(dir2.path()),
            LockOptions::default(),
            settings_service_from_live(live_low_disk.clone(), catalog.clone()),
        );
        let (st, body) = send_json(
            &app2,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({"tag": "te", "expected_journal_binding_id": journal_binding_id_for(dir2.path())})),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["reason_code"], "low_disk");
        assert_eq!(
            read_disk_config(dir2.path())["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"])
        );
        assert!(!live_low_disk.manager().paths().state_file().exists());

        // 3. Step-4 compensation direct epoch fencing on LiveHostSpeechPackService:
        //    (a) fast-publish of OUR exact claim_epoch IS rolled back;
        //    (b) superseding newer claim_epoch IS retained;
        //    (c) cold cancel during compensation acknowledges receipt so reconcile leaves zero ghost opt-out.
        let dir3 = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {"pilots": ["te"]}
        }));
        let tmp3 = TempDir::new().unwrap();
        let live3 = LiveHostSpeechPackService::for_loopback_test(
            dir3.path().to_path_buf(),
            tmp3.path().join("cache"),
            tmp3.path().join("state"),
            "inst-comp",
            catalog.clone(),
            &toml,
            &server.base_url,
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let te_demand = PackDemand {
            language_tag: "te".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
        };
        let b3 = live3.journal_binding_id().to_owned();

        // (a) Fast-publish of our exact admitted claim_epoch -> rolled back cleanly!
        let snap_a = live3.install(&b3, &te_demand, false).unwrap();
        live3.manager().join_background_workers();
        assert_eq!(live3.probe(&te_demand).state, HostPackReadinessState::Ready);
        assert!(snap_a.claim_epoch.is_some());
        live3.rollback_uncommitted_install(&b3, &te_demand, &snap_a, false);
        assert_ne!(live3.probe(&te_demand).state, HostPackReadinessState::Ready);
        assert!(live3.pending_cold_cancel_receipts(&b3).unwrap().is_empty());
        let rep = reconcile_journal_speech_state(&live3, None, LockOptions::default()).unwrap();
        assert_eq!(rep.materialized_cold_cancels, 0);
        let cfg3 = read_disk_config(dir3.path());
        assert!(
            cfg3["transcribe"].get("speech_packs").is_none(),
            "compensation must never create ghost opt-out on unsuppressed journal"
        );

        // (b) Superseding newer claim_epoch -> original rollback MUST retain the superseding claim!
        let snap_old = live3.install(&b3, &te_demand, false).unwrap();
        live3.manager().join_background_workers();
        let _snap_newer = live3.install(&b3, &te_demand, false).unwrap();
        live3.manager().join_background_workers();
        // Bump claim_epoch in state.json via a clean remove + reinstall to simulate supersession
        // with a strictly greater claim_epoch than snap_old.claim_epoch.
        let _ = live3.remove(&b3, &te_demand).unwrap();
        let snap_superseding = live3.install(&b3, &te_demand, false).unwrap();
        live3.manager().join_background_workers();
        assert_ne!(snap_old.claim_epoch, snap_superseding.claim_epoch);
        live3.rollback_uncommitted_install(&b3, &te_demand, &snap_old, false);
        assert_eq!(
            live3.probe(&te_demand).state,
            HostPackReadinessState::Ready,
            "stale rollback must retain superseding claim"
        );
    }

    #[tokio::test]
    async fn ac2_pre_suppressed_503_preserves_suppression_and_failed_save_restart_preserves_policy()
    {
        let (toml, files) = make_recipe("r1", b"weights-b2-settings");
        let server = StaticOrigin::start(files);
        let catalog = ReleaseCatalog::default()
            .with_language_release_state("te", ReleaseOfferState::LocalPilot);

        // 1. Pre-suppressed `POST /install` when runtime is unpinned (no installer wired) returns
        //    HTTP 503 speech_pack_unavailable, keeps `"te"` in suppressed_languages, writes zero
        //    state.json mutation, and never returns a contradictory HTTP 200 payload!
        let dir_sup = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {
                "pilots": ["te"],
                "speech_packs": {"auto_download": true, "suppressed_languages": ["te"]}
            }
        }));
        let tmp_sup = TempDir::new().unwrap();
        let unpinned_probe = Arc::new(
            solstone_core_system::speech_routing::NativeSpeechRuntimeProbe::unpinned(Some(
                tmp_sup.path().join("data"),
            )),
        );
        let live_unpinned = LiveHostSpeechPackService::for_loopback_test_with_runtime_probe(
            dir_sup.path().to_path_buf(),
            tmp_sup.path().join("cache"),
            tmp_sup.path().join("data").join("speech-packs"),
            "inst-b2-503",
            catalog.clone(),
            &toml,
            &server.base_url,
            true,
            false,
            Some(unpinned_probe),
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let app_sup = routes_with_speech_packs(
            dir_sup.path().to_path_buf(),
            TargetUseOwner::new(dir_sup.path()),
            LockOptions::default(),
            settings_service_from_live(live_unpinned.clone(), catalog.clone()),
        );
        let (st, body) = send_json(
            &app_sup,
            Method::POST,
            "/app/settings/api/speech-packs/install",
            Some(json!({
                "tag": "te",
                "expected_journal_binding_id": journal_binding_id_for(dir_sup.path())
            })),
        )
        .await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["reason_code"], "speech_pack_unavailable");
        assert_eq!(
            read_disk_config(dir_sup.path())["transcribe"]["speech_packs"]["suppressed_languages"],
            json!(["te"]),
            "503 unavailable must keep te suppressed"
        );
        assert!(
            !live_unpinned.manager().paths().state_file().exists(),
            "503 unavailable must write zero state.json mutation"
        );

        // 2. Restart-after-failed-config-save recovery proof (per Integration review):
        //    Journal starts unsuppressed (`auto_download: true`), host admits an explicit install,
        //    portable config save fails -> `rollback_uncommitted_install` runs atomically with
        //    ZERO owner-cancel receipts -> simulated restart (`reconcile_journal_speech_state` on
        //    a fresh `LiveHostSpeechPackService`) MUST preserve `auto_download: true` with NO
        //    ghost suppression of `"te"`!
        let dir_restart = temp_journal(json!({
            "setup": {"completed_at": 1},
            "transcribe": {
                "pilots": ["te"],
                "speech_packs": {"auto_download": true}
            }
        }));
        let tmp_restart = TempDir::new().unwrap();
        let cache_r = tmp_restart.path().join("cache");
        let state_r = tmp_restart.path().join("state");
        let live_r1 = LiveHostSpeechPackService::for_loopback_test(
            dir_restart.path().to_path_buf(),
            cache_r.clone(),
            state_r.clone(),
            "inst-restart-comp",
            catalog.clone(),
            &toml,
            &server.base_url,
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let te_demand = PackDemand {
            language_tag: "te".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
        };
        let b_r = live_r1.journal_binding_id().to_owned();
        let admitted = live_r1.install(&b_r, &te_demand, false).unwrap();
        assert!(admitted.claim_epoch.is_some());
        live_r1.rollback_uncommitted_install(&b_r, &te_demand, &admitted, false);
        live_r1.manager().join_background_workers();

        // Zero pending cold-cancel receipts on disk even BEFORE restart!
        assert!(
            live_r1
                .pending_cold_cancel_receipts(&b_r)
                .unwrap()
                .is_empty()
        );

        // Simulated restart with a brand-new LiveHostSpeechPackService instance:
        let live_r2 = LiveHostSpeechPackService::for_loopback_test(
            dir_restart.path().to_path_buf(),
            cache_r,
            state_r,
            "inst-restart-comp",
            catalog,
            &toml,
            &server.base_url,
            true,
            false,
            Some(1024 * 1024 * 1024),
            MeteredConnectionState::Unmetered,
            false,
            false,
            Arc::new(SpeechWakeCoordinator::new()),
            Arc::new(NoopSink),
        );
        let rep = reconcile_journal_speech_state(&live_r2, None, LockOptions::default()).unwrap();
        assert_eq!(rep.materialized_cold_cancels, 0);
        let cfg_after = read_disk_config(dir_restart.path());
        assert_eq!(
            cfg_after["transcribe"]["speech_packs"]["auto_download"],
            json!(true),
            "restart after failed config save must preserve prior auto_download=true"
        );
        assert!(
            cfg_after["transcribe"]["speech_packs"]
                .get("suppressed_languages")
                .is_none(),
            "restart after failed config save must NOT synthesize a ghost opt-out"
        );
        assert_eq!(
            live_r2.probe(&te_demand).state,
            HostPackReadinessState::NotInstalledAuto
        );
    }

    #[tokio::test]
    async fn same_journal_dual_language_failed_settings_save_http_contract() {
        let weights = vec![0x42u8; 2048];
        let (r1_toml, mut blobs) = make_recipe("r1", &weights);
        let (r2_toml, r2_blobs) = make_recipe("r2", &weights);
        let (r3_toml, r3_blobs) = make_recipe("r3", &weights);
        let r1_total_bytes: u64 = blobs.values().map(|b| b.len() as u64).sum();
        let r1_digest = sp::FamilyDescriptor::from_toml_str(&r1_toml)
            .unwrap()
            .descriptor_digest();
        let r2_digest = sp::FamilyDescriptor::from_toml_str(&r2_toml)
            .unwrap()
            .descriptor_digest();
        blobs.extend(r2_blobs);
        blobs.extend(r3_blobs);
        let server = StaticOrigin::start(blobs);

        let dual_catalog = ReleaseCatalog::with_telugu_local_pilot(PilotAdmission::Enrolled)
            .with_language_release_state("hi", ReleaseOfferState::LocalPilot);
        let te_demand = PackDemand {
            language_tag: "te".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_TE_PROFILE_ID.to_owned(),
        };
        let hi_demand = PackDemand {
            language_tag: "hi".to_owned(),
            family_id: sp::INDIC_600M_EXT2_FAMILY_ID.to_owned(),
            profile_id: sp::INDIC_600M_EXT2_R1_HI_PROFILE_ID.to_owned(),
        };
        let fast_lock = LockOptions {
            timeout: Duration::from_millis(120),
            poll_interval: Duration::from_millis(15),
            mode: Some(0o600),
        };
        let hold_cfg_lock_opts = LockOptions {
            timeout: Duration::from_secs(2),
            poll_interval: Duration::from_millis(10),
            mode: Some(0o600),
        };

        // Case 1: Suppressed Hindi over active Telugu on r1; holding config/journal.json.lock
        // causes Step 4 to fail with 409 busy -> Telugu stays Ready with full reclaimable_bytes,
        // Hindi remains suppressed and unclaimed, 0 pending cold-cancel receipts across restart.
        {
            let tmp = TempDir::new().unwrap();
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let j_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "language": "te",
                    "pilots": ["te", "hi"],
                    "speech_packs": {
                        "auto_download": true,
                        "suppressed_languages": ["hi"]
                    }
                }
            }));
            let live = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-dual-http-1",
                dual_catalog.clone(),
                &r1_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let binding = live.journal_binding_id().to_owned();
            let _ = live.install(&binding, &te_demand, false).unwrap();
            live.manager().join_background_workers();
            assert_eq!(live.probe(&te_demand).state, HostPackReadinessState::Ready);

            let app = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live.clone(), dual_catalog.clone()),
            );

            let cfg_lock = solstone_core_journal_io::hold_lock(
                j_dir.path().join("config/journal.json"),
                hold_cfg_lock_opts,
            )
            .expect("hold config lock case 1");
            let (st, body) = send_json(
                &app,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({"tag": "hi", "expected_journal_binding_id": binding})),
            )
            .await;
            drop(cfg_lock);
            assert_eq!(st, StatusCode::CONFLICT, "case 1 expected 409 busy: {body}");
            assert_eq!(body["reason_code"], "busy");
            assert_eq!(live.probe(&te_demand).state, HostPackReadinessState::Ready);
            assert_eq!(live.probe(&te_demand).reclaimable_bytes, r1_total_bytes);
            assert!(!live.probe(&te_demand).shared_with_other_languages);
            assert_eq!(
                live.probe(&hi_demand).state,
                HostPackReadinessState::Suppressed
            );
            assert!(live.probe(&hi_demand).usable_generation.is_none());
            assert!(
                live.pending_cold_cancel_receipts(&binding)
                    .unwrap()
                    .is_empty()
            );

            // Restart reconciliation preserves te Ready and hi suppressed with 0 materialized cancels.
            let live_re = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache,
                state,
                "inst-dual-http-1",
                dual_catalog.clone(),
                &r1_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let rep =
                reconcile_journal_speech_state(&live_re, None, LockOptions::default()).unwrap();
            assert_eq!(rep.materialized_cold_cancels, 0);
            assert_eq!(
                live_re.probe(&te_demand).state,
                HostPackReadinessState::Ready
            );
            assert_eq!(
                read_disk_config(j_dir.path())["transcribe"]["speech_packs"]["suppressed_languages"],
                json!(["hi"])
            );
        }

        // Case 2: Both te and hi active on r1 (te installed first, hi warm-bound r1 with 0 extra
        // origin requests), r2 pre-sealed on disk so Step 3 fast-publishes r2 for te while
        // config/journal.json.lock is held -> Step 4 fails 409 busy, state.json epoch advances,
        // rollback reverts BOTH te and hi back to r1 with predecessor == None and 0 cancel receipts.
        {
            let tmp = TempDir::new().unwrap();
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let j_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "language": "te",
                    "pilots": ["te", "hi"]
                }
            }));
            let seeder_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {"language": "te", "pilots": ["te"]}
            }));
            let live_r1 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-dual-http-2",
                dual_catalog.clone(),
                &r1_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let binding = live_r1.journal_binding_id().to_owned();
            let _ = live_r1.install(&binding, &te_demand, false).unwrap();
            live_r1.manager().join_background_workers();
            let reqs_after_te = server.requests();
            let hi_warm = live_r1.install(&binding, &hi_demand, false).unwrap();
            assert_eq!(hi_warm.state, HostPackReadinessState::Ready);
            assert_eq!(server.requests(), reqs_after_te, "warm hi bind = 0 HTTP");

            // Pre-seal r2 on disk via sibling journal so Step 3 fast-publishes r2 synchronously.
            let seeder_r2 = LiveHostSpeechPackService::for_loopback_test(
                seeder_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-dual-http-2",
                dual_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let _ = seeder_r2
                .install(seeder_r2.journal_binding_id(), &te_demand, false)
                .unwrap();
            seeder_r2.manager().join_background_workers();
            assert_eq!(
                seeder_r2
                    .probe(&te_demand)
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2_digest.as_str())
            );

            let live_r2 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-dual-http-2",
                dual_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let epoch_before = sp::policy::read_state_read_only(live_r2.manager().paths())
                .unwrap()
                .journal(live_r2.scope())
                .unwrap()
                .current_operation_epoch("te");
            let reqs_before_r2_call = server.requests();

            let app = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live_r2.clone(), dual_catalog.clone()),
            );
            let cfg_lock = solstone_core_journal_io::hold_lock(
                j_dir.path().join("config/journal.json"),
                hold_cfg_lock_opts,
            )
            .expect("hold config lock case 2");
            let (st, body) = send_json(
                &app,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({"tag": "te", "expected_journal_binding_id": binding})),
            )
            .await;
            drop(cfg_lock);
            assert_eq!(st, StatusCode::CONFLICT, "case 2 expected 409 busy: {body}");
            assert_eq!(body["reason_code"], "busy");
            assert_eq!(
                server.requests(),
                reqs_before_r2_call,
                "pre-sealed r2 fast-publish + rollback must make 0 extra origin requests"
            );

            let reg_after = sp::policy::read_state_read_only(live_r2.manager().paths()).unwrap();
            let j_after = reg_after.journal(live_r2.scope()).unwrap();
            assert!(
                j_after.current_operation_epoch("te") > epoch_before,
                "operation_epoch must advance across Step 3 fast-publish + Step 4 rollback"
            );
            let fam_after = j_after.families.get(sp::INDIC_600M_EXT2_FAMILY_ID).unwrap();
            assert_eq!(
                fam_after
                    .active
                    .as_ref()
                    .map(|a| a.descriptor_digest.as_str()),
                Some(r1_digest.as_str()),
                "rollback must revert active generation back to r1"
            );
            assert!(
                fam_after.predecessor.is_none(),
                "reverted rollback must consume predecessor cleanly"
            );
            for d in [&te_demand, &hi_demand] {
                let snap = live_r2.probe(d);
                assert_eq!(snap.state, HostPackReadinessState::Ready);
                assert_eq!(
                    snap.usable_generation
                        .as_ref()
                        .map(|g| g.generation_id.as_str()),
                    Some(r1_digest.as_str())
                );
            }
            assert!(
                live_r2
                    .pending_cold_cancel_receipts(&binding)
                    .unwrap()
                    .is_empty()
            );

            // Restart reconciliation keeps both te and hi Ready on r1 with 0 cancel receipts.
            let live_r2_re = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-dual-http-2",
                dual_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let rep =
                reconcile_journal_speech_state(&live_r2_re, None, LockOptions::default()).unwrap();
            assert_eq!(rep.materialized_cold_cancels, 0);
            assert_eq!(
                live_r2_re
                    .probe(&te_demand)
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r1_digest.as_str())
            );

            // Case 3: Direct sibling-update preservation — when te explicitly activates r2 before
            // hi's failed-save rollback executes, te's committed r2 MUST stay active!
            let hi_r2_snap = live_r2_re.install(&binding, &hi_demand, false).unwrap();
            let te_r2_snap = live_r2_re.install(&binding, &te_demand, false).unwrap();
            assert_eq!(
                te_r2_snap
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2_digest.as_str())
            );
            live_r2_re.rollback_uncommitted_install(&binding, &hi_demand, &hi_r2_snap, true);
            assert_eq!(
                live_r2_re
                    .probe(&te_demand)
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2_digest.as_str()),
                "hi rollback must preserve te's committed r2 activation"
            );
            assert!(
                live_r2_re
                    .pending_cold_cancel_receipts(&binding)
                    .unwrap()
                    .is_empty()
            );
        }

        // Case 4: Production single-language enrolled Telugu journal (`ReleaseCatalog::default()`
        // with `transcribe.pilots: ["te"]`, Hindi strictly unenrolled/pilot_dark). Verifies full
        // reclaimable_bytes, empty shared_with_offered_tags, unenrolled Hindi refusal, legacy
        // state.json upgrade (without `activated_generation_digest`) through a failed settings
        // save on r2 reverting to r1, and full byte reclaim on remove.
        {
            let tmp = TempDir::new().unwrap();
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let j_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "language": "te",
                    "pilots": ["te"]
                }
            }));
            let seeder_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "language": "te",
                    "pilots": ["te"]
                }
            }));
            let prod_catalog = ReleaseCatalog::default();
            let live_r1 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-prod-te-single",
                prod_catalog.clone(),
                &r1_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let binding = live_r1.journal_binding_id().to_owned();
            let app_r1 = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live_r1.clone(), prod_catalog.clone()),
            );

            // Cold GET exposes ONLY Telugu; Hindi stays dark and POST /install(hi) fails closed.
            let (st_cold, cold_body) =
                send_json(&app_r1, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st_cold, StatusCode::OK);
            let packs_cold = cold_body["speech_packs"]["packs"].as_array().unwrap();
            assert_eq!(packs_cold.len(), 1);
            assert_eq!(packs_cold[0]["tag"], "te");
            assert_eq!(packs_cold[0]["shared_with_offered_tags"], json!([]));

            let (st_hi, hi_err) = send_json(
                &app_r1,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "hi",
                    "expected_journal_binding_id": binding,
                    "allow_metered": false
                })),
            )
            .await;
            assert_eq!(
                st_hi,
                StatusCode::BAD_REQUEST,
                "dark hi must be refused: {hi_err}"
            );
            assert_eq!(hi_err["reason_code"], "unsupported_language");

            // Install Telugu on r1 and confirm full reclaimable_bytes on single-language release.
            let (st_te, _) = send_json(
                &app_r1,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": binding,
                    "allow_metered": false
                })),
            )
            .await;
            assert_eq!(st_te, StatusCode::OK);
            live_r1.manager().join_background_workers();

            let (st_ready, ready_body) =
                send_json(&app_r1, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st_ready, StatusCode::OK);
            let te_ready = &ready_body["speech_packs"]["packs"][0];
            assert_eq!(te_ready["tag"], "te");
            assert_eq!(te_ready["state"], "ready");
            assert_eq!(te_ready["reclaimable_bytes"], r1_total_bytes);
            assert_eq!(te_ready["shared_with_other_languages"], false);
            assert_eq!(te_ready["shared_with_other_journals"], false);
            assert_eq!(te_ready["shared_with_offered_tags"], json!([]));

            // Simulate pre-repair state.json without `activated_generation_digest`.
            let state_path = state.join("state.json");
            let mut raw_state: Value =
                serde_json::from_str(&std::fs::read_to_string(&state_path).unwrap()).unwrap();
            for inst in raw_state["installations"]
                .as_object_mut()
                .unwrap()
                .values_mut()
            {
                for j in inst["journals"].as_object_mut().unwrap().values_mut() {
                    if let Some(claim) = j["claims"].get_mut("te").and_then(Value::as_object_mut) {
                        claim.remove("activated_generation_digest");
                    }
                }
            }
            std::fs::write(
                &state_path,
                serde_json::to_string_pretty(&raw_state).unwrap(),
            )
            .unwrap();

            // Pre-seal r2 via a sibling journal, then fail settings save on j_dir under lock ->
            // single-language Telugu reverts cleanly to r1 with full reclaimable_bytes.
            let seeder_r2 = LiveHostSpeechPackService::for_loopback_test(
                seeder_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-prod-te-single",
                prod_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let _ = seeder_r2
                .install(seeder_r2.journal_binding_id(), &te_demand, false)
                .unwrap();
            seeder_r2.manager().join_background_workers();

            let live_r2 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-prod-te-single",
                prod_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let app_r2 = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live_r2.clone(), prod_catalog.clone()),
            );

            let cfg_lock = solstone_core_journal_io::hold_lock(
                j_dir.path().join("config/journal.json"),
                hold_cfg_lock_opts,
            )
            .expect("hold config lock case 4");
            let (st_busy, busy_body) = send_json(
                &app_r2,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": binding,
                    "allow_metered": false
                })),
            )
            .await;
            drop(cfg_lock);
            assert_eq!(st_busy, StatusCode::CONFLICT, "case 4 busy: {busy_body}");
            assert_eq!(busy_body["reason_code"], "busy");
            assert_eq!(
                live_r2
                    .probe(&te_demand)
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r1_digest.as_str()),
                "single-language enrolled Telugu must revert cleanly to r1"
            );
            assert!(
                live_r2
                    .pending_cold_cancel_receipts(&binding)
                    .unwrap()
                    .is_empty()
            );

            // Drop seeder's r2 claim and retire unreferenced r2 so j_dir is sole owner of r1 on
            // disk, then remove single-language Telugu and confirm exact r1 byte reclaim.
            let _ = seeder_r2
                .remove(seeder_r2.journal_binding_id(), &te_demand)
                .unwrap();
            let gc_after_seeder = seeder_r2.manager().gc().unwrap();
            assert_eq!(
                gc_after_seeder.retired_generations.len(),
                1,
                "unreferenced r2 generation should retire cleanly after seeder removal"
            );
            let (st_rm, rm_body) = send_json(
                &app_r2,
                Method::POST,
                "/app/settings/api/speech-packs/remove",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": binding
                })),
            )
            .await;
            assert_eq!(st_rm, StatusCode::OK, "case 4 remove: {rm_body}");
            assert_eq!(rm_body["reclaimed_bytes"], r1_total_bytes);
        }

        // Case 5: r2 committed with r1 retained; HTTP failed Settings save on pending r3
        // (before publication) AND on same-r2 rebind MUST both keep r2 active, keep r1 retained,
        // and preserve `te`'s durable `activated_generation_digest == r2` (never relabel to r1).
        {
            let tmp = TempDir::new().unwrap();
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let j_dir = temp_journal(json!({
                "setup": {"completed_at": 1},
                "transcribe": {
                    "language": "te",
                    "pilots": ["te", "hi"]
                }
            }));
            let live_r1 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-http-r2-r3",
                dual_catalog.clone(),
                &r1_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let binding = live_r1.journal_binding_id().to_owned();
            let _ = live_r1.install(&binding, &te_demand, false).unwrap();
            live_r1.manager().join_background_workers();

            let live_r2 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-http-r2-r3",
                dual_catalog.clone(),
                &r2_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let _ = live_r2.install(&binding, &te_demand, false).unwrap();
            live_r2.manager().join_background_workers();
            assert_eq!(
                live_r2
                    .probe(&te_demand)
                    .usable_generation
                    .as_ref()
                    .map(|g| g.generation_id.as_str()),
                Some(r2_digest.as_str())
            );

            // (a) Failed Settings save on pending r3 while install.lock prevents r3 publication.
            let live_r3 = LiveHostSpeechPackService::for_loopback_test(
                j_dir.path().to_path_buf(),
                cache.clone(),
                state.clone(),
                "inst-http-r2-r3",
                dual_catalog.clone(),
                &r3_toml,
                &server.base_url,
                true,
                false,
                Some(1024 * 1024 * 1024),
                MeteredConnectionState::Unmetered,
                false,
                false,
                Arc::new(SpeechWakeCoordinator::new()),
                Arc::new(NoopSink),
            );
            let app_r3 = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live_r3.clone(), dual_catalog.clone()),
            );
            let install_lock = solstone_core_journal_io::hold_lock(
                live_r3.manager().paths().install_lock_target(),
                hold_cfg_lock_opts,
            )
            .expect("hold install lock case 5");
            let cfg_lock = solstone_core_journal_io::hold_lock(
                j_dir.path().join("config/journal.json"),
                hold_cfg_lock_opts,
            )
            .expect("hold cfg lock case 5a");
            let (st_r3_busy, r3_busy_body) = send_json(
                &app_r3,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": binding,
                    "allow_metered": false
                })),
            )
            .await;
            drop(cfg_lock);
            drop(install_lock);
            live_r3.manager().join_background_workers();
            assert_eq!(st_r3_busy, StatusCode::CONFLICT, "case 5a: {r3_busy_body}");

            let state_after_r3: Value =
                serde_json::from_str(&std::fs::read_to_string(state.join("state.json")).unwrap())
                    .unwrap();
            let j_rec_r3 =
                &state_after_r3["installations"]["inst-http-r2-r3"]["journals"][&binding];
            assert_eq!(
                j_rec_r3["families"][sp::INDIC_600M_EXT2_FAMILY_ID]["active"]["descriptor_digest"],
                json!(r2_digest)
            );
            assert_eq!(
                j_rec_r3["families"][sp::INDIC_600M_EXT2_FAMILY_ID]["predecessor"]["descriptor_digest"],
                json!(r1_digest)
            );
            assert_eq!(
                j_rec_r3["claims"]["te"]["activated_generation_digest"],
                json!(r2_digest),
                "HTTP failed pending r3 save must preserve te's committed r2 activation"
            );

            // (b) Failed Settings save on same-r2 rebind with r1 still retained.
            let app_r2 = routes_with_speech_packs(
                j_dir.path().to_path_buf(),
                TargetUseOwner::new(j_dir.path()),
                fast_lock,
                settings_service_from_live(live_r2.clone(), dual_catalog.clone()),
            );
            let cfg_lock_b = solstone_core_journal_io::hold_lock(
                j_dir.path().join("config/journal.json"),
                hold_cfg_lock_opts,
            )
            .expect("hold cfg lock case 5b");
            let (st_r2_busy, r2_busy_body) = send_json(
                &app_r2,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": binding,
                    "allow_metered": false
                })),
            )
            .await;
            drop(cfg_lock_b);
            assert_eq!(st_r2_busy, StatusCode::CONFLICT, "case 5b: {r2_busy_body}");

            let state_after_r2: Value =
                serde_json::from_str(&std::fs::read_to_string(state.join("state.json")).unwrap())
                    .unwrap();
            let j_rec_r2 =
                &state_after_r2["installations"]["inst-http-r2-r3"]["journals"][&binding];
            assert_eq!(
                j_rec_r2["families"][sp::INDIC_600M_EXT2_FAMILY_ID]["active"]["descriptor_digest"],
                json!(r2_digest)
            );
            assert_eq!(
                j_rec_r2["families"][sp::INDIC_600M_EXT2_FAMILY_ID]["predecessor"]["descriptor_digest"],
                json!(r1_digest)
            );
            assert_eq!(
                j_rec_r2["claims"]["te"]["activated_generation_digest"],
                json!(r2_digest),
                "HTTP failed same-r2 rebind save must preserve te's committed r2 activation"
            );
        }

        // Case 6: Production four-posture pilot isolation (`none`, `te`-only, `hi`-only, dual
        // `te`+`hi`) on `ReleaseCatalog::default()` — proves empty-default darkness, strict
        // sibling non-leakage on single-language enrollments, `en-US` writing-language
        // independence for Hindi, `local.multilingual` backend description gating, and warm 0-HTTP
        // shared-family reuse + safe single-language release on dual enrollment.
        {
            let tmp = TempDir::new().unwrap();
            let cache = tmp.path().join("cache");
            let state = tmp.path().join("state");
            let prod_catalog = ReleaseCatalog::default();
            let make_app = |j_path: PathBuf, inst: &str| {
                let live = LiveHostSpeechPackService::for_loopback_test(
                    j_path.clone(),
                    cache.clone(),
                    state.clone(),
                    inst,
                    prod_catalog.clone(),
                    &r1_toml,
                    &server.base_url,
                    true,
                    false,
                    Some(1024 * 1024 * 1024),
                    MeteredConnectionState::Unmetered,
                    false,
                    false,
                    Arc::new(SpeechWakeCoordinator::new()),
                    Arc::new(NoopSink),
                );
                let app = routes_with_speech_packs(
                    j_path.clone(),
                    TargetUseOwner::new(&j_path),
                    fast_lock,
                    settings_service_from_live(live.clone(), prod_catalog.clone()),
                );
                (live, app)
            };

            // (a) `none` (unenrolled default): 100% dark, omits speech_language & speech_packs.
            let j_none = temp_journal(json!({
                "setup": {"completed_at": 1},
                "identity": {"language": "hi"}
            }));
            let (_live_none, app_none) = make_app(j_none.path().to_path_buf(), "inst-p6-none");
            let (st, none_body) =
                send_json(&app_none, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st, StatusCode::OK);
            assert!(none_body.get("speech_language").is_none());
            assert!(none_body.get("speech_packs").is_none());
            assert!(
                !cache.exists() && !state.exists(),
                "unenrolled GET must create zero host dirs"
            );

            // (b) `hi`-only with `identity.language: "en-US"`, `transcribe.language: "hi"`:
            //     exposes ONLY `hi`, refuses `te`, keeps English UI + Hindi spoken route.
            let j_hi = temp_journal(json!({
                "setup": {"completed_at": 1},
                "identity": {"language": "en-US"},
                "transcribe": {"language": "hi", "pilots": ["hi"]}
            }));
            let (live_hi, app_hi) = make_app(j_hi.path().to_path_buf(), "inst-p6-hi");
            let hi_binding = live_hi.journal_binding_id().to_owned();
            let (st, hi_body) =
                send_json(&app_hi, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st, StatusCode::OK);
            assert_eq!(hi_body["speech_language"]["effective_tag"], "hi");
            assert_eq!(hi_body["speech_language"]["configured_mode"], "explicit");
            assert_eq!(hi_body["speech_language"]["offer_state"], "pilot_enrolled");
            assert_eq!(hi_body["speech_language"]["route_tier"], "local_pilot");
            assert_eq!(
                hi_body["speech_language"]["route_eligibility"]["confidential"],
                "unsupported_image"
            );
            let hi_packs = hi_body["speech_packs"]["packs"].as_array().unwrap();
            assert_eq!(hi_packs.len(), 1);
            assert_eq!(hi_packs[0]["tag"], "hi");
            assert_eq!(hi_packs[0]["shared_with_offered_tags"], json!([]));
            let (st_te_refused, te_err) = send_json(
                &app_hi,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": hi_binding,
                    "allow_metered": false
                })),
            )
            .await;
            assert_eq!(st_te_refused, StatusCode::BAD_REQUEST, "{te_err}");
            assert_eq!(te_err["reason_code"], "unsupported_language");

            // (c) Dual `te`+`hi`: install `te`, then warm-install `hi` with 0 extra fetches,
            //     then remove `hi` while keeping `te` ready with full reclaimable_bytes.
            let j_dual = temp_journal(json!({
                "setup": {"completed_at": 1},
                "identity": {"language": "en-US"},
                "transcribe": {"language": "hi", "pilots": ["te", "hi"]}
            }));
            let (live_dual, app_dual) = make_app(j_dual.path().to_path_buf(), "inst-p6-dual");
            let dual_binding = live_dual.journal_binding_id().to_owned();
            let (st_i_te, _) = send_json(
                &app_dual,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "te",
                    "expected_journal_binding_id": dual_binding,
                    "allow_metered": false
                })),
            )
            .await;
            assert_eq!(st_i_te, StatusCode::OK);
            live_dual.manager().join_background_workers();

            let (st_i_hi, _) = send_json(
                &app_dual,
                Method::POST,
                "/app/settings/api/speech-packs/install",
                Some(json!({
                    "tag": "hi",
                    "expected_journal_binding_id": dual_binding,
                    "allow_metered": false
                })),
            )
            .await;
            assert_eq!(st_i_hi, StatusCode::OK);
            live_dual.manager().join_background_workers();

            let (st_both, both_body) =
                send_json(&app_dual, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st_both, StatusCode::OK);
            let both_packs = both_body["speech_packs"]["packs"].as_array().unwrap();
            assert_eq!(both_packs.len(), 2);
            for p in both_packs {
                assert_eq!(p["state"], "ready");
                assert_eq!(p["shared_with_other_languages"], true);
                assert_eq!(p["reclaimable_bytes"], 0);
            }

            let (st_rm_hi, _) = send_json(
                &app_dual,
                Method::POST,
                "/app/settings/api/speech-packs/remove",
                Some(json!({
                    "tag": "hi",
                    "expected_journal_binding_id": dual_binding
                })),
            )
            .await;
            assert_eq!(st_rm_hi, StatusCode::OK);

            let (st_after, after_body) =
                send_json(&app_dual, Method::GET, "/app/settings/api/transcribe", None).await;
            assert_eq!(st_after, StatusCode::OK);
            let packs_after = after_body["speech_packs"]["packs"].as_array().unwrap();
            let te_after = packs_after.iter().find(|p| p["tag"] == "te").unwrap();
            let hi_after = packs_after.iter().find(|p| p["tag"] == "hi").unwrap();
            assert_eq!(te_after["state"], "ready");
            assert_eq!(te_after["shared_with_other_languages"], false);
            assert_eq!(te_after["reclaimable_bytes"], r1_total_bytes);
            assert_eq!(hi_after["state"], "suppressed");
        }
    }
}
