// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The window. One `journal` window in the taskbar: closing it keeps it
//! there, as closing the Mac app's window keeps it in the dock, and quitting
//! the app stops the journal, as quitting the Mac app does.
//!
//! The window is a web view over pages built into this program. The page asks
//! for everything through one message channel; it cannot reach the network
//! or the disk itself, and it can only call the journal routes listed here.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::convey::{Convey, InitProbe, Refusal};
use crate::folders::{self, OpGate};
use crate::page_watch::PageWatch;
use crate::prefs;
use crate::shell;
use crate::status::{ServiceStatus, run_display};
use crate::update::Updater;
use crate::webview::{Page, Pages};
use crate::window::{Proxy, UserEvent, Window, WindowEvent};
use crate::{ico, journal};

const ORIGIN: &str = "https://journal.localhost";
const CONTENT_SECURITY_POLICY: &str = "default-src 'self'; img-src 'self' data:; style-src 'self'; script-src 'self'; font-src 'self'; connect-src 'none'";

/// How this run of the app began.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Launch {
    /// The owner opened the app: like opening the Mac app, it starts the
    /// journal.
    Plain,
    /// The owner signed in: the journal's own task starts it.
    SignIn,
    /// The installer reopened the app after an update: the update's own step
    /// puts the journal back only if the owner had it running.
    AfterUpdate,
}

fn index_html() -> &'static str {
    static PAGE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    PAGE.get_or_init(|| {
        let title = crate::i18n::text("title")
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;");
        include_str!("../ui/index.html")
            .replace("{{locale}}", crate::i18n::locale())
            .replace("{{title}}", &title)
    })
}

/// The pages built into the app, and the journal's own type and font.
fn asset(path: &str) -> Option<(&'static [u8], &'static str)> {
    Some(match path {
        "/" | "/index.html" => (index_html().as_bytes(), "text/html"),
        "/app.css" => (include_bytes!("../ui/app.css"), "text/css"),
        "/catalog.js" => (
            include_bytes!(
                "../../../../i18n/generated/windows-app/classic/journal-windows-app/api.js"
            ),
            "text/javascript",
        ),
        "/i18n.js" => (include_bytes!("../ui/i18n.js"), "text/javascript"),
        "/app.js" => (include_bytes!("../ui/app.js"), "text/javascript"),
        "/mark.js" => (include_bytes!("../ui/mark.js"), "text/javascript"),
        // The journal's own QR code maker, the one its pairing page draws with.
        "/pairing-qr.js" => (
            include_bytes!("../../solstone-core-convey-shell/assets/static/pairing-qr.js"),
            "text/javascript",
        ),
        // The sun arc behind setup: the journal's own engine and the mark it draws, at the
        // path the engine asks for.
        "/sunarc.js" => (
            include_bytes!("../../solstone-core-convey-shell/assets/static/sunarc.js"),
            "text/javascript",
        ),
        "/static/sol-status/mark.svg" => (
            include_bytes!("../../solstone-core-convey-shell/assets/static/sol-status/mark.svg"),
            "image/svg+xml",
        ),
        "/tokens.css" => (
            include_bytes!("../../solstone-core-convey-shell/assets/static/tokens.css"),
            "text/css",
        ),
        "/tokens-dark.css" => (
            include_bytes!("../../solstone-core-convey-shell/assets/static/tokens-dark.css"),
            "text/css",
        ),
        "/Comfortaa-Variable.woff2" => (
            include_bytes!(
                "../../solstone-core-convey-shell/assets/static/Comfortaa-Variable.woff2"
            ),
            "font/woff2",
        ),
        "/lockup-solstone-horizontal.svg" => (
            include_bytes!("../ui/lockup-solstone-horizontal.svg"),
            "image/svg+xml",
        ),
        _ => return None,
    })
}

/// The pages the app opens in the owner's browser, by name, never by URL.
/// The window finishes setup itself. The journal UI still opens in the browser
/// when the owner asks.
fn journal_page(name: &str) -> Option<&'static str> {
    Some(match name {
        "journal" => crate::setup_flow::APP_HOME_PATH,
        "init" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => "/init",
        "backup" => "/app/backup",
        "devices" => "/app/network",
        _ => return None,
    })
}

/// `http://127.0.0.1:<port>` and nothing more.
fn is_loopback_base(base: &str) -> bool {
    base.strip_prefix("http://127.0.0.1:")
        .is_some_and(|port| port.parse::<u16>().is_ok())
}

fn home_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_default()
}

fn disk_usage(root: &Path) -> u64 {
    let mut total = 0;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            // A link or junction is not part of the journal's own size.
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                pending.push(entry.path());
            } else if let Ok(metadata) = entry.metadata() {
                total += metadata.len();
            }
        }
    }
    total
}

struct Context {
    launch: Launch,
    proxy: Proxy,
    updater: Updater,
    session: std::rc::Rc<std::cell::RefCell<crate::setup_flow::Session>>,
    generation: std::sync::Arc<std::sync::atomic::AtomicU64>,
    continuation_pending: std::sync::Arc<std::sync::atomic::AtomicBool>,
    op_gate: OpGate,
    left_journal: std::rc::Rc<std::cell::RefCell<Option<String>>>,
    page_watch: PageWatch,
}

#[derive(Clone)]
struct FolderContextSnapshot {
    creating_new_journal: bool,
    left_journal: Option<String>,
    session_busy: bool,
    continuation_pending: std::sync::Arc<std::sync::atomic::AtomicBool>,
    op_gate: OpGate,
}

impl Context {
    fn sync_continuation_pending(&self) {
        self.continuation_pending.store(
            self.session.borrow().continuation_pending,
            std::sync::atomic::Ordering::SeqCst,
        );
    }

    fn folder_snapshot(&self) -> FolderContextSnapshot {
        let session = self.session.borrow();
        FolderContextSnapshot {
            creating_new_journal: session.creating_new_journal,
            left_journal: self.left_journal.borrow().clone(),
            session_busy: folders::session_is_busy(&session),
            continuation_pending: std::sync::Arc::clone(&self.continuation_pending),
            op_gate: self.op_gate.clone(),
        }
    }

    fn journal_change_block(&self) -> Option<folders::JournalChangeBlock> {
        folders::journal_change_block(
            &self.session.borrow(),
            self.op_gate.is_busy(),
            &prefs::state_dir(),
        )
    }

    fn flow_envelope(&self, view: Value) -> Value {
        folders::flow_envelope(view, self.journal_change_block())
    }

    fn reply_flow(&self, id: &Value, view: Value) {
        self.push(folders::flow_reply(id, view, self.journal_change_block()));
    }

    fn folders_payload(&self, active_journal: Option<&str>) -> Value {
        let block = self.journal_change_block();
        let session = self.session.borrow();
        let known = prefs::load().known_journal_roots;
        folders::folders_view(
            &known,
            active_journal,
            self.left_journal.borrow().as_deref(),
            session.creating_new_journal,
            block,
        )
    }
}

fn attach_folders(mut status: Value, snapshot: &FolderContextSnapshot) -> Value {
    let active_journal = status
        .pointer("/service/journal")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let block = folders::journal_change_block_from_flags(
        folders::JournalChangeFlags {
            session_busy: snapshot.session_busy,
            continuation_pending: snapshot
                .continuation_pending
                .load(std::sync::atomic::Ordering::SeqCst),
            op_inflight: snapshot.op_gate.is_busy(),
        },
        &prefs::state_dir(),
    );
    let known = prefs::load().known_journal_roots;
    let payload = folders::folders_view(
        &known,
        active_journal.as_deref(),
        snapshot.left_journal.as_deref(),
        snapshot.creating_new_journal,
        block,
    );
    if let Some(obj) = status.as_object_mut() {
        obj.insert("folders".to_owned(), payload);
    }
    status
}

fn journal_port() -> Option<u16> {
    crate::status::bound_port(journal::status, || {
        std::thread::sleep(std::time::Duration::from_secs(1));
    })
}

fn dispatch_effect(context: &Context, effect: &crate::setup_flow::Effect, port: Option<u16>) {
    if !crate::setup_flow::SETUP_SEQUENCE_ENABLED {
        return;
    }
    match effect {
        crate::setup_flow::Effect::FetchCopy => {
            let proxy = context.proxy.clone();
            let current_gen = context.session.borrow().inflight.unwrap_or(0);
            std::thread::spawn(move || {
                let result = crate::journal::setup_copy();
                proxy.send_event(UserEvent::Flow(crate::setup_flow::Event::CopyLoaded {
                    generation: current_gen,
                    result,
                }));
            });
        }
        crate::setup_flow::Effect::FetchState => {
            let Some(port) = port else {
                return;
            };
            let proxy = context.proxy.clone();
            let current_gen = context.session.borrow().inflight.unwrap_or(0);
            std::thread::spawn(move || {
                let result = Convey::new(Some(port)).setup_state();
                proxy.send_event(UserEvent::Flow(crate::setup_flow::Event::StateLoaded {
                    generation: current_gen,
                    result,
                }));
            });
        }
        crate::setup_flow::Effect::PostAction(action) => {
            let Some(port) = port else {
                return;
            };
            let proxy = context.proxy.clone();
            let current_gen = context.session.borrow().inflight.unwrap_or(0);
            let action = action.clone();
            std::thread::spawn(move || {
                let result = Convey::new(Some(port)).setup_action(&action);
                proxy.send_event(UserEvent::Flow(crate::setup_flow::Event::ActionCompleted {
                    generation: current_gen,
                    result,
                }));
            });
        }
        crate::setup_flow::Effect::RunSetup {
            journal,
            task_installed,
            start_at_sign_in,
        } => {
            let proxy = context.proxy.clone();
            let progress_proxy = proxy.clone();
            let inflight_gen = context.session.borrow().inflight.unwrap_or(0);
            let args = crate::setup_flow::setup_argv(journal, *task_installed, *start_at_sign_in);
            std::thread::spawn(move || {
                let result = journal::setup(&args, move |progress| {
                    let message = json!({"type": "setup", "progress": progress});
                    progress_proxy.send_event(UserEvent::Script(format!(
                        "window.journalApp.receive({message});"
                    )));
                });
                proxy.send_event(UserEvent::Flow(crate::setup_flow::Event::SetupFinished {
                    generation: inflight_gen,
                    result,
                }));
            });
        }
        crate::setup_flow::Effect::CheckModels { generation } => {
            let proxy = context.proxy.clone();
            let current_gen = *generation;
            std::thread::spawn(move || {
                let result = journal::models_ready();
                proxy.send_event(UserEvent::Flow(
                    crate::setup_flow::Event::ModelsCheckFinished {
                        generation: current_gen,
                        result,
                    },
                ));
            });
        }
        crate::setup_flow::Effect::InstallModels { generation } => {
            let proxy = context.proxy.clone();
            let current_gen = *generation;
            std::thread::spawn(move || {
                let result = journal::install_models();
                proxy.send_event(UserEvent::Flow(
                    crate::setup_flow::Event::ModelsInstallFinished {
                        generation: current_gen,
                        result,
                    },
                ));
            });
        }
        crate::setup_flow::Effect::RecordPending {
            generation,
            timezone,
        } => {
            let proxy = context.proxy.clone();
            let expected_gen = *generation;
            let active = context.generation.clone();
            let tz = timezone.clone();
            std::thread::spawn(move || {
                let local_appdata = match std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
                    Some(p) => p,
                    None => {
                        proxy.send_event(UserEvent::Flow(
                            crate::setup_flow::Event::PendingRecorded {
                                generation: expected_gen,
                                timezone: tz,
                                result: Err(crate::i18n::text("error.step.save")),
                            },
                        ));
                        return;
                    }
                };
                let contract = crate::setup_handoff::get_contract();
                let lock_path = local_appdata.join("Solstone").join(&contract.files.lock);
                let state_dir = crate::prefs::state_dir();
                let mut clock = crate::setup_handoff::WallClock;
                let outcome: Result<(), String> = (|| {
                    let _lock = crate::setup_handoff::HandoffLock::acquire(
                        &lock_path,
                        contract.limits.lock_acquire_ms,
                        &mut clock,
                    )
                    .map_err(|_| crate::i18n::text("error.step.save"))?;
                    if active.load(std::sync::atomic::Ordering::SeqCst) != expected_gen {
                        return Err(crate::i18n::text("error.step.save"));
                    }
                    let id = crate::setup_handoff::generate_uuid();
                    crate::setup_handoff::write_pending(&state_dir, &id)
                        .map_err(|_| crate::i18n::text("error.step.save"))?;
                    Ok(())
                })();
                proxy.send_event(UserEvent::Flow(crate::setup_flow::Event::PendingRecorded {
                    generation: expected_gen,
                    timezone: tz,
                    result: outcome,
                }));
            });
        }
        crate::setup_flow::Effect::ContinueInSolstone { generation } => {
            let proxy = context.proxy.clone();
            let expected_gen = *generation;
            let gen_arc = context.generation.clone();
            std::thread::spawn(move || {
                let local_appdata = match std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
                    Some(p) => p,
                    None => {
                        proxy.send_event(UserEvent::Flow(
                            crate::setup_flow::Event::ContinueFinished {
                                generation: expected_gen,
                                outcome: crate::setup_flow::ContinueOutcome::Failed,
                            },
                        ));
                        return;
                    }
                };
                let Some(port) = port else {
                    proxy.send_event(UserEvent::Flow(
                        crate::setup_flow::Event::ContinueFinished {
                            generation: expected_gen,
                            outcome: crate::setup_flow::ContinueOutcome::Failed,
                        },
                    ));
                    return;
                };
                let paths = crate::setup_handoff::HandoffPaths {
                    local_appdata,
                    state_dir: crate::prefs::state_dir(),
                };
                let convey = Convey::new(Some(port));
                let collaborators = crate::setup_handoff::HandoffCollaborators {
                    paths,
                    endpoints: &convey,
                    prepare: |path| {
                        crate::setup_receiver::PreparedReceiver::open(
                            path,
                            &crate::setup_handoff::get_contract(),
                        )
                    },
                    launch: |receiver: &crate::setup_receiver::PreparedReceiver, _, flag| {
                        receiver.launch(flag)
                    },
                    still_current: move || {
                        gen_arc.load(std::sync::atomic::Ordering::SeqCst) == expected_gen
                    },
                    clock: crate::setup_handoff::WallClock,
                    new_id: crate::setup_handoff::generate_uuid,
                };
                let outcome = crate::setup_handoff::continue_in_solstone(collaborators);
                proxy.send_event(UserEvent::Flow(
                    crate::setup_flow::Event::ContinueFinished {
                        generation: expected_gen,
                        outcome,
                    },
                ));
            });
        }
        crate::setup_flow::Effect::ObserveReceipt { generation } => {
            let proxy = context.proxy.clone();
            let expected_gen = *generation;
            std::thread::spawn(move || {
                let local_appdata = match std::env::var_os("LOCALAPPDATA").map(PathBuf::from) {
                    Some(p) => p,
                    None => return,
                };
                let paths = crate::setup_handoff::HandoffPaths {
                    local_appdata,
                    state_dir: crate::prefs::state_dir(),
                };
                let mut clock = crate::setup_handoff::WallClock;
                if let Ok(pending) = crate::setup_handoff::observe_receipt(&paths, &mut clock) {
                    proxy.send_event(UserEvent::Flow(
                        crate::setup_flow::Event::ContinuationObserved {
                            generation: expected_gen,
                            pending,
                        },
                    ));
                }
            });
        }
        crate::setup_flow::Effect::OpenSolstoneDownload => {
            if let Err(err) = shell::open("https://solstone.app/download/windows") {
                log::warn!("opening solstone download page failed: {err}");
                let expected_gen = context.session.borrow().generation;
                context.proxy.send_event(UserEvent::Flow(
                    crate::setup_flow::Event::BrowserOpenFailed {
                        generation: expected_gen,
                        message: crate::i18n::text("browser.failed"),
                    },
                ));
            }
        }
        crate::setup_flow::Effect::WatchRestore { generation } => {
            let Some(port) = port else {
                return;
            };
            let proxy = context.proxy.clone();
            let expected_gen = *generation;
            let gen_arc = context.generation.clone();
            std::thread::spawn(move || {
                while gen_arc.load(std::sync::atomic::Ordering::SeqCst) == expected_gen {
                    std::thread::sleep(std::time::Duration::from_millis(1500));
                    if gen_arc.load(std::sync::atomic::Ordering::SeqCst) != expected_gen {
                        break;
                    }
                    // Keep polling across transient transport/5xx errors while
                    // a whole-journal restore reloads the journal runtime.
                    let Ok(state) = Convey::new(Some(port)).setup_state() else {
                        continue;
                    };
                    let done = state.get("done").and_then(Value::as_bool).unwrap_or(false);
                    let mark_locked =
                        state.pointer("/mark/state").and_then(Value::as_str) == Some("locked");
                    if done || mark_locked {
                        proxy.send_event(UserEvent::Flow(
                            crate::setup_flow::Event::RestoreStateObserved {
                                generation: expected_gen,
                                state,
                            },
                        ));
                        break;
                    }
                }
            });
        }
        crate::setup_flow::Effect::Browser(
            opened @ (crate::setup_flow::BrowserEffect::OpenHome
            | crate::setup_flow::BrowserEffect::OpenBackup),
        ) => {
            let (Some(port), Some(path)) = (port, opened.journal_path()) else {
                return;
            };
            match open_journal_link(&format!("http://127.0.0.1:{port}"), path) {
                Ok(link) => {
                    crate::setup_flow::journal_page_opened(
                        &mut context.session.borrow_mut(),
                        *opened,
                    );
                    if let Some(link) = link {
                        let watch = context.session.borrow().page_watch;
                        let proxy = context.proxy.clone();
                        context.page_watch.start(watch, link, move |event| {
                            proxy.send_event(UserEvent::Flow(event));
                        });
                    }
                }
                Err(message) => {
                    let expected_gen = context.session.borrow().generation;
                    context.proxy.send_event(UserEvent::Flow(
                        crate::setup_flow::Event::BrowserOpenFailed {
                            generation: expected_gen,
                            message,
                        },
                    ));
                }
            }
        }
        crate::setup_flow::Effect::Browser(crate::setup_flow::BrowserEffect::OpenRestore) => {
            let Some(port) = port else {
                return;
            };
            let proxy = context.proxy.clone();
            let expected_gen = context.session.borrow().generation;
            std::thread::spawn(move || {
                let base = format!("http://127.0.0.1:{port}");
                let opened =
                    folders::map_restore_open_result(open_journal_page(&base, "/init#restore"));
                if let Err(message) = opened {
                    proxy.send_event(UserEvent::Flow(
                        crate::setup_flow::Event::RestoreOpenFailed {
                            generation: expected_gen,
                            message,
                        },
                    ));
                }
            });
        }
        crate::setup_flow::Effect::Browser(
            crate::setup_flow::BrowserEffect::Rejected | crate::setup_flow::BrowserEffect::None,
        ) => {}
    }
}

/// Open one of the journal's pages in the owner's browser, by a one-time link
/// when the journal can make one, so the page opens whatever the port decides.
/// Never surfaces the URL (which may carry `?auth=<token>`) in error text.
fn open_journal_page(base: &str, path: &str) -> Result<(), String> {
    open_journal_link(base, path).map(drop)
}

/// As `open_journal_page`, returning the one-time link it opened, if it made
/// one, so the window can ask the journal whether a browser ever used it.
fn open_journal_link(base: &str, path: &str) -> Result<Option<String>, String> {
    let link = crate::convey::mint_link(path);
    let plain = format!("{base}{path}");
    shell::open(link.as_deref().unwrap_or(&plain)).map_err(|_| {
        log::warn!("opening journal page {path} in browser failed");
        crate::i18n::text("browser.failed")
    })?;
    Ok(link)
}

fn dismissible_id(session: &crate::setup_flow::Session) -> Option<String> {
    if session.phase != crate::setup_flow::Phase::Home
        || !session.authoritative
        || folders::session_is_busy(session)
        || session.snapshot.as_ref()?["done"] != true
    {
        return None;
    }
    Some(
        crate::setup_handoff::read_pending(&prefs::state_dir())
            .ok()??
            .handoff_id,
    )
}

fn flow_view(session: &crate::setup_flow::Session) -> Value {
    let mut view = crate::setup_flow::view(session);
    if let Some(id) = dismissible_id(session) {
        view["dismiss_handoff_id"] = json!(id);
    }
    view
}

fn withdraw_selected(
    selected: &str,
    displayed_root: &str,
    current: impl Fn() -> bool,
) -> Result<(), crate::setup_handoff::DismissError> {
    use crate::setup_handoff::{self, DismissError::Unavailable};
    let paths = setup_handoff::HandoffPaths {
        local_appdata: std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .ok_or(Unavailable)?,
        state_dir: prefs::state_dir(),
    };
    let binding = journal::status()?;
    let port = binding.port.ok_or(Unavailable)?;
    if !setup_handoff::same_journal(displayed_root, binding.journal.as_deref())
        || !crate::convey::is_own_journal(displayed_root)
    {
        return Err(Unavailable);
    }
    let convey = Convey::new(Some(port));
    let state = convey.setup_state()?;
    if crate::setup_flow::admit_setup_state(&state).is_err() || state["done"] != true {
        return Err(Unavailable);
    }
    let identity = convey
        .get(&setup_handoff::get_contract().identity.path)
        .map_err(|_| Unavailable)?;
    let instance = identity["instance_id"]
        .as_str()
        .filter(|id| !id.is_empty() && identity["committed"] == true)
        .ok_or(Unavailable)?;
    let binding_current = || {
        current()
            && journal::status().is_ok_and(|latest| {
                latest.port == Some(port)
                    && setup_handoff::same_journal(displayed_root, latest.journal.as_deref())
            })
            && crate::convey::is_own_journal(displayed_root)
    };
    setup_handoff::dismiss_handoff(
        &paths,
        selected,
        instance,
        binding_current,
        &mut setup_handoff::WallClock,
    )
}

fn run_turn(context: &Context, step: crate::setup_flow::Step, reply: impl FnOnce(Value)) {
    let mut step = step;
    let bound =
        crate::setup_flow::withhold_remote(&mut step.session, &mut step.effects, journal_port);
    let rendered = flow_view(&step.session);
    *context.session.borrow_mut() = step.session;
    context.sync_continuation_pending();
    context.generation.store(
        context.session.borrow().generation,
        std::sync::atomic::Ordering::SeqCst,
    );
    context
        .page_watch
        .follow(context.session.borrow().page_watch);
    let port = bound.ok();
    crate::setup_flow::execute_turn(rendered, &step.effects, reply, |effect| {
        dispatch_effect(context, effect, port);
    });
}

impl Context {
    fn reply(&self, id: &Value, result: Result<Value, String>) {
        let message = match result {
            Ok(value) => json!({"type": "reply", "id": id, "ok": true, "value": value}),
            Err(error) => json!({"type": "reply", "id": id, "ok": false, "error": error}),
        };
        self.push(message);
    }

    fn push(&self, message: Value) {
        self.proxy.send_event(UserEvent::Script(format!(
            "window.journalApp.receive({message});"
        )));
    }

    /// Run `work` off the window's thread and answer the page with its result.
    fn spawn(&self, id: Value, work: impl FnOnce() -> Result<Value, String> + Send + 'static) {
        self.spawn_convey(id, move || work().map_err(Refusal::from));
    }

    /// As `spawn`, for a journal route: a refusal reaches the page with the
    /// journal's status and reason code beside its words.
    fn spawn_convey(
        &self,
        id: Value,
        work: impl FnOnce() -> Result<Value, Refusal> + Send + 'static,
    ) {
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let message = match work() {
                Ok(value) => json!({"type": "reply", "id": id, "ok": true, "value": value}),
                Err(refusal) => json!({
                    "type": "reply",
                    "id": id,
                    "ok": false,
                    "error": refusal.message,
                    "status": refusal.status,
                    "code": refusal.reason_code,
                }),
            };
            proxy.send_event(UserEvent::Script(format!(
                "window.journalApp.receive({message});"
            )));
        });
    }
}

fn read_status() -> Result<Value, String> {
    let service = journal::status()?;
    let own = service
        .journal
        .as_deref()
        .is_some_and(crate::convey::is_own_journal);
    let (answering, version) = if service.is_set_up() && own {
        Convey::new(service.port).answer()
    } else {
        (false, None)
    };
    Ok(status_value(&service, answering, version))
}

fn status_value(service: &ServiceStatus, answering: bool, version: Option<String>) -> Value {
    json!({
        "service": service,
        "set_up": service.is_set_up(),
        "answering": answering,
        "runtime_version": version,
        "about": solstone_core_about::host_about(version.as_deref().unwrap_or(env!("CARGO_PKG_VERSION"))).about,
        "display": run_display(service, answering),
        "base": Convey::new(service.port).base(),
    })
}

fn handle(context: &Context, window: &Window, message: &str) {
    let Ok(request) = serde_json::from_str::<Value>(message) else {
        return;
    };
    let id = request.get("id").cloned().unwrap_or(Value::Null);
    let args = request.get("args").cloned().unwrap_or(Value::Null);
    let text = |key: &str| args.get(key).and_then(Value::as_str).map(str::to_owned);
    let command = request
        .get("cmd")
        .and_then(Value::as_str)
        .unwrap_or_default();
    match command {
        "init" => context.reply(
            &id,
            Ok(json!({
                "launch": match context.launch {
                    Launch::Plain => "plain",
                    Launch::SignIn => "sign-in",
                    Launch::AfterUpdate => "after-update",
                },
                "app_version": env!("CARGO_PKG_VERSION"),
                "about": solstone_core_about::host_about(env!("CARGO_PKG_VERSION")).about,
                "default_location": home_dir().join("journal"),
                // The mark the owner locked in, as the app last drew it, so a
                // stopped journal still shows its own mark.
                "mark": prefs::load().icon_mark,
                "setup_sequence_enabled": crate::setup_flow::SETUP_SEQUENCE_ENABLED,
                "flow": flow_view(&context.session.borrow()),
                "folders": context.folders_payload(None),
            })),
        ),
        "status" => {
            let snapshot = context.folder_snapshot();
            context.spawn(id, move || Ok(attach_folders(read_status()?, &snapshot)));
        }
        "ping" => {
            let port = args
                .get("port")
                .and_then(Value::as_u64)
                .and_then(|port| u16::try_from(port).ok());
            context.spawn(id, move || {
                let (answering, version) = Convey::new(port).answer();
                Ok(json!({"answering": answering, "runtime_version": version}))
            });
        }
        "start" | "stop" | "restart" => {
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let command = command.to_owned();
            let snapshot = context.folder_snapshot();
            context.spawn(id, move || {
                let _guard = guard;
                match command.as_str() {
                    "start" => journal::start(),
                    "stop" => journal::stop(),
                    _ => journal::restart(),
                }?;
                drop(_guard);
                Ok(attach_folders(read_status()?, &snapshot))
            });
        }
        "signIn" => {
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let on = args.get("on").and_then(Value::as_bool).unwrap_or(true);
            let snapshot = context.folder_snapshot();
            context.spawn(id, move || {
                let _guard = guard;
                journal::set_starts_at_sign_in(on)?;
                shell::set_sign_in_launch(on)?;
                drop(_guard);
                Ok(attach_folders(read_status()?, &snapshot))
            });
        }
        "startNewJournal" => {
            if let Some(block) = context.journal_change_block() {
                context.reply(&id, Err(crate::i18n::text(block.error_key())));
                return;
            }
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let proxy = context.proxy.clone();
            std::thread::spawn(move || {
                let _guard = guard;
                let work = || -> Result<(String, Value, Vec<String>), String> {
                    let current_status = journal::status()?;
                    let Some(current) = current_status
                        .journal
                        .filter(|path| !path.trim().is_empty())
                    else {
                        return Err(crate::i18n::text("error.status.missing"));
                    };
                    // Persist before stopping so an unreadable journal-app.json
                    // never stops a journal without remembering its folder.
                    let known = prefs::remember_journal_root(&current)?;
                    if current_status.installed {
                        journal::stop()?;
                    }
                    prefs::update_icon_mark(None);
                    let after = read_status()?;
                    Ok((current, after, known))
                };
                match work() {
                    Ok((current, status, known)) => {
                        drop(_guard);
                        proxy.send_event(UserEvent::StartNewFinished {
                            id,
                            current,
                            result: Ok((status, known)),
                        });
                    }
                    Err(error) => {
                        drop(_guard);
                        proxy.send_event(UserEvent::StartNewFinished {
                            id,
                            current: String::new(),
                            result: Err(error),
                        });
                    }
                }
            });
        }
        "switchJournal" => {
            let target = text("path").unwrap_or_default();
            if target.trim().is_empty() || !Path::new(&target).is_dir() {
                context.reply(&id, Err(crate::i18n::text("error.folder.missing")));
                return;
            }
            if let Some(block) = context.journal_change_block() {
                context.reply(&id, Err(crate::i18n::text(block.error_key())));
                return;
            }
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let proxy = context.proxy.clone();
            std::thread::spawn(move || {
                let _guard = guard;
                let current_before = journal::status().ok().and_then(|s| s.journal);
                if let Some(current) = current_before
                    .as_deref()
                    .map(str::trim)
                    .filter(|path| !path.is_empty())
                {
                    let same = solstone_core_journal_io::path_overlap::normalized_path_key(
                        Path::new(current),
                    ) == solstone_core_journal_io::path_overlap::normalized_path_key(
                        Path::new(&target),
                    );
                    if !same && let Err(error) = prefs::remember_journal_root(current) {
                        drop(_guard);
                        proxy.send_event(UserEvent::SwitchFinished {
                            id,
                            target,
                            result: Err((error, None)),
                        });
                        return;
                    }
                }
                match journal::switch_journal(&target) {
                    Ok(()) => {
                        prefs::update_icon_mark(None);
                        let refreshed = read_status();
                        drop(_guard);
                        match refreshed {
                            Ok(status) => proxy.send_event(UserEvent::SwitchFinished {
                                id,
                                target,
                                result: Ok(status),
                            }),
                            Err(error) => proxy.send_event(UserEvent::SwitchFinished {
                                id,
                                target,
                                result: Err((error, None)),
                            }),
                        }
                    }
                    Err(error) => {
                        let refreshed = read_status().ok();
                        if let Some(bound) = refreshed
                            .as_ref()
                            .and_then(|s| s.pointer("/service/journal"))
                            .and_then(Value::as_str)
                            && solstone_core_journal_io::path_overlap::normalized_path_key(
                                Path::new(bound),
                            ) == solstone_core_journal_io::path_overlap::normalized_path_key(
                                Path::new(&target),
                            )
                        {
                            prefs::update_icon_mark(None);
                        }
                        drop(_guard);
                        proxy.send_event(UserEvent::SwitchFinished {
                            id,
                            target,
                            result: Err((error, refreshed)),
                        });
                    }
                }
            });
        }
        "syncSignInLaunch" => {
            let Some(on) = args.get("on").and_then(Value::as_bool) else {
                context.reply(&id, Err(crate::i18n::text("error.parameter.missing")));
                return;
            };
            context.reply(&id, shell::set_sign_in_launch(on).map(|()| Value::Null));
        }
        "installModels" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            context.spawn(id, || journal::install_models().map(|()| Value::Null));
        }
        "modelsReady" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            context.spawn(id, || Ok(json!(journal::models_ready())));
        }
        "installModels" => {
            let session = context.session.borrow().clone();
            let step = crate::setup_flow::reduce(
                &session,
                &crate::setup_flow::Event::RetryModelsInstallClicked,
            );
            run_turn(context, step, |view| context.reply(&id, Ok(view)));
        }
        "modelsReady" => {
            let session = context.session.borrow().clone();
            let step =
                crate::setup_flow::reduce(&session, &crate::setup_flow::Event::RequestModelsCheck);
            run_turn(context, step, |_view| context.reply(&id, Ok(Value::Null)));
        }
        "pickFolder" => {
            let start = text("start").map(PathBuf::from);
            let picked = shell::pick_folder(window.hwnd(), start.as_deref());
            context.reply(
                &id,
                picked.map(|path| {
                    path.map_or(Value::Null, |path| {
                        json!({"path": path, "holds_journal": journal::holds_a_journal(&path)})
                    })
                }),
            );
        }
        "holdsJournal" => {
            let path = PathBuf::from(text("path").unwrap_or_default());
            context.reply(&id, Ok(json!(journal::holds_a_journal(&path))));
        }
        "setup" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            let Some(path) = text("path").filter(|path| !path.trim().is_empty()) else {
                context.reply(&id, Err(crate::i18n::text("error.folder.required")));
                return;
            };
            let proxy = context.proxy.clone();
            context.spawn(id, move || {
                let args = crate::setup_flow::legacy_setup_argv(Path::new(&path));
                let models_missing = journal::setup(&args, |progress| {
                    let message = json!({"type": "setup", "progress": progress});
                    proxy.send_event(UserEvent::Script(format!(
                        "window.journalApp.receive({message});"
                    )));
                })?;
                Ok(json!({"status": read_status()?, "models_missing": models_missing}))
            });
        }
        "initProbe" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            context.spawn(id, move || {
                let port =
                    journal_port().ok_or_else(|| crate::i18n::text("error.journal.offline"))?;
                Convey::new(Some(port)).init_probe().map(|probe| {
                    json!(match probe {
                        InitProbe::Complete => "complete",
                        InitProbe::Incomplete => "incomplete",
                    })
                })
            });
        }
        "convey" => {
            let method = text("method").unwrap_or_else(|| "GET".to_owned());
            let path = text("path").unwrap_or_default();
            if !crate::setup_flow::SETUP_SEQUENCE_ENABLED && path.starts_with("/init/") {
                context.reply(&id, Err(crate::i18n::text("error.setup.actions")));
                return;
            }
            let renderer_port = args
                .get("port")
                .and_then(Value::as_u64)
                .and_then(|port| u16::try_from(port).ok());
            let target_port = match crate::setup_flow::convey_dispatch(
                &method,
                &path,
                renderer_port,
                journal_port(),
            ) {
                crate::setup_flow::ConveyDispatch::Rejected => {
                    context.reply(
                        &id,
                        Err(crate::i18n::strings(
                            "error.route.unknown",
                            &[("method", &method), ("path", &path)],
                        )),
                    );
                    return;
                }
                crate::setup_flow::ConveyDispatch::Unanswered => {
                    context.reply(&id, Err(crate::i18n::text("error.journal.offline")));
                    return;
                }
                crate::setup_flow::ConveyDispatch::Use(port) => port,
            };
            let body = args.get("body").cloned();
            context.spawn_convey(id, move || {
                let convey = Convey::new(target_port);
                match method.as_str() {
                    "GET" => convey.get(&path),
                    "PUT" => convey.put(&path, body.as_ref().unwrap_or(&Value::Null)),
                    _ => convey.post(&path, body.as_ref()),
                }
            });
        }
        "pairingStatus" => {
            let port = args
                .get("port")
                .and_then(Value::as_u64)
                .and_then(|port| u16::try_from(port).ok());
            let nonce = text("nonce").unwrap_or_default();
            context.spawn_convey(id, move || Convey::new(port).pairing_status(&nonce));
        }
        "resetDashboardPin" => {
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let expected_root = text("expectedRoot").unwrap_or_default();
            context.spawn(id, move || {
                let _guard = guard;
                journal::reset_dashboard_pin(&expected_root).map(|()| Value::Null)
            });
        }
        "diskUsage" => {
            let path = PathBuf::from(text("path").unwrap_or_default());
            context.spawn(id, move || Ok(json!(disk_usage(&path))));
        }
        "open" => {
            let base = text("base")
                .unwrap_or_else(|| format!("http://127.0.0.1:{}", crate::convey::DEFAULT_PORT));
            let target = text("target").unwrap_or_default();
            let result = if target == "folder" {
                let path = text("path").unwrap_or_default();
                if Path::new(&path).is_dir() {
                    shell::open(&path)
                } else {
                    Err(crate::i18n::text("error.folder.missing"))
                }
            } else if !crate::setup_flow::SETUP_SEQUENCE_ENABLED
                && matches!(target.as_str(), "journal" | "init")
            {
                journal_port()
                    .ok_or_else(|| crate::i18n::text("error.journal.offline"))
                    .and_then(|port| {
                        let path = if target == "init" {
                            "/init"
                        } else {
                            crate::setup_flow::APP_HOME_PATH
                        };
                        open_journal_page(&format!("http://127.0.0.1:{port}"), path)
                    })
            } else if target == "journal" {
                let session = context.session.borrow().clone();
                let mut step = crate::setup_flow::reduce(
                    &session,
                    &crate::setup_flow::Event::OpenJournalClicked,
                );
                let wanted = step.browser_effect();
                let bound = crate::setup_flow::withhold_remote(
                    &mut step.session,
                    &mut step.effects,
                    journal_port,
                );
                *context.session.borrow_mut() = step.session;
                context.sync_continuation_pending();
                match (wanted.journal_path(), bound) {
                    (Some(path), Ok(port)) => {
                        open_journal_page(&format!("http://127.0.0.1:{port}"), path).map(|()| {
                            crate::setup_flow::journal_page_opened(
                                &mut context.session.borrow_mut(),
                                wanted,
                            );
                        })
                    }
                    (Some(_), Err(())) => Err(context
                        .session
                        .borrow()
                        .error
                        .clone()
                        .unwrap_or_else(|| crate::i18n::text("error.journal.offline"))),
                    (None, _) if wanted == crate::setup_flow::BrowserEffect::Rejected => {
                        Err(crate::i18n::text("error.redirect"))
                    }
                    (None, _) => Ok(()),
                }
            } else if let Some(page) = journal_page(&target) {
                // Only the journal's own loopback address opens from here.
                if is_loopback_base(&base) {
                    open_journal_page(&base, page)
                } else {
                    Err(crate::i18n::text("error.journal.address"))
                }
            } else {
                Err(crate::i18n::text("error.page.unsupported"))
            };
            context.reply(&id, result.map(|()| Value::Null));
        }
        "dismissHandoff" if crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            let Some(guard) = context.op_gate.try_acquire() else {
                context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                return;
            };
            let Some(selected) = dismissible_id(&context.session.borrow())
                .filter(|value| Some(value) == text("handoff_id").as_ref())
            else {
                context.reply(&id, Err(crate::i18n::text("error.handoff.dismiss")));
                return;
            };
            let Some(displayed_root) = text("journal_root") else {
                context.reply(&id, Err(crate::i18n::text("error.handoff.dismiss")));
                return;
            };
            let generation = {
                let mut session = context.session.borrow_mut();
                session.generation += 1;
                session.inflight = Some(session.generation);
                session.generation
            };
            let active = context.generation.clone();
            active.store(generation, std::sync::atomic::Ordering::SeqCst);
            let proxy = context.proxy.clone();
            std::thread::spawn(move || {
                let result = withdraw_selected(&selected, &displayed_root, || {
                    active.load(std::sync::atomic::Ordering::SeqCst) == generation
                });
                proxy.send_event(UserEvent::HandoffDismissed {
                    id,
                    generation,
                    result,
                    guard,
                });
            });
        }
        "flow" if !crate::setup_flow::SETUP_SEQUENCE_ENABLED => {
            context.reply(&id, Err(crate::i18n::text("error.setup.sequence")));
        }
        "flow" => {
            let intent = text("intent").unwrap_or_default();
            if matches!(intent.as_str(), "start-setup" | "startSetup")
                && let Some(path) = text("path").filter(|path| !path.trim().is_empty())
            {
                context.session.borrow_mut().journal_path = PathBuf::from(path);
            }
            let event = match crate::setup_flow::event_from_intent(&intent, &args) {
                Ok(event) => event,
                Err(error) => {
                    context.reply(&id, Err(error));
                    return;
                }
            };
            if matches!(
                event,
                crate::setup_flow::Event::StartSetup | crate::setup_flow::Event::RetrySetup
            ) {
                if context.op_gate.is_busy() {
                    context.reply(&id, Err(crate::i18n::text("error.operation.busy")));
                    return;
                }
                let candidate = context.session.borrow().journal_path.clone();
                let candidate_text = candidate.to_string_lossy().into_owned();
                if !candidate_text.trim().is_empty() {
                    let known = prefs::load().known_journal_roots;
                    let left = context.left_journal.borrow().clone();
                    let need_check = !known.is_empty()
                        || context.session.borrow().creating_new_journal
                        || left.is_some();
                    if need_check {
                        let active = journal::status().ok().and_then(|s| s.journal);
                        let exclude = folders::setup_overlap_exclude(
                            &candidate_text,
                            active.as_deref(),
                            left.as_deref(),
                        );
                        if folders::folders_overlap_any(
                            &candidate,
                            &known,
                            active.as_deref(),
                            exclude,
                        ) {
                            let session = context.session.borrow().clone();
                            let step = crate::setup_flow::reduce(
                                &session,
                                &crate::setup_flow::Event::RejectFolder {
                                    message: crate::i18n::text("setup.folder.overlaps"),
                                },
                            );
                            run_turn(context, step, |view| context.reply_flow(&id, view));
                            return;
                        }
                    }
                }
            }
            let session = context.session.borrow().clone();
            let step = crate::setup_flow::reduce(&session, &event);
            run_turn(context, step, |view| context.reply_flow(&id, view));
        }
        "adminTerminal" => {
            context.reply(
                &id,
                shell::open_admin_terminal(&journal::bin_dir(), &home_dir()).map(|()| Value::Null),
            );
        }
        "setIcon" => context.reply(&id, set_icon(window, &args)),
        "update" => {
            let updater = context.updater.clone();
            match text("action").as_deref() {
                Some("check") => context.spawn(id, move || {
                    updater.check();
                    Ok(updater.view())
                }),
                Some("download") => context.spawn(id, move || {
                    updater.download();
                    Ok(updater.view())
                }),
                Some("install") => context.spawn(id, move || {
                    updater.install();
                    Ok(updater.view())
                }),
                Some("prefs") => {
                    let (auto_check, auto_download, interval) = prefs::parse_prefs_args(&args);
                    let reply = updater
                        .try_set_prefs(auto_check, auto_download, interval)
                        .map(|()| updater.view());
                    context.reply(&id, reply);
                }
                _ => context.reply(&id, Ok(updater.view())),
            }
        }
        "minimize" => {
            window.minimize();
            context.reply(&id, Ok(Value::Null));
        }
        "quit" => {
            // Quitting stops the journal, as it does on the Mac. The window
            // stays up saying so until the stop has finished.
            let stop = args.get("stop").and_then(Value::as_bool).unwrap_or(true);
            if stop {
                let proxy = context.proxy.clone();
                context.spawn(id, move || {
                    let result = journal::stop();
                    proxy.send_event(UserEvent::Exit);
                    result.map(|()| Value::Null)
                });
            } else {
                context.proxy.send_event(UserEvent::Exit);
            }
        }
        _ => context.reply(
            &id,
            Err(crate::i18n::strings(
                "error.request.unknown",
                &[("command", command)],
            )),
        ),
    }
}

/// Draw the journal's mark as the app's icon: on the window and taskbar
/// button now, and on the Start-menu entry, as the Mac app does once the
/// owner locks the mark in.
fn set_icon(window: &Window, args: &Value) -> Result<Value, String> {
    let images = args
        .get("images")
        .and_then(Value::as_array)
        .ok_or_else(|| crate::i18n::text("error.icon.empty"))?
        .iter()
        .map(|image| {
            let side = image
                .get(0)
                .and_then(Value::as_u64)
                .ok_or_else(|| crate::i18n::text("error.icon.no.size"))?
                as u32;
            let bytes = image
                .get(1)
                .and_then(Value::as_array)
                .ok_or_else(|| crate::i18n::text("error.icon.no.image"))?
                .iter()
                .map(|byte| byte.as_u64().and_then(|byte| u8::try_from(byte).ok()))
                .collect::<Option<Vec<u8>>>()
                .ok_or_else(|| crate::i18n::text("error.icon.bytes"))?;
            Ok((side, bytes))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let icon = ico::pack_png_icon(&images)?;
    let generic = args.get("mark") == Some(&Value::Null);
    let path = if generic {
        prefs::mark_icon_path().with_file_name("generic-icon.ico")
    } else {
        prefs::mark_icon_path()
    };
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let temporary = path.with_extension("ico.tmp");
    std::fs::write(&temporary, icon).map_err(|error| error.to_string())?;
    std::fs::rename(&temporary, &path).map_err(|error| error.to_string())?;
    shell::set_window_icon(window.hwnd(), Some(&path));
    if generic {
        return Ok(Value::Null);
    }
    let shortcut = shell::set_shortcut_icon(Some(&path))?;
    prefs::update_icon_mark(args.get("mark").cloned());
    Ok(json!({"shortcut": shortcut}))
}

pub fn run(launch: Launch, update_feed: Option<String>) {
    let instance = shell::SingleInstance::acquire();
    let launch_kind = match launch {
        Launch::Plain => crate::update::LaunchKind::Plain,
        Launch::SignIn => crate::update::LaunchKind::SignIn,
        Launch::AfterUpdate => crate::update::LaunchKind::AfterUpdate,
    };
    let outcome = crate::update::apply_on_start(
        instance.is_some(),
        launch_kind,
        crate::update::production_apply_hooks(update_feed.as_deref()),
    );
    let Some(instance) = instance else {
        return;
    };
    if outcome == crate::update::StartApply::NotCandidate
        && matches!(launch, Launch::Plain | Launch::SignIn)
    {
        let _ = crate::journal::restore_update_intent();
    }
    // A sign-in start waits in the taskbar; the owner opens it from there.
    let window = Window::new(&crate::i18n::text("title"), launch == Launch::SignIn);
    let proxy = window.proxy();
    {
        let proxy = proxy.clone();
        instance.on_show(move || proxy.send_event(UserEvent::Show));
    }

    // The mark the owner locked in, if the app has drawn it before;
    // otherwise the program's own icon.
    let mark_icon = prefs::mark_icon_path();
    let have_mark_icon = mark_icon.is_file() && prefs::load().icon_mark.is_some();
    shell::set_window_icon(window.hwnd(), have_mark_icon.then_some(mark_icon.as_path()));
    if have_mark_icon {
        // An update or a reinstall can put the Start-menu entry back on the
        // program's own icon; put the mark back, as the Mac app does at launch.
        let _ = shell::set_shortcut_icon(Some(&mark_icon));
    }

    let updater = {
        let proxy = proxy.clone();
        Updater::new(update_feed.as_deref(), move |view| {
            let message = json!({"type": "update", "view": view});
            proxy.send_event(UserEvent::Script(format!(
                "window.journalApp.receive({message});"
            )));
        })
    };
    updater.note_start(outcome);
    updater.run_schedule();

    let ipc_proxy = proxy.clone();
    let page = match Page::new(
        window.hwnd(),
        &prefs::webview_dir(),
        Pages {
            origin: ORIGIN,
            start: "/index.html",
            asset,
            content_security_policy: CONTENT_SECURITY_POLICY,
        },
        move |message| ipc_proxy.send_event(UserEvent::Ipc(message)),
        // A link the owner follows opens in their browser, and only the
        // journal's own loopback address.
        |url| {
            if url.starts_with("http://127.0.0.1:") {
                let _ = shell::open(&url);
            }
        },
    ) {
        Ok(page) => page,
        Err(reason) => {
            shell::alert(&crate::i18n::text("title"), &reason);
            return;
        }
    };

    let session = std::rc::Rc::new(std::cell::RefCell::new(
        crate::setup_flow::Session::default(),
    ));
    let context = Context {
        launch,
        proxy,
        updater,
        session: session.clone(),
        generation: std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0)),
        continuation_pending: std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
        op_gate: OpGate::default(),
        left_journal: std::rc::Rc::new(std::cell::RefCell::new(None)),
        page_watch: PageWatch::default(),
    };
    let window = std::rc::Rc::new(window);
    let looped = window.clone();
    window.run(move |event| match event {
        WindowEvent::User(UserEvent::Ipc(message)) => handle(&context, &looped, &message),
        WindowEvent::User(UserEvent::Script(script)) => page.run_script(&script),
        WindowEvent::User(UserEvent::Flow(flow_event)) => {
            if !crate::setup_flow::SETUP_SEQUENCE_ENABLED {
                return;
            }
            let session = context.session.borrow().clone();
            let step = crate::setup_flow::reduce(&session, &flow_event);
            if step.session.phase == crate::setup_flow::Phase::Home {
                *context.left_journal.borrow_mut() = None;
            }
            let page_never_opened = step.session.page_never_opened;
            run_turn(&context, step, |view| {
                let message = context.flow_envelope(view);
                page.run_script(&format!("window.journalApp.receive({message});"));
            });
            // The blank browser tab usually covers this window.
            if page_never_opened != session.page_never_opened {
                shell::mark_taskbar_button(looped.hwnd(), page_never_opened);
            }
        }
        WindowEvent::User(UserEvent::HandoffDismissed {
            id,
            generation,
            result,
            guard,
        }) => {
            drop(guard);
            let mut session = context.session.borrow_mut();
            if session.inflight != Some(generation) {
                context.reply(&id, Err(crate::i18n::text("error.handoff.dismiss")));
                return;
            }
            session.inflight = None;
            match result {
                Ok(()) => {
                    session.continuation_pending = false;
                    session.solstone_download = false;
                    session.error = None;
                    let view = flow_view(&session);
                    drop(session);
                    context.sync_continuation_pending();
                    context.reply_flow(&id, view);
                }
                Err(crate::setup_handoff::DismissError::Claimed) => context.push(json!({
                    "type":"reply", "id":id, "ok":false, "code":"handoff_claimed",
                    "error":crate::i18n::text("error.handoff.claimed")
                })),
                Err(_) => context.reply(&id, Err(crate::i18n::text("error.handoff.dismiss"))),
            }
        }
        WindowEvent::User(UserEvent::StartNewFinished {
            id,
            current,
            result,
        }) => match result {
            Ok((mut status, known)) => {
                *context.left_journal.borrow_mut() = Some(current.clone());
                let default_folder =
                    folders::next_free_journal_root(&home_dir(), &known, Some(&current));
                let session = context.session.borrow().clone();
                let step = crate::setup_flow::reduce(
                    &session,
                    &crate::setup_flow::Event::BeginNewJournal { default_folder },
                );
                run_turn(&context, step, |view| {
                    let folders_payload = context.folders_payload(Some(&current));
                    if let Some(obj) = status.as_object_mut() {
                        obj.insert("folders".to_owned(), folders_payload.clone());
                    }
                    context.reply(
                        &id,
                        Ok(json!({
                            "status": status,
                            "flow": view,
                            "folders": folders_payload,
                        })),
                    );
                });
            }
            Err(error) => context.reply(&id, Err(error)),
        },
        WindowEvent::User(UserEvent::SwitchFinished { id, target, result }) => match result {
            Ok(mut status) => {
                *context.left_journal.borrow_mut() = None;
                let active = status
                    .pointer("/service/journal")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
                    .unwrap_or_else(|| target.clone());
                let task_installed = status
                    .pointer("/service/installed")
                    .and_then(Value::as_bool)
                    .unwrap_or(true);
                let session = context.session.borrow().clone();
                let step = crate::setup_flow::reduce(
                    &session,
                    &crate::setup_flow::Event::SwitchedJournal {
                        journal: PathBuf::from(&active),
                        task_installed,
                    },
                );
                run_turn(&context, step, |view| {
                    let folders_payload = context.folders_payload(Some(&active));
                    if let Some(obj) = status.as_object_mut() {
                        obj.insert("folders".to_owned(), folders_payload.clone());
                    }
                    context.reply(
                        &id,
                        Ok(json!({
                            "status": status,
                            "flow": view,
                            "folders": folders_payload,
                        })),
                    );
                });
            }
            Err((error, refreshed)) => {
                if let Some(mut status) = refreshed {
                    let bound = status
                        .pointer("/service/journal")
                        .and_then(Value::as_str)
                        .map(str::to_owned);
                    if bound.as_deref().is_some_and(|b| {
                        solstone_core_journal_io::path_overlap::normalized_path_key(Path::new(b))
                            == solstone_core_journal_io::path_overlap::normalized_path_key(
                                Path::new(&target),
                            )
                    }) {
                        *context.left_journal.borrow_mut() = None;
                    }
                    let folders_payload = context.folders_payload(bound.as_deref());
                    if let Some(obj) = status.as_object_mut() {
                        obj.insert("folders".to_owned(), folders_payload);
                    }
                    let message = json!({"type": "status", "status": status});
                    page.run_script(&format!("window.journalApp.receive({message});"));
                }
                context.reply(&id, Err(error));
            }
        },
        WindowEvent::User(UserEvent::Show) => {
            looped.bring_forward();
            page.fit(looped.hwnd(), false);
        }
        WindowEvent::Activated => {
            page.focus();
            page.run_script("window.journalApp.receive({type:'shown'});");
            let is_home = context.session.borrow().phase == crate::setup_flow::Phase::Home;
            if crate::setup_flow::SETUP_SEQUENCE_ENABLED && is_home {
                let session = context.session.borrow().clone();
                let step = crate::setup_flow::reduce(
                    &session,
                    &crate::setup_flow::Event::RequestModelsCheck,
                );
                run_turn(&context, step, |view| {
                    let message = context.flow_envelope(view);
                    page.run_script(&format!("window.journalApp.receive({message});"));
                });
                if context.session.borrow().phase == crate::setup_flow::Phase::Home {
                    let session = context.session.borrow().clone();
                    let step =
                        crate::setup_flow::reduce(&session, &crate::setup_flow::Event::HomeShown);
                    run_turn(&context, step, |view| {
                        let message = context.flow_envelope(view);
                        page.run_script(&format!("window.journalApp.receive({message});"));
                    });
                }
            }
        }
        WindowEvent::Resized { minimized } => page.fit(looped.hwnd(), minimized),
        WindowEvent::Moved => page.moved(),
        WindowEvent::User(UserEvent::Exit) => {
            page.close();
            looped.close();
        }
    });
}
