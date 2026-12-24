// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![cfg(all(test, feature = "full-tests"))]

use super::*;
use crate::test_support::RECOVERY_KEY;
use solstone_core_convey_shell::recovery_drain::{
    PausedRecovery, RecoveryHooks, pause_admitted_work, register_recovery_hooks,
};
use solstone_core_journal_io::{
    JournalRoot,
    whole_journal_restore::{
        WholeJournalRestoreReadiness, begin_target_use_bound, read_whole_journal_restore,
    },
};
use std::sync::mpsc;

// libtest and Convey's dependency use separate instances of this crate.
// Bridge those test traits to the same concrete production phase owner.
struct Phase(PausedRecovery);

fn pause(root: &Arc<JournalRoot>) -> Result<Box<dyn crate::PausedRestore>, String> {
    pause_admitted_work(root.clone())
        .map(|phase| Box::new(Phase(phase)) as Box<dyn crate::PausedRestore>)
}

impl crate::PausedRestore for Phase {
    fn resume(self: Box<Self>, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
        self.0.resume(cancelled)
    }
}

struct ReceivingPhase(PausedRecovery, Option<(PathBuf, PathBuf)>);

impl crate::PausedRestore for ReceivingPhase {
    fn resume(self: Box<Self>, cancelled: &dyn Fn() -> bool) -> Result<(), String> {
        self.0.resume(cancelled)?;
        if let Some((original, retired)) = self.1 {
            fs::rename(&original, retired).map_err(|e| e.to_string())?;
            fs::create_dir(&original).map_err(|e| e.to_string())?;
            fs::write(original.join("sentinel"), b"replacement owner")
                .map_err(|e| e.to_string())?;
        }
        Ok(())
    }
}

/// The drain setup uses: it holds the journal until the paused attempt resumes.
pub(super) fn setup_drain(retained: &Arc<JournalRoot>) -> crate::init_restore::Drain {
    let retained = retained.clone();
    Box::new(move || pause(&retained))
}

/// Restore the chosen backup. Setup answers when the restore ends.
pub(super) async fn start(fixture: &Fixture) -> (u16, Value) {
    let drain = setup_drain(&fixture.retained);
    setup(&fixture.deps, "start", chosen_backup(), drain).await
}

/// Start the restore and leave it running.
fn start_running(fixture: &Fixture) -> tokio::task::JoinHandle<(u16, Value)> {
    running(fixture, "start", chosen_backup())
}

fn running(
    fixture: &Fixture,
    op: &'static str,
    body: Value,
) -> tokio::task::JoinHandle<(u16, Value)> {
    let deps = fixture.deps.clone();
    let drain = setup_drain(&fixture.retained);
    tokio::spawn(async move { setup(&deps, op, body, drain).await })
}

/// One of setup's restore steps, answered as the page would read it.
pub(super) async fn setup(
    deps: &crate::BackupWebDeps,
    op: &str,
    body: Value,
    drain: crate::init_restore::Drain,
) -> (u16, Value) {
    let body = serde_json::to_vec(&body).unwrap().into();
    let response = crate::init_restore::api(deps.clone(), op.into(), body, drain).await;
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// The operation's view once no worker holds it.
async fn settled_view(deps: &crate::BackupWebDeps) -> crate::operation::Operation {
    let deadline = tokio::time::Instant::now() + FIXTURE_WAIT;
    loop {
        let view = {
            let guard = deps.operations.lock().unwrap();
            guard
                .current
                .as_ref()
                .filter(|slot| {
                    !slot.worker_active && crate::operation::is_terminal(&slot.view.phase)
                })
                .map(|slot| slot.view.clone())
        };
        if let Some(view) = view {
            return view;
        }
        fixture_tick(deadline).await.unwrap();
    }
}

/// An approved sign-in for a hosted restore, handed to its worker.
pub(super) async fn approve_hosted_restore(
    deps: &crate::BackupWebDeps,
    binding: solstone_core_backup::HostedBinding,
) -> crate::operation::Operation {
    let key = Some(RECOVERY_KEY.to_owned());
    let kind = "restore_hosted";
    let generation = crate::operation::begin(&deps.operations, kind, None, None, key.clone())
        .unwrap()
        .generation;
    crate::persist_and_consume_hosted(deps, generation, kind.into(), binding, key);
    settled_view(deps).await
}

struct Worker {
    release: mpsc::Sender<()>,
    join: Option<std::thread::JoinHandle<()>>,
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.release.send(());
        if let Some(join) = self.join.take() {
            join.join().unwrap();
        }
    }
}

pub(super) struct CopyRunner {
    catalogs: Mutex<std::collections::VecDeque<String>>,
    root: PathBuf,
    copies: AtomicUsize,
    listings: AtomicUsize,
    saw_record: AtomicBool,
    partial_once: AtomicBool,
    /// How a partial copy ends by itself, instead of being cut off.
    partial_says: Mutex<Option<String>>,
    wrong_key: bool,
    check_exit: i32,
    after_copy: Mutex<Option<CopyHold>>,
    tls_hold: Mutex<Option<TlsHold>>,
    /// Files a whole copy brings besides its own two: path and bytes.
    pub(super) brings: Mutex<Vec<(&'static str, Vec<u8>)>>,
}

struct TlsHold {
    root: Arc<JournalRoot>,
    entered: tokio::sync::oneshot::Sender<()>,
    release: mpsc::Receiver<()>,
}

impl Drop for TlsHold {
    fn drop(&mut self) {
        let (replacement, _) = tokio::sync::oneshot::channel();
        let entered = std::mem::replace(&mut self.entered, replacement);
        let _ = entered.send(());
        if self.release.recv_timeout(FIXTURE_WAIT).is_ok()
            && self.root.revalidate_canonical_binding().is_ok()
        {
            fs::write(
                self.root.canonical_path().join("native-tls-finished"),
                b"joined cleanup",
            )
            .unwrap();
        }
    }
}

thread_local! {
    static NATIVE_TLS: std::cell::RefCell<Option<TlsHold>> = const { std::cell::RefCell::new(None) };
}

struct CopyHold {
    entered: tokio::sync::oneshot::Sender<()>,
    cancelled: tokio::sync::oneshot::Sender<()>,
    release: mpsc::Receiver<()>,
}

struct ResumeHold {
    entered: tokio::sync::oneshot::Sender<()>,
    release: mpsc::Receiver<()>,
}

impl ToolRunner for CopyRunner {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if request.argv.first().is_some_and(|arg| arg == "dump") {
            return Ok(ToolOutput {
                returncode: 0,
                stdout: crate::test_support::python_build_journal_bytes("healthy"),
                stderr: vec![],
            });
        }
        if let Some(report) = solstone_core_backup_runtime::test_support::dry_run_report(request) {
            return Ok(report);
        }
        match request.argv.first().and_then(|s| s.to_str()) {
            Some("snapshots") => {
                self.listings.fetch_add(1, Ordering::SeqCst);
                if let Some(hold) = self.tls_hold.lock().unwrap().take() {
                    NATIVE_TLS.with(|slot| *slot.borrow_mut() = Some(hold));
                }
                Ok(if self.wrong_key {
                    ToolOutput {
                        stderr: format!("synthetic refusal of {RECOVERY_KEY}").into(),
                        ..output(12, "")
                    }
                } else {
                    output(
                        0,
                        self.catalogs
                            .lock()
                            .unwrap()
                            .pop_front()
                            .as_deref()
                            .unwrap_or(journal_catalog()),
                    )
                })
            }
            Some("restore") => {
                self.copies.fetch_add(1, Ordering::SeqCst);
                self.saw_record.store(
                    matches!(read_whole_journal_restore(&self.root),
                        WholeJournalRestoreReadiness::Pending(record)
                        if record.snapshot_id == JOURNAL_SNAPSHOT_ID && record.subtree == "/original"),
                    Ordering::SeqCst,
                );
                let target = request
                    .argv
                    .windows(2)
                    .find(|a| a[0] == "--target")
                    .unwrap();
                let target = Path::new(&target[1]);
                fs::write(target.join("restored-original"), b"original bytes")?;
                if self.partial_once.swap(false, Ordering::SeqCst) {
                    if let Some(said) = self.partial_says.lock().unwrap().take() {
                        return Ok(ToolOutput {
                            stderr: said.into_bytes(),
                            ..output(1, "")
                        });
                    }
                    return Err(io::Error::new(
                        io::ErrorKind::Interrupted,
                        "partial fixture copy",
                    ));
                }
                assert!(
                    request
                        .argv
                        .windows(2)
                        .any(|pair| pair[0] == "--exclude" && pair[1] == "/config/journal.json")
                );
                fs::write(target.join("restored-derived"), b"derived bytes")?;
                for (file, bytes) in self.brings.lock().unwrap().iter() {
                    fs::create_dir_all(target.join(file).parent().unwrap())?;
                    fs::write(target.join(file), bytes)?;
                }
                Ok(output(0, restore_summary()))
            }
            Some("check") => Ok(ToolOutput {
                stderr: if self.check_exit == 0 {
                    vec![]
                } else {
                    b"synthetic damage".to_vec()
                },
                ..output(self.check_exit, "")
            }),
            Some("tag" | "unlock") => Ok(output(0, "")),
            other => Err(io::Error::other(format!(
                "unexpected fixture command {other:?}"
            ))),
        }
    }

    fn run_cancellable(
        &self,
        request: &ToolRequest<'_>,
        cancellation: &solstone_core_backup::archive_admission::ArchiveCancellation,
    ) -> io::Result<ToolOutput> {
        if request.argv.first().is_some_and(|arg| arg == "dump") {
            return self.run(request);
        }
        if let Some(report) = solstone_core_backup_runtime::test_support::dry_run_report(request) {
            return Ok(report);
        }
        if cancellation.is_cancelled() {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "fixture stopped",
            ));
        }
        let output = self.run(request);
        if request.argv.first().is_some_and(|arg| arg == "restore") {
            let hold = self.after_copy.lock().unwrap().take();
            if let Some(hold) = hold {
                let _ = hold.entered.send(());
                let mut observed = Some(hold.cancelled);
                let deadline = Instant::now() + FIXTURE_WAIT;
                loop {
                    if cancellation.is_cancelled()
                        && let Some(sender) = observed.take()
                    {
                        let _ = sender.send(());
                    }
                    match hold.release.recv_timeout(Duration::from_millis(5)) {
                        Ok(()) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
                        Err(mpsc::RecvTimeoutError::Timeout) => {
                            if Instant::now() >= deadline {
                                return Err(io::Error::new(
                                    io::ErrorKind::TimedOut,
                                    "copy hold expired",
                                ));
                            }
                        }
                    }
                }
                return Err(io::Error::new(
                    io::ErrorKind::Interrupted,
                    "held copy returned",
                ));
            }
        }
        output
    }
}

pub(super) struct Fixture {
    worker: Arc<Mutex<Option<Worker>>>,
    _hooks: Option<RecoveryHooks>,
    pub(super) root: tempfile::TempDir,
    pub(super) retained: Arc<JournalRoot>,
    package: tempfile::TempDir,
    pub(super) deps: crate::BackupWebDeps,
    pub(super) runner: Arc<CopyRunner>,
    pauses: Arc<AtomicUsize>,
    resumes: Arc<AtomicUsize>,
    resume_hold: Arc<Mutex<Option<ResumeHold>>>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let worker = self.worker.lock().unwrap().take();
        drop(worker);
    }
}

impl Fixture {
    pub(super) fn new(partial: bool, wrong_key: bool, check_exit: i32) -> Self {
        let root = crate::test_support::root("fresh");
        let retained = Arc::new(JournalRoot::open(root.path()).unwrap());
        let admitted = begin_target_use_bound(retained.clone()).unwrap();
        let (release, released) = mpsc::channel();
        let path = root.path().to_owned();
        let join = std::thread::spawn(move || {
            let _admitted = admitted;
            released.recv_timeout(FIXTURE_WAIT).unwrap();
            fs::write(path.join("producer-joined"), b"finished before copy").unwrap();
        });
        let worker = Arc::new(Mutex::new(Some(Worker {
            release,
            join: Some(join),
        })));
        let pauses = Arc::new(AtomicUsize::new(0));
        let resumes = Arc::new(AtomicUsize::new(0));
        let stop = worker.clone();
        let paused = pauses.clone();
        let resumed = resumes.clone();
        let resume_hold = Arc::new(Mutex::new(None::<ResumeHold>));
        let resume_gate = resume_hold.clone();
        let resume_root = retained.clone();
        let hooks = register_recovery_hooks(
            "first-restore-consumer",
            retained.clone(),
            move |journal| {
                if !matches!(
                    read_whole_journal_restore(journal),
                    WholeJournalRestoreReadiness::Pending(_)
                ) {
                    return Err("drain preceded durable selection".into());
                }
                let worker = stop.lock().unwrap().take();
                drop(worker);
                paused.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
            move |journal| {
                let hold = resume_gate.lock().unwrap().take();
                if let Some(hold) = hold {
                    let _ = hold.entered.send(());
                    hold.release
                        .recv_timeout(FIXTURE_WAIT)
                        .map_err(|e| e.to_string())?;
                }
                let _admitted =
                    begin_target_use_bound(resume_root.clone()).map_err(|e| e.to_string())?;
                let bytes =
                    fs::read(journal.join("restored-derived")).map_err(|e| e.to_string())?;
                fs::write(journal.join("resumed-read"), bytes).map_err(|e| e.to_string())?;
                resumed.fetch_add(1, Ordering::SeqCst);
                Ok(())
            },
        );
        let runner = Arc::new(CopyRunner {
            catalogs: Default::default(),
            root: root.path().to_owned(),
            copies: AtomicUsize::new(0),
            listings: AtomicUsize::new(0),
            saw_record: AtomicBool::new(false),
            partial_once: AtomicBool::new(partial),
            partial_says: Mutex::default(),
            wrong_key,
            check_exit,
            after_copy: Mutex::new(None),
            tls_hold: Mutex::new(None),
            brings: Mutex::default(),
        });
        let (prepared, package) = prepared(root.path().to_owned(), runner.clone());
        let mut deps = crate::BackupWebDeps::with_root(retained.clone()).unwrap();
        deps.runner = runner.clone();
        deps.executable = prepared.executable;
        deps.clock = prepared.clock;
        deps.journal_maintenance = Arc::new(OkMaintenance);
        Self {
            worker,
            _hooks: Some(hooks),
            root,
            retained,
            package,
            deps,
            runner,
            pauses,
            resumes,
            resume_hold,
        }
    }

    pub(super) async fn stop(&self) {
        let lifetime = self.deps.lifetime();
        lifetime.request_stop();
        let runtime = tokio::runtime::Handle::current();
        assert_eq!(
            tokio::task::spawn_blocking(
                move || lifetime.drain(&runtime, Instant::now() + FIXTURE_WAIT)
            )
            .await
            .unwrap(),
            crate::BackupRouteDrain::Drained
        );
    }
}

#[tokio::test]
async fn setup_restore_records_then_drains_actual_consumer_before_copy_and_resume() {
    let fixture = Fixture::new(false, false, 0);
    let (status, answer) = start(&fixture).await;
    let done = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(done["operation"]["phase"], "done", "{done}");
    assert!(fixture.runner.saw_record.load(Ordering::SeqCst));
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.pauses.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 1);
    assert_eq!(
        fs::read(fixture.root.path().join("resumed-read")).unwrap(),
        b"derived bytes"
    );
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Absent
    ));
}

/// Setup's pause refuses when nothing can stop the work using the journal.
#[tokio::test]
async fn setup_restore_cannot_copy_while_the_journal_is_still_in_use() {
    let mut fixture = Fixture::new(false, false, 0);
    fixture._hooks = None;
    let (status, answer) = start(&fixture).await;
    assert_eq!(status, 409, "{answer}");
    let done = wait_terminal(&fixture.deps).await;
    assert_eq!(done["operation"]["phase"], "error", "{done}");
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert!(!fixture.root.path().join("restored-original").exists());
    fixture.stop().await;
}

struct LateCreatorStage(bool);
impl JournalMaintenance for LateCreatorStage {
    fn full_scan(&self, root: &Path) -> Result<(), JournalMaintenanceError> {
        if self.0 {
            fs::create_dir(root.join(".tmp-offload-00000000000000000000000000000001"))
                .map_err(|_| JournalMaintenanceError)?;
        }
        Ok(())
    }
}

#[tokio::test]
async fn completed_copy_with_creator_stage_keeps_restore_and_every_resume_fenced() {
    use solstone_core_journal_io::whole_journal_restore::whole_journal_restore_blocks;
    for unresolved in [false, true] {
        let mut fixture = Fixture::new(false, false, 0);
        fixture.deps.journal_maintenance = Arc::new(LateCreatorStage(unresolved));
        let (status, answer) = start(&fixture).await;
        assert_eq!(status, if unresolved { 409 } else { 200 }, "{answer}");
        let done = wait_terminal(&fixture.deps).await;
        assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
        assert_eq!(fixture.pauses.load(Ordering::SeqCst), 1);
        assert_eq!(
            fixture.resumes.load(Ordering::SeqCst),
            usize::from(!unresolved),
            "{done}"
        );
        assert_eq!(
            whole_journal_restore_blocks(fixture.root.path()),
            unresolved
        );
        assert_eq!(
            begin_target_use_bound(fixture.retained.clone()).is_err(),
            unresolved
        );
        if unresolved {
            assert_eq!(done["operation"]["phase"], "error", "{done}");
            assert!(matches!(
                read_whole_journal_restore(fixture.root.path()),
                WholeJournalRestoreReadiness::Pending(_)
            ));
            // Exercise the legacy notification too; no later hook may reopen.
            solstone_core_convey_shell::recovery_drain::resume_after_whole_journal_restore(
                fixture.root.path(),
            );
            assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
            assert!(!fixture.root.path().join("resumed-read").exists());
            assert!(
                fixture
                    .root
                    .path()
                    .join(".tmp-offload-00000000000000000000000000000001")
                    .is_dir()
            );
        } else {
            assert_eq!(done["operation"]["phase"], "done", "{done}");
        }
        assert_eq!(
            fs::read(fixture.root.path().join("restored-original")).unwrap(),
            b"original bytes"
        );
        assert_eq!(
            fs::read(fixture.root.path().join("restored-derived")).unwrap(),
            b"derived bytes"
        );
        fixture.stop().await;
    }
}

#[tokio::test]
async fn wrong_key_cannot_publish_selection_pause_consumer_or_copy() {
    let fixture = Fixture::new(false, true, 0);
    let ca = fs::read(fixture.root.path().join("link/ca/cert.pem")).unwrap();
    for op in ["find", "start"] {
        let drain = setup_drain(&fixture.retained);
        let (status, answer) = setup(&fixture.deps, op, chosen_backup(), drain).await;
        assert_eq!(status, 409, "{op}: {answer}");
        assert_eq!(answer["reason_code"], "auth_failed", "{op}: {answer}");
        let said = answer["error_text"].as_str().unwrap_or_default();
        assert!(said.contains("synthetic refusal"), "{op}: {answer}");
        assert!(!answer.to_string().contains(RECOVERY_KEY), "{op}");
    }
    let done = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    assert_eq!(done["operation"]["reason_code"], "auth_failed", "{done}");
    let said = done["operation"]["error_text"].as_str().unwrap_or_default();
    assert!(said.contains("synthetic refusal"), "{done}");
    assert!(!done.to_string().contains(RECOVERY_KEY));
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
    assert_eq!(fixture.pauses.load(Ordering::SeqCst), 0);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert_eq!(
        fs::read(fixture.root.path().join("link/ca/cert.pem")).unwrap(),
        ca
    );
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Absent
    ));
}

#[tokio::test]
async fn partial_initial_copy_is_recorded_and_reconstructed_retry_resumes_after_completion() {
    let fixture = Fixture::new(true, false, 0);
    let (status, answer) = start(&fixture).await;
    assert_eq!(status, 409);
    let cut_off = "the backup tool didn't run to its end: operation interrupted";
    assert_eq!(answer["error_text"], cut_off, "{answer}");
    let failed = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    assert_eq!(failed["operation"]["phase"], "error");
    assert_eq!(failed["operation"]["error_text"], cut_off, "{failed}");
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Pending(_)
    ));
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert_eq!(
        fs::read(fixture.root.path().join("restored-original")).unwrap(),
        b"original bytes"
    );
    assert!(!fixture.root.path().join("restored-derived").exists());
    let new_root = Arc::new(JournalRoot::open(fixture.root.path()).unwrap());
    let mut retry = crate::BackupWebDeps::with_root(new_root).unwrap();
    retry.runner = fixture.runner.clone();
    retry.executable = fixture.package.path().join("bin/solstone");
    retry.journal_maintenance = Arc::new(OkMaintenance);
    let retained = retry.retained_root().unwrap();
    let body = serde_json::to_vec(&restore_body()).unwrap();
    let result = tokio::task::spawn_blocking(move || {
        crate::recover_recorded_journal_with(&retry, &body, &mut || pause(&retained))
    })
    .await
    .unwrap();
    assert_eq!(result, Ok(()));
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 2);
    assert_eq!(fixture.pauses.load(Ordering::SeqCst), 2);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 1);
    assert_eq!(
        fs::read(fixture.root.path().join("resumed-read")).unwrap(),
        b"derived bytes"
    );
    assert!(fixture.retained.revalidate_canonical_binding().is_ok());
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Absent
    ));
}

#[tokio::test]
async fn a_copy_that_failed_says_what_the_backup_tool_said_without_the_key() {
    for (said, kept) in [
        (
            "Fatal: synthetic: no space left".to_owned(),
            Some("Fatal: synthetic: no space left"),
        ),
        (format!("synthetic {RECOVERY_KEY}"), None),
    ] {
        let fixture = Fixture::new(true, false, 0);
        *fixture.runner.partial_says.lock().unwrap() = Some(said);
        let (status, answer) = start(&fixture).await;
        assert_eq!(status, 409, "{answer}");
        let failed = wait_terminal(&fixture.deps).await;
        fixture.stop().await;
        for said in [&answer["error_text"], &failed["operation"]["error_text"]] {
            match kept {
                Some(kept) => assert_eq!(said, kept, "{answer}"),
                None => assert!(!said.to_string().contains(RECOVERY_KEY), "{answer}"),
            }
        }
    }
}

#[tokio::test]
async fn a_hosted_choice_whose_credentials_were_refused_is_kept_for_a_later_page() {
    let mut fixture = Fixture::new(false, false, 0);
    hold_a_hosted_choice(&mut fixture);
    fixture.deps.http = Arc::new(HttpScript::with_responses(vec![Err(HttpError::Timeout)]));
    let body = json!({"snapshot_id": JOURNAL_SNAPSHOT_ID});
    let (status, answer) = running(&fixture, "hosted/choose", body).await.unwrap();
    assert_eq!(status, 409, "{answer}");
    assert_eq!(answer["reason_code"], "broker_unreachable", "{answer}");
    assert_eq!(answer["error_text"], "timed out", "{answer}");
    let kept = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    assert_eq!(kept["operation"]["phase"], "error", "{kept}");
    assert_eq!(kept["operation"]["reason_code"], "broker_unreachable");
    assert_eq!(kept["operation"]["error_text"], "timed out");
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn failed_integrity_does_not_publish_mobile_readiness_or_resume() {
    let fixture = Fixture::new(false, false, 1);
    let (status, answer) = start(&fixture).await;
    assert_eq!(status, 409);
    assert_eq!(answer["error_text"], "synthetic damage", "{answer}");
    let done = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    assert_eq!(done["operation"]["phase"], "error", "{done}");
    assert_eq!(done["operation"]["error_text"], "synthetic damage");
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Pending(_)
    ));
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
}

#[tokio::test]
async fn first_copy_stop_and_active_own_the_actual_generation_until_native_return() {
    first_copy_stop_and_active_own_the_copy(false).await;
    first_copy_stop_and_active_own_the_copy(true).await;
}

/// Through setup's `hosted/choose`, or its `start` for the owner's own storage.
async fn first_copy_stop_and_active_own_the_copy(hosted: bool) {
    let mut fixture = Fixture::new(false, false, 0);
    if hosted {
        hold_a_hosted_choice(&mut fixture);
    }
    let (entered, observing) = tokio::sync::oneshot::channel();
    let (cancelled, observed_cancel) = tokio::sync::oneshot::channel();
    let (release, released) = mpsc::channel();
    *fixture.runner.after_copy.lock().unwrap() = Some(CopyHold {
        entered,
        cancelled,
        release: released,
    });
    let restoring = if hosted {
        let chosen = json!({"snapshot_id": JOURNAL_SNAPSHOT_ID});
        running(&fixture, "hosted/choose", chosen)
    } else {
        start_running(&fixture)
    };
    tokio::time::timeout(FIXTURE_WAIT, observing)
        .await
        .unwrap()
        .unwrap();
    let active_before =
        crate::recorded_journal_recovery_active(&fixture.deps, &tokio::runtime::Handle::current())
            .unwrap();
    let deps = fixture.deps.clone();
    let mut stop = tokio::task::spawn_blocking(move || {
        crate::stop_recorded_journal(&deps, &tokio::runtime::Handle::current())
    });
    let (returned_early, stop_result) = tokio::time::timeout(FIXTURE_WAIT, async {
        tokio::select! {
            result = &mut stop => (true, Some(result.unwrap())),
            result = observed_cancel => {
                result.unwrap();
                (stop.is_finished(), None)
            }
        }
    })
    .await
    .unwrap();
    release.send(()).unwrap();
    let stop_result = match stop_result {
        Some(result) => result,
        None => tokio::time::timeout(FIXTURE_WAIT, stop)
            .await
            .unwrap()
            .unwrap(),
    };
    assert_eq!(restoring.await.unwrap().0, 409);
    let done = wait_terminal(&fixture.deps).await;
    fixture.stop().await;
    eprintln!(
        "first_stop hosted={hosted} active_before={active_before} returned_early={returned_early} terminal={done}"
    );
    assert!(
        active_before && !returned_early,
        "first-copy generation escaped recovery Stop"
    );
    assert_eq!(stop_result, Ok(()));
    assert_eq!(done["operation"]["phase"], "error");
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert!(matches!(
        read_whole_journal_restore(fixture.root.path()),
        WholeJournalRestoreReadiness::Pending(_)
    ));
}

#[tokio::test]
async fn recovery_stop_waits_for_the_hosted_listing_threads_native_tls_cleanup() {
    let mut fixture = Fixture::new(false, false, 0);
    drop(fixture.worker.lock().unwrap().take());
    fixture.deps.http = Arc::new(approved(&crate::test_support::hosted_binding()));
    let (entered, observing) = tokio::sync::oneshot::channel();
    let (release, released) = mpsc::channel();
    *fixture.runner.tls_hold.lock().unwrap() = Some(TlsHold {
        root: fixture.retained.clone(),
        entered,
        release: released,
    });
    sign_in(&fixture.deps).await;
    tokio::time::timeout(FIXTURE_WAIT, observing)
        .await
        .unwrap()
        .unwrap();
    let deps = fixture.deps.clone();
    let mut stop = tokio::task::spawn_blocking(move || {
        crate::stop_recorded_journal(&deps, &tokio::runtime::Handle::current())
    });
    let duplicate_deps = fixture.deps.clone();
    let duplicate = tokio::task::spawn_blocking(move || {
        crate::stop_recorded_journal(&duplicate_deps, &tokio::runtime::Handle::current())
    });
    let deadline = tokio::time::Instant::now() + FIXTURE_WAIT;
    while fixture
        .deps
        .operations
        .lock()
        .unwrap()
        .recovery_controls_in_flight
        < 2
    {
        fixture_tick(deadline).await.unwrap();
    }
    let early = tokio::time::timeout(Duration::from_millis(30), &mut stop).await;
    let returned_early = early.is_ok();
    let duplicate_returned_early = duplicate.is_finished();
    release.send(()).unwrap();
    let result = match early {
        Ok(result) => result.unwrap(),
        Err(_) => tokio::time::timeout(FIXTURE_WAIT, stop)
            .await
            .unwrap()
            .unwrap(),
    };
    let duplicate_result = tokio::time::timeout(FIXTURE_WAIT, duplicate)
        .await
        .unwrap()
        .unwrap();
    let reusable = !fixture
        .deps
        .operations
        .lock()
        .unwrap()
        .cancellation
        .is_cancelled();
    fixture.stop().await;
    eprintln!("listing_tls stop_returned_before_cleanup={returned_early}");
    assert!(
        !returned_early && !duplicate_returned_early,
        "Stop returned before actual native thread join"
    );
    assert_eq!(result, Ok(()));
    assert_eq!(duplicate_result, Ok(()));
    assert!(reusable);
    assert_eq!(
        fs::read(fixture.root.path().join("native-tls-finished")).unwrap(),
        b"joined cleanup"
    );
}

#[tokio::test]
async fn recorded_retry_frame_stays_active_until_actual_resume_returns() {
    let fixture = Fixture::new(true, false, 0);
    assert_eq!(start(&fixture).await.0, 409);
    assert_eq!(
        wait_terminal(&fixture.deps).await["operation"]["phase"],
        "error"
    );
    fixture.stop().await;
    let (entered, observing) = tokio::sync::oneshot::channel();
    let (release, released) = mpsc::channel();
    *fixture.resume_hold.lock().unwrap() = Some(ResumeHold {
        entered,
        release: released,
    });
    let mut retry = crate::BackupWebDeps::with_root(fixture.retained.clone()).unwrap();
    retry.runner = fixture.runner.clone();
    retry.executable = fixture.package.path().join("bin/solstone");
    retry.journal_maintenance = Arc::new(OkMaintenance);
    let work = retry.clone();
    let root = retry.retained_root().unwrap();
    let body = serde_json::to_vec(&restore_body()).unwrap();
    let retry_task = tokio::task::spawn_blocking(move || {
        crate::recover_recorded_journal_with(&work, &body, &mut || pause(&root))
    });
    tokio::time::timeout(FIXTURE_WAIT, observing)
        .await
        .unwrap()
        .unwrap();
    let active =
        crate::recorded_journal_recovery_active(&retry, &tokio::runtime::Handle::current())
            .unwrap();
    let stopping = retry.clone();
    let mut stop = tokio::task::spawn_blocking(move || {
        crate::stop_recorded_journal(&stopping, &tokio::runtime::Handle::current())
    });
    let early = tokio::time::timeout(Duration::from_millis(30), &mut stop).await;
    let returned_early = early.is_ok();
    release.send(()).unwrap();
    let stop_result = match early {
        Ok(result) => result.unwrap(),
        Err(_) => tokio::time::timeout(FIXTURE_WAIT, stop)
            .await
            .unwrap()
            .unwrap(),
    };
    let result = tokio::time::timeout(FIXTURE_WAIT, retry_task)
        .await
        .unwrap()
        .unwrap();
    assert!(
        active && !returned_early,
        "retry frame finished before its resume owner"
    );
    assert_eq!(stop_result, Ok(()));
    assert!(
        result.is_err(),
        "Stop must remain visible after the joined resume"
    );
    assert_eq!(
        fs::read(fixture.root.path().join("resumed-read")).unwrap(),
        b"derived bytes"
    );
}

#[tokio::test]
async fn hosted_restore_receiving_mode_write_cannot_touch_a_replacement_root() {
    let mut observations = Vec::new();
    for replace_root in [false, true] {
        let mut fixture = Fixture::new(false, false, 0);
        fixture.deps.http = Arc::new(HttpScript::with_responses(vec![
            Ok(credentials_response()),
            Ok(credentials_response()),
        ]));
        solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path())
            .unwrap();
        let listed =
            approve_hosted_restore(&fixture.deps, crate::test_support::hosted_binding()).await;
        assert_eq!(listed.phase, "choose_backup");
        let retired = fixture.package.path().join("completed-original");
        let replace = replace_root.then(|| (fixture.root.path().to_owned(), retired.clone()));
        let retained = fixture.retained.clone();
        let (status, answer) = setup(
            &fixture.deps,
            "hosted/choose",
            json!({"snapshot_id": JOURNAL_SNAPSHOT_ID}),
            Box::new(move || {
                pause_admitted_work(retained.clone()).map(|phase| {
                    Box::new(ReceivingPhase(phase, replace.clone()))
                        as Box<dyn crate::PausedRestore>
                })
            }),
        )
        .await;
        assert_eq!(status, if replace_root { 409 } else { 200 }, "{answer}");
        let terminal = settled_view(&fixture.deps).await;
        fixture.stop().await;
        let replacement_entries = if replace_root {
            assert_eq!(
                fs::read(retired.join("restored-original")).unwrap(),
                b"original bytes"
            );
            assert_eq!(
                fs::read(retired.join("resumed-read")).unwrap(),
                b"derived bytes"
            );
            assert_eq!(
                fs::read(fixture.root.path().join("sentinel")).unwrap(),
                b"replacement owner"
            );
            fs::read_dir(fixture.root.path()).unwrap().count()
        } else {
            assert_eq!(
                solstone_core_backup::get_backup_config(fixture.root.path()).unwrap()["mode"],
                "operated"
            );
            0
        };
        assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
        observations.push((replace_root, terminal.phase, replacement_entries));
    }
    eprintln!("hosted receiving mode observations={observations:?}");
    assert_eq!(observations[0], (false, "done".into(), 0));
    assert_eq!(
        observations[1],
        (true, "error".into(), 1),
        "hosted post-restore mode publication escaped the original root"
    );
}

/// A sign-in answered for `binding`, then its storage credentials.
fn approved(binding: &solstone_core_backup::HostedBinding) -> HttpScript {
    let body = json!({
        "status": "approved",
        "broker_endpoint": binding.broker_endpoint,
        "account_id": binding.account_id,
        "instance_id": binding.instance_id,
        "bucket": binding.bucket,
        "prefix": binding.prefix,
        "broker_token": binding.broker_token,
    });
    HttpScript::with_responses(vec![Ok(credentials_response())]).with_poll_responses(vec![Ok(
        solstone_core_backup_runtime::hosted_runtime::HttpResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&body).unwrap(),
        },
    )])
}

/// Setup's steps up to the owner's approval in the portal.
async fn sign_in(deps: &crate::BackupWebDeps) -> Value {
    let (status, body) = init_api(deps, "hosted/prepare", json!({})).await;
    assert_eq!(status, 200, "{body}");
    let capability = json!({"capability": body["capability"]});
    let mut keyed = capability.clone();
    keyed["recovery_key"] = json!(RECOVERY_KEY);
    for (op, body) in [
        ("hosted/key", &keyed),
        ("hosted/arm", &capability),
        ("hosted/activate", &capability),
    ] {
        let (status, answer) = init_api(deps, op, body.clone()).await;
        assert_eq!(status, 200, "{op}: {answer}");
    }
    capability
}

/// The owner signed in and is choosing among the backups found.
fn hold_a_hosted_choice(fixture: &mut Fixture) {
    fixture.deps.http = Arc::new(HttpScript::with_responses(vec![Ok(credentials_response())]));
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    *fixture.deps.init_hosted_choice.lock().unwrap() = Some(crate::init_restore::HostedChoice {
        binding: crate::test_support::hosted_binding(),
        recovery_key: RECOVERY_KEY.into(),
        backups: vec![solstone_core_backup_runtime::restore::JournalBackup {
            id: JOURNAL_SNAPSHOT_ID.into(),
            time: "2026-01-01T00:00:00+00:00".into(),
            subtree: "/original".into(),
        }],
    });
}

/// A restore grant, and a binding the sign-in saves.
fn both_kinds_of_binding() -> [solstone_core_backup::HostedBinding; 2] {
    let saved = crate::test_support::hosted_binding();
    let grant = solstone_core_backup::HostedBinding {
        broker_token: "restore1.test-grant".into(),
        ..saved.clone()
    };
    assert!(grant.is_restore_grant() && !saved.is_restore_grant());
    [grant, saved]
}

#[tokio::test]
async fn going_back_while_hosted_storage_credentials_are_on_their_way_restores_nothing() {
    use solstone_core_backup_runtime::restore_sweep::is_init_restore;
    for binding in both_kinds_of_binding() {
        let mut fixture = Fixture::new(false, false, 0);
        // Setup has nothing of its own running in the journal.
        drop(fixture.worker.lock().unwrap().take());
        let hold = Hold::new();
        fixture.deps.http = Arc::new(approved(&binding).with_hold_after(1, hold.clone()));
        let deps = &fixture.deps;

        let capability = sign_in(deps).await;
        wait_started_or_terminal(&hold, deps, fixture_generation(deps).await)
            .await
            .expect("the credentials were asked for");

        // Back: the page ignores the refused cancel and abandons.
        let (status, refused) = init_api(deps, "hosted/cancel", capability).await;
        assert_eq!(status, 400, "{refused}");
        assert_eq!(refused["reason_code"], "backup_busy");
        assert!(is_init_restore(fixture.root.path()));
        let (status, abandoned) = init_api(deps, "abandon", json!({})).await;
        assert_eq!(status, 200, "{abandoned}");
        assert!(!is_init_restore(fixture.root.path()));

        hold.release().await;
        let done = wait_terminal(deps).await;
        assert_eq!(
            fixture.runner.copies.load(Ordering::SeqCst),
            0,
            "a backup nobody chose was restored: {done}"
        );
        assert_eq!(fixture.runner.listings.load(Ordering::SeqCst), 0);
        assert_eq!(done["operation"]["phase"], "error", "{done}");
        assert_eq!(done["operation"]["reason_code"], "cancelled", "{done}");
        assert_eq!(fixture.pauses.load(Ordering::SeqCst), 0);
        assert!(!fixture.root.path().join("restored-original").exists());
        assert!(matches!(
            read_whole_journal_restore(fixture.root.path()),
            WholeJournalRestoreReadiness::Absent
        ));

        // Nothing is left that would refuse the next try.
        assert!(solstone_core_backup::load_hosted_binding(fixture.root.path()).is_none());
        let (status, again) = init_api(deps, "hosted/prepare", json!({})).await;
        assert_eq!(status, 200, "{again}");
        fixture.stop().await;
    }
}

#[tokio::test]
async fn an_approved_hosted_sign_in_lists_only_for_setup_or_a_recorded_restore() {
    use solstone_core_backup_runtime::restore_sweep::mark_init_restore;
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreSource, publish_whole_journal_restore,
    };
    for binding in both_kinds_of_binding() {
        for (marked, recorded) in [(true, false), (false, true), (false, false)] {
            let mut fixture = Fixture::new(false, false, 0);
            fixture.deps.http =
                Arc::new(HttpScript::with_responses(vec![Ok(credentials_response())]));
            if marked {
                mark_init_restore(fixture.root.path()).unwrap();
            }
            if recorded {
                publish_whole_journal_restore(
                    fixture.root.path(),
                    &WholeJournalRestoreSource::Hosted {
                        account_id: binding.account_id.clone(),
                        instance_id: binding.instance_id.clone(),
                        bucket: binding.bucket.clone(),
                        prefix: binding.prefix.clone(),
                    },
                    JOURNAL_SNAPSHOT_ID,
                    "/original",
                )
                .unwrap();
            }
            let deps = fixture.deps.clone();
            let approved = binding.clone();
            let terminal = tokio::task::spawn_blocking(move || {
                crate::consume_hosted(
                    &deps,
                    "restore_hosted".into(),
                    approved,
                    Some(RECOVERY_KEY.into()),
                )
            })
            .await
            .unwrap();
            let state = format!("marked={marked} recorded={recorded}");
            let held = fixture.deps.init_hosted_choice.lock().unwrap().is_some();
            if marked || recorded {
                assert_eq!(terminal.phase, "choose_backup", "{state}");
                assert!(held, "{state}");
            } else {
                assert_eq!(terminal.phase, "error", "{state}");
                assert_eq!(
                    terminal.reason_code.as_deref(),
                    Some("cancelled"),
                    "{state}"
                );
                assert!(!held, "{state}");
            }
            assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0, "{state}");
            assert_eq!(
                fixture.runner.listings.load(Ordering::SeqCst),
                usize::from(marked || recorded),
                "{state}"
            );
            fixture.stop().await;
        }
    }
}

#[tokio::test]
async fn a_refused_hosted_restore_leaves_no_saved_sign_in_of_its_own() {
    let mut fixture = Fixture::new(false, false, 0);
    let credentials = || Ok(credentials_response());
    fixture.deps.http = Arc::new(HttpScript::with_responses(vec![
        credentials(),
        credentials(),
    ]));
    // Back was pressed before the worker saved the sign-in it was given.
    let [_, saved] = both_kinds_of_binding();
    let view = approve_hosted_restore(&fixture.deps, saved.clone()).await;
    assert_eq!(view.reason_code.as_deref(), Some("cancelled"));
    assert!(solstone_core_backup::load_hosted_binding(fixture.root.path()).is_none());
    let (status, prepared) = init_api(&fixture.deps, "hosted/prepare", json!({})).await;
    assert_eq!(status, 200, "{prepared}");

    // A sign-in saved by anything else is not this restore's to remove.
    solstone_core_backup_runtime::restore_sweep::abandon_init_restore(fixture.root.path()).unwrap();
    let other = solstone_core_backup::HostedBinding {
        account_id: "another-account".into(),
        ..saved.clone()
    };
    crate::save_hosted_binding(fixture.root.path(), &other).unwrap();
    let deps = fixture.deps.clone();
    let terminal = tokio::task::spawn_blocking(move || {
        let key = Some(RECOVERY_KEY.into());
        crate::consume_hosted(&deps, "restore_hosted".into(), saved, key)
    })
    .await
    .unwrap();
    assert_eq!(terminal.reason_code.as_deref(), Some("cancelled"));
    assert!(solstone_core_backup::load_hosted_binding(fixture.root.path()) == Some(other));
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
    fixture.stop().await;
}

#[tokio::test]
async fn a_failed_credentials_answer_keeps_its_status_and_none_of_what_it_held() {
    let refused = || {
        Ok(HttpResponse {
            status: 503,
            headers: vec![],
            body: br#"{"session_token":"synthetic-reply"}"#.to_vec(),
        })
    };
    let said_only_the_status = |said: Option<&str>, whole: &str| {
        assert_eq!(said, Some("HTTP 503"), "{whole}");
        let binding = crate::test_support::hosted_binding();
        for secret in ["synthetic-reply", &binding.broker_token, RECOVERY_KEY] {
            assert!(!whole.contains(secret), "{whole}");
        }
    };
    for choosing in [false, true] {
        let mut fixture = Fixture::new(false, false, 0);
        let responses = if choosing {
            vec![Ok(credentials_response()), refused()]
        } else {
            vec![refused()]
        };
        fixture.deps.http = Arc::new(HttpScript::with_responses(responses));
        solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path())
            .unwrap();
        let [grant, _] = both_kinds_of_binding();
        let view = approve_hosted_restore(&fixture.deps, grant).await;
        if choosing {
            assert_eq!(view.phase, "choose_backup");
            let (status, answer) = setup(
                &fixture.deps,
                "hosted/choose",
                json!({"snapshot_id": JOURNAL_SNAPSHOT_ID}),
                setup_drain(&fixture.retained),
            )
            .await;
            assert_eq!(status, 409, "{answer}");
            assert_eq!(answer["reason_code"], "broker_error");
            said_only_the_status(answer["error_text"].as_str(), &answer.to_string());
        } else {
            assert_eq!(view.reason_code.as_deref(), Some("broker_error"));
            said_only_the_status(view.error_text.as_deref(), &format!("{view:?}"));
        }
        assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
        fixture.stop().await;
    }
}

#[tokio::test]
async fn a_lapsed_plan_refuses_a_hosted_setup_restore() {
    let mut fixture = Fixture::new(false, false, 0);
    fixture.deps.http = Arc::new(HttpScript::with_responses(vec![Ok(HttpResponse {
        status: 402,
        headers: vec![],
        body: vec![],
    })]));
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    let [grant, _] = both_kinds_of_binding();
    let view = approve_hosted_restore(&fixture.deps, grant).await;
    assert_eq!(view.phase, "error");
    assert_eq!(
        view.reason_code.as_deref(),
        Some("hosted_entitlement_inactive")
    );
    fixture.stop().await;
}

#[tokio::test]
async fn a_replaced_journal_folder_is_refused_before_the_credentials_are_asked_for() {
    let mut fixture = Fixture::new(false, false, 0);
    let http = Arc::new(HttpScript::with_responses(vec![Ok(credentials_response())]));
    fixture.deps.http = http.clone();
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    let retired = fixture.package.path().join("retired");
    fs::rename(fixture.root.path(), &retired).unwrap();
    fs::create_dir(fixture.root.path()).unwrap();
    let [grant, _] = both_kinds_of_binding();
    let view = approve_hosted_restore(&fixture.deps, grant).await;
    assert_eq!(
        view.reason_code.as_deref(),
        Some("destination_admission_failed")
    );
    assert_eq!(http.request_count(), 0);
    assert_eq!(fs::read_dir(fixture.root.path()).unwrap().count(), 0);
    fixture.stop().await;
}

#[tokio::test]
async fn setup_hosted_restore_publishes_operated_mode_once_the_journal_resumes() {
    let mut fixture = Fixture::new(false, false, 0);
    hold_a_hosted_choice(&mut fixture);
    // The drain setup uses on every desktop: it holds the journal for the
    // restore until the paused attempt resumes.
    let retained = fixture.retained.clone();
    let drain: crate::init_restore::Drain = Box::new(move || {
        pause_admitted_work(retained.clone())
            .map(|phase| Box::new(Phase(phase)) as Box<dyn crate::PausedRestore>)
    });
    let response = crate::init_restore::api(
        fixture.deps.clone(),
        "hosted/choose".into(),
        axum::body::Bytes::from(
            serde_json::to_vec(&json!({"snapshot_id": JOURNAL_SNAPSHOT_ID})).unwrap(),
        ),
        drain,
    )
    .await;
    assert_eq!(response.status().as_u16(), 200);
    let view = fixture
        .deps
        .operations
        .lock()
        .unwrap()
        .current
        .as_ref()
        .map(|slot| slot.view.clone())
        .unwrap();
    assert_eq!(view.kind, "restore_recovery");
    assert_eq!(view.phase, "done", "{:?}", view.report);
    assert_eq!(view.reason_code, None);
    assert_eq!(
        view.report.as_ref().unwrap()["configuration_publication"]["confirmed"],
        true
    );
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 1);
    assert_eq!(
        solstone_core_backup::get_backup_config(fixture.root.path()).unwrap()["mode"],
        "operated"
    );
    fixture.stop().await;
}

#[tokio::test]
async fn setup_hosted_choose_retries_after_missing_and_duplicate_snapshot_refusals() {
    let mut fixture = Fixture::new(false, false, 0);
    let script = Arc::new(HttpScript::with_responses(vec![Ok(credentials_response())]));
    fixture.deps.http = script.clone();
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    *fixture.deps.init_hosted_choice.lock().unwrap() = Some(crate::init_restore::HostedChoice {
        binding: crate::test_support::hosted_binding(),
        recovery_key: RECOVERY_KEY.into(),
        backups: vec![
            solstone_core_backup_runtime::restore::JournalBackup {
                id: "dup-snapshot".into(),
                time: "2026-01-03T00:00:00+00:00".into(),
                subtree: "/a".into(),
            },
            solstone_core_backup_runtime::restore::JournalBackup {
                id: JOURNAL_SNAPSHOT_ID.into(),
                time: "2026-01-02T00:00:00+00:00".into(),
                subtree: "/original".into(),
            },
            solstone_core_backup_runtime::restore::JournalBackup {
                id: "dup-snapshot".into(),
                time: "2026-01-01T00:00:00+00:00".into(),
                subtree: "/b".into(),
            },
        ],
    });
    let make_drain = |retained: Arc<JournalRoot>| -> crate::init_restore::Drain {
        Box::new(move || {
            pause_admitted_work(retained.clone())
                .map(|phase| Box::new(Phase(phase)) as Box<dyn crate::PausedRestore>)
        })
    };

    for (bad_id, expected_reason) in [
        ("missing-snapshot", "snapshot_catalog_invalid"),
        ("dup-snapshot", "snapshot_selection_ambiguous"),
    ] {
        let resp = crate::init_restore::api(
            fixture.deps.clone(),
            "hosted/choose".into(),
            axum::body::Bytes::from(serde_json::to_vec(&json!({"snapshot_id": bad_id})).unwrap()),
            make_drain(fixture.retained.clone()),
        )
        .await;
        assert_eq!(resp.status().as_u16(), 409);
        let body: serde_json::Value = serde_json::from_slice(
            &axum::body::to_bytes(resp.into_body(), usize::MAX)
                .await
                .unwrap(),
        )
        .unwrap();
        assert_eq!(body["reason_code"], expected_reason);
        assert_eq!(script.requests.lock().unwrap().len(), 0);
        assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 0);
    }

    // Retry with the unique snapshot succeeds and atomically consumes init_hosted_choice.
    let resp = crate::init_restore::api(
        fixture.deps.clone(),
        "hosted/choose".into(),
        axum::body::Bytes::from(
            serde_json::to_vec(&json!({"snapshot_id": JOURNAL_SNAPSHOT_ID})).unwrap(),
        ),
        make_drain(fixture.retained.clone()),
    )
    .await;
    assert_eq!(resp.status().as_u16(), 200);
    assert_eq!(script.requests.lock().unwrap().len(), 1);
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
    assert!(fixture.deps.init_hosted_choice.lock().unwrap().is_none());

    let replay = crate::init_restore::api(
        fixture.deps.clone(),
        "hosted/choose".into(),
        axum::body::Bytes::from(
            serde_json::to_vec(&json!({"snapshot_id": JOURNAL_SNAPSHOT_ID})).unwrap(),
        ),
        make_drain(fixture.retained.clone()),
    )
    .await;
    assert_eq!(replay.status().as_u16(), 409);
    let replay_body: serde_json::Value = serde_json::from_slice(
        &axum::body::to_bytes(replay.into_body(), usize::MAX)
            .await
            .unwrap(),
    )
    .unwrap();
    assert_eq!(replay_body["reason_code"], "invalid_operation_for_state");
    fixture.stop().await;
}

#[tokio::test]
async fn choosing_a_provisional_hosted_backup_confirms_only_after_integrity_and_keeps_the_successor()
 {
    for check_exit in [0, 1] {
        let mut fixture = Fixture::new(false, false, check_exit);
        let instance_id = super::write_test_committed_identity(fixture.root.path());
        let grant = solstone_core_backup::HostedBinding {
            instance_id,
            broker_token: "restore1.test-grant".into(),
            broker_endpoint: fixture.deps.portal_base.clone(),
            ..crate::test_support::hosted_binding()
        };
        let script = Arc::new(HttpScript::with_responses(vec![
            Ok(credentials_response()),
            Ok(solstone_core_backup_runtime::hosted_runtime::HttpResponse {
                status: 200,
                headers: vec![],
                body: br#"{"broker_token":"verified-successor"}"#.to_vec(),
            }),
            Ok(credentials_response()),
        ]));
        fixture.deps.http = script.clone();
        solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path())
            .unwrap();
        *fixture.deps.init_hosted_choice.lock().unwrap() =
            Some(crate::init_restore::HostedChoice {
                binding: grant,
                recovery_key: RECOVERY_KEY.into(),
                backups: vec![solstone_core_backup_runtime::restore::JournalBackup {
                    id: JOURNAL_SNAPSHOT_ID.into(),
                    time: "2026-01-01T00:00:00Z".into(),
                    subtree: "/original".into(),
                }],
            });
        let root = fixture.retained.clone();
        let drain: crate::init_restore::Drain = Box::new(move || {
            pause_admitted_work(root.clone())
                .map(|p| Box::new(Phase(p)) as Box<dyn crate::PausedRestore>)
        });
        let response = crate::init_restore::api(
            fixture.deps.clone(),
            "hosted/choose".into(),
            serde_json::to_vec(&json!({"snapshot_id":JOURNAL_SNAPSHOT_ID}))
                .unwrap()
                .into(),
            drain,
        )
        .await;
        let scopes: Vec<String> = script
            .requests
            .lock()
            .unwrap()
            .iter()
            .map(|r| {
                serde_json::from_slice::<serde_json::Value>(&r.body).unwrap()["scope"]
                    .as_str()
                    .unwrap()
                    .to_string()
            })
            .collect();
        if check_exit == 0 {
            assert_eq!(scopes, ["restore", "restore-confirm", "maintenance"]);
            assert_eq!(response.status().as_u16(), 200);
            assert_eq!(
                solstone_core_backup::load_hosted_binding(fixture.root.path())
                    .unwrap()
                    .broker_token,
                "verified-successor"
            );
            assert!(
                crate::hosted_transfer::pending(fixture.retained.clone())
                    .unwrap()
                    .is_none()
            );
        } else {
            assert_eq!(scopes, ["restore"]);
            assert_ne!(response.status().as_u16(), 200);
            assert!(
                crate::hosted_transfer::pending(fixture.retained.clone())
                    .unwrap()
                    .is_some()
            );
        }
        fixture.stop().await;
    }
}

#[tokio::test]
async fn desktop_hosted_restore_can_retry_a_lost_confirmation_response() {
    let mut fixture = Fixture::new(false, false, 0);
    solstone_core_backup_runtime::restore_sweep::mark_init_restore(fixture.root.path()).unwrap();
    let grant = solstone_core_backup::HostedBinding {
        instance_id: super::write_test_committed_identity(fixture.root.path()),
        broker_token: "restore1.test-grant".into(),
        broker_endpoint: fixture.deps.portal_base.clone(),
        ..crate::test_support::hosted_binding()
    };
    let initial = journal_catalog().to_owned();
    let mut with_newer: Vec<Value> = serde_json::from_str(&initial).unwrap();
    let mut newer = with_newer[0].clone();
    let newer_id = "a".repeat(64);
    newer["time"] = json!("2026-01-02T00:00:00Z");
    newer["id"] = json!(newer_id);
    with_newer.push(newer);
    let original = serde_json::to_string(&with_newer).unwrap();
    with_newer[1]["original"] = json!(newer_id);
    with_newer[1]["id"] = json!("b".repeat(64));
    let retagged = serde_json::to_string(&with_newer).unwrap();
    *fixture.runner.catalogs.lock().unwrap() = [
        initial.clone(),
        original,
        initial,
        retagged.clone(),
        retagged,
    ]
    .into();
    let key = RECOVERY_KEY;
    let script = Arc::new(HttpScript::with_responses(vec![
        Ok(credentials_response()),
        Ok(credentials_response()),
        Err(solstone_core_backup_runtime::hosted_runtime::HttpError::Timeout),
        Ok(credentials_response()),
        Ok(credentials_response()),
        Ok(solstone_core_backup_runtime::hosted_runtime::HttpResponse {
            status: 200,
            headers: vec![],
            body: br#"{"broker_token":"confirmed-successor"}"#.to_vec(),
        }),
        Ok(credentials_response()),
    ]));
    fixture.deps.http = script;
    let listed = approve_hosted_restore(&fixture.deps, grant).await;
    assert_eq!(listed.phase, "choose_backup");
    let (status, answer) = setup(
        &fixture.deps,
        "hosted/choose",
        json!({"snapshot_id": JOURNAL_SNAPSHOT_ID}),
        setup_drain(&fixture.retained),
    )
    .await;
    assert_eq!(status, 409, "{answer}");
    assert_eq!(settled_view(&fixture.deps).await.phase, "error");
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert!(
        crate::hosted_transfer::pending(fixture.retained.clone())
            .unwrap()
            .is_some()
    );
    // The newer snapshot disappears from the first retry's listing. The restore
    // stays pending. Returning its retagged descendant permits the next retry.
    let deps = fixture.deps.clone();
    let retained = fixture.retained.clone();
    let result = tokio::task::spawn_blocking(move || {
        let body = serde_json::to_vec(&json!({"recovery_key": key})).unwrap();
        crate::recover_recorded_journal_with(&deps, &body, &mut || pause(&retained))
    })
    .await
    .unwrap();
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 0);
    assert!(
        crate::hosted_transfer::pending(fixture.retained.clone())
            .unwrap()
            .is_some()
    );
    assert_eq!(result, Err("snapshot_list_failed".into()));
    let deps = fixture.deps.clone();
    let retained = fixture.retained.clone();
    let result = tokio::task::spawn_blocking(move || {
        let body = serde_json::to_vec(&json!({"recovery_key": key})).unwrap();
        crate::recover_recorded_journal_with(&deps, &body, &mut || pause(&retained))
    })
    .await
    .unwrap();
    assert_eq!(result, Ok(()));
    assert_eq!(fixture.resumes.load(Ordering::SeqCst), 1);
    assert_eq!(
        solstone_core_backup::load_hosted_binding(fixture.root.path())
            .unwrap()
            .broker_token,
        "confirmed-successor"
    );
    fixture.stop().await;
}

#[tokio::test]
async fn mode_receiving_preserves_real_restore_and_published_uncertainty() {
    use solstone_core_journal_config_write::BoundConfigOutcome;
    use solstone_core_journal_io::{BoundPublicationPrimitive, run_with_bound_publication_faults};
    let fixture = Fixture::new(false, false, 0);
    let (status, answer) = start(&fixture).await;
    assert_eq!(status, 200, "{answer}");
    let terminal = crate::operation::Terminal::restore("done", None, None, None);
    assert_eq!(fixture.runner.copies.load(Ordering::SeqCst), 1);
    let before = solstone_core_journal_config::read_journal_config(fixture.root.path())
        .unwrap()
        .config
        .unwrap();
    let (terminal, faults) =
        run_with_bound_publication_faults([(BoundPublicationPrimitive::ParentSync, 1, 5)], || {
            crate::first_restore::finish_hosted_mode(
                &fixture.deps,
                fixture.retained.clone(),
                terminal,
            )
        });
    assert_eq!(faults, 1);
    assert_eq!(terminal.phase, "error");
    assert_eq!(
        terminal.reason_code.as_deref(),
        Some("configuration_unconfirmed")
    );
    let report = terminal.report.unwrap();
    assert_eq!(report["restore_outcome"]["phase"], "done");
    assert_eq!(report["configuration_publication"]["state"], "published");
    assert_eq!(report["configuration_publication"]["confirmed"], false);
    assert_eq!(
        report["configuration_publication"]["directory_flush"],
        "failed"
    );
    assert_eq!(
        report["configuration_publication"]["durability_uncertain"],
        true
    );
    let mut after = solstone_core_journal_config::read_journal_config(fixture.root.path())
        .unwrap()
        .config
        .unwrap();
    assert_eq!(after["backup"]["mode"], "operated");
    after
        .get_mut("backup")
        .unwrap()
        .as_object_mut()
        .unwrap()
        .insert("mode".into(), before["backup"]["mode"].clone());
    assert_eq!(
        after, before,
        "mode publication changed unrelated restored settings"
    );
    let bytes = fs::read(fixture.root.path().join("config/journal.json")).unwrap();
    assert!(matches!(
        solstone_core_backup::set_mode_at_root_checked(&fixture.retained, "operated", &|| Ok(()))
            .unwrap(),
        BoundConfigOutcome::Unchanged
    ));
    assert!(
        solstone_core_backup::set_mode_at_root_checked(&fixture.retained, "byo", &|| Err(
            "stopped".into()
        ))
        .is_err()
    );
    assert_eq!(
        fs::read(fixture.root.path().join("config/journal.json")).unwrap(),
        bytes
    );
    assert_eq!(
        fs::read(fixture.root.path().join("restored-original")).unwrap(),
        b"original bytes"
    );
}

#[tokio::test]
async fn hosted_retry_uses_the_configured_services_transport_for_the_recorded_backup() {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreSource, publish_whole_journal_restore,
    };
    let mut fixture = Fixture::new(false, false, 0);
    let http = Arc::new(HttpScript::with_responses(vec![Ok(credentials_response())]));
    fixture.deps.http = http.clone();
    let binding = crate::test_support::hosted_binding();
    crate::save_hosted_binding(fixture.root.path(), &binding).unwrap();
    let source = WholeJournalRestoreSource::Hosted {
        account_id: binding.account_id.clone(),
        instance_id: binding.instance_id.clone(),
        bucket: binding.bucket.clone(),
        prefix: binding.prefix.clone(),
    };
    let record = publish_whole_journal_restore(
        fixture.root.path(),
        &source,
        JOURNAL_SNAPSHOT_ID,
        "/journal",
    )
    .unwrap();
    let payload = json!({"broker_endpoint": fixture.deps.portal_base});
    let mut refusing = fixture.deps.clone();
    refusing.http = Arc::new(HttpScript::with_responses(vec![Ok(HttpResponse {
        status: 503,
        headers: vec![],
        body: b"synthetic reply".to_vec(),
    })]));
    let refusal = crate::retry_destination(&refusing, &record, payload.as_object().unwrap())
        .err()
        .unwrap();
    assert_eq!(refusal.reason, "broker_error");
    assert_eq!(refusal.error_text.as_deref(), Some("HTTP 503"));
    let (_, destination) =
        crate::retry_destination(&fixture.deps, &record, payload.as_object().unwrap()).unwrap();
    assert!(destination.repository.contains(&binding.bucket));
    {
        let requests = http.requests.lock().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(
            requests[0].url,
            format!("{}/backup/credentials", binding.broker_endpoint)
        );
    }
    fixture.stop().await;
}

#[tokio::test]
async fn a_restore_without_saved_storage_asks_for_it_and_never_guesses() {
    use solstone_core_journal_io::whole_journal_restore::{
        WholeJournalRestoreSource, publish_whole_journal_restore,
    };
    let fixture = Fixture::new(false, false, 0);
    let source = WholeJournalRestoreSource::Byo {
        repository: "s3:begun".into(),
        backend: "s3".into(),
    };
    let record = publish_whole_journal_restore(
        fixture.root.path(),
        &source,
        JOURNAL_SNAPSHOT_ID,
        "/journal",
    )
    .unwrap();
    let retry = |payload: serde_json::Value| {
        crate::retry_destination(&fixture.deps, &record, payload.as_object().unwrap())
            .map(|(_, destination)| destination.repository)
    };
    let storage = |repository: &str| {
        json!({"kind": "byo", "repository": repository, "backend": "s3",
            "credentials": {"access_key_id": "made-up", "secret_access_key": "made-up"}})
    };
    assert_eq!(retry(json!({})), Err("restore_storage_needed".into()));
    assert_eq!(retry(storage("s3:begun")), Ok("s3:begun".into()));
    assert_eq!(
        retry(storage("s3:another")),
        Err("restore_source_mismatch".into())
    );
    for (repository, expected) in [
        ("s3:another", Err("restore_storage_needed".into())),
        ("s3:begun", Ok("s3:begun".to_owned())),
    ] {
        let saved = crate::destination_from_payload(storage(repository).as_object().unwrap());
        solstone_core_backup::set_destination(fixture.root.path(), &saved).unwrap();
        assert_eq!(retry(json!({})), expected, "{repository}");
    }
    // During setup, saved keys are the ones the copy brought with it.
    let marker = fixture
        .root
        .path()
        .join(solstone_core_journal_io::copy_excludes::INIT_RESTORE_FILE);
    fs::create_dir_all(marker.parent().unwrap()).unwrap();
    fs::write(marker, b"{}").unwrap();
    assert_eq!(retry(json!({})), Err("restore_storage_needed".into()));
    assert_eq!(retry(storage("s3:begun")), Ok("s3:begun".into()));
    fixture.stop().await;
}
