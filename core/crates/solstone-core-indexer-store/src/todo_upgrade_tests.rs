// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An index from an older build is upgraded once, without anyone walking the
//! journal to ask whether to, and without losing the rows of missing days.

#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use super::*;
use crate::db::open_index;
use crate::scan::scan_journal;
use solstone_core_indexer::walk_hook::{self, Walk};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const LIMITS: ScanLimits = ScanLimits {
    turns_min: 4,
    turn: Duration::from_secs(60),
    run: Duration::from_secs(3_600),
    min_turn_files: 2,
    check_every_files: 2,
};
const DAYS: i64 = 8;
const PEOPLE: usize = 8;
/// Two files a day, each with one row, and two of its activity.
const DAY_ROWS: [i64; 3] = [2 * DAYS; 3];
const AUDIO: &str = "20260108/desktop/130000_300/audio.jsonl";

/// A journal with a note and an activity on each of eight days, and a note on
/// each of eight people, whose index an older build left: it gave the notes on
/// people no day, and the activities are to be read again.
struct Journal {
    root: PathBuf,
    walks: Arc<AtomicUsize>,
    unreadable: Arc<AtomicBool>,
    /// How many days leave once a walk has found a file on every day.
    leaving: Arc<AtomicUsize>,
    _walked: walk_hook::Installed,
}

impl Journal {
    fn new() -> Self {
        let root = crate::test_support::reserve_temp_path("index-upgrade");
        let walks = Arc::new(AtomicUsize::new(0));
        let unreadable = Arc::new(AtomicBool::new(false));
        let leaving = Arc::new(AtomicUsize::new(0));
        let hook = {
            let (walks, unreadable) = (Arc::clone(&walks), Arc::clone(&unreadable));
            let (leaving, root) = (Arc::clone(&leaving), root.clone());
            move |walk| {
                match walk {
                    Walk::Started => {
                        walks.fetch_add(1, Ordering::SeqCst);
                    }
                    Walk::Found(files) if files >= DAYS as usize => {
                        unmount(&root, leaving.load(Ordering::SeqCst) as i64);
                    }
                    Walk::Found(_) => {}
                }
                if unreadable.load(Ordering::SeqCst) {
                    return Err(io::ErrorKind::PermissionDenied.into());
                }
                Ok(())
            }
        };
        let journal = Self {
            _walked: walk_hook::install(&root, hook),
            root,
            walks,
            unreadable,
            leaving,
        };
        journal.save("config/journal.json", r#"{"identity":{"timezone":"UTC"}}"#);
        for day in 0..DAYS {
            journal.save(
                &format!(
                    "chronicle/{}/desktop/120000_300/talents/activity.md",
                    20260101 + day
                ),
                &format!("kestrel note {day}"),
            );
            journal.save(
                &format!("chronicle/{}/desktop/120000_300/audio.jsonl", 20260101 + day),
                "{\"raw\":\"audio.flac\"}\n{\"start\":\"12:01:14\",\"speaker\":1,\"text\":\"a verse\"}\n",
            );
            let activities = format!("facets/work/activities/{}", 20260101 + day);
            journal.save(
                &format!("{activities}.jsonl"),
                "{\"id\":\"a\",\"title\":\"kestrel watch\",\"created_at\":1767268800000,\
                 \"stream\":\"desktop\",\"segments\":[\"120000_300\"]}\n",
            );
            journal.save(&format!("{activities}/a/story.md"), "a kestrel came by");
        }
        for person in 0..PEOPLE {
            journal.save(
                &format!("facets/work/entities/person{person}/observations.jsonl"),
                "{\"content\":\"Likes tea\",\"source_day\":\"20260401\"}\n",
            );
        }
        journal
    }

    fn from_an_older_build() -> Self {
        let journal = Self::new();
        scan_journal(journal.path(), true).unwrap();
        journal.age();
        journal
    }

    fn path(&self) -> &Path {
        &self.root
    }

    fn save(&self, rel: &str, text: &str) {
        let path = rel
            .split('/')
            .fold(self.root.clone(), |path, part| path.join(part));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn age(&self) {
        self.sql(
            "UPDATE chunks SET day='' WHERE path GLOB 'facets/*/observations.jsonl';
             UPDATE chunk_sources SET day='' WHERE path GLOB 'facets/*/observations.jsonl';
             UPDATE files SET mtime=-1 WHERE path GLOB 'facets/*/activities/*';
             DELETE FROM index_meta WHERE key='note_days';",
        );
    }

    fn sql(&self, statements: &str) {
        open_index(self.path())
            .unwrap()
            .execute_batch(statements)
            .unwrap();
    }

    fn count(&self, query: &str) -> i64 {
        open_index(self.path())
            .unwrap()
            .query_row(query, [], |row| row.get(0))
            .unwrap()
    }

    /// How many of the notes on people have their day.
    fn upgraded(&self) -> i64 {
        self.count(
            "SELECT count(*) FROM chunks \
             WHERE path GLOB 'facets/*/observations.jsonl' AND day='20260401'",
        )
    }

    /// The rows of the eight days, in search and in the list of files, and those
    /// of what was done on them.
    fn day_rows(&self) -> [i64; 3] {
        [
            "SELECT count(*) FROM chunks WHERE path GLOB '2026*'",
            "SELECT count(*) FROM files WHERE path GLOB '2026*'",
            "SELECT count(DISTINCT path) FROM chunks WHERE path GLOB 'facets/*/activities/*'",
        ]
        .map(|query| self.count(query))
    }

    /// How many files are to be read again.
    fn waiting(&self) -> i64 {
        self.count("SELECT count(*) FROM files WHERE mtime=-1")
    }

    fn walks(&self) -> usize {
        self.walks.load(Ordering::SeqCst)
    }

    /// The disk with the first `days` days on it goes away.
    fn unmount(&self, days: i64) {
        unmount(&self.root, days);
    }

    fn mount(&self) {
        let away = self.path().join("away");
        fs::create_dir_all(self.path().join("chronicle")).unwrap();
        for entry in fs::read_dir(&away).unwrap() {
            let entry = entry.unwrap();
            fs::rename(
                entry.path(),
                self.path().join("chronicle").join(entry.file_name()),
            )
            .unwrap();
        }
    }

    /// The full pass on the list, whichever kind it is.
    fn pass(&self) -> Option<(PathBuf, Entry)> {
        entry_paths(&root(self.path()))
            .unwrap()
            .into_iter()
            .find_map(|path| {
                let entry = read_entry(&path, false).unwrap()?;
                entry.is_full_pass().then_some((path, entry))
            })
    }

    fn set_pass(&self, change: impl Fn(&mut Entry)) {
        let (path, mut entry) = self.pass().unwrap();
        change(&mut entry);
        rewrite(&path, &entry).unwrap();
    }

    /// What the supervisor does every 30 seconds, and the task it starts.
    fn supervise(&self) {
        let _ = queue_build_if_absent(self.path());
        let _ = queue_upgrade_if_needed(self.path());
        if has_due(self.path(), now_ms()).unwrap() {
            drain(self.path(), DrainOptions::default()).unwrap();
        }
    }
}

impl Drop for Journal {
    fn drop(&mut self) {
        TEST_SCAN_LIMITS.set(None);
        TEST_AFTER_TURN.with_borrow_mut(|hook| *hook = None);
        fs::remove_dir_all(&self.root).unwrap();
    }
}

fn unmount(root: &Path, days: i64) {
    let away = root.join("away");
    fs::create_dir_all(&away).unwrap();
    for day in 0..days {
        let name = (20260101 + day).to_string();
        let from = root.join("chronicle").join(&name);
        if from.exists() {
            fs::rename(from, away.join(name)).unwrap();
        }
    }
}

#[test]
fn asking_whether_to_upgrade_never_walks_the_journal() {
    let journal = Journal::from_an_older_build();
    let before = journal.walks();
    assert!(queue_upgrade_if_needed(journal.path()).unwrap());
    assert!(!queue_upgrade_if_needed(journal.path()).unwrap());
    assert_eq!(journal.walks(), before);
}

#[test]
fn a_current_index_is_left_alone() {
    let journal = Journal::new();
    scan_journal(journal.path(), true).unwrap();
    let before = journal.walks();
    for _ in 0..3 {
        assert!(!queue_build_if_absent(journal.path()).unwrap());
        assert!(!queue_upgrade_if_needed(journal.path()).unwrap());
        assert!(!has_due(journal.path(), now_ms()).unwrap());
    }
    assert_eq!(journal.walks(), before);
}

#[test]
fn an_older_index_is_upgraded_once() {
    // In one go, and in turns.
    for turns in [false, true] {
        let journal = Journal::from_an_older_build();
        TEST_SCAN_LIMITS.set(turns.then_some(LIMITS));
        assert_eq!(journal.upgraded(), 0);
        journal.supervise();
        assert_eq!(journal.upgraded(), PEOPLE as i64);
        assert_eq!(journal.day_rows(), DAY_ROWS);
        let walks = journal.walks();
        for _ in 0..3 {
            journal.supervise();
        }
        assert_eq!(journal.walks(), walks, "turns: {turns}");
        assert!(journal.pass().is_none());
    }
}

#[test]
fn an_upgrade_that_is_stopped_is_finished_by_the_next_drain() {
    let journal = Journal::from_an_older_build();
    TEST_SCAN_LIMITS.set(Some(LIMITS));
    queue_upgrade_if_needed(journal.path()).unwrap();
    // The drain is told to stop once the first turn has indexed something.
    let stop = Rc::new(Cell::new(false));
    let stopping = Rc::clone(&stop);
    TEST_AFTER_TURN.with_borrow_mut(|hook| *hook = Some(Box::new(move || stopping.set(true))));
    let report = drain_with_checkpoint(journal.path(), DrainOptions::default(), &|| {
        if stop.get() {
            return Err("stopping".to_owned());
        }
        Ok(())
    })
    .unwrap();
    assert!(report.timed_out);
    assert_eq!(journal.pass().unwrap().1.attempts, 0);
    TEST_AFTER_TURN.with_borrow_mut(|hook| *hook = None);

    journal.supervise();
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    assert_eq!(journal.day_rows(), DAY_ROWS);
    assert!(journal.pass().is_none());
}

/// When the disk goes away, relative to an upgrade that was queued while every
/// day was there.
#[derive(Clone, Copy, Debug)]
enum Unmounted {
    BeforeQueueing,
    BeforeTheDrain,
    /// The pass has died twice, so this drain doesn't plan any turns.
    AfterTwoCrashes,
    /// The pass's own: every day has a file on the listing by then, but not all
    /// it had.
    DuringTheWalk,
    BetweenTurns,
}

#[test]
fn an_upgrade_never_removes_the_rows_of_missing_days() {
    for when in [
        Unmounted::BeforeQueueing,
        Unmounted::BeforeTheDrain,
        Unmounted::AfterTwoCrashes,
        Unmounted::DuringTheWalk,
        Unmounted::BetweenTurns,
    ] {
        // All of them, and as few as a light scan would keep.
        for days in [DAYS, DAYS / 4] {
            let case = format!("{when:?}, {days} days");
            let journal = Journal::from_an_older_build();
            TEST_SCAN_LIMITS.set(Some(ScanLimits {
                turn: Duration::ZERO,
                ..LIMITS
            }));
            if matches!(when, Unmounted::BeforeQueueing) {
                journal.unmount(days);
            }
            queue_upgrade_if_needed(journal.path()).unwrap();
            match when {
                Unmounted::BeforeQueueing => {}
                Unmounted::BeforeTheDrain => journal.unmount(days),
                Unmounted::AfterTwoCrashes => {
                    journal.unmount(days);
                    journal.set_pass(|entry| entry.attempts = 2);
                }
                Unmounted::DuringTheWalk => {
                    journal.leaving.store(days as usize, Ordering::SeqCst);
                    journal.set_pass(|entry| entry.attempts = 2);
                }
                Unmounted::BetweenTurns => {
                    let root = journal.path().to_path_buf();
                    TEST_AFTER_TURN.with_borrow_mut(|hook| {
                        *hook = Some(Box::new(move || unmount(&root, days)));
                    });
                }
            }
            for _ in 0..3 {
                journal.supervise();
            }
            assert_eq!(journal.day_rows(), DAY_ROWS, "{case}");
            assert!(journal.pass().is_none(), "{case}");
            assert!(!has_due(journal.path(), now_ms()).unwrap(), "{case}");

            // An hour later the days are back, and what was left is done.
            TEST_AFTER_TURN.with_borrow_mut(|hook| *hook = None);
            journal.leaving.store(0, Ordering::SeqCst);
            journal.mount();
            journal.sql("UPDATE index_meta SET value='1' WHERE key='upgrade_not_before'");
            journal.supervise();
            assert_eq!(journal.upgraded(), PEOPLE as i64, "{case}");
            assert_eq!(journal.day_rows(), DAY_ROWS, "{case}");
            assert_eq!(journal.waiting(), 0, "{case}");
            let walks = journal.walks();
            journal.supervise();
            assert_eq!(journal.walks(), walks, "{case}");
        }
    }
}

#[test]
fn a_pass_an_older_build_queued_keeps_the_rows_of_missing_days() {
    let journal = Journal::from_an_older_build();
    enqueue_token(journal.path(), Token::ScanFull).unwrap();
    // From before this build first wrote the index.
    journal.set_pass(|entry| entry.enqueued_ms = 1);
    journal.unmount(DAYS);
    for attempts in [0, 2] {
        if attempts > 0 {
            enqueue_token(journal.path(), Token::ScanFull).unwrap();
            journal.set_pass(|entry| (entry.enqueued_ms, entry.attempts) = (1, attempts));
        }
        drain(journal.path(), DrainOptions::default()).unwrap();
        assert_eq!(journal.day_rows(), DAY_ROWS);
        assert!(journal.pass().is_none());
    }
}

#[test]
fn a_light_scan_leaves_what_a_pass_was_put_off_for_to_that_pass() {
    let journal = Journal::from_an_older_build();
    TEST_SCAN_LIMITS.set(Some(LIMITS));
    journal.unmount(DAYS);
    journal.supervise();
    // The upgrade is marked as far as it can be, and its days come back.
    journal.sql("INSERT OR REPLACE INTO index_meta(key, value) VALUES ('note_days', '1')");
    journal.mount();
    assert!(
        scan_journal(journal.path(), false)
            .unwrap()
            .deferred_to_full
    );
    drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(journal.waiting(), 0);
    assert_eq!(journal.day_rows(), DAY_ROWS);
}

/// Agent memory on the third day.
fn save_memory(journal: &Journal) {
    use solstone_core_format::agent_memory::{
        Coordinate, OperationRecord, SourceKey, digest, ready_document,
    };
    let source = SourceKey::from_verified_id("upgrade-test-owner");
    let coordinate = Coordinate {
        day: "20260103".into(),
        stream: format!("agent-memory-{}", source.component()),
        segment: "140000_300".into(),
    };
    let text = "a kestrel remembered";
    let record: OperationRecord = serde_json::from_value(serde_json::json!({
        "operation_id": "operation-1",
        "digest": digest(text.as_bytes()),
        "byte_count": text.len(),
        "created_at": "2026-01-03T14:00:00Z",
        "origin_kind": "agent_memory",
        "creation_label": "connection label",
        "coordinate": coordinate,
        "phase": "chained",
        "chain": {"prev_day": null, "prev_segment": null, "seq": 1}
    }))
    .unwrap();
    let ready = ready_document(&record, &source).unwrap();
    let stream = serde_json::json!({
        "stream": &coordinate.stream, "prev_day": null, "prev_segment": null, "seq": 1
    });
    for (name, text) in [
        ("note.txt", text.to_owned()),
        ("origin.json", serde_json::to_string(&ready.origin).unwrap()),
        ("ready.json", serde_json::to_string(&ready).unwrap()),
        ("stream.json", stream.to_string()),
    ] {
        journal.save(
            &format!("chronicle/20260103/{}/140000_300/{name}", coordinate.stream),
            &text,
        );
    }
}

#[test]
fn days_that_go_missing_during_the_last_pass_keep_their_rows_and_connections() {
    for days in [DAYS, 3] {
        let journal = Journal::new();
        save_memory(&journal);
        for day in 0..DAYS {
            journal.save(
                &format!(
                    "chronicle/{}/desktop/120000_300/talents/documents.json",
                    20260101 + day
                ),
                r#"{"parties":[{"name":"Ada Stone"},{"name":"Sam Rivera"}]}"#,
            );
        }
        assert_eq!(scan_journal(journal.path(), true).unwrap().failed, 0);
        journal.age();
        let rows = || {
            [
                "SELECT count(*) FROM files WHERE path GLOB '2026*'",
                "SELECT count(*) FROM chunks WHERE path GLOB '2026*'",
                "SELECT count(*) FROM edge_files WHERE path GLOB '2026*'",
                "SELECT count(*) FROM memory_originals",
                "SELECT count(*) FROM chunks WHERE path GLOB 'facets/*/activities/*'",
            ]
            .map(|query| journal.count(query))
        };
        let before = rows();
        assert!(before[2] >= DAYS && before[3] == 1, "{before:?}");
        queue_upgrade_if_needed(journal.path()).unwrap();
        // Straight to the pass, whose first stop after its own listing is when
        // the disk leaves.
        journal.set_pass(|entry| entry.attempts = 2);
        let walks = journal.walks();
        let report = drain_with_checkpoint(journal.path(), DrainOptions::default(), &|| {
            if journal.walks() > walks {
                journal.unmount(days);
            }
            Ok(())
        })
        .unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
        assert_eq!(journal.walks(), walks + 1);
        assert_eq!(rows(), before, "{days} days");
    }
}

#[test]
fn an_upgrade_waits_an_hour_for_missing_days_and_runs_once_they_are_back() {
    let journal = Journal::from_an_older_build();
    journal.unmount(DAYS);
    journal.supervise();
    let walks = journal.walks();
    for _ in 0..3 {
        journal.supervise();
    }
    assert_eq!(journal.walks(), walks);
    assert_eq!(journal.upgraded(), 0);

    // The hour is over.
    journal.mount();
    journal.sql("UPDATE index_meta SET value='1' WHERE key='upgrade_not_before'");
    journal.supervise();
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    assert_eq!(journal.day_rows(), DAY_ROWS);

    // One set further ahead than an upgrade ever waits means a clock moved.
    let conn = open_index(journal.path()).unwrap();
    let now = i64::try_from(now_ms()).unwrap();
    crate::generation::note_upgrade_waits(&conn, now).unwrap();
    assert!(!crate::generation::upgrade_due(&conn, now));
    assert!(crate::generation::upgrade_due(&conn, now - 1));
}

#[test]
fn a_light_scan_isnt_left_to_an_upgrade_that_cant_run() {
    let journal = Journal::from_an_older_build();
    TEST_SCAN_LIMITS.set(Some(LIMITS));
    queue_upgrade_if_needed(journal.path()).unwrap();
    // While the pass can run, a large difference is left to it.
    assert!(
        scan_journal(journal.path(), false)
            .unwrap()
            .deferred_to_full
    );
    journal.unmount(DAYS);
    let report = scan_journal(journal.path(), false).unwrap();
    assert!(!report.deferred_to_full);
    assert!(report.retained_prune_guarded);
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    assert_eq!(journal.day_rows(), DAY_ROWS);
}

#[test]
fn clearing_removed_days_is_never_taken_for_an_upgrade() {
    let journal = Journal::from_an_older_build();
    // An older build's pass is on the list, and the index was first written by
    // this one after the owner asked.
    enqueue_token(journal.path(), Token::ScanFull).unwrap();
    journal.set_pass(|entry| entry.enqueued_ms = 1);
    enqueue_clear_removed(journal.path()).unwrap();
    journal.sql("UPDATE index_meta SET value='9999999999999' WHERE key='asked_passes_since'");
    journal.unmount(DAYS);
    drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(journal.day_rows()[..2], [0, 0]);
}

#[test]
fn what_the_owner_hid_on_a_missing_day_leaves_search() {
    let journal = Journal::new();
    let save = |hidden: bool| {
        let record = |id: &str, hidden: bool| {
            format!(
                "{{\"id\":\"{id}\",\"title\":\"kestrel watch\",\"created_at\":1767268800000,\
                 \"hidden\":{hidden},\"stream\":\"desktop\",\"segments\":[\"120000_300\"]}}\n"
            )
        };
        journal.save(
            "facets/work/activities/20260101.jsonl",
            &(record("a", hidden) + &record("b", false)),
        );
    };
    save(false);
    journal.save(
        "facets/work/activities/20260101/b/story.md",
        "a second kestrel",
    );
    scan_journal(journal.path(), true).unwrap();
    assert_eq!(journal.day_rows()[2], DAY_ROWS[2] + 1);
    journal.unmount(DAYS);
    save(true);
    journal.sql("UPDATE files SET mtime=-1 WHERE path GLOB 'facets/*/activities/*'");
    scan_journal(journal.path(), false).unwrap();
    assert_eq!(
        journal.count("SELECT count(*) FROM chunks WHERE path GLOB 'facets/*/20260101/a/*'"),
        0
    );
    // The other activity stays, with its story and its own entry in the day's list.
    assert_eq!(
        journal.count(
            "SELECT count(*) FROM chunks WHERE path='facets/work/activities/20260101.jsonl'"
        ),
        1
    );
    assert_eq!(journal.day_rows()[2], DAY_ROWS[2]);
}

#[test]
fn a_light_scan_that_keeps_missing_days_keeps_what_was_done_on_them() {
    let journal = Journal::from_an_older_build();
    journal.unmount(DAYS);
    assert!(
        scan_journal(journal.path(), false)
            .unwrap()
            .retained_prune_guarded
    );
    assert_eq!(journal.day_rows(), DAY_ROWS);
    journal.mount();
    scan_journal(journal.path(), false).unwrap();
    assert_eq!(journal.day_rows(), DAY_ROWS);
    assert_eq!(journal.waiting(), 0);
}

#[test]
fn a_pass_a_light_scan_queues_keeps_the_rows_of_days_that_go_missing_after() {
    let journal = Journal::from_an_older_build();
    TEST_SCAN_LIMITS.set(Some(LIMITS));
    assert!(
        scan_journal(journal.path(), false)
            .unwrap()
            .deferred_to_full
    );
    assert!(journal.pass().is_some());
    journal.unmount(DAYS);
    drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(journal.day_rows(), DAY_ROWS);
}

#[test]
fn a_pass_that_was_asked_for_still_removes_missing_days_and_stands_in_for_an_upgrade() {
    let journal = Journal::from_an_older_build();
    queue_upgrade_if_needed(journal.path()).unwrap();
    journal.unmount(DAYS);
    enqueue_clear_removed(journal.path()).unwrap();
    let walks = journal.walks();
    drain(journal.path(), DrainOptions::default()).unwrap();
    assert_eq!(journal.day_rows()[..2], [0, 0]);
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    assert!(journal.pass().is_none());
    // One plan and one pass: the upgrade's own never ran.
    assert_eq!(journal.walks(), walks + 2);
}

#[test]
fn a_walk_that_fails_is_spaced_out_and_holds_up_no_other_check() {
    let journal = Journal::from_an_older_build();
    journal.unreadable.store(true, Ordering::SeqCst);
    // An edge upgrade is due as well.
    journal.sql(
        "INSERT OR IGNORE INTO edge_files(path, mtime) VALUES ('edges:extractor', 3);
         DELETE FROM edge_files WHERE path='edges:activity-ids';",
    );
    let mut waits = Vec::new();
    for _ in 0..3 {
        let walks = journal.walks();
        let before = now_ms();
        journal.supervise();
        let tried = journal.walks();
        assert!(tried > walks);
        // Not at once.
        for _ in 0..3 {
            journal.supervise();
        }
        assert_eq!(journal.walks(), tried);
        let pass = journal.pass().unwrap().1;
        waits.push((pass.attempts, (pass.not_before_ms - before) / 60_000));
        // Its wait is over.
        journal.set_pass(|entry| entry.not_before_ms = 0);
    }
    assert_eq!(waits, [(1, 2), (2, 2), (3, 60)]);
    assert_eq!(inspect(journal.path()).unwrap().failed_tokens, 1);
    journal.set_pass(|entry| entry.not_before_ms = u64::MAX);
    journal.supervise();
    let marked = "SELECT count(*) FROM edge_files WHERE path='edges:activity-ids'";
    assert_eq!(journal.count(marked), 1);
    assert_eq!(journal.day_rows(), DAY_ROWS);

    journal.unreadable.store(false, Ordering::SeqCst);
    journal.set_pass(|entry| entry.not_before_ms = 0);
    journal.supervise();
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    assert!(journal.pass().is_none());
}

#[test]
fn a_missing_index_over_a_journal_that_cant_be_walked_is_asked_for_once() {
    let journal = Journal::new();
    journal.unreadable.store(true, Ordering::SeqCst);
    assert!(queue_build_if_absent(journal.path()).unwrap());
    let walks = journal.walks();
    for _ in 0..3 {
        assert!(!queue_build_if_absent(journal.path()).unwrap());
    }
    assert_eq!(journal.walks(), walks);
    journal.unreadable.store(false, Ordering::SeqCst);
    journal.supervise();
    assert_eq!(journal.day_rows(), DAY_ROWS);
}

#[test]
fn an_upgrade_that_leaves_a_file_it_cant_read_isnt_started_over() {
    let journal = Journal::from_an_older_build();
    // Not UTF-8, so indexing this transcript fails every time.
    let audio = AUDIO
        .split('/')
        .fold(journal.path().join("chronicle"), |path, part| {
            path.join(part)
        });
    fs::create_dir_all(audio.parent().unwrap()).unwrap();
    fs::write(&audio, [0xff, 0xfe, 0xfd]).unwrap();
    journal.sql("DELETE FROM index_meta WHERE key='speech_transcripts_indexed'");
    journal.supervise();
    assert_eq!(journal.upgraded(), PEOPLE as i64);
    let walks = journal.walks();
    for _ in 0..3 {
        journal.supervise();
    }
    assert_eq!(journal.walks(), walks);

    // The daily check reads it when it can, and the upgrade is complete.
    fs::write(
        &audio,
        "{\"raw\":\"audio.flac\"}\n{\"start\":\"13:01:14\",\"speaker\":1,\"text\":\"a verse\"}\n",
    )
    .unwrap();
    assert_eq!(scan_journal(journal.path(), false).unwrap().failed, 0);
    let conn = open_index(journal.path()).unwrap();
    assert!(!crate::generation::upgrade_wanted(&conn));
}
