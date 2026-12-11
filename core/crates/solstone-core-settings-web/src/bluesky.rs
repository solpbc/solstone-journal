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
    Verified {
        identity: ResolvedIdentity,
        counts: Value,
        unsupported: Value,
        estimate: Value,
    },
    Failed(&'static str),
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
            Step::Verified {
                identity,
                counts,
                unsupported,
                estimate,
            } => {
                json!({"state":"signed_in","did":identity.did,"handle":identity.handle,"pds":identity.pds,"granted_scope":"atproto","already_connected":store::accounts(&self.root).map_err(store_error)?.contains(&identity.did),"counts":counts,"unsupported_collections":unsupported,"estimate":estimate})
            }
        })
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
                *self.step.lock().map_err(|_| storage())? = Step::Verified {
                    identity: identity.clone(),
                    counts: json!({"post":null,"article":null,"like":null,"repost":null}),
                    unsupported: Value::Null,
                    estimate: Value::Null,
                };
                let attempt = Arc::clone(self);
                std::thread::Builder::new()
                    .name("social-history-preview".into())
                    .spawn(move || {
                        let http = SsrfHttpsClient::new();
                        let repo = Repository {
                            identity: &identity,
                            http: &http,
                        };
                        if let Ok(names) = repo.collections()
                            && let Ok(mut step) = attempt.step.lock()
                            && let Step::Verified { unsupported, .. } = &mut *step
                        {
                            *unsupported = json!(
                                names
                                    .into_iter()
                                    .filter(|name| !Kind::ALL
                                        .iter()
                                        .any(|kind| kind.collection() == name))
                                    .map(|collection| json!({"collection":collection,"count":null}))
                                    .collect::<Vec<_>>()
                            );
                        }
                        let mut days = std::collections::BTreeSet::new();
                        let mut total = 0usize;
                        let mut counts =
                            json!({"post":null,"article":null,"like":null,"repost":null});
                        for kind in Kind::ALL {
                            let mut cursor = None;
                            let mut count = 0usize;
                            let mut seen = std::collections::BTreeSet::new();
                            loop {
                                if !attempt.live() {
                                    return;
                                }
                                let Ok(page) = repo.list(kind, cursor.as_deref()) else {
                                    return;
                                };
                                for row in page.records {
                                    if let Ok(record) =
                                        solstone_core_import::bluesky::repository::Record::read(
                                            &identity.did,
                                            kind,
                                            row,
                                        )
                                    {
                                        count += 1;
                                        days.insert(record.time[..10].to_owned());
                                    }
                                }
                                cursor = page.cursor;
                                if let Some(next) = &cursor {
                                    if !seen.insert(next.clone()) {
                                        return;
                                    }
                                } else {
                                    break;
                                }
                            }
                            total += count;
                            counts[serde_json::to_value(kind).unwrap().as_str().unwrap()] =
                                json!(count);
                            if let Ok(mut step) = attempt.step.lock()
                                && let Step::Verified { counts: found, .. } = &mut *step
                            {
                                *found = counts.clone();
                            }
                        }
                        if let Ok(mut step) = attempt.step.lock()
                            && let Step::Verified { estimate, .. } = &mut *step
                        {
                            *estimate = json!({"segments":total,"days":days.len(),"thoughts":null});
                        }
                    })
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
    run(move||{
        let owner=owner(basis)?;
        let listener=if body.redirect_uri.is_none() {Some(LoopbackListener::bind(&LoopbackBindSpec::ephemeral(LoopbackHost::Ipv4Loopback,"/callback")).map_err(|_|storage())?)}else{None};
        let redirect=body.redirect_uri.or_else(||listener.as_ref().map(|l|l.redirect_uri().to_owned())).ok_or_else(storage)?;
        let proof=Proof::begin(&SsrfHttpsClient::new(),&body.handle,&redirect).map_err(|code|(StatusCode::BAD_REQUEST,code))?;
        let id=random_token(24).map_err(|_|storage())?;
        let policy=proof.policy();
        let start=json!({"attempt_id":id,"authorize_url":proof.authorize_url(),"expected_state":policy.expected_state,"redirect_uri":redirect});
        let attempt=Arc::new(Attempt{id,root:service.root.clone(),owner,started:Instant::now(),policy,cancelled:AtomicBool::new(false),step:Mutex::new(Step::Pending(Box::new(proof)))});
        {
            let mut slot=service.slot.lock().map_err(|_|storage())?;
            if slot.as_ref().is_some_and(|other|other.live() && other.owner!=attempt.owner){return Err((StatusCode::CONFLICT,"busy"));}
            if let Some(old)=slot.replace(Arc::clone(&attempt)) {old.cancelled.store(true,Ordering::Release);}
        }
        if let Some(listener)=listener{
            std::thread::Builder::new().name("social-account-proof".into()).spawn(move||{
                if let Ok(mut callback)=receive_loopback_callback(&listener,&attempt.policy,TTL,&attempt.cancelled){
                    let success=attempt.finish(callback.outcome).is_ok_and(|r|r["state"]=="signed_in");
                    respond_to_callback_stream(Some(&mut callback.stream),success);
                }
            }).map_err(|_|storage())?;
        }
        Ok(start)
    }).await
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
        let a = s.attempt(&id, b)?;
        a.cancelled.store(true, Ordering::Release);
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
        let Step::Verified { identity, .. } = &*step else {
            return Err((StatusCode::CONFLICT, "proof_required"));
        };
        store::confirm(&s.root, identity, c.selection).map_err(store_error)?;
        let did = identity.did.clone();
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
        if !store::accounts(&s.root)
            .map_err(store_error)?
            .contains(&c.did)
        {
            return Err((StatusCode::NOT_FOUND, "account"));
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
        Ok((_, true)) => (
            crate::CatalogSyncState::Attention,
            Some("account".into()),
            true,
        ),
        Ok((true, false)) => (crate::CatalogSyncState::Connected, None, false),
        Ok((false, false)) => (crate::CatalogSyncState::Available, None, false),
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
