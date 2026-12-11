// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Path as RoutePath, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import::bluesky::{
    identity::Proof,
    repository::{Kind, Repository},
    store::{self, Selection},
    sync,
};
use solstone_core_oauth::{
    atproto_client::ResolvedIdentity,
    callback::{
        CallbackOutcome, CallbackPolicy, LoopbackBindSpec, LoopbackHost, LoopbackListener,
        parse_callback_url, receive_loopback_callback, respond_to_callback_stream,
    },
    random_token,
    ssrf::SsrfHttpsClient,
};
use std::path::{Path, PathBuf};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
type Error = (StatusCode, &'static str);
type ResultBody = Result<Value, Error>;
const TTL: Duration = Duration::from_secs(600);
fn storage() -> Error {
    (StatusCode::SERVICE_UNAVAILABLE, "storage")
}
fn expired() -> Error {
    (StatusCode::GONE, "expired")
}
fn owner(basis: AccessBasis) -> Result<Option<String>, Error> {
    match basis {
        AccessBasis::Localhost => Ok(None),
        AccessBasis::LinkedDevice { cid, .. } => Ok(Some(cid.as_str().to_owned())),
        AccessBasis::PairingPeer { .. } => Err((StatusCode::FORBIDDEN, "owner_required")),
    }
}
fn store_error(e: store::Error) -> Error {
    (
        match e {
            store::Error::Changed | store::Error::Busy => StatusCode::CONFLICT,
            store::Error::Invalid => StatusCode::BAD_REQUEST,
            _ => StatusCode::SERVICE_UNAVAILABLE,
        },
        e.code(),
    )
}
async fn run(work: impl FnOnce() -> ResultBody + Send + 'static) -> Response {
    let (status, body) = match tokio::task::spawn_blocking(work)
        .await
        .unwrap_or(Err(storage()))
    {
        Ok(value) => (StatusCode::OK, value),
        Err((status, code)) => (status, json!({"error":code,"error_code":code})),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}
enum Step {
    Pending(Box<Proof>),
    Exchanging,
    Verified(Box<Preview>),
    Failed(&'static str),
}
struct Preview {
    identity: ResolvedIdentity,
    counts: Value,
    unsupported: Value,
    estimate: Value,
}
struct Attempt {
    id: String,
    root: PathBuf,
    owner: Option<String>,
    started: Instant,
    cancelled: AtomicBool,
    policy: CallbackPolicy,
    step: Mutex<Step>,
}
impl Attempt {
    fn live(&self) -> bool {
        self.started.elapsed() < TTL && !self.cancelled.load(Ordering::Acquire)
    }
    fn status(&self) -> ResultBody {
        if !self.live() {
            return Ok(json!({"state":"expired"}));
        }
        Ok(match &*self.step.lock().map_err(|_| storage())? {
            Step::Pending(_) | Step::Exchanging => json!({"state":"pending"}),
            Step::Failed(code) => json!({"state":"failed","error_code":code,"error":code}),
            Step::Verified(preview) => {
                let identity = &preview.identity;
                let connected = store::connected(&self.root, &identity.did).map_err(store_error)?;
                json!({
                    "state":"signed_in", "did":identity.did, "handle":identity.handle, "pds":identity.pds,
                    "granted_scope":"atproto", "already_connected":connected, "counts":preview.counts,
                    "unsupported_collections":preview.unsupported, "estimate":preview.estimate
                })
            }
        })
    }
    fn preview(&self, identity: &ResolvedIdentity) {
        use solstone_core_import::{bluesky::repository::Record, size::BulkReviewWork};
        use std::collections::BTreeSet;
        let http = SsrfHttpsClient::new();
        let repo = Repository {
            http: &http,
            identity,
        };
        let head = repo.head().ok();
        if let Ok(names) = repo.collections()
            && let Ok(mut step) = self.step.lock()
            && let Step::Verified(preview) = &mut *step
        {
            let additional = names
                .into_iter()
                .filter(|name| !Kind::ALL.iter().any(|kind| kind.collection() == name));
            preview.unsupported = json!(
                additional
                    .map(|name| json!({"collection":name,"count":null}))
                    .collect::<Vec<_>>()
            );
        }
        let zone = solstone_core_journal_config::owner_zone(&self.root);
        let mut days = BTreeSet::new();
        let mut total = 0;
        let mut attachments = 0;
        let mut complete = true;
        for kind in Kind::ALL {
            let mut cursor = None;
            let mut seen = BTreeSet::new();
            let mut uris = BTreeSet::new();
            loop {
                if !self.live() {
                    return;
                }
                let Ok(page) = repo.list(kind, cursor.as_deref()) else {
                    return;
                };
                for row in page.records {
                    let Ok(record) = Record::read(&identity.did, kind, row) else {
                        complete = false;
                        continue;
                    };
                    if !uris.insert(record.uri.clone()) {
                        continue;
                    }
                    if let Ok(time) = solstone_core_time::parse_rfc3339(&record.time) {
                        days.insert(time.timestamp().to_zoned_datetime(zone.clone()).date());
                    }
                    attachments +=
                        solstone_core_import::bluesky::media::estimated_attachment_work(&record);
                }
                cursor = page.cursor;
                match cursor.as_ref() {
                    Some(next) if !seen.insert(next.clone()) => return,
                    None => break,
                    _ => {}
                }
            }
            total += uris.len();
            if let Ok(mut step) = self.step.lock()
                && let Step::Verified(preview) = &mut *step
            {
                preview.counts[kind.word()] = json!(uris.len());
            }
        }
        if complete
            && head.is_some()
            && repo.head().ok() == head
            && let Ok(mut step) = self.step.lock()
            && let Step::Verified(preview) = &mut *step
        {
            let work = BulkReviewWork {
                changed_segments: total,
                attachment_thoughts: attachments,
            };
            preview.estimate = json!({"segments":total,"days":days.len(),"thoughts":work.estimated_thoughts(),"selection":"all_history"});
        }
    }
    fn finish(self: &Arc<Self>, outcome: CallbackOutcome) -> ResultBody {
        if !self.live() {
            return Err(expired());
        }
        if matches!(outcome, CallbackOutcome::Ignored(_)) {
            return Err((StatusCode::BAD_REQUEST, "callback"));
        }
        let proof = {
            let mut step = self.step.lock().map_err(|_| storage())?;
            if !matches!(*step, Step::Pending(_)) {
                drop(step);
                return self.status();
            }
            match std::mem::replace(&mut *step, Step::Exchanging) {
                Step::Pending(proof) => proof,
                _ => unreachable!(),
            }
        };
        let result = match outcome {
            CallbackOutcome::Accepted(callback) => proof.finish(&SsrfHttpsClient::new(), &callback),
            _ => Err("cancelled"),
        };
        if !self.live() {
            return Err(expired());
        }
        match result {
            Ok(identity) => {
                *self.step.lock().map_err(|_| storage())? = Step::Verified(Box::new(Preview {
                    identity: identity.clone(),
                    counts: json!({"post":null,"article":null,"like":null,"repost":null}),
                    unsupported: Value::Null,
                    estimate: Value::Null,
                }));
                let attempt = Arc::clone(self);
                std::thread::Builder::new()
                    .name("social-history-preview".into())
                    .spawn(move || attempt.preview(&identity))
                    .map_err(|_| storage())?;
            }
            Err(code) => {
                *self.step.lock().map_err(|_| storage())? = Step::Failed(code);
            }
        }
        self.status()
    }
}

#[derive(Clone)]
struct Service {
    root: PathBuf,
    slot: Arc<Mutex<Option<Arc<Attempt>>>>,
}
impl Service {
    fn attempt(&self, id: &str, basis: AccessBasis) -> Result<Arc<Attempt>, Error> {
        let owner = owner(basis)?;
        self.slot
            .lock()
            .map_err(|_| storage())?
            .as_ref()
            .filter(|a| a.owner == owner && a.id == id && a.live())
            .cloned()
            .ok_or_else(expired)
    }
}
#[derive(Deserialize)]
struct Start {
    handle: String,
    redirect_uri: Option<String>,
}
async fn start(
    State(service): State<Service>,
    Extension(basis): Extension<AccessBasis>,
    Json(body): Json<Start>,
) -> Response {
    run(move || {
        let owner = owner(basis)?;
        let listener = if body.redirect_uri.is_none() {
            let spec = LoopbackBindSpec::ephemeral(LoopbackHost::Ipv4Loopback, "/callback");
            Some(LoopbackListener::bind(&spec).map_err(|_| storage())?)
        } else {
            None
        };
        let redirect = body
            .redirect_uri
            .or_else(|| listener.as_ref().map(|l| l.redirect_uri().to_owned()))
            .ok_or_else(storage)?;
        let proof = Proof::begin(&SsrfHttpsClient::new(), &body.handle, &redirect)
            .map_err(|code| (StatusCode::BAD_REQUEST, code))?;
        let id = random_token(24).map_err(|_| storage())?;
        let policy = proof.policy();
        let start = json!({
            "attempt_id":id, "authorize_url":proof.authorize_url(),
            "expected_state":policy.expected_state,"redirect_uri":redirect
        });
        let attempt = Arc::new(Attempt {
            id,
            root: service.root.clone(),
            owner,
            started: Instant::now(),
            policy,
            cancelled: AtomicBool::new(false),
            step: Mutex::new(Step::Pending(Box::new(proof))),
        });
        {
            let mut slot = service.slot.lock().map_err(|_| storage())?;
            if slot
                .as_ref()
                .is_some_and(|other| other.live() && other.owner != attempt.owner)
            {
                return Err((StatusCode::CONFLICT, "busy"));
            }
            if let Some(old) = slot.replace(Arc::clone(&attempt)) {
                old.cancelled.store(true, Ordering::Release);
            }
        }
        if let Some(listener) = listener {
            std::thread::Builder::new()
                .name("social-account-proof".into())
                .spawn(move || {
                    if let Ok(mut callback) = receive_loopback_callback(
                        &listener,
                        &attempt.policy,
                        TTL,
                        &attempt.cancelled,
                    ) {
                        let success = attempt
                            .finish(callback.outcome)
                            .is_ok_and(|r| r["state"] == "signed_in");
                        respond_to_callback_stream(Some(&mut callback.stream), success);
                    }
                })
                .map_err(|_| storage())?;
        }
        Ok(start)
    })
    .await
}
async fn progress(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    run(move || match s.attempt(&id, b) {
        Ok(a) => a.status(),
        Err((StatusCode::GONE, _)) => Ok(json!({"state":"expired"})),
        Err(e) => Err(e),
    })
    .await
}
async fn cancel(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    run(move || {
        let owner = owner(b)?;
        let mut slot = s.slot.lock().map_err(|_| storage())?;
        let attempt = slot
            .as_ref()
            .filter(|a| a.owner == owner && a.id == id && a.live())
            .ok_or_else(expired)?;
        attempt.cancelled.store(true, Ordering::Release);
        slot.take();
        Ok(json!({"state":"expired"}))
    })
    .await
}
#[derive(Deserialize)]
struct Callback {
    attempt_id: String,
    callback_url: String,
}
async fn callback(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Callback>,
) -> Response {
    run(move || {
        let a = s.attempt(&c.attempt_id, b)?;
        a.finish(parse_callback_url(&c.callback_url, &a.policy))
    })
    .await
}
#[derive(Deserialize)]
struct Confirm {
    attempt_id: String,
    selection: Selection,
}
async fn confirm(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Confirm>,
) -> Response {
    run(move || {
        let owner = owner(b)?;
        let mut slot = s.slot.lock().map_err(|_| storage())?;
        let attempt = slot
            .as_ref()
            .filter(|a| a.owner == owner && a.id == c.attempt_id && a.live())
            .ok_or_else(expired)?;
        let step = attempt.step.lock().map_err(|_| storage())?;
        let Step::Verified(preview) = &*step else {
            return Err((StatusCode::CONFLICT, "proof_required"));
        };
        store::confirm(&s.root, &preview.identity, c.selection).map_err(store_error)?;
        let did = preview.identity.did.clone();
        drop(step);
        attempt.cancelled.store(true, Ordering::Release);
        slot.take();
        drop(slot);
        start_sync(s.root.clone(), did)?;
        store::status(&s.root).map_err(store_error)
    })
    .await
}
fn start_sync(root: PathBuf, did: String) -> Result<(), Error> {
    std::thread::Builder::new()
        .name("social-source-sync".into())
        .spawn(move || {
            let _ = sync::account(&root, &did);
        })
        .map_err(|_| storage())?;
    Ok(())
}
#[derive(Deserialize)]
struct Did {
    did: String,
}
#[derive(Deserialize)]
struct Change {
    did: String,
    selection: Selection,
}
async fn select(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Change>,
) -> Response {
    run(move || {
        owner(b)?;
        store::select(&s.root, &c.did, c.selection).map_err(store_error)?;
        start_sync(s.root.clone(), c.did)?;
        store::status(&s.root).map_err(store_error)
    })
    .await
}
async fn check(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Did>,
) -> Response {
    run(move || {
        owner(b)?;
        match store::can_check(&s.root, &c.did).map_err(store_error)? {
            None => return Err((StatusCode::NOT_FOUND, "account")),
            Some(false) => return Ok(json!({"accepted":false, "phase":"paused"})),
            Some(true) => {}
        }
        start_sync(s.root, c.did)?;
        Ok(json!({"accepted":true}))
    })
    .await
}
async fn disconnect(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Did>,
) -> Response {
    run(move || {
        owner(b)?;
        store::disconnect(&s.root, &c.did).map_err(store_error)?;
        store::status(&s.root).map_err(store_error)
    })
    .await
}
async fn preview(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    if owner(b).is_err() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let bytes = tokio::task::spawn_blocking(move || {
        solstone_core_import::bluesky::media::owner_preview(&s.root, &id)
    })
    .await;
    match bytes {
        Ok(Some(bytes)) => (
            [
                (header::CONTENT_TYPE, "image/jpeg"),
                (header::CACHE_CONTROL, "private, no-store"),
                (header::X_CONTENT_TYPE_OPTIONS, "nosniff"),
            ],
            bytes,
        )
            .into_response(),
        Ok(None) => StatusCode::NOT_FOUND.into_response(),
        Err(_) => StatusCode::SERVICE_UNAVAILABLE.into_response(),
    }
}
async fn status(State(s): State<Service>, Extension(b): Extension<AccessBasis>) -> Response {
    run(move || {
        owner(b)?;
        store::status(&s.root).map_err(store_error)
    })
    .await
}
pub fn catalog_summary(root: &Path) -> (crate::CatalogSyncState, Option<String>, bool) {
    match store::catalog(root) {
        Err(_) => (
            crate::CatalogSyncState::Attention,
            Some("storage".into()),
            true,
        ),
        Ok(store::CatalogState::Attention) => (
            crate::CatalogSyncState::Attention,
            Some("account".into()),
            true,
        ),
        Ok(store::CatalogState::Connected) => (crate::CatalogSyncState::Connected, None, false),
        Ok(store::CatalogState::Paused) => (crate::CatalogSyncState::Paused, None, false),
        Ok(store::CatalogState::Disconnected) => {
            (crate::CatalogSyncState::Disconnected, None, false)
        }
        Ok(store::CatalogState::Available) => (crate::CatalogSyncState::Available, None, false),
    }
}
#[derive(Deserialize)]
struct Pause {
    did: String,
    paused: bool,
}
async fn pause(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(c): Json<Pause>,
) -> Response {
    run(move || {
        owner(b)?;
        store::pause(&s.root, &c.did, c.paused).map_err(store_error)?;
        if !c.paused {
            start_sync(s.root.clone(), c.did)?;
        }
        store::status(&s.root).map_err(store_error)
    })
    .await
}
pub(super) fn routes(root: PathBuf) -> Router {
    Router::new()
        .route("/app/settings/api/bluesky", get(status))
        .route("/app/settings/api/bluesky/media/{id}", get(preview))
        .route("/app/settings/api/bluesky/signin", post(start))
        .route(
            "/app/settings/api/bluesky/signin/{id}",
            get(progress).delete(cancel),
        )
        .route("/app/settings/api/bluesky/callback", post(callback))
        .route("/app/settings/api/bluesky/confirm", post(confirm))
        .route("/app/settings/api/bluesky/selection", post(select))
        .route("/app/settings/api/bluesky/sync", post(check))
        .route("/app/settings/api/bluesky/pause", post(pause))
        .route("/app/settings/api/bluesky/disconnect", post(disconnect))
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(Service {
            root,
            slot: Default::default(),
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn status_and_expired_confirmation_leave_a_fresh_journal_empty() {
        let root = tempfile::tempdir().unwrap();
        let router = routes(root.path().to_path_buf()).layer(Extension(AccessBasis::Localhost));
        let response = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            serde_json::from_slice::<Value>(&to_bytes(response.into_body(), 4096).await.unwrap())
                .unwrap(),
            json!({"accounts":[]})
        );
        let response=router.clone().oneshot(Request::post("/app/settings/api/bluesky/confirm")
            .header("content-type","application/json").body(Body::from(json!({"attempt_id":"expired-fixture","did":"did:plc:unverified","selection":{"kinds":["post"],"since":null,"future_only":false}}).to_string())).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::GONE);
        assert!(!root.path().join("imports").exists());
        assert_eq!(
            catalog_summary(root.path()).0,
            crate::CatalogSyncState::Available
        );
    }
}
