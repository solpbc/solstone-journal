// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicI64, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Extension;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_convey_shell::{
    FreePrivateNetworkOverride, FreeSplRuntimeOverride, NetworkOperationsOverride, RenewalWake,
    router,
};
use solstone_core_sol_link::committed::CommittedIdentity;
use solstone_core_spl::{
    FreeCredentialError, IssuedFreeCredential, LinkServiceTokenRead, RelayAdmissionProbeResult,
    RenewalHealthStatus, RenewalStatusStore, SERVICES_CREDENTIAL_ISSUER, ca_spki_fingerprint,
    load_link_service_token, read_link_intent, save_service_token, validate_free_credential,
};
use solstone_core_thinking::confidential::OperationRegistry;
use tower::ServiceExt;

struct TempJournal(PathBuf);

impl TempJournal {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "solstone-free-net-routes-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(path.join("config")).expect("config dir");
        fs::write(
            path.join("config/journal.json"),
            b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"direct\"}}\n",
        )
        .expect("journal config");
        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempJournal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn base64_url(bytes: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut b = (chunk[0] as u32) << 16;
        if chunk.len() > 1 {
            b |= (chunk[1] as u32) << 8;
        }
        if chunk.len() > 2 {
            b |= chunk[2] as u32;
        }
        out.push(CHARS[((b >> 18) & 0x3F) as usize] as char);
        out.push(CHARS[((b >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            out.push(CHARS[((b >> 6) & 0x3F) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(CHARS[(b & 0x3F) as usize] as char);
        }
    }
    out
}

fn make_free_credential(
    committed: &CommittedIdentity,
    iat: i64,
    exp: i64,
    jti: &str,
) -> IssuedFreeCredential {
    let ca_fp = ca_spki_fingerprint(committed.ca());
    let header = json!({
        "alg": "EdDSA",
        "typ": "spl-reach+jwt",
        "kid": "test-k1",
    });
    let payload = json!({
        "iss": SERVICES_CREDENTIAL_ISSUER,
        "sub": format!("home:{}", committed.instance_id()),
        "aud": "link.solstone.app",
        "scope": "session.listen",
        "instance_id": committed.instance_id(),
        "ca_fp": ca_fp,
        "iat": iat,
        "exp": exp,
        "jti": jti,
        "allow": { "v": 1, "conns": 16, "bytes": 10_737_418_240_u64 },
    });
    let h = base64_url(serde_json::to_string(&header).unwrap().as_bytes());
    let p = base64_url(serde_json::to_string(&payload).unwrap().as_bytes());
    let token = format!("{h}.{p}.sig-{jti}");
    let expires_at = time::OffsetDateTime::from_unix_timestamp(exp)
        .unwrap()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap();
    let claims = validate_free_credential(
        &token,
        committed.instance_id(),
        &ca_fp,
        SERVICES_CREDENTIAL_ISSUER,
        "link.solstone.app",
        Some(&expires_at),
        iat.saturating_add(1),
    )
    .expect("valid synthetic credential");
    IssuedFreeCredential {
        credential: token,
        expires_at,
        claims,
    }
}

async fn req(app: axum::Router, method: Method, path: &str) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn dark_mode_omits_free_fields_and_preserves_legacy_contract() {
    let journal = TempJournal::new();
    let app =
        router(journal.path().to_path_buf()).layer(Extension(FreePrivateNetworkOverride(false)));

    let (status, state) = req(app.clone(), Method::GET, "/app/network/api/state").await;
    assert_eq!(status, StatusCode::OK);
    assert!(state.get("free_private_network").is_none());

    let (status, pl) = req(app, Method::GET, "/app/network/api/private-link").await;
    assert_eq!(status, StatusCode::OK);
    assert!(pl.get("credential_mode").is_none());
    assert!(pl.get("reach_condition").is_none());
    assert!(pl.get("pending").is_none());
    assert!(pl.get("renewal").is_none());
    assert!(pl["actions"].get("cancel").is_none());
}

#[tokio::test]
async fn release_default_fresh_journal_enable_disable_and_proactive_outage_projection() {
    let journal = TempJournal::new();
    let now = Arc::new(AtomicI64::new(1_796_900_000));
    let status_store = RenewalStatusStore::new();
    let wake = Arc::new(tokio::sync::Notify::new());
    let operations = Arc::new(OperationRegistry::default());

    let rt_now = Arc::clone(&now);
    let issuance_count = Arc::new(AtomicUsize::new(0));
    let issued = Arc::clone(&issuance_count);
    let renewal = status_store.clone();
    let app = router(journal.path().to_path_buf())
        .layer(Extension(NetworkOperationsOverride(Arc::clone(
            &operations,
        ))))
        .layer(Extension(status_store.clone()))
        .layer(Extension(RenewalWake(Arc::clone(&wake))))
        .layer(Extension(FreeSplRuntimeOverride {
            issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
            request_credential: Arc::new(move |committed, _relay, prior, now_s| {
                assert!(renewal.enable_lock().try_lock().is_err());
                issued.fetch_add(1, Ordering::SeqCst);
                assert!(prior.is_none());
                Ok(make_free_credential(
                    committed,
                    now_s,
                    now_s + 86_400,
                    "jti-fresh-1",
                ))
            }),
            probe_relay: Arc::new(|_, _| RelayAdmissionProbeResult::Admitted),
            now_unix: Arc::new(move || rt_now.load(Ordering::SeqCst)),
        }));

    // /api/state advertises free_private_network: true.
    let (code, state) = req(app.clone(), Method::GET, "/app/network/api/state").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(state["free_private_network"], true);

    let (code, off) = req(app.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(off["reach_condition"], "off");
    assert_eq!(off["actions"]["enable"], true);
    assert_eq!(issuance_count.load(Ordering::SeqCst), 0);

    // Fresh journal has no link/ca or link/state.json; POST /private-link/enable bootstraps identity and enables.
    assert!(!journal.path().join("link/ca/cert.pem").exists());
    let (code, enabled) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/enable",
    )
    .await;
    assert_eq!(code, StatusCode::OK, "unexpected reply: {enabled:?}");
    assert_eq!(issuance_count.load(Ordering::SeqCst), 1);
    assert_eq!(enabled["state"], "enabled");
    let intent = read_link_intent(journal.path());
    assert!(intent.posture_spl && intent.pending_enable.is_none());
    assert_eq!(enabled["status"]["credential_mode"], "free");
    assert_eq!(enabled["status"]["actions"]["disable"], true);
    assert_eq!(enabled["status"]["actions"]["cancel"], false);
    assert!(journal.path().join("link/ca/cert.pem").exists());
    assert!(journal.path().join("link/tokens/account.json").exists());

    // Calling enable again returns 400 invalid_operation_for_state.
    let (code, already) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/enable",
    )
    .await;
    assert_eq!(code, StatusCode::BAD_REQUEST);
    assert_eq!(already["reason_code"], "invalid_operation_for_state");

    // Calling cancel while enabled returns 400 invalid_operation_for_state.
    let (code, bad_cancel) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/cancel",
    )
    .await;
    assert_eq!(code, StatusCode::BAD_REQUEST);
    assert_eq!(bad_cancel["reason_code"], "invalid_operation_for_state");

    // Seed an already-expired free credential on disk -> GET /api/private-link proactively projects renewal_outage.
    let committed =
        solstone_core_sol_link::committed::load_committed_identity(journal.path()).unwrap();
    let expired = make_free_credential(&committed, 1_000_000, 1_086_400, "jti-expired");
    save_service_token(journal.path(), &expired.credential).unwrap();
    let (code, pl) = req(app.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(pl["state"], "enabled");
    assert_eq!(pl["reach_condition"], "renewal_outage");
    assert_eq!(pl["renewal"]["status"], "outage");

    // Seed authorized_clients.json; POST /private-link/disable deletes account.json and preserves pairings & CA.
    fs::write(
        journal.path().join("link/authorized_clients.json"),
        b"[{\"fingerprint\":\"sha256:dev1\"}]",
    )
    .unwrap();
    let (code, disabled) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/disable",
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(disabled["result"]["was_enabled"], true);
    assert_eq!(disabled["status"]["state"], "not_enabled");
    assert_eq!(disabled["status"]["reach_condition"], "off");
    assert!(!journal.path().join("link/tokens/account.json").exists());
    assert!(journal.path().join("link/ca/cert.pem").exists());
    assert!(journal.path().join("link/authorized_clients.json").exists());
}

#[tokio::test]
async fn free_mode_pending_survives_restart_cancel_fences_late_success_and_lapsed_reenables() {
    let journal = TempJournal::new();
    let now_s = 1_796_900_000_i64;
    let status_store = RenewalStatusStore::new();

    // 1. Turn on while services returns 503 new_homes_paused -> 202 pending persisted to disk.
    let app1 = router(journal.path().to_path_buf())
        .layer(Extension(FreePrivateNetworkOverride(true)))
        .layer(Extension(status_store.clone()))
        .layer(Extension(FreeSplRuntimeOverride {
            issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
            request_credential: Arc::new(|_, _, _, _| {
                Err(FreeCredentialError::NewHomesPaused {
                    retry_after_secs: 300,
                })
            }),
            probe_relay: Arc::new(|_, _| RelayAdmissionProbeResult::Admitted),
            now_unix: Arc::new(move || now_s),
        }));

    let (code, body) = req(app1, Method::POST, "/app/network/private-link/enable").await;
    assert_eq!(code, StatusCode::ACCEPTED, "expected 202: {body:?}");
    assert_eq!(body["state"], "pending");
    assert_eq!(body["reason_code"], "enrollments_paused");
    assert_eq!(body["status"]["reach_condition"], "enrollments_paused");
    assert_eq!(body["status"]["actions"]["cancel"], true);

    // 2. Simulate full restart with a fresh router and fresh empty RenewalStatusStore:
    //    GET /api/private-link still reports pending & enrollments_paused from config/journal.json!
    let app2 = router(journal.path().to_path_buf())
        .layer(Extension(FreePrivateNetworkOverride(true)))
        .layer(Extension(RenewalStatusStore::new()));
    let (code, after_restart) =
        req(app2.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(after_restart["state"], "pending");
    assert_eq!(after_restart["reach_condition"], "enrollments_paused");
    assert_eq!(after_restart["actions"]["cancel"], true);
    assert_eq!(after_restart["pending"]["generation"], 1);

    // 3. Cancel via POST /app/network/private-link/cancel clears pending & bumps generation.
    let (code, cancelled) = req(
        app2.clone(),
        Method::POST,
        "/app/network/private-link/cancel",
    )
    .await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(cancelled["cancelled"], true);
    assert_eq!(cancelled["status"]["state"], "not_enabled");
    assert_eq!(cancelled["status"]["reach_condition"], "off");
    assert!(cancelled["status"]["pending"].is_null());
    assert_eq!(read_link_intent(journal.path()).intent_generation, 2);

    // 4. Lapsed legacy home (`posture: "spl"` with missing token) projects state: not_enabled,
    //    reach_condition: lapsed, actions.enable: true, and re-enables cleanly via POST /enable.
    fs::write(
        journal.path().join("config/journal.json"),
        b"{\"setup\":{\"completed_at\":1},\"link\":{\"posture\":\"spl\"}}\n",
    )
    .unwrap();
    let app3 = router(journal.path().to_path_buf())
        .layer(Extension(FreePrivateNetworkOverride(true)))
        .layer(Extension(RenewalStatusStore::new()))
        .layer(Extension(FreeSplRuntimeOverride {
            issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
            request_credential: Arc::new(|committed, _, _, now| {
                Ok(make_free_credential(
                    committed,
                    now,
                    now + 86_400,
                    "jti-from-lapsed",
                ))
            }),
            probe_relay: Arc::new(|_, _| RelayAdmissionProbeResult::Admitted),
            now_unix: Arc::new(move || now_s),
        }));
    let (code, lapsed_get) = req(app3.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(lapsed_get["state"], "not_enabled");
    assert_eq!(lapsed_get["reach_condition"], "lapsed");
    assert_eq!(lapsed_get["actions"]["enable"], true);

    let (code, reenabled) = req(app3, Method::POST, "/app/network/private-link/enable").await;
    assert_eq!(
        code,
        StatusCode::OK,
        "lapsed re-enable failed: {reenabled:?}"
    );
    assert_eq!(reenabled["state"], "enabled");
    assert!(matches!(
        load_link_service_token(journal.path()),
        LinkServiceTokenRead::Present(_)
    ));
}

#[tokio::test]
async fn free_mode_operator_pause_and_relay_suspension_refuse_enable_and_unblock_when_lifted() {
    let journal = TempJournal::new();
    let now_s = 1_796_900_000_i64;
    let status_store = RenewalStatusStore::new();
    let mode = Arc::new(Mutex::new("abuse_paused"));
    let attempts = Arc::new(AtomicUsize::new(0));

    let m1 = Arc::clone(&mode);
    let m2 = Arc::clone(&mode);
    let att = Arc::clone(&attempts);
    let app = router(journal.path().to_path_buf())
        .layer(Extension(FreePrivateNetworkOverride(true)))
        .layer(Extension(status_store.clone()))
        .layer(Extension(FreeSplRuntimeOverride {
            issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
            request_credential: Arc::new(move |committed, _, _, now| {
                att.fetch_add(1, Ordering::SeqCst);
                match *m1.lock().unwrap() {
                    "abuse_paused" => Err(FreeCredentialError::AbusePaused),
                    _ => Ok(make_free_credential(committed, now, now + 86_400, "jti-ok")),
                }
            }),
            probe_relay: Arc::new(move |_, _| match *m2.lock().unwrap() {
                "relay_suspended" => RelayAdmissionProbeResult::Suspended,
                _ => RelayAdmissionProbeResult::Admitted,
            }),
            now_unix: Arc::new(move || now_s),
        }));

    // 1. Services 403 -> 403 reach_paused, does NOT persist pending, includes support URL,
    //    and reports reach_condition=paused with actions.enable=false.
    let (code, paused) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/enable",
    )
    .await;
    assert_eq!(code, StatusCode::FORBIDDEN);
    assert_eq!(paused["reason_code"], "reach_paused");
    assert!(
        paused["error"]
            .as_str()
            .is_some_and(|msg| msg.contains("https://support.solstone.app/"))
    );
    assert!(read_link_intent(journal.path()).pending_enable.is_none());
    let (code, paused_status) =
        req(app.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(paused_status["reach_condition"], "paused");
    assert_eq!(paused_status["actions"]["enable"], false);

    // 2. Relay 403 -> 403 relay_suspended, does NOT persist pending, includes support URL.
    *mode.lock().unwrap() = "relay_suspended";
    let (code, suspended) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/enable",
    )
    .await;
    assert_eq!(code, StatusCode::FORBIDDEN);
    assert_eq!(suspended["reason_code"], "relay_suspended");
    assert!(
        suspended["error"]
            .as_str()
            .is_some_and(|msg| msg.contains("https://support.solstone.app/"))
    );
    assert!(read_link_intent(journal.path()).pending_enable.is_none());
    let (code, susp_status) = req(app.clone(), Method::GET, "/app/network/api/private-link").await;
    assert_eq!(code, StatusCode::OK);
    assert_eq!(susp_status["reach_condition"], "suspended");
    assert_eq!(susp_status["actions"]["enable"], false);

    // 3. Operator lifts suspension -> off home probes live (not blocked by cached status) and succeeds!
    *mode.lock().unwrap() = "ok";
    let (code, ok) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/enable",
    )
    .await;
    assert_eq!(
        code,
        StatusCode::OK,
        "unsuspended enable should succeed: {ok:?}"
    );
    assert_eq!(ok["state"], "enabled");
    assert_eq!(attempts.load(Ordering::SeqCst), 3);

    // 4. While enabled AND suspended (`posture == "spl"` + `relay_suspended`), enable returns 403 (not 400).
    status_store.update(|s| {
        s.relay_suspended = true;
        s.status = RenewalHealthStatus::Paused;
        s.last_error_code = Some("relay_suspended".to_owned());
    });
    let (code, still_susp) = req(app, Method::POST, "/app/network/private-link/enable").await;
    assert_eq!(code, StatusCode::FORBIDDEN);
    assert_eq!(still_susp["reason_code"], "relay_suspended");
}

#[tokio::test]
async fn free_mode_late_inflight_success_fenced_when_cancelled_concurrently() {
    let journal = TempJournal::new();
    let now_s = 1_796_900_000_i64;
    let entered = Arc::new(AtomicBool::new(false));
    let (release_tx, release_rx) = std::sync::mpsc::channel::<()>();
    let release_rx = Arc::new(Mutex::new(release_rx));
    let entered_clone = Arc::clone(&entered);

    let operations = Arc::new(OperationRegistry::default());
    let app = router(journal.path().to_path_buf())
        .layer(Extension(FreePrivateNetworkOverride(true)))
        .layer(Extension(NetworkOperationsOverride(Arc::clone(
            &operations,
        ))))
        .layer(Extension(RenewalStatusStore::new()))
        .layer(Extension(FreeSplRuntimeOverride {
            issuer: SERVICES_CREDENTIAL_ISSUER.to_owned(),
            request_credential: Arc::new(move |committed, _, _, now| {
                entered_clone.store(true, Ordering::SeqCst);
                let _ = release_rx
                    .lock()
                    .unwrap()
                    .recv_timeout(std::time::Duration::from_secs(5));
                Ok(make_free_credential(
                    committed,
                    now,
                    now + 86_400,
                    "jti-late",
                ))
            }),
            probe_relay: Arc::new(|_, _| RelayAdmissionProbeResult::Admitted),
            now_unix: Arc::new(move || now_s),
        }));

    let enable_app = app.clone();
    let enable_task = tokio::spawn(async move {
        req(enable_app, Method::POST, "/app/network/private-link/enable").await
    });
    for _ in 0..200 {
        if entered.load(Ordering::SeqCst) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(entered.load(Ordering::SeqCst), "enable entered issuer call");

    // Cancel while issuer request is in flight.
    let (cancel_code, cancel_body) = req(
        app.clone(),
        Method::POST,
        "/app/network/private-link/cancel",
    )
    .await;
    assert_eq!(cancel_code, StatusCode::OK);
    assert_eq!(cancel_body["cancelled"], true);

    // Release the late 200 issuer response.
    let _ = release_tx.send(());
    let (enable_code, enable_body) = enable_task.await.expect("enable finishes");
    assert_eq!(enable_code, StatusCode::OK);
    assert_eq!(enable_body["state"], "not_enabled");
    assert_eq!(enable_body["cancelled"], true);
    assert!(!read_link_intent(journal.path()).posture_spl);
    assert!(!journal.path().join("link/tokens/account.json").exists());
}
