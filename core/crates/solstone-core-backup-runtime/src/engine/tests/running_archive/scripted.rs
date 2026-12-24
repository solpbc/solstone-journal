// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The upload and the read that run, admitted to a scripted restic and, for
//! operated storage, to a broker on this machine. Only the program the child
//! process runs and the server that answers are stand-ins.
//!
//! An upload reads the repository id twice to be admitted, twice before
//! `backup` and twice after it. A read reads it once to be admitted.

#![cfg(all(test, feature = "full-tests"))]

use std::ffi::OsStr;
use std::io::{Read as _, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize};
use std::thread::JoinHandle;
use std::time::Instant;

use solstone_core_backup::archive_readback::scripted::ScriptedRestic;
use solstone_core_backup::archive_readback::{ExactArchiveFile, HistoricalArchiveFile};
use solstone_core_journal_io::media::{
    Cleanup, MediaDirectory, MediaStage, OwnedMediaTarget, PreparedMedia,
};

use super::*;
use crate::test_support::{LoopbackAddress, hold_loopback_address};

const OTHER_ID: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
/// The first snapshot the script makes.
#[cfg(target_os = "linux")]
const UPLOADED: &str = "0000000000000000000000000000000000000000000000000000000000000001";
const STORED: &str = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const ORIGINAL: &[u8] = b"archive original basename\n";
const CHANGED: &[u8] = b"different original bytes!\n";
const PATIENCE: Duration = Duration::from_secs(60);

/// A journal, the scripted restic it is admitted to, and what a test may move
/// while an operation runs.
struct Archive {
    restic: ScriptedRestic,
    clock: Arc<SetClock>,
    cancellation: ArchiveCancellation,
    root: Arc<JournalRoot>,
    journal: tempfile::TempDir,
    _folder: tempfile::TempDir,
}

impl Archive {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let (journal, root) = fixture();
        Self {
            restic: ScriptedRestic::place(folder.path()).unwrap(),
            clock: SetClock::new(),
            cancellation: ArchiveCancellation::new(),
            root,
            journal,
            _folder: folder,
        }
    }

    fn behind(broker: &Broker) -> Self {
        let archive = Self::new();
        use_operated_storage(
            archive.journal.path(),
            &format!("http://{}", broker.address),
        );
        archive
    }

    fn prepare(&self) -> OwnedPreparedArchiveOperation {
        prepare_with(&self.root, &self.clock, &self.cancellation)
    }

    fn upload(&self) -> Result<OwnedInstalledArchiveCreator, OwnedArchiveAdmissionFailure> {
        self.upload_from(self.prepare())
    }

    fn upload_from(
        &self,
        operation: OwnedPreparedArchiveOperation,
    ) -> Result<OwnedInstalledArchiveCreator, OwnedArchiveAdmissionFailure> {
        admit_prepared_archive_owned_creator_installed(
            operation,
            self.restic.program(),
            Some(Path::new(NO_RCLONE)),
            "test",
            &UreqHttpTransport,
        )
    }

    /// An admitted upload.
    fn admitted(&self) -> OwnedAdmittedArchive {
        self.upload()
            .unwrap_or_else(|failure| panic!("admission: {}", failure.error()))
            .into_parts()
            .0
    }

    fn read(&self) -> Result<OwnedInstalledArchiveRead, OwnedArchiveAdmissionFailure> {
        self.read_from(self.prepare())
    }

    fn read_from(
        &self,
        operation: OwnedPreparedArchiveOperation,
    ) -> Result<OwnedInstalledArchiveRead, OwnedArchiveAdmissionFailure> {
        admit_prepared_archive_owned_read_installed(
            operation,
            REPOSITORY_ID.into(),
            self.restic.program(),
            "test",
            &UreqHttpTransport,
        )
    }

    /// An admitted read, with the owner that finishes it.
    fn reading(&self) -> (OwnedReadOperation, DirectReadFinishOwner) {
        self.read()
            .unwrap_or_else(|failure| panic!("admission: {}", failure.error()))
            .into_parts()
    }

    fn refusal(&self, entry: Entry) -> OwnedArchiveAdmissionFailure {
        let failure = match entry {
            Entry::Upload => self.upload().err(),
            Entry::Read => self.read().err(),
        };
        failure.unwrap_or_else(|| panic!("{entry:?} was admitted"))
    }

    /// The commands so far, by name.
    fn commands(&self) -> Vec<String> {
        self.restic
            .log()
            .iter()
            .map(|line| line.split(' ').next().unwrap().to_owned())
            .collect()
    }

    /// Do `action` in this process while `command` runs for the `nth` time.
    /// The command answers only once it is done.
    fn at(&self, command: &str, nth: usize, action: impl FnOnce() + Send + 'static) -> Cut {
        self.at_then(command, nth, action, "")
    }

    /// The same, and the command then ends as `end` says.
    fn at_then(
        &self,
        command: &str,
        nth: usize,
        action: impl FnOnce() + Send + 'static,
        end: &str,
    ) -> Cut {
        self.restic
            .during(
                command,
                nth,
                &format!(
                    ": > \"$here/cut\"\nwhile [ ! -e \"$here/cut-done\" ]; do sleep 0.01; done\n{end}"
                ),
            )
            .unwrap();
        let folder = self.restic.program().parent().unwrap().to_owned();
        let over = Arc::new(AtomicBool::new(false));
        let watched = Arc::clone(&over);
        Cut {
            over,
            watcher: std::thread::spawn(move || {
                while !folder.join("cut").exists() {
                    if watched.load(Ordering::SeqCst) {
                        return false;
                    }
                    std::thread::sleep(Duration::from_millis(2));
                }
                action();
                fs::write(folder.join("cut-done"), b"").unwrap();
                true
            }),
        }
    }

    /// `audio.flac` copied to a private stage, as an upload's sources are.
    fn staged(
        &self,
        activity: &Arc<solstone_core_journal_io::activity::ActivityLease>,
    ) -> (PreparedMedia, PathBuf) {
        let relative = Path::new("owned");
        let folder = self.root.canonical_path().join(relative);
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("audio.flac"), ORIGINAL).unwrap();
        let parent = MediaDirectory::open(Arc::clone(&self.root), relative).unwrap();
        let name = OsStr::new("audio.flac");
        let digest = parent.observe_file(name).unwrap().unwrap().digest;
        let stage = MediaStage::create(Arc::clone(&parent), Arc::clone(activity)).unwrap();
        let copy = stage.diagnostic_path().join(name);
        let media = stage
            .create_named_target(name)
            .unwrap()
            .copy_from(&parent, name, &digest)
            .unwrap();
        (media, copy)
    }

    fn target(
        &self,
        activity: &Arc<solstone_core_journal_io::activity::ActivityLease>,
    ) -> OwnedMediaTarget {
        let parent = MediaDirectory::open(Arc::clone(&self.root), Path::new("owned")).unwrap();
        MediaStage::create(parent, Arc::clone(activity))
            .unwrap()
            .create_target()
            .unwrap()
    }

    /// Whether another backup or restore may start.
    fn another_may_start(&self) -> bool {
        let clock = SetClock::new();
        OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&self.root),
            ArchiveBudget::new(clock.as_ref()).unwrap(),
            clock,
        )
        .is_ok()
    }

    fn change_settings(&self) -> impl FnOnce() + Send + 'static {
        let journal = self.journal.path().to_owned();
        move || {
            let mut backup = valid_backup_section(valid_destination());
            backup["enabled"] = json!(false);
            write_backup_section(&journal, backup);
        }
    }
}

/// Something a test does in the middle of a command.
#[must_use]
struct Cut {
    over: Arc<AtomicBool>,
    watcher: JoinHandle<bool>,
}

impl Cut {
    /// Call once the operation returned.
    fn assert_happened(self) {
        self.over.store(true, Ordering::SeqCst);
        assert!(self.watcher.join().unwrap(), "the command never ran");
    }
}

/// Change the private copy, in place or by putting another file there.
fn change(copy: &Path, swapped: bool) {
    use std::os::unix::fs::MetadataExt;
    assert_eq!(CHANGED.len(), ORIGINAL.len());
    let before = fs::metadata(copy).unwrap();
    if swapped {
        fs::rename(copy, copy.with_file_name("retained-original")).unwrap();
    }
    fs::write(copy, CHANGED).unwrap();
    let after = fs::metadata(copy).unwrap();
    assert_eq!(
        (after.dev(), after.ino()) != (before.dev(), before.ino()),
        swapped
    );
}

/// A backup service on this machine that answers with one session.
struct Broker {
    address: SocketAddr,
    asked: Arc<AtomicUsize>,
    over: Arc<AtomicBool>,
    server: Option<JoinHandle<()>>,
    _held: LoopbackAddress,
}

impl Broker {
    /// `while_asked` runs after each request arrived and before its answer.
    fn answering(expiry: &str, while_asked: impl Fn() + Send + 'static) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let address = listener.local_addr().unwrap();
        let asked = Arc::new(AtomicUsize::new(0));
        let over = Arc::new(AtomicBool::new(false));
        let body = session_until(expiry).body;
        let server = std::thread::spawn({
            let asked = Arc::clone(&asked);
            let over = Arc::clone(&over);
            move || {
                while !over.load(Ordering::SeqCst) {
                    let Ok((mut peer, _)) = listener.accept() else {
                        std::thread::sleep(Duration::from_millis(2));
                        continue;
                    };
                    peer.set_nonblocking(false).unwrap();
                    peer.set_read_timeout(Some(PATIENCE)).unwrap();
                    assert!(request(&mut peer).starts_with("POST /backup/credentials "));
                    asked.fetch_add(1, Ordering::SeqCst);
                    while_asked();
                    // A stopped operation has hung up.
                    let _ = write!(
                        peer,
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    )
                    .and_then(|()| peer.write_all(&body));
                }
            }
        });
        Self {
            address,
            asked,
            over,
            server: Some(server),
            _held: hold_loopback_address(address),
        }
    }

    fn asked(&self) -> usize {
        self.asked.load(Ordering::SeqCst)
    }
}

impl Drop for Broker {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        let served = self.server.take().unwrap().join();
        if !std::thread::panicking() {
            served.unwrap();
        }
    }
}

/// One request, headers and body.
fn request(peer: &mut TcpStream) -> String {
    let mut head = Vec::new();
    let mut byte = [0];
    while !head.ends_with(b"\r\n\r\n") {
        peer.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    let head = String::from_utf8(head).unwrap();
    let length = head
        .lines()
        .filter_map(|line| line.split_once(':'))
        .find(|(name, _)| name.eq_ignore_ascii_case("content-length"))
        .map_or(0, |(_, value)| value.trim().parse().unwrap());
    let mut body = vec![0; length];
    peer.read_exact(&mut body).unwrap();
    head
}

fn asked(broker: bool, write: bool, read: bool) -> ArchiveAdmissionEffects {
    ArchiveAdmissionEffects {
        broker_requested: broker,
        write_repository_requested: write,
        read_repository_requested: read,
    }
}

fn stopped(reason: AdmissionError) -> ArchiveError {
    ArchiveError::Readback(ReadbackError::Admission(reason))
}

fn refused(reason: &'static str) -> ReadbackError {
    ReadbackError::ToolRefused { reason }
}

/// What each way restic can end is kept as.
const ENDS: [(i32, ReadbackError); 6] = [
    (1, ReadbackError::ToolFailed),
    (3, ReadbackError::ToolFailed),
    (
        10,
        ReadbackError::ToolRefused {
            reason: "repo_missing",
        },
    ),
    (11, ReadbackError::ToolRefused { reason: "locked" }),
    (
        12,
        ReadbackError::ToolRefused {
            reason: "auth_failed",
        },
    ),
    (124, ReadbackError::ToolRefused { reason: "timeout" }),
];

/// What a script says when it is asked for the repository id.
fn answer(text: &str) -> String {
    format!("printf '%s\\n' '{text}'\nexit 0\n")
}

#[test]
fn a_repository_read_that_fails_keeps_the_operation_and_what_was_asked() {
    for (nth, effects) in [
        (1, asked(false, false, true)),
        (2, asked(false, true, true)),
    ] {
        let archive = Archive::new();
        archive.restic.during("cat", nth, "exit 1").unwrap();
        let operation = archive.prepare();
        let carrier = Arc::clone(operation.carrier());
        let clock = Arc::clone(operation.owned_clock());
        let failure = archive.upload_from(operation).err().unwrap();
        assert_eq!(
            failure.error(),
            ArchiveError::Readback(ReadbackError::ToolFailed)
        );
        assert_eq!(*failure.effects(), effects);
        assert_eq!(archive.restic.ran("cat"), nth);
        let failure = std::thread::spawn(move || failure).join().unwrap();
        assert!(Arc::ptr_eq(failure.carrier().unwrap(), &carrier));
        assert!(Arc::ptr_eq(failure.owned_clock().unwrap(), &clock));
        assert!(!archive.another_may_start());
        assert_eq!(archive.restic.ran("cat"), nth);
    }
}

#[test]
fn a_reservation_lost_during_the_last_repository_read_refuses_a_valid_answer() {
    for occupied in [false, true] {
        let archive = Archive::new();
        let operation = archive.prepare();
        let original = Arc::clone(operation.carrier());
        let path = original.diagnostic_path();
        let cut = archive.at("cat", 2, move || {
            if occupied {
                fs::write(path.join("foreign"), b"unresolved owner").unwrap();
            } else {
                fs::rename(&path, path.with_extension("held")).unwrap();
            }
        });
        let failure = archive.upload_from(operation).err().unwrap();
        cut.assert_happened();
        assert_eq!(
            failure.error(),
            stopped(AdmissionError::JournalIdentityChanged)
        );
        assert!(Arc::ptr_eq(failure.carrier().unwrap(), &original));
        assert!(original.revalidate().is_err());
        assert_eq!(*failure.effects(), asked(false, true, true));
        assert_eq!(archive.restic.ran("cat"), 2);
    }
}

#[test]
fn a_stop_during_an_admission_read_starts_no_further_one() {
    for (entry, nth) in [(Entry::Upload, 1), (Entry::Upload, 2), (Entry::Read, 1)] {
        let archive = Archive::new();
        let stop = archive.cancellation.clone();
        let cut = archive.at("cat", nth, move || stop.cancel());
        let failure = archive.refusal(entry);
        cut.assert_happened();
        assert_eq!(failure.error(), stopped(AdmissionError::Cancelled));
        assert_eq!(archive.restic.ran("cat"), nth);
    }
}

#[test]
fn a_repository_is_known_only_by_one_full_id() {
    let id = |id: &str| json!({"version": 2, "id": id}).to_string();
    for text in [
        id(""),
        id("latest"),
        id("aaaaaaaa"),
        id(&"A".repeat(64)),
        id(&"g".repeat(64)),
        "{}".into(),
        "{".into(),
        "{\"id\":1}".into(),
        "{\"id\":\"secret\"}".into(),
        "{\"id\":\"a\",\"id\":\"b\"}".into(),
    ] {
        for (entry, nth) in [(Entry::Upload, 1), (Entry::Upload, 2), (Entry::Read, 1)] {
            let archive = Archive::new();
            archive.restic.during("cat", nth, &answer(&text)).unwrap();
            let error = archive.refusal(entry).error();
            assert_eq!(
                error,
                ArchiveError::Readback(ReadbackError::InvalidRepositoryIdentity),
                "{text}"
            );
            assert!(!format!("{error:?} {error}").contains("secret"));
            assert_eq!(archive.restic.ran("cat"), nth);
        }
    }
    // Another repository answers the second read, or the one a read expected.
    for (entry, nth) in [(Entry::Upload, 2), (Entry::Read, 1)] {
        let archive = Archive::new();
        archive
            .restic
            .during("cat", nth, &answer(&id(OTHER_ID)))
            .unwrap();
        assert_eq!(
            archive.refusal(entry).error(),
            ArchiveError::Readback(ReadbackError::RepositoryIdentityChanged)
        );
    }
}

#[test]
fn a_failed_admission_read_never_repeats_what_restic_said() {
    for (code, reason) in ENDS {
        for entry in Entry::BOTH {
            let archive = Archive::new();
            archive
                .restic
                .during(
                    "cat",
                    1,
                    &format!("echo secret; echo secret >&2; exit {code}"),
                )
                .unwrap();
            let error = archive.refusal(entry).error();
            assert_eq!(error, ArchiveError::Readback(reason), "{code}");
            assert!(!format!("{error:?} {error}").contains("secret"));
        }
    }
}

#[test]
fn settings_changed_during_admission_refuse_it() {
    for entry in Entry::BOTH {
        // While restic says its version: the repository is not asked for.
        let archive = Archive::new();
        let cut = archive.at("version", 1, archive.change_settings());
        let failure = archive.refusal(entry);
        cut.assert_happened();
        assert_eq!(
            failure.error(),
            stopped(AdmissionError::ConfigurationChanged)
        );
        if matches!(entry, Entry::Upload) {
            assert_eq!(*failure.effects(), asked(false, false, false));
        }
        assert_eq!(archive.commands(), ["version"]);
        // While the repository answers, or fails to: the settings are why.
        for fails in [false, true] {
            let archive = Archive::new();
            let settings = archive.journal.path().join("config/journal.json");
            let text = fs::read_to_string(&settings).unwrap();
            let changed = archive.journal.path().join("config/changed");
            fs::write(
                &changed,
                text.replacen("\"enabled\":true", "\"enabled\":false", 1),
            )
            .unwrap();
            assert_ne!(fs::read_to_string(&changed).unwrap(), text);
            archive
                .restic
                .during(
                    "cat",
                    1,
                    &format!(
                        "mv '{}' '{}'\n{}",
                        changed.display(),
                        settings.display(),
                        if fails { "exit 1" } else { "" }
                    ),
                )
                .unwrap();
            assert_eq!(
                archive.refusal(entry).error(),
                stopped(AdmissionError::ConfigurationChanged),
                "failed: {fails}"
            );
            assert_eq!(archive.commands(), ["version", "cat"]);
        }
    }
}

#[test]
fn an_admitted_upload_is_rechecked_without_asking_restic() {
    let archive = Archive::new();
    let admitted = archive.admitted();
    assert_eq!(admitted.repository_id(), REPOSITORY_ID);
    assert!(Arc::ptr_eq(admitted.journal_root(), &archive.root));
    admitted.revalidate_local().unwrap();
    archive.change_settings()();
    assert_eq!(
        admitted.revalidate_local(),
        Err(stopped(AdmissionError::ConfigurationChanged))
    );
    assert_eq!(archive.commands(), ["version", "cat", "cat"]);
}

#[test]
fn another_journal_in_the_same_place_is_never_used() {
    let archive = Archive::new();
    let parent = tempfile::tempdir().unwrap();
    let journal = parent.path().join("journal");
    fs::create_dir(&journal).unwrap();
    write_backup_section(&journal, valid_backup_section(valid_destination()));
    let root = Arc::new(JournalRoot::open(&journal).unwrap());
    let operation = prepare_with(&root, &archive.clock, &archive.cancellation);
    let admitted = archive
        .upload_from(operation)
        .unwrap_or_else(|failure| panic!("{}", failure.error()))
        .into_parts()
        .0;
    fs::rename(&journal, parent.path().join("retained")).unwrap();
    fs::create_dir(&journal).unwrap();
    write_backup_section(&journal, valid_backup_section(valid_destination()));
    assert_eq!(
        admitted.revalidate_local(),
        Err(stopped(AdmissionError::JournalIdentityChanged))
    );
    assert_eq!(archive.commands(), ["version", "cat", "cat"]);
}

/// With one second left a waiting restic is ended then, not at its own limit.
#[test]
fn a_waiting_repository_read_ends_with_the_operations_time() {
    for (entry, nth) in [(Entry::Upload, 1), (Entry::Upload, 2), (Entry::Read, 1)] {
        for credentials_run_out in [false, true] {
            let archive = Archive::new();
            let mut operation = archive.prepare();
            if credentials_run_out {
                operation.cap_credential_expiry(START + 1);
            } else {
                archive.clock.set(DEADLINE - 1);
            }
            archive.restic.during("cat", nth, "sleep 30").unwrap();
            let started = Instant::now();
            let failure = match entry {
                Entry::Upload => archive.upload_from(operation).err(),
                Entry::Read => archive.read_from(operation).err(),
            }
            .unwrap_or_else(|| panic!("{entry:?} outlived its time"));
            assert_eq!(failure.error(), ArchiveError::Readback(refused("timeout")));
            assert!(started.elapsed() < Duration::from_secs(25));
            assert_eq!(archive.restic.ran("cat"), nth);
        }
    }
}

/// An admitted upload past its time, past its credentials' time, or on a clock
/// that went back.
#[test]
fn an_admitted_upload_never_gets_more_time() {
    for (moved_to, then, reason) in [
        (DEADLINE, DEADLINE, AdmissionError::DeadlineExceeded),
        (START + 10, START + 10, AdmissionError::CredentialsExpired),
        (START - 1, START + 5, AdmissionError::ClockChanged),
    ] {
        let archive = Archive::new();
        let mut operation = archive.prepare();
        if reason == AdmissionError::CredentialsExpired {
            operation.cap_credential_expiry(START + 10);
            // A later answer can't lengthen them.
            operation.cap_credential_expiry(START + 100);
        }
        let mut admitted = archive
            .upload_from(operation)
            .unwrap_or_else(|failure| panic!("{}", failure.error()))
            .into_parts()
            .0;
        let carrier = Arc::clone(admitted.carrier());
        let (mut media, _) = archive.staged(admitted.activity());
        archive.clock.set(moved_to);
        assert_eq!(admitted.revalidate_local(), Err(stopped(reason)));
        archive.clock.set(then);
        let failure = admitted
            .archive_owned(&[media.archive_source().unwrap()])
            .unwrap_err();
        // macOS looks for the package's own program before the time.
        #[cfg(target_os = "linux")]
        assert_eq!(failure.error, reason.into());
        assert_eq!(failure.remote_effects, ArchiveRemoteEffects::NotAttempted);
        let failure = admitted.into_read_operation().err().unwrap();
        assert_eq!(failure.error(), stopped(reason));
        assert!(Arc::ptr_eq(failure.carrier().unwrap(), &carrier));
        assert_eq!(archive.commands(), ["version", "cat", "cat"]);
    }
}

#[test]
fn a_stop_or_the_end_of_time_during_the_broker_request_starts_no_restic() {
    for entry in Entry::BOTH {
        for (stop, reason) in [
            (Stop::Cancelled, ArchiveError::Cancelled),
            (Stop::OutOfTime, ArchiveError::DeadlineExceeded),
        ] {
            let clock = SetClock::new();
            let cancellation = ArchiveCancellation::new();
            let broker = Broker::answering("2030-01-01T00:00:00Z", {
                let clock = Arc::clone(&clock);
                let cancellation = cancellation.clone();
                move || stop.happen(&clock, &cancellation)
            });
            let archive = Archive {
                clock,
                cancellation,
                ..Archive::behind(&broker)
            };
            let failure = archive.refusal(entry);
            assert_eq!(failure.error(), reason, "{entry:?}");
            assert_eq!(*failure.effects(), asked(true, false, false));
            assert_eq!(broker.asked(), 1);
            assert!(archive.restic.log().is_empty());
        }
    }
}

#[test]
fn an_operation_stopped_before_the_broker_request_never_connects() {
    for entry in Entry::BOTH {
        let broker = Broker::answering("2030-01-01T00:00:00Z", || ());
        let archive = Archive::behind(&broker);
        let operation = archive.prepare();
        archive.cancellation.cancel();
        let failure = match entry {
            Entry::Upload => archive.upload_from(operation).err(),
            Entry::Read => archive.read_from(operation).err(),
        }
        .unwrap();
        assert_eq!(failure.error(), ArchiveError::Cancelled);
        assert_eq!(*failure.effects(), ArchiveAdmissionEffects::default());
        assert_eq!(broker.asked(), 0);
        assert!(archive.restic.log().is_empty());
    }
}

#[test]
fn credentials_that_ran_out_or_say_no_time_start_no_restic() {
    for entry in Entry::BOTH {
        for (expiry, reason) in [
            ("later", ArchiveError::InvalidCredentialExpiry),
            ("1970-01-01T00:00:49Z", ArchiveError::CredentialsExpired),
            ("1970-01-01T00:00:50Z", ArchiveError::CredentialsExpired),
        ] {
            let broker = Broker::answering(expiry, || ());
            let archive = Archive::behind(&broker);
            let failure = archive.refusal(entry);
            assert_eq!(failure.error(), reason, "{entry:?} {expiry}");
            assert_eq!(broker.asked(), 1);
            assert!(archive.restic.log().is_empty());
        }
    }
}

#[test]
fn a_binding_or_settings_replaced_while_the_broker_answers_start_no_restic() {
    for entry in Entry::BOTH {
        for binding in [false, true] {
            let place = Arc::new(Mutex::new(None::<(PathBuf, String)>));
            let broker = Broker::answering("2030-01-01T00:00:00Z", {
                let place = Arc::clone(&place);
                move || {
                    let place = place.lock().unwrap();
                    let (journal, address) = place.as_ref().unwrap();
                    if binding {
                        let mut binding = hosted_binding(address);
                        binding.prefix = "replacement".into();
                        solstone_core_backup::save_hosted_binding(journal, &binding).unwrap();
                    } else {
                        solstone_core_backup::set_enabled(journal, false).unwrap();
                    }
                }
            });
            let archive = Archive::behind(&broker);
            *place.lock().unwrap() = Some((
                archive.journal.path().to_owned(),
                format!("http://{}", broker.address),
            ));
            let failure = archive.refusal(entry);
            assert_eq!(failure.error(), ArchiveError::ConfigurationChanged);
            assert_eq!(broker.asked(), 1);
            assert!(archive.restic.log().is_empty());
        }
    }
}

/// An operated read is admitted on the session the broker gave, for as long as
/// that session lasts and no longer.
#[test]
fn an_operated_read_lasts_as_long_as_its_session() {
    let broker = Broker::answering("1970-01-01T00:01:00Z", || ());
    let archive = Archive::behind(&broker);
    archive
        .restic
        .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
        .unwrap();
    let operation = archive.prepare();
    let carrier = Arc::clone(operation.carrier());
    let (mut media, _) = archive.staged(operation.activity());
    let (mut read, _finish) = archive
        .read_from(operation)
        .unwrap_or_else(|failure| panic!("{}", failure.error()))
        .into_parts();
    assert_eq!(read.repository_id(), REPOSITORY_ID);
    assert!(Arc::ptr_eq(read.carrier(), &carrier));
    assert_eq!(broker.asked(), 1);
    let source = media.archive_source().unwrap();
    let file = read.discover_owned_snapshot(STORED, &source).unwrap();
    let mut copy = read
        .read_exact(&file, archive.target(read.activity()))
        .unwrap();
    assert_eq!(copy.digest(), source.digest());
    assert_eq!(copy.cleanup(), Cleanup::Complete);
    assert!(
        archive
            .restic
            .repositories()
            .iter()
            .all(|repository| repository == "s3:https://s3.example/bucket/prefix")
    );
    let before = archive.restic.log();
    archive.clock.set(60);
    let expired = ReadbackError::Admission(AdmissionError::CredentialsExpired);
    assert_eq!(read.revalidate_admission(), Err(expired));
    assert_eq!(
        read.discover_owned_snapshot(STORED, &source).err(),
        Some(expired)
    );
    assert_eq!(archive.restic.log(), before);
    assert_eq!(broker.asked(), 1);
}

#[test]
fn only_the_named_unchanged_copy_is_found_in_a_snapshot() {
    type Case = (&'static str, ReadbackError, &'static [&'static str]);
    let cases: [Case; 5] = [
        ("found", ReadbackError::ToolFailed, &["cat", "ls"]),
        ("latest", ReadbackError::InvalidSelection, &[]),
        (
            "twice",
            ReadbackError::SnapshotNodeUnavailable,
            &["cat", "ls"],
        ),
        ("changed", ReadbackError::NativeFailure, &[]),
        ("too much", ReadbackError::ToolFailed, &["cat", "ls"]),
    ];
    for (case, reason, commands) in cases {
        let archive = Archive::new();
        let mut files = vec![("/uploaded/audio.flac", ORIGINAL)];
        if case == "twice" {
            files.push(("/elsewhere/audio.flac", ORIGINAL));
        }
        archive.restic.store(STORED, &files).unwrap();
        let (mut read, _finish) = archive.reading();
        let (mut media, copy) = archive.staged(read.activity());
        let source = media.archive_source().unwrap();
        let snapshot = if case == "latest" { "latest" } else { STORED };
        if case == "changed" {
            change(&copy, false);
        }
        if case == "too much" {
            archive
                .restic
                .during("ls", 1, "head -c 1100000 /dev/zero | tr '\\0' ' '")
                .unwrap();
        }
        let found = read.discover_owned_snapshot(snapshot, &source);
        if case == "found" {
            assert_eq!(found.unwrap().archive_path, "/uploaded/audio.flac");
            source.revalidate().unwrap();
        } else {
            assert_eq!(found.err(), Some(reason), "{case}");
        }
        assert_eq!(archive.commands()[2..], *commands, "{case}");
    }
}

#[test]
fn a_copy_changed_while_its_snapshot_is_listed_is_not_what_was_uploaded() {
    for swapped in [false, true] {
        let archive = Archive::new();
        archive
            .restic
            .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
            .unwrap();
        let (mut read, _finish) = archive.reading();
        let (mut media, copy) = archive.staged(read.activity());
        let source = media.archive_source().unwrap();
        let cut = archive.at("ls", 1, move || change(&copy, swapped));
        assert_eq!(
            read.discover_owned_snapshot(STORED, &source).err(),
            Some(ReadbackError::NativeFailure)
        );
        cut.assert_happened();
    }
}

type NextLook = Box<dyn FnOnce(&AtomicI64) + Send>;

/// A clock that does something the next time it is read, and still answers with
/// the time from before.
struct ActingClock {
    now: AtomicI64,
    next: Mutex<Option<NextLook>>,
}

impl Clock for ActingClock {
    fn now_unix(&self) -> i64 {
        let now = self.now.load(Ordering::SeqCst);
        let next = self.next.lock().unwrap().take();
        if let Some(next) = next {
            next(&self.now);
        }
        now
    }
    fn iso_week(&self) -> u8 {
        7
    }
}

/// A stop or the end of time that lands together with a changed copy is what
/// the owner is told.
#[test]
fn a_stop_is_reported_before_the_change_it_came_with() {
    for (cancelled, reason) in [
        (true, AdmissionError::Cancelled),
        (false, AdmissionError::DeadlineExceeded),
    ] {
        let archive = Archive::new();
        let clock = Arc::new(ActingClock {
            now: AtomicI64::new(START),
            next: Mutex::new(None),
        });
        let operation = OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&archive.root),
            ArchiveBudget::new_cancellable(clock.as_ref(), archive.cancellation.clone()).unwrap(),
            Arc::clone(&clock) as Arc<dyn Clock + Send + Sync>,
        )
        .unwrap_or_else(|failure| panic!("{}", failure.reason()));
        let (mut read, _finish) = archive
            .read_from(operation)
            .unwrap_or_else(|failure| panic!("{}", failure.error()))
            .into_parts();
        let (mut media, copy) = archive.staged(read.activity());
        let source = media.archive_source().unwrap();
        let stop = archive.cancellation.clone();
        *clock.next.lock().unwrap() = Some(Box::new(move |now| {
            change(&copy, false);
            if cancelled {
                stop.cancel();
            } else {
                now.store(DEADLINE, Ordering::SeqCst);
            }
        }));
        assert_eq!(
            read.discover_owned_snapshot(STORED, &source).err(),
            Some(ReadbackError::Admission(reason))
        );
        assert!(source.revalidate().is_err());
        assert_eq!(archive.commands(), ["version", "cat"]);
    }
}

fn stored_file() -> ExactArchiveFile {
    ExactArchiveFile {
        repository_id: REPOSITORY_ID.into(),
        snapshot_id: STORED.into(),
        name: "audio.flac".into(),
        archive_path: "/uploaded/audio.flac".into(),
        bytes: ORIGINAL.len() as u64,
        sha256: solstone_core_journal_io::media::digest_reader(&mut &ORIGINAL[..])
            .unwrap()
            .sha256,
    }
}

/// A listing and a file read each keep why restic refused.
#[test]
fn a_refused_listing_or_file_read_keeps_why() {
    for (code, reason) in ENDS {
        for command in ["ls", "dump"] {
            let archive = Archive::new();
            archive
                .restic
                .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
                .unwrap();
            archive
                .restic
                .during(command, 1, &format!("exit {code}"))
                .unwrap();
            let (mut read, _finish) = archive.reading();
            let (mut media, _) = archive.staged(read.activity());
            let kept = if command == "ls" {
                let source = media.archive_source().unwrap();
                read.discover_owned_snapshot(STORED, &source).err()
            } else {
                let target = archive.target(read.activity());
                let failure = read.read_exact(&stored_file(), target).err();
                failure.map(|failure| failure.reason())
            };
            assert_eq!(kept, Some(reason), "{command} {code}");
            assert_eq!(archive.restic.ran(command), 1);
        }
    }
}

/// Restic is given what is left of the operation's time, so one ended at its
/// limit has used it up. That is why it stopped, not a slow answer.
#[test]
fn a_file_read_that_used_up_the_time_says_so() {
    let archive = Archive::new();
    archive
        .restic
        .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
        .unwrap();
    let (mut read, _finish) = archive.reading();
    let _staged = archive.staged(read.activity());
    let target = archive.target(read.activity());
    let clock = Arc::clone(&archive.clock);
    let cut = archive.at_then("dump", 1, move || clock.set(DEADLINE), "exit 124");
    let failure = read.read_exact(&stored_file(), target).err().unwrap();
    cut.assert_happened();
    assert_eq!(
        failure.reason(),
        ReadbackError::Admission(AdmissionError::DeadlineExceeded)
    );
}

/// Another writer may still hold a target that was handed to one, so nothing is
/// read into it and it isn't cleaned up either.
#[test]
fn a_target_already_handed_out_is_neither_written_nor_cleaned_up() {
    let archive = Archive::new();
    archive
        .restic
        .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
        .unwrap();
    let (mut read, _finish) = archive.reading();
    let _staged = archive.staged(read.activity());
    let mut target = archive.target(read.activity());
    drop(target.helper_transport().unwrap());
    let mut failure = read.read_exact(&stored_file(), target).err().unwrap();
    assert_eq!(failure.reason(), ReadbackError::NativeFailure);
    assert_eq!(failure.cleanup(), Cleanup::Refused);
    assert_eq!(archive.commands(), ["version", "cat"]);
}

/// Unwinding with a read in hand leaves its end unknown, and the next backup or
/// restore waits.
#[test]
fn a_panic_with_a_read_in_hand_is_an_unknown_end() {
    let archive = Archive::new();
    let (read, finish) = archive.reading();
    let _staged = archive.staged(read.activity());
    let target = archive.target(read.activity());
    let clock = Arc::clone(finish.owned_clock());
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let _held = (read, target);
        panic!("unwinding with a read and its target");
    }));
    assert!(panic.is_err());
    let unknown = finish.into_unknown();
    let unknown = std::thread::spawn(move || unknown).join().unwrap();
    assert_eq!(unknown.state(), DirectReadFinishState::Unknown);
    assert!(Arc::ptr_eq(unknown.owned_clock(), &clock));
    assert!(Arc::ptr_eq(unknown.journal_root(), &archive.root));
    assert!(unknown.retirement().is_none());
    assert!(!archive.another_may_start());
}

#[test]
fn an_older_snapshot_is_found_by_the_start_of_its_id_and_read() {
    let archive = Archive::new();
    archive
        .restic
        .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
        .unwrap();
    let (mut read, _finish) = archive.reading();
    let _staged = archive.staged(read.activity());
    let expected = stored_file();
    let wanted = [HistoricalArchiveFile {
        name: "audio.flac",
        bytes: expected.bytes,
        sha256: &expected.sha256,
    }];
    archive
        .restic
        .during("ls", 1, &format!("cat \"$here/{STORED}.ls\"; exit 0"))
        .unwrap();
    let found = read
        .discover_historical_snapshot(&STORED[..8], &wanted)
        .unwrap();
    assert_eq!(found.snapshot_id, STORED);
    assert_eq!(found.archive_parent, "/uploaded");
    assert_eq!(found.files.len(), 1);
    assert_eq!(found.files[0].archive_path, expected.archive_path);
    let mut copy = read
        .read_exact(&found.files[0], archive.target(read.activity()))
        .unwrap();
    assert_eq!(copy.digest().sha256, expected.sha256);
    assert_eq!(copy.cleanup(), Cleanup::Complete);
}

#[test]
fn a_refused_older_snapshot_is_not_cleared_by_a_later_good_read() {
    for doubled in [false, true] {
        let archive = Archive::new();
        archive
            .restic
            .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
            .unwrap();
        let (mut read, _finish) = archive.reading();
        let _staged = archive.staged(read.activity());
        let expected = stored_file();
        let file = || HistoricalArchiveFile {
            name: "audio.flac",
            bytes: expected.bytes,
            sha256: &expected.sha256,
        };
        let refused = if doubled {
            read.discover_historical_snapshot(STORED, &[file(), file()])
        } else {
            read.discover_historical_snapshot("latest", &[file()])
        };
        assert_eq!(refused.err(), Some(ReadbackError::InvalidSelection));
        assert_eq!(archive.commands(), ["version", "cat"]);
        let found = read
            .discover_historical_snapshot(STORED, &[file()])
            .unwrap();
        let mut copy = read
            .read_exact(&found.files[0], archive.target(read.activity()))
            .unwrap();
        assert_eq!(copy.cleanup(), Cleanup::Complete);
        drop(copy);
        let held = read.settle_direct().err().unwrap();
        assert_eq!(held.reason(), ReadbackError::InvalidSelection);
    }
}

#[test]
fn a_stop_while_an_older_snapshot_is_looked_for_ends_the_search() {
    let archive = Archive::new();
    archive
        .restic
        .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
        .unwrap();
    let (mut read, _finish) = archive.reading();
    let expected = stored_file();
    let stop = archive.cancellation.clone();
    let cut = archive.at("ls", 1, move || stop.cancel());
    let found = read.discover_historical_snapshot(
        STORED,
        &[HistoricalArchiveFile {
            name: "audio.flac",
            bytes: expected.bytes,
            sha256: &expected.sha256,
        }],
    );
    cut.assert_happened();
    let cancelled = ReadbackError::Admission(AdmissionError::Cancelled);
    assert_eq!(found.err(), Some(cancelled));
    assert_eq!(archive.commands(), ["version", "cat", "cat", "ls"]);
    assert_eq!(read.settle_direct().err().unwrap().reason(), cancelled);
}

/// The uploads themselves. macOS starts them through the installed package.
#[cfg(target_os = "linux")]
mod uploads {
    use super::*;
    use solstone_core_journal_io::media::ArchiveSource;
    use std::os::fd::AsRawFd;

    const ID_READ: &str = "cat config --no-cache --retry-lock 25m --quiet";

    fn attempted(returncode: Option<i32>, snapshot: Option<&str>) -> ArchiveRemoteEffects {
        ArchiveRemoteEffects::Attempted {
            returncode,
            observed_snapshot_id: snapshot.map(str::to_owned),
        }
    }

    fn flags(source: &ArchiveSource<'_>) -> i32 {
        nix::fcntl::fcntl(source.descriptor().unwrap(), nix::fcntl::FcntlArg::F_GETFD).unwrap()
    }

    #[test]
    fn an_upload_runs_exactly_these_commands_on_exactly_this_file() {
        let archive = Archive::new();
        let mut admitted = archive.admitted();
        let (mut media, copy) = archive.staged(admitted.activity());
        fs::write(archive.journal.path().join("owned/other.flac"), b"other").unwrap();
        let source = media.archive_source().unwrap();
        let before = flags(&source);
        assert!(source.descriptor().unwrap().as_raw_fd() > 2);
        let snapshot = admitted
            .archive_owned(std::slice::from_ref(&source))
            .unwrap();
        assert_eq!(
            snapshot,
            ArchiveSnapshot {
                repository_id: REPOSITORY_ID.into(),
                snapshot_id: UPLOADED.into(),
            }
        );
        assert_eq!(
            archive.restic.log(),
            [
                "version",
                ID_READ,
                ID_READ,
                ID_READ,
                ID_READ,
                &format!(
                    "backup --force --no-cache --tag spb-offload-archive --retry-lock 30m {} --json",
                    source.path().display()
                ),
                ID_READ,
                ID_READ,
            ]
        );
        // The same repository every time, the one in the settings.
        assert_eq!(archive.restic.repositories(), ["s3:repo"; 8]);
        // What restic could read through that path was the private copy.
        let uploaded = archive.restic.program().parent().unwrap().join(UPLOADED);
        assert_eq!(fs::read(uploaded.join("audio.flac")).unwrap(), ORIGINAL);
        assert_eq!(fs::read_dir(uploaded).unwrap().count(), 1);
        source.revalidate().unwrap();
        assert_eq!(flags(&source), before);
        assert!(copy.exists());
        drop(source);
        assert_eq!(media.cleanup(), Cleanup::Complete);
    }

    /// The command a copy changes during, and what restic runs up to the next
    /// look at the copy. With no command, it changes before the first.
    type Look = (Option<(&'static str, usize)>, &'static [&'static str]);

    #[test]
    fn a_copy_that_changes_at_any_point_is_refused_at_the_next_look() {
        const LOOKS: [Look; 6] = [
            (None, &[]),
            (Some(("cat", 3)), &["cat", "cat"]),
            (Some(("cat", 4)), &["cat", "cat"]),
            (Some(("backup", 1)), &["cat", "cat", "backup"]),
            (Some(("cat", 5)), &["cat", "cat", "backup", "cat", "cat"]),
            (Some(("cat", 6)), &["cat", "cat", "backup", "cat", "cat"]),
        ];
        for (during, commands) in LOOKS {
            for swapped in [false, true] {
                let archive = Archive::new();
                let mut admitted = archive.admitted();
                let (mut media, copy) = archive.staged(admitted.activity());
                let source = media.archive_source().unwrap();
                let place = copy.clone();
                let cut = match during {
                    Some((command, nth)) => {
                        Some(archive.at(command, nth, move || change(&place, swapped)))
                    }
                    None => {
                        change(&place, swapped);
                        None
                    }
                };
                let failure = admitted.archive_owned(&[source]).unwrap_err();
                if let Some(cut) = cut {
                    cut.assert_happened();
                }
                assert_eq!(
                    failure,
                    ArchiveFailure {
                        diagnostic: None,
                        error: ArchiveError::SourceUnavailable,
                        remote_effects: if commands.contains(&"backup") {
                            attempted(Some(0), Some(UPLOADED))
                        } else {
                            ArchiveRemoteEffects::NotAttempted
                        },
                    },
                    "{during:?}"
                );
                assert_eq!(archive.commands()[3..], *commands, "{during:?}");
                assert!(copy.exists());
            }
        }
    }

    #[test]
    fn a_changed_copy_is_the_reason_whatever_the_upload_answered() {
        for code in [0, 3] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, copy) = archive.staged(admitted.activity());
            let source = media.archive_source().unwrap();
            archive
                .restic
                .during(
                    "backup",
                    1,
                    &format!(
                        "printf '%s' '{}' > '{}'\nprintf '%s\\n' '{}'\nexit {code}",
                        std::str::from_utf8(CHANGED).unwrap(),
                        copy.display(),
                        json!({"message_type": "summary", "snapshot_id": UPLOADED}),
                    ),
                )
                .unwrap();
            let failure = admitted.archive_owned(&[source]).unwrap_err();
            assert_eq!(fs::read(&copy).unwrap(), CHANGED);
            assert_eq!(failure.error, ArchiveError::SourceUnavailable);
            assert_eq!(
                failure.remote_effects,
                attempted(Some(code), Some(UPLOADED))
            );
            assert_eq!(archive.commands()[3..], ["cat", "cat", "backup"]);
        }
    }

    /// A stop ends the upload that runs. One that lands as it finishes keeps
    /// what it had made.
    #[test]
    fn a_stopped_upload_says_what_it_had_done() {
        for (command, nth, effects, commands) in [
            ("cat", 3, ArchiveRemoteEffects::NotAttempted, &["cat"][..]),
            (
                "cat",
                4,
                ArchiveRemoteEffects::NotAttempted,
                &["cat", "cat"],
            ),
            (
                "backup",
                1,
                attempted(None, None),
                &["cat", "cat", "backup"],
            ),
            (
                "cat",
                5,
                attempted(Some(0), Some(UPLOADED)),
                &["cat", "cat", "backup", "cat"],
            ),
        ] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            let stop = archive.cancellation.clone();
            let cut = archive.at(command, nth, move || stop.cancel());
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            cut.assert_happened();
            assert_eq!(
                failure,
                ArchiveFailure {
                    diagnostic: None,
                    error: ArchiveError::Cancelled,
                    remote_effects: effects,
                }
            );
            assert_eq!(archive.commands()[3..], *commands);
            let refused = admitted.into_read_operation().err().unwrap();
            assert_eq!(refused.error(), stopped(AdmissionError::Cancelled));
        }
    }

    /// Nobody can say what an upload that failed or was stopped left in the
    /// repository. It is never let go as one that wrote nothing, and the next
    /// backup or restore waits.
    #[test]
    fn an_upload_that_was_never_confirmed_stays_held() {
        let unused = Archive::new();
        assert!(unused.admitted().into_owned_hold().release_unused().is_ok());
        assert!(unused.another_may_start());
        for stopped in [false, true] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            let cut = stopped.then(|| {
                let stop = archive.cancellation.clone();
                archive.at("backup", 1, move || stop.cancel())
            });
            if !stopped {
                archive.restic.during("backup", 1, "exit 1").unwrap();
            }
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            if let Some(cut) = cut {
                cut.assert_happened();
            }
            let code = (!stopped).then_some(1);
            assert_eq!(failure.remote_effects, attempted(code, None));
            assert_eq!(media.cleanup(), Cleanup::Complete);
            drop(media);
            let held = admitted.into_owned_hold();
            let held = held.release_unused().expect_err("let go as unused");
            let held = held.release_refused().err().expect("let go as refused");
            assert!(!archive.another_may_start());
            drop(held);
        }
    }

    /// A good read afterwards doesn't answer for the upload before it.
    #[test]
    fn a_failed_upload_is_not_cleared_by_a_later_good_read() {
        for fails in [false, true] {
            let archive = Archive::new();
            archive
                .restic
                .store(STORED, &[("/uploaded/audio.flac", ORIGINAL)])
                .unwrap();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            if fails {
                archive.restic.during("backup", 1, "exit 1").unwrap();
            }
            let uploaded = admitted.archive_owned(&[media.archive_source().unwrap()]);
            assert_eq!(uploaded.is_err(), fails);
            let mut read = admitted
                .into_read_operation()
                .unwrap_or_else(|failure| panic!("handover: {}", failure.error()));
            let target = archive.target(read.activity());
            let mut good = read
                .read_exact(&stored_file(), target)
                .unwrap_or_else(|failure| panic!("read: {}", failure.reason()));
            assert_eq!(good.cleanup(), Cleanup::Complete);
            assert_eq!(
                read.settle_direct().err().map(|held| held.reason()),
                fails.then_some(ReadbackError::ToolFailed)
            );
        }
    }

    /// The look at the repository after an upload comes first. When that is
    /// refused too, its reason is the one kept.
    #[test]
    fn a_refused_upload_keeps_why() {
        let look = |code: i32| (code != 0).then(|| format!("exit {code}"));
        for (upload, after, reason) in ENDS
            .map(|(code, reason)| (code, 0, reason))
            .into_iter()
            .chain([
                (1, 11, refused("locked")),
                (12, 11, refused("locked")),
                (11, 1, ReadbackError::ToolFailed),
            ])
        {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            archive
                .restic
                .during("backup", 1, &format!("exit {upload}"))
                .unwrap();
            if let Some(end) = look(after) {
                archive.restic.during("cat", 5, &end).unwrap();
            }
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            assert_eq!(
                (failure.error, failure.remote_effects),
                (
                    ArchiveError::Readback(reason),
                    attempted(Some(upload), None)
                ),
                "{upload} {after}"
            );
        }
    }

    #[test]
    fn an_upload_that_used_up_the_time_says_so() {
        let archive = Archive::new();
        let mut admitted = archive.admitted();
        let (mut media, _) = archive.staged(admitted.activity());
        let clock = Arc::clone(&archive.clock);
        let cut = archive.at_then("backup", 1, move || clock.set(DEADLINE), "exit 124");
        let failure = admitted
            .archive_owned(&[media.archive_source().unwrap()])
            .unwrap_err();
        cut.assert_happened();
        assert_eq!(failure.error, ArchiveError::DeadlineExceeded);
        assert_eq!(failure.remote_effects, attempted(Some(124), None));
    }

    /// With one second left a waiting upload is ended then, and counts as
    /// attempted.
    #[test]
    fn a_waiting_upload_ends_with_the_operations_time() {
        for (command, nth, effects) in [
            ("cat", 3, ArchiveRemoteEffects::NotAttempted),
            ("backup", 1, attempted(Some(124), None)),
            ("cat", 5, attempted(Some(0), Some(UPLOADED))),
        ] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            archive.restic.during(command, nth, "sleep 30").unwrap();
            archive.clock.set(DEADLINE - 1);
            let started = Instant::now();
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            assert!(started.elapsed() < Duration::from_secs(25));
            assert_eq!(failure.error, ArchiveError::Readback(refused("timeout")));
            assert_eq!(failure.remote_effects, effects, "{command} {nth}");
        }
    }

    #[test]
    fn a_repository_that_changed_around_an_upload_is_never_a_success() {
        let other = answer(&json!({"version": 2, "id": OTHER_ID}).to_string());
        for nth in [3, 4, 5, 6] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            archive.restic.during("cat", nth, &other).unwrap();
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            assert_eq!(
                failure,
                ArchiveFailure {
                    diagnostic: None,
                    error: ArchiveError::RepositoryIdentityChanged,
                    remote_effects: if nth < 5 {
                        ArchiveRemoteEffects::NotAttempted
                    } else {
                        attempted(Some(0), Some(UPLOADED))
                    },
                },
                "{nth}"
            );
            assert_eq!(archive.restic.ran("cat"), nth);
            assert_eq!(archive.restic.ran("backup"), usize::from(nth > 4));
        }
    }

    #[test]
    fn settings_changed_during_an_upload_keep_the_snapshot_it_made() {
        let archive = Archive::new();
        let mut admitted = archive.admitted();
        let (mut media, _) = archive.staged(admitted.activity());
        let cut = archive.at("backup", 1, archive.change_settings());
        let failure = admitted
            .archive_owned(&[media.archive_source().unwrap()])
            .unwrap_err();
        cut.assert_happened();
        assert_eq!(
            failure,
            ArchiveFailure {
                diagnostic: None,
                error: ArchiveError::ConfigurationChanged,
                remote_effects: attempted(Some(0), Some(UPLOADED)),
            }
        );
        assert_eq!(archive.commands()[3..], ["cat", "cat", "backup"]);
    }

    #[test]
    fn an_incomplete_or_unnamed_snapshot_is_never_a_success() {
        let failed = ArchiveError::Readback(ReadbackError::ToolFailed);
        for (code, id, error) in [
            (3, UPLOADED, failed),
            (1, UPLOADED, failed),
            (0, "", ArchiveError::SnapshotIdentityInvalid),
            (0, "latest", ArchiveError::SnapshotIdentityInvalid),
            (0, "cccccccc", ArchiveError::SnapshotIdentityInvalid),
        ] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut media, _) = archive.staged(admitted.activity());
            archive
                .restic
                .during(
                    "backup",
                    1,
                    &format!(
                        "printf '%s\\n' '{}'\nexit {code}",
                        json!({"message_type": "summary", "snapshot_id": id})
                    ),
                )
                .unwrap();
            let failure = admitted
                .archive_owned(&[media.archive_source().unwrap()])
                .unwrap_err();
            assert_eq!(
                failure,
                ArchiveFailure {
                    diagnostic: None,
                    error,
                    remote_effects: attempted(Some(code), (id == UPLOADED).then_some(id)),
                },
                "{code} {id}"
            );
        }
    }

    #[test]
    fn an_upload_needs_a_file_and_one_name_for_each() {
        for doubled in [false, true] {
            let archive = Archive::new();
            let mut admitted = archive.admitted();
            let (mut one, _) = archive.staged(admitted.activity());
            let (mut two, _) = archive.staged(admitted.activity());
            let sources = if doubled {
                vec![one.archive_source().unwrap(), two.archive_source().unwrap()]
            } else {
                vec![]
            };
            let failure = admitted.archive_owned(&sources).unwrap_err();
            assert_eq!(failure.error, ArchiveError::InvalidSelection);
            assert_eq!(failure.remote_effects, ArchiveRemoteEffects::NotAttempted);
            assert_eq!(archive.commands(), ["version", "cat", "cat"]);
        }
    }
}
