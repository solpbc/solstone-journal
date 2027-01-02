// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Functional reducer and helpers for the Windows journal window setup flow.
//!
//! Owns setup argv construction, route and origin validation, action serialization,
//! copy string formatting, and the state machine across welcome, sign-in, folder selection,
//! setup progress, mark confirmation, thinking configuration, and landing home.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use solstone_core_journal_config::{OwnerNameError, validate_owner_name};

/// Windows publication requires setup qualification on the signed candidate.
pub const SETUP_SEQUENCE_ENABLED: bool = true;

pub const APP_HOME_PATH: &str = "/app/home";
/// Where setup hands over when a restore left files for the owner to look at.
pub const APP_BACKUP_PATH: &str = "/app/backup/";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Phase {
    Welcome,
    SignIn,
    Folder,
    Opening,
    Setup,
    Mark,
    Thinking,
    Home,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BrowserEffect {
    None,
    OpenHome,
    OpenBackup,
    OpenRestore,
    Rejected,
}

impl BrowserEffect {
    /// The page of a finished journal this opens. The address is always ours,
    /// never the text the journal answered with.
    pub fn journal_path(self) -> Option<&'static str> {
        match self {
            Self::OpenHome => Some(APP_HOME_PATH),
            Self::OpenBackup => Some(APP_BACKUP_PATH),
            Self::None | Self::OpenRestore | Self::Rejected => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContinueOutcome {
    Published,
    Failed,
    Unsupported,
    Superseded,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetupAction {
    SaveName { name: String },
    RegenerateMark,
    CommitMark { proposal_id: String },
    SaveThinking { choice: String },
    StartThinkingDownload,
    CancelThinkingDownload { attempt_id: String },
    RetrySpeechDownload,
    Finalize { timezone: Option<String> },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PendingSetupAction {
    SaveName,
    CommitMark,
    Other,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    FetchCopy,
    RunSetup {
        journal: PathBuf,
        task_installed: bool,
        start_at_sign_in: bool,
    },
    FetchState,
    PostAction(SetupAction),
    CheckModels {
        generation: u64,
    },
    InstallModels {
        generation: u64,
    },
    RecordPending {
        generation: u64,
        timezone: Option<String>,
    },
    ContinueInSolstone {
        generation: u64,
    },
    ObserveReceipt {
        generation: u64,
    },
    OpenSolstoneDownload,
    WatchRestore {
        generation: u64,
    },
    Browser(BrowserEffect),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ActionErrorPayload {
    pub reason_code: Option<String>,
    pub message: String,
    pub is_transport: bool,
}

#[derive(Clone, Debug)]
pub enum Event {
    Boot {
        task_installed: bool,
    },
    AcknowledgeWelcome,
    ChooseSignIn(bool),
    ContinueSignIn,
    ChooseFolder(PathBuf),
    StartSetup,
    RetrySetup,
    SetupFinished {
        generation: u64,
        result: Result<Option<String>, String>,
    },
    CopyLoaded {
        generation: u64,
        result: Result<Value, String>,
    },
    StateLoaded {
        generation: u64,
        result: Result<Value, String>,
    },
    ActionCompleted {
        generation: u64,
        result: Result<Value, ActionErrorPayload>,
    },
    RegenerateMarkClicked,
    ContinueMark {
        name: String,
        proposal_id: String,
    },
    CommitMarkClicked {
        proposal_id: String,
    },
    ChooseThinking(String),
    ContinueThinking {
        choice: String,
        timezone: Option<String>,
    },
    StartThinkingDownloadClicked,
    CancelThinkingDownloadClicked {
        attempt_id: String,
    },
    RetrySpeechDownloadClicked,
    FinalizeClicked {
        timezone: Option<String>,
    },
    OpenJournalClicked,
    ModelsCheckFinished {
        generation: u64,
        result: Result<(), String>,
    },
    ModelsInstallFinished {
        generation: u64,
        result: Result<(), String>,
    },
    RetryModelsInstallClicked,
    RequestModelsCheck,
    RetryState,
    Refresh,
    DismissError,
    DismissNameError,
    PendingRecorded {
        generation: u64,
        timezone: Option<String>,
        result: Result<(), String>,
    },
    ContinueInSolstone,
    ContinueFinished {
        generation: u64,
        outcome: ContinueOutcome,
    },
    DownloadSolstoneClicked,
    HomeShown,
    ContinuationObserved {
        generation: u64,
        pending: bool,
    },
    BeginNewJournal {
        default_folder: PathBuf,
    },
    SwitchedJournal {
        journal: PathBuf,
        task_installed: bool,
    },
    OpenRestoreClicked,
    RestoreStateObserved {
        generation: u64,
        state: Value,
    },
    RestoreOpenFailed {
        generation: u64,
        message: String,
    },
    BrowserOpenFailed {
        generation: u64,
        message: String,
    },
    PageDispatched {
        watch: u64,
        opened: BrowserEffect,
        result: Result<bool, String>,
    },
    /// What the journal says about the page this window opened. `never_opened`
    /// is true once its one-time link ended with no browser asking for it, and
    /// false when one did, or when the journal can no longer say.
    JournalPageWatched {
        watch: u64,
        never_opened: bool,
    },
    SetupFolderRejected {
        generation: u64,
        message: String,
    },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum PageAttempt {
    #[default]
    Idle,
    Dispatching,
    Waiting,
    Failed(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub generation: u64,
    pub inflight: Option<u64>,
    /// A read that keeps a download's progress current. The owner isn't waiting on it, so it
    /// never makes the page busy, and anything they press goes ahead of it.
    pub refreshing: Option<u64>,
    pub models_generation: u64,
    pub models_pending: bool,
    pub phase: Phase,
    pub task_installed: bool,
    pub start_at_sign_in: bool,
    pub journal_path: PathBuf,
    pub copy: Option<Value>,
    pub snapshot: Option<Value>,
    pub models_notice: Option<String>,
    pub stored_redirect: Option<String>,
    pub busy: bool,
    pub resting: bool,
    pub setup_failed: bool,
    pub setup_running: bool,
    pub authoritative: bool,
    pub initial_mark_pending: bool,
    pub pending_action: Option<PendingSetupAction>,
    pub continue_after_name: Option<String>,
    pub continue_after_save: Option<(String, Option<String>)>,
    pub name_error: Option<String>,
    pub error: Option<String>,
    pub continuation_pending: bool,
    pub solstone_download: bool,
    pub creating_new_journal: bool,
    pub waiting_for_restore: bool,
    /// Counts the journal pages opened from home; only the newest is watched.
    pub page_watch: u64,
    pub page_attempt: PageAttempt,
    pub retry_read: bool,
    pub page_never_opened: bool,
    /// The page the newest of them asked for.
    pub page_asked_for: Option<String>,
}

impl Session {
    /// What a read of the setup state answers to: the owner's press, or the quiet refresh.
    pub fn read_generation(&self) -> u64 {
        self.inflight.or(self.refreshing).unwrap_or(0)
    }
}

impl Default for Session {
    fn default() -> Self {
        Self {
            generation: 0,
            inflight: None,
            refreshing: None,
            models_generation: 0,
            models_pending: false,
            phase: Phase::Welcome,
            task_installed: false,
            start_at_sign_in: true,
            journal_path: PathBuf::new(),
            copy: None,
            snapshot: None,
            models_notice: None,
            stored_redirect: None,
            busy: false,
            resting: false,
            setup_failed: false,
            setup_running: false,
            authoritative: false,
            initial_mark_pending: false,
            pending_action: None,
            continue_after_name: None,
            continue_after_save: None,
            name_error: None,
            error: None,
            continuation_pending: false,
            solstone_download: false,
            creating_new_journal: false,
            waiting_for_restore: false,
            page_watch: 0,
            page_attempt: PageAttempt::Idle,
            retry_read: false,
            page_never_opened: false,
            page_asked_for: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub session: Session,
    pub effects: Vec<Effect>,
}

impl Step {
    pub fn browser_effect(&self) -> BrowserEffect {
        for effect in &self.effects {
            if let Effect::Browser(b) = effect {
                return *b;
            }
        }
        BrowserEffect::None
    }
}

fn parsed_app_url(raw: &str) -> Option<url::Url> {
    let parsed = url::Url::parse(raw).ok()?;
    if parsed.scheme() != "https" {
        return None;
    }
    if !parsed
        .host_str()
        .is_some_and(|host| host.eq_ignore_ascii_case("journal.localhost"))
    {
        return None;
    }
    match parsed.port() {
        None | Some(443) => {}
        Some(_) => return None,
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return None;
    }
    Some(parsed)
}

pub fn is_app_origin(raw: &str) -> bool {
    parsed_app_url(raw).is_some()
}

pub fn app_asset_path(raw: &str) -> Option<String> {
    let parsed = parsed_app_url(raw)?;
    let path = parsed.path();
    if path.is_empty() {
        Some("/".to_string())
    } else {
        Some(path.to_string())
    }
}

#[cfg(test)]
pub fn home_url(port: u16) -> String {
    format!("http://127.0.0.1:{port}{APP_HOME_PATH}")
}

/// The page a finished journal hands over to, if it is one this app opens.
fn journal_destination(redirect: Option<&str>) -> Option<BrowserEffect> {
    [BrowserEffect::OpenHome, BrowserEffect::OpenBackup]
        .into_iter()
        .find(|effect| effect.journal_path() == redirect)
}

/// What a restore set aside is shown once. After its page opened, a finished
/// journal opens at home, until setup state is read again.
pub fn journal_page_opened(session: &mut Session, opened: BrowserEffect) {
    if opened == BrowserEffect::OpenBackup
        && journal_destination(session.stored_redirect.as_deref()) == Some(opened)
    {
        session.stored_redirect = Some(APP_HOME_PATH.to_owned());
    }
}

/// A new press or another journal: what is known about the last page no longer
/// applies, and its watcher's word no longer counts.
fn leave_page_watch(session: &mut Session) {
    session.page_watch += 1;
    session.page_attempt = PageAttempt::Idle;
    session.page_never_opened = false;
    session.page_asked_for = None;
}

/// Setup and restore share a route. Home and backup own a separate dispatch.
pub fn needs_setup_route(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::FetchState
            | Effect::PostAction(_)
            | Effect::ContinueInSolstone { .. }
            | Effect::WatchRestore { .. }
            | Effect::Browser(BrowserEffect::OpenRestore)
    )
}

/// The pending setup batch cannot run. Only a read may be retried on a timer.
pub fn route_unavailable(session: &mut Session, effects: &[Effect]) {
    session.retry_read = effects.contains(&Effect::FetchState);
    if session.error.is_none() {
        session.error = Some(crate::i18n::text("error.journal.offline"));
    }
    session.busy = false;
    session.inflight = None;
    session.refreshing = None;
    session.authoritative = false;
    session.pending_action = None;
    session.continue_after_name = None;
    session.continue_after_save = None;
    session.name_error = None;
    session.waiting_for_restore = false;
    if session.phase == Phase::Opening && session.snapshot.is_none() && session.task_installed {
        session.resting = true;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TurnItem {
    Reply,
    Effect(Effect),
}

pub fn execution_order(effects: &[Effect]) -> Vec<TurnItem> {
    let mut items = Vec::with_capacity(effects.len() + 1);
    items.push(TurnItem::Reply);
    items.extend(effects.iter().cloned().map(TurnItem::Effect));
    items
}

pub fn execute_turn<R, D>(rendered: Value, effects: &[Effect], reply: R, mut dispatch: D)
where
    R: FnOnce(Value),
    D: FnMut(&Effect),
{
    let mut reply = Some(reply);
    for item in execution_order(effects) {
        match item {
            TurnItem::Reply => {
                if let Some(reply) = reply.take() {
                    reply(rendered.clone());
                }
            }
            TurnItem::Effect(effect) => dispatch(&effect),
        }
    }
}

fn arg_string(args: &Value, key: &str) -> String {
    args.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

pub fn event_from_intent(intent: &str, args: &Value) -> Result<Event, String> {
    Ok(match intent {
        "boot" => {
            let Some(task_installed) = args.get("task_installed").and_then(Value::as_bool) else {
                return Err(crate::i18n::text("error.boot.parameter"));
            };
            Event::Boot { task_installed }
        }
        "acknowledge" | "acknowledge-welcome" | "acknowledgeWelcome" => Event::AcknowledgeWelcome,
        "choose-sign-in" | "chooseSignIn" => {
            let on = args
                .get("on")
                .or_else(|| args.get("start_at_sign_in"))
                .and_then(Value::as_bool)
                .unwrap_or(true);
            Event::ChooseSignIn(on)
        }
        "continue-sign-in" | "continueSignIn" => Event::ContinueSignIn,
        "choose-folder" | "chooseFolder" => {
            Event::ChooseFolder(PathBuf::from(arg_string(args, "path")))
        }
        "start-setup" | "startSetup" => Event::StartSetup,
        "retry-setup" | "retrySetup" => Event::RetrySetup,
        "retry-state" | "retryState" => Event::RetryState,
        "regenerate-mark" | "regenerateMark" => Event::RegenerateMarkClicked,
        "continue-mark" | "continueMark" => Event::ContinueMark {
            name: arg_string(args, "name"),
            proposal_id: arg_string(args, "proposal_id"),
        },
        "commit-mark" | "commitMark" => Event::CommitMarkClicked {
            proposal_id: arg_string(args, "proposal_id"),
        },
        "choose-thinking" | "chooseThinking" => Event::ChooseThinking(arg_string(args, "choice")),
        "continue-thinking" => Event::ContinueThinking {
            choice: arg_string(args, "choice"),
            timezone: args
                .get("timezone")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
        "start-thinking-download" | "startThinkingDownload" => Event::StartThinkingDownloadClicked,
        "cancel-thinking-download" | "cancelThinkingDownload" => {
            Event::CancelThinkingDownloadClicked {
                attempt_id: arg_string(args, "attempt_id"),
            }
        }
        "retry-speech-download" | "retrySpeechDownload" => Event::RetrySpeechDownloadClicked,
        "finalize" => Event::FinalizeClicked {
            timezone: args
                .get("timezone")
                .and_then(Value::as_str)
                .map(str::to_owned),
        },
        "open-journal" | "openJournal" => Event::OpenJournalClicked,
        "open-restore" | "openRestore" => Event::OpenRestoreClicked,
        "retry-models" | "retryModels" => Event::RetryModelsInstallClicked,
        "refresh" => Event::Refresh,
        "dismiss-error" | "dismissError" => Event::DismissError,
        "dismiss-name-error" | "dismissNameError" => Event::DismissNameError,
        "continue-solstone" => Event::ContinueInSolstone,
        "download-solstone" => Event::DownloadSolstoneClicked,
        _ => {
            return Err(crate::i18n::strings(
                "error.flow.intent",
                &[("intent", intent)],
            ));
        }
    })
}

pub fn convey_route_allowed(method: &str, path: &str) -> bool {
    if path.contains(['?', '#']) || path.contains("..") {
        return false;
    }
    matches!(
        (method, path),
        ("GET" | "PUT", "/app/settings/api/config")
            | ("GET", "/app/link/api/identity")
            | ("GET", "/app/network/api/devices")
            | ("POST", "/app/network/pair-start")
            | ("POST", "/app/network/unpair")
            | ("GET", "/app/network/api/local-network")
            | ("POST", "/app/network/local-network/open")
            | ("POST", "/app/network/local-network/close")
            | ("GET", "/init/api/state")
            | ("POST", "/init/api/action")
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConveyDispatch {
    Rejected,
    Unanswered,
    Use(Option<u16>),
}

pub fn convey_dispatch(
    method: &str,
    path: &str,
    renderer_port: Option<u16>,
    status_port: Option<u16>,
) -> ConveyDispatch {
    if !convey_route_allowed(method, path) {
        return ConveyDispatch::Rejected;
    }
    match (method, path) {
        ("GET", "/init/api/state") | ("POST", "/init/api/action") => match status_port {
            Some(p) => ConveyDispatch::Use(Some(p)),
            None => ConveyDispatch::Unanswered,
        },
        _ => ConveyDispatch::Use(renderer_port),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ModelsJob {
    Check,
    Install,
}

pub fn admit_models_job(session: &mut Session, effects: &mut Vec<Effect>, job: ModelsJob) -> bool {
    if session.models_pending {
        return false;
    }
    session.models_generation += 1;
    session.models_pending = true;
    match job {
        ModelsJob::Check => {
            effects.push(Effect::CheckModels {
                generation: session.models_generation,
            });
        }
        ModelsJob::Install => {
            effects.push(Effect::InstallModels {
                generation: session.models_generation,
            });
        }
    }
    true
}

pub fn legacy_setup_argv(journal: &Path) -> Vec<String> {
    vec![
        "setup".into(),
        "--jsonl".into(),
        "--yes".into(),
        "--accept-existing-journal".into(),
        "--journal".into(),
        journal.display().to_string(),
    ]
}

pub fn setup_argv(journal: &Path, task_installed: bool, start_at_sign_in: bool) -> Vec<String> {
    let mut args = vec![
        "setup".to_owned(),
        "--jsonl".to_owned(),
        "--yes".to_owned(),
        "--accept-existing-journal".to_owned(),
        "--skip-models".to_owned(),
        "--skip-brain".to_owned(),
    ];
    if !task_installed {
        args.push("--initial-start-at-sign-in".to_owned());
        args.push(if start_at_sign_in { "on" } else { "off" }.to_owned());
    }
    args.push("--journal".to_owned());
    args.push(journal.display().to_string());
    args
}

fn format_bytes(bytes: u64) -> String {
    let units = ["size.bytes", "size.kb", "size.mb", "size.gb", "size.tb"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < units.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    if unit == 0 {
        return crate::i18n::byte_count(bytes as u16);
    }
    let number = if value < 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.0}")
    };
    crate::i18n::strings(units[unit], &[("value", &number)])
}

pub fn filled_default_line(
    template: &str,
    download_bytes: Option<u64>,
    size_unknown: &str,
) -> String {
    let size_str = match download_bytes {
        Some(bytes) => format_bytes(bytes),
        None => size_unknown.to_string(),
    };
    template.replacen("{size}", &size_str, 1)
}

pub fn action_body(action: &SetupAction) -> Value {
    match action {
        SetupAction::SaveName { name } => json!({
            "action": "save_name",
            "name": name
        }),
        SetupAction::RegenerateMark => json!({
            "action": "regenerate_mark"
        }),
        SetupAction::CommitMark { proposal_id } => json!({
            "action": "commit_mark",
            "proposal_id": proposal_id
        }),
        SetupAction::SaveThinking { choice } => json!({
            "action": "save_thinking",
            "choice": choice
        }),
        SetupAction::StartThinkingDownload => json!({
            "action": "start_thinking_download"
        }),
        SetupAction::CancelThinkingDownload { attempt_id } => json!({
            "action": "cancel_thinking_download",
            "attempt_id": attempt_id
        }),
        SetupAction::RetrySpeechDownload => json!({
            "action": "retry_speech_download"
        }),
        SetupAction::Finalize { timezone } => {
            let mut map = serde_json::Map::new();
            map.insert("action".into(), json!("finalize"));
            if let Some(tz) = timezone.as_ref().filter(|tz| !tz.trim().is_empty()) {
                map.insert("timezone".into(), json!(tz));
            }
            Value::Object(map)
        }
    }
}

pub fn speech_retry(snapshot: Option<&Value>) -> bool {
    let Some(s) = snapshot else { return false };
    let state = s.pointer("/downloads/speech/state").and_then(Value::as_str);
    let error_code = s
        .pointer("/downloads/speech/error/code")
        .and_then(Value::as_str);
    state == Some("error") && error_code != Some("speech_package_unavailable")
}

pub fn thinking_retry(snapshot: Option<&Value>) -> bool {
    let Some(s) = snapshot else { return false };
    let saved = s
        .pointer("/thinking/saved")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let choice = s.pointer("/thinking/choice").and_then(Value::as_str);
    let state = s
        .pointer("/downloads/thinking/state")
        .and_then(Value::as_str);
    saved
        && choice == Some("local")
        && matches!(state, Some("error") | Some("cancelled") | Some("idle"))
}

pub fn view(session: &Session) -> Value {
    let mark_render = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/mark/render"))
        .cloned();
    let mark_state = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/mark/state"))
        .and_then(Value::as_str);
    let mark_proposal = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/mark/proposal_id"))
        .and_then(Value::as_str);

    let local_offered = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/capability"))
        .and_then(Value::as_str)
        == Some("ok");

    let thinking_capability = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/capability"))
        .and_then(Value::as_str);
    let thinking_fit_band = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/fit_band"))
        .and_then(Value::as_str);
    let thinking_recommended_choice = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/recommended_choice"))
        .and_then(Value::as_str);
    let thinking_fit_summary = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/fit_summary"))
        .and_then(Value::as_str);

    let default_line = match (
        session
            .copy
            .as_ref()
            .and_then(|c| c.pointer("/thinking/default_line"))
            .and_then(Value::as_str),
        session
            .copy
            .as_ref()
            .and_then(|c| c.pointer("/thinking/size_unknown"))
            .and_then(Value::as_str),
    ) {
        (Some(template), Some(size_unknown)) => {
            let download_bytes = session
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/thinking/download_bytes"))
                .and_then(Value::as_u64);
            json!(filled_default_line(template, download_bytes, size_unknown))
        }
        _ => Value::Null,
    };

    let thinking_download_bytes = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/download_bytes"))
        .and_then(Value::as_u64);

    let downloads = session
        .snapshot
        .as_ref()
        .and_then(|s| s.get("downloads"))
        .cloned()
        .unwrap_or(Value::Null);

    let speech_state = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/downloads/speech/state"))
        .and_then(Value::as_str);
    let speech_retry_val = speech_retry(session.snapshot.as_ref());

    let thinking_saved = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/saved"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let thinking_choice = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/thinking/choice"))
        .and_then(Value::as_str);
    let thinking_state = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/downloads/thinking/state"))
        .and_then(Value::as_str);
    let thinking_attempt_id = session
        .snapshot
        .as_ref()
        .and_then(|s| s.pointer("/downloads/thinking/attempt_id"))
        .and_then(Value::as_str);

    let thinking_retry_val = thinking_retry(session.snapshot.as_ref());
    let thinking_cancel = thinking_state == Some("downloading") && thinking_attempt_id.is_some();

    let mark_locked = mark_state == Some("locked");
    let remaining_empty = session
        .snapshot
        .as_ref()
        .and_then(|s| s.get("remaining_required_steps"))
        .and_then(Value::as_array)
        .is_some_and(|arr| arr.is_empty());
    let can_finalize = mark_locked && thinking_saved && remaining_empty;

    let watch_downloads =
        speech_state == Some("downloading") || thinking_state == Some("downloading");

    let destination_rejected = session.stored_redirect.is_some()
        && journal_destination(session.stored_redirect.as_deref()).is_none();

    let step: Option<u8> = match session.phase {
        Phase::Welcome | Phase::SignIn => Some(1),
        Phase::Folder => Some(2),
        Phase::Mark => Some(3),
        Phase::Thinking => Some(4),
        Phase::Home | Phase::Opening | Phase::Setup => None,
    };

    let identity = session
        .snapshot
        .as_ref()
        .and_then(|s| s.get("identity"))
        .and_then(Value::as_object)
        .map(|id| {
            json!({
                "name": id.get("name").and_then(Value::as_str).unwrap_or(""),
                "suggested_name": id.get("suggested_name").and_then(Value::as_str),
                "confirmed": id.get("confirmed").and_then(Value::as_bool).unwrap_or(false),
                "has_valid_name": id.get("has_valid_name").and_then(Value::as_bool).unwrap_or(false),
            })
        })
        .unwrap_or_else(|| {
            let name = session
                .snapshot
                .as_ref()
                .and_then(|s| s.get("identity_name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            json!({
                "name": name,
                "suggested_name": if name.is_empty() { Value::Null } else { json!(name) },
                "confirmed": true,
                "has_valid_name": !name.is_empty(),
            })
        });

    json!({
        "phase": session.phase,
        "step": step,
        "busy": session.busy,
        "resting": session.resting,
        "error": session.error,
        "name_error": session.name_error,
        "identity": identity,
        "sign_in": session.start_at_sign_in,
        "copy": session.copy,
        "mark": {
            "state": mark_state,
            "proposal_id": mark_proposal,
            "render": mark_render,
        },
        "local_offered": local_offered,
        "default_line": default_line,
        "thinking_download_bytes": thinking_download_bytes,
        "downloads": downloads,
        "speech_retry": speech_retry_val,
        "thinking_retry": thinking_retry_val,
        "thinking_cancel": thinking_cancel,
        "thinking_saved": thinking_saved,
        "thinking_choice": thinking_choice,
        "setup_running": session.phase == Phase::Setup && session.setup_running,
        "setup_failed": session.setup_failed,
        "models": {
            "showing": session.models_notice.is_some(),
            "detail": session.models_notice,
            "pending": session.models_pending,
        },
        "can_finalize": can_finalize,
        "watch_downloads": watch_downloads,
        "destination_rejected": destination_rejected,
        "authoritative": session.authoritative,
        "thinking_capability": thinking_capability,
        "thinking_fit_band": thinking_fit_band,
        "thinking_recommended_choice": thinking_recommended_choice,
        "thinking_fit_summary": thinking_fit_summary,
        "continuation_pending": session.continuation_pending,
        "solstone_download": session.solstone_download,
        "creating_new_journal": session.creating_new_journal,
        "waiting_for_restore": session.waiting_for_restore,
        "retry_read": session.retry_read && !session.busy,
        "page_pending": matches!(session.page_attempt, PageAttempt::Dispatching | PageAttempt::Waiting),
        "page_dispatching": session.page_attempt == PageAttempt::Dispatching,
        "page_error": match &session.page_attempt { PageAttempt::Failed(detail) => Some(detail), _ => None },
        "page_never_opened": session.phase == Phase::Home && session.page_never_opened,
        "journal_path": session.journal_path.to_string_lossy(),
    })
}

pub fn reduce(session: &Session, event: &Event) -> Step {
    let mut next = session.clone();
    let mut effects = Vec::new();

    match event {
        Event::Boot { task_installed } => {
            if *task_installed && next.creating_new_journal {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.task_installed = *task_installed;
            next.start_at_sign_in = true;
            next.busy = true;
            next.error = None;
            next.name_error = None;
            next.pending_action = None;
            next.continue_after_name = None;
            next.generation += 1;
            next.inflight = Some(next.generation);
            if *task_installed {
                next.initial_mark_pending = true;
                next.phase = Phase::Opening;
                effects.push(Effect::FetchState);
            } else {
                next.initial_mark_pending = false;
                next.phase = Phase::Welcome;
                effects.push(Effect::FetchCopy);
            }
        }
        Event::AcknowledgeWelcome => {
            if next.inflight.is_some() || next.phase != Phase::Welcome {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.phase = Phase::SignIn;
        }
        Event::ChooseSignIn(on) => {
            if next.phase != Phase::SignIn {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.start_at_sign_in = *on;
        }
        Event::ContinueSignIn => {
            if next.phase != Phase::SignIn {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.phase = Phase::Folder;
        }
        Event::ChooseFolder(path) => {
            next.journal_path = path.clone();
        }
        Event::StartSetup => {
            if next.inflight.is_some() || next.phase != Phase::Folder {
                return Step {
                    session: next,
                    effects,
                };
            }
            if next.journal_path.as_os_str().is_empty()
                || next.journal_path.to_string_lossy().trim().is_empty()
            {
                next.error = Some(crate::i18n::text("error.folder.required"));
                return Step {
                    session: next,
                    effects,
                };
            }
            next.setup_failed = false;
            next.setup_running = true;
            next.initial_mark_pending = true;
            next.phase = Phase::Setup;
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::RunSetup {
                journal: next.journal_path.clone(),
                task_installed: next.task_installed,
                start_at_sign_in: next.start_at_sign_in,
            });
        }
        Event::RetrySetup => {
            if next.inflight.is_some() || next.journal_path.as_os_str().is_empty() {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.setup_failed = false;
            next.setup_running = true;
            next.phase = Phase::Setup;
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::RunSetup {
                journal: next.journal_path.clone(),
                task_installed: next.task_installed,
                start_at_sign_in: next.start_at_sign_in,
            });
        }
        Event::SetupFinished { generation, result } => {
            if Some(*generation) != next.inflight {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.setup_running = false;
            next.inflight = None;
            next.busy = false;
            match result {
                Ok(models_err) => {
                    next.setup_failed = false;
                    if let Some(text) = models_err {
                        next.models_notice = Some(text.clone());
                    }
                    admit_models_job(&mut next, &mut effects, ModelsJob::Check);
                    next.generation += 1;
                    next.inflight = Some(next.generation);
                    next.busy = true;
                    effects.push(Effect::FetchState);
                }
                Err(err) => {
                    next.phase = Phase::Setup;
                    next.setup_failed = true;
                    next.error = Some(err.clone());
                }
            }
        }
        Event::CopyLoaded { generation, result } => {
            if Some(*generation) != next.inflight {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.inflight = None;
            next.busy = false;
            match result {
                Ok(val) => {
                    next.copy = Some(val.clone());
                    next.error = None;
                }
                Err(err) => {
                    next.error = Some(err.clone());
                }
            }
        }
        Event::StateLoaded { generation, result } => {
            let refreshed = next.refreshing == Some(*generation);
            if refreshed {
                next.refreshing = None;
            }
            // Whatever the owner pressed since then knows more than this read does.
            let current = refreshed && next.inflight.is_none() && *generation == next.generation;
            if Some(*generation) != next.inflight && !current {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.inflight = None;
            next.busy = false;
            next.pending_action = None;
            next.retry_read = result.is_err();
            match result {
                Ok(state) => {
                    apply_snapshot(&mut next, &mut effects, state);
                    if next.authoritative && next.initial_mark_pending {
                        next.initial_mark_pending = false;
                        if !state.get("done").and_then(Value::as_bool).unwrap_or(false)
                            && state.pointer("/mark/state").and_then(Value::as_str)
                                == Some("unavailable")
                        {
                            let first_mark = reduce(&next, &Event::RegenerateMarkClicked);
                            next = first_mark.session;
                            effects.extend(first_mark.effects);
                        }
                    }
                }
                Err(err) => {
                    next.authoritative = false;
                    if next.error.is_none() {
                        next.error = Some(err.clone());
                    }
                }
            }
        }
        Event::ActionCompleted { generation, result } => {
            if Some(*generation) != next.inflight {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.inflight = None;
            next.busy = false;
            let pending_action = next.pending_action.take();
            let continue_name_mark = next.continue_after_name.take();
            let continuation = next.continue_after_save.take();
            match result {
                Ok(state) => {
                    if pending_action == Some(PendingSetupAction::SaveName) {
                        next.name_error = None;
                    }
                    apply_snapshot(&mut next, &mut effects, state);
                    if pending_action == Some(PendingSetupAction::SaveName)
                        && let Some(proposal_id) = continue_name_mark
                        && next.authoritative
                        && next.phase == Phase::Mark
                        && state.pointer("/mark/state").and_then(Value::as_str) != Some("locked")
                    {
                        let commit = reduce(&next, &Event::CommitMarkClicked { proposal_id });
                        next = commit.session;
                        effects.extend(commit.effects);
                    } else if let Some((choice, timezone)) = continuation
                        && next.authoritative
                        && next.phase == Phase::Thinking
                        && state.pointer("/thinking/saved").and_then(Value::as_bool) == Some(true)
                        && state.pointer("/thinking/choice").and_then(Value::as_str)
                            == Some(choice.as_str())
                    {
                        let finalized = reduce(&next, &Event::FinalizeClicked { timezone });
                        next = finalized.session;
                        effects.extend(finalized.effects);
                    }
                }
                Err(payload) => {
                    if pending_action == Some(PendingSetupAction::SaveName) {
                        next.name_error = Some(payload.message.clone());
                    } else {
                        next.error = Some(payload.message.clone());
                    }
                    next.generation += 1;
                    next.inflight = Some(next.generation);
                    next.busy = true;
                    effects.push(Effect::FetchState);
                }
            }
        }
        Event::RegenerateMarkClicked => {
            if !next.authoritative || next.inflight.is_some() || next.phase != Phase::Mark {
                return Step {
                    session: next,
                    effects,
                };
            }
            let mark_locked = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/mark/state"))
                .and_then(Value::as_str)
                == Some("locked");
            if mark_locked {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.waiting_for_restore = false;
            next.error = None;
            next.name_error = None;
            next.pending_action = Some(PendingSetupAction::Other);
            next.continue_after_name = None;
            effects.push(Effect::PostAction(SetupAction::RegenerateMark));
        }
        Event::ContinueMark { name, proposal_id } => {
            if !next.authoritative || next.inflight.is_some() || next.phase != Phase::Mark {
                return Step {
                    session: next,
                    effects,
                };
            }
            let valid_name = match validate_owner_name(name) {
                Ok(valid) => valid,
                Err(err) => {
                    next.name_error = Some(copy_name_error(next.copy.as_ref(), err));
                    return Step {
                        session: next,
                        effects,
                    };
                }
            };
            let mark_locked = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/mark/state"))
                .and_then(Value::as_str)
                == Some("locked");
            if !mark_locked {
                if proposal_id.trim().is_empty() {
                    next.error = Some(crate::i18n::text("error.mark.changed"));
                    return Step {
                        session: next,
                        effects,
                    };
                }
                let render_ok = next
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.pointer("/mark/render"))
                    .is_some_and(|r| admit_mark_render(r).is_ok());
                if !render_ok {
                    return Step {
                        session: next,
                        effects,
                    };
                }
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.waiting_for_restore = false;
            next.error = None;
            next.name_error = None;
            next.pending_action = Some(PendingSetupAction::SaveName);
            next.continue_after_name = (!mark_locked).then(|| proposal_id.clone());
            effects.push(Effect::PostAction(SetupAction::SaveName {
                name: valid_name,
            }));
        }
        Event::CommitMarkClicked { proposal_id } => {
            if !next.authoritative || next.inflight.is_some() || next.phase != Phase::Mark {
                return Step {
                    session: next,
                    effects,
                };
            }
            if proposal_id.trim().is_empty() {
                next.error = Some(crate::i18n::text("error.mark.changed"));
                return Step {
                    session: next,
                    effects,
                };
            }
            let render_ok = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/mark/render"))
                .is_some_and(|r| admit_mark_render(r).is_ok());
            if !render_ok {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.waiting_for_restore = false;
            next.error = None;
            next.pending_action = Some(PendingSetupAction::CommitMark);
            next.continue_after_name = None;
            effects.push(Effect::PostAction(SetupAction::CommitMark {
                proposal_id: proposal_id.clone(),
            }));
        }
        Event::ChooseThinking(choice) => {
            if !next.authoritative || next.inflight.is_some() || next.phase != Phase::Thinking {
                return Step {
                    session: next,
                    effects,
                };
            }
            if !matches!(choice.as_str(), "local" | "byo" | "spp" | "later") {
                next.error = Some(crate::i18n::text("error.thinking.choice"));
                return Step {
                    session: next,
                    effects,
                };
            }
            if choice == "local" {
                let capability = next
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.pointer("/thinking/capability"))
                    .and_then(Value::as_str);
                if capability != Some("ok") {
                    next.error = Some(crate::i18n::text("error.thinking.unavailable"));
                    return Step {
                        session: next,
                        effects,
                    };
                }
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            next.pending_action = Some(PendingSetupAction::Other);
            next.continue_after_name = None;
            effects.push(Effect::PostAction(SetupAction::SaveThinking {
                choice: choice.clone(),
            }));
        }
        Event::ContinueThinking { choice, timezone } => {
            let saved_choice_matches = next.snapshot.as_ref().is_some_and(|state| {
                state.pointer("/thinking/saved").and_then(Value::as_bool) == Some(true)
                    && state.pointer("/thinking/choice").and_then(Value::as_str)
                        == Some(choice.as_str())
            });
            if saved_choice_matches {
                return reduce(
                    &next,
                    &Event::FinalizeClicked {
                        timezone: timezone.clone(),
                    },
                );
            }
            let mut saving = reduce(&next, &Event::ChooseThinking(choice.clone()));
            if saving.effects.iter().any(|effect| {
                matches!(effect, Effect::PostAction(SetupAction::SaveThinking { .. }))
            }) {
                saving.session.continue_after_save = Some((choice.clone(), timezone.clone()));
            }
            return saving;
        }
        Event::StartThinkingDownloadClicked => {
            if !next.authoritative
                || next.inflight.is_some()
                || !thinking_retry(next.snapshot.as_ref())
            {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::PostAction(SetupAction::StartThinkingDownload));
        }
        Event::CancelThinkingDownloadClicked { attempt_id } => {
            if !next.authoritative || next.inflight.is_some() {
                return Step {
                    session: next,
                    effects,
                };
            }
            if attempt_id.trim().is_empty() {
                next.error = Some(crate::i18n::text("error.download.changed"));
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::PostAction(SetupAction::CancelThinkingDownload {
                attempt_id: attempt_id.clone(),
            }));
        }
        Event::RetrySpeechDownloadClicked => {
            if !next.authoritative
                || next.inflight.is_some()
                || !speech_retry(next.snapshot.as_ref())
            {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::PostAction(SetupAction::RetrySpeechDownload));
        }
        Event::FinalizeClicked { timezone } => {
            if !next.authoritative || next.inflight.is_some() || next.phase != Phase::Thinking {
                return Step {
                    session: next,
                    effects,
                };
            }
            let mark_locked = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/mark/state"))
                .and_then(Value::as_str)
                == Some("locked");
            let thinking_saved = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/thinking/saved"))
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let remaining_empty = next
                .snapshot
                .as_ref()
                .and_then(|s| s.get("remaining_required_steps"))
                .and_then(Value::as_array)
                .is_some_and(|arr| arr.is_empty());

            if !mark_locked || !thinking_saved || !remaining_empty {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::RecordPending {
                generation: next.generation,
                timezone: timezone.clone(),
            });
        }
        Event::OpenJournalClicked => {
            if next.page_attempt == PageAttempt::Dispatching {
                return Step {
                    session: next,
                    effects,
                };
            }
            leave_page_watch(&mut next);
            if let Some(destination) = journal_destination(next.stored_redirect.as_deref()) {
                next.page_attempt = PageAttempt::Dispatching;
                next.page_asked_for = next.stored_redirect.clone();
                effects.push(Effect::Browser(destination));
            } else {
                next.error = Some(crate::i18n::text("error.redirect"));
                effects.push(Effect::Browser(BrowserEffect::Rejected));
            }
        }
        Event::ModelsCheckFinished { generation, result } => {
            if *generation != next.models_generation {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.models_pending = false;
            match result {
                Ok(()) => {
                    next.models_notice = None;
                }
                Err(text) => {
                    next.models_notice = Some(text.clone());
                }
            }
        }
        Event::ModelsInstallFinished { generation, result } => {
            if *generation != next.models_generation {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.models_pending = false;
            match result {
                Ok(()) => {
                    admit_models_job(&mut next, &mut effects, ModelsJob::Check);
                }
                Err(text) => {
                    next.models_notice = Some(text.clone());
                }
            }
        }
        Event::RetryModelsInstallClicked => {
            admit_models_job(&mut next, &mut effects, ModelsJob::Install);
        }
        Event::RequestModelsCheck => {
            admit_models_job(&mut next, &mut effects, ModelsJob::Check);
        }
        Event::RetryState => {
            if next.inflight.is_some()
                || (next.phase == Phase::Setup && !next.setup_failed && next.setup_running)
            {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            effects.push(Effect::FetchState);
        }
        Event::Refresh => {
            if next.inflight.is_some() || next.refreshing == Some(next.generation) {
                return Step {
                    session: next,
                    effects,
                };
            }
            let speech_downloading = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/downloads/speech/state"))
                .and_then(Value::as_str)
                == Some("downloading");
            let thinking_downloading = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/downloads/thinking/state"))
                .and_then(Value::as_str)
                == Some("downloading");
            if speech_downloading || thinking_downloading {
                next.generation += 1;
                next.refreshing = Some(next.generation);
                effects.push(Effect::FetchState);
            }
        }
        Event::DismissError => {
            next.error = None;
            next.name_error = None;
        }
        Event::DismissNameError => {
            next.name_error = None;
        }
        Event::PendingRecorded {
            generation,
            timezone,
            result,
        } => {
            if Some(*generation) != next.inflight {
                return Step {
                    session: next,
                    effects,
                };
            }
            match result {
                Ok(()) => {
                    next.pending_action = Some(PendingSetupAction::Other);
                    next.continue_after_name = None;
                    effects.push(Effect::PostAction(SetupAction::Finalize {
                        timezone: timezone.clone(),
                    }));
                }
                Err(_) => {
                    next.inflight = None;
                    next.busy = false;
                    next.error = Some(crate::i18n::text("error.step.save"));
                }
            }
        }
        Event::ContinueInSolstone => {
            if next.phase != Phase::Home || !next.authoritative || next.inflight.is_some() {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.generation += 1;
            next.inflight = Some(next.generation);
            next.busy = true;
            next.error = None;
            next.solstone_download = false;
            effects.push(Effect::ContinueInSolstone {
                generation: next.generation,
            });
        }
        Event::ContinueFinished {
            generation,
            outcome,
        } => {
            if Some(*generation) != next.inflight {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.inflight = None;
            next.busy = false;
            match outcome {
                ContinueOutcome::Published => {
                    next.continuation_pending = true;
                }
                ContinueOutcome::Failed => {
                    next.continuation_pending = true;
                    next.error = Some(crate::i18n::text("error.handoff.failed"));
                }
                ContinueOutcome::Unsupported => {
                    next.continuation_pending = true;
                    next.solstone_download = true;
                }
                ContinueOutcome::Superseded => {}
            }
        }
        Event::DownloadSolstoneClicked => {
            if next.phase == Phase::Home {
                effects.push(Effect::OpenSolstoneDownload);
            }
        }
        Event::HomeShown => {
            if next.phase == Phase::Home && next.inflight.is_none() {
                effects.push(Effect::ObserveReceipt {
                    generation: next.generation,
                });
            }
        }
        Event::ContinuationObserved {
            generation,
            pending,
        } => {
            if *generation != next.generation || next.inflight.is_some() {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.continuation_pending = *pending;
        }
        Event::BeginNewJournal { default_folder } => {
            next.generation += 1;
            next.retry_read = false;
            leave_page_watch(&mut next);
            next.creating_new_journal = true;
            next.waiting_for_restore = false;
            next.task_installed = true;
            next.journal_path = default_folder.clone();
            next.phase = Phase::Folder;
            next.snapshot = None;
            next.stored_redirect = None;
            next.models_notice = None;
            next.error = None;
            next.name_error = None;
            next.resting = false;
            next.setup_failed = false;
            next.setup_running = false;
            next.authoritative = false;
            next.initial_mark_pending = false;
            next.pending_action = None;
            next.continue_after_name = None;
            next.continue_after_save = None;
            if next.copy.is_none() {
                next.inflight = Some(next.generation);
                next.busy = true;
                effects.push(Effect::FetchCopy);
            } else {
                next.inflight = None;
                next.busy = false;
            }
        }
        Event::SwitchedJournal {
            journal,
            task_installed,
        } => {
            next.generation += 1;
            next.retry_read = false;
            leave_page_watch(&mut next);
            next.creating_new_journal = false;
            next.waiting_for_restore = false;
            next.task_installed = *task_installed;
            next.journal_path = journal.clone();
            next.phase = Phase::Opening;
            next.snapshot = None;
            next.stored_redirect = None;
            next.models_notice = None;
            next.error = None;
            next.name_error = None;
            next.resting = false;
            next.setup_failed = false;
            next.setup_running = false;
            next.authoritative = false;
            next.initial_mark_pending = true;
            next.pending_action = None;
            next.continue_after_name = None;
            next.continue_after_save = None;
            next.inflight = Some(next.generation);
            next.busy = true;
            effects.push(Effect::FetchState);
        }
        Event::OpenRestoreClicked => {
            let mark_locked = next
                .snapshot
                .as_ref()
                .and_then(|s| s.pointer("/mark/state"))
                .and_then(Value::as_str)
                == Some("locked");
            if !next.authoritative
                || next.busy
                || next.inflight.is_some()
                || next.phase != Phase::Mark
                || mark_locked
            {
                effects.push(Effect::Browser(BrowserEffect::Rejected));
                return Step {
                    session: next,
                    effects,
                };
            }
            next.error = None;
            effects.push(Effect::Browser(BrowserEffect::OpenRestore));
            // Keep `inflight` as None so mark controls and `go back` stay usable
            // if the owner closes the browser tab. Deduplicate the poll worker.
            if !next.waiting_for_restore {
                next.waiting_for_restore = true;
                effects.push(Effect::WatchRestore {
                    generation: next.generation,
                });
            }
        }
        Event::RestoreStateObserved { generation, state } => {
            if *generation != next.generation
                || !next.waiting_for_restore
                || next.inflight.is_some()
            {
                return Step {
                    session: next,
                    effects,
                };
            }
            apply_snapshot(&mut next, &mut effects, state);
        }
        Event::RestoreOpenFailed {
            generation,
            message,
        } => {
            if *generation != next.generation {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.waiting_for_restore = false;
            next.error = Some(message.clone());
        }
        Event::BrowserOpenFailed {
            generation,
            message,
        } => {
            if *generation != next.generation {
                return Step {
                    session: next,
                    effects,
                };
            }
            next.error = Some(message.clone());
        }
        Event::PageDispatched {
            watch,
            opened,
            result,
        } => {
            if *watch == next.page_watch && next.page_attempt == PageAttempt::Dispatching {
                next.page_attempt = match result {
                    Ok(watching) => {
                        journal_page_opened(&mut next, *opened);
                        if *watching {
                            PageAttempt::Waiting
                        } else {
                            PageAttempt::Idle
                        }
                    }
                    Err(detail) => PageAttempt::Failed(detail.clone()),
                };
            }
        }
        Event::JournalPageWatched {
            watch,
            never_opened,
        } => {
            if *watch == next.page_watch {
                next.page_attempt = PageAttempt::Idle;
                next.page_never_opened = *never_opened;
                // What a restore set aside is still to be shown if its page
                // never came up, so the next press asks for that page again.
                // A late page doesn't settle it: by then the link has ended
                // and the browser lands on home.
                if *never_opened {
                    next.stored_redirect = next.page_asked_for.clone();
                }
            }
        }
        Event::SetupFolderRejected {
            generation,
            message,
        } => {
            if next.inflight == Some(*generation) && next.setup_running {
                next.inflight = None;
                next.busy = false;
                next.setup_running = false;
                next.phase = Phase::Folder;
                next.error = Some(message.clone());
            }
        }
    }

    Step {
        session: next,
        effects,
    }
}

fn copy_name_error(copy: Option<&Value>, error: OwnerNameError) -> String {
    let (pointer, fallback_key) = match error {
        OwnerNameError::Empty => ("/name/error_required", "setup.name.error.required"),
        OwnerNameError::PathShaped => ("/name/error_path", "setup.name.error.path"),
        OwnerNameError::ControlChars => ("/name/error_invalid", "setup.name.error.invalid"),
        OwnerNameError::Placeholder => ("/name/error_placeholder", "setup.name.error.placeholder"),
    };
    copy.and_then(|c| c.pointer(pointer))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| crate::i18n::text(fallback_key))
}

fn string_or_null(value: Option<&Value>) -> Option<Option<&str>> {
    match value {
        Some(Value::Null) => Some(None),
        Some(Value::String(text)) => Some(Some(text.as_str())),
        _ => None,
    }
}

fn nonblank(text: Option<&str>) -> bool {
    text.is_some_and(|text| !text.trim().is_empty())
}

fn path_has_geometry(path: &str) -> bool {
    let mut drawing = false;
    for segment in svgtypes::PathParser::from(path) {
        match segment {
            Ok(svgtypes::PathSegment::MoveTo { .. } | svgtypes::PathSegment::ClosePath { .. }) => {}
            Ok(_) => drawing = true,
            Err(_) => return false,
        }
    }
    drawing
}

fn svg_has_geometry(svg: &str) -> bool {
    use quick_xml::events::Event as XmlEvent;
    let wrapped = format!("<svg>{svg}</svg>");
    let mut reader = quick_xml::Reader::from_str(&wrapped);
    let mut depth = 0_usize;
    let mut geometry = false;
    loop {
        let (element, starts) = match reader.read_event() {
            Ok(XmlEvent::Start(element)) => (element, true),
            Ok(XmlEvent::Empty(element)) => (element, false),
            Ok(XmlEvent::End(_)) => {
                depth = depth.saturating_sub(1);
                continue;
            }
            Ok(XmlEvent::Eof) => return depth == 0 && geometry,
            Err(_) | Ok(XmlEvent::DocType(_) | XmlEvent::Decl(_)) => return false,
            Ok(_) => continue,
        };
        if depth == 1 {
            let mut attrs = std::collections::BTreeMap::new();
            for attribute in element.attributes() {
                let Ok(attribute) = attribute else {
                    return false;
                };
                let Ok(value) = attribute.decoded_and_normalized_value(
                    quick_xml::XmlVersion::Implicit1_0,
                    reader.decoder(),
                ) else {
                    return false;
                };
                attrs.insert(attribute.key.as_ref().to_vec(), value.into_owned());
            }
            let text = |key: &[u8]| attrs.get(key).map(String::as_str).unwrap_or("");
            let number = |key: &[u8]| text(key).parse::<f64>().ok().filter(|n| n.is_finite());
            let positive = |key: &[u8]| number(key).is_some_and(|n| n > 0.0);
            geometry |= match element.name().as_ref() {
                b"path" => path_has_geometry(text(b"d")),
                b"circle" => positive(b"r"),
                b"ellipse" => positive(b"rx") && positive(b"ry"),
                b"rect" => positive(b"width") && positive(b"height"),
                b"line" => {
                    number(b"x1").unwrap_or(0.0) != number(b"x2").unwrap_or(0.0)
                        || number(b"y1").unwrap_or(0.0) != number(b"y2").unwrap_or(0.0)
                }
                b"polyline" | b"polygon" => text(b"points")
                    .split(|c: char| c.is_whitespace() || c == ',')
                    .filter(|part| !part.is_empty())
                    .map(str::parse::<f64>)
                    .collect::<Result<Vec<_>, _>>()
                    .is_ok_and(|points| {
                        points.len() >= 4
                            && points.len() % 2 == 0
                            && points.iter().all(|n| n.is_finite())
                    }),
                _ => false,
            };
        }
        if starts {
            depth += 1;
        }
    }
}

pub(crate) fn admit_mark_render(render: &Value) -> Result<(), ()> {
    let obj = render.as_object().ok_or(())?;
    let icon1 = obj.get("icon1").and_then(Value::as_object).ok_or(())?;
    let icon2 = obj.get("icon2").and_then(Value::as_object).ok_or(())?;
    let words = obj.get("words").and_then(Value::as_array).ok_or(())?;
    if words.len() != 2 {
        return Err(());
    }
    for w in words {
        if w.as_str().unwrap_or("").trim().is_empty() {
            return Err(());
        }
    }
    for icon in [icon1, icon2] {
        let svg = icon.get("svg").and_then(Value::as_str).unwrap_or("");
        if !svg_has_geometry(svg) {
            return Err(());
        }
        let rot = icon.get("rot").and_then(Value::as_i64).ok_or(())?;
        if rot != 0 && rot != 45 {
            return Err(());
        }
        let color = icon.get("color").and_then(Value::as_object).ok_or(())?;
        let color_name = color.get("name").and_then(Value::as_str).unwrap_or("");
        if color_name.trim().is_empty() {
            return Err(());
        }
        let hex = color.get("hex").and_then(Value::as_str).unwrap_or("");
        if hex.len() != 7 || !hex.starts_with('#') {
            return Err(());
        }
        if !hex[1..].chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(());
        }
    }
    Ok(())
}

fn admit_download(value: &Value) -> Result<(), ()> {
    let Some(download) = value.as_object() else {
        return Err(());
    };
    let state = download.get("state").and_then(Value::as_str);
    if !matches!(
        state,
        Some("idle" | "downloading" | "complete" | "cancelled" | "error")
    ) {
        return Err(());
    }
    if string_or_null(download.get("attempt_id")).is_none() {
        return Err(());
    }
    if download.get("bytes_done").and_then(Value::as_u64).is_none() {
        return Err(());
    }
    match download.get("bytes_total") {
        Some(Value::Null) => {}
        Some(val) if val.as_u64().is_some() => {}
        _ => return Err(()),
    }
    match download.get("error") {
        Some(Value::Null) => {
            if state == Some("error") {
                return Err(());
            }
        }
        Some(Value::Object(error)) => {
            if state == Some("error") && error.get("code").and_then(Value::as_str).is_none() {
                return Err(());
            }
        }
        _ => return Err(()),
    }
    Ok(())
}

pub(crate) fn admit_setup_state(state: &Value) -> Result<(), ()> {
    let Some(body) = state.as_object() else {
        return Err(());
    };
    if body.get("schema").and_then(Value::as_str) != Some("solstone.setup-state.v1") {
        return Err(());
    }
    if body.get("journal_ready").and_then(Value::as_bool).is_none() {
        return Err(());
    }
    let Some(mark) = body.get("mark").and_then(Value::as_object) else {
        return Err(());
    };
    let mark_state = mark.get("state").and_then(Value::as_str);
    if !matches!(mark_state, Some("locked" | "proposed" | "unavailable")) {
        return Err(());
    }
    let Some(proposal_id) = string_or_null(mark.get("proposal_id")) else {
        return Err(());
    };
    match mark.get("render") {
        Some(Value::Null) | Some(Value::Object(_)) => {}
        _ => return Err(()),
    }
    let Some(thinking) = body.get("thinking").and_then(Value::as_object) else {
        return Err(());
    };
    let Some(choice) = string_or_null(thinking.get("choice")) else {
        return Err(());
    };
    let Some(saved) = thinking.get("saved").and_then(Value::as_bool) else {
        return Err(());
    };
    if !matches!(
        thinking.get("capability").and_then(Value::as_str),
        Some("ok" | "blocked" | "unknown")
    ) {
        return Err(());
    }
    match thinking.get("download_bytes") {
        Some(Value::Null) => {}
        Some(val) if val.as_u64().is_some() => {}
        _ => return Err(()),
    }
    let Some(downloads) = body.get("downloads").and_then(Value::as_object) else {
        return Err(());
    };
    let Some(speech) = downloads.get("speech") else {
        return Err(());
    };
    let Some(thinking_download) = downloads.get("thinking") else {
        return Err(());
    };
    admit_download(speech)?;
    admit_download(thinking_download)?;
    let Some(remaining) = body
        .get("remaining_required_steps")
        .and_then(Value::as_array)
    else {
        return Err(());
    };
    if !remaining.iter().all(Value::is_string) {
        return Err(());
    }
    let Some(done) = body.get("done").and_then(Value::as_bool) else {
        return Err(());
    };
    let Some(redirect) = body.get("redirect").and_then(Value::as_str) else {
        return Err(());
    };
    if !body.get("copy").is_some_and(Value::is_object) {
        return Err(());
    }
    if done && !remaining.is_empty() {
        return Err(());
    }
    if done && journal_destination(Some(redirect)).is_none() {
        return Err(());
    }
    if saved {
        if !matches!(choice, Some("local" | "spp" | "byo" | "later")) {
            return Err(());
        }
    } else if choice.is_some() {
        return Err(());
    }
    if mark_state == Some("proposed") {
        if !nonblank(proposal_id) {
            return Err(());
        }
        let render = mark.get("render").ok_or(())?;
        admit_mark_render(render)?;
    }
    if mark_state == Some("unavailable") && nonblank(proposal_id) {
        return Err(());
    }
    Ok(())
}

fn apply_snapshot(session: &mut Session, effects: &mut Vec<Effect>, state: &Value) {
    if admit_setup_state(state).is_err() {
        session.authoritative = false;
        if session.error.is_none() {
            session.error = Some(crate::i18n::text("error.setup.state"));
        }
        return;
    }
    session.authoritative = true;
    session.retry_read = false;
    session.resting = false;
    session.snapshot = Some(state.clone());
    if let Some(copy) = state.get("copy").filter(|copy| !copy.is_null()) {
        session.copy = Some(copy.clone());
    }
    session.stored_redirect = state
        .get("redirect")
        .and_then(Value::as_str)
        .map(str::to_owned);

    let done = state.get("done").and_then(Value::as_bool).unwrap_or(false);
    if done {
        session.inflight = None;
        session.busy = false;
        session.creating_new_journal = false;
        session.waiting_for_restore = false;
        session.pending_action = None;
        session.continue_after_name = None;
        session.name_error = None;
        let already_home = session.phase == Phase::Home;
        session.phase = Phase::Home;
        if !already_home {
            admit_models_job(session, effects, ModelsJob::Check);
            effects.push(Effect::ObserveReceipt {
                generation: session.generation,
            });
        }
        return;
    }

    let mark_locked = state.pointer("/mark/state").and_then(Value::as_str) == Some("locked");
    let identity_unconfirmed = state
        .pointer("/identity/confirmed")
        .and_then(Value::as_bool)
        == Some(false);
    let name_remaining = state
        .get("remaining_required_steps")
        .and_then(Value::as_array)
        .is_some_and(|steps| steps.iter().any(|s| s.as_str() == Some("name")));
    session.inflight = None;
    session.busy = false;
    if mark_locked {
        session.waiting_for_restore = false;
    }
    session.phase = if mark_locked && !identity_unconfirmed && !name_remaining {
        Phase::Thinking
    } else {
        Phase::Mark
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_download() -> Value {
        json!({
            "state": "idle",
            "attempt_id": null,
            "bytes_done": 0,
            "bytes_total": null,
            "error": null
        })
    }

    fn sample_render() -> Value {
        json!({
            "icon1": {
                "svg": "<path d=\"M0 0h10v10H0z\"/>",
                "rot": 0,
                "color": {
                    "name": "blue",
                    "hex": "#0000ff"
                }
            },
            "icon2": {
                "svg": "<circle cx=\"5\" cy=\"5\" r=\"5\"/>",
                "rot": 45,
                "color": {
                    "name": "red",
                    "hex": "#ff0000"
                }
            },
            "words": ["north", "stone"]
        })
    }

    fn setup_state() -> Value {
        json!({
            "schema": "solstone.setup-state.v1",
            "journal_ready": true,
            "mark": {
                "state": "unavailable",
                "proposal_id": null,
                "render": null
            },
            "thinking": {
                "choice": null,
                "saved": false,
                "capability": "ok",
                "download_bytes": null
            },
            "downloads": {
                "speech": idle_download(),
                "thinking": idle_download()
            },
            "remaining_required_steps": ["mark", "thinking"],
            "done": false,
            "redirect": "/app/home",
            "copy": { "heading": "setup" }
        })
    }

    #[test]
    fn unseeded_snapshot_walk_through_regenerate_commit_thinking_and_finalize() {
        let mut session = Session::default();
        let step = reduce(
            &session,
            &Event::Boot {
                task_installed: false,
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Welcome);
        assert_eq!(step.effects, vec![Effect::FetchCopy]);

        let step = reduce(
            &session,
            &Event::CopyLoaded {
                generation: session.inflight.unwrap(),
                result: Ok(json!({ "welcome": { "title": "Welcome" } })),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Welcome);
        assert!(session.inflight.is_none());

        let step = reduce(&session, &Event::AcknowledgeWelcome);
        session = step.session;
        assert_eq!(session.phase, Phase::SignIn);

        let step = reduce(&session, &Event::ChooseSignIn(false));
        session = step.session;
        assert!(!session.start_at_sign_in);
        assert_eq!(session.phase, Phase::SignIn);

        let step = reduce(&session, &Event::ContinueSignIn);
        session = step.session;
        assert_eq!(session.phase, Phase::Folder);

        let step = reduce(
            &session,
            &Event::ChooseFolder(PathBuf::from(r"C:\Users\owner\journal")),
        );
        session = step.session;
        assert_eq!(
            session.journal_path,
            PathBuf::from(r"C:\Users\owner\journal")
        );

        let step = reduce(&session, &Event::StartSetup);
        session = step.session;
        assert_eq!(session.phase, Phase::Setup);
        assert_eq!(
            step.effects,
            vec![Effect::RunSetup {
                journal: PathBuf::from(r"C:\Users\owner\journal"),
                task_installed: false,
                start_at_sign_in: false,
            }]
        );

        let current_gen = session.inflight.unwrap();
        // Stale SetupFinished does not apply
        let stale = reduce(
            &session,
            &Event::SetupFinished {
                generation: current_gen - 1,
                result: Ok(None),
            },
        );
        assert_eq!(stale.session, session);
        assert!(stale.effects.is_empty());

        let step = reduce(
            &session,
            &Event::SetupFinished {
                generation: current_gen,
                result: Ok(None),
            },
        );
        session = step.session;
        assert_eq!(
            step.effects,
            vec![Effect::CheckModels { generation: 1 }, Effect::FetchState,]
        );

        // Folder Continue carries one first-proposal intent through setup.
        let unseeded_state = setup_state();
        let step = reduce(
            &session,
            &Event::StateLoaded {
                generation: session.inflight.unwrap(),
                result: Ok(unseeded_state),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Mark);
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::RegenerateMark)]
        );
        assert!(session.inflight.is_some());
        assert!(!session.initial_mark_pending);
        assert_eq!(view(&session)["busy"], true);

        let mut state_with_prop = setup_state();
        state_with_prop["mark"]["state"] = json!("proposed");
        state_with_prop["mark"]["proposal_id"] = json!("prop-42");
        state_with_prop["mark"]["render"] = sample_render();
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Ok(state_with_prop),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Mark);
        assert!(session.inflight.is_none());
        assert!(step.effects.is_empty());

        // Commit posts the id from the click, even when the snapshot holds another.
        let step = reduce(
            &session,
            &Event::CommitMarkClicked {
                proposal_id: "shown-id".into(),
            },
        );
        session = step.session;
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::CommitMark {
                proposal_id: "shown-id".into(),
            })]
        );

        let mut state_mark_locked = setup_state();
        state_mark_locked["mark"]["state"] = json!("locked");
        state_mark_locked["mark"]["proposal_id"] = json!("prop-42");
        state_mark_locked["remaining_required_steps"] = json!(["thinking"]);
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Ok(state_mark_locked),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Thinking);

        // One Continue saves the stated local choice, then finalizes only its admitted result.
        let step = reduce(
            &session,
            &Event::ContinueThinking {
                choice: "local".into(),
                timezone: Some("America/Denver".into()),
            },
        );
        session = step.session;
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::SaveThinking {
                choice: "local".into(),
            })]
        );

        let mut state_thinking_saved = setup_state();
        state_thinking_saved["mark"]["state"] = json!("locked");
        state_thinking_saved["mark"]["proposal_id"] = json!("prop-42");
        state_thinking_saved["thinking"]["saved"] = json!(true);
        state_thinking_saved["thinking"]["choice"] = json!("local");
        state_thinking_saved["remaining_required_steps"] = json!([]);
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Ok(state_thinking_saved),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Thinking);
        let v = view(&session);
        assert_eq!(v["can_finalize"], true);

        assert_eq!(
            step.effects,
            vec![Effect::RecordPending {
                generation: session.inflight.unwrap(),
                timezone: Some("America/Denver".into()),
            }]
        );
        assert!(session.continue_after_save.is_none());

        // Failed finalize stays off Home
        let failed_step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Err(ActionErrorPayload {
                    reason_code: Some("failed".into()),
                    message: "finalize refused".into(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(failed_step.session.phase, Phase::Thinking);
        assert_eq!(
            failed_step.session.error.as_deref(),
            Some("finalize refused")
        );

        let mut state_done = setup_state();
        state_done["done"] = json!(true);
        state_done["mark"]["state"] = json!("locked");
        state_done["mark"]["proposal_id"] = json!("prop-42");
        state_done["thinking"]["saved"] = json!(true);
        state_done["thinking"]["choice"] = json!("local");
        state_done["remaining_required_steps"] = json!([]);
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Ok(state_done),
            },
        );
        assert_eq!(step.browser_effect(), BrowserEffect::None);
        assert_eq!(
            step.effects,
            vec![Effect::ObserveReceipt {
                generation: step.session.generation,
            }]
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Home);
    }

    #[test]
    fn argv_fresh_on_fresh_off_resumed_no_skip_service() {
        let p = Path::new(r"C:\journal");
        let on = setup_argv(p, false, true);
        assert_eq!(
            on,
            vec![
                "setup",
                "--jsonl",
                "--yes",
                "--accept-existing-journal",
                "--skip-models",
                "--skip-brain",
                "--initial-start-at-sign-in",
                "on",
                "--journal",
                r"C:\journal",
            ]
        );
        assert!(!on.iter().any(|arg| arg == "--skip-service"));

        let off = setup_argv(p, false, false);
        assert_eq!(
            off,
            vec![
                "setup",
                "--jsonl",
                "--yes",
                "--accept-existing-journal",
                "--skip-models",
                "--skip-brain",
                "--initial-start-at-sign-in",
                "off",
                "--journal",
                r"C:\journal",
            ]
        );
        assert!(!off.iter().any(|arg| arg == "--skip-service"));

        let resumed = setup_argv(p, true, false);
        assert_eq!(
            resumed,
            vec![
                "setup",
                "--jsonl",
                "--yes",
                "--accept-existing-journal",
                "--skip-models",
                "--skip-brain",
                "--journal",
                r"C:\journal",
            ]
        );
        assert!(!resumed.iter().any(|arg| arg == "--skip-service"));
    }

    #[test]
    fn stale_generation_duplicate_click_conflict_and_cancel_handling() {
        let mut session = Session {
            generation: 10,
            inflight: Some(10),
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(json!({
                "mark": { "state": "proposed", "proposal_id": "click-id", "render": sample_render() },
                "downloads": { "thinking": { "state": "downloading", "attempt_id": "att-99" } }
            })),
            ..Default::default()
        };

        let step = reduce(
            &session,
            &Event::CommitMarkClicked {
                proposal_id: "click-id".into(),
            },
        );
        assert_eq!(step.session, session);
        assert!(step.effects.is_empty());

        // Worker result from older generation is dropped
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: 9,
                result: Ok(json!({"done": true})),
            },
        );
        assert_eq!(step.session, session);
        assert!(step.effects.is_empty());

        session.inflight = None;
        let step = reduce(
            &session,
            &Event::CommitMarkClicked {
                proposal_id: "click-id".into(),
            },
        );
        session = step.session;
        assert_eq!(session.inflight, Some(11));
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::CommitMark {
                proposal_id: "click-id".into(),
            })]
        );

        // Conflict response emits FetchState and does not commit
        let conflict_step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: 11,
                result: Err(ActionErrorPayload {
                    reason_code: Some("proposal_conflict".into()),
                    message: "identity proposal conflict".into(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(
            conflict_step.session.error.as_deref(),
            Some("identity proposal conflict")
        );
        assert_eq!(conflict_step.effects, vec![Effect::FetchState]);
        assert_eq!(conflict_step.session.inflight, Some(12));

        session.inflight = None;
        let cancel_step = reduce(
            &session,
            &Event::CancelThinkingDownloadClicked {
                attempt_id: "att-99".into(),
            },
        );
        assert_eq!(
            cancel_step.effects,
            vec![Effect::PostAction(SetupAction::CancelThinkingDownload {
                attempt_id: "att-99".into(),
            })]
        );
    }

    #[test]
    fn saved_local_survives_failures_retry_and_finalize_with_downloads() {
        let mut session = Session {
            phase: Phase::Thinking,
            authoritative: true,
            snapshot: Some(json!({
                "done": false,
                "redirect": "/app/home",
                "mark": { "state": "locked", "proposal_id": "locked-1" },
                "thinking": { "saved": true, "choice": "local", "capability": "ok" },
                "downloads": {
                    "speech": { "state": "complete" },
                    "thinking": { "state": "error", "error": { "code": "dl_failed", "detail": "net" } }
                },
                "remaining_required_steps": []
            })),
            ..Default::default()
        };

        let v = view(&session);
        assert_eq!(v["thinking_retry"], true);
        assert_eq!(v["can_finalize"], true);

        // Missing remaining_required_steps denies finalize
        let missing_steps_session = Session {
            phase: Phase::Thinking,
            snapshot: Some(json!({
                "done": false,
                "redirect": "/app/home",
                "mark": { "state": "locked", "proposal_id": "locked-1" },
                "thinking": { "saved": true, "choice": "local", "capability": "ok" },
                "downloads": {
                    "speech": { "state": "complete" },
                    "thinking": { "state": "error" }
                }
            })),
            ..Default::default()
        };
        assert_eq!(view(&missing_steps_session)["can_finalize"], false);
        let denied_step = reduce(
            &missing_steps_session,
            &Event::FinalizeClicked { timezone: None },
        );
        assert!(denied_step.effects.is_empty());

        // Retry posts start_thinking_download
        let step = reduce(&session, &Event::StartThinkingDownloadClicked);
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::StartThinkingDownload)]
        );

        // Saved byo, and saved local with no thinking state, -> thinking_retry false and click emits nothing
        let byo_session = Session {
            phase: Phase::Thinking,
            snapshot: Some(json!({
                "thinking": { "saved": true, "choice": "byo", "capability": "ok" },
                "downloads": { "thinking": { "state": "error" } }
            })),
            ..Default::default()
        };
        assert_eq!(view(&byo_session)["thinking_retry"], false);
        let byo_step = reduce(&byo_session, &Event::StartThinkingDownloadClicked);
        assert!(byo_step.effects.is_empty());

        let no_state_session = Session {
            phase: Phase::Thinking,
            snapshot: Some(json!({
                "thinking": { "saved": true, "choice": "local", "capability": "ok" },
                "downloads": {}
            })),
            ..Default::default()
        };
        assert_eq!(view(&no_state_session)["thinking_retry"], false);
        let no_state_step = reduce(&no_state_session, &Event::StartThinkingDownloadClicked);
        assert!(no_state_step.effects.is_empty());

        // Finalize during downloading, error, or cancelled succeeds to Home
        session.inflight = None;
        let step = reduce(&session, &Event::FinalizeClicked { timezone: None });
        session = step.session;
        assert_eq!(
            step.effects,
            vec![Effect::RecordPending {
                generation: session.inflight.unwrap(),
                timezone: None,
            }]
        );

        session.models_notice = Some("bundled asset verification failed: wespeaker".into());
        let mut state_done_with_downloads = setup_state();
        state_done_with_downloads["done"] = json!(true);
        state_done_with_downloads["mark"]["state"] = json!("locked");
        state_done_with_downloads["mark"]["proposal_id"] = json!("locked-1");
        state_done_with_downloads["thinking"]["saved"] = json!(true);
        state_done_with_downloads["thinking"]["choice"] = json!("local");
        state_done_with_downloads["remaining_required_steps"] = json!([]);
        state_done_with_downloads["downloads"]["speech"]["state"] = json!("complete");
        state_done_with_downloads["downloads"]["thinking"]["state"] = json!("downloading");
        state_done_with_downloads["downloads"]["thinking"]["attempt_id"] = json!("att-1");
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: session.inflight.unwrap(),
                result: Ok(state_done_with_downloads),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Home);
        // Speech complete on that home does not clear models_notice
        assert_eq!(
            session.models_notice.as_deref(),
            Some("bundled asset verification failed: wespeaker")
        );
        let v = view(&session);
        assert_eq!(v["downloads"]["speech"]["state"], "complete");
        assert_eq!(v["downloads"]["thinking"]["state"], "downloading");
    }

    #[test]
    fn resume_behavior_not_installed_is_welcome_locked_mark_no_regen_done_is_home() {
        // Not installed -> Welcome, FetchCopy
        let step = reduce(
            &Session::default(),
            &Event::Boot {
                task_installed: false,
            },
        );
        assert_eq!(step.session.phase, Phase::Welcome);
        assert_eq!(step.effects, vec![Effect::FetchCopy]);

        // Installed -> Opening, FetchState, browser None
        let step = reduce(
            &Session::default(),
            &Event::Boot {
                task_installed: true,
            },
        );
        assert_eq!(step.session.phase, Phase::Opening);
        assert_eq!(step.effects, vec![Effect::FetchState]);
        assert_eq!(step.browser_effect(), BrowserEffect::None);

        let mut state_locked_no_regen = setup_state();
        state_locked_no_regen["mark"]["state"] = json!("locked");
        state_locked_no_regen["mark"]["proposal_id"] = json!("existing-locked");
        state_locked_no_regen["remaining_required_steps"] = json!(["thinking"]);
        let step = reduce(
            &step.session,
            &Event::StateLoaded {
                generation: step.session.inflight.unwrap(),
                result: Ok(state_locked_no_regen),
            },
        );
        assert_eq!(step.session.phase, Phase::Thinking);
        assert!(step.effects.is_empty());
        assert!(step.session.inflight.is_none());

        let mut state_done = setup_state();
        state_done["done"] = json!(true);
        state_done["mark"]["state"] = json!("locked");
        state_done["mark"]["proposal_id"] = json!("existing-locked");
        state_done["thinking"]["saved"] = json!(true);
        state_done["thinking"]["choice"] = json!("later");
        state_done["remaining_required_steps"] = json!([]);
        let step = reduce(
            &Session {
                inflight: Some(5),
                ..Default::default()
            },
            &Event::StateLoaded {
                generation: 5,
                result: Ok(state_done),
            },
        );
        assert_eq!(step.session.phase, Phase::Home);
        assert_eq!(step.browser_effect(), BrowserEffect::None);
        assert!(
            !step
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_)))
        );

        let mut evil_done = setup_state();
        evil_done["done"] = json!(true);
        evil_done["redirect"] = json!("https://evil.example/app/home");
        evil_done["remaining_required_steps"] = json!([]);
        let kept = setup_state();
        let evil_step = reduce(
            &Session {
                inflight: Some(6),
                phase: Phase::Opening,
                snapshot: Some(kept.clone()),
                copy: Some(json!({ "kept": true })),
                stored_redirect: Some(APP_HOME_PATH.to_owned()),
                ..Default::default()
            },
            &Event::StateLoaded {
                generation: 6,
                result: Ok(evil_done),
            },
        );
        assert_ne!(evil_step.session.phase, Phase::Home);
        assert_eq!(evil_step.session.snapshot.as_ref(), Some(&kept));
        assert_eq!(evil_step.session.copy, Some(json!({ "kept": true })));
        assert_eq!(
            evil_step.session.stored_redirect.as_deref(),
            Some(APP_HOME_PATH)
        );
        assert!(evil_step.effects.is_empty());
        assert!(evil_step.session.error.is_some());
        assert_eq!(evil_step.browser_effect(), BrowserEffect::None);
    }

    #[test]
    fn browser_effects_spy_enforcement() {
        let step_boot = reduce(
            &Session::default(),
            &Event::Boot {
                task_installed: false,
            },
        );
        assert_eq!(step_boot.browser_effect(), BrowserEffect::None);

        let mut session = Session {
            phase: Phase::Home,
            stored_redirect: Some("/app/home".into()),
            ..Default::default()
        };

        // Open home when stored redirect is /app/home
        let step_open = reduce(&session, &Event::OpenJournalClicked);
        assert_eq!(step_open.browser_effect(), BrowserEffect::OpenHome);
        assert_eq!(
            step_open.effects,
            vec![Effect::Browser(BrowserEffect::OpenHome)]
        );

        // Open home when stored redirect is unexpected
        session.stored_redirect = Some("https://evil.example/app/home".into());
        let step_rejected = reduce(&session, &Event::OpenJournalClicked);
        assert_eq!(step_rejected.browser_effect(), BrowserEffect::Rejected);
        assert_eq!(
            step_rejected.effects,
            vec![Effect::Browser(BrowserEffect::Rejected)]
        );
        assert_eq!(
            step_rejected.session.error.as_deref(),
            Some("unexpected redirect destination")
        );
    }

    #[test]
    fn speech_diagnostics_isolation_and_package_repair() {
        let session = Session {
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(json!({
                "mark": { "state": "proposed", "proposal_id": "p-1", "render": sample_render() },
                "downloads": {
                    "speech": {
                        "state": "error",
                        "error": { "code": "speech_package_unavailable", "detail": "repair or reinstall" }
                    }
                }
            })),
            ..Default::default()
        };

        let v = view(&session);
        assert_eq!(v["speech_retry"], false);

        // Retry clicked does nothing for speech_package_unavailable
        let step = reduce(&session, &Event::RetrySpeechDownloadClicked);
        assert!(step.effects.is_empty());

        let step = reduce(
            &session,
            &Event::CommitMarkClicked {
                proposal_id: "p-1".into(),
            },
        );
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::CommitMark {
                proposal_id: "p-1".into()
            })]
        );

        // Speech complete click emits nothing
        let complete_session = Session {
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(json!({
                "mark": { "state": "proposed", "proposal_id": "p-1", "render": sample_render() },
                "downloads": { "speech": { "state": "complete" } }
            })),
            ..Default::default()
        };
        assert_eq!(view(&complete_session)["speech_retry"], false);
        let step_complete = reduce(&complete_session, &Event::RetrySpeechDownloadClicked);
        assert!(step_complete.effects.is_empty());

        // Another speech error enables retry
        let session_other_err = Session {
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(json!({
                "mark": { "state": "proposed", "proposal_id": "p-1", "render": sample_render() },
                "downloads": {
                    "speech": {
                        "state": "error",
                        "error": { "code": "network_down", "detail": "timeout" }
                    }
                }
            })),
            ..Default::default()
        };
        let v2 = view(&session_other_err);
        assert_eq!(v2["speech_retry"], true);
        let step_retry = reduce(&session_other_err, &Event::RetrySpeechDownloadClicked);
        assert_eq!(
            step_retry.effects,
            vec![Effect::PostAction(SetupAction::RetrySpeechDownload)]
        );
    }

    #[test]
    fn models_diagnostics_lifecycle_and_independence() {
        let mut session = Session {
            models_generation: 1,
            ..Default::default()
        };

        // Check error displays string unchanged
        let step = reduce(
            &session,
            &Event::ModelsCheckFinished {
                generation: 1,
                result: Err("bundled asset verification failed: wespeaker".into()),
            },
        );
        session = step.session;
        assert_eq!(
            session.models_notice.as_deref(),
            Some("bundled asset verification failed: wespeaker")
        );
        assert_eq!(view(&session)["models"]["showing"], true);

        // Speech complete state load whose generation matches inflight leaves notice in place
        session.inflight = Some(10);
        let mut speech_complete = setup_state();
        speech_complete["downloads"]["speech"]["state"] = json!("complete");
        let step = reduce(
            &session,
            &Event::StateLoaded {
                generation: 10,
                result: Ok(speech_complete),
            },
        );
        assert_eq!(
            step.session.models_notice.as_deref(),
            Some("bundled asset verification failed: wespeaker")
        );

        // Install error replaces the string and stays showing
        session.models_generation = 2;
        let step = reduce(
            &session,
            &Event::ModelsInstallFinished {
                generation: 2,
                result: Err(
                    "object detection is unavailable. repair or reinstall your journal.".into(),
                ),
            },
        );
        session = step.session;
        assert_eq!(
            session.models_notice.as_deref(),
            Some("object detection is unavailable. repair or reinstall your journal.")
        );
        assert_eq!(view(&session)["models"]["showing"], true);

        // Install ok does NOT clear and emits CheckModels at the new generation
        let step = reduce(
            &session,
            &Event::ModelsInstallFinished {
                generation: 2,
                result: Ok(()),
            },
        );
        session = step.session;
        assert_eq!(session.models_generation, 3);
        assert_eq!(step.effects, vec![Effect::CheckModels { generation: 3 }]);
        assert!(session.models_notice.is_some());

        // Stale check result does not clear it
        let stale_step = reduce(
            &session,
            &Event::ModelsCheckFinished {
                generation: 2,
                result: Ok(()),
            },
        );
        assert_eq!(
            stale_step.session.models_notice.as_deref(),
            session.models_notice.as_deref()
        );

        // Later check success clears it
        let step = reduce(
            &session,
            &Event::ModelsCheckFinished {
                generation: 3,
                result: Ok(()),
            },
        );
        session = step.session;
        assert_eq!(session.models_notice, None);
        assert_eq!(view(&session)["models"]["showing"], false);
    }

    #[test]
    fn allowlist_origin_parser_and_hostile_error_handling() {
        // conveys allowed
        assert!(convey_route_allowed("GET", "/init/api/state"));
        assert!(convey_route_allowed("POST", "/init/api/action"));
        assert!(convey_route_allowed("GET", "/app/settings/api/config"));
        assert!(convey_route_allowed("PUT", "/app/settings/api/config"));
        assert!(convey_route_allowed("POST", "/app/network/unpair"));

        // conveys rejected
        assert!(!convey_route_allowed("POST", "/init/api/state"));
        assert!(!convey_route_allowed("GET", "/init/api/action"));
        assert!(!convey_route_allowed("GET", "/init/mark"));
        assert!(!convey_route_allowed("POST", "/init/mark/regenerate"));
        assert!(!convey_route_allowed("POST", "/init/mark/lock"));
        assert!(!convey_route_allowed("POST", "/init/finalize"));
        assert!(!convey_route_allowed("GET", "/init/api/state?q=1"));
        assert!(!convey_route_allowed("GET", "/init/api/state#sec"));
        assert!(!convey_route_allowed(
            "GET",
            "/app/settings/api/config/../../etc"
        ));

        // is_app_origin allowed
        assert!(is_app_origin("https://journal.localhost"));
        assert!(is_app_origin("https://journal.localhost/"));
        assert!(is_app_origin("https://journal.localhost:443"));
        assert!(is_app_origin("https://journal.localhost:443/"));
        assert!(is_app_origin("https://journal.localhost:443/index.html"));
        assert!(is_app_origin("https://journal.localhost/app.js?v=1#anchor"));
        assert!(is_app_origin("HTTPS://JOURNAL.LOCALHOST/INDEX.HTML"));

        // is_app_origin rejected
        assert!(!is_app_origin("https://journal.localhost:444"));
        assert!(!is_app_origin("https://journal.localhost:4433"));
        assert!(!is_app_origin("https://journal.localhost.evil"));
        assert!(!is_app_origin("https://journal.localhost.evil/index.html"));
        assert!(!is_app_origin("https://user@journal.localhost"));
        assert!(!is_app_origin("http://journal.localhost"));
        assert!(!is_app_origin("http://journal.localhost:443"));
        assert!(!is_app_origin(""));
        assert!(!is_app_origin("not-a-url"));

        // app_asset_path cases
        assert_eq!(
            app_asset_path("https://journal.localhost:443/app.js").as_deref(),
            Some("/app.js")
        );
        assert_eq!(
            app_asset_path("https://journal.localhost/app.js?v=1#a").as_deref(),
            Some("/app.js")
        );
        assert_eq!(
            app_asset_path("https://journal.localhost.evil/app.js"),
            None
        );
        assert_eq!(
            app_asset_path("https://user@journal.localhost/app.js"),
            None
        );
        assert_eq!(
            app_asset_path("https://journal.localhost").as_deref(),
            Some("/")
        );
        assert_eq!(
            app_asset_path("https://journal.localhost:443").as_deref(),
            Some("/")
        );
        assert_eq!(
            app_asset_path("https://journal.localhost/").as_deref(),
            Some("/")
        );
        let malformed = "https://journal.localhost:not-a-port";
        assert!(url::Url::parse(malformed).is_err());
        assert!(!is_app_origin(malformed));
        assert_eq!(app_asset_path(malformed), None);

        // Hostile error string
        let session = Session {
            inflight: Some(1),
            ..Default::default()
        };
        let step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: 1,
                result: Err(ActionErrorPayload {
                    reason_code: None,
                    message: "<script>alert('xss')</script>".into(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(
            step.session.error.as_deref(),
            Some("<script>alert('xss')</script>")
        );
        assert_ne!(step.session.phase, Phase::Home);
        assert!(
            step.effects
                .iter()
                .any(|effect| matches!(effect, Effect::FetchState))
        );
        assert!(
            !step
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::Browser(_)))
        );
    }

    #[test]
    fn choose_thinking_local_capability_gate() {
        let blocked_session = Session {
            phase: Phase::Thinking,
            authoritative: true,
            snapshot: Some(json!({
                "thinking": { "capability": "blocked" }
            })),
            ..Default::default()
        };
        let step = reduce(&blocked_session, &Event::ChooseThinking("local".into()));
        assert!(step.effects.is_empty());
        assert!(step.session.error.is_some());

        let ok_session = Session {
            phase: Phase::Thinking,
            authoritative: true,
            snapshot: Some(json!({
                "thinking": { "capability": "ok" }
            })),
            ..Default::default()
        };
        let step = reduce(&ok_session, &Event::ChooseThinking("local".into()));
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::SaveThinking {
                choice: "local".into()
            })]
        );

        let unknown_session = Session {
            phase: Phase::Thinking,
            authoritative: true,
            snapshot: Some(json!({
                "thinking": { "capability": "unknown" }
            })),
            ..Default::default()
        };
        let step = reduce(&unknown_session, &Event::ChooseThinking("local".into()));
        assert!(step.effects.is_empty());
        assert!(step.session.error.is_some());
    }

    #[test]
    fn retry_state_policy() {
        // While inflight is set, ignored
        let inflight_session = Session {
            inflight: Some(1),
            ..Default::default()
        };
        let step = reduce(&inflight_session, &Event::RetryState);
        assert_eq!(step.session, inflight_session);
        assert!(step.effects.is_empty());

        // While phase is Setup, !setup_failed, and setup_running, ignored
        let running_setup_session = Session {
            phase: Phase::Setup,
            setup_failed: false,
            setup_running: true,
            ..Default::default()
        };
        let step = reduce(&running_setup_session, &Event::RetryState);
        assert_eq!(step.session, running_setup_session);
        assert!(step.effects.is_empty());

        // When setup failed, or state read failed, emits FetchState
        let failed_setup_session = Session {
            phase: Phase::Setup,
            setup_failed: true,
            setup_running: false,
            ..Default::default()
        };
        let step = reduce(&failed_setup_session, &Event::RetryState);
        assert_eq!(step.effects, vec![Effect::FetchState]);
        assert_eq!(step.session.inflight, Some(1));

        let opening_session = Session {
            phase: Phase::Opening,
            ..Default::default()
        };
        let step = reduce(&opening_session, &Event::RetryState);
        assert_eq!(step.effects, vec![Effect::FetchState]);
        assert_eq!(step.session.inflight, Some(1));
    }

    fn load(session: &Session, state: Value) -> Step {
        reduce(
            session,
            &Event::StateLoaded {
                generation: session.inflight.unwrap_or(1),
                result: Ok(state),
            },
        )
    }

    #[test]
    fn painted_ids_are_posted_and_blank_ids_do_not() {
        let mut snapshot = setup_state();
        snapshot["mark"]["state"] = json!("proposed");
        snapshot["mark"]["proposal_id"] = json!("Y");
        snapshot["mark"]["render"] = sample_render();
        snapshot["downloads"]["thinking"]["state"] = json!("downloading");
        snapshot["downloads"]["thinking"]["attempt_id"] = json!("B");
        let session = Session {
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(snapshot),
            ..Default::default()
        };
        let commit = event_from_intent("commit-mark", &json!({ "proposal_id": "X" })).unwrap();
        let step = reduce(&session, &commit);
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::CommitMark {
                proposal_id: "X".into(),
            })]
        );
        let cancel =
            event_from_intent("cancel-thinking-download", &json!({ "attempt_id": "A" })).unwrap();
        let step = reduce(&session, &cancel);
        assert_eq!(
            step.effects,
            vec![Effect::PostAction(SetupAction::CancelThinkingDownload {
                attempt_id: "A".into(),
            })]
        );
        for args in [
            json!({}),
            json!({ "proposal_id": "" }),
            json!({ "proposal_id": "  " }),
        ] {
            let event = event_from_intent("commit-mark", &args).unwrap();
            let step = reduce(&session, &event);
            assert!(step.session.error.is_some());
            assert!(step.effects.is_empty());
            assert_eq!(step.session.generation, session.generation);
        }
        for args in [json!({}), json!({ "attempt_id": " \n" })] {
            let event = event_from_intent("cancel-thinking-download", &args).unwrap();
            let step = reduce(&session, &event);
            assert!(step.session.error.is_some());
            assert!(step.effects.is_empty());
            assert_eq!(step.session.generation, session.generation);
        }
        assert!(event_from_intent("boot", &json!({})).is_err());
    }

    fn rejected_state_keeps_snapshot(bad: Value) {
        let previous = setup_state();
        let session = Session {
            phase: Phase::Folder,
            snapshot: Some(previous.clone()),
            copy: Some(json!({ "kept": true })),
            stored_redirect: Some(APP_HOME_PATH.to_owned()),
            inflight: Some(2),
            ..Default::default()
        };
        let step = load(&session, bad);
        assert_eq!(step.session.snapshot.as_ref(), Some(&previous));
        assert_eq!(step.session.copy, Some(json!({ "kept": true })));
        assert_eq!(step.session.stored_redirect.as_deref(), Some(APP_HOME_PATH));
        assert!(step.effects.is_empty());
        assert!(step.session.error.is_some());
        assert_ne!(step.session.phase, Phase::Home);
    }

    #[test]
    fn inconsistent_setup_state_is_not_admitted() {
        rejected_state_keeps_snapshot(Value::Null);
        let mut wrong = setup_state();
        wrong["schema"] = json!("other");
        rejected_state_keeps_snapshot(wrong);
        let mut missing_mark = setup_state();
        missing_mark.as_object_mut().unwrap().remove("mark");
        rejected_state_keeps_snapshot(missing_mark);
        let mut saved_without_choice = setup_state();
        saved_without_choice["thinking"]["saved"] = json!(true);
        rejected_state_keeps_snapshot(saved_without_choice);
        let mut unsaved_choice = setup_state();
        unsaved_choice["thinking"]["choice"] = json!("local");
        rejected_state_keeps_snapshot(unsaved_choice);
        let mut proposed = setup_state();
        proposed["mark"]["state"] = json!("proposed");
        rejected_state_keeps_snapshot(proposed);
        let mut done_remaining = setup_state();
        done_remaining["done"] = json!(true);
        done_remaining["remaining_required_steps"] = json!(["mark"]);
        rejected_state_keeps_snapshot(done_remaining);
        let mut foreign = setup_state();
        foreign["done"] = json!(true);
        foreign["remaining_required_steps"] = json!([]);
        foreign["redirect"] = json!("https://evil.example/app/home");
        rejected_state_keeps_snapshot(foreign);

        let mut extra = setup_state();
        extra["version"] = json!(3);
        extra["lanes"] = json!(["confidential"]);
        extra["mark"]["state"] = json!("proposed");
        extra["mark"]["proposal_id"] = json!("kept-id");
        extra["mark"]["render"] = sample_render();
        let step = load(
            &Session {
                inflight: Some(1),
                resting: true,
                phase: Phase::Opening,
                ..Default::default()
            },
            extra,
        );
        assert_eq!(step.session.phase, Phase::Mark);
        assert!(step.effects.is_empty());
        assert!(!step.session.resting);
        assert_eq!(
            step.session
                .snapshot
                .as_ref()
                .and_then(|state| state.pointer("/mark/proposal_id"))
                .and_then(Value::as_str),
            Some("kept-id")
        );
    }

    #[test]
    fn reads_do_not_regenerate_mark() {
        let fresh = load(
            &Session {
                inflight: Some(1),
                phase: Phase::Opening,
                ..Default::default()
            },
            setup_state(),
        );
        assert_eq!(fresh.session.phase, Phase::Mark);
        assert!(fresh.effects.is_empty());

        let mut proposed = setup_state();
        proposed["mark"]["state"] = json!("proposed");
        proposed["mark"]["proposal_id"] = json!("p-1");
        proposed["mark"]["render"] = sample_render();
        let step = load(
            &Session {
                inflight: Some(1),
                ..Default::default()
            },
            proposed.clone(),
        );
        assert_eq!(step.session.phase, Phase::Mark);
        assert!(step.effects.is_empty());

        let mut locked = setup_state();
        locked["mark"]["state"] = json!("locked");
        locked["remaining_required_steps"] = json!(["thinking"]);
        let step = load(
            &Session {
                inflight: Some(1),
                ..Default::default()
            },
            locked.clone(),
        );
        assert_eq!(step.session.phase, Phase::Thinking);
        assert!(step.effects.is_empty());

        let mut saved = locked;
        saved["thinking"]["saved"] = json!(true);
        saved["thinking"]["choice"] = json!("later");
        let step = load(
            &Session {
                inflight: Some(1),
                ..Default::default()
            },
            saved,
        );
        assert_eq!(step.session.phase, Phase::Thinking);
        assert!(step.effects.is_empty());

        let session = Session {
            phase: Phase::Mark,
            authoritative: true,
            snapshot: Some(proposed),
            ..Default::default()
        };
        let clicked = reduce(&session, &Event::RegenerateMarkClicked);
        assert_eq!(
            clicked.effects,
            vec![Effect::PostAction(SetupAction::RegenerateMark)]
        );
        let locked_session = Session {
            phase: Phase::Mark,
            snapshot: Some({
                let mut state = setup_state();
                state["mark"]["state"] = json!("locked");
                state
            }),
            ..Default::default()
        };
        let ignored = reduce(&locked_session, &Event::RegenerateMarkClicked);
        assert!(ignored.effects.is_empty());
    }

    #[test]
    fn legacy_complete_and_later_home_keep_one_models_check() {
        let mut legacy = setup_state();
        legacy["done"] = json!(true);
        legacy["remaining_required_steps"] = json!([]);
        let step = load(
            &Session {
                inflight: Some(1),
                phase: Phase::Opening,
                ..Default::default()
            },
            legacy,
        );
        assert_eq!(step.session.phase, Phase::Home);
        assert_eq!(step.browser_effect(), BrowserEffect::None);
        assert!(
            !step
                .effects
                .iter()
                .any(|effect| matches!(effect, Effect::PostAction(_) | Effect::Browser(_)))
        );
        assert!(
            step.effects
                .iter()
                .any(|effect| matches!(effect, Effect::CheckModels { .. }))
        );

        let mut later = setup_state();
        later["done"] = json!(true);
        later["remaining_required_steps"] = json!([]);
        later["downloads"]["speech"]["state"] = json!("complete");
        later["downloads"]["thinking"]["state"] = json!("complete");
        let session = Session {
            phase: Phase::Home,
            models_notice: Some("keep".into()),
            models_pending: true,
            models_generation: 4,
            inflight: Some(1),
            ..Default::default()
        };
        let step = load(&session, later);
        assert_eq!(step.session.phase, Phase::Home);
        assert!(step.effects.is_empty());
        assert_eq!(step.session.models_notice.as_deref(), Some("keep"));
        assert!(step.session.models_pending);
        assert_eq!(step.session.models_generation, 4);
    }

    #[test]
    fn action_errors_refresh_and_keep_the_message() {
        let mut body = setup_state();
        body["mark"]["state"] = json!("proposed");
        body["mark"]["proposal_id"] = json!("Y");
        body["mark"]["render"] = sample_render();
        let session = Session {
            phase: Phase::Thinking,
            inflight: Some(3),
            snapshot: Some(body.clone()),
            ..Default::default()
        };
        for (code, message) in [
            ("start_failed", "could not start"),
            ("proposal_conflict", "conflict"),
        ] {
            let step = reduce(
                &session,
                &Event::ActionCompleted {
                    generation: 3,
                    result: Err(ActionErrorPayload {
                        reason_code: Some(code.into()),
                        message: message.into(),
                        is_transport: false,
                    }),
                },
            );
            assert_eq!(step.effects, vec![Effect::FetchState]);
            assert_eq!(step.session.error.as_deref(), Some(message));
            assert!(!step.effects.iter().any(|effect| matches!(
                effect,
                Effect::PostAction(SetupAction::CommitMark { .. }) | Effect::Browser(_)
            )));
            assert_ne!(step.session.phase, Phase::Home);
            let follow = reduce(
                &step.session,
                &Event::StateLoaded {
                    generation: step.session.inflight.unwrap(),
                    result: Ok(body.clone()),
                },
            );
            assert_eq!(follow.session.error.as_deref(), Some(message));
            assert_ne!(follow.session.phase, Phase::Home);
        }
    }

    #[test]
    fn only_setup_effects_wait_for_a_shared_route() {
        assert!(needs_setup_route(&Effect::FetchState));
        assert!(!needs_setup_route(&Effect::CheckModels { generation: 3 }));
        assert!(!needs_setup_route(&Effect::Browser(
            BrowserEffect::OpenHome
        )));
        assert!(!needs_setup_route(&Effect::Browser(
            BrowserEffect::OpenBackup
        )));
        assert_eq!(home_url(5016), "http://127.0.0.1:5016/app/home");

        let mut session = Session {
            phase: Phase::Opening,
            task_installed: true,
            inflight: Some(4),
            busy: true,
            ..Default::default()
        };
        route_unavailable(&mut session, &[Effect::FetchState]);
        assert!(session.error.is_some());
        assert!(session.resting);
        assert_ne!(session.phase, Phase::Home);
        assert!(!session.busy);
        assert!(session.inflight.is_none());
        assert_eq!(view(&session)["resting"], true);
    }

    #[test]
    fn models_retry_does_not_start_a_second_flight() {
        let first = reduce(&Session::default(), &Event::RetryModelsInstallClicked);
        assert_eq!(first.effects, vec![Effect::InstallModels { generation: 1 }]);
        assert!(first.session.models_pending);
        let second = reduce(&first.session, &Event::RetryModelsInstallClicked);
        assert!(second.effects.is_empty());
        assert_eq!(
            second.session.models_generation,
            first.session.models_generation
        );
    }

    #[test]
    fn execution_order_replies_before_effects() {
        let items = execution_order(&[Effect::FetchCopy, Effect::FetchState]);
        assert_eq!(
            items,
            vec![
                TurnItem::Reply,
                TurnItem::Effect(Effect::FetchCopy),
                TurnItem::Effect(Effect::FetchState),
            ]
        );
    }

    #[test]
    fn view_step_follows_the_setup_sequence() {
        for (phase, step) in [
            (Phase::Welcome, Some(1)),
            (Phase::SignIn, Some(1)),
            (Phase::Folder, Some(2)),
            (Phase::Mark, Some(3)),
            (Phase::Thinking, Some(4)),
            (Phase::Home, None),
            (Phase::Opening, None),
            (Phase::Setup, None),
        ] {
            let session = Session {
                phase,
                ..Default::default()
            };
            assert_eq!(view(&session)["step"], json!(step));
        }
    }

    #[test]
    fn view_thinking_download_bytes() {
        let session = Session::default();
        assert_eq!(view(&session)["thinking_download_bytes"], Value::Null);

        let session = Session {
            snapshot: Some(json!({"thinking": {"download_bytes": 1500000}})),
            ..Default::default()
        };
        assert_eq!(view(&session)["thinking_download_bytes"], json!(1500000));

        let session = Session {
            snapshot: Some(json!({"thinking": {}})),
            ..Default::default()
        };
        assert_eq!(view(&session)["thinking_download_bytes"], Value::Null);

        let session = Session {
            snapshot: Some(json!({"thinking": {"download_bytes": "nope"}})),
            ..Default::default()
        };
        assert_eq!(view(&session)["thinking_download_bytes"], Value::Null);
    }

    #[test]
    fn reply_is_issued_before_effects_run() {
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let rendered = json!({ "phase": "home" });
        let effects = vec![Effect::FetchState];
        execute_turn(
            rendered,
            &effects,
            |_val| log.borrow_mut().push("reply"),
            |_eff| log.borrow_mut().push("effect"),
        );
        assert_eq!(*log.borrow(), vec!["reply", "effect"]);
    }

    #[test]
    fn convey_dispatch_matrix_and_port_rules() {
        // setup GET /init/api/state and POST /init/api/action with status None and renderer Some(5015), Some(80), Some(0), and None are Unanswered.
        for method in ["GET", "POST"] {
            let path = if method == "GET" {
                "/init/api/state"
            } else {
                "/init/api/action"
            };
            for renderer in [Some(5015), Some(80), Some(0), None] {
                assert_eq!(
                    convey_dispatch(method, path, renderer, None),
                    ConveyDispatch::Unanswered
                );
            }
        }
        // Status Some(5016) with renderer Some(5015) is Use(Some(5016)).
        assert_eq!(
            convey_dispatch("GET", "/init/api/state", Some(5015), Some(5016)),
            ConveyDispatch::Use(Some(5016))
        );
        assert_eq!(
            convey_dispatch("POST", "/init/api/action", Some(5015), Some(5016)),
            ConveyDispatch::Use(Some(5016))
        );
        // Settings GET and devices routes with renderer None are Use(None).
        assert_eq!(
            convey_dispatch("GET", "/app/settings/api/config", None, None),
            ConveyDispatch::Use(None)
        );
        assert_eq!(
            convey_dispatch("GET", "/app/network/api/devices", None, None),
            ConveyDispatch::Use(None)
        );
        // Renderer Some(5016) on those routes is Use(Some(5016)).
        assert_eq!(
            convey_dispatch("GET", "/app/settings/api/config", Some(5016), None),
            ConveyDispatch::Use(Some(5016))
        );
        assert_eq!(
            convey_dispatch("GET", "/app/network/api/devices", Some(5016), None),
            ConveyDispatch::Use(Some(5016))
        );
        // A path with ? or .. is Rejected.
        assert_eq!(
            convey_dispatch("GET", "/init/api/state?q=1", Some(5015), Some(5016)),
            ConveyDispatch::Rejected
        );
        assert_eq!(
            convey_dispatch(
                "GET",
                "/app/settings/api/config/../evil",
                Some(5015),
                Some(5016)
            ),
            ConveyDispatch::Rejected
        );
    }

    #[test]
    fn authority_bit_blocks_mutations_and_recovers_on_admitted_refresh() {
        // Include a negative bytes_done and a fractional download_bytes as malformed.
        let mut bad_bytes_done = setup_state();
        bad_bytes_done["downloads"]["speech"]["bytes_done"] = json!(-1);
        assert!(admit_setup_state(&bad_bytes_done).is_err());

        let mut bad_download_bytes = setup_state();
        bad_download_bytes["thinking"]["download_bytes"] = json!(12.5);
        assert!(admit_setup_state(&bad_download_bytes).is_err());

        // valid state sets authority true
        let mut valid_state = setup_state();
        valid_state["mark"]["state"] = json!("proposed");
        valid_state["mark"]["proposal_id"] = json!("prop-1");
        valid_state["mark"]["render"] = sample_render();

        let session = Session {
            inflight: Some(1),
            phase: Phase::Mark,
            ..Default::default()
        };
        let step = reduce(
            &session,
            &Event::StateLoaded {
                generation: 1,
                result: Ok(valid_state.clone()),
            },
        );
        let mut session = step.session;
        assert!(session.authoritative);

        // transport error or malformed state clears authority
        session.inflight = Some(2);
        let step = reduce(
            &session,
            &Event::StateLoaded {
                generation: 2,
                result: Err("transport failure".into()),
            },
        );
        session = step.session;
        assert!(!session.authoritative);

        // each of the seven mutations has no effects
        let m1 = reduce(&session, &Event::RegenerateMarkClicked);
        assert!(m1.effects.is_empty());

        let m2 = reduce(
            &session,
            &Event::CommitMarkClicked {
                proposal_id: "prop-1".into(),
            },
        );
        assert!(m2.effects.is_empty());

        let mut thinking_session = session.clone();
        thinking_session.phase = Phase::Thinking;
        let m3 = reduce(&thinking_session, &Event::ChooseThinking("local".into()));
        assert!(m3.effects.is_empty());

        let m4 = reduce(&thinking_session, &Event::StartThinkingDownloadClicked);
        assert!(m4.effects.is_empty());

        let m5 = reduce(
            &thinking_session,
            &Event::CancelThinkingDownloadClicked {
                attempt_id: "att-1".into(),
            },
        );
        assert!(m5.effects.is_empty());

        let m6 = reduce(&session, &Event::RetrySpeechDownloadClicked);
        assert!(m6.effects.is_empty());

        let m7 = reduce(
            &thinking_session,
            &Event::FinalizeClicked { timezone: None },
        );
        assert!(m7.effects.is_empty());

        // RetryState emits FetchState
        let step = reduce(&session, &Event::RetryState);
        assert_eq!(step.effects, vec![Effect::FetchState]);
        let load_gen = step.session.inflight.unwrap();

        // valid state restores authority and does not emit save/commit/finalize
        let step = reduce(
            &step.session,
            &Event::StateLoaded {
                generation: load_gen,
                result: Ok(valid_state.clone()),
            },
        );
        session = step.session;
        assert!(session.authoritative);
        assert!(
            !step
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_)))
        );

        // one new click emits its effect (empty effect list on recovered click fails test)
        let click_step = reduce(&session, &Event::RegenerateMarkClicked);
        assert_eq!(
            click_step.effects,
            vec![Effect::PostAction(SetupAction::RegenerateMark)]
        );

        // Action-error text remains after a successful follow-up load and after a failed follow-up load
        session.inflight = Some(10);
        let action_err_step = reduce(
            &session,
            &Event::ActionCompleted {
                generation: 10,
                result: Err(ActionErrorPayload {
                    reason_code: Some("err_code".into()),
                    message: "action failed detail".into(),
                    is_transport: false,
                }),
            },
        );
        session = action_err_step.session;
        assert_eq!(session.error.as_deref(), Some("action failed detail"));
        assert_eq!(action_err_step.effects, vec![Effect::FetchState]);

        let success_load = reduce(
            &session,
            &Event::StateLoaded {
                generation: session.inflight.unwrap(),
                result: Ok(valid_state),
            },
        );
        assert_eq!(
            success_load.session.error.as_deref(),
            Some("action failed detail")
        );

        let failed_load = reduce(
            &session,
            &Event::StateLoaded {
                generation: session.inflight.unwrap(),
                result: Err("failed load".into()),
            },
        );
        assert_eq!(
            failed_load.session.error.as_deref(),
            Some("action failed detail")
        );

        // Include legacy done: true, unsaved thinking, choice null, render null: phase Home, no PostAction, no Browser
        let mut legacy = setup_state();
        legacy["done"] = json!(true);
        legacy["remaining_required_steps"] = json!([]);
        legacy["thinking"]["saved"] = json!(false);
        legacy["thinking"]["choice"] = Value::Null;
        // render is null in setup_state()
        let leg_session = Session {
            inflight: Some(20),
            ..Default::default()
        };
        let leg_step = reduce(
            &leg_session,
            &Event::StateLoaded {
                generation: 20,
                result: Ok(legacy),
            },
        );
        assert_eq!(leg_step.session.phase, Phase::Home);
        assert!(
            !leg_step
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_) | Effect::Browser(_)))
        );
    }

    #[test]
    fn models_admission_serializes_checks_and_installs_through_reduce() {
        // install in flight, then RequestModelsCheck twice and a not-yet-home done load:
        // generation unchanged, no extra effect, notice unchanged.
        let mut session = Session {
            phase: Phase::Opening,
            models_generation: 1,
            models_pending: true,
            models_notice: Some("current notice".into()),
            ..Default::default()
        };

        let step1 = reduce(&session, &Event::RequestModelsCheck);
        assert!(step1.effects.is_empty());
        assert_eq!(step1.session.models_generation, 1);
        assert_eq!(
            step1.session.models_notice.as_deref(),
            Some("current notice")
        );

        let step2 = reduce(&step1.session, &Event::RequestModelsCheck);
        assert!(step2.effects.is_empty());
        assert_eq!(step2.session.models_generation, 1);

        session = step2.session;
        session.inflight = Some(5);

        let mut done_state = setup_state();
        done_state["done"] = json!(true);
        done_state["remaining_required_steps"] = json!([]);
        let step_done = reduce(
            &session,
            &Event::StateLoaded {
                generation: 5,
                result: Ok(done_state),
            },
        );
        assert_eq!(step_done.session.phase, Phase::Home);
        assert_eq!(
            step_done.effects,
            vec![Effect::ObserveReceipt {
                generation: step_done.session.generation,
            }]
        );
        assert_eq!(step_done.session.models_generation, 1);
        assert_eq!(
            step_done.session.models_notice.as_deref(),
            Some("current notice")
        );
        session = step_done.session;

        // Stale completion does not emit check
        let stale = reduce(
            &session,
            &Event::ModelsInstallFinished {
                generation: 0,
                result: Ok(()),
            },
        );
        assert!(stale.effects.is_empty());
        assert_eq!(stale.session.models_generation, 1);
        assert!(stale.session.models_pending);

        // Install completion for that generation emits one check
        let install_done = reduce(
            &session,
            &Event::ModelsInstallFinished {
                generation: 1,
                result: Ok(()),
            },
        );
        assert_eq!(
            install_done.effects,
            vec![Effect::CheckModels { generation: 2 }]
        );
        assert_eq!(install_done.session.models_generation, 2);
        assert!(install_done.session.models_pending);
        assert_eq!(
            install_done.session.models_notice.as_deref(),
            Some("current notice")
        );
        session = install_done.session;

        // Check in flight ignores repeated RequestModelsCheck
        let repeat_check = reduce(&session, &Event::RequestModelsCheck);
        assert!(repeat_check.effects.is_empty());
        assert_eq!(repeat_check.session.models_generation, 2);

        // Check Err keeps the text
        let check_err = reduce(
            &session,
            &Event::ModelsCheckFinished {
                generation: 2,
                result: Err("model check failure msg".into()),
            },
        );
        assert_eq!(
            check_err.session.models_notice.as_deref(),
            Some("model check failure msg")
        );
        assert!(!check_err.session.models_pending);
        session = check_err.session;

        // RetryModelsInstallClicked then admits one install
        let retry_install = reduce(&session, &Event::RetryModelsInstallClicked);
        assert_eq!(
            retry_install.effects,
            vec![Effect::InstallModels { generation: 3 }]
        );
        assert_eq!(retry_install.session.models_generation, 3);
        assert!(retry_install.session.models_pending);

        // Finish install and check Ok clears notice
        let install_finish = reduce(
            &retry_install.session,
            &Event::ModelsInstallFinished {
                generation: 3,
                result: Ok(()),
            },
        );
        assert_eq!(
            install_finish.effects,
            vec![Effect::CheckModels { generation: 4 }]
        );

        let check_ok = reduce(
            &install_finish.session,
            &Event::ModelsCheckFinished {
                generation: 4,
                result: Ok(()),
            },
        );
        assert_eq!(check_ok.session.models_notice, None);
        assert!(!check_ok.session.models_pending);
    }

    #[test]
    fn stopped_opening_reconciles_without_a_setup_write() {
        // Opening session, RetryState emits only FetchState
        let session = Session {
            phase: Phase::Opening,
            ..Default::default()
        };
        let step = reduce(&session, &Event::RetryState);
        assert_eq!(step.effects, vec![Effect::FetchState]);
        let load_gen = step.session.inflight.unwrap();

        // Admitted not-done state lands on Mark or Thinking
        let not_done_mark = setup_state();
        let step_mark = reduce(
            &step.session,
            &Event::StateLoaded {
                generation: load_gen,
                result: Ok(not_done_mark),
            },
        );
        assert_eq!(step_mark.session.phase, Phase::Mark);
        assert!(
            !step_mark
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_) | Effect::Browser(_)))
        );

        let mut not_done_thinking = setup_state();
        not_done_thinking["mark"]["state"] = json!("locked");
        not_done_thinking["remaining_required_steps"] = json!(["thinking"]);
        let step_thinking = reduce(
            &step.session,
            &Event::StateLoaded {
                generation: load_gen,
                result: Ok(not_done_thinking),
            },
        );
        assert_eq!(step_thinking.session.phase, Phase::Thinking);
        assert!(
            !step_thinking
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_) | Effect::Browser(_)))
        );

        // Admitted done lands on Home. Neither emits PostAction or Browser.
        let mut done_state = setup_state();
        done_state["done"] = json!(true);
        done_state["remaining_required_steps"] = json!([]);
        let step_home = reduce(
            &step.session,
            &Event::StateLoaded {
                generation: load_gen,
                result: Ok(done_state),
            },
        );
        assert_eq!(step_home.session.phase, Phase::Home);
        assert!(
            !step_home
                .effects
                .iter()
                .any(|e| matches!(e, Effect::PostAction(_) | Effect::Browser(_)))
        );
    }
    #[test]
    fn status_failure_revokes_authority_until_new_state_and_owner_click() {
        let mut session = Session::default();
        let mut effects = vec![];
        let mut state = setup_state();
        state["mark"]["state"] = json!("locked");
        apply_snapshot(&mut session, &mut effects, &state);
        let mut pending = reduce(&session, &Event::RetryState);
        route_unavailable(&mut pending.session, &pending.effects);
        assert!(!pending.session.authoritative);
        assert_eq!(view(&pending.session)["retry_read"], true);
        assert!(
            reduce(&pending.session, &Event::ChooseThinking("local".into()))
                .effects
                .is_empty()
        );
        assert!(
            reduce(&pending.session, &Event::FinalizeClicked { timezone: None })
                .effects
                .is_empty()
        );
        let retry = reduce(&pending.session, &Event::RetryState);
        assert_eq!(retry.effects, vec![Effect::FetchState]);
        assert_eq!(view(&retry.session)["retry_read"], false);
        let failed = reduce(
            &retry.session,
            &Event::StateLoaded {
                generation: retry.session.inflight.unwrap(),
                result: Err("transport interrupted".to_owned()),
            },
        );
        assert_eq!(view(&failed.session)["retry_read"], true);
        let retry = reduce(&failed.session, &Event::RetryState);
        let recovered = reduce(
            &retry.session,
            &Event::StateLoaded {
                generation: retry.session.inflight.unwrap(),
                result: Ok(state),
            },
        );
        assert!(recovered.session.authoritative);
        assert_eq!(view(&recovered.session)["retry_read"], false);
        assert!(recovered.effects.is_empty());
        assert!(matches!(
            reduce(
                &recovered.session,
                &Event::ContinueThinking {
                    choice: "local".into(),
                    timezone: None,
                }
            )
            .effects
            .as_slice(),
            [Effect::PostAction(SetupAction::SaveThinking { .. })]
        ));
    }

    #[test]
    fn first_mark_intent_preserves_existing_proposals_and_refresh_is_read_only() {
        for mark in ["unavailable", "proposed", "locked"] {
            let mut state = setup_state();
            state["mark"]["state"] = json!(mark);
            if mark != "unavailable" {
                state["mark"]["proposal_id"] = json!("existing-proposal");
                state["mark"]["render"] = sample_render();
            }
            let existing = Session {
                initial_mark_pending: true,
                inflight: Some(1),
                ..Default::default()
            };
            let loaded = reduce(
                &existing,
                &Event::StateLoaded {
                    generation: 1,
                    result: Ok(state.clone()),
                },
            );
            if mark == "unavailable" {
                assert!(matches!(
                    loaded.effects.as_slice(),
                    [Effect::PostAction(SetupAction::RegenerateMark)]
                ));
            } else {
                assert!(loaded.effects.is_empty());
            }
            let ordinary = Session {
                inflight: Some(1),
                ..Default::default()
            };
            let read = reduce(
                &ordinary,
                &Event::StateLoaded {
                    generation: 1,
                    result: Ok(state),
                },
            );
            assert!(read.effects.is_empty());
            assert!(!read.session.initial_mark_pending);
        }
    }

    #[test]
    fn continue_intent_stops_on_error_stale_malformed_or_changed_selection() {
        let mut initial = setup_state();
        initial["mark"]["state"] = json!("locked");
        let mut session = Session::default();
        apply_snapshot(&mut session, &mut vec![], &initial);
        let saving = reduce(
            &session,
            &Event::ContinueThinking {
                choice: "later".into(),
                timezone: None,
            },
        );
        let generation = saving.session.inflight.unwrap();
        let mut saved = initial.clone();
        saved["thinking"]["saved"] = json!(true);
        saved["thinking"]["choice"] = json!("later");
        saved["remaining_required_steps"] = json!([]);
        let stale = reduce(
            &saving.session,
            &Event::ActionCompleted {
                generation: generation + 1,
                result: Ok(saved.clone()),
            },
        );
        assert!(stale.effects.is_empty());
        assert_eq!(stale.session, saving.session);
        let mut changed = saved.clone();
        changed["thinking"]["choice"] = json!("byo");
        for response in [json!({}), changed] {
            let stopped = reduce(
                &saving.session,
                &Event::ActionCompleted {
                    generation,
                    result: Ok(response),
                },
            );
            assert!(stopped.effects.is_empty());
            assert!(stopped.session.continue_after_save.is_none());
        }
        let failed = reduce(
            &saving.session,
            &Event::ActionCompleted {
                generation,
                result: Err(ActionErrorPayload {
                    reason_code: None,
                    message: "save refused".into(),
                    is_transport: true,
                }),
            },
        );
        assert!(failed.session.continue_after_save.is_none());
        assert_eq!(failed.effects, vec![Effect::FetchState]);
        let reconciled = reduce(
            &failed.session,
            &Event::StateLoaded {
                generation: failed.session.inflight.unwrap(),
                result: Ok(saved.clone()),
            },
        );
        assert!(reconciled.effects.is_empty());
        let complete = reduce(
            &saving.session,
            &Event::ActionCompleted {
                generation,
                result: Ok(saved),
            },
        );
        assert_eq!(
            complete.effects,
            vec![Effect::RecordPending {
                generation: complete.session.inflight.unwrap(),
                timezone: None,
            }]
        );
    }

    #[test]
    fn empty_or_stripped_glyphs_never_admit_a_mark() {
        for svg in [
            "<path/>",
            "<path d=\"\"/>",
            "<path d=\"M0 0\"/>",
            "<circle/>",
            "<rect width=\"0\" height=\"1\"/>",
            "<script>draw</script>",
            "<path",
        ] {
            let mut render = sample_render();
            render["icon1"]["svg"] = json!(svg);
            assert!(admit_mark_render(&render).is_err(), "{svg}");
        }
        assert!(admit_mark_render(&sample_render()).is_ok());
    }
    #[test]
    fn matching_saved_local_continues_without_rechecking_current_capability() {
        for capability in ["blocked", "unknown"] {
            let mut state = setup_state();
            state["mark"]["state"] = json!("locked");
            state["thinking"]["saved"] = json!(true);
            state["thinking"]["choice"] = json!("local");
            state["thinking"]["capability"] = json!(capability);
            state["remaining_required_steps"] = json!([]);
            state["downloads"]["thinking"]["state"] = json!("error");
            state["downloads"]["thinking"]["error"] =
                json!({"code": "download_failed", "detail": "download failed"});
            let mut session = Session::default();
            apply_snapshot(&mut session, &mut vec![], &state);
            assert!(session.authoritative);
            let continued = reduce(
                &session,
                &Event::ContinueThinking {
                    choice: "local".into(),
                    timezone: None,
                },
            );
            assert_eq!(
                continued.effects,
                vec![Effect::RecordPending {
                    generation: continued.session.inflight.unwrap(),
                    timezone: None,
                }]
            );
            assert!(continued.session.continue_after_save.is_none());
            let mut other_saved = state;
            other_saved["thinking"]["choice"] = json!("byo");
            apply_snapshot(&mut session, &mut vec![], &other_saved);
            let refused = reduce(
                &session,
                &Event::ContinueThinking {
                    choice: "local".into(),
                    timezone: None,
                },
            );
            assert!(refused.effects.is_empty());
        }
    }
    #[test]
    fn unchanged_catalog_geometry_is_admitted_including_implicit_lines() {
        let catalog: std::collections::BTreeMap<String, String> = serde_json::from_str(
            include_str!("../../solstone-core-sol-link/assets/mark_assets/glyphs.json"),
        )
        .unwrap();
        assert!(catalog.contains_key("drum"));
        for (name, svg) in catalog {
            assert!(svg_has_geometry(&svg), "catalog glyph rejected: {name}");
        }
        for path in ["m2 2 8 8", "m22 2-8 8", "M20 4 8.12 15.88"] {
            assert!(path_has_geometry(path), "{path}");
        }
        assert!(!path_has_geometry("M0 0"));
        assert!(!path_has_geometry("M0 0L"));
    }

    #[test]
    fn pending_continuation_before_finalize_and_receipt_browser() {
        let mut state = setup_state();
        state["mark"]["state"] = json!("locked");
        state["mark"]["render"] = sample_render();
        state["thinking"]["saved"] = json!(true);
        state["thinking"]["choice"] = json!("local");
        state["remaining_required_steps"] = json!([]);
        let mut session = Session::default();
        apply_snapshot(&mut session, &mut vec![], &state);
        assert_eq!(session.phase, Phase::Thinking);
        assert!(session.authoritative);

        let finalize = reduce(
            &session,
            &Event::FinalizeClicked {
                timezone: Some("America/Denver".into()),
            },
        );
        assert_eq!(finalize.browser_effect(), BrowserEffect::None);
        let generation = finalize.session.inflight.unwrap();
        assert_eq!(
            finalize.effects,
            vec![Effect::RecordPending {
                generation,
                timezone: Some("America/Denver".into()),
            }]
        );

        let pending_err = reduce(
            &finalize.session,
            &Event::PendingRecorded {
                generation,
                timezone: Some("America/Denver".into()),
                result: Err("disk full".into()),
            },
        );
        assert_eq!(pending_err.session.phase, Phase::Thinking);
        assert!(pending_err.effects.is_empty());
        assert!(pending_err.session.inflight.is_none());
        assert!(pending_err.session.error.is_some());

        let pending_ok = reduce(
            &finalize.session,
            &Event::PendingRecorded {
                generation,
                timezone: Some("America/Denver".into()),
                result: Ok(()),
            },
        );
        assert_eq!(pending_ok.browser_effect(), BrowserEffect::None);
        assert_eq!(
            pending_ok.effects,
            vec![Effect::PostAction(SetupAction::Finalize {
                timezone: Some("America/Denver".into()),
            })]
        );

        let mut boot_session = Session::default();
        let mut boot_effects = Vec::new();
        let mut uninstalled_state = setup_state();
        uninstalled_state["task_installed"] = json!(false);
        apply_snapshot(&mut boot_session, &mut boot_effects, &uninstalled_state);
        let boot_step = Step {
            session: boot_session,
            effects: boot_effects,
        };
        assert_eq!(boot_step.browser_effect(), BrowserEffect::None);
        assert!(
            !boot_step
                .effects
                .iter()
                .any(|e| matches!(e, Effect::ContinueInSolstone { .. }))
        );

        let mut home_session = Session::default();
        let mut home_effects = Vec::new();
        let mut done_state = setup_state();
        done_state["done"] = json!(true);
        done_state["remaining_required_steps"] = json!([]);
        apply_snapshot(&mut home_session, &mut home_effects, &done_state);
        let home_step = Step {
            session: home_session.clone(),
            effects: home_effects.clone(),
        };
        assert_eq!(home_step.session.phase, Phase::Home);
        assert_eq!(home_step.browser_effect(), BrowserEffect::None);
        assert!(home_effects.contains(&Effect::ObserveReceipt {
            generation: home_session.generation,
        }));

        let shown = reduce(&home_session, &Event::HomeShown);
        assert_eq!(
            shown.effects,
            vec![Effect::ObserveReceipt {
                generation: home_session.generation,
            }]
        );

        let cont = reduce(&home_session, &Event::ContinueInSolstone);
        let cont_gen = cont.session.inflight.unwrap();
        assert_eq!(
            cont.effects,
            vec![Effect::ContinueInSolstone {
                generation: cont_gen,
            }]
        );

        let stale = reduce(
            &cont.session,
            &Event::ContinueFinished {
                generation: cont_gen + 999,
                outcome: ContinueOutcome::Published,
            },
        );
        assert_eq!(stale.session.inflight, Some(cont_gen));
        assert!(!stale.session.continuation_pending);

        let published = reduce(
            &cont.session,
            &Event::ContinueFinished {
                generation: cont_gen,
                outcome: ContinueOutcome::Published,
            },
        );
        assert_eq!(published.browser_effect(), BrowserEffect::None);
        assert!(published.session.continuation_pending);
        assert!(published.session.inflight.is_none());

        let observed_false = reduce(
            &published.session,
            &Event::ContinuationObserved {
                generation: published.session.generation,
                pending: false,
            },
        );
        assert!(!observed_false.session.continuation_pending);
        let v = view(&observed_false.session);
        assert_eq!(v["phase"], "home");
        assert!(v["step"].is_null());
        assert_eq!(v["continuation_pending"], false);

        let cont_again = reduce(&observed_false.session, &Event::ContinueInSolstone);
        assert_eq!(
            cont_again.effects,
            vec![Effect::ContinueInSolstone {
                generation: cont_again.session.inflight.unwrap(),
            }]
        );

        let dl_home = reduce(&home_session, &Event::DownloadSolstoneClicked);
        assert_eq!(dl_home.effects, vec![Effect::OpenSolstoneDownload]);
        assert_eq!(dl_home.browser_effect(), BrowserEffect::None);

        let dl_off_home = reduce(&session, &Event::DownloadSolstoneClicked);
        assert!(dl_off_home.effects.is_empty());
    }

    #[test]
    fn begin_new_journal_stays_in_setup_across_boot_and_exposes_journal_path() {
        let mut session = Session {
            phase: Phase::Home,
            task_installed: true,
            copy: Some(json!({})),
            ..Session::default()
        };
        let step = reduce(
            &session,
            &Event::BeginNewJournal {
                default_folder: PathBuf::from(r"C:\Users\o\journal-2"),
            },
        );
        session = step.session;
        assert_eq!(session.phase, Phase::Folder);
        assert!(session.creating_new_journal);
        assert!(session.inflight.is_none());
        assert!(step.effects.is_empty());
        let rendered = view(&session);
        assert_eq!(rendered["creating_new_journal"], json!(true));
        assert_eq!(rendered["journal_path"], json!(r"C:\Users\o\journal-2"));

        // Boot with task_installed=true does not bounce out of new-journal setup.
        let boot = reduce(
            &session,
            &Event::Boot {
                task_installed: true,
            },
        );
        assert_eq!(boot.session.phase, Phase::Folder);
        assert!(boot.session.creating_new_journal);
        assert!(boot.effects.is_empty());

        let checking = reduce(&session, &Event::StartSetup).session;
        let rejected = reduce(
            &checking,
            &Event::SetupFolderRejected {
                generation: checking.generation,
                message: "overlaps".to_owned(),
            },
        );
        assert_eq!(rejected.session.phase, Phase::Folder);
        assert!(rejected.session.creating_new_journal);
        assert_eq!(rejected.session.error.as_deref(), Some("overlaps"));
    }

    fn finished_state(redirect: &str) -> Value {
        let mut state = setup_state();
        state["done"] = json!(true);
        state["redirect"] = json!(redirect);
        state["remaining_required_steps"] = json!([]);
        state["mark"] = json!({
            "state": "locked",
            "proposal_id": null,
            "render": sample_render(),
        });
        state["thinking"]["saved"] = json!(true);
        state["thinking"]["choice"] = json!("later");
        state
    }

    /// The two ways a finished journal reaches the app: it was finished before
    /// the app started, or a restore in the browser finished it meanwhile.
    fn finished_by_launch_and_by_restore(redirect: &str) -> [Session; 2] {
        let booted = reduce(
            &Session::default(),
            &Event::Boot {
                task_installed: true,
            },
        )
        .session;
        let launched = reduce(
            &booted,
            &Event::StateLoaded {
                generation: booted.inflight.unwrap(),
                result: Ok(finished_state(redirect)),
            },
        )
        .session;
        let waiting = Session {
            generation: 5,
            phase: Phase::Mark,
            authoritative: true,
            waiting_for_restore: true,
            snapshot: Some(setup_state()),
            ..Session::default()
        };
        let restored = reduce(
            &waiting,
            &Event::RestoreStateObserved {
                generation: 5,
                state: finished_state(redirect),
            },
        )
        .session;
        [launched, restored]
    }

    #[test]
    fn a_finished_journal_opens_the_page_it_names() {
        for (redirect, effect) in [
            ("/app/home", BrowserEffect::OpenHome),
            ("/app/backup/", BrowserEffect::OpenBackup),
        ] {
            assert_eq!(effect.journal_path(), Some(redirect));
            for session in finished_by_launch_and_by_restore(redirect) {
                assert_eq!(session.phase, Phase::Home, "{redirect}");
                assert!(session.authoritative, "{redirect}");
                assert_eq!(session.error, None, "{redirect}");
                assert_eq!(view(&session)["destination_rejected"], false, "{redirect}");

                let mut opened = reduce(&session, &Event::OpenJournalClicked);
                assert_eq!(opened.effects, vec![Effect::Browser(effect)], "{redirect}");
                assert_eq!(opened.session.error, None, "{redirect}");
                // A page that didn't open is asked for again. One that did leads home from then on.
                assert!(
                    reduce(&opened.session, &Event::OpenJournalClicked)
                        .effects
                        .is_empty()
                );
                let failure = reduce(
                    &opened.session,
                    &Event::PageDispatched {
                        watch: opened.session.page_watch,
                        opened: effect,
                        result: Err("mint failed".into()),
                    },
                )
                .session;
                assert_eq!(view(&failure)["page_error"], "mint failed");
                let again = reduce(&failure, &Event::OpenJournalClicked);
                assert_eq!(again.effects, vec![Effect::Browser(effect)], "{redirect}");
                let dispatched = |watch| Event::PageDispatched {
                    watch,
                    opened: effect,
                    result: Ok(true),
                };
                assert_eq!(
                    reduce(&again.session, &dispatched(opened.session.page_watch)).session,
                    again.session
                );
                opened.session =
                    reduce(&again.session, &dispatched(again.session.page_watch)).session;
                assert_eq!(view(&opened.session)["page_pending"], true);
                assert!(view(&opened.session)["page_error"].is_null());
                assert_eq!(
                    reduce(&opened.session, &Event::OpenJournalClicked).effects,
                    vec![Effect::Browser(BrowserEffect::OpenHome)],
                    "{redirect}"
                );
            }
        }
    }

    #[test]
    fn the_newest_page_decides_whether_home_says_it_never_opened() {
        let home = Session {
            phase: Phase::Home,
            stored_redirect: Some(APP_HOME_PATH.into()),
            ..Session::default()
        };
        let shown = |session: &Session| view(session)["page_never_opened"] == json!(true);
        let word = |session: &Session, watch: u64, never_opened: bool| {
            let event = Event::JournalPageWatched {
                watch,
                never_opened,
            };
            let step = reduce(session, &event);
            // Nothing opens because of what a watcher says.
            assert!(step.effects.is_empty());
            step.session
        };

        let first = reduce(&home, &Event::OpenJournalClicked).session;
        assert!(!shown(&first));
        let missed = word(&first, first.page_watch, true);
        assert!(shown(&missed));
        // A slow first tab arrives after all.
        assert!(!shown(&word(&missed, missed.page_watch, false)));

        // Pressing again takes the notice away, and the older watch has no say.
        let second = reduce(&missed, &Event::OpenJournalClicked);
        assert_eq!(second.browser_effect(), BrowserEffect::OpenHome);
        assert!(!shown(&second.session));
        assert!(!shown(&word(&second.session, first.page_watch, true)));
        assert!(shown(&word(
            &second.session,
            second.session.page_watch,
            true
        )));

        // What else home is doing doesn't end the watch.
        for event in [Event::Refresh, Event::RetryState, Event::ContinueInSolstone] {
            let busy = reduce(&first, &event).session;
            assert!(shown(&word(&busy, first.page_watch, true)), "{event:?}");
        }

        // It is home's to say, and it doesn't follow the window to another journal.
        let elsewhere = Session {
            phase: Phase::Setup,
            ..missed.clone()
        };
        assert!(!shown(&elsewhere));
        let left = reduce(
            &missed,
            &Event::BeginNewJournal {
                default_folder: "C:\\journal-2".into(),
            },
        )
        .session;
        assert!(!left.page_never_opened);
        assert!(!word(&left, first.page_watch, true).page_never_opened);
        let switched = reduce(
            &missed,
            &Event::SwitchedJournal {
                journal: "C:/new".into(),
                task_installed: true,
            },
        );
        assert_eq!(switched.effects, [Effect::FetchState]);
        assert_eq!(
            word(&switched.session, first.page_watch, true),
            switched.session
        );
        assert!(switched.session.stored_redirect.is_none());
    }

    #[test]
    fn a_restores_page_that_never_opened_is_asked_for_again() {
        for session in finished_by_launch_and_by_restore("/app/backup/") {
            let mut opened = reduce(&session, &Event::OpenJournalClicked).session;
            journal_page_opened(&mut opened, BrowserEffect::OpenBackup);
            let watch = opened.page_watch;
            let word = |session: &Session, never_opened: bool| {
                let event = Event::JournalPageWatched {
                    watch,
                    never_opened,
                };
                reduce(session, &event).session
            };
            let next_page =
                |session: &Session| reduce(session, &Event::OpenJournalClicked).browser_effect();
            let missed = word(&opened, true);
            assert_eq!(next_page(&missed), BrowserEffect::OpenBackup);
            // A late browser lands on home, so this page is still to be shown.
            let late = word(&missed, false);
            assert!(!late.page_never_opened);
            assert_eq!(next_page(&late), BrowserEffect::OpenBackup);
        }
    }

    #[test]
    fn a_finished_journal_opens_no_other_page() {
        for redirect in [
            "https://evil.example/app/backup/",
            "//evil.example/app/backup/",
            "/app/backup",
            "/app/backup/../home",
            "/app/backup/?x=1",
            "/app/home/",
            "",
        ] {
            assert!(admit_setup_state(&finished_state(redirect)).is_err());
            for session in finished_by_launch_and_by_restore(redirect) {
                assert_ne!(session.phase, Phase::Home, "{redirect}");
                assert_eq!(session.stored_redirect, None, "{redirect}");
            }
            let stored = Session {
                phase: Phase::Home,
                stored_redirect: Some(redirect.to_owned()),
                ..Session::default()
            };
            assert_eq!(view(&stored)["destination_rejected"], true, "{redirect}");
            assert_eq!(
                reduce(&stored, &Event::OpenJournalClicked).effects,
                vec![Effect::Browser(BrowserEffect::Rejected)],
                "{redirect}"
            );
        }
        for effect in [
            BrowserEffect::None,
            BrowserEffect::OpenRestore,
            BrowserEffect::Rejected,
        ] {
            assert_eq!(effect.journal_path(), None);
        }
    }

    #[test]
    fn open_restore_deduplicates_watcher_keeps_inflight_none_and_lands_home() {
        let mut mark_state = setup_state();
        mark_state["mark"] = json!({
            "state": "proposed",
            "proposal_id": "prop-1",
            "render": sample_render(),
        });
        let session = Session {
            generation: 5,
            phase: Phase::Mark,
            authoritative: true,
            creating_new_journal: true,
            snapshot: Some(mark_state),
            ..Session::default()
        };

        let first = reduce(&session, &Event::OpenRestoreClicked);
        assert!(first.session.inflight.is_none());
        assert!(!first.session.busy);
        assert!(first.session.waiting_for_restore);
        assert_eq!(
            first.effects,
            vec![
                Effect::Browser(BrowserEffect::OpenRestore),
                Effect::WatchRestore { generation: 5 },
            ]
        );

        // Second click reopens browser without spawning a second WatchRestore worker.
        let second = reduce(&first.session, &Event::OpenRestoreClicked);
        assert_eq!(
            second.effects,
            vec![Effect::Browser(BrowserEffect::OpenRestore)]
        );

        // Stale generation is ignored.
        let mut done_state = setup_state();
        done_state["done"] = json!(true);
        done_state["redirect"] = json!(APP_HOME_PATH);
        done_state["remaining_required_steps"] = json!([]);
        done_state["mark"] = json!({
            "state": "locked",
            "proposal_id": null,
            "render": sample_render(),
        });
        done_state["thinking"]["saved"] = json!(true);
        done_state["thinking"]["choice"] = json!("later");

        let stale = reduce(
            &first.session,
            &Event::RestoreStateObserved {
                generation: 4,
                state: done_state.clone(),
            },
        );
        assert_eq!(stale.session.phase, Phase::Mark);
        assert!(stale.session.waiting_for_restore);

        // Active inflight action suppresses background poll application.
        let mut busy_session = first.session.clone();
        busy_session.inflight = Some(5);
        let suppressed = reduce(
            &busy_session,
            &Event::RestoreStateObserved {
                generation: 5,
                state: done_state.clone(),
            },
        );
        assert_eq!(suppressed.session.phase, Phase::Mark);

        // Matching generation with idle inflight transitions to Home and clears flags.
        let landed = reduce(
            &first.session,
            &Event::RestoreStateObserved {
                generation: 5,
                state: done_state,
            },
        );
        assert_eq!(landed.session.phase, Phase::Home);
        assert!(!landed.session.waiting_for_restore);
        assert!(!landed.session.creating_new_journal);

        // Commit mark remains usable while waiting_for_restore is true.
        let committed = reduce(
            &first.session,
            &Event::CommitMarkClicked {
                proposal_id: "prop-1".to_owned(),
            },
        );
        assert!(!committed.session.waiting_for_restore);
        assert!(committed.session.inflight.is_some());

        let mut offline_step = first.clone();
        assert!(offline_step.effects.iter().all(needs_setup_route));
        route_unavailable(&mut offline_step.session, &offline_step.effects);
        assert!(!offline_step.session.waiting_for_restore);

        // Locked mark refuses OpenRestoreClicked.
        let mut locked = session.clone();
        locked.snapshot.as_mut().unwrap()["mark"]["state"] = json!("locked");
        let refused = reduce(&locked, &Event::OpenRestoreClicked);
        assert_eq!(refused.browser_effect(), BrowserEffect::Rejected);
        assert!(!refused.session.waiting_for_restore);

        // RestoreOpenFailed clears waiting_for_restore and sets inline error.
        let failed = reduce(
            &first.session,
            &Event::RestoreOpenFailed {
                generation: 5,
                message: "browser failed".to_owned(),
            },
        );
        assert!(!failed.session.waiting_for_restore);
        assert_eq!(failed.session.error.as_deref(), Some("browser failed"));
    }

    #[test]
    fn owner_name_flow_validates_chains_save_and_commit_handles_errors_and_clears_state() {
        let mut state = setup_state();
        state["mark"] = json!({
            "state": "proposed",
            "proposal_id": "prop-1",
            "render": sample_render(),
        });
        state["identity"] = json!({
            "name": "",
            "suggested_name": null,
            "confirmed": false,
            "has_valid_name": false,
        });
        state["remaining_required_steps"] = json!(["name", "mark", "thinking"]);
        state["copy"] = json!({
            "name": {
                "label": "your name",
                "placeholder": "first name",
                "help": "used in your stories",
                "error_required": "name-required-copy",
                "error_path": "name-path-copy",
                "error_invalid": "name-invalid-copy",
                "error_placeholder": "name-placeholder-copy",
            }
        });

        let mut session = Session {
            phase: Phase::Opening,
            inflight: Some(1),
            generation: 1,
            ..Default::default()
        };
        let loaded = reduce(
            &session,
            &Event::StateLoaded {
                generation: 1,
                result: Ok(state.clone()),
            },
        );
        session = loaded.session;
        assert_eq!(session.phase, Phase::Mark);
        assert_eq!(view(&session)["step"], json!(3));

        // Invalid names set name_error from copy with zero effects.
        for (bad, expected) in [
            ("   ", "name-required-copy"),
            ("a/b", "name-path-copy"),
            ("Ada\nB", "name-invalid-copy"),
            ("Owner", "name-placeholder-copy"),
        ] {
            let rejected = reduce(
                &session,
                &Event::ContinueMark {
                    name: bad.to_owned(),
                    proposal_id: "prop-1".to_owned(),
                },
            );
            assert!(rejected.effects.is_empty(), "bad={bad:?}");
            assert_eq!(rejected.session.name_error.as_deref(), Some(expected));
            assert!(rejected.session.error.is_none());
            assert_eq!(view(&rejected.session)["name_error"], json!(expected));
        }

        // Valid ContinueMark emits SaveName first and tracks pending_action + continue_after_name.
        let save_step = reduce(
            &session,
            &Event::ContinueMark {
                name: "  Ada  ".to_owned(),
                proposal_id: "prop-1".to_owned(),
            },
        );
        assert_eq!(
            save_step.effects,
            vec![Effect::PostAction(SetupAction::SaveName {
                name: "Ada".to_owned()
            })]
        );
        assert_eq!(
            save_step.session.pending_action,
            Some(PendingSetupAction::SaveName)
        );
        assert_eq!(
            save_step.session.continue_after_name.as_deref(),
            Some("prop-1")
        );

        // SaveName server failure routes to name_error (not error) and does NOT fire CommitMark.
        let save_failed = reduce(
            &save_step.session,
            &Event::ActionCompleted {
                generation: save_step.session.inflight.unwrap(),
                result: Err(ActionErrorPayload {
                    reason_code: Some("owner_name_placeholder".to_owned()),
                    message: "server-name-err".to_owned(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(
            save_failed.session.name_error.as_deref(),
            Some("server-name-err")
        );
        assert!(save_failed.session.error.is_none());
        assert!(save_failed.session.continue_after_name.is_none());
        assert_eq!(save_failed.effects, vec![Effect::FetchState]);

        // SaveName success chains into CommitMark.
        let mut after_name = state.clone();
        after_name["identity"] = json!({
            "name": "Ada",
            "suggested_name": "Ada",
            "confirmed": true,
            "has_valid_name": true,
        });
        after_name["remaining_required_steps"] = json!(["mark", "thinking"]);
        let chained = reduce(
            &save_step.session,
            &Event::ActionCompleted {
                generation: save_step.session.inflight.unwrap(),
                result: Ok(after_name.clone()),
            },
        );
        assert_eq!(
            chained.effects,
            vec![Effect::PostAction(SetupAction::CommitMark {
                proposal_id: "prop-1".to_owned()
            })]
        );
        assert_eq!(
            chained.session.pending_action,
            Some(PendingSetupAction::CommitMark)
        );
        assert!(chained.session.name_error.is_none());

        // CommitMark proposal_conflict routes to error (not name_error) while preserving saved identity.
        let conflict = reduce(
            &chained.session,
            &Event::ActionCompleted {
                generation: chained.session.inflight.unwrap(),
                result: Err(ActionErrorPayload {
                    reason_code: Some("proposal_conflict".to_owned()),
                    message: "proposal changed".to_owned(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(conflict.session.error.as_deref(), Some("proposal changed"));
        assert!(conflict.session.name_error.is_none());
        assert_eq!(view(&conflict.session)["identity"]["name"], json!("Ada"));

        // Locked mark with unconfirmed identity stays in Phase::Mark and only calls SaveName.
        let mut locked_unconfirmed = state.clone();
        locked_unconfirmed["mark"] = json!({
            "state": "locked",
            "proposal_id": "prop-1",
            "render": sample_render(),
        });
        locked_unconfirmed["identity"] = json!({
            "name": "Ada",
            "suggested_name": "Ada",
            "confirmed": false,
            "has_valid_name": true,
        });
        locked_unconfirmed["remaining_required_steps"] = json!(["thinking"]);
        let resume_session = Session {
            phase: Phase::Opening,
            generation: 1,
            inflight: Some(1),
            ..Default::default()
        };
        let resumed = reduce(
            &resume_session,
            &Event::StateLoaded {
                generation: 1,
                result: Ok(locked_unconfirmed.clone()),
            },
        );
        assert_eq!(resumed.session.phase, Phase::Mark);

        let resume_save = reduce(
            &resumed.session,
            &Event::ContinueMark {
                name: "Ada".to_owned(),
                proposal_id: String::new(),
            },
        );
        assert_eq!(
            resume_save.effects,
            vec![Effect::PostAction(SetupAction::SaveName {
                name: "Ada".to_owned()
            })]
        );
        assert!(resume_save.session.continue_after_name.is_none());

        // Locked-mark resume SaveName failure STILL routes to name_error (not error)!
        let resume_err = reduce(
            &resume_save.session,
            &Event::ActionCompleted {
                generation: resume_save.session.inflight.unwrap(),
                result: Err(ActionErrorPayload {
                    reason_code: Some("owner_name_invalid".to_owned()),
                    message: "locked-resume-name-err".to_owned(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(
            resume_err.session.name_error.as_deref(),
            Some("locked-resume-name-err")
        );
        assert!(resume_err.session.error.is_none());

        // Locked-mark resume SaveName success advances directly to Phase::Thinking (no CommitMark).
        let mut locked_confirmed = locked_unconfirmed.clone();
        locked_confirmed["identity"]["confirmed"] = json!(true);
        let resume_ok = reduce(
            &resume_save.session,
            &Event::ActionCompleted {
                generation: resume_save.session.inflight.unwrap(),
                result: Ok(locked_confirmed),
            },
        );
        assert_eq!(resume_ok.session.phase, Phase::Thinking);
        assert!(resume_ok.effects.is_empty());

        // Locked mark with `"name"` in remaining_required_steps holds in Phase::Mark.
        let mut locked_name_rem = state.clone();
        locked_name_rem["mark"]["state"] = json!("locked");
        locked_name_rem["identity"] = json!({
            "name": "",
            "suggested_name": null,
            "confirmed": false,
            "has_valid_name": false,
        });
        locked_name_rem["remaining_required_steps"] = json!(["name", "thinking"]);
        let rem_session = Session {
            phase: Phase::Opening,
            generation: 1,
            inflight: Some(1),
            ..Default::default()
        };
        let rem_loaded = reduce(
            &rem_session,
            &Event::StateLoaded {
                generation: 1,
                result: Ok(locked_name_rem),
            },
        );
        assert_eq!(rem_loaded.session.phase, Phase::Mark);

        // route_unavailable, BeginNewJournal, and SwitchedJournal clear pending_action, continue_after_name, and name_error.
        let mut with_pending = save_step.clone();
        with_pending.session.name_error = Some("stale".to_owned());
        route_unavailable(&mut with_pending.session, &with_pending.effects);
        assert!(!with_pending.session.retry_read);
        assert!(with_pending.session.pending_action.is_none());
        assert!(with_pending.session.continue_after_name.is_none());
        assert!(with_pending.session.name_error.is_none());

        let mut dirty = save_step.session.clone();
        dirty.name_error = Some("stale".to_owned());
        let new_j = reduce(
            &dirty,
            &Event::BeginNewJournal {
                default_folder: PathBuf::from("C:/new"),
            },
        );
        assert!(new_j.session.pending_action.is_none());
        assert!(new_j.session.continue_after_name.is_none());
        assert!(new_j.session.name_error.is_none());

        let switched = reduce(
            &dirty,
            &Event::SwitchedJournal {
                journal: PathBuf::from("C:/other"),
                task_installed: true,
            },
        );
        assert!(switched.session.pending_action.is_none());
        assert!(switched.session.continue_after_name.is_none());
        assert!(switched.session.name_error.is_none());

        // DismissNameError clears name_error without touching general error, so a subsequent
        // download-watch Refresh / StateLoaded cannot resurrect a cleared validation banner.
        assert!(matches!(
            event_from_intent("dismiss-name-error", &json!({})),
            Ok(Event::DismissNameError)
        ));
        let mut with_both_errors = session.clone();
        with_both_errors.error = Some("general".to_owned());
        with_both_errors.name_error = Some("enter a name".to_owned());
        let dismissed = reduce(&with_both_errors, &Event::DismissNameError);
        assert!(dismissed.session.name_error.is_none());
        assert_eq!(dismissed.session.error.as_deref(), Some("general"));
        assert!(dismissed.effects.is_empty());

        let mut downloading_state = state.clone();
        downloading_state["downloads"] = json!({
            "speech": {"state": "downloading", "attempt_id": "s1", "bytes_done": 1, "bytes_total": 10},
            "thinking": {"state": "idle"}
        });
        let mut after_dismiss = dismissed.session.clone();
        after_dismiss.snapshot = Some(downloading_state.clone());
        let refreshed = reduce(&after_dismiss, &Event::Refresh);
        let polled = reduce(
            &refreshed.session,
            &Event::StateLoaded {
                generation: refreshed.session.refreshing.unwrap(),
                result: Ok(downloading_state),
            },
        );
        assert!(polled.session.name_error.is_none());

        // RegenerateMarkClicked also clears any stale name_error.
        let mut regen_ready = session.clone();
        regen_ready.name_error = Some("enter a name".to_owned());
        let regen = reduce(&regen_ready, &Event::RegenerateMarkClicked);
        assert!(regen.session.name_error.is_none());
    }

    #[test]
    fn a_download_refresh_never_holds_up_the_owner() {
        let mut state = setup_state();
        state["done"] = json!(true);
        state["mark"]["state"] = json!("locked");
        state["mark"]["proposal_id"] = json!("locked-1");
        state["thinking"]["saved"] = json!(true);
        state["thinking"]["choice"] = json!("later");
        state["remaining_required_steps"] = json!([]);
        state["downloads"]["speech"]["state"] = json!("downloading");
        state["downloads"]["speech"]["attempt_id"] = json!("s1");
        state["downloads"]["speech"]["bytes_done"] = json!(1);
        let home = Session {
            phase: Phase::Home,
            authoritative: true,
            snapshot: Some(state.clone()),
            ..Session::default()
        };
        let refresh = reduce(&home, &Event::Refresh);
        assert_eq!(refresh.effects, vec![Effect::FetchState]);
        assert_eq!(view(&refresh.session)["busy"], false);
        let read = refresh.session.read_generation();

        // One read at a time.
        assert!(reduce(&refresh.session, &Event::Refresh).effects.is_empty());

        // A press goes ahead, and the older read can't undo it, whenever it lands.
        let pressed = reduce(&refresh.session, &Event::ContinueInSolstone).session;
        assert!(pressed.busy);
        let late = Event::StateLoaded {
            generation: read,
            result: Err("the journal didn't answer".to_owned()),
        };
        let during = reduce(&pressed, &late).session;
        assert_eq!(during.inflight, pressed.inflight);
        assert!(during.busy && during.authoritative && during.error.is_none());
        let done = reduce(
            &pressed,
            &Event::ContinueFinished {
                generation: pressed.inflight.unwrap(),
                outcome: ContinueOutcome::Published,
            },
        )
        .session;
        let after = reduce(&done, &late).session;
        assert!(after.authoritative && after.error.is_none() && after.refreshing.is_none());

        // Left alone, the read shows what it found and the next one can follow.
        let mut further = state;
        further["downloads"]["speech"]["bytes_done"] = json!(5);
        let shown = reduce(
            &refresh.session,
            &Event::StateLoaded {
                generation: read,
                result: Ok(further),
            },
        )
        .session;
        assert_eq!(view(&shown)["downloads"]["speech"]["bytes_done"], 5);
        assert_eq!(
            reduce(&shown, &Event::Refresh).effects,
            vec![Effect::FetchState]
        );
    }

    #[test]
    fn boot_and_switch_request_initial_mark_once_when_unavailable() {
        let boot = reduce(
            &Session::default(),
            &Event::Boot {
                task_installed: true,
            },
        );
        assert!(boot.session.initial_mark_pending);
        let boot_loaded = reduce(
            &boot.session,
            &Event::StateLoaded {
                generation: boot.session.inflight.unwrap(),
                result: Ok(setup_state()),
            },
        );
        assert_eq!(boot_loaded.session.phase, Phase::Mark);
        assert!(!boot_loaded.session.initial_mark_pending);
        assert_eq!(
            boot_loaded.effects,
            vec![Effect::PostAction(SetupAction::RegenerateMark)]
        );
        assert_eq!(view(&boot_loaded.session)["busy"], true);

        // If that first proposal fails, the follow-up state read stays read-only (no retry loop).
        let failed = reduce(
            &boot_loaded.session,
            &Event::ActionCompleted {
                generation: boot_loaded.session.inflight.unwrap(),
                result: Err(ActionErrorPayload {
                    reason_code: None,
                    message: "mark failed".to_owned(),
                    is_transport: false,
                }),
            },
        );
        assert_eq!(failed.effects, vec![Effect::FetchState]);
        let reread = reduce(
            &failed.session,
            &Event::StateLoaded {
                generation: failed.session.inflight.unwrap(),
                result: Ok(setup_state()),
            },
        );
        assert!(reread.effects.is_empty());
        assert!(!reread.session.initial_mark_pending);

        // Switching to an unfinished journal with no proposal requests one once.
        let switched = reduce(
            &reread.session,
            &Event::SwitchedJournal {
                journal: PathBuf::from("C:/other"),
                task_installed: true,
            },
        );
        assert!(switched.session.initial_mark_pending);
        let switched_loaded = reduce(
            &switched.session,
            &Event::StateLoaded {
                generation: switched.session.inflight.unwrap(),
                result: Ok(setup_state()),
            },
        );
        assert_eq!(switched_loaded.session.phase, Phase::Mark);
        assert!(!switched_loaded.session.initial_mark_pending);
        assert_eq!(
            switched_loaded.effects,
            vec![Effect::PostAction(SetupAction::RegenerateMark)]
        );

        // Existing proposals, locked marks, and finished journals are never regenerated on boot or switch.
        let mut proposed = setup_state();
        proposed["mark"]["state"] = json!("proposed");
        proposed["mark"]["proposal_id"] = json!("keep-me");
        proposed["mark"]["render"] = sample_render();

        let mut locked = setup_state();
        locked["mark"]["state"] = json!("locked");
        locked["mark"]["proposal_id"] = json!("locked-id");
        locked["mark"]["render"] = sample_render();
        locked["remaining_required_steps"] = json!(["thinking"]);

        let mut done = locked.clone();
        done["done"] = json!(true);
        done["remaining_required_steps"] = json!([]);
        done["redirect"] = json!(APP_HOME_PATH);

        for state in [proposed, locked, done] {
            for entry in [
                Event::Boot {
                    task_installed: true,
                },
                Event::SwitchedJournal {
                    journal: PathBuf::from("C:/existing"),
                    task_installed: true,
                },
            ] {
                let entered = reduce(&Session::default(), &entry);
                let loaded = reduce(
                    &entered.session,
                    &Event::StateLoaded {
                        generation: entered.session.inflight.unwrap(),
                        result: Ok(state.clone()),
                    },
                );
                assert!(
                    !loaded
                        .effects
                        .iter()
                        .any(|e| matches!(e, Effect::PostAction(SetupAction::RegenerateMark)))
                );
                assert!(!loaded.session.initial_mark_pending);
            }
        }
    }
}

#[cfg(test)]
mod release_activation_tests {
    use super::*;
    #[test]
    fn browser_first_setup_preserves_published_arguments() {
        let args = legacy_setup_argv(Path::new("C:/owner journal"));
        assert_eq!(
            args,
            [
                "setup",
                "--jsonl",
                "--yes",
                "--accept-existing-journal",
                "--journal",
                "C:/owner journal"
            ]
        );
        assert!(!args.iter().any(|arg| arg.starts_with("--initial-")
            || arg == "--skip-models"
            || arg == "--skip-brain"));
    }
}
