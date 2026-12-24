// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A restore that meets another restic's lock. The real-restic cases are in
//! `native`.

use super::*;

/// The step of a restore a command belongs to.
pub(super) fn step(argv: &[String]) -> &str {
    let has = |flag: &str| argv.iter().any(|arg| arg == flag);
    match argv[0].as_str() {
        "restore" if has("--delete") => "sweep",
        "restore" if has("--dry-run") => "fits",
        command => command,
    }
}

type Answer = fn() -> io::Result<ToolOutput>;

/// restic with another restic's lock in the way of one step. It refuses that
/// step `refusals` times, or fails it once `stop_at` tries have been made.
struct Locked {
    restic: SetupRestic,
    search_cleared_lock: bool,
    catalog: String,
    blocked: &'static str,
    refusals: usize,
    /// Refuse a command that takes no lock of its own too.
    even_without_a_lock: bool,
    stop_at: Option<usize>,
    unlock: Answer,
    check: ToolOutput,
    tries: Cell<usize>,
    calls: RefCell<Vec<Vec<String>>>,
}

const FOR_GOOD: usize = usize::MAX;

impl Locked {
    fn new(journal: &Path, blocked: &'static str, refusals: usize) -> Self {
        Self {
            restic: SetupRestic {
                recovery_key: solstone_core_backup::generate_recovery_key().unwrap(),
                journal: journal.to_owned(),
                stop_restore: false,
                recorded_during_restore: Cell::new(None),
            },
            search_cleared_lock: false,
            catalog: catalog_after(true),
            blocked,
            refusals,
            even_without_a_lock: false,
            stop_at: None,
            unlock: REMOVED,
            check: output(0, ""),
            tries: Cell::new(0),
            calls: RefCell::new(vec![]),
        }
    }

    /// What was asked from the refused step's first try to its last, with the
    /// backup's names left out: `unlock`, or the step's name and its wait.
    fn around_the_lock(&self) -> Vec<String> {
        let calls = self.calls.borrow();
        let blocked = |argv: &Vec<String>| {
            step(argv) == self.blocked && !argv.iter().any(|arg| arg == "--no-lock")
        };
        let first = calls.iter().position(blocked).unwrap();
        let last = calls.iter().rposition(blocked).unwrap();
        calls[first..=last]
            .iter()
            .map(|argv| {
                let wait = argv
                    .windows(2)
                    .find(|pair| pair[0] == "--retry-lock")
                    .map(|pair| format!(" {}", pair[1]));
                format!("{}{}", step(argv), wait.unwrap_or_default())
            })
            .collect()
    }

    fn asked(&self, wanted: &str) -> bool {
        self.calls
            .borrow()
            .iter()
            .any(|argv| argv.iter().any(|arg| arg == wanted))
    }
}

impl ToolRunner for Locked {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        let argv: Vec<String> = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        self.calls.borrow_mut().push(argv.clone());
        if argv[0] == "unlock" {
            return (self.unlock)();
        }
        // Without a lock of its own, a command is in nobody's way.
        let takes_one = !argv.iter().any(|arg| arg == "--no-lock");
        if step(&argv) == self.blocked && (takes_one || self.even_without_a_lock) {
            self.tries.set(self.tries.get() + 1);
            if self.stop_at.is_some_and(|stop| self.tries.get() >= stop) {
                return Err(io::Error::from(io::ErrorKind::Interrupted));
            }
            if self.tries.get() <= self.refusals {
                return Ok(output(RESTIC_LOCKED, ""));
            }
        }
        match argv[0].as_str() {
            "snapshots" => return Ok(output(0, &self.catalog)),
            "check" => return Ok(self.check.clone()),
            _ => {}
        }
        self.restic.run(request)
    }
}

fn binding() -> HostedBinding {
    HostedBinding {
        account_id: "account".into(),
        instance_id: "journal".into(),
        bucket: "bucket".into(),
        prefix: "prefix/".into(),
        broker_endpoint: "https://example.org".into(),
        broker_token: "test".into(),
    }
}

/// Restores the older of two backups, on the owner's own storage or with a
/// hosted read-only grant that is approved after the copy.
fn restore(journal: &Path, runner: &Locked, hosted: bool) -> RestoreOutcome {
    restore_sweep::mark_init_restore(journal).unwrap();
    let root = Arc::new(solstone_core_journal_io::JournalRoot::open(journal).unwrap());
    let services = services(runner, &TestClock, &Maintenance);
    let selection = MobileSelection {
        snapshot_id: SNAPSHOT_ID.to_owned(),
        subtree: "/journal".to_owned(),
    };
    let key = &runner.restic.recovery_key;
    if !hosted {
        return restore_mobile_journal(
            root,
            &services,
            &Recorder::new(),
            destination(),
            key,
            MobileRestoreIdentity::Byo,
            selection,
            runner.search_cleared_lock,
            &mut || Ok(()),
        );
    }
    let to = binding();
    restore_hosted_with_confirmation(
        root,
        &services,
        &Recorder::new(),
        destination(),
        key,
        MobileRestoreIdentity::Hosted {
            account_id: to.account_id,
            instance_id: to.instance_id,
            bucket: to.bucket,
            prefix: to.prefix,
        },
        Some(selection),
        &mut || Ok(()),
        &|_| Ok(()),
        &|_| Ok((binding(), destination())),
    )
}

fn attempt(blocked: &'static str, refusals: usize, hosted: bool) -> (Locked, RestoreOutcome) {
    let journal = tempfile::tempdir().unwrap();
    let runner = Locked::new(journal.path(), blocked, refusals);
    let outcome = restore(journal.path(), &runner, hosted);
    (runner, outcome)
}

/// Rounds of an `unlock` and a try that waits a minute, then one that doesn't.
fn waited(step: &str, minutes: usize) -> Vec<String> {
    let mut calls = vec![step.to_owned()];
    for _ in 0..minutes {
        calls.extend(["unlock".to_owned(), format!("{step} 60s")]);
    }
    calls.extend(["unlock".to_owned(), step.to_owned()]);
    calls
}

#[test]
fn the_list_gets_past_an_abandoned_lock_and_never_waits_for_one_in_use() {
    let journal = tempfile::tempdir().unwrap();
    let cleared = Cell::new(false);
    let list = |refusals, read_only| {
        let mut runner = Locked::new(journal.path(), "snapshots", refusals);
        runner.catalog = catalog();
        cleared.set(false);
        let listed = list_journal_backups(
            &services(&runner, &TestClock, &Maintenance),
            &destination(),
            &runner.restic.recovery_key,
            read_only,
            &cleared,
        );
        (listed.map(|backups| backups.len()), runner)
    };
    let (listed, runner) = list(1, false);
    assert_eq!(listed, Ok(1));
    assert!(cleared.get(), "the restore that follows is told");
    assert_eq!(runner.around_the_lock(), waited("snapshots", 0));
    let (listed, runner) = list(FOR_GOOD, false);
    assert_eq!(listed.map_err(|stop| stop.reason), Err("locked"));
    assert_eq!(runner.around_the_lock(), waited("snapshots", 0));
    let (listed, runner) = list(0, false);
    assert_eq!(listed, Ok(1));
    assert_eq!(runner.around_the_lock(), ["snapshots"]);
    assert!(!cleared.get());
    let (listed, runner) = list(FOR_GOOD, true);
    assert_eq!(listed, Ok(1));
    assert_eq!(runner.calls.borrow().len(), 1);
}

/// A read-only grant can't remove a lock, whatever restic answers.
#[test]
fn a_read_only_restore_never_unlocks_or_waits() {
    let journal = tempfile::tempdir().unwrap();
    let refused = |journal: &Path, blocked| Locked {
        even_without_a_lock: true,
        ..Locked::new(journal, blocked, FOR_GOOD)
    };
    let runner = refused(journal.path(), "snapshots");
    let listed = list_journal_backups(
        &services(&runner, &TestClock, &Maintenance),
        &destination(),
        &runner.restic.recovery_key,
        true,
        &Cell::new(false),
    );
    assert_eq!(
        listed.map(|_| ()).map_err(|stop| stop.reason),
        Err("locked")
    );
    assert_eq!(runner.calls.borrow().len(), 1);

    for (blocked, reason) in [
        ("snapshots", "locked"),
        ("dump", "locked"),
        ("restore", "locked"),
        ("check", RESTORE_REASON_INTEGRITY_UNVERIFIED),
    ] {
        let journal = tempfile::tempdir().unwrap();
        let runner = refused(journal.path(), blocked);
        let outcome = restore(journal.path(), &runner, true);
        assert_eq!(outcome.reason_code.as_deref(), Some(reason), "{blocked}");
        assert_eq!(runner.tries.get(), 1, "{blocked}");
        assert!(!runner.asked("unlock"), "{blocked}");
        assert!(!runner.asked("--retry-lock"), "{blocked}");
    }
}

#[test]
fn a_restore_nobody_is_in_the_way_of_neither_unlocks_nor_waits() {
    for hosted in [false, true] {
        let (runner, outcome) = attempt("none", 0, hosted);
        assert_eq!(outcome.status, "ok", "{outcome:?}");
        assert!(!runner.asked("unlock"), "hosted={hosted}");
        assert!(!runner.asked("--retry-lock"), "hosted={hosted}");
        assert!(runner.asked("tag"), "hosted={hosted}");
        assert!(!runner.asked("--remove-all"));
    }
}

#[test]
fn before_the_copy_an_abandoned_lock_is_cleared_and_one_in_use_is_answered_at_once() {
    for blocked in ["snapshots", "fits", "dump", "restore"] {
        let (runner, outcome) = attempt(blocked, 1, false);
        assert_eq!(outcome.status, "ok", "{blocked}: {outcome:?}");
        assert_eq!(
            runner.around_the_lock()[..3],
            waited(blocked, 0),
            "{blocked}"
        );
    }
    for blocked in ["snapshots", "dump", "restore"] {
        let journal = tempfile::tempdir().unwrap();
        write(journal.path(), "notes/untouched.md", "untouched");
        let runner = Locked::new(journal.path(), blocked, FOR_GOOD);
        let outcome = restore(journal.path(), &runner, false);
        assert_eq!(outcome.reason_code.as_deref(), Some("locked"), "{blocked}");
        assert_eq!(runner.around_the_lock(), waited(blocked, 0), "{blocked}");
        assert_eq!(
            runner.restic.recorded_during_restore.get(),
            None,
            "{blocked}"
        );
        assert_eq!(read(journal.path(), "notes/untouched.md"), "untouched");
        // Only the copy itself comes after the restore is on the record.
        assert_eq!(
            read_whole_journal_restore(journal.path()) == WholeJournalRestoreReadiness::Absent,
            blocked != "restore",
            "{blocked}"
        );
    }
    // Not knowing whether it fits never stops a restore.
    let (runner, outcome) = attempt("fits", FOR_GOOD, false);
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(runner.around_the_lock(), waited("fits", 0));
}

#[test]
fn before_the_copy_only_the_tag_waits_and_for_four_minutes() {
    let (runner, outcome) = attempt("tag", 3, false);
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(runner.around_the_lock(), waited("tag", 4)[..7]);

    let journal = tempfile::tempdir().unwrap();
    let runner = Locked::new(journal.path(), "tag", FOR_GOOD);
    let outcome = restore(journal.path(), &runner, false);
    assert_eq!(outcome.reason_code.as_deref(), Some("locked"));
    assert_eq!(runner.around_the_lock(), waited("tag", 4));
    assert_eq!(runner.restic.recorded_during_restore.get(), None);
    assert_eq!(
        read_whole_journal_restore(journal.path()),
        WholeJournalRestoreReadiness::Absent
    );
}

/// The steps after the copy, where each runs, and what it says when a lock
/// outlasts the wait.
const AFTER_THE_COPY: [(&str, bool, &str); 5] = [
    ("check", false, RESTORE_REASON_INTEGRITY_UNVERIFIED),
    ("sweep", false, RESTORE_REASON_RESTORE_FAILED),
    ("sweep", true, RESTORE_REASON_RESTORE_FAILED),
    ("snapshots", true, RESTORE_REASON_SNAPSHOT_LIST_FAILED),
    ("tag", true, "locked"),
];

#[test]
fn after_the_copy_every_step_waits_half_an_hour_for_a_job_to_end() {
    for (blocked, hosted, reason) in AFTER_THE_COPY {
        let (runner, outcome) = attempt(blocked, 30, hosted);
        assert_eq!(outcome.status, "ok", "{blocked} {hosted}: {outcome:?}");
        assert_eq!(
            runner.around_the_lock(),
            waited(blocked, 30)[..61],
            "{blocked}"
        );

        // A lock that was new when the wait began is old enough to clear by
        // the last try, which is why there is one after the wait is over.
        let (runner, outcome) = attempt(blocked, 31, hosted);
        assert_eq!(outcome.status, "ok", "{blocked} {hosted}: {outcome:?}");
        assert_eq!(runner.around_the_lock(), waited(blocked, 30), "{blocked}");

        let (runner, outcome) = attempt(blocked, FOR_GOOD, hosted);
        assert_eq!(outcome.status, "error", "{blocked} {hosted}");
        assert_eq!(outcome.reason_code.as_deref(), Some(reason), "{blocked}");
        assert_eq!(runner.around_the_lock(), waited(blocked, 30), "{blocked}");
    }
}

const REMOVED: Answer = || Ok(output(0, "successfully removed 1 locks\n"));
const NOTHING_REMOVED: Answer = || Ok(output(0, ""));
const FAILED: Answer = || Ok(output(1, ""));
const NEVER_RAN: Answer = || Err(io::Error::from(io::ErrorKind::NotFound));

/// A lock that a restore removes can be one in use, on a computer with this
/// one's name, whose clean-up then deletes files under the check. So only in a
/// restore that removed one do missing files say nothing about the backup.
#[test]
fn missing_files_are_damage_unless_this_restore_removed_a_lock() {
    let gone = include_str!("../../../../fixtures/restic-check/missing-pack.txt");
    let wrong = include_str!("../../../../fixtures/restic-check/flipped-data.txt");
    let damaged = Some(RESTORE_REASON_INTEGRITY_FAILED);
    let unknown = Some(RESTORE_REASON_INTEGRITY_UNVERIFIED);
    for (blocked, unlock, stderr, reason) in [
        ("none", REMOVED, gone, damaged),
        ("check", NOTHING_REMOVED, gone, damaged),
        ("check", REMOVED, gone, unknown),
        ("check", FAILED, gone, unknown),
        ("check", NEVER_RAN, gone, unknown),
        ("check", REMOVED, wrong, damaged),
        // Removed earlier, so the check itself met no lock.
        ("snapshots", REMOVED, gone, unknown),
        ("snapshots", NOTHING_REMOVED, gone, damaged),
        ("fits", REMOVED, gone, unknown),
        ("dump", REMOVED, gone, unknown),
        ("dump", NOTHING_REMOVED, gone, damaged),
        ("tag", REMOVED, gone, unknown),
        ("restore", REMOVED, gone, unknown),
    ] {
        let journal = tempfile::tempdir().unwrap();
        let mut runner = Locked::new(journal.path(), blocked, 1);
        runner.unlock = unlock;
        runner.check = output(1, "");
        runner.check.stderr = stderr.as_bytes().to_vec();
        let first = restore(journal.path(), &runner, false);
        assert_eq!(first.reason_code.as_deref(), reason, "{blocked}");

        // Still missing with no lock in the way: now it's damage.
        runner.refusals = 0;
        let next = restore(journal.path(), &runner, false);
        assert_eq!(next.reason_code.as_deref(), damaged, "{blocked}");
    }
}

#[test]
fn a_lock_the_search_removed_counts_in_the_restore_that_follows() {
    let journal = tempfile::tempdir().unwrap();
    let mut runner = Locked::new(journal.path(), "none", 0);
    runner.check = output(1, "");
    runner.check.stderr =
        include_bytes!("../../../../fixtures/restic-check/missing-pack.txt").to_vec();
    for (search_cleared_lock, reason) in [
        (true, RESTORE_REASON_INTEGRITY_UNVERIFIED),
        (false, RESTORE_REASON_INTEGRITY_FAILED),
    ] {
        runner.search_cleared_lock = search_cleared_lock;
        let outcome = restore(journal.path(), &runner, false);
        assert_eq!(outcome.reason_code.as_deref(), Some(reason));
    }
}

#[test]
fn an_unlock_that_fails_leaves_the_next_try_to_say_why() {
    for unlock in [FAILED, NEVER_RAN] {
        for (blocked, hosted) in [("snapshots", false), ("check", false), ("tag", true)] {
            let journal = tempfile::tempdir().unwrap();
            let mut runner = Locked::new(journal.path(), blocked, 1);
            runner.unlock = unlock;
            let outcome = restore(journal.path(), &runner, hosted);
            assert_eq!(outcome.status, "ok", "{blocked}: {outcome:?}");
        }
    }
}

#[test]
fn stopping_a_wait_after_the_copy_ends_it_and_the_same_restore_can_run_again() {
    for (blocked, hosted, _) in AFTER_THE_COPY {
        let journal = tempfile::tempdir().unwrap();
        let mut runner = Locked::new(journal.path(), blocked, FOR_GOOD);
        runner.stop_at = Some(3);
        let outcome = restore(journal.path(), &runner, hosted);
        assert_eq!(outcome.status, "error", "{blocked} {hosted}");
        assert_eq!(runner.tries.get(), 3, "{blocked} {hosted}");
        assert_eq!(
            step(runner.calls.borrow().last().unwrap()),
            blocked,
            "nothing runs after the stop"
        );
        assert!(
            matches!(
                read_whole_journal_restore(journal.path()),
                WholeJournalRestoreReadiness::Pending(_)
            ),
            "{blocked} {hosted}"
        );
        runner.stop_at = None;
        runner.refusals = 0;
        let outcome = restore(journal.path(), &runner, hosted);
        assert_eq!(outcome.status, "ok", "{blocked} {hosted}: {outcome:?}");
        assert_eq!(read(journal.path(), "notes/from-backup.md"), "from backup");
    }
}
