// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#[cfg(feature = "full-tests")]
#[tokio::test]
async fn enable_bootstraps_fresh_identity_and_repairs_state_using_the_existing_ca() {
    for mode in ["fresh", "missing_state", "mismatched_state"] {
        let root = journal();
        let previous_ca = if mode == "fresh" {
            None
        } else {
            plant_committed_identity(&root);
            if mode == "missing_state" {
                fs::remove_file(root.join("link/state.json")).unwrap();
            } else {
                fs::write(
                    root.join("link/state.json"),
                    b"{\"instance_id\":\"wrong-instance-id\",\"home_label\":\"Test\"}",
                )
                .unwrap();
            }
            Some(fs::read(root.join("link/ca/cert.pem")).unwrap())
        };
        let registry = Arc::new(OperationRegistry::default());
        let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
        let app = overridden(&root, poll, registry);
        let (status, body) =
            request(app, Method::POST, "/app/agents/api/enable", Body::empty()).await;
        assert_eq!(status, StatusCode::ACCEPTED, "{mode}: {body:?}");
        let committed = solstone_core_sol_link::committed::load_committed_identity(&root).unwrap();
        if let Some(certificate) = previous_ca {
            assert_eq!(
                fs::read(root.join("link/ca/cert.pem")).unwrap(),
                certificate
            );
        }
        let url = body["operation"]["portal_url"].as_str().unwrap();
        let (_, query) = url.split_once('?').unwrap();
        let params: std::collections::BTreeMap<_, _> = query
            .split('&')
            .map(|part| part.split_once('=').unwrap())
            .collect();
        assert_eq!(params.len(), 4);
        let assertion =
            solstone_core_sol_link::home_reach::percent_decode(params["assertion"]).unwrap();
        let public_key =
            solstone_core_sol_link::home_reach::percent_decode(params["ca_pubkey"]).unwrap();
        assert!(
            solstone_core_sol_link::home_reach::verify_service_enable_compact(
                &public_key,
                &assertion
            )
        );
        let claims =
            solstone_core_sol_link::home_reach::decode_service_enable_claims(&assertion).unwrap();
        assert_eq!(claims["instance_id"], committed.instance_id());
        assert_eq!(params["instance"], committed.instance_id());
        assert_eq!(claims["service"], "sme");
        assert_eq!(claims["nonce"], params["nonce"]);
        let _ = fs::remove_dir_all(root);
    }
}

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::Duration;

use axum::Extension;
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Map, Value, json};
use solstone_core_convey_shell::{
    SmeOperationsOverride, SmePoll, SmePollOutcome, SmeRuntimeOverride, router,
};
use solstone_core_thinking::confidential::OperationRegistry;
use tower::ServiceExt;

fn journal() -> PathBuf {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let path = std::env::temp_dir().join(format!(
        "solstone-agents-enable-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&path).expect("journal creates");
    fs::create_dir_all(path.join("config")).expect("config directory creates");
    fs::write(
        path.join("config/journal.json"),
        b"{\"setup\":{\"completed_at\":1}}\n",
    )
    .expect("config writes");
    path
}

fn plant_committed_identity(root: &Path) -> String {
    let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
    let cert_pem = ca.certificate_pem();
    let key_pem = ca.private_key_pem();
    let instance_id = solstone_core_sol_link::ca::jid_from_spki(ca.spki_der()).expect("jid");

    let ca_dir = root.join("link/ca");
    fs::create_dir_all(&ca_dir).expect("ca dir");
    fs::write(ca_dir.join("cert.pem"), cert_pem).expect("cert");
    fs::write(ca_dir.join("private.pem"), key_pem).expect("key");
    let state_path = root.join("link/state.json");
    fs::write(
        state_path,
        format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
    )
    .expect("state");
    instance_id
}

async fn request(app: axum::Router, method: Method, path: &str, body: Body) -> (StatusCode, Value) {
    let response = app
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header(header::CONTENT_TYPE, "application/json")
                .body(body)
                .expect("request builds"),
        )
        .await
        .expect("response");
    let status = response.status();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body reads");
    let parsed = serde_json::from_slice(&body).unwrap_or_else(|error| {
        panic!(
            "JSON body status={status} body={:?}: {error}",
            String::from_utf8_lossy(&body)
        )
    });
    (status, parsed)
}

struct StaticPoll {
    outcome: Mutex<SmePollOutcome>,
    calls: AtomicUsize,
    polled_urls: Mutex<Vec<String>>,
    polled_nonces: Mutex<Vec<String>>,
}

#[tokio::test]
async fn hidden_agents_ui_keeps_enable_backend_session_and_restore_gates() {
    use solstone_core_journal_io::whole_journal_restore::{
        hold_target_for_restore, release_target_for_restore,
    };
    for unestablished in [true, false] {
        let root = journal();
        plant_committed_identity(&root);
        if unestablished {
            fs::write(root.join("config/journal.json"), b"{}\n").unwrap();
        } else {
            hold_target_for_restore(&root);
        }
        let registry = Arc::new(OperationRegistry::default());
        let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
        // `router` has no optional agents UI/router supplied. Its maintained
        // enable backend still needs the ordinary guard in that composition.
        let app = overridden(&root, Arc::clone(&poll), registry);
        let response = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/app/agents/api/enable")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FOUND);
        drop(response);
        assert_eq!(poll.calls.load(Ordering::SeqCst), 0);
        let config: Value =
            serde_json::from_slice(&fs::read(root.join("config/journal.json")).unwrap()).unwrap();
        assert!(config.get("mcp_endpoint").is_none());
        release_target_for_restore(&root);
        fs::remove_dir_all(root).unwrap();
    }
}

impl StaticPoll {
    fn new(outcome: SmePollOutcome) -> Self {
        Self {
            outcome: Mutex::new(outcome),
            calls: AtomicUsize::new(0),
            polled_urls: Mutex::new(Vec::new()),
            polled_nonces: Mutex::new(Vec::new()),
        }
    }
}

impl SmePoll for StaticPoll {
    fn poll(&self, base_url: &str, nonce: &str) -> SmePollOutcome {
        self.calls.fetch_add(1, Ordering::Relaxed);
        self.polled_urls.lock().unwrap().push(base_url.to_string());
        self.polled_nonces.lock().unwrap().push(nonce.to_string());
        self.outcome.lock().unwrap().clone()
    }
}

fn overridden(
    root: &Path,
    poll: Arc<StaticPoll>,
    registry: Arc<OperationRegistry>,
) -> axum::Router {
    router(root.to_path_buf())
        .layer(Extension(SmeOperationsOverride(registry)))
        .layer(Extension(SmeRuntimeOverride {
            portal_base_url: "https://services.solstone.app".to_string(),
            poll,
        }))
}

async fn wait_operation(app: axum::Router, expected_phase: &str) -> Value {
    for _ in 0..100 {
        let (_, body) = request(
            app.clone(),
            Method::GET,
            "/app/agents/api/enable",
            Body::empty(),
        )
        .await;
        let operation = &body["operation"];
        if operation["phase"] == expected_phase {
            return operation.clone();
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("operation did not reach {expected_phase}");
}

#[tokio::test]
async fn enable_flow_opens_the_solstone_me_consent_link_and_polls_its_nonce() {
    let root = journal();
    let instance_id = plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    let (status, body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body["success"], true);
    assert_eq!(body["service"], "sme");
    let portal_url = body["operation"]["portal_url"]
        .as_str()
        .expect("portal_url");
    let (path, query) = portal_url
        .strip_prefix("https://services.solstone.app")
        .expect("prefix")
        .split_once('?')
        .expect("query params");
    assert_eq!(path, "/enable/solstone-me");

    let params: std::collections::BTreeMap<_, _> = query
        .split('&')
        .map(|p| p.split_once('=').expect("pair"))
        .collect();
    assert_eq!(params.len(), 4, "A URL with only nonce and instance fails");
    assert_eq!(params["instance"], instance_id);
    let nonce = params["nonce"];
    assert_eq!(nonce.len(), 52, "nonce must be 52 chars");
    for c in nonce.chars() {
        assert!(
            solstone_core_handoff_nonce::NONCE_ALPHABET.contains(&(c as u8)),
            "invalid Crockford base32 char: {c}"
        );
    }

    let compact = solstone_core_sol_link::home_reach::percent_decode(params["assertion"]).unwrap();
    let _ca_pubkey =
        solstone_core_sol_link::home_reach::percent_decode(params["ca_pubkey"]).unwrap();
    #[cfg(feature = "full-tests")]
    assert!(
        solstone_core_sol_link::home_reach::verify_service_enable_compact(&_ca_pubkey, &compact)
    );

    let claims =
        solstone_core_sol_link::home_reach::decode_service_enable_claims(&compact).unwrap();
    assert_eq!(claims["iss"], format!("home:{instance_id}"));
    assert_eq!(claims["aud"], "solstone-reach");
    assert_eq!(claims["scope"], "services.enable");
    assert_eq!(claims["instance_id"], instance_id);
    assert_eq!(claims["nonce"], nonce);
    assert_eq!(claims["service"], "sme");
    let iat = claims["iat"].as_i64().expect("iat integer");
    let exp = claims["exp"].as_i64().expect("exp integer");
    assert_eq!(exp - iat, 1800);

    // Wait a tick and verify poll was called with base url and matching nonce
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(poll.calls.load(Ordering::Relaxed) >= 1);
    let polled_urls = poll.polled_urls.lock().unwrap();
    assert_eq!(polled_urls[0], "https://services.solstone.app");
    let polled_nonces = poll.polled_nonces.lock().unwrap();
    assert_eq!(polled_nonces[0], nonce);
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn enable_flow_needs_subscription_turns_the_capability_on_to_wait_for_the_purchase() {
    let root = journal();
    plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let mut payload = Map::new();
    payload.insert("service".to_string(), json!("sme"));
    payload.insert("state".to_string(), json!("needs_subscription"));
    payload.insert(
        "subscribe_url".to_string(),
        json!("https://services.solstone.app/services/solstone-me"),
    );
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Success(payload)));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    let (status, body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body["service"], "sme");

    // Consent is saved on the portal; the journal turns on and its service
    // waits on the subscription, so paying needs no second turn-on.
    let op = wait_operation(app, "enabled").await;
    assert_eq!(op["phase"], "enabled");
    let subscribe_url = op["subscribe_url"].as_str().expect("subscribe_url");
    assert!(subscribe_url.starts_with("https://"));

    // The capability is on, so the service picks up the purchase by itself.
    let config: Value = serde_json::from_str(
        &fs::read_to_string(root.join("config/journal.json")).expect("journal.json"),
    )
    .expect("json");
    assert_eq!(
        config.get("mcp_endpoint").and_then(|m| m.get("enabled")),
        Some(&json!(true))
    );
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn enable_flow_approved_turns_the_capability_on() {
    let root = journal();
    plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let mut payload = Map::new();
    payload.insert("service".to_string(), json!("sme"));
    payload.insert("state".to_string(), json!("approved"));
    payload.insert("approved_at".to_string(), json!("2026-09-20T12:00:00Z"));
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Success(payload)));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    let (status, body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    assert_eq!(body["service"], "sme");

    let op = wait_operation(app, "enabled").await;
    assert_eq!(op["phase"], "enabled");

    // Verify journal.json updated with mcp_endpoint.enabled = true
    let config: Value = serde_json::from_str(
        &fs::read_to_string(root.join("config/journal.json")).expect("journal.json"),
    )
    .expect("json");
    assert_eq!(config["mcp_endpoint"]["enabled"], true);
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn enable_flow_expired_and_malformed_handoffs_end_with_a_named_error() {
    // Sub-case 1: consent_link_expired
    {
        let root = journal();
        plant_committed_identity(&root);
        let registry = Arc::new(OperationRegistry::default());
        let poll = Arc::new(StaticPoll::new(SmePollOutcome::Failed {
            token: "consent_link_expired".to_string(),
            detail: None,
        }));
        let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

        let (status, _) = request(
            app.clone(),
            Method::POST,
            "/app/agents/api/enable",
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);

        let op = wait_operation(app, "error").await;
        assert_eq!(op["phase"], "error");
        assert_eq!(op["retryable"], true);
        assert!(op["guidance"].is_string());
        let _ = fs::remove_dir_all(root);
    }

    // Sub-case 2: malformed / unrecognized payload
    {
        let root = journal();
        plant_committed_identity(&root);
        let registry = Arc::new(OperationRegistry::default());
        let mut malformed = Map::new();
        malformed.insert("service".to_string(), json!("unknown_service"));
        malformed.insert("state".to_string(), json!("approved"));
        let poll = Arc::new(StaticPoll::new(SmePollOutcome::Success(malformed)));
        let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

        let (status, _) = request(
            app.clone(),
            Method::POST,
            "/app/agents/api/enable",
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::ACCEPTED);

        let op = wait_operation(app, "error").await;
        assert_eq!(op["phase"], "error");
        assert!(op["guidance"].is_string());
        let _ = fs::remove_dir_all(root);
    }
}

#[tokio::test]
async fn enable_flow_revoked_terminal_outcome() {
    let root = journal();
    plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let mut payload = Map::new();
    payload.insert("service".to_string(), json!("sme"));
    payload.insert("state".to_string(), json!("revoked"));
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Success(payload)));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    let (status, _) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);

    let op = wait_operation(app, "revoked").await;
    assert_eq!(op["phase"], "revoked");
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn enable_flow_already_enabled_refusal() {
    let root = journal();
    fs::write(
        root.join("config/journal.json"),
        b"{\"setup\":{\"completed_at\":1},\"mcp_endpoint\":{\"enabled\":true}}\n",
    )
    .expect("config writes");
    let registry = Arc::new(OperationRegistry::default());
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    let (status, body) = request(app, Method::POST, "/app/agents/api/enable", Body::empty()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_operation_for_state");
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn enable_refuses_when_identity_missing_or_corrupt_or_fault() {
    async fn assert_refusal(root: &Path) {
        let registry = Arc::new(OperationRegistry::default());
        let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
        let app = overridden(root, Arc::clone(&poll), Arc::clone(&registry));
        let (status, body) = request(
            app.clone(),
            Method::POST,
            "/app/agents/api/enable",
            Body::empty(),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(body["reason_code"], "service_operation_failed");

        let (_, status_body) =
            request(app, Method::GET, "/app/agents/api/enable", Body::empty()).await;
        assert!(
            status_body["operation"].is_null() || status_body["operation"]["portal_url"].is_null()
        );
        assert_eq!(poll.calls.load(Ordering::Relaxed), 0);
    }

    // An established identity with its CA missing must not be silently replaced.
    let missing_ca = journal();
    plant_committed_identity(&missing_ca);
    fs::remove_dir_all(missing_ca.join("link/ca")).unwrap();
    assert_refusal(&missing_ca).await;
    let _ = fs::remove_dir_all(missing_ca);

    // Corrupt CA
    let corrupt_ca = journal();
    plant_committed_identity(&corrupt_ca);
    fs::write(corrupt_ca.join("link/ca/cert.pem"), b"not a cert").unwrap();
    assert_refusal(&corrupt_ca).await;
    let _ = fs::remove_dir_all(corrupt_ca);

    #[cfg(feature = "full-tests")]
    {
        use solstone_core_sol_link::home_reach::{HomeReachFaultGuard, HomeReachFaultPrimitive};
        for primitive in [
            HomeReachFaultPrimitive::HeaderJsonSerialization,
            HomeReachFaultPrimitive::ClaimsJsonSerialization,
            HomeReachFaultPrimitive::SigningKeyLoad,
            HomeReachFaultPrimitive::EcdsaSign,
        ] {
            let fault_root = journal();
            plant_committed_identity(&fault_root);
            let registry = Arc::new(OperationRegistry::default());
            let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
            let app = overridden(&fault_root, Arc::clone(&poll), Arc::clone(&registry));
            let guard = HomeReachFaultGuard::install(primitive);
            let (status, body) = request(
                app.clone(),
                Method::POST,
                "/app/agents/api/enable",
                Body::empty(),
            )
            .await;
            assert!(guard.was_consumed());
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
            assert_eq!(body["reason_code"], "service_operation_failed");

            let (_, status_body) =
                request(app, Method::GET, "/app/agents/api/enable", Body::empty()).await;
            assert!(
                status_body["operation"].is_null()
                    || status_body["operation"]["portal_url"].is_null()
            );
            assert_eq!(status_body["operation"]["phase"], "error");
            assert_eq!(poll.calls.load(Ordering::Relaxed), 0);
            let _ = fs::remove_dir_all(fault_root);
        }
    }
}

#[tokio::test]
async fn enable_busy_keeps_original_signed_portal_url_until_terminal() {
    let root = journal();
    let instance_id = plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    // 1. First accepted enable stores a signed URL
    let (status, body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let first_url = body["operation"]["portal_url"].as_str().unwrap().to_owned();

    // 2. Second start while that operation is open returns service_busy refusal
    let (busy_status, busy_body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(busy_status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(busy_body["reason_code"], "service_busy");

    // Read-back returns that same URL string
    let (_, status_body) = request(
        app.clone(),
        Method::GET,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(
        status_body["operation"]["portal_url"].as_str().unwrap(),
        first_url
    );

    // 3. After operation ends, next assertion and nonce are new
    let mut revoked_payload = Map::new();
    revoked_payload.insert("service".to_string(), json!("sme"));
    revoked_payload.insert("state".to_string(), json!("revoked"));
    *poll.outcome.lock().unwrap() = SmePollOutcome::Success(revoked_payload);
    let op = wait_operation(app.clone(), "revoked").await;
    assert!(op["portal_url"].is_null());

    let (next_status, next_body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(next_status, StatusCode::ACCEPTED);
    let next_url = next_body["operation"]["portal_url"].as_str().unwrap();
    assert_ne!(next_url, first_url);

    let first_query = first_url.split_once('?').unwrap().1;
    let first_params: std::collections::BTreeMap<_, _> = first_query
        .split('&')
        .map(|p| p.split_once('=').unwrap())
        .collect();
    let next_query = next_url.split_once('?').unwrap().1;
    let next_params: std::collections::BTreeMap<_, _> = next_query
        .split('&')
        .map(|p| p.split_once('=').unwrap())
        .collect();
    assert_ne!(first_params["nonce"], next_params["nonce"]);
    assert_ne!(first_params["assertion"], next_params["assertion"]);
    assert_eq!(first_params["instance"], instance_id);
    assert_eq!(next_params["instance"], instance_id);

    let _ = fs::remove_dir_all(root);
}

#[cfg(feature = "full-tests")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn admitted_consent_handoff_must_drain_after_its_accepted_body_finishes() {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreSource, clear_whole_journal_restore, hold_target_for_restore,
        publish_whole_journal_restore, release_target_for_restore, wait_for_target_use_to_end,
    };
    struct HeldPoll {
        entered: Mutex<Option<tokio::sync::oneshot::Sender<()>>>,
        release: Mutex<std::sync::mpsc::Receiver<()>>,
    }
    impl SmePoll for HeldPoll {
        fn poll(&self, _: &str, _: &str) -> SmePollOutcome {
            if let Some(entered) = self.entered.lock().unwrap().take() {
                let _ = entered.send(());
            }
            self.release
                .lock()
                .unwrap()
                .recv_timeout(Duration::from_secs(5))
                .unwrap();
            SmePollOutcome::Success(Map::from_iter([
                ("service".into(), json!("sme")),
                ("state".into(), json!("approved")),
                ("approved_at".into(), json!("2026-09-20T12:00:00Z")),
            ]))
        }
    }
    let root = journal();
    plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let (entered, waiting) = tokio::sync::oneshot::channel();
    let (release, blocked) = std::sync::mpsc::sync_channel(0);
    let app = solstone_core_convey_shell::session_gate::apply_layer_with_agents(
        router(root.clone()),
        root.clone(),
        true,
    )
    .layer(Extension(SmeOperationsOverride(Arc::clone(&registry))))
    .layer(Extension(SmeRuntimeOverride {
        portal_base_url: "https://synthetic.invalid".into(),
        poll: Arc::new(HeldPoll {
            entered: Mutex::new(Some(entered)),
            release: Mutex::new(blocked),
        }),
    }));
    // Exercise the real session gate with the agents capability selected.
    hold_target_for_restore(&root);
    let refused = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/app/agents/api/enable")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(refused.status(), StatusCode::FOUND);
    drop(refused);
    release_target_for_restore(&root);
    // The maintained owner route returns and its complete 202 body is consumed.
    let (status, _) = request(app, Method::POST, "/app/agents/api/enable", Body::empty()).await;
    assert_eq!(status, StatusCode::ACCEPTED);
    tokio::time::timeout(Duration::from_secs(5), waiting)
        .await
        .unwrap()
        .unwrap();
    hold_target_for_restore(&root);
    let pending = publish_whole_journal_restore(
        &root,
        &WholeJournalRestoreSource::Byo {
            repository: "synthetic".into(),
            backend: "local".into(),
        },
        &"b".repeat(64),
        "/",
    )
    .unwrap();
    let journal = root.clone();
    let (started, begun) = tokio::sync::oneshot::channel();
    let mut drain = tokio::task::spawn_blocking(move || {
        started.send(()).unwrap();
        wait_for_target_use_to_end(&journal);
    });
    begun.await.unwrap();
    let premature = tokio::time::timeout(Duration::from_millis(50), &mut drain)
        .await
        .is_ok();
    release.send(()).unwrap();
    if !premature {
        tokio::time::timeout(Duration::from_secs(5), drain)
            .await
            .unwrap()
            .unwrap();
    }
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let phase = registry.operation_raw("sme")["phase"]
                .as_str()
                .unwrap()
                .to_owned();
            if !matches!(phase.as_str(), "starting" | "waiting" | "subscribing") {
                break;
            }
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
    })
    .await
    .unwrap();
    let config: Value =
        serde_json::from_slice(&fs::read(root.join("config/journal.json")).unwrap()).unwrap();
    let published = config["mcp_endpoint"]["enabled"] == true;
    clear_whole_journal_restore(&root, &pending).unwrap();
    release_target_for_restore(&root);
    fs::remove_dir_all(root).unwrap();
    assert!(
        !premature && !published,
        "handoff escaped its accepted body: drained_while_poll_held={premature}, enabled_during_pending={published}"
    );
}

#[tokio::test]
async fn enable_flow_carries_configured_burmese_language_and_updates_cached_operation_on_change() {
    let root = journal();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"setup":{"completed_at":1},"identity":{"language":"my"}}"#,
    )
    .unwrap();
    let instance_id = plant_committed_identity(&root);
    let registry = Arc::new(OperationRegistry::default());
    let poll = Arc::new(StaticPoll::new(SmePollOutcome::Continue));
    let app = overridden(&root, Arc::clone(&poll), Arc::clone(&registry));

    // GET /api/shell surfaces the configured interface language including Burmese.
    let (shell_status, shell_body) =
        request(app.clone(), Method::GET, "/api/shell", Body::empty()).await;
    assert_eq!(shell_status, StatusCode::OK);
    assert_eq!(shell_body["language"], "my");

    let (status, body) = request(
        app.clone(),
        Method::POST,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED);
    let portal_url = body["operation"]["portal_url"]
        .as_str()
        .expect("portal_url");
    let (path, query) = portal_url
        .strip_prefix("https://services.solstone.app")
        .expect("prefix")
        .split_once('?')
        .expect("query params");
    assert_eq!(path, "/enable/solstone-me");
    let params: std::collections::BTreeMap<_, _> = query
        .split('&')
        .map(|p| p.split_once('=').expect("pair"))
        .collect();
    assert_eq!(params.len(), 5);
    assert_eq!(params["lang"], "my");
    assert_eq!(params["instance"], instance_id);

    // Raw cached operation remains un-suffixed so Settings updates apply live.
    let raw_url = registry.operation_raw("sme")["portal_url"]
        .as_str()
        .expect("raw portal_url")
        .to_owned();
    assert!(
        !raw_url.contains("lang="),
        "cached URL must stay bare: {raw_url}"
    );
    assert_eq!(portal_url, format!("{raw_url}&lang=my"));

    // Cryptographic assertion survives untouched (zero re-encoding).
    let compact = solstone_core_sol_link::home_reach::percent_decode(params["assertion"]).unwrap();
    let _ca_pubkey =
        solstone_core_sol_link::home_reach::percent_decode(params["ca_pubkey"]).unwrap();
    #[cfg(feature = "full-tests")]
    assert!(
        solstone_core_sol_link::home_reach::verify_service_enable_compact(&_ca_pubkey, &compact)
    );
    let claims =
        solstone_core_sol_link::home_reach::decode_service_enable_claims(&compact).unwrap();
    assert_eq!(claims["nonce"], params["nonce"]);
    assert_eq!(claims["service"], "sme");

    // Switching identity.language updates the live GET operation immediately.
    fs::write(
        root.join("config/journal.json"),
        r#"{"setup":{"completed_at":1},"identity":{"language":"zh-Hans"}}"#,
    )
    .unwrap();
    let (get_status, get_body) = request(
        app.clone(),
        Method::GET,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(get_status, StatusCode::OK);
    assert_eq!(
        get_body["operation"]["portal_url"].as_str(),
        Some(format!("{raw_url}&lang=zh-hans").as_str())
    );

    // Switching back to English restores the exact byte-identical bare URL.
    fs::write(
        root.join("config/journal.json"),
        r#"{"setup":{"completed_at":1},"identity":{"language":"en-US"}}"#,
    )
    .unwrap();
    let (get_status_en, get_body_en) = request(
        app.clone(),
        Method::GET,
        "/app/agents/api/enable",
        Body::empty(),
    )
    .await;
    assert_eq!(get_status_en, StatusCode::OK);
    assert_eq!(
        get_body_en["operation"]["portal_url"].as_str(),
        Some(raw_url.as_str())
    );
    let (shell_status_en, shell_body_en) =
        request(app.clone(), Method::GET, "/api/shell", Body::empty()).await;
    assert_eq!(shell_status_en, StatusCode::OK);
    assert_eq!(shell_body_en["language"], Value::Null);

    // Corrupt config keeps returning 500 corrupt_config on /api/shell.
    fs::write(root.join("config/journal.json"), b"{bad-json").unwrap();
    let (shell_status_bad, shell_body_bad) =
        request(app, Method::GET, "/api/shell", Body::empty()).await;
    assert_eq!(shell_status_bad, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(shell_body_bad["reason_code"], "corrupt_config");

    // Handoff API poll stays on the bare base URL with no lang=.
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(poll.calls.load(Ordering::Relaxed) >= 1);
    assert_eq!(
        poll.polled_urls.lock().unwrap()[0],
        "https://services.solstone.app"
    );
    let _ = fs::remove_dir_all(root);
}
