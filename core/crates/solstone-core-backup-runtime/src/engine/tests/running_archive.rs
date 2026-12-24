// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an archive upload and an archive read check before they start, asked
//! through the entries that run, and what each keeps when it is refused.
//!
//! Nothing here has a restic, so an operation that passes every check ends at
//! the missing tool.

use std::sync::atomic::{AtomicI64, Ordering};

use solstone_core_backup::archive_admission::ArchiveBudget;

use super::*;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod scripted;
#[cfg(windows)]
mod stand_in;

const REPOSITORY_ID: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const NO_RESTIC: &str = "/absent/restic";
const NO_RCLONE: &str = "/absent/rclone";
const START: i64 = 50;
const DEADLINE: i64 = START + ARCHIVE_BACKUP_TIMEOUT_SECONDS as i64;

struct SetClock(AtomicI64);

impl SetClock {
    fn new() -> Arc<Self> {
        Arc::new(Self(AtomicI64::new(START)))
    }
    fn set(&self, now: i64) {
        self.0.store(now, Ordering::SeqCst);
    }
}

impl Clock for SetClock {
    fn now_unix(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
    fn iso_week(&self) -> u8 {
        7
    }
}

fn fixture() -> (tempfile::TempDir, Arc<JournalRoot>) {
    let journal = tempfile::tempdir().unwrap();
    write_backup_section(journal.path(), valid_backup_section(valid_destination()));
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    (journal, root)
}

/// Back the journal up to storage sol pbc runs, through this broker.
fn use_operated_storage(journal: &Path, broker: &str) {
    solstone_core_backup::set_mode(journal, "operated").unwrap();
    solstone_core_backup::save_hosted_binding(journal, &hosted_binding(broker)).unwrap();
}

fn session_until(expiry: &str) -> HttpResponse {
    let mut response = credentials_response();
    let mut body: Value = serde_json::from_slice(&response.body).unwrap();
    body["expires_at"] = json!(expiry);
    response.body = serde_json::to_vec(&body).unwrap();
    response
}

fn prepare_with(
    root: &Arc<JournalRoot>,
    clock: &Arc<SetClock>,
    cancellation: &ArchiveCancellation,
) -> OwnedPreparedArchiveOperation {
    OwnedPreparedArchiveOperation::prepare(
        Arc::clone(root),
        ArchiveBudget::new_cancellable(clock.as_ref(), cancellation.clone()).unwrap(),
        Arc::clone(clock) as Arc<dyn Clock + Send + Sync>,
    )
    .unwrap_or_else(|failure| panic!("preparation: {}", failure.reason()))
}

fn prepared(root: &Arc<JournalRoot>) -> OwnedPreparedArchiveOperation {
    prepare_with(root, &SetClock::new(), &ArchiveCancellation::new())
}

/// The two things that start: an upload, and a read of what was uploaded.
#[derive(Clone, Copy, Debug)]
enum Entry {
    Upload,
    Read,
}

impl Entry {
    const BOTH: [Self; 2] = [Self::Upload, Self::Read];

    fn refusal(self, operation: OwnedPreparedArchiveOperation) -> OwnedArchiveAdmissionFailure {
        match self {
            Self::Upload => admit_prepared_archive_owned_creator_installed(
                operation,
                Path::new(NO_RESTIC),
                Some(Path::new(NO_RCLONE)),
                "test",
                &UreqHttpTransport,
            )
            .err(),
            Self::Read => admit_prepared_archive_owned_read_installed(
                operation,
                REPOSITORY_ID.into(),
                Path::new(NO_RESTIC),
                "test",
                &UreqHttpTransport,
            )
            .err(),
        }
        .unwrap_or_else(|| panic!("{self:?} was admitted without a restic"))
    }
}

/// Every check passed and only the tool was missing.
fn ended_at_the_missing_tool(failure: &OwnedArchiveAdmissionFailure) -> bool {
    matches!(
        failure.error(),
        ArchiveError::Readback(ReadbackError::ToolUnavailable | ReadbackError::ToolFailed)
    )
}

fn capture(write: Runtime, read: Runtime) -> ArchivePredecessorCapture {
    capture_archive_predecessor(
        PathBuf::from(NO_RESTIC),
        write,
        read,
        ArchiveCaptureFacts {
            effects: ArchiveAdmissionEffects::default(),
            write_repository_id: None,
            read_repository_id: None,
            repository_id: None,
            archives: vec![],
        },
    )
}

fn refused_pair(
    original: OwnedPreparedArchiveOperation,
    write: Runtime,
    read: Runtime,
) -> OwnedReadbackAdmissionError {
    let input = original.bind_archive_creator(capture(write, read));
    #[cfg(unix)]
    let admitted = input.admit();
    #[cfg(windows)]
    let admitted = input.admit(Some(Arc::new(crate::runner::SystemToolRunner)));
    admitted.err().expect("the pair is refused")
}

#[test]
fn a_captured_pair_cannot_replace_the_configured_destination_or_key() {
    for replace_password in [false, true] {
        let (_journal, root) = fixture();
        let clock: Arc<dyn Clock + Send + Sync> = Arc::new(FixedClock);
        let original = OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&root),
            ArchiveBudget::new(clock.as_ref()).unwrap(),
            Arc::clone(&clock),
        )
        .unwrap_or_else(|failure| panic!("preparation: {}", failure.reason()));
        let carrier = Arc::clone(original.carrier());
        let mut destination = original.configuration().destination().unwrap();
        if !replace_password {
            destination.repository = "s3:rerouted".into();
        }
        let password = if replace_password {
            "replacement"
        } else {
            TEST_DAILY_KEY
        };
        let env = value_env(&destination).unwrap();
        let runtime = || Runtime {
            verifier_binding: None,
            destination: destination.clone(),
            password: password.into(),
            backend_env: env.clone(),
            global_options: vec![],
        };
        let refusal = refused_pair(original, runtime(), runtime());
        assert_eq!(
            refusal.reason(),
            if replace_password {
                ReadbackError::CredentialsUnavailable
            } else {
                ReadbackError::NotConfigured
            }
        );
        assert_eq!(refusal.archive_admission_effects(), Some((false, false)));
        let refusal = std::thread::spawn(move || refusal).join().unwrap();
        assert!(Arc::ptr_eq(refusal.carrier(), &carrier));
        assert!(Arc::ptr_eq(refusal.owned_clock(), &clock));
    }
}

/// restic runs a command it is given as an option, so an upload and the read
/// after it take none that this journal's destination didn't call for.
#[test]
fn an_extra_restic_option_is_refused_before_restic_runs() {
    for on_the_read in [false, true] {
        let (_journal, root) = fixture();
        let original = prepared(&root);
        let config = original.configuration();
        let (mut write, mut read) =
            capture_byo_archive_pair(config, config.keys().unwrap().unwrap()).unwrap();
        let extra = "--password-command=helper".to_owned();
        if on_the_read {
            read.global_options.push(extra);
        } else {
            write.global_options.push(extra);
        }
        let refusal = refused_pair(original, write, read);
        assert_eq!(refusal.reason(), ReadbackError::UnsupportedBackend);
        assert_eq!(refusal.archive_admission_effects(), Some((false, false)));
    }
}

#[test]
fn typed_owned_preparation_and_admission_refusals_close_original_lifetime() {
    for cancelled in [false, true] {
        let (_journal, root) = fixture();
        let clock = SetClock::new();
        let cancellation = ArchiveCancellation::new();
        let original = prepare_with(&root, &clock, &cancellation);
        let original_clock = Arc::clone(original.owned_clock());
        let weak = Arc::downgrade(original.carrier());
        if cancelled {
            cancellation.cancel();
        } else {
            clock.set(DEADLINE + 1);
        }
        let refusal = Entry::Read.refusal(original);
        assert_eq!(
            refusal.error(),
            if cancelled {
                ArchiveError::Cancelled
            } else {
                ArchiveError::DeadlineExceeded
            }
        );
        assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
        let refusal = std::thread::spawn(move || refusal).join().unwrap();
        assert!(Arc::ptr_eq(refusal.journal_root(), &root));
        assert!(Arc::ptr_eq(refusal.owned_clock().unwrap(), &original_clock));
        assert!(Arc::ptr_eq(
            refusal.carrier().unwrap(),
            &weak.upgrade().unwrap()
        ));
        drop(refusal);
        assert!(weak.upgrade().is_none());
    }

    let (_journal, root) = fixture();
    let clock: Arc<dyn Clock + Send + Sync> = Arc::new(FixedClock);
    let cancellation = ArchiveCancellation::new();
    let budget = ArchiveBudget::new_cancellable(clock.as_ref(), cancellation.clone()).unwrap();
    cancellation.cancel();
    let failure =
        match OwnedPreparedArchiveOperation::prepare(Arc::clone(&root), budget, Arc::clone(&clock))
        {
            Err(failure) => failure,
            Ok(_) => panic!("stopped preparation must refuse"),
        };
    let failure = std::thread::spawn(move || failure).join().unwrap();
    assert_eq!(failure.reason(), AdmissionError::Cancelled);
    assert!(Arc::ptr_eq(failure.journal_root(), &root));
    assert!(Arc::ptr_eq(failure.owned_clock(), &clock));
    assert!(failure.carrier().is_none());
}

#[test]
fn a_closed_operation_keeps_its_clock_and_its_reservation() {
    let (_journal, root) = fixture();
    let reserved = || {
        !solstone_core_journal_io::activity_obligations::observe_obligations(&root)
            .unwrap()
            .entries()
            .is_empty()
    };
    let cancellation = ArchiveCancellation::new();
    let original = prepare_with(&root, &SetClock::new(), &cancellation);
    let clock = Arc::clone(original.owned_clock());
    let weak = Arc::downgrade(original.carrier());
    cancellation.cancel();
    assert_eq!(original.revalidate(), Err(AdmissionError::Cancelled));
    let hold = original.into_owned_hold();
    let hold = std::thread::spawn(move || hold).join().unwrap();
    assert!(Arc::ptr_eq(hold.owned_clock(), &clock));
    assert!(Arc::ptr_eq(hold.journal_root(), &root));
    assert!(weak.upgrade().is_some());
    assert!(reserved());
    drop(hold);
    assert!(weak.upgrade().is_none());
    // Dropping closed custody never certifies or retires the reservation.
    assert!(reserved());
}

#[test]
fn a_refused_repository_id_keeps_the_operation_it_was_given() {
    let (_journal, root) = fixture();
    let original = prepared(&root);
    let clock = Arc::clone(original.owned_clock());
    let carrier = Arc::clone(original.carrier());
    let refusal = match admit_prepared_archive_owned_read_installed(
        original,
        "bad-id".into(),
        Path::new(NO_RESTIC),
        "test",
        &UreqHttpTransport,
    ) {
        Err(refusal) => refusal,
        Ok(_) => panic!("bad identity must refuse"),
    };
    assert_eq!(refusal.error(), ArchiveError::RepositoryIdentityInvalid);
    assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
    let refusal = std::thread::spawn(move || refusal).join().unwrap();
    assert!(Arc::ptr_eq(refusal.carrier().unwrap(), &carrier));
    assert!(Arc::ptr_eq(refusal.owned_clock().unwrap(), &clock));
}

#[test]
#[cfg(feature = "full-tests")]
fn refused_finish_retires_only_an_unshared_carrier_and_never_completes() {
    use solstone_core_backup::archive_readback::RefusedDirectRead;
    let (_journal, root) = fixture();
    let clock: Arc<dyn Clock + Send + Sync> = Arc::new(FixedClock);
    let operation = OwnedPreparedArchiveOperation::prepare(
        Arc::clone(&root),
        ArchiveBudget::new(clock.as_ref()).unwrap(),
        Arc::clone(&clock),
    )
    .unwrap_or_else(|failure| panic!("preparation: {}", failure.reason()));
    let outside = |clock: &Arc<dyn Clock + Send + Sync>| DirectReadFinishOwner {
        carrier: Arc::clone(operation.carrier()),
        clock: Arc::clone(clock),
        broker: DirectBrokerCompletion::CapturedByo,
    };
    let refused = || RefusedDirectRead::for_test(Arc::clone(&root), Arc::clone(&clock));
    let path = operation.carrier().diagnostic_path();
    // The read's own activity still shares the carrier.
    let shared = outside(&clock).finish_refused(refused());
    assert!(!shared.released());
    assert_eq!(shared.state(), DirectReadFinishState::Held);
    assert!(shared.retirement().is_none());
    drop(shared);
    // Another operation's clock never retires this carrier.
    let other: Arc<dyn Clock + Send + Sync> = Arc::new(FixedClock);
    let foreign = outside(&other).finish_refused(refused());
    assert!(!foreign.released());
    drop(foreign);
    assert!(path.is_dir());
    // Once the refused read's activity ended, its empty carrier retires.
    let owner = outside(&clock);
    drop(operation);
    let released = owner.finish_refused(refused());
    assert!(released.released());
    assert_eq!(released.state(), DirectReadFinishState::Held);
    assert_eq!(released.reason(), Some(ReadbackError::ToolFailed));
    assert!(!path.exists());
    assert!(matches!(
        solstone_core_journal_io::activity::ActivityLease::try_acquire(Arc::clone(&root)),
        Err(solstone_core_journal_io::activity::ActivityAdmissionError::Busy)
    ));
    drop(released);
    solstone_core_journal_io::activity::ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
    assert!(
        solstone_core_journal_io::activity_obligations::observe_obligations(&root)
            .unwrap()
            .entries()
            .is_empty()
    );
}

#[test]
fn installed_operated_creator_without_append_only_transport_never_asks_the_broker() {
    let (journal, root) = fixture();
    use_operated_storage(journal.path(), "https://broker");
    let Err(failure) = admit_prepared_archive_owned_creator_installed(
        prepared(&root),
        Path::new(NO_RESTIC),
        None,
        "test",
        &UreqHttpTransport,
    ) else {
        panic!("operated creator admitted without its append-only transport");
    };
    assert_eq!(failure.error(), ArchiveError::ToolUnavailable);
    assert!(!failure.effects().broker_requested);
}

#[derive(Clone, Copy, Debug)]
enum Stop {
    Cancelled,
    OutOfTime,
    ClockWentBack,
}

impl Stop {
    const ALL: [Self; 3] = [Self::Cancelled, Self::OutOfTime, Self::ClockWentBack];

    fn happen(self, clock: &SetClock, cancellation: &ArchiveCancellation) {
        match self {
            Self::Cancelled => cancellation.cancel(),
            Self::OutOfTime => clock.set(DEADLINE),
            Self::ClockWentBack => clock.set(START - 1),
        }
    }

    fn reason(self) -> AdmissionError {
        match self {
            Self::Cancelled => AdmissionError::Cancelled,
            Self::OutOfTime => AdmissionError::DeadlineExceeded,
            Self::ClockWentBack => AdmissionError::ClockChanged,
        }
    }
}

#[test]
fn a_stopped_operation_asks_nothing_and_stays_stopped() {
    for entry in Entry::BOTH {
        for operated in [false, true] {
            for stop in Stop::ALL {
                let (journal, root) = fixture();
                if operated {
                    use_operated_storage(journal.path(), "https://broker");
                }
                let clock = SetClock::new();
                let cancellation = ArchiveCancellation::new();
                let operation = prepare_with(&root, &clock, &cancellation);
                let carrier = Arc::clone(operation.carrier());
                stop.happen(&clock, &cancellation);
                if matches!(stop, Stop::ClockWentBack) {
                    assert_eq!(operation.revalidate(), Err(stop.reason()));
                    // Coming forward again doesn't make up for it.
                    clock.set(START + 1);
                }
                let refusal = entry.refusal(operation);
                assert_eq!(refusal.error(), stop.reason().into(), "{entry:?} {stop:?}");
                assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
                assert!(Arc::ptr_eq(refusal.carrier().unwrap(), &carrier));
            }
        }
    }
}

#[test]
#[cfg(unix)]
fn a_moved_or_occupied_reservation_refuses_before_anything_is_asked() {
    for entry in Entry::BOTH {
        for occupied in [false, true] {
            let (journal, root) = fixture();
            // The broker is what would be asked next.
            use_operated_storage(journal.path(), "https://broker");
            let operation = prepared(&root);
            let original = Arc::clone(operation.carrier());
            let path = original.diagnostic_path();
            if occupied {
                fs::write(path.join("foreign"), b"unresolved owner").unwrap();
            } else {
                fs::rename(&path, path.with_extension("held")).unwrap();
            }
            let refusal = entry.refusal(operation);
            assert_eq!(refusal.error(), ArchiveError::JournalIdentityChanged);
            assert!(Arc::ptr_eq(refusal.carrier().unwrap(), &original));
            assert!(original.revalidate().is_err());
            assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
        }
    }
}

/// A broker in this process, for what the running entry makes of its answer.
struct ControlledHttp {
    response: Result<HttpResponse, HttpError>,
    cancel_during: bool,
    requests: RefCell<Vec<HttpRequest>>,
    observed: RefCell<Option<ArchiveCancellation>>,
}

impl ControlledHttp {
    fn answering(response: Result<HttpResponse, HttpError>) -> Self {
        Self {
            response,
            cancel_during: false,
            requests: RefCell::new(vec![]),
            observed: RefCell::new(None),
        }
    }
}

impl HttpTransport for ControlledHttp {
    fn execute(&self, _: &HttpRequest) -> Result<HttpResponse, HttpError> {
        panic!("a broker request must carry the operation's stop")
    }

    fn execute_cancellable(
        &self,
        request: &HttpRequest,
        cancellation: &ArchiveCancellation,
    ) -> Result<HttpResponse, HttpError> {
        assert!(!cancellation.is_cancelled());
        self.requests.borrow_mut().push(request.clone());
        *self.observed.borrow_mut() = Some(cancellation.clone());
        if self.cancel_during {
            cancellation.cancel();
        }
        self.response.clone()
    }
}

/// What the running upload makes of one broker answer.
fn operated_pair(
    operation: &OwnedPreparedArchiveOperation,
    http: &ControlledHttp,
) -> Result<(Runtime, Runtime, i64), ArchiveError> {
    let config = operation.configuration();
    let mut effects = ArchiveAdmissionEffects::default();
    let pair = capture_operated_archive_pair(
        operation.as_prepared(),
        config.binding().unwrap(),
        config.keys().unwrap().unwrap(),
        http,
        "test",
        Some(Path::new("/fixture/bin/rclone")),
        &mut effects,
    );
    assert!(effects.broker_requested);
    assert_eq!(http.requests.borrow().len(), 1);
    pair
}

#[test]
fn the_broker_gets_the_operations_time_and_stop() {
    for seconds_left in [5, 35] {
        let (journal, root) = fixture();
        use_operated_storage(journal.path(), "https://broker");
        let clock = SetClock::new();
        let cancellation = ArchiveCancellation::new();
        let operation = prepare_with(&root, &clock, &cancellation);
        clock.set(DEADLINE - seconds_left);
        let http = ControlledHttp::answering(Ok(session_until("2030-01-01T00:00:00Z")));
        let _ = operated_pair(&operation, &http).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(
            http.requests.borrow()[0].timeout,
            Duration::from_secs(seconds_left.min(30) as u64)
        );
        http.observed.borrow().as_ref().unwrap().cancel();
        assert!(cancellation.is_cancelled());
        assert_eq!(operation.revalidate(), Err(AdmissionError::Cancelled));
    }
}

#[test]
fn a_stop_while_the_broker_answers_wins_over_its_answer() {
    for response in [
        Ok(session_until("2030-01-01T00:00:00Z")),
        Err(HttpError::Other),
    ] {
        let (journal, root) = fixture();
        use_operated_storage(journal.path(), "https://broker");
        let operation = prepared(&root);
        let http = ControlledHttp {
            cancel_during: true,
            ..ControlledHttp::answering(response)
        };
        assert_eq!(
            operated_pair(&operation, &http).err(),
            Some(ArchiveError::Cancelled)
        );
    }
}

#[test]
fn one_broker_session_writes_append_only_and_reads_plainly() {
    let (journal, root) = fixture();
    use_operated_storage(journal.path(), "https://broker");
    let operation = prepared(&root);
    let http = ControlledHttp::answering(Ok(session_until("1970-01-01T02:00:00Z")));
    let (write, read, expiry) =
        operated_pair(&operation, &http).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(expiry, 7200);
    assert_eq!(write.destination.repository, "rclone:spb:bucket/prefix");
    assert_eq!(
        read.destination.repository,
        "s3:https://s3.example/bucket/prefix"
    );
    for (writes, reads) in [
        ("RCLONE_CONFIG_SPB_ACCESS_KEY_ID", "AWS_ACCESS_KEY_ID"),
        (
            "RCLONE_CONFIG_SPB_SECRET_ACCESS_KEY",
            "AWS_SECRET_ACCESS_KEY",
        ),
        ("RCLONE_CONFIG_SPB_SESSION_TOKEN", "AWS_SESSION_TOKEN"),
    ] {
        let session = write.backend_env[writes].as_deref();
        assert!(session.is_some());
        assert_eq!(session, read.backend_env[reads].as_deref(), "{writes}");
    }
    assert!(
        write
            .global_options
            .iter()
            .any(|option| option.contains("--append-only"))
    );
    assert!(read.global_options.is_empty());
}

#[test]
fn each_setting_an_archive_relies_on_refuses_once_it_changed() {
    for entry in Entry::BOTH {
        for key in [
            "enabled",
            "mode",
            "destination",
            "daily_key",
            "recovery_key",
        ] {
            let (journal, root) = fixture();
            let operation = prepared(&root);
            let mut config = valid_backup_section(valid_destination());
            config[key] = match key {
                "enabled" => json!(false),
                "mode" => json!("other"),
                "destination" => json!({"repository": "s3:other"}),
                _ => json!("changed"),
            };
            write_backup_section(journal.path(), config);
            let refusal = entry.refusal(operation);
            assert_eq!(
                refusal.error(),
                ArchiveError::ConfigurationChanged,
                "{entry:?} {key}"
            );
            assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
        }
        // A backup that finished meanwhile changes none of them.
        let (journal, root) = fixture();
        let operation = prepared(&root);
        let mut config = valid_backup_section(valid_destination());
        config["last_backup"] = json!({"status": "ok", "snapshot_id": REPOSITORY_ID});
        write_backup_section(journal.path(), config);
        let refusal = entry.refusal(operation);
        assert!(ended_at_the_missing_tool(&refusal), "{}", refusal.error());
    }
}

#[test]
fn a_changed_binding_refuses_before_its_broker_is_asked() {
    for entry in Entry::BOTH {
        let (journal, root) = fixture();
        use_operated_storage(journal.path(), "https://broker");
        let operation = prepared(&root);
        let mut binding = hosted_binding("https://broker");
        binding.prefix = "other".into();
        solstone_core_backup::save_hosted_binding(journal.path(), &binding).unwrap();
        let refusal = entry.refusal(operation);
        assert_eq!(refusal.error(), ArchiveError::ConfigurationChanged);
        assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
    }
}

#[test]
fn a_paused_backup_uploads_nothing_and_can_still_be_read() {
    for operated in [false, true] {
        let (journal, root) = fixture();
        let mut backup = valid_backup_section(valid_destination());
        backup["paused_at"] = json!(1_769_990_400);
        write_backup_section(journal.path(), backup);
        if operated {
            use_operated_storage(journal.path(), "https://broker");
        }
        assert!(backup_paused(journal.path()));
        let refusal = Entry::Upload.refusal(prepared(&root));
        assert_eq!(refusal.error(), ArchiveError::NotConfigured);
        assert_eq!(*refusal.effects(), ArchiveAdmissionEffects::default());
        if !operated {
            refusal
                .release()
                .unwrap_or_else(|held| panic!("{}", held.error()));
            let read = Entry::Read.refusal(prepared(&root));
            assert!(ended_at_the_missing_tool(&read), "{}", read.error());
        }
    }
}

/// restic would read the bare name as a folder in the journal, and every upload
/// would then copy that folder into itself.
#[test]
fn an_archive_repository_without_its_backend_prefix_is_refused_before_restic_runs() {
    for entry in Entry::BOTH {
        let (journal, root) = fixture();
        let mut destination = valid_destination();
        destination["repository"] = json!("solstone-backup");
        write_backup_section(journal.path(), valid_backup_section(destination));
        let refusal = entry.refusal(prepared(&root));
        assert_eq!(
            refusal.error(),
            ArchiveError::Readback(ReadbackError::UnsupportedBackend),
            "{entry:?}"
        );
        assert!(!refusal.effects().broker_requested);
        assert!(!refusal.effects().write_repository_requested);
    }
}

/// No operation starts from settings that can't be read.
fn assert_unreadable_settings(root: &Arc<JournalRoot>, case: &str) {
    let clock = SetClock::new();
    let refused = OwnedPreparedArchiveOperation::prepare(
        Arc::clone(root),
        ArchiveBudget::new(clock.as_ref()).unwrap(),
        clock,
    )
    .err()
    .unwrap_or_else(|| panic!("{case}: settings that can't be read were used"));
    assert_eq!(
        refused.reason(),
        AdmissionError::ConfigurationUnavailable,
        "{case}"
    );
}

const SETTINGS: [&str; 2] = ["config/journal.json", "backup/hosted/binding.json"];

fn operated_fixture() -> (tempfile::TempDir, Arc<JournalRoot>) {
    let (journal, root) = fixture();
    use_operated_storage(journal.path(), "https://broker");
    (journal, root)
}

#[test]
fn missing_configuration_or_binding_refuses_before_remote_work() {
    for relative in SETTINGS {
        let (journal, root) = operated_fixture();
        fs::remove_file(journal.path().join(relative)).unwrap();
        assert_unreadable_settings(&root, relative);
    }
}

#[test]
fn configuration_and_binding_require_bounded_json_objects() {
    for relative in SETTINGS {
        for contents in ["", "{", "[]", "null", "42"] {
            let (journal, root) = operated_fixture();
            fs::write(journal.path().join(relative), contents).unwrap();
            assert_unreadable_settings(&root, contents);
        }
        let (journal, root) = operated_fixture();
        let path = journal.path().join(relative);
        let mut oversized: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        oversized["padding"] = json!("x".repeat(2 * 1024 * 1024));
        fs::write(path, serde_json::to_vec(&oversized).unwrap()).unwrap();
        assert_unreadable_settings(&root, "oversized");
    }
}

#[test]
fn retained_binding_preserves_nonblank_field_requirements() {
    for key in [
        "broker_endpoint",
        "account_id",
        "instance_id",
        "bucket",
        "prefix",
        "broker_token",
    ] {
        for value in [Value::Null, json!(" \t"), json!(1)] {
            let (journal, root) = operated_fixture();
            let path = journal.path().join("backup/hosted/binding.json");
            let mut binding: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
            binding[key] = value;
            fs::write(&path, serde_json::to_vec(&binding).unwrap()).unwrap();
            assert_unreadable_settings(&root, key);
        }
    }
}

#[cfg(unix)]
#[test]
fn symlinked_configuration_and_binding_descendants_refuse() {
    for relative in [
        "config",
        "config/journal.json",
        "backup/hosted",
        "backup/hosted/binding.json",
    ] {
        let (journal, root) = operated_fixture();
        let path = journal.path().join(relative);
        let retained = path.with_extension("retained");
        fs::rename(&path, &retained).unwrap();
        std::os::unix::fs::symlink(&retained, &path).unwrap();
        assert_unreadable_settings(&root, relative);
    }
}

#[cfg(unix)]
#[test]
fn nonplain_configuration_and_binding_files_refuse_without_blocking() {
    for relative in SETTINGS {
        for fifo in [false, true] {
            let (journal, root) = operated_fixture();
            let path = journal.path().join(relative);
            fs::remove_file(&path).unwrap();
            if fifo {
                nix::unistd::mkfifo(&path, nix::sys::stat::Mode::S_IRUSR).unwrap();
            } else {
                fs::create_dir(&path).unwrap();
            }
            assert_unreadable_settings(&root, relative);
        }
    }
}
