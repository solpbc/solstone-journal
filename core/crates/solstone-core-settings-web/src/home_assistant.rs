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
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

const TTL: Duration = Duration::from_secs(600);
struct Attempt {
    id: String,
    owner: Option<String>,
    started: Instant,
    stop: AtomicBool,
    step: Mutex<Step>,
}
enum Step {
    Waiting(Box<SignIn>),
    Exchanging,
    Choose(Box<Preview>),
    Failed(Error),
}
impl Attempt {
    fn live(&self) -> bool {
        !self.stop.load(Ordering::Acquire) && self.started.elapsed() < TTL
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
        let result = proof.finish(callback, || self.live());
        let mut slot = self.step.lock().map_err(|_| Error::Storage)?;
        if !self.live() {
            return Err(Error::Cancelled);
        }
        match result {
            Ok(preview) => {
                *slot = Step::Choose(Box::new(preview));
                Ok(())
            }
            Err(e) => {
                *slot = Step::Failed(e);
                Err(e)
            }
        }
    }
}
#[derive(Clone)]
struct Service {
    root: PathBuf,
    slot: Arc<Mutex<Option<Arc<Attempt>>>>,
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
        let (proof, listener) = if let Some(uri) = r.redirect {
            (SignIn::for_redirect(address, trusted, &uri)?, None)
        } else {
            let (proof, listener) = SignIn::start(address, trusted)?;
            (proof, Some(listener))
        };
        let id = random_token(24).map_err(|_| Error::Storage)?;
        let reply = json!({"attempt":id,"url":proof.url,"redirect":proof.policy.accepted_redirect_uris[0],"expectedState":proof.policy.expected_state});
        let policy = proof.policy.clone();
        let a = Arc::new(Attempt {
            id,
            owner,
            started: Instant::now(),
            step: Mutex::new(Step::Waiting(Box::new(proof))),
            stop: AtomicBool::new(false),
        });
        let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
        if slot
            .as_ref()
            .is_some_and(|old| old.live() && old.owner != a.owner)
        {
            return Err(Error::Busy);
        }
        if let Some(old) = slot.replace(a.clone()) {
            old.stop.store(true, Ordering::Release)
        }
        let weak = Arc::downgrade(&self.slot);
        let expiry = Arc::downgrade(&a);
        tokio::spawn(async move {
            tokio::time::sleep(TTL).await;
            if let (Some(service), Some(active)) = (weak.upgrade(), expiry.upgrade()) {
                let _ = tokio::task::spawn_blocking(move || {
                    if let Ok(mut slot) = service.lock()
                        && slot.as_ref().is_some_and(|v| Arc::ptr_eq(v, &active))
                    {
                        active.stop.store(true, Ordering::Release);
                        slot.take();
                    }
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
            "status" => return ha::status(&self.root),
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
        let mut slot = self.slot.lock().map_err(|_| Error::Storage)?;
        let a = slot
            .as_ref()
            .filter(|a| a.live() && a.owner == owner && Some(&a.id) == r.attempt.as_ref())
            .cloned()
            .ok_or(Error::Cancelled)?;
        match r.action.as_str() {
            "cancel" => {
                a.stop.store(true, Ordering::Release);
                slot.take();
                Ok(json!({}))
            }
            "return" => {
                drop(slot);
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
                Step::Waiting(_) | Step::Exchanging => Ok(json!({"state":"waiting"})),
                Step::Choose(p) => Ok(p.summary()),
                Step::Failed(err) => Err(*err),
            },
            "confirm" => {
                let mut step = a.step.lock().map_err(|_| Error::Storage)?;
                if !matches!(*step, Step::Choose(_)) {
                    return Err(Error::Busy);
                }
                let Step::Choose(p) = std::mem::replace(&mut *step, Step::Exchanging) else {
                    unreachable!()
                };
                a.stop.store(true, Ordering::Release);
                slot.take();
                drop(step);
                drop(slot);
                let id = p.confirm(&self.root, r.id.as_deref(), r.person.as_deref(), r.since)?;
                // The first check survives closing the setup page.
                let error = ha::sync(&self.root, &id).err().map(Error::code);
                Ok(json!({"id":id,"error":error}))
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
        .with_state(Service {
            root,
            slot: Arc::new(Mutex::new(None)),
        })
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
            id: "a".into(),
            owner: Some(cid),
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
}
