// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use crate::CatalogSyncState;
use axum::{
    Extension, Json, Router,
    extract::{DefaultBodyLimit, State},
    http::{StatusCode, header},
    response::{IntoResponse, Response},
    routing::get,
};
use serde::Deserialize;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::AccessBasis;
use solstone_core_import::home_assistant::{self as ha, Error, Preview, Result, SignIn};
use solstone_core_oauth::{
    callback::{
        CallbackOutcome, parse_callback_url, receive_loopback_callback, respond_to_callback_stream,
    },
    random_token,
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, Weak,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(600);

type Slot = Arc<Mutex<Option<Arc<Attempt>>>>;
type WeakSlot = Weak<Mutex<Option<Arc<Attempt>>>>;
type SlotRegistry = Mutex<HashMap<PathBuf, Vec<WeakSlot>>>;
static LIVE_SLOTS: LazyLock<SlotRegistry> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn register_slot(root: &Path, slot: &Slot) {
    let key = crate::root_key(root);
    if let Ok(mut map) = LIVE_SLOTS.lock() {
        let entry = map.entry(key).or_default();
        entry.retain(|w| w.strong_count() > 0);
        entry.push(Arc::downgrade(slot));
    }
}

fn has_live_pending(root: &Path) -> bool {
    let key = crate::root_key(root);
    let slots: Vec<Slot> = {
        let Ok(mut map) = LIVE_SLOTS.lock() else {
            return false;
        };
        let Some(list) = map.get_mut(&key) else {
            return false;
        };
        list.retain(|w| w.strong_count() > 0);
        list.iter().filter_map(Weak::upgrade).collect()
    };
    for slot in slots {
        let attempt = slot.lock().ok().and_then(|g| g.clone());
        if let Some(a) = attempt
            && a.is_resumable_live()
        {
            return true;
        }
    }
    false
}

struct Attempt {
    root: PathBuf,
    id: String,
    owner: Option<String>,
    url: String,
    redirect: String,
    expected_state: String,
    resumable_waiting: bool,
    existing_id: Option<String>,
    started: Instant,
    stop: AtomicBool,
    step: Mutex<Step>,
}
enum Step {
    Waiting(Box<SignIn>),
    Exchanging,
    Choose(Box<Preview>),
    Confirming,
    Failed(Error),
}
impl Attempt {
    fn live(&self) -> bool {
        !self.stop.load(Ordering::Acquire) && self.started.elapsed() < TTL
    }
    fn is_resumable_live(&self) -> bool {
        if !self.live() {
            return false;
        }
        let Ok(step) = self.step.lock() else {
            return false;
        };
        match &*step {
            Step::Choose(_) => true,
            Step::Waiting(_) | Step::Exchanging => self.resumable_waiting,
            Step::Confirming | Step::Failed(_) => false,
        }
    }
    fn pending_setup_json(&self) -> Result<Option<Value>> {
        if !self.live() {
            return Ok(None);
        }
        let step = self.step.lock().map_err(|_| Error::Storage)?;
        match &*step {
            Step::Waiting(_) | Step::Exchanging if self.resumable_waiting => Ok(Some(json!({
                "attempt": self.id,
                "state": "waiting",
                "url": self.url,
                "redirect": self.redirect,
                "expectedState": self.expected_state,
                "existing_id": self.existing_id,
            }))),
            Step::Choose(p) => {
                let mut value = p.summary();
                if let Some(obj) = value.as_object_mut() {
                    obj.insert("attempt".into(), json!(self.id));
                    obj.insert("existing_id".into(), json!(self.existing_id));
                }
                Ok(Some(value))
            }
            _ => Ok(None),
        }
    }
    fn finish(&self, callback: CallbackOutcome) -> Result<()> {
        if !self.live() || matches!(callback, CallbackOutcome::Ignored(_)) {
            return Err(Error::Cancelled);
        }
        let proof = {
            let mut slot = self.step.lock().map_err(|_| Error::Storage)?;
            if !matches!(*slot, Step::Waiting(_)) {
                return Err(Error::Busy);
            }
            let Step::Waiting(proof) = std::mem::replace(&mut *slot, Step::Exchanging) else {
                unreachable!()
            };
            proof
        };
        let result = proof.finish(&self.root, callback, || self.live());
        let discarded = {
            let mut slot = self.step.lock().map_err(|_| Error::Storage)?;
            if !self.live() {
                drop(slot);
                drop(result);
                return Err(Error::Cancelled);
            }
            match result {
                Ok(preview) => {
                    *slot = Step::Choose(Box::new(preview));
                    return Ok(());
                }
                Err(e) => {
                    *slot = Step::Failed(e);
                    e
                }
            }
        };
        Err(discarded)
    }
}
#[derive(Clone)]
struct Service {
    root: PathBuf,
    slot: Slot,
}
impl Service {
    fn new(root: PathBuf) -> Self {
        let slot: Slot = Arc::new(Mutex::new(None));
        register_slot(&root, &slot);
        Self { root, slot }
    }
}
#[derive(Deserialize, Default)]
struct Request {
    action: String,
    attempt: Option<String>,
    address: Option<String>,
    trusted: Option<bool>,
    callback: Option<String>,
    redirect: Option<String>,
    person: Option<String>,
    id: Option<String>,
    since: Option<i64>,
}
impl Service {
    fn start(&self, r: Request, owner: Option<String>) -> Result<Value> {
        let address = r.address.as_deref().ok_or(Error::Address)?;
        let trusted = r.trusted == Some(true);
        let existing_id =
            r.id.as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned);
        let (proof, listener) = if let Some(uri) = r.redirect {
            (SignIn::for_redirect(address, trusted, &uri)?, None)
        } else {
            let (proof, listener) = SignIn::start(address, trusted)?;
            (proof, Some(listener))
        };
        let id = random_token(24).map_err(|_| Error::Storage)?;
        let url = proof.url.clone();
        let redirect = proof.policy.accepted_redirect_uris[0].clone();
        let expected_state = proof.policy.expected_state.clone();
        let resumable_waiting = listener.is_some();
        let reply =
            json!({"attempt":id,"url":url,"redirect":redirect,"expectedState":expected_state});
        let policy = proof.policy.clone();
        let a = Arc::new(Attempt {
            root: self.root.clone(),
            id,
            owner,
            url,
            redirect,
            expected_state,
            resumable_waiting,
            existing_id,
            started: Instant::now(),
            step: Mutex::new(Step::Waiting(Box::new(proof))),
            stop: AtomicBool::new(false),
        });
        let replaced = {
            let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
            if slot
                .as_ref()
                .is_some_and(|old| old.live() && old.owner != a.owner)
            {
                return Err(Error::Busy);
            }
            slot.replace(a.clone())
        };
        // Drop replaced Attempt outside the slot mutex so Preview::Drop::revoke never holds a lock.
        if let Some(old) = replaced {
            old.stop.store(true, Ordering::Release);
            drop(old);
        }
        let weak = Arc::downgrade(&self.slot);
        let expiry = Arc::downgrade(&a);
        tokio::spawn(async move {
            tokio::time::sleep(TTL).await;
            if let (Some(service), Some(active)) = (weak.upgrade(), expiry.upgrade()) {
                let _ = tokio::task::spawn_blocking(move || {
                    let removed = {
                        let Ok(mut slot) = service.lock() else {
                            return;
                        };
                        if slot.as_ref().is_some_and(|v| Arc::ptr_eq(v, &active)) {
                            active.stop.store(true, Ordering::Release);
                            slot.take()
                        } else {
                            None
                        }
                    };
                    drop(removed);
                })
                .await;
            }
        });
        if let Some(listener) = listener {
            std::thread::Builder::new()
                .name("home-sign-in".into())
                .spawn(move || {
                    if let Ok(mut delivered) =
                        receive_loopback_callback(&listener, &policy, TTL, &a.stop)
                    {
                        let ok = a.finish(delivered.outcome).is_ok();
                        respond_to_callback_stream(Some(&mut delivered.stream), ok);
                    }
                })
                .map_err(|_| Error::Storage)?;
        }
        Ok(reply)
    }
    fn act(&self, r: Request, basis: AccessBasis) -> Result<Value> {
        let owner = match basis {
            AccessBasis::Localhost => None,
            AccessBasis::LinkedDevice { cid, .. } => Some(cid.as_str().to_owned()),
            AccessBasis::PairingPeer { .. } => return Err(Error::Cancelled),
        };
        let id = || r.id.as_deref().ok_or(Error::Selection);
        match r.action.as_str() {
            "status" => {
                let mut body = ha::status(&self.root)?;
                let active = {
                    let slot = self.slot.lock().map_err(|_| Error::Storage)?;
                    slot.as_ref()
                        .filter(|a| a.live() && a.owner == owner)
                        .cloned()
                };
                if let Some(a) = active
                    && let Some(pending) = a.pending_setup_json()?
                    && let Some(obj) = body.as_object_mut()
                {
                    obj.insert("pending_setup".into(), pending);
                }
                return Ok(body);
            }
            "start" => return self.start(r, owner),
            "disconnect" => return Ok(json!({"revoked":ha::disconnect(&self.root,id()?)?})),
            "pause" | "resume" => {
                ha::pause(&self.root, id()?, r.action == "pause")?;
                return Ok(json!({}));
            }
            "sync" => {
                ha::sync(&self.root, id()?)?;
                return ha::status(&self.root);
            }
            _ => (),
        }
        let a = {
            let slot = self.slot.lock().map_err(|_| Error::Storage)?;
            slot.as_ref()
                .filter(|a| a.live() && a.owner == owner && Some(&a.id) == r.attempt.as_ref())
                .cloned()
                .ok_or(Error::Cancelled)?
        };
        match r.action.as_str() {
            "cancel" => {
                let removed = {
                    let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
                    if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &a)) {
                        a.stop.store(true, Ordering::Release);
                        slot.take()
                    } else {
                        None
                    }
                };
                drop(removed);
                Ok(json!({}))
            }
            "return" => {
                let callback = {
                    let step = a.step.lock().map_err(|_| Error::Storage)?;
                    let Step::Waiting(proof) = &*step else {
                        return Err(Error::Busy);
                    };
                    parse_callback_url(
                        r.callback.as_deref().ok_or(Error::Selection)?,
                        &proof.policy,
                    )
                };
                a.finish(callback)?;
                Ok(json!({}))
            }
            "progress" => match &*a.step.lock().map_err(|_| Error::Storage)? {
                Step::Waiting(_) | Step::Exchanging | Step::Confirming => {
                    Ok(json!({"state":"waiting"}))
                }
                Step::Choose(p) => Ok(p.summary()),
                Step::Failed(err) => Err(*err),
            },
            "confirm" => {
                let mut p = {
                    let mut step = a.step.lock().map_err(|_| Error::Storage)?;
                    if !matches!(*step, Step::Choose(_)) {
                        return Err(Error::Busy);
                    }
                    let Step::Choose(p) = std::mem::replace(&mut *step, Step::Confirming) else {
                        unreachable!()
                    };
                    p
                };
                let existing = r.id.as_deref().or(a.existing_id.as_deref());
                let outcome = p.confirm(&self.root, existing, r.person.as_deref(), r.since);
                match outcome {
                    Ok(id) => {
                        a.stop.store(true, Ordering::Release);
                        let removed = {
                            let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
                            if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &a)) {
                                slot.take()
                            } else {
                                None
                            }
                        };
                        drop(removed);
                        drop(p);
                        // The first check survives closing the setup page.
                        let error = ha::sync(&self.root, &id).err().map(Error::code);
                        Ok(json!({"id":id,"error":error}))
                    }
                    Err(err) => {
                        if matches!(err, Error::Date | Error::Selection | Error::Busy) {
                            let mut keep = Some(p);
                            {
                                let mut step = a.step.lock().map_err(|_| Error::Storage)?;
                                if a.live() && matches!(*step, Step::Confirming) {
                                    *step = Step::Choose(keep.take().unwrap());
                                }
                            }
                            // Drop outside step mutex if cancelled/expired mid-confirm.
                            drop(keep);
                        } else {
                            {
                                let mut step = a.step.lock().map_err(|_| Error::Storage)?;
                                if matches!(*step, Step::Confirming) {
                                    *step = Step::Failed(err);
                                }
                            }
                            a.stop.store(true, Ordering::Release);
                            let removed = {
                                let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
                                if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &a)) {
                                    slot.take()
                                } else {
                                    None
                                }
                            };
                            drop(removed);
                            drop(p);
                        }
                        Err(err)
                    }
                }
            }
            _ => Err(Error::Selection),
        }
    }
}

async fn execute(s: Service, b: AccessBasis, r: Request) -> Response {
    let (status, body) = match tokio::task::spawn_blocking(move || s.act(r, b))
        .await
        .unwrap_or(Err(Error::Storage))
    {
        Ok(value) => (StatusCode::OK, value),
        Err(err) => {
            let status = match err {
                Error::Date | Error::Address | Error::Trust | Error::Selection => {
                    StatusCode::BAD_REQUEST
                }
                Error::Cancelled => StatusCode::FORBIDDEN,
                Error::Busy | Error::Changed => StatusCode::CONFLICT,
                _ => StatusCode::SERVICE_UNAVAILABLE,
            };
            (status, json!({"error":err.code(),"reason_code":err.code()}))
        }
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(body)).into_response()
}
pub(super) fn routes(root: PathBuf) -> Router {
    Router::new()
        .route(
            "/app/settings/api/home-assistant",
            get(|State(s), Extension(b)| {
                execute(
                    s,
                    b,
                    Request {
                        action: "status".into(),
                        ..Default::default()
                    },
                )
            })
            .post(|State(s), Extension(b), Json(r)| execute(s, b, r)),
        )
        .layer(DefaultBodyLimit::max(16 * 1024))
        .with_state(Service::new(root))
}
pub fn catalog_summary(root: &Path) -> (CatalogSyncState, Option<String>, bool) {
    let Ok(status) = ha::status(root) else {
        return (CatalogSyncState::Attention, Some("storage".into()), true);
    };
    let mut state = CatalogSyncState::Available;
    for a in status["accounts"].as_array().into_iter().flatten() {
        if a["connected"] == false {
            if matches!(state, CatalogSyncState::Available) {
                state = CatalogSyncState::Disconnected
            }
        } else if a["paused"] == true {
            if !matches!(state, CatalogSyncState::Connected) {
                state = CatalogSyncState::Paused
            }
        } else if let Some(e) = a["error"].as_str() {
            return (CatalogSyncState::Attention, Some(e.into()), true);
        } else {
            state = CatalogSyncState::Connected
        }
    }
    if has_live_pending(root) {
        return (CatalogSyncState::SettingUp, None, false);
    }
    (state, None, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_convey_http::identity::Carrier;
    #[tokio::test]
    async fn only_the_initiating_owner_can_cancel_a_live_attempt() {
        let root = tempfile::tempdir().unwrap();
        let cid = format!("sha256:{}", "a".repeat(64));
        let owner = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: cid.as_str().try_into().unwrap(),
            leaf_spki: vec![],
        };
        let attempt = Arc::new(Attempt {
            root: root.path().to_owned(),
            id: "a".into(),
            owner: Some(cid),
            url: "http://ha.local:8123/auth/authorize".into(),
            redirect: "http://127.0.0.1:41234/callback".into(),
            expected_state: "st-1".into(),
            resumable_waiting: true,
            existing_id: None,
            started: Instant::now(),
            stop: AtomicBool::new(false),
            step: Mutex::new(Step::Exchanging),
        });
        let service = Service {
            root: root.path().to_owned(),
            slot: Arc::new(Mutex::new(Some(attempt.clone()))),
        };
        let cancel = || Request {
            action: "cancel".into(),
            attempt: Some("a".into()),
            ..Default::default()
        };
        for other in [
            AccessBasis::Localhost,
            AccessBasis::PairingPeer {
                carrier: Carrier::Direct,
            },
        ] {
            assert_eq!(
                execute(service.clone(), other, cancel()).await.status(),
                StatusCode::FORBIDDEN
            );
            assert!(attempt.live());
        }
        assert_eq!(
            execute(service.clone(), owner.clone(), cancel())
                .await
                .status(),
            StatusCode::OK
        );
        assert!(!attempt.live());
        assert_eq!(
            execute(service, owner, cancel()).await.status(),
            StatusCode::FORBIDDEN
        );
    }

    #[tokio::test]
    async fn pending_setup_is_owner_scoped_reflected_in_catalog_and_confirming_rejects_concurrent()
    {
        use axum::body::to_bytes;

        let root = tempfile::tempdir().unwrap();
        let cid_a = format!("sha256:{}", "a".repeat(64));
        let cid_b = format!("sha256:{}", "b".repeat(64));
        let owner_a = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: cid_a.as_str().try_into().unwrap(),
            leaf_spki: vec![],
        };
        let owner_b = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: cid_b.as_str().try_into().unwrap(),
            leaf_spki: vec![],
        };
        let service = Service::new(root.path().to_owned());
        let attempt = Arc::new(Attempt {
            root: root.path().to_owned(),
            id: "att-ha-1".into(),
            owner: Some(cid_a),
            url: "http://ha.local:8123/auth/authorize?state=st-1".into(),
            redirect: "http://127.0.0.1:41234/callback".into(),
            expected_state: "st-1".into(),
            resumable_waiting: true,
            existing_id: Some("home-existing".into()),
            started: Instant::now(),
            stop: AtomicBool::new(false),
            step: Mutex::new(Step::Exchanging),
        });
        *service.slot.lock().unwrap() = Some(attempt.clone());

        // Catalog reports SettingUp while resumable attempt is live, with zero credential files on disk.
        assert_eq!(
            catalog_summary(root.path()),
            (CatalogSyncState::SettingUp, None, false)
        );
        assert!(!root.path().join("config").exists());

        // Owner A sees pending_setup (no secrets); Owner B does not.
        let status_req = || Request {
            action: "status".into(),
            ..Default::default()
        };
        let resp_a = execute(service.clone(), owner_a.clone(), status_req()).await;
        assert_eq!(resp_a.status(), StatusCode::OK);
        let body_a: Value =
            serde_json::from_slice(&to_bytes(resp_a.into_body(), 64 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(body_a["pending_setup"]["attempt"], "att-ha-1");
        assert_eq!(body_a["pending_setup"]["state"], "waiting");
        assert_eq!(body_a["pending_setup"]["existing_id"], "home-existing");

        let resp_b = execute(service.clone(), owner_b.clone(), status_req()).await;
        assert_eq!(resp_b.status(), StatusCode::OK);
        let body_b: Value =
            serde_json::from_slice(&to_bytes(resp_b.into_body(), 64 * 1024).await.unwrap())
                .unwrap();
        assert!(body_b.get("pending_setup").is_none());

        // Concurrent confirm while Step::Confirming returns 409 Conflict (busy).
        *attempt.step.lock().unwrap() = Step::Confirming;
        let confirm_resp = execute(
            service.clone(),
            owner_a.clone(),
            Request {
                action: "confirm".into(),
                attempt: Some("att-ha-1".into()),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(confirm_resp.status(), StatusCode::CONFLICT);
        let confirm_body: Value =
            serde_json::from_slice(&to_bytes(confirm_resp.into_body(), 64 * 1024).await.unwrap())
                .unwrap();
        assert_eq!(confirm_body["reason_code"], "busy");

        // Cancel clears pending_setup and restores catalog to Available.
        let cancel_resp = execute(
            service.clone(),
            owner_a,
            Request {
                action: "cancel".into(),
                attempt: Some("att-ha-1".into()),
                ..Default::default()
            },
        )
        .await;
        assert_eq!(cancel_resp.status(), StatusCode::OK);
        assert_eq!(
            catalog_summary(root.path()),
            (CatalogSyncState::Available, None, false)
        );
    }
}
