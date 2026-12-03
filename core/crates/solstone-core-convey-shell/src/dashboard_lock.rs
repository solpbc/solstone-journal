// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The journal checks the PIN. The dashboard decides whether to show its page.
use std::sync::Arc;
use std::time::{Duration, Instant};

use argon2::Argon2;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use axum::extract::{Extension, State};
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::gate::require_access;
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_journal_config::dashboard_lock::{self as policy, Policy, ReadError};
use solstone_core_journal_config_write::dashboard_lock::{WriteError, replace};
use solstone_core_journal_io::journal_root::JournalRoot;
use solstone_core_sol_link::mark::mark_from_jid;
use tokio::sync::Mutex;

#[derive(Default)]
struct Attempts {
    verifier: String,
    misses: u32,
    until: Option<Instant>,
}

impl Attempts {
    fn remaining(&self, now: Instant) -> Option<u64> {
        let left = self.until?.checked_duration_since(now)?;
        (!left.is_zero()).then(|| left.as_secs() + u64::from(left.subsec_nanos() != 0))
    }

    fn miss(&mut self, now: Instant) -> Failure {
        self.misses = self.misses.saturating_add(1);
        if self.misses < 5 {
            return Failure::Wrong;
        }
        let seconds = (30_u64 << (self.misses - 5).min(4)).min(300);
        self.until = Some(now + Duration::from_secs(seconds));
        Failure::Cooldown(seconds)
    }
}

#[derive(Clone, Copy)]
enum Action {
    Set,
    Verify,
    Change,
    Disable,
    Timeout,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    revision: String,
    pin: Option<String>,
    current_pin: Option<String>,
    timeout_seconds: Option<u64>,
}

fn digits(value: Option<&str>) -> Result<&str, Failure> {
    value
        .filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
        .ok_or(Failure::Invalid)
}

fn salt() -> Result<SaltString, Failure> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Failure::Unavailable)?;
    SaltString::encode_b64(&bytes).map_err(|_| Failure::Unavailable)
}

fn new_revision() -> Result<String, Failure> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Failure::Unavailable)?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

fn hash(pin: &str) -> Result<String, Failure> {
    Argon2::default()
        .hash_password(pin.as_bytes(), &salt()?)
        .map(|h| h.to_string())
        .map_err(|_| Failure::Unavailable)
}

enum Failure {
    Invalid,
    Wrong,
    Changed,
    Forbidden,
    Cooldown(u64),
    Unavailable,
    Malformed,
}

impl From<ReadError> for Failure {
    fn from(e: ReadError) -> Self {
        match e {
            ReadError::Invalid => Self::Malformed,
            ReadError::Unavailable => Self::Unavailable,
        }
    }
}

impl From<WriteError> for Failure {
    fn from(e: WriteError) -> Self {
        match e {
            WriteError::Changed => Self::Changed,
            WriteError::Unavailable => Self::Unavailable,
        }
    }
}

impl IntoResponse for Failure {
    fn into_response(self) -> Response {
        let (status, reason) = match self {
            Self::Invalid => (StatusCode::BAD_REQUEST, "invalid_pin"),
            Self::Wrong => (StatusCode::UNAUTHORIZED, "wrong_pin"),
            Self::Changed => (StatusCode::CONFLICT, "dashboard_lock_changed"),
            Self::Forbidden => (StatusCode::FORBIDDEN, "owner_access_required"),
            Self::Cooldown(_) => (StatusCode::TOO_MANY_REQUESTS, "dashboard_lock_cooldown"),
            Self::Unavailable => (
                StatusCode::SERVICE_UNAVAILABLE,
                "dashboard_lock_unavailable",
            ),
            Self::Malformed => (StatusCode::SERVICE_UNAVAILABLE, "dashboard_lock_invalid"),
        };
        let mut body = json!({"reason_code":reason});
        if let Self::Cooldown(seconds) = self {
            body["retry_after"] = seconds.into();
            return (
                status,
                [
                    (header::RETRY_AFTER, seconds.to_string()),
                    (header::CACHE_CONTROL, "no-store".to_owned()),
                ],
                Json(body),
            )
                .into_response();
        }
        (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
    }
}

fn check(attempts: &mut Attempts, policy: &Policy, pin: &str) -> Result<(), Failure> {
    let now = Instant::now();
    if let Some(retry) = attempts.remaining(now) {
        return Err(Failure::Cooldown(retry));
    }
    let encoded = PasswordHash::new(&policy.verifier).map_err(|_| Failure::Malformed)?;
    match Argon2::default().verify_password(pin.as_bytes(), &encoded) {
        Ok(()) => {
            attempts.misses = 0;
            attempts.until = None;
            Ok(())
        }
        Err(argon2::password_hash::Error::Password) => Err(attempts.miss(Instant::now())),
        Err(_) => Err(Failure::Malformed),
    }
}

fn change(
    root: &Arc<JournalRoot>,
    action: Action,
    req: Request,
    attempts: &mut Attempts,
) -> Result<Option<Policy>, Failure> {
    let old = policy::read_bound(root)?;
    let revision = policy::revision(old.as_ref());
    if req.revision != revision {
        return Err(Failure::Changed);
    }
    // Tightening the timer changes the policy revision without checking the
    // PIN. Only a different PIN verifier starts a new sequence of guesses.
    let verifier = old.as_ref().map_or("", |p| p.verifier.as_str());
    if attempts.verifier != verifier {
        *attempts = Attempts {
            verifier: verifier.to_owned(),
            ..Default::default()
        };
    }
    let timeout = req
        .timeout_seconds
        .unwrap_or(policy::DEFAULT_TIMEOUT_SECONDS);
    if !policy::valid_timeout(timeout) {
        return Err(Failure::Invalid);
    }
    let next = match (action, old.as_ref()) {
        (Action::Set, None) => Some(Policy {
            verifier: hash(digits(req.pin.as_deref())?)?,
            revision: new_revision()?,
            timeout_seconds: timeout,
        }),
        (Action::Verify, Some(stored)) => {
            check(attempts, stored, digits(req.pin.as_deref())?)?;
            if policy::read_bound(root)? != old {
                return Err(Failure::Changed);
            }
            return Ok(old);
        }
        (Action::Change, Some(stored)) => {
            let pin = digits(req.pin.as_deref())?;
            check(attempts, stored, digits(req.current_pin.as_deref())?)?;
            Some(Policy {
                verifier: hash(pin)?,
                revision: new_revision()?,
                timeout_seconds: stored.timeout_seconds,
            })
        }
        (Action::Disable, Some(stored)) => {
            check(attempts, stored, digits(req.current_pin.as_deref())?)?;
            None
        }
        (Action::Timeout, Some(stored)) => {
            let seconds = req.timeout_seconds.ok_or(Failure::Invalid)?;
            if seconds > stored.timeout_seconds {
                check(attempts, stored, digits(req.current_pin.as_deref())?)?;
            }
            if seconds == stored.timeout_seconds {
                return Ok(old);
            }
            Some(Policy {
                timeout_seconds: seconds,
                revision: new_revision()?,
                ..stored.clone()
            })
        }
        _ => return Err(Failure::Changed),
    };
    replace(root, old.as_ref(), next.as_ref())?;
    Ok(next)
}

fn public(root: &JournalRoot, stored: Option<&Policy>) -> Value {
    #[cfg(unix)]
    let identity = solstone_core_sol_link::committed::load_committed_identity_bound(root).ok();
    #[cfg(not(unix))]
    let identity =
        solstone_core_sol_link::committed::load_committed_identity(root.canonical_path()).ok();
    let id = identity.as_ref().map(|i| i.instance_id());
    let mark = stored
        .and(id)
        .and_then(|id| mark_from_jid(id).ok())
        .map(|m| m.to_render_spec());
    // No established mark on a legacy journal. Its random enabled revision
    // still distinguishes its grants from those of another journal.
    json!({
        "enabled":stored.is_some(),
        "revision":policy::revision(stored),
        "timeout_seconds":stored.map_or(policy::DEFAULT_TIMEOUT_SECONDS, |p| p.timeout_seconds),
        "journal_id":id.unwrap_or("unmarked"),
        "mark":mark,
    })
}

fn reply(value: Value) -> Response {
    ([(header::CACHE_CONTROL, "no-store")], Json(value)).into_response()
}

async fn status(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
) -> Result<Response, Failure> {
    if !require_access(&basis) {
        return Err(Failure::Forbidden);
    }
    let value = tokio::task::spawn_blocking(move || {
        let stored = policy::read_bound(&root)?;
        Ok::<_, Failure>(public(&root, stored.as_ref()))
    })
    .await
    .map_err(|_| Failure::Unavailable)??;
    Ok(reply(value))
}

async fn apply(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Extension(action): Extension<Action>,
    Extension(changed): Extension<Arc<tokio::sync::Notify>>,
    State(attempts): State<Arc<Mutex<Attempts>>>,
    body: Result<Json<Request>, axum::extract::rejection::JsonRejection>,
) -> Result<Response, Failure> {
    if !require_access(&basis) {
        return Err(Failure::Forbidden);
    }
    let Json(req) = body.map_err(|_| Failure::Invalid)?;
    // Queue on the async mutex before allocating an Argon2 worker, and move
    // its permit with the work so a disconnected client cannot release it early.
    let mut guard = attempts.lock_owned().await;
    let value = tokio::task::spawn_blocking(move || {
        let previous_revision = req.revision.clone();
        let next = change(&root, action, req, &mut guard)?;
        if previous_revision != policy::revision(next.as_ref()) {
            changed.notify_waiters();
        }
        Ok::<_, Failure>(public(&root, next.as_ref()))
    })
    .await
    .map_err(|_| Failure::Unavailable)??;
    Ok(reply(value))
}

pub fn routes(changed: Arc<tokio::sync::Notify>) -> Router {
    let mut router = Router::new().route("/api/dashboard-lock", get(status));
    for (leaf, action) in [
        ("set", Action::Set),
        ("verify", Action::Verify),
        ("change", Action::Change),
        ("disable", Action::Disable),
        ("timeout", Action::Timeout),
    ] {
        router = router.route(
            &format!("/api/dashboard-lock/{leaf}"),
            post(apply).layer(Extension(action)),
        );
    }
    router
        .layer(Extension(changed))
        .with_state(Arc::new(Mutex::new(Attempts::default())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use axum::http::Request as HttpRequest;
    use solstone_core_journal_config_write::dashboard_lock::reset_local;
    use tempfile::TempDir;
    use tower::ServiceExt;

    fn fixture() -> (TempDir, Router) {
        let dir = tempfile::tempdir().expect("journal fixture");
        std::fs::create_dir(dir.path().join("config")).expect("config directory");
        std::fs::write(
            dir.path().join("config/journal.json"),
            br#"{"future":{"keep":true}}"#,
        )
        .expect("config");
        let root = Arc::new(JournalRoot::open(dir.path()).expect("fixture root"));
        (
            dir,
            routes(Arc::new(tokio::sync::Notify::new())).layer(Extension(root)),
        )
    }

    async fn send(
        app: &Router,
        leaf: &str,
        body: Value,
        basis: AccessBasis,
    ) -> (StatusCode, Value) {
        let request = if leaf.is_empty() {
            HttpRequest::get("/api/dashboard-lock")
        } else {
            HttpRequest::post(format!("/api/dashboard-lock/{leaf}"))
        }
        .extension(basis)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
        let res = app.clone().oneshot(request).await.unwrap();
        let status = res.status();
        assert!(
            res.headers()[header::CACHE_CONTROL]
                .to_str()
                .unwrap()
                .contains("no-store")
        );
        let wait = res
            .headers()
            .get(header::RETRY_AFTER)
            .and_then(|h| h.to_str().ok())
            .and_then(|s| s.parse::<u64>().ok());
        let value: Value =
            serde_json::from_slice(&to_bytes(res.into_body(), usize::MAX).await.unwrap()).unwrap();
        if status == StatusCode::TOO_MANY_REQUESTS {
            assert_eq!(wait, value["retry_after"].as_u64());
        }
        assert!(!value.to_string().contains("$argon2"));
        (status, value)
    }

    async fn owner(app: &Router, leaf: &str, body: Value) -> (StatusCode, Value) {
        send(app, leaf, body, AccessBasis::Localhost).await
    }

    #[tokio::test]
    async fn dashboard_lock_exact_digits_change_timeout_and_local_reset() {
        let (dir, app) = fixture();
        let ca = solstone_core_sol_link::ca::generate_ca().unwrap();
        let jid = solstone_core_sol_link::ca::jid_from_spki(ca.spki_der()).unwrap();
        let link = dir.path().join("link");
        std::fs::create_dir_all(link.join("ca")).unwrap();
        std::fs::write(link.join("ca/cert.pem"), ca.certificate_pem()).unwrap();
        std::fs::write(link.join("ca/private.pem"), ca.private_key_pem()).unwrap();
        std::fs::write(
            link.join("state.json"),
            json!({"instance_id":jid,"home_label":"private test label"}).to_string(),
        )
        .unwrap();
        let (status, off) = owner(&app, "", Value::Null).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(off["revision"], policy::OFF);
        assert_eq!(off["timeout_seconds"], 300);
        assert!(!reset_local(dir.path()).unwrap());
        for invalid in ["", "１２", "1 2", "-03"] {
            assert_eq!(
                owner(&app, "set", json!({"revision":"off","pin":invalid}))
                    .await
                    .0,
                StatusCode::BAD_REQUEST
            );
        }
        let pin = "000123456789012345678901234567890";
        let (status, on) = owner(&app, "set", json!({"revision":"off","pin":pin})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(on["enabled"], true);
        assert_eq!(on["journal_id"], jid);
        assert_eq!(
            on["mark"],
            json!(mark_from_jid(&jid).unwrap().to_render_spec())
        );
        assert!(!on.to_string().contains("private test label"));
        let bytes = std::fs::read_to_string(dir.path().join("config/journal.json")).unwrap();
        assert!(!bytes.contains(pin));
        assert!(bytes.contains("$argon2id$"));
        let rev = &on["revision"];
        assert_eq!(
            owner(&app, "verify", json!({"revision":rev,"pin":&pin[1..]}))
                .await
                .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            owner(&app, "verify", json!({"revision":rev,"pin":pin}))
                .await
                .1,
            on
        );
        assert_eq!(
            owner(
                &app,
                "timeout",
                json!({"revision":rev,"timeout_seconds":900})
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
        let (status, tight) = owner(
            &app,
            "timeout",
            json!({"revision":rev,"timeout_seconds":60}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_ne!(tight["revision"], *rev);
        assert_eq!(
            owner(&app, "disable", json!({"revision":rev,"current_pin":pin}))
                .await
                .0,
            StatusCode::CONFLICT
        );
        let (status, relaxed) = owner(
            &app,
            "timeout",
            json!({"revision":tight["revision"],"timeout_seconds":900,"current_pin":pin}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (status, changed) = owner(
            &app,
            "change",
            json!({"revision":relaxed["revision"],"current_pin":pin,"pin":"0"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            owner(
                &app,
                "verify",
                json!({"revision":changed["revision"],"pin":"0"})
            )
            .await
            .0,
            StatusCode::OK
        );
        assert_eq!(
            owner(
                &app,
                "verify",
                json!({"revision":changed["revision"],"pin":pin})
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
        let (status, disabled) = owner(
            &app,
            "disable",
            json!({"revision":changed["revision"],"current_pin":"0"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(disabled, off);
        let (_, new) = owner(&app, "set", json!({"revision":"off","pin":"0"})).await;
        assert_ne!(new["revision"], changed["revision"]);
        assert!(reset_local(dir.path()).unwrap());
        assert_eq!(owner(&app, "", Value::Null).await.1, off);
        let config: Value =
            serde_json::from_slice(&std::fs::read(dir.path().join("config/journal.json")).unwrap())
                .unwrap();
        assert_eq!(config, json!({"future":{"keep":true}}));
    }

    #[tokio::test]
    async fn dashboard_lock_concurrent_set_and_cross_action_cooldown() {
        use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
        let (dir, app) = fixture();
        let request = json!({"revision":"off","pin":"0"});
        let (a, b) = tokio::join!(
            owner(&app, "set", request.clone()),
            owner(&app, "set", request)
        );
        assert!(
            (a.0.is_success() && b.0 == StatusCode::CONFLICT)
                || (b.0.is_success() && a.0 == StatusCode::CONFLICT)
        );
        let rev = owner(&app, "", Value::Null).await.1["revision"].clone();
        for (leaf, key) in [
            ("disable", "current_pin"),
            ("verify", "pin"),
            ("timeout", "current_pin"),
            ("change", "current_pin"),
        ] {
            let mut body = json!({"revision":rev,"timeout_seconds":900,"pin":"0"});
            body[key] = json!("00");
            assert_eq!(owner(&app, leaf, body).await.0, StatusCode::UNAUTHORIZED);
        }
        let linked = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            )
            .unwrap(),
            leaf_spki: vec![],
        };
        let (status, refusal) =
            send(&app, "verify", json!({"revision":rev,"pin":"00"}), linked).await;
        assert_eq!(status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(refusal["retry_after"], 30);
        assert_eq!(
            owner(&app, "verify", json!({"revision":rev,"pin":"0"}))
                .await
                .0,
            StatusCode::TOO_MANY_REQUESTS
        );
        let (status, tightened) =
            owner(&app, "timeout", json!({"revision":rev,"timeout_seconds":0})).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(
            owner(
                &app,
                "verify",
                json!({"revision":tightened["revision"],"pin":"0"})
            )
            .await
            .0,
            StatusCode::TOO_MANY_REQUESTS
        );
        assert!(reset_local(dir.path()).unwrap());
        let (_, new) = owner(&app, "set", json!({"revision":"off","pin":"8"})).await;
        assert_eq!(
            owner(
                &app,
                "verify",
                json!({"revision":new["revision"],"pin":"8"})
            )
            .await
            .0,
            StatusCode::OK
        );
        let peer = AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        };
        assert_eq!(
            send(&app, "", Value::Null, peer.clone()).await.0,
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            send(
                &app,
                "disable",
                json!({"revision":new["revision"],"current_pin":"8"}),
                peer
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
    }

    #[tokio::test]
    async fn dashboard_lock_composed_router_keeps_existing_api_access_and_excludes_generic_edits() {
        let (dir, _) = fixture();
        let path = dir.path().join("config/journal.json");
        std::fs::write(&path, br#"{"setup":{"completed_at":1}}"#).unwrap();
        let app = crate::router(dir.path().to_owned());
        let (status, on) = owner(&app, "set", json!({"revision":"off","pin":"000"})).await;
        assert_eq!(status, StatusCode::OK);
        let request = HttpRequest::put("/app/settings/api/config")
            .extension(AccessBasis::Localhost)
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"section":"dashboard_lock","data":{"timeout_seconds":900}}).to_string(),
            ))
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert!(response.status().is_client_error());
        let shell = app
            .clone()
            .oneshot(
                HttpRequest::get("/api/shell")
                    .extension(AccessBasis::Localhost)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(shell.status(), StatusCode::OK);
        let value: Value =
            serde_json::from_slice(&to_bytes(shell.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert!(value["app_names"].is_array());
        assert_eq!(
            owner(
                &app,
                "verify",
                json!({"revision":on["revision"],"pin":"000"})
            )
            .await
            .1,
            on
        );
    }

    #[tokio::test]
    async fn dashboard_lock_portable_snapshot_retains_only_its_own_pin() {
        use solstone_core_journal_archive::{ArchiveSource, EncodeArchiveRequest, encode_archive};
        use std::io::{Read, Seek};

        let (journal, app) = fixture();
        let (_, original) = owner(&app, "set", json!({"revision":"off","pin":"000"})).await;
        let source = ArchiveSource::open(journal.path()).unwrap();
        let mut output = tempfile::tempfile().unwrap();
        encode_archive(
            &EncodeArchiveRequest {
                source: &source,
                solstone_version: env!("CARGO_PKG_VERSION"),
                exported_at: "2026-12-02T00:00:00Z",
                day_window: None,
            },
            &mut output,
        )
        .unwrap();
        output.rewind().unwrap();
        let mut archive = zip::ZipArchive::new(output).unwrap();
        let mut snapshot = Vec::new();
        archive
            .by_name("config/journal.json")
            .unwrap()
            .read_to_end(&mut snapshot)
            .unwrap();
        let (status, _) = owner(
            &app,
            "change",
            json!({"revision":original["revision"],"current_pin":"000","pin":"9"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let (copy, restored) = fixture();
        std::fs::write(copy.path().join("config/journal.json"), snapshot).unwrap();
        assert_eq!(
            owner(
                &restored,
                "verify",
                json!({"revision":original["revision"],"pin":"9"})
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            owner(
                &restored,
                "verify",
                json!({"revision":original["revision"],"pin":"000"})
            )
            .await
            .0,
            StatusCode::OK
        );
        assert!(reset_local(copy.path()).unwrap());
        assert_eq!(owner(&app, "", Value::Null).await.1["enabled"], true);
    }

    #[test]
    fn dashboard_lock_cooldown_expires_and_caps_at_five_minutes() {
        let now = Instant::now();
        let mut counter = Attempts::default();
        for _ in 0..4 {
            assert!(matches!(counter.miss(now), Failure::Wrong));
        }
        for wait in [30, 60, 120, 240, 300, 300] {
            assert!(matches!(counter.miss(now), Failure::Cooldown(seconds) if seconds==wait));
            assert_eq!(
                counter.remaining(now + Duration::from_millis(99)),
                Some(wait)
            );
            assert_eq!(counter.remaining(now + Duration::from_secs(wait)), None);
        }
    }

    #[tokio::test]
    async fn dashboard_lock_recovers_malformed_policy_and_preserves_unreadable_config() {
        let (dir, app) = fixture();
        let path = dir.path().join("config/journal.json");
        std::fs::write(&path, br#"{"future":7,"dashboard_lock":null}"#).unwrap();
        let (status, bad) = owner(&app, "", Value::Null).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(bad["reason_code"], "dashboard_lock_invalid");
        assert!(reset_local(dir.path()).unwrap());
        assert_eq!(owner(&app, "", Value::Null).await.1["enabled"], false);
        std::fs::write(&path, b"{broken").unwrap();
        assert_eq!(
            owner(&app, "", Value::Null).await.1["reason_code"],
            "dashboard_lock_unavailable"
        );
        assert!(reset_local(dir.path()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), b"{broken");
    }
}
