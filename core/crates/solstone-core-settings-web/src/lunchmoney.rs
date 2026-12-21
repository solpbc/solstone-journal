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
use solstone_core_import::lunchmoney::{
    self as lm, Error, EstimateOutput, EstimateProgress, Result, StagedHistory, SyncProgress,
};
use solstone_core_oauth::random_token;
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{
        Arc, LazyLock, Mutex, Weak,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

const SETUP_TTL: Duration = Duration::from_secs(600);

type SetupSlot = Arc<Mutex<Option<Arc<SetupSession>>>>;
type WeakSetupSlot = Weak<Mutex<Option<Arc<SetupSession>>>>;
type SetupRegistry = Mutex<HashMap<PathBuf, Vec<WeakSetupSlot>>>;
static LIVE_SLOTS: LazyLock<SetupRegistry> = LazyLock::new(|| Mutex::new(HashMap::new()));

fn register_slot(root: &Path, slot: &SetupSlot) {
    let key = crate::root_key(root);
    if let Ok(mut map) = LIVE_SLOTS.lock() {
        let entry = map.entry(key).or_default();
        entry.retain(|w| w.strong_count() > 0);
        entry.push(Arc::downgrade(slot));
    }
}

fn has_live_setup(root: &Path) -> bool {
    let key = crate::root_key(root);
    let slots: Vec<SetupSlot> = {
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
        let session = slot.lock().ok().and_then(|g| g.clone());
        if let Some(s) = session
            && s.is_live()
        {
            return true;
        }
    }
    false
}

fn preview_account_items(preview: &Value) -> Value {
    if let Some(items) = preview.get("account_items").filter(|v| v.is_array()) {
        return items.clone();
    }
    let items: Vec<Value> = preview
        .get("accounts")
        .and_then(Value::as_object)
        .map(|map| {
            map.iter()
                .map(|(key, name)| {
                    let kind = if key == "cash" {
                        "cash"
                    } else {
                        key.split('.').next().unwrap_or("")
                    };
                    json!({
                        "key": key,
                        "name": name.as_str().unwrap_or_default(),
                        "kind": kind,
                        "active": true,
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Value::Array(items)
}

struct SecretText(String);

impl SecretText {
    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Drop for SecretText {
    fn drop(&mut self) {
        let mut bytes = std::mem::take(&mut self.0).into_bytes();
        bytes.fill(0);
    }
}

enum ApiError {
    Domain(Error),
    Expired,
}

impl From<Error> for ApiError {
    fn from(value: Error) -> Self {
        Self::Domain(value)
    }
}

impl ApiError {
    fn into_response_parts(self) -> (StatusCode, Value) {
        match self {
            Self::Expired => (StatusCode::GONE, json!({"reason_code": "expired"})),
            Self::Domain(e) => {
                let code = match e {
                    Error::Token | Error::Selection => StatusCode::BAD_REQUEST,
                    Error::Busy | Error::Changed | Error::Cancelled => StatusCode::CONFLICT,
                    Error::Timeout => StatusCode::GATEWAY_TIMEOUT,
                    _ => StatusCode::SERVICE_UNAVAILABLE,
                };
                (code, json!({"reason_code": e.code()}))
            }
        }
    }
}

trait Backend: Send + Sync {
    fn status(&self, root: &Path) -> Result<Value>;
    fn preview(&self, token: &str) -> Result<Value>;
    fn estimate_budget(
        &self,
        root: &Path,
        token: &str,
        id: i64,
        selected: &BTreeSet<String>,
        check: &(dyn Fn() -> Result<()> + Sync),
        on_progress: &(dyn Fn(EstimateProgress) + Sync),
    ) -> Result<EstimateOutput>;
    fn connect(&self, root: &Path, token: &str, id: i64, selected: &BTreeSet<String>)
    -> Result<()>;
    fn sync_budget(
        &self,
        root: &Path,
        id: i64,
        staged: Option<StagedHistory>,
        wait_for_fence: bool,
        on_progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<()>;
    fn configure(&self, root: &Path, id: i64, action: &str) -> Result<()>;
    fn is_budget_locked(&self, root: &Path, id: i64) -> bool;
}

struct LiveBackend;

impl Backend for LiveBackend {
    fn status(&self, root: &Path) -> Result<Value> {
        lm::status(root)
    }

    fn preview(&self, token: &str) -> Result<Value> {
        lm::preview(token)
    }

    fn estimate_budget(
        &self,
        root: &Path,
        token: &str,
        id: i64,
        selected: &BTreeSet<String>,
        check: &(dyn Fn() -> Result<()> + Sync),
        on_progress: &(dyn Fn(EstimateProgress) + Sync),
    ) -> Result<EstimateOutput> {
        lm::estimate_budget(root, token, id, selected, check, on_progress)
    }

    fn connect(
        &self,
        root: &Path,
        token: &str,
        id: i64,
        selected: &BTreeSet<String>,
    ) -> Result<()> {
        lm::connect(root, token, id, selected)
    }

    fn sync_budget(
        &self,
        root: &Path,
        id: i64,
        staged: Option<StagedHistory>,
        wait_for_fence: bool,
        on_progress: &(dyn Fn(SyncProgress) + Sync),
    ) -> Result<()> {
        lm::sync_budget(root, id, staged, wait_for_fence, on_progress)
    }

    fn configure(&self, root: &Path, id: i64, action: &str) -> Result<()> {
        lm::configure(root, id, action)
    }

    fn is_budget_locked(&self, root: &Path, id: i64) -> bool {
        lm::is_budget_locked(root, id)
    }
}

enum EstimateJob {
    Idle,
    Running(Option<EstimateProgress>),
    Ready {
        summary: Value,
        staged: Option<StagedHistory>,
    },
    Failed(Error),
    Cancelled,
}

struct SetupEstimateState {
    next_job_id: u64,
    current_job_id: u64,
    active_stop: Option<Arc<AtomicBool>>,
    estimate: EstimateJob,
}

struct SetupSession {
    attempt: String,
    owner: Option<String>,
    budget_id: i64,
    name: String,
    account_items: Value,
    expected_id: Option<i64>,
    selected: Mutex<BTreeSet<String>>,
    created: Instant,
    ttl: Duration,
    closed: Arc<AtomicBool>,
    connecting: AtomicBool,
    token: Mutex<SecretText>,
    state: Mutex<SetupEstimateState>,
}

struct SetupSessionInit {
    attempt: String,
    owner: Option<String>,
    budget_id: i64,
    name: String,
    account_items: Value,
    expected_id: Option<i64>,
    token: String,
    ttl: Duration,
}

impl SetupSession {
    fn new(init: SetupSessionInit) -> Self {
        Self {
            attempt: init.attempt,
            owner: init.owner,
            budget_id: init.budget_id,
            name: init.name,
            account_items: init.account_items,
            expected_id: init.expected_id,
            selected: Mutex::new(BTreeSet::new()),
            created: Instant::now(),
            ttl: init.ttl,
            closed: Arc::new(AtomicBool::new(false)),
            connecting: AtomicBool::new(false),
            token: Mutex::new(SecretText(init.token)),
            state: Mutex::new(SetupEstimateState {
                next_job_id: 0,
                current_job_id: 0,
                active_stop: None,
                estimate: EstimateJob::Idle,
            }),
        }
    }

    fn set_selected(&self, selected: &BTreeSet<String>) {
        if let Ok(mut guard) = self.selected.lock() {
            *guard = selected.clone();
        }
    }

    fn pending_setup_json(&self) -> Result<Option<Value>> {
        if !self.is_live() {
            return Ok(None);
        }
        let st = self.state.lock().map_err(|_| Error::Storage)?;
        let selected: Vec<String> = self
            .selected
            .lock()
            .map_err(|_| Error::Storage)?
            .iter()
            .cloned()
            .collect();
        let mut obj = match &st.estimate {
            EstimateJob::Idle => json!({
                "state": "idle",
                "job_id": st.current_job_id,
            }),
            EstimateJob::Running(progress) => json!({
                "state": "running",
                "job_id": st.current_job_id,
                "progress": progress,
            }),
            EstimateJob::Ready { summary, .. } => json!({
                "state": "ready",
                "job_id": st.current_job_id,
                "estimate": summary,
            }),
            EstimateJob::Failed(err) => json!({
                "state": "failed",
                "job_id": st.current_job_id,
                "reason_code": err.code(),
            }),
            EstimateJob::Cancelled => json!({
                "state": "cancelled",
                "job_id": st.current_job_id,
            }),
        };
        if let Some(map) = obj.as_object_mut() {
            map.insert("attempt".into(), json!(self.attempt));
            map.insert("id".into(), json!(self.budget_id));
            map.insert("name".into(), json!(self.name));
            map.insert("account_items".into(), self.account_items.clone());
            map.insert("expected_id".into(), json!(self.expected_id));
            map.insert("selected".into(), json!(selected));
        }
        Ok(Some(obj))
    }

    fn is_live(&self) -> bool {
        !self.closed.load(Ordering::Acquire) && self.created.elapsed() < self.ttl
    }

    fn borrow_token(&self) -> std::result::Result<SecretText, ApiError> {
        let guard = self.token.lock().map_err(|_| Error::Storage)?;
        if !self.is_live() || guard.as_str().is_empty() {
            return Err(ApiError::Expired);
        }
        Ok(SecretText(guard.as_str().to_owned()))
    }

    fn close(&self) {
        self.closed.store(true, Ordering::Release);
        if let Ok(mut st) = self.state.lock() {
            if let Some(stop) = st.active_stop.take() {
                stop.store(true, Ordering::Release);
            }
            st.current_job_id = st.current_job_id.wrapping_add(1);
            st.estimate = EstimateJob::Cancelled;
        }
        if let Ok(mut tok) = self.token.lock() {
            *tok = SecretText(String::new());
        }
    }

    fn start_job(&self) -> std::result::Result<(u64, Arc<AtomicBool>, SecretText), ApiError> {
        let secret = self.borrow_token()?;
        let mut st = self.state.lock().map_err(|_| Error::Storage)?;
        if !self.is_live() {
            return Err(ApiError::Expired);
        }
        if let Some(prev) = st.active_stop.take() {
            prev.store(true, Ordering::Release);
        }
        st.next_job_id = st.next_job_id.wrapping_add(1);
        let job_id = st.next_job_id;
        st.current_job_id = job_id;
        let stop = Arc::new(AtomicBool::new(false));
        st.active_stop = Some(Arc::clone(&stop));
        st.estimate = EstimateJob::Running(None);
        Ok((job_id, stop, secret))
    }

    fn cancel_job(&self, expected_job_id: Option<u64>) {
        if let Ok(mut st) = self.state.lock() {
            if let Some(want) = expected_job_id
                && st.current_job_id != want
            {
                return;
            }
            if let Some(prev) = st.active_stop.take() {
                prev.store(true, Ordering::Release);
            }
            st.current_job_id = st.current_job_id.wrapping_add(1);
            st.estimate = EstimateJob::Cancelled;
        }
    }

    fn update_progress(&self, job_id: u64, job_stop: &AtomicBool, progress: EstimateProgress) {
        if job_stop.load(Ordering::Acquire) || self.closed.load(Ordering::Acquire) {
            return;
        }
        if let Ok(mut st) = self.state.lock()
            && st.current_job_id == job_id
            && !job_stop.load(Ordering::Acquire)
            && !self.closed.load(Ordering::Acquire)
        {
            st.estimate = EstimateJob::Running(Some(progress));
        }
    }

    fn finish_job(&self, job_id: u64, job_stop: &AtomicBool, outcome: Result<EstimateOutput>) {
        if job_stop.load(Ordering::Acquire) || self.closed.load(Ordering::Acquire) {
            return;
        }
        if let Ok(mut st) = self.state.lock()
            && st.current_job_id == job_id
            && !job_stop.load(Ordering::Acquire)
            && !self.closed.load(Ordering::Acquire)
        {
            st.active_stop = None;
            st.estimate = match outcome {
                Ok(out) => EstimateJob::Ready {
                    summary: out.summary,
                    staged: out.staged,
                },
                Err(Error::Cancelled) => EstimateJob::Cancelled,
                Err(e) => EstimateJob::Failed(e),
            };
        }
    }

    fn take_matching_staged(&self, id: i64, selected: &BTreeSet<String>) -> Option<StagedHistory> {
        let mut st = self.state.lock().ok()?;
        if let EstimateJob::Ready { staged, .. } = &mut st.estimate
            && staged.as_ref().is_some_and(|s| s.matches(id, selected))
        {
            return staged.take();
        }
        None
    }

    fn status_json(&self) -> Result<Value> {
        if !self.is_live() {
            return Ok(json!({"state": "expired"}));
        }
        let st = self.state.lock().map_err(|_| Error::Storage)?;
        Ok(match &st.estimate {
            EstimateJob::Idle => {
                json!({"state": "idle", "attempt": self.attempt, "job_id": st.current_job_id})
            }
            EstimateJob::Running(progress) => {
                json!({"state": "running", "attempt": self.attempt, "job_id": st.current_job_id, "progress": progress})
            }
            EstimateJob::Ready { summary, .. } => {
                json!({"state": "ready", "attempt": self.attempt, "job_id": st.current_job_id, "estimate": summary})
            }
            EstimateJob::Failed(err) => {
                json!({"state": "failed", "attempt": self.attempt, "job_id": st.current_job_id, "reason_code": err.code()})
            }
            EstimateJob::Cancelled => {
                json!({"state": "cancelled", "attempt": self.attempt, "job_id": st.current_job_id})
            }
        })
    }
}

impl Drop for SetupSession {
    fn drop(&mut self) {
        self.close();
    }
}

struct EstimateJobGuard {
    session: Arc<SetupSession>,
    job_id: u64,
    job_stop: Arc<AtomicBool>,
    finished: bool,
}

impl EstimateJobGuard {
    fn complete(mut self, outcome: Result<EstimateOutput>) {
        self.finished = true;
        self.session
            .finish_job(self.job_id, &self.job_stop, outcome);
    }
}

impl Drop for EstimateJobGuard {
    fn drop(&mut self) {
        if !self.finished {
            self.session
                .finish_job(self.job_id, &self.job_stop, Err(Error::Storage));
        }
    }
}

struct ActiveSyncEntry {
    run_id: u64,
    progress: Option<SyncProgress>,
}

struct ActiveSyncGuard {
    map: Arc<Mutex<BTreeMap<i64, ActiveSyncEntry>>>,
    id: i64,
    run_id: u64,
}

impl ActiveSyncGuard {
    fn update(&self, progress: SyncProgress) {
        let mut guard = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.get_mut(&self.id)
            && entry.run_id == self.run_id
        {
            entry.progress = Some(progress);
        }
    }
}

impl Drop for ActiveSyncGuard {
    fn drop(&mut self) {
        let mut guard = self.map.lock().unwrap_or_else(|e| e.into_inner());
        if guard
            .get(&self.id)
            .is_some_and(|entry| entry.run_id == self.run_id)
        {
            guard.remove(&self.id);
        }
    }
}

#[derive(Clone)]
struct Service {
    root: PathBuf,
    backend: Arc<dyn Backend>,
    setup: Arc<Mutex<Option<Arc<SetupSession>>>>,
    active_syncs: Arc<Mutex<BTreeMap<i64, ActiveSyncEntry>>>,
    next_run_id: Arc<AtomicU64>,
    ttl: Duration,
}

impl Service {
    fn live(root: PathBuf) -> Self {
        Self::with_backend(root, Arc::new(LiveBackend), SETUP_TTL)
    }

    fn with_backend(root: PathBuf, backend: Arc<dyn Backend>, ttl: Duration) -> Self {
        let setup: SetupSlot = Arc::new(Mutex::new(None));
        register_slot(&root, &setup);
        Self {
            root,
            backend,
            setup,
            active_syncs: Arc::new(Mutex::new(BTreeMap::new())),
            next_run_id: Arc::new(AtomicU64::new(1)),
            ttl,
        }
    }

    fn get_session(
        &self,
        attempt: Option<&str>,
        owner: &Option<String>,
    ) -> std::result::Result<Arc<SetupSession>, ApiError> {
        let Some(attempt_id) = attempt.filter(|s| !s.is_empty()) else {
            return Err(ApiError::Expired);
        };
        let mut slot = self.setup.lock().map_err(|_| Error::Storage)?;
        let Some(session) = slot.as_ref() else {
            return Err(ApiError::Expired);
        };
        if !session.is_live() {
            let old = slot.take();
            drop(slot);
            if let Some(s) = old {
                s.close();
            }
            return Err(ApiError::Expired);
        }
        if session.attempt != attempt_id || &session.owner != owner {
            return Err(ApiError::Expired);
        }
        Ok(Arc::clone(session))
    }

    fn enriched_status(&self, owner: &Option<String>) -> std::result::Result<Value, ApiError> {
        let mut data = self.backend.status(&self.root)?;
        let active_snapshot: BTreeMap<i64, Option<SyncProgress>> = {
            let guard = self.active_syncs.lock().unwrap_or_else(|e| e.into_inner());
            guard
                .iter()
                .map(|(&id, e)| (id, e.progress.clone()))
                .collect()
        };
        if let Some(budgets) = data["budgets"].as_array_mut() {
            for b in budgets {
                let id = b["id"].as_i64().unwrap_or(0);
                let connected = b["connected"].as_bool().unwrap_or(false);
                let paused = b["paused"].as_bool().unwrap_or(false);
                if connected && !paused {
                    if let Some(progress) = active_snapshot.get(&id) {
                        b["syncing"] = json!(true);
                        b["progress"] = json!(progress);
                    } else if self.backend.is_budget_locked(&self.root, id) {
                        b["syncing"] = json!(true);
                        b["progress"] = Value::Null;
                    } else {
                        b["syncing"] = json!(false);
                        b["progress"] = Value::Null;
                    }
                } else {
                    b["syncing"] = json!(false);
                    b["progress"] = Value::Null;
                }
            }
        }
        let (matching, expired) = {
            let mut slot = self.setup.lock().map_err(|_| Error::Storage)?;
            if let Some(session) = slot.as_ref() {
                if !session.is_live() {
                    (None, slot.take())
                } else if &session.owner == owner {
                    (Some(Arc::clone(session)), None)
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            }
        };
        if let Some(old) = expired {
            old.close();
        }
        if let Some(session) = matching
            && let Some(pending) = session.pending_setup_json()?
            && let Some(obj) = data.as_object_mut()
        {
            obj.insert("pending_setup".into(), pending);
        }
        Ok(data)
    }

    fn spawn_sync(
        &self,
        id: i64,
        staged: Option<StagedHistory>,
        replace_fenced: bool,
    ) -> std::result::Result<(), ApiError> {
        let run_id = self.next_run_id.fetch_add(1, Ordering::AcqRel);
        {
            let mut active = self.active_syncs.lock().unwrap_or_else(|e| e.into_inner());
            if !replace_fenced
                && (active.contains_key(&id) || self.backend.is_budget_locked(&self.root, id))
            {
                return Err(Error::Busy.into());
            }
            active.insert(
                id,
                ActiveSyncEntry {
                    run_id,
                    progress: Some(SyncProgress {
                        phase: "fetching",
                        transactions: 0,
                        current_year: None,
                        oldest_year: None,
                    }),
                },
            );
        }
        let guard = ActiveSyncGuard {
            map: Arc::clone(&self.active_syncs),
            id,
            run_id,
        };
        let backend = Arc::clone(&self.backend);
        let root = self.root.clone();
        std::thread::Builder::new()
            .name(format!("lunchmoney-sync-{id}"))
            .spawn(move || {
                let _guard = guard;
                let outcome =
                    backend.sync_budget(&root, id, staged, replace_fenced, &|p| _guard.update(p));
                if let Err(err) = outcome {
                    log::warn!(
                        "lunchmoney: background sync ended budget_id={id} reason={}",
                        err.code()
                    );
                }
            })
            .map_err(|_| {
                let mut active = self.active_syncs.lock().unwrap_or_else(|e| e.into_inner());
                if active.get(&id).is_some_and(|e| e.run_id == run_id) {
                    active.remove(&id);
                }
                Error::Storage
            })?;
        Ok(())
    }

    fn act(&self, owner: Option<String>, r: Request) -> std::result::Result<Value, ApiError> {
        let id = || r.id.ok_or(ApiError::Domain(Error::Selection));
        match r.action.as_str() {
            "status" => self.enriched_status(&owner),
            "preview" => {
                let token = r.token.as_deref().unwrap_or_default().trim();
                let mut data = self.backend.preview(token)?;
                let budget_id = data["id"].as_i64().ok_or(Error::Response)?;
                if let Some(expected) = r.expected_id
                    && expected != budget_id
                {
                    return Err(Error::Changed.into());
                }
                let name = data["name"].as_str().unwrap_or_default().to_owned();
                let account_items = preview_account_items(&data);
                let attempt = random_token(24).map_err(|_| Error::Storage)?;
                let session = Arc::new(SetupSession::new(SetupSessionInit {
                    attempt: attempt.clone(),
                    owner,
                    budget_id,
                    name,
                    account_items,
                    expected_id: r.expected_id,
                    token: token.to_owned(),
                    ttl: self.ttl,
                }));
                let previous = {
                    let mut slot = self.setup.lock().map_err(|_| Error::Storage)?;
                    if slot
                        .as_ref()
                        .is_some_and(|cur| cur.is_live() && cur.owner != session.owner)
                    {
                        return Err(Error::Busy.into());
                    }
                    slot.replace(session)
                };
                if let Some(prev) = previous {
                    prev.close();
                }
                if let Some(obj) = data.as_object_mut() {
                    obj.insert("attempt".into(), json!(attempt));
                }
                Ok(data)
            }
            "estimate_start" => {
                let session = self.get_session(r.attempt.as_deref(), &owner)?;
                if r.selected.is_empty() {
                    return Err(Error::Selection.into());
                }
                session.set_selected(&r.selected);
                let (job_id, job_stop, secret) = session.start_job()?;
                let attempt_id = session.attempt.clone();
                let budget_id = session.budget_id;
                let selected = r.selected;
                let root = self.root.clone();
                let backend = Arc::clone(&self.backend);
                let session_worker = Arc::clone(&session);
                std::thread::Builder::new()
                    .name(format!("lunchmoney-estimate-{budget_id}"))
                    .spawn(move || {
                        let job_guard = EstimateJobGuard {
                            session: Arc::clone(&session_worker),
                            job_id,
                            job_stop: Arc::clone(&job_stop),
                            finished: false,
                        };
                        let check = || {
                            if job_stop.load(Ordering::Acquire) || !session_worker.is_live() {
                                Err(Error::Cancelled)
                            } else {
                                Ok(())
                            }
                        };
                        let outcome = backend.estimate_budget(
                            &root,
                            secret.as_str(),
                            budget_id,
                            &selected,
                            &check,
                            &|p| session_worker.update_progress(job_id, &job_stop, p),
                        );
                        job_guard.complete(outcome);
                    })
                    .map_err(|_| {
                        session.cancel_job(Some(job_id));
                        Error::Storage
                    })?;
                Ok(json!({"state": "running", "attempt": attempt_id, "job_id": job_id}))
            }
            "estimate_status" => match self.get_session(r.attempt.as_deref(), &owner) {
                Ok(session) => Ok(session.status_json()?),
                Err(ApiError::Expired) => Ok(json!({"state": "expired"})),
                Err(other) => Err(other),
            },
            "estimate_cancel" => {
                let session = self.get_session(r.attempt.as_deref(), &owner)?;
                session.cancel_job(r.job_id);
                Ok(json!({"state": "cancelled", "attempt": session.attempt}))
            }
            "setup_cancel" => {
                let session = self.get_session(r.attempt.as_deref(), &owner)?;
                {
                    let mut slot = self.setup.lock().map_err(|_| Error::Storage)?;
                    if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &session)) {
                        slot.take();
                    }
                }
                session.close();
                Ok(json!({"state": "cancelled"}))
            }
            "connect" => {
                let session = self.get_session(r.attempt.as_deref(), &owner)?;
                if r.selected.is_empty() {
                    return Err(Error::Selection.into());
                }
                if session
                    .connecting
                    .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                    .is_err()
                {
                    return Err(Error::Busy.into());
                }
                let budget_id = session.budget_id;
                let secret = match session.borrow_token() {
                    Ok(s) => s,
                    Err(e) => {
                        session.connecting.store(false, Ordering::Release);
                        return Err(e);
                    }
                };
                // Keep SetupSession alive until connect succeeds so transient errors can retry.
                if let Err(e) =
                    self.backend
                        .connect(&self.root, secret.as_str(), budget_id, &r.selected)
                {
                    session.connecting.store(false, Ordering::Release);
                    return Err(e.into());
                }
                let staged = session.take_matching_staged(budget_id, &r.selected);
                {
                    let mut slot = self.setup.lock().map_err(|_| Error::Storage)?;
                    if slot.as_ref().is_some_and(|cur| Arc::ptr_eq(cur, &session)) {
                        slot.take();
                    }
                }
                session.close();
                // Generation was bumped by connect(), fencing any prior worker; replace its slot and wait for lock handoff.
                self.spawn_sync(budget_id, staged, true)?;
                self.enriched_status(&owner)
            }
            "sync" => {
                let target_id = id()?;
                let status = self.backend.status(&self.root)?;
                let valid = status["budgets"].as_array().into_iter().flatten().any(|b| {
                    b["id"].as_i64() == Some(target_id)
                        && b["connected"].as_bool() == Some(true)
                        && b["paused"].as_bool() == Some(false)
                });
                if !valid {
                    return Err(Error::Selection.into());
                }
                self.spawn_sync(target_id, None, false)?;
                self.enriched_status(&owner)
            }
            "pause" | "resume" | "disconnect" => {
                self.backend.configure(&self.root, id()?, &r.action)?;
                self.enriched_status(&owner)
            }
            _ => Err(Error::Selection.into()),
        }
    }
}

#[derive(Deserialize, Default)]
struct Request {
    action: String,
    id: Option<i64>,
    expected_id: Option<i64>,
    attempt: Option<String>,
    job_id: Option<u64>,
    token: Option<String>,
    #[serde(default)]
    selected: BTreeSet<String>,
}

fn owner_for(basis: AccessBasis) -> std::result::Result<Option<String>, StatusCode> {
    match basis {
        AccessBasis::Localhost => Ok(None),
        AccessBasis::LinkedDevice { cid, .. } => Ok(Some(cid.as_str().to_owned())),
        AccessBasis::PairingPeer { .. } => Err(StatusCode::FORBIDDEN),
    }
}

async fn execute(service: Service, basis: AccessBasis, r: Request) -> Response {
    let owner = match owner_for(basis) {
        Ok(owner) => owner,
        Err(status) => return status.into_response(),
    };
    let result = tokio::task::spawn_blocking(move || service.act(owner, r))
        .await
        .unwrap_or(Err(ApiError::Domain(Error::Storage)));
    let (status, data) = match result {
        Ok(data) => (StatusCode::OK, data),
        Err(err) => err.into_response_parts(),
    };
    (status, [(header::CACHE_CONTROL, "no-store")], Json(data)).into_response()
}

pub(super) fn routes(root: PathBuf) -> Router {
    routes_with_service(Service::live(root))
}

fn routes_with_service(service: Service) -> Router {
    Router::new()
        .route(
            "/app/settings/api/lunchmoney",
            get(|State(service), Extension(b)| {
                execute(
                    service,
                    b,
                    Request {
                        action: "status".into(),
                        ..Default::default()
                    },
                )
            })
            .post(
                |State(service),
                 Extension(b),
                 body: std::result::Result<
                    Json<Request>,
                    axum::extract::rejection::JsonRejection,
                >| async move {
                    // Framework rejection details may contain submitted text.
                    match body {
                        Ok(Json(r)) => execute(service, b, r).await,
                        Err(_) => StatusCode::BAD_REQUEST.into_response(),
                    }
                },
            ),
        )
        .layer(DefaultBodyLimit::max(32 * 1024))
        .with_state(service)
}

pub fn catalog_summary(root: &Path) -> (CatalogSyncState, Option<String>, bool) {
    let Ok(status) = lm::status(root) else {
        return (CatalogSyncState::Attention, Some("storage".into()), true);
    };
    let (state, attention, needs) = catalog_summary_from_value(&status);
    if state != CatalogSyncState::Attention && has_live_setup(root) {
        return (CatalogSyncState::SettingUp, None, false);
    }
    (state, attention, needs)
}

fn catalog_summary_from_value(status: &Value) -> (CatalogSyncState, Option<String>, bool) {
    let mut state = CatalogSyncState::Available;
    for a in status["budgets"].as_array().into_iter().flatten() {
        if a["connected"] == false {
            if state == CatalogSyncState::Available {
                state = CatalogSyncState::Disconnected;
            }
        } else if a["paused"] == true {
            if !matches!(
                state,
                CatalogSyncState::Connected | CatalogSyncState::SettingUp
            ) {
                state = CatalogSyncState::Paused;
            }
        } else if let Some(error) = a["error"].as_str() {
            return (CatalogSyncState::Attention, Some(error.into()), true);
        } else if a["backfill_incomplete"] == true || a["checked"].is_null() {
            state = CatalogSyncState::SettingUp;
        } else if state != CatalogSyncState::SettingUp {
            state = CatalogSyncState::Connected;
        }
    }
    (state, None, false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::{Body, to_bytes};
    use solstone_core_convey_http::identity::Carrier;
    use std::sync::mpsc;
    use tower::ServiceExt;

    async fn call_json(
        router: &Router,
        basis: AccessBasis,
        method: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let mut req = axum::http::Request::builder()
            .method(method)
            .uri("/app/settings/api/lunchmoney");
        let body = if let Some(val) = body {
            req = req.header(header::CONTENT_TYPE, "application/json");
            Body::from(val.to_string())
        } else {
            Body::empty()
        };
        let response = router
            .clone()
            .layer(Extension(basis))
            .oneshot(req.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, json)
    }

    #[tokio::test]
    async fn rejects_peers_and_never_echoes_bad_credentials_or_parse_details() {
        let temp = tempfile::tempdir().unwrap();
        let router = routes(temp.path().to_owned());
        for (basis, body, expected) in [
            (
                AccessBasis::PairingPeer {
                    carrier: Carrier::Direct,
                },
                json!({"action":"status"}),
                StatusCode::FORBIDDEN,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"preview","token":"synthetic secret"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"preview","id":"synthetic-secret"}),
                StatusCode::BAD_REQUEST,
            ),
            (
                AccessBasis::Localhost,
                json!({"action":"status"}),
                StatusCode::OK,
            ),
        ] {
            let response = router
                .clone()
                .layer(Extension(basis))
                .oneshot(
                    axum::http::Request::post("/app/settings/api/lunchmoney")
                        .header(header::CONTENT_TYPE, "application/json")
                        .body(Body::from(body.to_string()))
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), expected);
            let bytes = to_bytes(response.into_body(), 1024).await.unwrap();
            assert!(!std::str::from_utf8(&bytes).unwrap().contains("synthetic"));
        }
        assert!(!temp.path().join("imports").exists());
    }

    struct MockBackend {
        budgets: Mutex<Vec<Value>>,
        estimate_started: Mutex<Option<mpsc::Sender<()>>>,
        estimate_release: Mutex<Option<mpsc::Receiver<()>>>,
        estimate_calls: AtomicU64,
        connect_fail_once: AtomicBool,
        sync_started: Mutex<Option<mpsc::Sender<()>>>,
        sync_release: Mutex<Option<mpsc::Receiver<()>>>,
        sync_panic: AtomicBool,
        locked: AtomicBool,
    }

    impl MockBackend {
        fn new() -> Self {
            Self {
                budgets: Mutex::new(Vec::new()),
                estimate_started: Mutex::new(None),
                estimate_release: Mutex::new(None),
                estimate_calls: AtomicU64::new(0),
                connect_fail_once: AtomicBool::new(false),
                sync_started: Mutex::new(None),
                sync_release: Mutex::new(None),
                sync_panic: AtomicBool::new(false),
                locked: AtomicBool::new(false),
            }
        }
    }

    impl Backend for MockBackend {
        fn status(&self, _root: &Path) -> Result<Value> {
            Ok(json!({"budgets": *self.budgets.lock().unwrap()}))
        }

        fn preview(&self, token: &str) -> Result<Value> {
            if token != "valid-token" {
                return Err(Error::Token);
            }
            Ok(json!({
                "id": 42,
                "name": "Household",
                "accounts": {"synced.1": "Cedar Checking", "cash": ""},
                "account_items": [
                    {"key": "synced.1", "name": "Cedar Checking", "kind": "synced", "active": true},
                    {"key": "cash", "name": "", "kind": "cash", "active": true}
                ]
            }))
        }

        fn estimate_budget(
            &self,
            _root: &Path,
            _token: &str,
            _id: i64,
            _selected: &BTreeSet<String>,
            check: &(dyn Fn() -> Result<()> + Sync),
            on_progress: &(dyn Fn(EstimateProgress) + Sync),
        ) -> Result<EstimateOutput> {
            let call_num = self.estimate_calls.fetch_add(1, Ordering::AcqRel);
            on_progress(EstimateProgress {
                windows_done: 1,
                windows_total: 4,
                current_year: Some(2026),
                transactions: 500,
            });
            if call_num == 0 {
                if let Some(tx) = self.estimate_started.lock().unwrap().take() {
                    let _ = tx.send(());
                }
                if let Some(rx) = self.estimate_release.lock().unwrap().take() {
                    let _ = rx.recv();
                }
                check()?;
                return Ok(EstimateOutput {
                    summary: json!({"segments": 999, "days": 999, "thoughts": 999, "transactions": 999}),
                    staged: None,
                });
            }
            check()?;
            Ok(EstimateOutput {
                summary: json!({
                    "segments": 12,
                    "days": 5,
                    "thoughts": 14,
                    "transactions": 40,
                    "oldest_date": "2024-01-01",
                    "newest_date": "2026-12-20",
                    "approximate": false,
                    "unknown": false,
                    "paused": false
                }),
                staged: None,
            })
        }

        fn connect(
            &self,
            _root: &Path,
            _token: &str,
            id: i64,
            selected: &BTreeSet<String>,
        ) -> Result<()> {
            if self.connect_fail_once.swap(false, Ordering::AcqRel) {
                return Err(Error::Unavailable);
            }
            let mut accounts = BTreeMap::new();
            for k in selected {
                accounts.insert(k.clone(), k.clone());
            }
            let mut list = self.budgets.lock().unwrap();
            list.retain(|b| b["id"].as_i64() != Some(id));
            list.push(json!({
                "id": id,
                "name": "Household",
                "accounts": accounts,
                "connected": true,
                "paused": false,
                "checked": Value::Null,
                "error": Value::Null,
                "backfill_before": Value::Null,
                "backfill_incomplete": true
            }));
            Ok(())
        }

        fn sync_budget(
            &self,
            _root: &Path,
            id: i64,
            _staged: Option<StagedHistory>,
            _wait_for_fence: bool,
            on_progress: &(dyn Fn(SyncProgress) + Sync),
        ) -> Result<()> {
            on_progress(SyncProgress {
                phase: "landing",
                transactions: 40,
                current_year: Some(2026),
                oldest_year: Some(2024),
            });
            if let Some(tx) = self.sync_started.lock().unwrap().take() {
                let _ = tx.send(());
            }
            if let Some(rx) = self.sync_release.lock().unwrap().take() {
                let _ = rx.recv();
            }
            if self.sync_panic.swap(false, Ordering::AcqRel) {
                panic!("synthetic worker panic");
            }
            let mut list = self.budgets.lock().unwrap();
            for b in list.iter_mut() {
                if b["id"].as_i64() == Some(id) {
                    b["checked"] = json!(1_700_000_000);
                    b["backfill_incomplete"] = json!(false);
                }
            }
            Ok(())
        }

        fn configure(&self, _root: &Path, id: i64, action: &str) -> Result<()> {
            let mut list = self.budgets.lock().unwrap();
            for b in list.iter_mut() {
                if b["id"].as_i64() == Some(id) {
                    match action {
                        "pause" => b["paused"] = json!(true),
                        "resume" => b["paused"] = json!(false),
                        "disconnect" => b["connected"] = json!(false),
                        _ => return Err(Error::Selection),
                    }
                    return Ok(());
                }
            }
            Err(Error::Selection)
        }

        fn is_budget_locked(&self, _root: &Path, _id: i64) -> bool {
            self.locked.load(Ordering::Acquire)
        }
    }

    #[tokio::test]
    async fn setup_cancel_restart_isolation_and_reconnect_expected_id_check() {
        let temp = tempfile::tempdir().unwrap();
        let backend = Arc::new(MockBackend::new());
        let (est_started_tx, est_started_rx) = mpsc::channel();
        let (est_release_tx, est_release_rx) = mpsc::channel();
        *backend.estimate_started.lock().unwrap() = Some(est_started_tx);
        *backend.estimate_release.lock().unwrap() = Some(est_release_rx);
        let service = Service::with_backend(temp.path().to_owned(), backend.clone(), SETUP_TTL);
        let router = routes_with_service(service.clone());

        // Mismatched expected_id is rejected before creating any SetupSession.
        let (st, body) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "preview", "token": "valid-token", "expected_id": 999})),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(body["reason_code"], "changed");
        assert!(service.setup.lock().unwrap().is_none());

        // Valid preview never echoes token and issues attempt.
        let (st, prev) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert!(!prev.to_string().contains("valid-token"));
        let attempt = prev["attempt"].as_str().unwrap().to_owned();

        // Cross-owner attempt access is rejected with expired.
        let other_cid = format!("sha256:{}", "a".repeat(64));
        let other_owner = AccessBasis::LinkedDevice {
            cid: other_cid.as_str().try_into().unwrap(),
            carrier: Carrier::Direct,
            leaf_spki: vec![],
        };
        let (st, cross) = call_json(
            &router,
            other_owner,
            "POST",
            Some(json!({"action": "estimate_start", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::GONE);
        assert_eq!(cross["reason_code"], "expired");

        // Start Job #1, wait until blocked inside estimate_budget, then cancel and immediately start Job #2!
        let (st, j1) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_start", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let job1_id = j1["job_id"].as_u64().unwrap();
        est_started_rx.recv_timeout(Duration::from_secs(5)).unwrap();

        let (st, cancelled) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_cancel", "attempt": attempt, "job_id": job1_id})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(cancelled["state"], "cancelled");

        let (st, j2) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_start", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let job2_id = j2["job_id"].as_u64().unwrap();
        assert_ne!(job1_id, job2_id);

        // A late out-of-order cancel for job1_id MUST NOT cancel job2_id!
        let (st, _) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_cancel", "attempt": attempt, "job_id": job1_id})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        // Poll until Job #2 finishes with segments == 12.
        let mut ready = Value::Null;
        for _ in 0..50 {
            let (_, polled) = call_json(
                &router,
                AccessBasis::Localhost,
                "POST",
                Some(json!({"action": "estimate_status", "attempt": attempt})),
            )
            .await;
            if polled["state"] == "ready" {
                ready = polled;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(ready["estimate"]["segments"], 12);

        // Now release Job #1 — it MUST stay cancelled and MUST NOT overwrite Job #2's segments=12 with 999!
        let _ = est_release_tx.send(());
        tokio::time::sleep(Duration::from_millis(25)).await;
        let (_, after) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_status", "attempt": attempt})),
        )
        .await;
        assert_eq!(after["state"], "ready");
        assert_eq!(after["estimate"]["segments"], 12);

        // Explicit setup_cancel closes & zeroizes the session and releases the slot for other devices.
        let (st, closed_resp) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "setup_cancel", "attempt": attempt})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(closed_resp["state"], "cancelled");
        assert!(service.setup.lock().unwrap().is_none());
    }

    #[tokio::test]
    async fn connect_retains_session_on_failure_runs_nonblocking_sync_and_cleans_up_on_panic() {
        let temp = tempfile::tempdir().unwrap();
        let backend = Arc::new(MockBackend::new());
        backend.connect_fail_once.store(true, Ordering::Release);
        let (sync_started_tx, sync_started_rx) = mpsc::channel();
        let (sync_release_tx, sync_release_rx) = mpsc::channel();
        *backend.sync_started.lock().unwrap() = Some(sync_started_tx);
        *backend.sync_release.lock().unwrap() = Some(sync_release_rx);
        let service = Service::with_backend(temp.path().to_owned(), backend.clone(), SETUP_TTL);
        let router = routes_with_service(service.clone());

        let (_, prev) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        let attempt = prev["attempt"].as_str().unwrap().to_owned();

        // First connect fails upstream: session MUST remain alive for retry!
        let (st, err) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "connect", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
        assert_eq!(err["reason_code"], "unavailable");
        assert!(service.setup.lock().unwrap().is_some());

        // Second connect succeeds immediately with syncing=true while worker is blocked on barrier!
        let (st, body) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "connect", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["budgets"][0]["syncing"], true);
        assert!(service.setup.lock().unwrap().is_none());

        sync_started_rx
            .recv_timeout(Duration::from_secs(5))
            .unwrap();
        // Concurrent manual sync while active returns 409 busy.
        let (st, busy) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "sync", "id": 42})),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(busy["reason_code"], "busy");

        // Release sync and wait for completion.
        let _ = sync_release_tx.send(());
        for _ in 0..50 {
            let (_, polled) = call_json(&router, AccessBasis::Localhost, "GET", None).await;
            if polled["budgets"][0]["syncing"] == false {
                assert_eq!(polled["budgets"][0]["backfill_incomplete"], false);
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        // Trigger a worker panic during manual sync and verify RAII guard clears syncing=true!
        backend.sync_panic.store(true, Ordering::Release);
        let (st, _) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "sync", "id": 42})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let mut cleared = false;
        for _ in 0..50 {
            let (_, polled) = call_json(&router, AccessBasis::Localhost, "GET", None).await;
            if polled["budgets"][0]["syncing"] == false {
                cleared = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(
            cleared,
            "RAII guard must clear active_syncs even on worker panic"
        );

        // Sync on paused or unknown budget is rejected with 400 selection.
        let (st, _) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "pause", "id": 42})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let (st, err) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "sync", "id": 42})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(err["reason_code"], "selection");
        let (st, _) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "sync", "id": 999})),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn expired_session_returns_expired_and_catalog_summary_surfaces_setting_up() {
        let temp = tempfile::tempdir().unwrap();
        let backend = Arc::new(MockBackend::new());
        let service = Service::with_backend(temp.path().to_owned(), backend, Duration::ZERO);
        let router = routes_with_service(service);

        let (_, prev) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        let attempt = prev["attempt"].as_str().unwrap().to_owned();

        let (st, est_st) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_status", "attempt": attempt})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(est_st["state"], "expired");

        let (st, start_err) = call_json(
            &router,
            AccessBasis::Localhost,
            "POST",
            Some(json!({"action": "estimate_start", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st, StatusCode::GONE);
        assert_eq!(start_err["reason_code"], "expired");

        // Catalog summary reports SettingUp (not Connected) when backfill is incomplete and error-free.
        let incomplete = json!({
            "budgets": [{
                "id": 42,
                "connected": true,
                "paused": false,
                "checked": Value::Null,
                "error": Value::Null,
                "backfill_incomplete": true
            }]
        });
        assert_eq!(
            catalog_summary_from_value(&incomplete),
            (CatalogSyncState::SettingUp, None, false)
        );

        // Closed SetupSession returns Expired on borrow_token instead of an empty token string.
        let closed_session = SetupSession::new(SetupSessionInit {
            attempt: "a".into(),
            owner: None,
            budget_id: 42,
            name: "Budget".into(),
            account_items: json!([]),
            expected_id: None,
            token: "valid-token".into(),
            ttl: SETUP_TTL,
        });
        closed_session.close();
        assert!(matches!(
            closed_session.borrow_token(),
            Err(ApiError::Expired)
        ));
    }

    #[tokio::test]
    async fn pending_setup_is_secret_free_owner_scoped_survives_to_review_and_sets_catalog_setting_up()
     {
        let temp = tempfile::tempdir().unwrap();
        let backend = Arc::new(MockBackend::new());
        let service = Service::with_backend(temp.path().to_owned(), backend, SETUP_TTL);
        let router = routes_with_service(service);

        let owner_a = AccessBasis::Localhost;
        let owner_b = AccessBasis::LinkedDevice {
            carrier: Carrier::Direct,
            cid: format!("sha256:{}", "b".repeat(64))
                .as_str()
                .try_into()
                .unwrap(),
            leaf_spki: vec![],
        };

        let (st, prev) = call_json(
            &router,
            owner_a.clone(),
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        assert_eq!(st, StatusCode::OK);
        let attempt = prev["attempt"].as_str().unwrap().to_owned();

        // Zero credential files written before connect; catalog surfaces SettingUp.
        assert!(!temp.path().join("config").exists());
        assert_eq!(
            catalog_summary(temp.path()),
            (CatalogSyncState::SettingUp, None, false)
        );

        // Owner A sees secret-free pending_setup; Owner B does not, cannot cancel, and gets 409 busy on preview.
        let (st_a, body_a) = call_json(&router, owner_a.clone(), "GET", None).await;
        assert_eq!(st_a, StatusCode::OK);
        assert!(!body_a.to_string().contains("valid-token"));
        assert_eq!(body_a["pending_setup"]["attempt"], attempt);
        assert_eq!(body_a["pending_setup"]["state"], "idle");
        assert!(body_a["pending_setup"]["account_items"].is_array());

        let (st_b, body_b) = call_json(&router, owner_b.clone(), "GET", None).await;
        assert_eq!(st_b, StatusCode::OK);
        assert!(body_b.get("pending_setup").is_none());

        let (st_b_cancel, _) = call_json(
            &router,
            owner_b.clone(),
            "POST",
            Some(json!({"action": "setup_cancel", "attempt": attempt})),
        )
        .await;
        assert_eq!(st_b_cancel, StatusCode::GONE);

        let (st_b_prev, _) = call_json(
            &router,
            owner_b,
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        assert_eq!(st_b_prev, StatusCode::CONFLICT);

        // Owner A starting estimate updates pending_setup.selected and reaches state=ready.
        let (st_est, _) = call_json(
            &router,
            owner_a.clone(),
            "POST",
            Some(json!({"action": "estimate_start", "attempt": attempt, "selected": ["synced.1"]})),
        )
        .await;
        assert_eq!(st_est, StatusCode::OK);
        let mut ready_body = Value::Null;
        for _ in 0..50 {
            let (_, polled) = call_json(&router, owner_a.clone(), "GET", None).await;
            if polled["pending_setup"]["state"] == "ready" {
                ready_body = polled;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert_eq!(ready_body["pending_setup"]["state"], "ready");
        assert_eq!(ready_body["pending_setup"]["selected"], json!(["synced.1"]));
        assert!(!ready_body.to_string().contains("valid-token"));

        // Owner A re-preview replaces their own attempt cleanly without 409 self-lockout.
        let (st_replace, prev2) = call_json(
            &router,
            owner_a.clone(),
            "POST",
            Some(json!({"action": "preview", "token": "valid-token"})),
        )
        .await;
        assert_eq!(st_replace, StatusCode::OK);
        let attempt2 = prev2["attempt"].as_str().unwrap().to_owned();
        assert_ne!(attempt2, attempt);

        // Explicit setup_cancel clears pending_setup and restores catalog to Available.
        let (st_cancel, _) = call_json(
            &router,
            owner_a.clone(),
            "POST",
            Some(json!({"action": "setup_cancel", "attempt": attempt2})),
        )
        .await;
        assert_eq!(st_cancel, StatusCode::OK);
        let (_, after) = call_json(&router, owner_a, "GET", None).await;
        assert!(after.get("pending_setup").is_none());
        assert_eq!(
            catalog_summary(temp.path()),
            (CatalogSyncState::Available, None, false)
        );
    }
}
