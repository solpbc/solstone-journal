// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use serde_json::Value;
use solstone_core_photos_library::takeout::session::ReviewAction;
use solstone_core_sol_link::client_description::current_display_label;
use solstone_core_sol_link::client_description_store::read_descriptions;
use solstone_core_sol_link::ledger::{
    AuthorizationLedger, AuthorizedClientsRead, ClientEntry, read_authorized_clients,
};

pub(super) fn routes() -> Router {
    Router::new()
        .route(
            "/app/devices/takeout-photos",
            post(takeout_photos).layer(DefaultBodyLimit::max(COPY_BODY_LIMIT)),
        )
        .route(
            "/app/import/api/takeout-photos/review",
            get(review).post(decide).layer(DefaultBodyLimit::max(4096)),
        )
        .layer(Extension(TakeoutSlot::default()))
}
use solstone_core_photos_library::takeout::session::{Failure, IDLE, Session};

#[derive(Default)]
struct TakeoutState {
    run: Session,
    timer: bool,
    wake: Arc<tokio::sync::Notify>,
}

type TakeoutSlot = Arc<std::sync::Mutex<TakeoutState>>;

async fn expire_takeout(slot: std::sync::Weak<std::sync::Mutex<TakeoutState>>) {
    let mut delay = IDLE;
    loop {
        tokio::time::sleep(delay).await;
        let Some(current) = slot.upgrade() else {
            return;
        };
        let Ok(Some(remaining)) = tokio::task::spawn_blocking(move || {
            let mut state = current.lock().ok()?;
            let remaining = state.run.expire();
            state.timer = remaining.is_some();
            remaining
        })
        .await
        else {
            return;
        };
        delay = remaining;
    }
}

fn token() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    Some(format!(
        "{:032x}{:032x}",
        u128::from_be_bytes(bytes[..16].try_into().ok()?),
        u128::from_be_bytes(bytes[16..].try_into().ok()?)
    ))
}
fn pairing(entry: &ClientEntry) -> String {
    json!([entry.fingerprint, entry.instance_id, entry.paired_at]).to_string()
}

fn clients(root: &Path, run: &mut Session) -> Result<Vec<ClientEntry>, Failure> {
    let ledger = AuthorizationLedger::new(root);
    let clients = match read_authorized_clients(ledger.authorized_clients_path()) {
        AuthorizedClientsRead::Present(clients) => clients,
        AuthorizedClientsRead::Missing => Vec::new(),
        _ => return Err(Failure::Retry),
    };
    if let Some((cid, generation)) = run.origin()
        && !clients
            .iter()
            .any(|c| c.fingerprint == cid && pairing(c) == generation)
    {
        *run = Session::default();
    }
    Ok(clients)
}

async fn takeout_photos(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Extension(slot): Extension<TakeoutSlot>,
    work: solstone_core_ingest::DeviceJob,
    body: axum::body::Bytes,
) -> Response {
    let cid = match require_device(&basis) {
        Ok(cid) => cid,
        Err(response) => return *response,
    };
    let result = tokio::task::spawn_blocking(move || {
        let _publication =
            solstone_core_ingest::start_device_write(&work).map_err(|_| Failure::Expired)?;
        let request = serde_json::from_slice(&body).map_err(|_| Failure::Invalid)?;
        let mut state = slot.lock().map_err(|_| Failure::Retry)?;
        let authorized = clients(&root.0, &mut state.run)?;
        let entry = authorized
            .iter()
            .find(|c| c.fingerprint == cid)
            .ok_or(Failure::Expired)?;
        let reply = state
            .run
            .apply(&root.0, &cid, &pairing(entry), request, token);
        if !state.timer && state.run.expire().is_some() {
            state.timer = true;
            tokio::spawn(expire_takeout(Arc::downgrade(&slot)));
        }
        reply.map(|v| (v, state.wake.clone()))
    })
    .await;
    match result {
        Ok(Ok((value, wake))) => {
            // Never hold the journal lock across a wait. A subsequent authenticated
            // request must independently establish the decision before any claim.
            if value["review"] == "waiting" {
                let _ =
                    tokio::time::timeout(std::time::Duration::from_secs(4), wake.notified()).await;
            }
            response(Ok(value))
        }
        Ok(Err(e)) => response(Err(e)),
        Err(_) => response(Err(Failure::Retry)),
    }
}

#[derive(Deserialize)]
struct Lookup {
    review_id: Option<String>,
}

async fn review(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Extension(slot): Extension<TakeoutSlot>,
    work: solstone_core_ingest::DeviceJob,
    Query(query): Query<Lookup>,
) -> Response {
    dashboard(
        root,
        basis,
        slot,
        work,
        Ok(query.review_id.unwrap_or_default()),
    )
    .await
}
async fn decide(
    Extension(root): Extension<Arc<JournalRoot>>,
    Extension(basis): Extension<AccessBasis>,
    Extension(slot): Extension<TakeoutSlot>,
    work: solstone_core_ingest::DeviceJob,
    Json(action): Json<ReviewAction>,
) -> Response {
    dashboard(root, basis, slot, work, Err(action)).await
}
async fn dashboard(
    root: Arc<JournalRoot>,
    basis: AccessBasis,
    slot: TakeoutSlot,
    work: solstone_core_ingest::DeviceJob,
    request: Result<String, ReviewAction>,
) -> Response {
    if let Err(r) = require_owner_or_device(&basis) {
        return *r;
    }
    let result = tokio::task::spawn_blocking(move || {
        let _publication =
            solstone_core_ingest::start_device_write(&work).map_err(|_| Failure::Expired)?;
        let mut state = slot.lock().map_err(|_| Failure::Retry)?;
        let authorized = clients(&root.0, &mut state.run)?;
        let entry = state
            .run
            .origin()
            .and_then(|(cid, _)| authorized.iter().find(|c| c.fingerprint == cid))
            .filter(|entry| match basis {
                AccessBasis::Localhost => true,
                AccessBasis::LinkedDevice { ref cid, .. } => cid.as_str() == entry.fingerprint,
                _ => false,
            });
        let Some(entry) = entry else {
            return if request.is_ok() {
                Ok(json!({"kind":"idle"}))
            } else {
                Err(Failure::Conflict)
            };
        };
        let mut value = match request {
            Ok(id) => state.run.dashboard(&root.0, &id)?,
            Err(action) => {
                let value = state
                    .run
                    .decide(&root.0, action, token().ok_or(Failure::Retry)?)?;
                state.wake.notify_one();
                value
            }
        };
        if value["kind"] != "idle" {
            let descriptions = read_descriptions(&root.0).unwrap_or_default();
            value["device_name"] = json!(current_display_label(
                entry,
                descriptions.get(&entry.fingerprint)
            ));
        }
        Ok(value)
    })
    .await;
    response(result.unwrap_or(Err(Failure::Retry)))
}

fn response(result: Result<Value, Failure>) -> Response {
    let headers = [("cache-control", "no-store")];
    let (status, code) = match result {
        Ok(value) => return (headers, Json(value)).into_response(),
        Err(Failure::Invalid) => (StatusCode::BAD_REQUEST, "invalid"),
        Err(Failure::Conflict) => (StatusCode::CONFLICT, "conflict"),
        Err(Failure::Expired) => (StatusCode::GONE, "expired"),
        Err(Failure::Retry) => (StatusCode::SERVICE_UNAVAILABLE, "retry"),
    };
    (status, headers, Json(json!({"error":code}))).into_response()
}
