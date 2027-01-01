// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, Path as RoutePath, Query, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import::bluesky::{
    identity::Proof,
    likes,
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
    done: bool,
}
struct Attempt {
    id: String,
    root: PathBuf,
    owner: Option<String>,
    handle: String,
    authorize_url: String,
    expected_state: String,
    redirect_uri: String,
    resumable_pending: bool,
    started: Instant,
    cancelled: AtomicBool,
    policy: CallbackPolicy,
    step: Mutex<Step>,
}
fn verified_payload(
    root: &Path,
    id: &str,
    identity: &ResolvedIdentity,
    counts: &Value,
    unsupported: &Value,
    estimate: &Value,
    preview_done: bool,
) -> ResultBody {
    let connected = store::connected(root, &identity.did).map_err(store_error)?;
    Ok(json!({
        "attempt_id": id,
        "state": "signed_in",
        "did": identity.did,
        "handle": identity.handle,
        "pds": identity.pds,
        "granted_scope": "atproto",
        "already_connected": connected,
        "counts": counts,
        "unsupported_collections": unsupported,
        "estimate": estimate,
        "preview_done": preview_done,
    }))
}
impl Attempt {
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    fn live_pending(&self) -> bool {
        self.started.elapsed() < TTL && !self.is_cancelled()
    }
    fn is_in_flight_for_busy(&self) -> bool {
        if !self.live_pending() {
            return false;
        }
        self.step
            .lock()
            .is_ok_and(|step| matches!(*step, Step::Pending(_) | Step::Exchanging))
    }
    fn status_for(&self, caller: &Option<String>) -> Result<Option<Value>, Error> {
        if self.is_cancelled() {
            return Ok(None);
        }
        let step = self.step.lock().map_err(|_| storage())?;
        if self.is_cancelled() {
            return Ok(None);
        }
        match &*step {
            Step::Pending(_) | Step::Exchanging => {
                if &self.owner != caller || self.started.elapsed() >= TTL {
                    Ok(None)
                } else {
                    Ok(Some(json!({"attempt_id": self.id, "state": "pending"})))
                }
            }
            Step::Failed(code) => {
                if &self.owner != caller || self.started.elapsed() >= TTL {
                    Ok(None)
                } else {
                    Ok(Some(json!({
                        "attempt_id": self.id,
                        "state": "failed",
                        "error_code": code,
                        "error": code
                    })))
                }
            }
            Step::Verified(preview) => verified_payload(
                &self.root,
                &self.id,
                &preview.identity,
                &preview.counts,
                &preview.unsupported,
                &preview.estimate,
                preview.done,
            )
            .map(Some),
        }
    }
    fn pending_status_for(&self, caller: &Option<String>) -> Result<Option<Value>, Error> {
        if self.is_cancelled() {
            return Ok(None);
        }
        let step = self.step.lock().map_err(|_| storage())?;
        if self.is_cancelled() {
            return Ok(None);
        }
        match &*step {
            Step::Pending(_) | Step::Exchanging => {
                if self.resumable_pending && &self.owner == caller && self.started.elapsed() < TTL {
                    Ok(Some(json!({
                        "attempt_id": self.id,
                        "state": "pending",
                        "handle": self.handle,
                        "authorize_url": self.authorize_url,
                        "expected_state": self.expected_state,
                        "redirect_uri": self.redirect_uri,
                    })))
                } else {
                    Ok(None)
                }
            }
            Step::Verified(preview) => verified_payload(
                &self.root,
                &self.id,
                &preview.identity,
                &preview.counts,
                &preview.unsupported,
                &preview.estimate,
                preview.done,
            )
            .map(Some),
            Step::Failed(_) => Ok(None),
        }
    }
    fn preview(&self, identity: &ResolvedIdentity) {
        self.run_preview(identity);
        if self.is_cancelled() {
            return;
        }
        let snapshot = {
            let Ok(mut step) = self.step.lock() else {
                return;
            };
            if self.is_cancelled() {
                return;
            }
            let Step::Verified(preview) = &mut *step else {
                return;
            };
            preview.done = true;
            (
                preview.counts.clone(),
                preview.unsupported.clone(),
                preview.estimate.clone(),
            )
        };
        let _ = store::update_pending_preview(
            &self.root,
            &self.id,
            &snapshot.0,
            &snapshot.1,
            &snapshot.2,
            true,
        );
    }
    fn run_preview(&self, identity: &ResolvedIdentity) {
        let http = SsrfHttpsClient::new();
        self.run_preview_with_http(identity, &http);
    }
    fn run_preview_with_http(
        &self,
        identity: &ResolvedIdentity,
        http: &dyn solstone_core_oauth::ssrf::OAuthHttpClient,
    ) {
        use solstone_core_import::{bluesky::repository::Record, size::BulkReviewWork};
        use std::collections::BTreeSet;
        if self.is_cancelled() || !solstone_core_import::work_continues() {
            return;
        }
        let repo = Repository { http, identity };
        let head = repo.head().ok();
        if let Ok(names) = repo.collections() {
            let snapshot = {
                let Ok(mut step) = self.step.lock() else {
                    return;
                };
                if self.is_cancelled() {
                    return;
                }
                let Step::Verified(preview) = &mut *step else {
                    return;
                };
                let additional = names.into_iter().filter(|name| {
                    !Kind::ALL
                        .iter()
                        .flat_map(|kind| kind.collections().iter().copied())
                        .any(|collection| collection == name)
                });
                preview.unsupported = json!(
                    additional
                        .map(|name| json!({"collection":name,"count":null}))
                        .collect::<Vec<_>>()
                );
                (
                    preview.counts.clone(),
                    preview.unsupported.clone(),
                    preview.estimate.clone(),
                )
            };
            let _ = store::update_pending_preview(
                &self.root,
                &self.id,
                &snapshot.0,
                &snapshot.1,
                &snapshot.2,
                false,
            );
        }
        let zone = solstone_core_journal_config::owner_zone(&self.root);
        let mut days = BTreeSet::new();
        let mut total = 0;
        let mut attachments = 0;
        let mut complete = true;
        for kind in Kind::ALL {
            let mut uris = BTreeSet::new();
            for &collection in kind.collections() {
                let mut cursor = None;
                let mut seen = BTreeSet::new();
                loop {
                    if self.is_cancelled() || !solstone_core_import::work_continues() {
                        return;
                    }
                    let Ok(page) = repo.list(collection, cursor.as_deref()) else {
                        return;
                    };
                    for row in page.records {
                        let record = match Record::read(&identity.did, kind, collection, row) {
                            Ok(Some(record)) => record,
                            Ok(None) => continue,
                            Err(_) => {
                                complete = false;
                                continue;
                            }
                        };
                        if !uris.insert(record.uri.clone()) {
                            continue;
                        }
                        if let Ok(time) = solstone_core_time::parse_rfc3339(&record.time) {
                            days.insert(time.timestamp().to_zoned_datetime(zone.clone()).date());
                        }
                        attachments +=
                            solstone_core_import::bluesky::media::estimated_attachment_work(
                                &record,
                            );
                    }
                    cursor = page.cursor;
                    match cursor.as_ref() {
                        Some(next) if !seen.insert(next.clone()) => return,
                        None => break,
                        _ => {}
                    }
                }
            }
            total += uris.len();
            let snapshot = {
                let Ok(mut step) = self.step.lock() else {
                    return;
                };
                if self.is_cancelled() {
                    return;
                }
                let Step::Verified(preview) = &mut *step else {
                    return;
                };
                preview.counts[kind.word()] = json!(uris.len());
                (
                    preview.counts.clone(),
                    preview.unsupported.clone(),
                    preview.estimate.clone(),
                )
            };
            let _ = store::update_pending_preview(
                &self.root,
                &self.id,
                &snapshot.0,
                &snapshot.1,
                &snapshot.2,
                false,
            );
        }
        if complete
            && head.is_some()
            && repo.head().ok() == head
            && let Ok(mut step) = self.step.lock()
            && !self.is_cancelled()
            && let Step::Verified(preview) = &mut *step
        {
            let work = BulkReviewWork {
                changed_segments: total,
                attachment_thoughts: attachments,
            };
            preview.estimate = json!({"segments":total,"days":days.len(),"thoughts":work.estimated_thoughts(),"selection":"all_history"});
        }
    }
    fn complete_exchange(
        self: &Arc<Self>,
        result: Result<ResolvedIdentity, &'static str>,
        spawn_preview: bool,
    ) -> ResultBody {
        let mut step = self.step.lock().map_err(|_| storage())?;
        if !self.live_pending() {
            *step = Step::Failed("expired");
            return Err(expired());
        }
        match result {
            Ok(identity) => {
                let counts = json!({"post":null,"article":null,"like":null,"repost":null});
                if store::save_pending(
                    &self.root,
                    &self.id,
                    &identity,
                    &counts,
                    &Value::Null,
                    &Value::Null,
                    !spawn_preview,
                )
                .is_err()
                {
                    *step = Step::Failed("storage");
                    return Err(storage());
                }
                *step = Step::Verified(Box::new(Preview {
                    identity: identity.clone(),
                    counts,
                    unsupported: Value::Null,
                    estimate: Value::Null,
                    done: !spawn_preview,
                }));
                drop(step);
                if spawn_preview {
                    let attempt = Arc::clone(self);
                    if std::thread::Builder::new()
                        .name("social-history-preview".into())
                        .spawn(move || attempt.preview(&identity))
                        .is_err()
                        && let Ok(mut s) = self.step.lock()
                        && let Step::Verified(preview) = &mut *s
                    {
                        preview.done = true;
                        let _ = store::update_pending_preview(
                            &self.root,
                            &self.id,
                            &preview.counts,
                            &preview.unsupported,
                            &preview.estimate,
                            true,
                        );
                    }
                }
            }
            Err(code) => {
                *step = Step::Failed(code);
                drop(step);
            }
        }
        self.status_for(&self.owner)?.ok_or_else(expired)
    }
    fn finish(self: &Arc<Self>, outcome: CallbackOutcome) -> ResultBody {
        if !self.live_pending() {
            return Err(expired());
        }
        if matches!(outcome, CallbackOutcome::Ignored(_)) {
            return Err((StatusCode::BAD_REQUEST, "callback"));
        }
        let proof = {
            let mut step = self.step.lock().map_err(|_| storage())?;
            if !matches!(*step, Step::Pending(_)) {
                drop(step);
                return self.status_for(&self.owner)?.ok_or_else(expired);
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
        self.complete_exchange(result, true)
    }
}

#[derive(Clone)]
struct Service {
    root: PathBuf,
    review: Arc<Mutex<Option<OpenReview>>>,
    slot: Arc<Mutex<Option<Arc<Attempt>>>>,
}
impl Service {
    fn pending_attempt(&self, id: &str, basis: AccessBasis) -> Result<Arc<Attempt>, Error> {
        let caller = owner(basis)?;
        self.slot
            .lock()
            .map_err(|_| storage())?
            .as_ref()
            .filter(|a| a.owner == caller && a.id == id && a.live_pending())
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
        let caller = owner(basis)?;
        let listener = if body.redirect_uri.is_none() {
            let spec = LoopbackBindSpec::ephemeral(LoopbackHost::Ipv4Loopback, "/callback");
            Some(LoopbackListener::bind(&spec).map_err(|_| storage())?)
        } else {
            None
        };
        let resumable_pending = listener.is_some();
        let redirect = body
            .redirect_uri
            .or_else(|| listener.as_ref().map(|l| l.redirect_uri().to_owned()))
            .ok_or_else(storage)?;
        let proof = Proof::begin(&SsrfHttpsClient::new(), &body.handle, &redirect)
            .map_err(|code| (StatusCode::BAD_REQUEST, code))?;
        let id = random_token(24).map_err(|_| storage())?;
        let policy = proof.policy();
        let authorize_url = proof.authorize_url().to_owned();
        let expected_state = policy.expected_state.clone();
        let start = json!({
            "attempt_id": id,
            "authorize_url": authorize_url,
            "expected_state": expected_state,
            "redirect_uri": redirect,
        });
        let attempt = Arc::new(Attempt {
            id,
            root: service.root.clone(),
            owner: caller,
            handle: body.handle,
            authorize_url,
            expected_state,
            redirect_uri: redirect,
            resumable_pending,
            started: Instant::now(),
            policy,
            cancelled: AtomicBool::new(false),
            step: Mutex::new(Step::Pending(Box::new(proof))),
        });
        {
            let mut slot = service.slot.lock().map_err(|_| storage())?;
            if slot
                .as_ref()
                .is_some_and(|other| other.is_in_flight_for_busy() && other.owner != attempt.owner)
            {
                return Err((StatusCode::CONFLICT, "busy"));
            }
            if let Some(old) = slot.replace(Arc::clone(&attempt)) {
                let _guard = old.step.lock();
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
    run(move || {
        let caller = owner(b)?;
        let slot_attempt = s
            .slot
            .lock()
            .map_err(|_| storage())?
            .as_ref()
            .filter(|a| a.id == id)
            .cloned();
        if let Some(a) = slot_attempt
            && let Some(val) = a.status_for(&caller)?
        {
            return Ok(val);
        }
        if let Some(p) = store::get_pending(&s.root).map_err(store_error)?
            && p.id == id
        {
            return verified_payload(
                &s.root,
                &p.id,
                &p.identity,
                &p.counts,
                &p.unsupported,
                &p.estimate,
                true,
            );
        }
        Ok(json!({"state":"expired"}))
    })
    .await
}
async fn cancel(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    RoutePath(id): RoutePath<String>,
) -> Response {
    run(move || {
        let caller = owner(b)?;
        let mut matched_slot = false;
        {
            let mut slot = s.slot.lock().map_err(|_| storage())?;
            if let Some(attempt) = slot.as_ref().filter(|a| a.id == id).cloned() {
                let step = attempt.step.lock().map_err(|_| storage())?;
                let can_cancel = !attempt.is_cancelled()
                    && (matches!(*step, Step::Verified(_))
                        || (attempt.owner == caller && attempt.started.elapsed() < TTL));
                if can_cancel {
                    attempt.cancelled.store(true, Ordering::Release);
                    drop(step);
                    slot.take();
                    matched_slot = true;
                }
            }
        }
        let matched_disk = store::clear_pending(&s.root, &id).map_err(store_error)?;
        if matched_slot || matched_disk {
            Ok(json!({"state":"expired"}))
        } else {
            Err(expired())
        }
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
        let a = s.pending_attempt(&c.attempt_id, b)?;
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
        let caller = owner(b)?;
        {
            let slot = s.slot.lock().map_err(|_| storage())?;
            if let Some(attempt) = slot.as_ref().filter(|a| a.id == c.attempt_id)
                && !attempt.is_cancelled()
            {
                let step = attempt.step.lock().map_err(|_| storage())?;
                if matches!(*step, Step::Pending(_) | Step::Exchanging | Step::Failed(_))
                    && attempt.owner == caller
                    && attempt.started.elapsed() < TTL
                {
                    return Err((StatusCode::CONFLICT, "proof_required"));
                }
            }
        }
        let Some(did) =
            store::confirm_pending(&s.root, &c.attempt_id, c.selection).map_err(store_error)?
        else {
            return Err(expired());
        };
        {
            let mut slot = s.slot.lock().map_err(|_| storage())?;
            if let Some(attempt) = slot.as_ref().filter(|a| a.id == c.attempt_id).cloned() {
                let _guard = attempt.step.lock();
                attempt.cancelled.store(true, Ordering::Release);
                slot.take();
            }
        }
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
        let caller = owner(b)?;
        let mut body = store::status(&s.root).map_err(store_error)?;
        if body["accounts"].as_array().is_some_and(|a| {
            a.iter()
                .any(|v| v["likes_job"]["left"].as_u64().unwrap_or(0) > 0)
        }) {
            wake(s.root.clone());
        }
        let slot_attempt = s.slot.lock().map_err(|_| storage())?.clone();
        let pending = if let Some(a) = slot_attempt {
            a.pending_status_for(&caller)?
        } else {
            None
        };
        let pending = match pending {
            Some(val) => Some(val),
            None => match store::get_pending(&s.root).map_err(store_error)? {
                Some(p) => Some(verified_payload(
                    &s.root,
                    &p.id,
                    &p.identity,
                    &p.counts,
                    &p.unsupported,
                    &p.estimate,
                    true,
                )?),
                None => None,
            },
        };
        if let Some(pending_val) = pending
            && let Some(obj) = body.as_object_mut()
        {
            obj.insert("pending_setup".to_owned(), pending_val);
        }
        Ok(body)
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
        Ok(store::CatalogState::SettingUp) => (crate::CatalogSyncState::SettingUp, None, false),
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
struct OpenReview {
    token: String,
    caller: Option<String>,
    touched: Instant,
    list: Arc<likes::Review>,
}

#[derive(Deserialize)]
struct Browse {
    did: Option<String>,
    token: Option<String>,
    from: Option<String>,
    through: Option<String>,
    offset: Option<usize>,
}

impl Service {
    fn review(
        &self,
        token: &str,
        caller: Option<String>,
        consume: bool,
    ) -> Result<Arc<likes::Review>, Error> {
        let mut slot = self.review.lock().map_err(|_| storage())?;
        let opened = slot
            .as_mut()
            .filter(|v| v.caller == caller && v.token == token && v.touched.elapsed() < TTL)
            .ok_or_else(expired)?;
        opened.touched = Instant::now();
        let list = opened.list.clone();
        if consume {
            *slot = None;
        }
        Ok(list)
    }
}

async fn browse(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Query(q): Query<Browse>,
) -> Response {
    run(move || {
        let caller = owner(b)?;
        let (token, list) = if let Some(token) = q.token {
            let list = s.review(&token, caller, false)?;
            (token, list)
        } else {
            let list = Arc::new(
                likes::Review::open(&s.root, q.did.ok_or_else(expired)?).map_err(store_error)?,
            );
            let token = random_token(24).map_err(|_| storage())?;
            *s.review.lock().map_err(|_| storage())? = Some(OpenReview {
                token: token.clone(),
                caller,
                touched: Instant::now(),
                list: list.clone(),
            });
            (token, list)
        };
        let mut page = list
            .page(
                &s.root,
                q.from.as_deref(),
                q.through.as_deref(),
                q.offset.unwrap_or(0),
            )
            .map_err(store_error)?;
        page["token"] = json!(token);
        Ok(page)
    })
    .await
}

#[derive(Deserialize)]
#[serde(untagged, deny_unknown_fields)]
enum LikeAction {
    Retry {
        retry: String,
    },
    Move {
        token: String,
        choice: likes::Choice,
    },
    Recover {
        did: String,
        operation: String,
    },
}

fn wake(root: PathBuf) {
    let _ = std::thread::Builder::new()
        .name("saved-likes".into())
        .spawn(move || {
            if let Err(error) = likes::resume(&root) {
                log::warn!("saved likes: {}", error.code());
            }
        });
}

async fn move_likes(
    State(s): State<Service>,
    Extension(b): Extension<AccessBasis>,
    Json(action): Json<LikeAction>,
) -> Response {
    run(move || {
        let caller = owner(b)?;
        match action {
            LikeAction::Retry { retry } => likes::retry(&s.root, &retry),
            LikeAction::Move { token, choice } => {
                s.review(&token, caller, true)?.confirm(&s.root, choice)
            }
            LikeAction::Recover { did, operation } => likes::recover(&s.root, &did, &operation),
        }
        .map_err(store_error)?;
        wake(s.root.clone());
        store::status(&s.root).map_err(store_error)
    })
    .await
}

pub(super) fn routes(root: PathBuf) -> Router {
    wake(root.clone());
    routes_with_service(Service {
        root,
        slot: Default::default(),
        review: Default::default(),
    })
}

fn routes_with_service(service: Service) -> Router {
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
        .route(
            "/app/settings/api/bluesky/likes",
            get(browse)
                .post(move_likes)
                .layer(DefaultBodyLimit::max(1024 * 1024)),
        )
        .with_state(service)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::Request,
    };
    use solstone_core_convey_http::identity::{Carrier, LinkedDeviceCid};
    use tower::ServiceExt;

    fn linked_basis(hex_byte: char) -> AccessBasis {
        let cid = format!(
            "sha256:{}",
            std::iter::repeat_n(hex_byte, 64).collect::<String>()
        );
        AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: LinkedDeviceCid::try_from(cid.as_str()).unwrap(),
            leaf_spki: Vec::new(),
        }
    }

    fn pairing_basis() -> AccessBasis {
        AccessBasis::PairingPeer {
            carrier: Carrier::Direct,
        }
    }

    fn seed_attempt(
        root: &Path,
        id: &str,
        owner: Option<String>,
        resumable_pending: bool,
        step: Step,
    ) -> Arc<Attempt> {
        Arc::new(Attempt {
            id: id.to_owned(),
            root: root.to_path_buf(),
            owner,
            handle: "alice.bsky.social".to_owned(),
            authorize_url: "https://bsky.social/oauth/authorize?req=1".to_owned(),
            expected_state: "state-1".to_owned(),
            redirect_uri: "http://127.0.0.1:4123/callback".to_owned(),
            resumable_pending,
            started: Instant::now(),
            cancelled: AtomicBool::new(false),
            policy: CallbackPolicy::new("state-1", "http://127.0.0.1:4123/callback"),
            step: Mutex::new(step),
        })
    }

    async fn read_json(response: Response) -> Value {
        serde_json::from_slice(&to_bytes(response.into_body(), 16 * 1024).await.unwrap()).unwrap()
    }

    #[cfg(feature = "full-tests")]
    #[tokio::test]
    async fn saved_likes_review_is_bound_to_the_caller_and_consumed_once() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let did = "did:plc:alice";
        store::confirm(
            root,
            &ResolvedIdentity {
                did: did.into(),
                handle: Some("alice.example".into()),
                pds: "https://example.org".into(),
            },
            Selection {
                kinds: [Kind::Like].into_iter().collect(),
                future_only: false,
                since: None,
            },
        )
        .unwrap();
        store::disconnect(root, did).unwrap();
        let dir = root.join("imports/bluesky-source");
        let db = rusqlite::Connection::open(dir.join("state.sqlite3")).unwrap();
        db.execute("WITH RECURSIVE n(x) AS (SELECT 1 UNION ALL SELECT x+1 FROM n WHERE x<62000)
            INSERT INTO items(id,did,kind,cid,day,segment,epoch)
            SELECT printf('%064x',x),?,'app.bsky.feed.like','v',strftime('%Y%m%d','2025-01-01','+'||(x%365)||' days'),'010203_1',1 FROM n",[did]).unwrap();
        let app = routes_with_service(Service {
            root: root.into(),
            slot: Default::default(),
            review: Default::default(),
        });
        let endpoint = "/app/settings/api/bluesky/likes";
        let browse = || {
            Request::get(format!("{endpoint}?did={did}"))
                .body(Body::empty())
                .unwrap()
        };
        let as_owner = |basis| app.clone().layer(Extension(basis));
        assert_eq!(
            as_owner(pairing_basis())
                .oneshot(browse())
                .await
                .unwrap()
                .status(),
            StatusCode::FORBIDDEN
        );
        let page = read_json(as_owner(linked_basis('a')).oneshot(browse()).await.unwrap()).await;
        assert_eq!(page["end"], 62000);
        assert_eq!(page["rows"].as_array().unwrap().len(), 32);
        let submit = || {
            Request::post(endpoint).header("content-type","application/json")
            .body(Body::from(json!({"token":page["token"],"choice":{"start":0,"end":62000,"all":true,"exceptions":(0..61998).collect::<Vec<_>>()}}).to_string())).unwrap()
        };
        assert_eq!(
            as_owner(linked_basis('b'))
                .oneshot(submit())
                .await
                .unwrap()
                .status(),
            StatusCode::GONE
        );
        let guard = solstone_core_journal_io::hold_lock(
            dir.join(format!("likes-{}", store::identity_key(did))),
            Default::default(),
        )
        .unwrap();
        let response = as_owner(linked_basis('a')).oneshot(submit()).await.unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            read_json(response).await["accounts"][0]["likes_job"]["total"],
            2
        );
        assert_eq!(
            db.query_row("SELECT COUNT(*) FROM like_moves", [], |r| r
                .get::<_, i64>(0))
                .unwrap(),
            2
        );
        assert_eq!(
            as_owner(linked_basis('a'))
                .oneshot(submit())
                .await
                .unwrap()
                .status(),
            StatusCode::GONE
        );
        drop(guard);
    }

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
        assert_eq!(read_json(response).await, json!({"accounts":[]}));
        let response=router.clone().oneshot(Request::post("/app/settings/api/bluesky/confirm")
            .header("content-type","application/json").body(Body::from(json!({"attempt_id":"expired-fixture","did":"did:plc:unverified","selection":{"kinds":["post"],"since":null,"future_only":false}}).to_string())).unwrap()).await.unwrap();
        assert_eq!(response.status(), StatusCode::GONE);
        assert!(!root.path().join("imports").exists());
        assert_eq!(
            catalog_summary(root.path()).0,
            crate::CatalogSyncState::Available
        );
    }

    #[tokio::test]
    async fn persisted_pending_setup_resumes_across_restarts_and_devices_and_clears_on_confirm_or_cancel()
     {
        let root = tempfile::tempdir().unwrap();
        let identity = ResolvedIdentity {
            did: "did:plc:alice123".to_owned(),
            handle: Some("alice.bsky.social".to_owned()),
            pds: "https://bsky.social".to_owned(),
        };
        let counts = json!({"post": 10, "article": 1, "repost": 2, "like": 3});
        let unsup = json!([{"collection": "social.colibri.beta.actor.appview", "count": null}]);
        store::save_pending(
            root.path(),
            "att-persisted",
            &identity,
            &counts,
            &unsup,
            &Value::Null,
            false,
        )
        .unwrap();

        // Catalog reports SettingUp with needs_attention = false.
        assert_eq!(
            catalog_summary(root.path()),
            (crate::CatalogSyncState::SettingUp, None, false)
        );

        // Fresh router with empty in-memory slot (simulated restart / other paired device).
        let device_router = routes(root.path().to_path_buf()).layer(Extension(linked_basis('b')));

        let status_res = device_router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(status_res.status(), StatusCode::OK);
        let status_json = read_json(status_res).await;
        assert_eq!(status_json["accounts"], json!([]));
        assert_eq!(status_json["pending_setup"]["attempt_id"], "att-persisted");
        assert_eq!(status_json["pending_setup"]["state"], "signed_in");
        assert_eq!(status_json["pending_setup"]["did"], "did:plc:alice123");
        assert_eq!(status_json["pending_setup"]["preview_done"], true);
        assert_eq!(
            status_json["pending_setup"]["unsupported_collections"],
            unsup
        );

        // Progress endpoint also resolves persisted setup with preview_done: true.
        let prog_res = device_router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky/signin/att-persisted")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(prog_res.status(), StatusCode::OK);
        let prog_json = read_json(prog_res).await;
        assert_eq!(prog_json["state"], "signed_in");
        assert_eq!(prog_json["preview_done"], true);

        // PairingPeer is still forbidden even when pending_setup exists on disk.
        let peer_router = routes(root.path().to_path_buf()).layer(Extension(pairing_basis()));
        let peer_res = peer_router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(peer_res.status(), StatusCode::FORBIDDEN);
        let peer_confirm = peer_router
            .oneshot(
                Request::post("/app/settings/api/bluesky/confirm")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "attempt_id": "att-persisted",
                            "selection": {"kinds": ["post"], "since": null, "future_only": true}
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(peer_confirm.status(), StatusCode::FORBIDDEN);

        // Cross-device cancel clears persisted setup cleanly and leaves zero accounts.
        let cancel_res = device_router
            .clone()
            .oneshot(
                Request::delete("/app/settings/api/bluesky/signin/att-persisted")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(cancel_res.status(), StatusCode::OK);
        assert_eq!(store::get_pending(root.path()).unwrap(), None);
        assert_eq!(
            catalog_summary(root.path()).0,
            crate::CatalogSyncState::Available
        );

        // Re-save and confirm from the other paired device.
        store::save_pending(
            root.path(),
            "att-confirm",
            &identity,
            &counts,
            &unsup,
            &Value::Null,
            true,
        )
        .unwrap();
        let confirm_res = device_router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/bluesky/confirm")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "attempt_id": "att-confirm",
                            "selection": {"kinds": ["post"], "since": null, "future_only": true}
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(confirm_res.status(), StatusCode::OK);
        let confirm_json = read_json(confirm_res).await;
        assert_eq!(confirm_json["accounts"].as_array().unwrap().len(), 1);
        assert!(confirm_json.get("pending_setup").is_none());
        assert_eq!(store::get_pending(root.path()).unwrap(), None);
        assert_eq!(
            catalog_summary(root.path()).0,
            crate::CatalogSyncState::Connected
        );
    }

    #[tokio::test]
    async fn exchanging_progress_confirm_cancel_and_finish_races_behave_cleanly() {
        let root = tempfile::tempdir().unwrap();
        let service = Service {
            root: root.path().to_path_buf(),
            slot: Default::default(),
            review: Default::default(),
        };
        let attempt = seed_attempt(root.path(), "att-exch", None, true, Step::Exchanging);
        *service.slot.lock().unwrap() = Some(Arc::clone(&attempt));
        let router = routes_with_service(service.clone()).layer(Extension(AccessBasis::Localhost));

        // Exchanging returns state: pending (not expired) and exposes resumable pending_setup.
        let prog = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky/signin/att-exch")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(prog.status(), StatusCode::OK);
        assert_eq!(read_json(prog).await["state"], "pending");

        let st = router
            .clone()
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let st_json = read_json(st).await;
        assert_eq!(st_json["pending_setup"]["state"], "pending");
        assert_eq!(st_json["pending_setup"]["attempt_id"], "att-exch");

        // Another owner sees neither pending_setup nor busy-free pass.
        let other_router = routes_with_service(service.clone()).layer(Extension(linked_basis('c')));
        let other_st = other_router
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(read_json(other_st).await.get("pending_setup").is_none());
        assert!(attempt.is_in_flight_for_busy());

        // Confirming while Exchanging returns 409 proof_required.
        let conf = router
            .clone()
            .oneshot(
                Request::post("/app/settings/api/bluesky/confirm")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({
                            "attempt_id": "att-exch",
                            "selection": {"kinds": ["post"], "since": null, "future_only": true}
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(conf.status(), StatusCode::CONFLICT);
        assert_eq!(read_json(conf).await["error_code"], "proof_required");

        // Cancelling during Exchanging succeeds and prevents a late exchange completion from persisting.
        let del = router
            .clone()
            .oneshot(
                Request::delete("/app/settings/api/bluesky/signin/att-exch")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del.status(), StatusCode::OK);
        let late = attempt.complete_exchange(
            Ok(ResolvedIdentity {
                did: "did:plc:late".to_owned(),
                handle: Some("late.example".to_owned()),
                pds: "https://bsky.social".to_owned(),
            }),
            false,
        );
        assert_eq!(late.unwrap_err(), (StatusCode::GONE, "expired"));
        assert_eq!(store::get_pending(root.path()).unwrap(), None);
        assert!(!root.path().join("imports").exists());
    }

    #[tokio::test]
    async fn non_resumable_pending_is_hidden_and_storage_failure_transitions_to_failed() {
        let root = tempfile::tempdir().unwrap();
        // Host-broker pending attempt (resumable_pending = false) is NOT exposed on GET /bluesky.
        let service = Service {
            root: root.path().to_path_buf(),
            slot: Default::default(),
            review: Default::default(),
        };
        let host_attempt = seed_attempt(root.path(), "att-host", None, false, Step::Exchanging);
        *service.slot.lock().unwrap() = Some(Arc::clone(&host_attempt));
        let router = routes_with_service(service).layer(Extension(AccessBasis::Localhost));
        let st = router
            .oneshot(
                Request::get("/app/settings/api/bluesky")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert!(read_json(st).await.get("pending_setup").is_none());

        // Verified attempt in slot is not in-flight for busy.
        let verified_attempt = seed_attempt(
            root.path(),
            "att-ver",
            None,
            false,
            Step::Verified(Box::new(Preview {
                identity: ResolvedIdentity {
                    did: "did:plc:ver".to_owned(),
                    handle: Some("ver.example".to_owned()),
                    pds: "https://bsky.social".to_owned(),
                },
                counts: json!({"post": null, "article": null, "repost": null, "like": null}),
                unsupported: Value::Null,
                estimate: Value::Null,
                done: false,
            })),
        );
        assert!(!verified_attempt.is_in_flight_for_busy());
        assert_eq!(
            verified_attempt.status_for(&None).unwrap().unwrap()["preview_done"],
            false
        );

        // Storage failure during complete_exchange transitions Step::Exchanging -> Step::Failed("storage").
        let bad_root = tempfile::tempdir().unwrap();
        std::fs::write(bad_root.path().join("imports"), b"not-a-dir").unwrap();
        let bad_attempt = seed_attempt(bad_root.path(), "att-bad", None, true, Step::Exchanging);
        let err = bad_attempt
            .complete_exchange(
                Ok(ResolvedIdentity {
                    did: "did:plc:bad".to_owned(),
                    handle: Some("bad.example".to_owned()),
                    pds: "https://bsky.social".to_owned(),
                }),
                false,
            )
            .unwrap_err();
        assert_eq!(err, (StatusCode::SERVICE_UNAVAILABLE, "storage"));
        let status_after = bad_attempt.status_for(&None).unwrap().unwrap();
        assert_eq!(status_after["state"], "failed");
        assert_eq!(status_after["error_code"], "storage");

        // Early exit in preview() (SSRF-refused loopback PDS) still marks preview_done = true in memory and SQLite.
        let early_root = tempfile::tempdir().unwrap();
        let early_id = ResolvedIdentity {
            did: "did:plc:early".to_owned(),
            handle: Some("early.example".to_owned()),
            pds: "http://127.0.0.1:1".to_owned(),
        };
        let early_counts = json!({"post": null, "article": null, "repost": null, "like": null});
        store::save_pending(
            early_root.path(),
            "att-early",
            &early_id,
            &early_counts,
            &Value::Null,
            &Value::Null,
            false,
        )
        .unwrap();
        let early_attempt = seed_attempt(
            early_root.path(),
            "att-early",
            None,
            false,
            Step::Verified(Box::new(Preview {
                identity: early_id.clone(),
                counts: early_counts,
                unsupported: Value::Null,
                estimate: Value::Null,
                done: false,
            })),
        );
        early_attempt.preview(&early_id);
        assert_eq!(
            early_attempt.status_for(&None).unwrap().unwrap()["preview_done"],
            true
        );
        assert!(
            store::get_pending(early_root.path())
                .unwrap()
                .unwrap()
                .preview_done
        );
    }

    #[test]
    fn preview_combines_standard_and_public_whitewind_articles_with_colliding_cursors() {
        use solstone_core_oauth::ssrf::{
            HttpRequest, HttpResponse, OAuthHttpClient, SsrfFetchError,
        };
        struct MultiArticlePds {
            did: String,
        }
        impl OAuthHttpClient for MultiArticlePds {
            fn send(&self, req: &HttpRequest) -> std::result::Result<HttpResponse, SsrfFetchError> {
                let body = if req.url.contains("getLatestCommit") {
                    json!({"cid": "head-multi-1"})
                } else if req.url.contains("describeRepo") {
                    json!({
                        "did": self.did,
                        "collections": [
                            "site.standard.document",
                            "com.whtwnd.blog.entry",
                            "app.bsky.graph.follow"
                        ]
                    })
                } else if req.url.contains("collection=site.standard.document") {
                    if req.url.contains("cursor=3sharedrkey01") {
                        json!({"records": [{
                            "uri": format!("at://{}/site.standard.document/3std02", self.did),
                            "cid": "bafystd2",
                            "value": {
                                "$type": "site.standard.document",
                                "title": "Second standard",
                                "textContent": "Page two",
                                "publishedAt": "2026-05-02T12:00:00Z"
                            }
                        }]})
                    } else {
                        json!({
                            "cursor": "3sharedrkey01",
                            "records": [{
                                "uri": format!("at://{}/site.standard.document/3sharedrkey01", self.did),
                                "cid": "bafystd1",
                                "value": {
                                    "$type": "site.standard.document",
                                    "title": "First standard",
                                    "textContent": "Page one",
                                    "publishedAt": "2026-05-01T12:00:00Z"
                                }
                            }]
                        })
                    }
                } else if req.url.contains("collection=com.whtwnd.blog.entry") {
                    if req.url.contains("cursor=3sharedrkey01") {
                        json!({"records": [
                            {
                                "uri": format!("at://{}/com.whtwnd.blog.entry/3kutsnrkgvk2o", self.did),
                                "cid": "bafyww2",
                                "value": {
                                    "$type": "com.whtwnd.blog.entry",
                                    "content": "Untitled public WhiteWind post with blob",
                                    "blobs": [{
                                        "name": "diagram.png",
                                        "blobref": {
                                            "ref": {"$link": "bafkreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"},
                                            "mimeType": "image/png",
                                            "size": 128
                                        }
                                    }]
                                }
                            },
                            {
                                "uri": format!("at://{}/com.whtwnd.blog.entry/3wwdraft1", self.did),
                                "cid": "bafywwdraft",
                                "value": {
                                    "$type": "com.whtwnd.blog.entry",
                                    "title": "Draft",
                                    "content": "Excluded draft",
                                    "visibility": "author",
                                    "createdAt": "2026-05-03T12:00:00Z"
                                }
                            },
                            {
                                "uri": format!("at://{}/com.whtwnd.blog.entry/3wwurl1", self.did),
                                "cid": "bafywwurl",
                                "value": {
                                    "$type": "com.whtwnd.blog.entry",
                                    "title": "Unlisted",
                                    "content": "Excluded url",
                                    "visibility": "url",
                                    "createdAt": "2026-05-03T13:00:00Z"
                                }
                            }
                        ]})
                    } else {
                        json!({
                            "cursor": "3sharedrkey01",
                            "records": [{
                                "uri": format!("at://{}/com.whtwnd.blog.entry/3sharedrkey01", self.did),
                                "cid": "bafyww1",
                                "value": {
                                    "$type": "com.whtwnd.blog.entry",
                                    "title": "First WhiteWind",
                                    "content": "Public entry",
                                    "visibility": "public",
                                    "createdAt": "2026-05-04T12:00:00Z"
                                }
                            }]
                        })
                    }
                } else {
                    json!({"records": []})
                };
                Ok(HttpResponse {
                    status: 200,
                    headers: vec![],
                    body: serde_json::to_vec(&body).unwrap(),
                })
            }
        }

        let root = tempfile::tempdir().unwrap();
        let identity = ResolvedIdentity {
            did: "did:plc:multiarticle".to_owned(),
            handle: Some("writer.example".to_owned()),
            pds: "https://pds.example".to_owned(),
        };
        let initial_counts = json!({"post": null, "article": null, "repost": null, "like": null});
        store::save_pending(
            root.path(),
            "att-multi",
            &identity,
            &initial_counts,
            &Value::Null,
            &Value::Null,
            false,
        )
        .unwrap();
        let attempt = seed_attempt(
            root.path(),
            "att-multi",
            None,
            false,
            Step::Verified(Box::new(Preview {
                identity: identity.clone(),
                counts: initial_counts,
                unsupported: Value::Null,
                estimate: Value::Null,
                done: false,
            })),
        );
        attempt.run_preview_with_http(
            &identity,
            &MultiArticlePds {
                did: identity.did.clone(),
            },
        );
        let status = attempt.status_for(&None).unwrap().unwrap();
        assert_eq!(status["counts"]["article"], 4);
        assert_eq!(status["counts"]["post"], 0);
        assert_eq!(status["counts"]["like"], 0);
        assert_eq!(status["counts"]["repost"], 0);
        assert_eq!(
            status["unsupported_collections"],
            json!([{"collection": "app.bsky.graph.follow", "count": null}])
        );
        assert_eq!(status["estimate"]["segments"], 4);
        assert_eq!(status["estimate"]["days"], 4);
        assert!(status["estimate"]["thoughts"].as_u64().unwrap() >= 5);
    }
}
