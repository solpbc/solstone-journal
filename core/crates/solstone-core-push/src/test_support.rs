// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Shared test fixtures and helpers for `solstone-core-push` tests.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use solstone_core_convey_http::identity::{AccessBasis, Carrier, LinkedDeviceCid};
use tempfile::TempDir;
use time::OffsetDateTime;
use tower::ServiceExt;

use crate::envelope::format_notification_at;
use crate::history::notification_listener_count;
use crate::relay::{RelayFault, RelayReply, RelayTransport};
use crate::router::{RecipientSnapshot, recipient_snapshot};

pub(crate) const PORTAL_URL: &str = "https://portal.test";
pub(crate) const CID_A: &str =
    "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
pub(crate) const CID_B: &str =
    "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
pub(crate) const CID_C: &str =
    "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
pub(crate) const TOKEN_A: &str = "0123456789abcdef";
pub(crate) const TOKEN_B: &str = "fedcba9876543210";
pub(crate) const TOKEN_A2: &str = "0011223344556677";
pub(crate) const PUSH_KEY: &str = "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio";

pub(crate) fn temp_journal() -> TempDir {
    #[cfg(unix)]
    {
        TempDir::new_in("/var/tmp").expect("temp journal")
    }
    #[cfg(not(unix))]
    {
        TempDir::new().expect("temp journal")
    }
}

pub(crate) fn phoenix_journal() -> TempDir {
    let root = temp_journal();
    fs::create_dir_all(root.path().join("config")).unwrap();
    fs::write(
        root.path().join("config/journal.json"),
        r#"{"identity":{"timezone":"America/Phoenix"}}"#,
    )
    .unwrap();
    root
}

pub(crate) fn utc(
    year: i32,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
    second: u8,
) -> OffsetDateTime {
    let date =
        time::Date::from_calendar_date(year, time::Month::try_from(month).unwrap(), day).unwrap();
    OffsetDateTime::new_utc(date, time::Time::from_hms(hour, minute, second).unwrap())
}

pub(crate) fn stamp(now: OffsetDateTime, minutes: i64) -> String {
    format_notification_at(now.checked_add(time::Duration::minutes(minutes)).unwrap())
}

pub(crate) fn localhost() -> AccessBasis {
    AccessBasis::Localhost
}

pub(crate) fn linked_basis(cid: &str) -> AccessBasis {
    AccessBasis::LinkedDevice {
        carrier: Carrier::Direct,
        cid: LinkedDeviceCid::try_from(cid).expect("cid"),
        leaf_spki: vec![0x30, 0x00],
    }
}

pub(crate) fn ensure_ca(root: &Path) {
    let ca_dir = root.join("link/ca");
    fs::create_dir_all(&ca_dir).unwrap();
    if !ca_dir.join("cert.pem").exists() {
        let ca = solstone_core_sol_link::ca::generate_ca().expect("ca");
        let spki_der = ca.spki_der().to_vec();
        let instance_id = solstone_core_sol_link::ca::jid_from_spki(&spki_der).expect("jid");
        fs::write(ca_dir.join("cert.pem"), ca.certificate_pem()).unwrap();
        fs::write(ca_dir.join("private.pem"), ca.private_key_pem()).unwrap();
        fs::write(
            root.join("link/state.json"),
            format!(r#"{{"instance_id":"{instance_id}","home_label":"Test Home"}}"#),
        )
        .unwrap();
    }
}

pub(crate) fn authorize_device(root: &Path, cid: &str, label: &str) {
    ensure_ca(root);
    let mut ledger = solstone_core_sol_link::ledger::AuthorizationLedger::new(root);
    let _ = ledger.add(solstone_core_sol_link::ledger::ClientEntry::new(
        cid,
        label,
        "2026-08-01T00:00:00Z",
        "inst-1",
        solstone_core_sol_link::ledger::ClientRole::Roleless,
    ));
}

pub(crate) fn add_ios_device(root: &Path, cid: &str, token: &str, label: &str) {
    authorize_device(root, cid, label);
    let path = root.join("config/push-registry.json");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut reg = if path.exists() {
        serde_json::from_slice::<Value>(&fs::read(&path).unwrap()).unwrap()
    } else {
        json!({"version": 2, "devices": []})
    };
    reg["devices"].as_array_mut().unwrap().push(json!({
        "platform": "ios",
        "cid": cid,
        "device_token": token,
        "bundle_id": "com.solstone.test",
        "environment": "development",
        "push_key": PUSH_KEY,
        "registered_at": "2026-08-10T12:00:00Z"
    }));
    fs::write(&path, serde_json::to_vec(&reg).unwrap()).unwrap();
}

pub(crate) fn selected_hashes(root: &Path) -> Vec<String> {
    match recipient_snapshot(root) {
        RecipientSnapshot::Selected(hashes) => hashes,
        other => panic!("expected devices, got {other:?}"),
    }
}

pub(crate) fn history_json(root: &Path) -> Value {
    let path = root.join("health/notifications.json");
    if !path.exists() {
        return Value::Null;
    }
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

pub(crate) fn write_week_file(root: &Path, day: &str) {
    let dir = root.join("reflections/weekly");
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join(format!("{day}.json")),
        r#"{"memories":[{"id":"mem-0"}]}"#,
    )
    .unwrap();
}

pub(crate) async fn call(
    app: &axum::Router,
    method: &str,
    uri: &str,
    basis: Option<AccessBasis>,
    body: Option<Value>,
) -> (StatusCode, Value, Option<String>) {
    let request = Request::builder().method(method).uri(uri);
    let mut request = if let Some(body) = body {
        request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body.to_string()))
            .expect("request")
    } else {
        request.body(Body::empty()).expect("request")
    };
    if let Some(basis) = basis {
        request.extensions_mut().insert(basis);
    }
    let response = app.clone().oneshot(request).await.expect("response");
    let status = response.status();
    let cache = response
        .headers()
        .get(header::CACHE_CONTROL)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    let value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, value, cache)
}

pub(crate) async fn park_changes(
    app: &axum::Router,
    journal: &Path,
    generation: &str,
    since: u64,
    basis: AccessBasis,
) -> tokio::task::JoinHandle<(StatusCode, Value, Option<String>)> {
    let before = notification_listener_count(journal);
    let app = app.clone();
    let uri = format!("/api/notifications/changes?generation={generation}&since={since}&wait=25");
    let waiting = tokio::spawn(async move { call(&app, "GET", &uri, Some(basis), None).await });
    tokio::time::timeout(Duration::from_secs(2), async {
        while notification_listener_count(journal) == before {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("changes wait parked");
    waiting
}

pub(crate) struct QuietRelay;

impl RelayTransport for QuietRelay {
    fn post_json(
        &self,
        _url: &str,
        _body: &[u8],
        _bearer_token: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        Ok(RelayReply {
            status: 200,
            body: Vec::new(),
        })
    }

    fn post_bytes(
        &self,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: &[u8],
    ) -> Result<u16, RelayFault> {
        Ok(201)
    }
}

pub(crate) struct CountingRelay {
    pub(crate) posts: AtomicUsize,
}

impl CountingRelay {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self {
            posts: AtomicUsize::new(0),
        })
    }

    pub(crate) fn count(&self) -> usize {
        self.posts.load(Ordering::SeqCst)
    }
}

impl RelayTransport for CountingRelay {
    fn post_json(
        &self,
        _url: &str,
        _body: &[u8],
        _bearer_token: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        self.posts.fetch_add(1, Ordering::SeqCst);
        Ok(RelayReply {
            status: 200,
            body: Vec::new(),
        })
    }

    fn post_bytes(
        &self,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: &[u8],
    ) -> Result<u16, RelayFault> {
        self.posts.fetch_add(1, Ordering::SeqCst);
        Ok(201)
    }
}

#[derive(Default)]
pub(crate) struct ScriptedRelay {
    pub(crate) tokens: Mutex<Vec<Vec<String>>>,
    pub(crate) envelopes: Mutex<Vec<String>>,
    pub(crate) journal: Option<std::path::PathBuf>,
    pub(crate) file_ready_at_dispatch: Mutex<Vec<bool>>,
}

impl ScriptedRelay {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub(crate) fn with_journal(journal: &Path) -> Arc<Self> {
        Arc::new(Self {
            journal: Some(journal.to_path_buf()),
            ..Self::default()
        })
    }

    pub(crate) fn sent_tokens(&self) -> Vec<Vec<String>> {
        self.tokens.lock().unwrap().clone()
    }

    pub(crate) fn open_envelopes(&self) -> Vec<crate::envelope::Notification> {
        use base64::Engine;
        let key = crate::envelope::PushKey::from_base64url(PUSH_KEY).expect("push key");
        self.envelopes
            .lock()
            .unwrap()
            .iter()
            .map(|b64| {
                let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(b64)
                    .expect("b64 envelope");
                crate::envelope::open_envelope(&key, &bytes).expect("open envelope")
            })
            .collect()
    }
}

impl RelayTransport for ScriptedRelay {
    fn post_json(
        &self,
        url: &str,
        body: &[u8],
        _bearer_token: Option<&str>,
    ) -> Result<RelayReply, RelayFault> {
        let parsed: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        if url.ends_with("/relay-token") {
            let instance_id = parsed["instance_id"].as_str().unwrap_or("");
            return Ok(RelayReply {
                status: 200,
                body: serde_json::to_vec(&json!({
                    "token": "valid_bearer_token",
                    "token_type": "Bearer",
                    "instance_id": instance_id,
                }))
                .unwrap(),
            });
        }
        if let Some(root) = &self.journal {
            self.file_ready_at_dispatch
                .lock()
                .unwrap()
                .push(root.join("health/notifications.json").exists());
        }
        let mut batch_tokens = Vec::new();
        if let Some(devices) = parsed["devices"].as_array() {
            let mut env_guard = self.envelopes.lock().unwrap();
            for device in devices {
                if let Some(tok) = device["token"].as_str() {
                    batch_tokens.push(tok.to_owned());
                }
                if let Some(env) = device["envelope"].as_str() {
                    env_guard.push(env.to_owned());
                }
            }
        }
        self.tokens.lock().unwrap().push(batch_tokens.clone());
        let results: Vec<Value> = batch_tokens
            .into_iter()
            .map(|token| json!({"token": token, "outcome": "sent"}))
            .collect();
        Ok(RelayReply {
            status: 200,
            body: serde_json::to_vec(&json!({"results": results})).unwrap(),
        })
    }

    fn post_bytes(
        &self,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: &[u8],
    ) -> Result<u16, RelayFault> {
        Ok(201)
    }
}
