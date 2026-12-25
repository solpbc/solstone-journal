// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Turning off a backup in the owner's own storage, against a stand-in for restic
//! that keeps data until a prune, as the real one does.

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::Path;
use std::sync::mpsc;
use std::sync::{Arc, Mutex};

use serde_json::json;
use solstone_core_backup::Destination;
use solstone_core_backup_runtime::runner::{ToolOutput, ToolRequest, ToolRunner};
use solstone_core_backup_runtime::storage_use;
use solstone_core_backup_runtime::test_support::{TeardownResticFixture, teardown_restic};
use solstone_core_backup_runtime::{
    BackupServices, NativeJournalMaintenance, UreqHttpTransport, run_backup, run_prune,
    run_verification,
};
use solstone_core_journal_io::activity::ActivityLease;
#[cfg(unix)]
use solstone_core_journal_io::activity_obligations::NativeObligation;
use solstone_core_journal_io::activity_obligations::observe_obligations;
use solstone_core_removals::{Page, Surface};

use super::super::{cause, held_reason, record_backup_off};
use super::*;

mod cut_off;
mod gone;
mod question;

const NOW: i64 = 1_700_000_000;

struct Fixed;
impl Clock for Fixed {
    fn now_unix(&self) -> i64 {
        NOW
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

fn answer(returncode: i32, stdout: &str) -> io::Result<ToolOutput> {
    Ok(ToolOutput {
        returncode,
        stdout: stdout.as_bytes().to_vec(),
        stderr: Vec::new(),
    })
}

/// Whether restic's search finds `path` with `pattern`: folder by folder, with
/// `*` and `?` as it reads them.
fn finds(pattern: &str, path: &str) -> bool {
    fn fits(pattern: &[char], name: &[char]) -> bool {
        match pattern.split_first() {
            None => name.is_empty(),
            Some(('*', rest)) => (0..=name.len()).any(|at| fits(rest, &name[at..])),
            Some((one, rest)) => name
                .split_first()
                .is_some_and(|(first, left)| ['?', *first].contains(one) && fits(rest, left)),
        }
    }
    let folders = |path: &str| -> Vec<Vec<char>> {
        let folders = path.to_lowercase();
        folders
            .split('/')
            .map(|one| one.chars().collect())
            .collect()
    };
    let (pattern, path) = (folders(pattern), folders(path));
    pattern.len() == path.len() && pattern.iter().zip(&path).all(|(one, name)| fits(one, name))
}

/// What restic's search says of `files`, each in a snapshot, for one call.
pub(super) fn found(files: &[(String, String)], call: &[String]) -> String {
    assert!(call.iter().any(|word| word == "--ignore-case"));
    let patterns: Vec<_> = call.iter().filter(|word| word.starts_with('/')).collect();
    assert!(!patterns.is_empty());
    let found = files
        .iter()
        .filter(|(_, path)| patterns.iter().any(|pattern| finds(pattern, path)))
        .map(|(snapshot, path)| json!({"matches":[{"path":path}], "hits":1, "snapshot":snapshot}));
    serde_json::Value::from_iter(found).to_string()
}

fn lists(call: &[String], what: &str) -> bool {
    call[0] == "list" && call[1] == what
}

/// The folder an upload's files are in, inside the backup.
const STORED_IN: &str = "/staging";

type Step = Box<dyn Fn(&[String]) -> Option<io::Result<ToolOutput>> + Send + Sync>;

/// What the owner's storage holds, and everything it was asked.
#[derive(Default)]
struct Storage {
    snapshots: Mutex<Vec<String>>,
    data: Mutex<bool>,
    /// What `restic snapshots` says is there.
    catalog: Mutex<serde_json::Value>,
    /// What `restic cat tree` says is in each snapshot's folder.
    trees: Mutex<std::collections::BTreeMap<String, serde_json::Value>>,
    /// The id a record line gives for the storage of an upload.
    id: Mutex<String>,
    /// Files in its backups of a journal: the snapshot, and where.
    files: Mutex<Vec<(String, String)>>,
    /// Whether a delete that was killed left its lock behind.
    left_locked: Mutex<bool>,
    calls: Mutex<Vec<Vec<String>>>,
    /// Runs before the storage answers, and may answer in its place.
    step: Mutex<Option<Step>>,
}

impl Storage {
    fn holding(snapshots: usize) -> Arc<Self> {
        let ids: Vec<_> = (0..snapshots).map(|n| format!("{n:064x}")).collect();
        let backup = |id| json!({"id":id, "time":"2026-01-01T00:00:00Z", "paths":["/journal"]});
        Arc::new(Self {
            data: Mutex::new(true),
            catalog: Mutex::new(ids.iter().map(backup).collect()),
            snapshots: Mutex::new(ids),
            id: Mutex::new("a".repeat(64)),
            ..Self::default()
        })
    }

    fn step(
        &self,
        step: impl Fn(&[String]) -> Option<io::Result<ToolOutput>> + Send + Sync + 'static,
    ) {
        *self.step.lock().unwrap() = Some(Box::new(step));
    }

    fn fail(&self, command: &'static str, returncode: i32) {
        self.step(move |call| {
            (call[0] == command).then(|| {
                let stderr = format!("Fatal: {command} stopped").into();
                answer(returncode, "").map(|failed| ToolOutput { stderr, ..failed })
            })
        });
    }

    fn works_again(&self) {
        *self.step.lock().unwrap() = None;
        self.calls.lock().unwrap().clear();
    }

    /// The calls' first words, in order.
    fn asked(&self) -> Vec<String> {
        let calls = self.calls.lock().unwrap();
        calls.iter().map(|call| call[0].clone()).collect()
    }
}

struct StandIn(Arc<Storage>);
impl ToolRunner for StandIn {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let call: Vec<String> = request
            .argv
            .iter()
            .map(|word| word.to_str().unwrap().to_owned())
            .filter(|word| word != "--no-cache")
            .collect();
        self.0.calls.lock().unwrap().push(call.clone());
        let step = self.0.step.lock().unwrap().take();
        if let Some(step) = step {
            let answered = step(&call);
            self.0.step.lock().unwrap().get_or_insert(step);
            if let Some(answered) = answered {
                return answered;
            }
        }
        match call[0].as_str() {
            "unlock" => {
                *self.0.left_locked.lock().unwrap() = false;
                answer(0, "")
            }
            _ if *self.0.left_locked.lock().unwrap()
                && !call.iter().any(|word| word == "--no-lock") =>
            {
                answer(11, "")
            }
            "list" if lists(&call, "packs") => answer(
                0,
                if *self.0.data.lock().unwrap() {
                    "ab12"
                } else {
                    ""
                },
            ),
            "list" => {
                assert_eq!(call[1], "snapshots");
                answer(0, &self.0.snapshots.lock().unwrap().join("\n"))
            }
            "snapshots" => answer(0, &self.0.catalog.lock().unwrap().to_string()),
            "cat" if call[1] == "config" => {
                let id = self.0.id.lock().unwrap().clone();
                answer(0, &json!({"version":2, "id":id}).to_string())
            }
            "find" => answer(0, &found(&self.0.files.lock().unwrap(), &call)),
            "cat" => {
                let (id, folder) = call[2].split_once(':').unwrap();
                assert_eq!((call[1].as_str(), folder), ("tree", STORED_IN));
                match self.0.trees.lock().unwrap().get(id) {
                    Some(tree) => answer(0, &tree.to_string()),
                    None => answer(1, ""),
                }
            }
            "forget" => {
                self.0
                    .snapshots
                    .lock()
                    .unwrap()
                    .retain(|id| !call.contains(id));
                answer(0, "")
            }
            "prune" => {
                *self.0.data.lock().unwrap() = !self.0.snapshots.lock().unwrap().is_empty();
                answer(0, "")
            }
            other => panic!("unexpected call: {other}"),
        }
    }
}

struct OwnStorage {
    temp: tempfile::TempDir,
    storage: Arc<Storage>,
    _restic: TeardownResticFixture,
}

impl OwnStorage {
    fn new(storage: Arc<Storage>) -> Self {
        let temp = tempfile::tempdir().unwrap();
        // Nothing listens here once it is dropped, so what the bucket keeps
        // stays unknown and no request leaves this computer.
        let port = TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let name = temp.path().file_name().unwrap().to_str().unwrap();
        let destination = Destination {
            repository: format!("s3:http://127.0.0.1:{port}/bucket/{name}"),
            backend: "s3".into(),
            credentials: json!({"access_key_id":"made-up","secret_access_key":"made-up"})
                .as_object()
                .unwrap()
                .clone(),
        };
        solstone_core_backup::set_destination(temp.path(), &destination).unwrap();
        solstone_core_backup::generate_and_store_keys(temp.path()).unwrap();
        solstone_core_backup::set_enabled(temp.path(), true).unwrap();
        let restic = teardown_restic(&destination.repository, StandIn(storage.clone()));
        Self {
            temp,
            storage,
            _restic: restic,
        }
    }

    fn path(&self) -> &Path {
        self.temp.path()
    }

    fn settings(&self) -> Vec<u8> {
        fs::read(self.path().join("config/journal.json")).unwrap()
    }

    fn turn_off(&self) -> OwnedTeardownOutcome {
        self.turn_off_with(None)
    }

    fn turn_off_with(&self, answer: Option<&str>) -> OwnedTeardownOutcome {
        let outcome = run_owned_teardown(
            self.path(),
            Arc::new(Fixed),
            ArchiveCancellation::new(),
            "fixture",
            answer,
        );
        record_backup_off(self.path(), &outcome, Surface::Web { page: Page::Backup });
        outcome
    }

    /// The turn-offs in the removal history.
    fn deletions_recorded(&self) -> usize {
        let history = solstone_core_removals::history(self.path(), 10).unwrap();
        let turn_off = |entry: &&solstone_core_removals::Entry| {
            entry.action == solstone_core_removals::Action::BackupOff
        };
        history.entries.iter().filter(turn_off).count()
    }

    /// The backup is gone, the settings say so, and the journal is free.
    fn assert_off(&self, outcome: OwnedTeardownOutcome) {
        assert!(
            matches!(outcome, OwnedTeardownOutcome::Finished(_)),
            "{:?} {:?}",
            outcome.phase(),
            held_reason(&outcome)
        );
        assert!(!*self.storage.data.lock().unwrap(), "data was left behind");
        assert!(
            solstone_core_backup::get_destination(self.path())
                .unwrap()
                .is_none()
        );
        assert_eq!(self.deletions_recorded(), 1);
        drop(outcome);
        self.assert_free();
    }

    /// Nothing says the backup is gone, and it can be tried again.
    fn assert_kept(&self, outcome: &OwnedTeardownOutcome, reason: &str, settings: &[u8]) {
        assert!(matches!(outcome, OwnedTeardownOutcome::Held(_)));
        assert_eq!(held_reason(outcome), Some(reason));
        assert_eq!(self.settings(), settings);
        assert_eq!(self.deletions_recorded(), 0);
    }

    fn assert_free(&self) {
        let root = Arc::new(JournalRoot::open(self.path()).unwrap());
        drop(ActivityLease::try_acquire(root).unwrap());
    }
}

fn services<'a>(runner: &'a dyn ToolRunner) -> BackupServices<'a> {
    BackupServices {
        runner,
        http: &UreqHttpTransport,
        clock: &Fixed,
        restic: Some(Path::new("/made-up/restic").into()),
        rclone_path: None,
        version: "fixture",
        journal_maintenance: &NativeJournalMaintenance,
    }
}

/// A runner for jobs that must never start one.
struct Never;
impl ToolRunner for Never {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        panic!("a job ran while backup was being turned off: {request:?}");
    }
}

/// Uploads until it is let go.
struct Uploading {
    started: mpsc::Sender<()>,
    finish: Mutex<mpsc::Receiver<()>>,
}
impl ToolRunner for Uploading {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if request.argv.iter().any(|word| word == "backup") {
            self.started.send(()).unwrap();
            self.finish.lock().unwrap().recv().unwrap();
            return answer(1, "");
        }
        answer(0, "[]")
    }
}

#[test]
fn a_turn_off_during_a_first_upload_is_refused_and_works_once_it_ends() {
    // The upload has sent data, and there is no snapshot yet.
    let journal = OwnStorage::new(Storage::holding(0));
    let (started, uploading) = mpsc::channel();
    let (finish, finished) = mpsc::channel();
    std::thread::scope(|scope| {
        let backup = scope.spawn(|| {
            let runner = Uploading {
                started,
                finish: Mutex::new(finished),
            };
            run_backup(journal.path(), &services(&runner))
        });
        uploading.recv().unwrap();
        let settings = journal.settings();
        let outcome = journal.turn_off();
        journal.assert_kept(&outcome, "backup_running", &settings);
        assert!(outcome.refused_before_effects());
        assert!(journal.storage.asked().is_empty());
        drop(outcome);
        // An owner can still delete a recording, and another job can still start.
        journal.assert_free();
        drop(storage_use::share(journal.path()).ok().unwrap());
        finish.send(()).unwrap();
        assert_eq!(backup.join().unwrap().status, "error");
    });
    journal.assert_off(journal.turn_off());
}

/// The settings as every nightly job up to 2.0.41 left them with offload off,
/// and a backup of three snapshots, the last one tagged `tags`.
fn never_offloaded(tags: &serde_json::Value) -> OwnStorage {
    let journal = OwnStorage::new(Storage::holding(3));
    solstone_core_backup::record_offload_result(
        journal.path(),
        "skipped",
        json!(NOW),
        json!("disabled"),
        json!(0),
        json!(0),
        json!(false),
        None,
        None,
    )
    .unwrap();
    let mut settings: serde_json::Value = serde_json::from_slice(&journal.settings()).unwrap();
    // It wrote the time of every run, and never when it last listed files.
    settings["backup"]["last_offload"]
        .as_object_mut()
        .unwrap()
        .remove("last_marked_time");
    fs::write(
        journal.path().join("config/journal.json"),
        settings.to_string(),
    )
    .unwrap();
    if !tags.is_null() {
        journal.storage.catalog.lock().unwrap()[2]["tags"] = tags.clone();
    }
    journal
}

#[test]
fn an_old_offload_record_does_not_keep_a_backup_that_holds_no_archive() {
    for tags in [json!(null), json!(["solstone-kept-before-restore"])] {
        let journal = never_offloaded(&tags);
        journal.assert_off(journal.turn_off());
        assert_eq!(
            journal.storage.asked()[..3],
            ["list", "snapshots", "list"],
            "looked once, then deleted"
        );
    }
    // Offload that is on asks the same of the list, and has the same answer.
    let journal = OwnStorage::new(Storage::holding(1));
    let on = json!({"enabled":true, "budget_bytes":1, "floor_bytes":null});
    solstone_core_backup::set_offload(journal.path(), on.as_object().unwrap()).unwrap();
    journal.assert_off(journal.turn_off());
    // Nor does storage a first upload never finished to.
    let journal = never_offloaded(&json!(null));
    journal.storage.snapshots.lock().unwrap().clear();
    *journal.storage.catalog.lock().unwrap() = json!([]);
    journal.assert_off(journal.turn_off());
}

#[test]
fn a_missing_offload_record_goes_by_what_the_backup_holds() {
    type Change = Box<dyn Fn(&Storage)>;
    let no_change = || -> Change { Box::new(|_| ()) };
    const ASKS: &str = "backup_unaccounted";
    const UNREAD: &str = "backup_unread";
    let cases: [(&str, serde_json::Value, Change, &str); 10] = [
        ("an archive", json!(["solstone-archive"]), no_change(), ASKS),
        (
            "an older archive",
            json!(["spb-offload-archive"]),
            no_change(),
            ASKS,
        ),
        (
            "a tag of someone else's",
            json!(["theirs"]),
            no_change(),
            ASKS,
        ),
        (
            "a snapshot restic couldn't read",
            json!(null),
            Box::new(|storage| {
                storage
                    .catalog
                    .lock()
                    .unwrap()
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }),
            UNREAD,
        ),
        (
            "a listing that failed and said nothing",
            json!(null),
            Box::new(|storage| *storage.catalog.lock().unwrap() = json!([])),
            UNREAD,
        ),
        (
            "an archive only the second listing has",
            json!(["solstone-archive"]),
            Box::new(|storage| {
                storage.snapshots.lock().unwrap().pop();
            }),
            UNREAD,
        ),
        (
            "something that isn't a listing",
            json!(null),
            Box::new(|storage| *storage.catalog.lock().unwrap() = json!({})),
            UNREAD,
        ),
        (
            "ids that couldn't be listed",
            json!(null),
            Box::new(|storage| storage.fail("list", 1)),
            UNREAD,
        ),
        (
            "snapshots that couldn't be listed",
            json!(null),
            Box::new(|storage| storage.fail("snapshots", 1)),
            UNREAD,
        ),
        (
            "storage that couldn't be reached in time",
            json!(null),
            Box::new(|storage| storage.fail("list", 124)),
            UNREAD,
        ),
    ];
    for (case, tags, change, reason) in cases {
        let journal = never_offloaded(&tags);
        change(&journal.storage);
        let settings = journal.settings();
        let outcome = journal.turn_off();
        assert_eq!(held_reason(&outcome), Some(reason), "{case}");
        journal.assert_kept(&outcome, reason, &settings);
        assert!(outcome.refused_before_effects(), "{case}");
        assert!(*journal.storage.data.lock().unwrap(), "{case}");
        assert!(
            journal
                .storage
                .asked()
                .iter()
                .all(|asked| asked == "list" || asked == "snapshots"),
            "{case}"
        );
        drop(outcome);
        journal.assert_free();
    }
}

#[test]
fn no_backup_job_starts_while_a_turn_off_deletes() {
    let journal = OwnStorage::new(Storage::holding(3));
    let path = journal.path().to_owned();
    let tried = Arc::new(Mutex::new(Vec::new()));
    let seen = tried.clone();
    journal.storage.step(move |call| {
        if matches!(call[0].as_str(), "forget" | "prune") {
            let before = fs::read(path.join("config/journal.json")).unwrap();
            let backup = run_backup(&path, &services(&Never));
            let prune = run_prune(&path, &services(&Never));
            let check = run_verification(&path, &services(&Never), &Fixed);
            let erase = crate::backup_erase::run(&path, &services(&Never));
            for (status, reason) in [
                (&backup.status, &backup.detail),
                (&prune.status, &prune.error_reason),
                (&check.status, &check.reason),
            ] {
                assert_eq!(status, "skipped");
                assert_eq!(reason.as_deref(), Some(storage_use::TURNING_OFF));
            }
            assert_eq!(erase.state, "waiting");
            assert_eq!(
                fs::read(path.join("config/journal.json")).unwrap(),
                before,
                "a job that was kept out recorded a result"
            );
            seen.lock().unwrap().push(call[0].clone());
        }
        None
    });
    journal.assert_off(journal.turn_off());
    assert_eq!(*tried.lock().unwrap(), ["forget", "prune"]);
}

#[test]
fn storage_that_lists_no_snapshots_is_still_pruned() {
    let journal = OwnStorage::new(Storage::holding(0));
    journal.assert_off(journal.turn_off());
    assert_eq!(
        journal.storage.asked(),
        ["list", "list", "unlock", "prune", "list", "list"]
    );
}

#[test]
fn a_prune_cut_short_leaves_the_backup_on_and_the_next_try_finishes_it() {
    let journal = OwnStorage::new(Storage::holding(2));
    let settings = journal.settings();
    journal.storage.fail("prune", 1);
    let outcome = journal.turn_off();
    // The snapshots are gone and their data is not.
    assert!(journal.storage.snapshots.lock().unwrap().is_empty());
    assert!(*journal.storage.data.lock().unwrap());
    journal.assert_kept(&outcome, "teardown_partial", &settings);
    drop(outcome);
    journal.assert_free();
    journal.storage.works_again();
    journal.assert_off(journal.turn_off());
    assert_eq!(
        journal.storage.asked(),
        ["list", "list", "unlock", "prune", "list", "list"]
    );
}

#[test]
fn a_turn_off_that_died_while_pruning_is_finished_by_the_next_one() {
    let journal = OwnStorage::new(Storage::holding(2));
    let settings = journal.settings();
    journal
        .storage
        .step(|call| (call[0] == "prune").then(|| panic!("the process ended here")));
    let outcome = journal.turn_off();
    assert!(matches!(outcome, OwnedTeardownOutcome::Unknown(_)));
    assert_eq!(held_reason(&outcome), None);
    assert_eq!(journal.settings(), settings);
    assert_eq!(journal.deletions_recorded(), 0);
    // It keeps no backup from running, even before anyone lets go of it.
    drop(storage_use::share(journal.path()).ok().unwrap());
    drop(outcome);
    journal.storage.works_again();
    // A killed prune leaves its lock behind.
    *journal.storage.left_locked.lock().unwrap() = true;
    journal.assert_off(journal.turn_off());
}

#[test]
fn many_snapshots_are_forgotten_in_batches_and_pruned_once() {
    let journal = OwnStorage::new(Storage::holding(600));
    let every: Vec<String> = journal.storage.snapshots.lock().unwrap().clone();
    journal.assert_off(journal.turn_off());
    let calls = journal.storage.calls.lock().unwrap();
    let forgotten: Vec<&[String]> = calls
        .iter()
        .filter(|call| call[0] == "forget")
        .map(|call| {
            let ids = call.iter().position(|word| word == "--retry-lock").unwrap();
            &call[1..ids]
        })
        .collect();
    assert!(forgotten.iter().all(|batch| batch.len() <= 256));
    assert_eq!(forgotten.concat(), every);
    assert_eq!(calls.iter().filter(|call| call[0] == "prune").count(), 1);
    assert!(
        !calls
            .iter()
            .flatten()
            .any(|word| word == "--remove-all" || word == "--prune")
    );
}

#[test]
fn a_recording_left_only_in_the_backup_stops_the_batches_that_follow() {
    let journal = OwnStorage::new(Storage::holding(600));
    let settings = journal.settings();
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    journal.storage.step(move |call| {
        if call[0] == "forget" {
            fs::write(&ledger, b"{torn\n").unwrap();
        }
        None
    });
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "teardown_partial", &settings);
    assert_eq!(
        journal.storage.asked(),
        ["list", "snapshots", "list", "unlock", "forget"],
        "nothing is deleted once a recording may be only in the backup"
    );
}

const RECORDING: &[u8] = b"synthetic recording";

/// A record line as its writer lays it out.
fn record_line(line: serde_json::Value) -> Vec<u8> {
    let event: solstone_core_retention::archive_catalog::codec::Event =
        serde_json::from_value(line).unwrap();
    let mut bytes = serde_json::to_vec(&event).unwrap();
    bytes.push(b'\n');
    bytes
}

/// A record line saying offload put `segment`'s recording in the backup.
fn archived(journal: &OwnStorage, segment: &str) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    let folder = journal.path().join("chronicle/20260101").join(segment);
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("audio.flac"), RECORDING).unwrap();
    let root = JournalRoot::open(journal.path()).unwrap();
    record_line(json!({
        "event_kind":"offload_archive_v2", "schema_version":2, "time":1, "day":"20260101",
        "stream":"_default", "segment":segment, "segment_dir":segment, "layout":"direct",
        "journal_id":root.identity().observation_id(), "manifest_id":format!("manifest-{segment}"),
        "repository_id":"a".repeat(64), "snapshot_id":"b".repeat(64),
        "files":[{
            "witness_id":format!("witness-{segment}"), "name":"audio.flac",
            "bytes":RECORDING.len(), "sha256":format!("{:x}", Sha256::digest(RECORDING)),
            "archive_path":"/synthetic/audio.flac",
            "processing":{"record":null, "has_analysis_row":true},
        }],
    }))
}

/// A record line saying `segment`'s recording was brought back.
fn brought_back(segment: &str) -> Vec<u8> {
    record_line(json!({
        "event_kind":"offload_restore_v2", "schema_version":2, "time":2, "day":"20260101",
        "stream":"_default", "segment":segment, "operation_id":format!("restore-{segment}"),
        "files":[{
            "witness_id":format!("witness-{segment}"), "name":"audio.flac",
            "disposition":"published",
        }],
    }))
}

const FIRST: &str = "010000_001";
const SECOND: &str = "020000_001";
const CUTS: [&str; 4] = ["first byte", "middle", "size", "newline"];

/// `line` up to its first byte, its middle, the end of the size it gives, or
/// its newline.
fn cut_at<'l>(line: &'l [u8], cut: &str) -> &'l [u8] {
    let size = format!("\"bytes\":{},", RECORDING.len()).into_bytes();
    let end = match cut {
        "first byte" => 1,
        "middle" => line.len() / 2,
        "size" => line
            .windows(size.len())
            .position(|at| at == size)
            .map_or(line.len() / 2, |at| at + size.len()),
        _ => line.len() - 1,
    };
    &line[..end]
}

/// Own storage with offload on, and a record that ends in `lines`.
fn offloading(lines: impl FnOnce(&OwnStorage) -> Vec<u8>) -> OwnStorage {
    let journal = OwnStorage::new(Storage::holding(2));
    let on = json!({"enabled":true, "budget_bytes":1, "floor_bytes":null});
    solstone_core_backup::set_offload(journal.path(), on.as_object().unwrap()).unwrap();
    let lines = lines(&journal);
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    fs::write(&ledger, lines).unwrap();
    // The second of the two snapshots is an upload of offload's.
    journal.storage.catalog.lock().unwrap()[1]["tags"] = json!(["solstone-archive"]);
    journal
}

/// Take `segment`'s recording off this disk, as an approved offload does.
fn removed_by_offload(journal: &OwnStorage, segment: &str) {
    let folder = journal.path().join("chronicle/20260101").join(segment);
    fs::remove_file(folder.join("audio.flac")).unwrap();
    let note = json!({
        "tract":"retention", "event":"original_deleted", "ts":1, "name":"audio.flac",
        "class":"offload_raw_release",
    });
    fs::write(folder.join("events.jsonl"), format!("{note}\n")).unwrap();
}

/// An append that stopped and a file that lost its end later look the same, so
/// it makes no difference what the line says. What the backup holds does.
#[test]
fn a_cut_line_leaves_it_to_the_owner_what_happens_to_an_upload_no_line_names() {
    for cut in CUTS {
        for (what, only_line, removed) in [
            ("a second recording", false, false),
            ("the only recording", true, false),
            ("a second recording, gone from disk", false, true),
            ("the only recording, gone from disk", true, true),
        ] {
            let case = format!("{what}, cut at its {cut}");
            let journal = offloading(|journal| {
                let earlier = archived(journal, FIRST);
                let line = archived(journal, SECOND);
                let earlier = if only_line { &[][..] } else { &earlier };
                [earlier, cut_at(&line, cut)].concat()
            });
            if removed {
                removed_by_offload(&journal, SECOND);
            }
            // A line that only lost its newline still names what it named.
            let reason = if removed && cut == "newline" {
                let id = "b".repeat(64);
                journal.storage.snapshots.lock().unwrap()[1] = id.clone();
                let mut catalog = journal.storage.catalog.lock().unwrap();
                catalog[1]["id"] = json!(id);
                catalog[1]["paths"] = json!([format!("{STORED_IN}/audio.flac")]);
                let node = json!({"name":"audio.flac", "type":"file", "content":["ab"]});
                let tree = json!({"nodes":[node]});
                journal.storage.trees.lock().unwrap().insert(id, tree);
                "backup_only_held"
            } else {
                "backup_unaccounted"
            };
            let settings = journal.settings();
            for _ in 0..2 {
                let outcome = journal.turn_off();
                assert_eq!(held_reason(&outcome), Some(reason), "{case}");
                journal.assert_kept(&outcome, reason, &settings);
                assert!(outcome.refused_before_effects(), "{case}");
                assert_eq!(journal.storage.snapshots.lock().unwrap().len(), 2, "{case}");
            }
        }
        let journal = offloading(|journal| {
            let earlier = archived(journal, FIRST);
            [&earlier[..], cut_at(&brought_back(FIRST), cut)].concat()
        });
        let outcome = journal.turn_off();
        assert_eq!(
            held_reason(&outcome),
            Some("backup_unaccounted"),
            "a restore, cut at its {cut}"
        );
    }
}

/// A backup that holds nothing of offload's holds no recording's only copy.
#[test]
fn a_cut_line_keeps_no_backup_on_that_holds_nothing_offload_put_there() {
    for cut in CUTS {
        let journal = offloading(|journal| cut_at(&archived(journal, FIRST), cut).to_vec());
        let mut catalog = journal.storage.catalog.lock().unwrap();
        catalog[1].as_object_mut().unwrap().remove("tags");
        drop(catalog);
        journal.assert_off(journal.turn_off());
    }
}

#[test]
fn a_damaged_line_in_the_record_keeps_a_backup_on() {
    let journal = OwnStorage::new(Storage::holding(2));
    let line = archived(&journal, "010000_001");
    let ledger = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
    fs::create_dir_all(ledger.parent().unwrap()).unwrap();
    let damaged = [&line[..40], b"\n", &line[..40]].concat();
    fs::write(&ledger, &damaged).unwrap();
    let settings = journal.settings();
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "offload_record_unavailable", &settings);
    assert!(journal.storage.asked().is_empty());
    assert_eq!(fs::read(&ledger).unwrap(), damaged);
}

#[test]
fn storage_another_computer_is_using_is_left_alone() {
    for (snapshots, command) in [(2, "forget"), (0, "prune")] {
        let journal = OwnStorage::new(Storage::holding(snapshots));
        let settings = journal.settings();
        journal.storage.fail(command, 11);
        let outcome = journal.turn_off();
        journal.assert_kept(&outcome, "locked", &settings);
        assert_eq!(outcome.remote().unwrap().delete_attempts(), 0, "{command}");
    }
}

#[test]
fn a_later_batch_that_fails_never_says_nothing_was_deleted() {
    for returncode in [1, 11] {
        let journal = OwnStorage::new(Storage::holding(600));
        let settings = journal.settings();
        let forgets = Mutex::new(0);
        journal.storage.step(move |call| {
            if call[0] != "forget" {
                return None;
            }
            let mut forgets = forgets.lock().unwrap();
            *forgets += 1;
            (*forgets == 2).then(|| answer(returncode, ""))
        });
        let outcome = journal.turn_off();
        journal.assert_kept(&outcome, "teardown_partial", &settings);
        assert_eq!(journal.storage.snapshots.lock().unwrap().len(), 600 - 256);
    }
}

#[test]
fn storage_that_cannot_be_reached_changes_nothing() {
    let journal = OwnStorage::new(Storage::holding(2));
    let settings = journal.settings();
    journal.storage.fail("list", 1);
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "storage_unreached", &settings);
    // Each more call could keep the owner waiting for minutes.
    assert_eq!(journal.storage.asked(), ["list"]);
    assert!(outcome.refused_before_effects());
    drop(outcome);
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    assert!(observe_obligations(&root).unwrap().entries().is_empty());
    journal.assert_free();
    journal.storage.works_again();
    journal.assert_off(journal.turn_off());
    assert!(observe_obligations(&root).unwrap().entries().is_empty());
}

#[test]
fn when_the_lock_cannot_be_taken_neither_side_guesses() {
    let journal = OwnStorage::new(Storage::holding(2));
    let lock = journal.path().join("health/backup-storage.lock");
    fs::create_dir_all(&lock).unwrap();
    let settings = journal.settings();
    let outcome = journal.turn_off();
    assert!(matches!(
        outcome.refusal(),
        Some(TeardownRunRefusal::BackupUseUnknown)
    ));
    assert_eq!(journal.settings(), settings);
    assert!(journal.storage.asked().is_empty());
    drop(outcome);
    let backup = run_backup(journal.path(), &services(&Never));
    assert_eq!(backup.status, "error");
    let recorded = solstone_core_backup::get_backup_config(journal.path()).unwrap();
    assert_eq!(recorded["last_backup"]["status"], "error");
}

#[test]
fn a_last_look_that_fails_is_not_a_backup_that_is_gone() {
    for what in ["snapshots", "packs"] {
        let journal = OwnStorage::new(Storage::holding(2));
        let settings = journal.settings();
        let pruned = Mutex::new(false);
        journal.storage.step(move |call| {
            let mut pruned = pruned.lock().unwrap();
            *pruned |= call[0] == "prune";
            (*pruned && lists(call, what)).then(|| answer(1, ""))
        });
        let outcome = journal.turn_off();
        journal.assert_kept(&outcome, "teardown_partial", &settings);
    }
}

/// Its sentence says only that it stopped, so the error is behind it. Support
/// gets that, and a folder there would name whose journal it is.
fn says_where_it_stopped(journal: &OwnStorage, outcome: &OwnedTeardownOutcome) {
    let cause = crate::teardown::cause(outcome).unwrap();
    assert!(!cause.code.is_empty());
    let said = cause.said.unwrap_or_default();
    assert!(!said.contains(journal.path().to_str().unwrap()), "{said}");
}

#[test]
fn a_prune_that_could_not_delete_the_data_is_not_believed() {
    let journal = OwnStorage::new(Storage::holding(2));
    let settings = journal.settings();
    // As restic ends when the storage refuses to delete its data files.
    journal.storage.fail("prune", 0);
    let outcome = journal.turn_off();
    assert!(*journal.storage.data.lock().unwrap());
    journal.assert_kept(&outcome, "teardown_partial", &settings);
    drop(outcome);
    journal.storage.works_again();
    journal.assert_off(journal.turn_off());
}

#[test]
fn a_turn_off_while_the_journal_is_busy_says_so_and_asks_storage_nothing() {
    let journal = OwnStorage::new(Storage::holding(2));
    let settings = journal.settings();
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    let busy = ActivityLease::try_acquire(root).unwrap();
    let outcome = journal.turn_off();
    journal.assert_kept(&outcome, "backup_busy", &settings);
    assert!(journal.storage.asked().is_empty());
    drop((outcome, busy));
    journal.assert_off(journal.turn_off());
}

#[test]
fn a_turn_off_stopped_between_the_delete_and_the_settings_says_it_stopped_partway() {
    let journal = OwnStorage::new(Storage::holding(2));
    let path = journal.path().to_owned();
    journal.storage.step(move |call| {
        if lists(call, "packs") {
            solstone_core_backup::set_backup_paused(&path, Some(NOW)).unwrap();
        }
        None
    });
    let outcome = journal.turn_off();
    assert_eq!(held_reason(&outcome), Some("teardown_partial"));
    says_where_it_stopped(&journal, &outcome);
    assert!(
        solstone_core_backup::get_destination(journal.path())
            .unwrap()
            .is_some()
    );
    assert_eq!(journal.deletions_recorded(), 0);
}

#[cfg(unix)]
#[test]
fn a_turn_off_stopped_after_the_settings_are_cleared_says_it_stopped_partway() {
    use std::os::unix::fs::PermissionsExt as _;
    let journal = OwnStorage::new(Storage::holding(2));
    let path = journal.path().to_owned();
    let locked = Arc::new(Mutex::new(None));
    let folder = locked.clone();
    journal.storage.step(move |call| {
        if lists(call, "packs") {
            let root = Arc::new(JournalRoot::open(&path).unwrap());
            let markers = observe_obligations(&root).unwrap();
            let (NativeObligation::Stage { relative, .. }
            | NativeObligation::Intent { relative, .. }) = &markers.entries()[0];
            let place = path.join(relative).parent().unwrap().to_owned();
            // The marker can't be taken away once the settings are gone.
            fs::set_permissions(&place, fs::Permissions::from_mode(0o500)).unwrap();
            *folder.lock().unwrap() = Some(place);
        }
        None
    });
    let outcome = journal.turn_off();
    let place = locked.lock().unwrap().take().unwrap();
    fs::set_permissions(&place, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(
        solstone_core_backup::get_destination(journal.path())
            .unwrap()
            .is_none(),
        "{:?}",
        outcome.phase()
    );
    assert!(matches!(outcome, OwnedTeardownOutcome::Held(_)));
    assert_eq!(held_reason(&outcome), Some("teardown_partial"));
    says_where_it_stopped(&journal, &outcome);
    assert_eq!(journal.deletions_recorded(), 0);
}
