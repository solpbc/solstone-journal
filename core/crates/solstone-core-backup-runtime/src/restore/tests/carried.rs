// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A backup made while a job ran carries what that job was working on. The
//! restore of it finishes all the same, and loses nothing.

use super::*;
use solstone_core_journal_io::JournalRoot;
use solstone_core_journal_io::activity_obligations::observe_obligations;
use solstone_core_journal_io::durability::SET_ASIDE_MARKER;
use solstone_core_journal_io::media::with_shared_storage;
use std::fs;

/// The recording the fixtures are about, and the original they describe.
const RECORDING: &str = "chronicle/20261009/camera/120000_60_suffix";
const ORIGINAL: &[u8] = b"the original recording";
const LEDGER: (&str, &[u8]) = (
    "health/offload/20261009.jsonl",
    include_bytes!("../../../fixtures/carried/offload-record.jsonl"),
);
const RECORD: (&str, &[u8]) = (
    "health/offload/restore-intents/ffffffffffffffffffffffffffffffff.json",
    include_bytes!("../../../fixtures/carried/restore-record.json"),
);
const HALF_WRITTEN: (&str, &[u8]) = (
    "health/offload/restore-intents/eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee.json",
    b"{\"version\":1,\"loca",
);

/// restic answering for a backup that carried `brings`, over a journal in setup.
struct Carrying {
    key: String,
    brings: Vec<(String, Vec<u8>)>,
    /// What its report says the backup doesn't hold.
    extras: Vec<String>,
    /// The uploads listed beside the backup.
    uploads: Vec<String>,
    /// Leaves the offload record where nothing can be written.
    #[cfg(unix)]
    read_only: bool,
    calls: RefCell<Vec<Vec<String>>>,
}

impl Carrying {
    fn new(brings: &[(&str, &[u8])]) -> Self {
        Self {
            key: solstone_core_backup::generate_recovery_key().unwrap(),
            brings: brings
                .iter()
                .map(|(path, bytes)| ((*path).to_owned(), bytes.to_vec()))
                .collect(),
            extras: Vec::new(),
            uploads: Vec::new(),
            #[cfg(unix)]
            read_only: false,
            calls: RefCell::default(),
        }
    }

    fn restore(&self, journal: &Path) -> RestoreOutcome {
        restore_during_setup(
            journal,
            &services(self, &TestClock, &Maintenance),
            &Recorder::new(),
            destination(),
            &self.key,
        )
    }

    fn ran(&self, command: &str) -> usize {
        self.calls
            .borrow()
            .iter()
            .filter(|call| call[0] == command)
            .count()
    }
}

impl ToolRunner for Carrying {
    fn run(&self, request: &ToolRequest<'_>) -> io::Result<ToolOutput> {
        if let Some(config) = crate::test_support::snapshot_config(request) {
            return Ok(config);
        }
        let argv: Vec<String> = request
            .argv
            .iter()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        let target = argv
            .iter()
            .position(|arg| arg == "--target")
            .map(|at| std::path::PathBuf::from(&argv[at + 1]));
        if is_dry_run(request) {
            let mut report = String::new();
            if argv.iter().any(|arg| arg == "--delete") {
                for extra in &self.extras {
                    let item = target.as_ref().unwrap().join(extra);
                    let line = json!({
                        "message_type": "verbose_status",
                        "action": "deleted",
                        "item": item.display().to_string(),
                    });
                    report.push_str(&format!("{line}\n"));
                }
            }
            report.push_str("{\"message_type\":\"summary\",\"bytes_restored\":4}\n");
            return Ok(output(0, &report));
        }
        self.calls.borrow_mut().push(argv.clone());
        match argv[0].as_str() {
            "snapshots" => {
                let mut listed: Vec<Value> = serde_json::from_str(&catalog()).unwrap();
                listed.extend(self.uploads.iter().map(|id| {
                    json!({
                        "id": id, "time": "2025-12-01T00:00:00Z", "paths": ["/stage/a.flac"],
                        "tags": [solstone_core_backup::archive_readback::OFFLOAD_ARCHIVE_TAG],
                    })
                }));
                Ok(output(0, &json!(listed).to_string()))
            }
            "check" | "unlock" | "tag" => Ok(output(0, "")),
            "cat" => {
                assert_eq!(argv, ["cat", "config"]);
                Ok(output(0, &json!({"id": "c".repeat(64)}).to_string()))
            }
            "restore" => {
                let target = target.unwrap();
                let config = json!({"backup": {"recovery_key": self.key}}).to_string();
                let own: [(&str, &[u8]); 2] = [
                    ("config/journal.json", config.as_bytes()),
                    ("notes/from-backup.md", b"from backup"),
                ];
                for (path, bytes) in own.into_iter().chain(
                    self.brings
                        .iter()
                        .map(|(path, bytes)| (path.as_str(), bytes.as_slice())),
                ) {
                    let path = target.join(path);
                    fs::create_dir_all(path.parent().unwrap())?;
                    fs::write(path, bytes)?;
                }
                #[cfg(unix)]
                if self.read_only {
                    set_mode(&target, 0o500);
                }
                Ok(output(0, RESTORE_SUMMARY))
            }
            other => panic!("unexpected restic call: {other}"),
        }
    }
}

#[cfg(unix)]
fn set_mode(journal: &Path, mode: u32) {
    use std::os::unix::fs::PermissionsExt;
    let record = journal.join("health/offload");
    fs::set_permissions(record, fs::Permissions::from_mode(mode)).unwrap();
}

fn folder(parent: &str, digit: &str) -> String {
    format!("{parent}.tmp-offload-{}", digit.repeat(32))
}

/// One of everything a running job leaves, and the files that explain it.
fn everything() -> Carrying {
    let named = "chronicle/20261009/camera/.tmp-offload-1234567890abcdef1234567890abcdef/payload";
    Carrying::new(&[
        LEDGER,
        RECORD,
        HALF_WRITTEN,
        (named, b"the orig"),
        // Both uploaded to this very backup, and their recording isn't here.
        (&format!("{}/readback-download", folder("", "a")), ORIGINAL),
        (&format!("{}/a.flac", folder("", "b")), ORIGINAL),
        // Never uploaded, and its recording is.
        (&format!("{}/b.flac", folder("", "c")), b"second"),
        (&format!("{RECORDING}/b.flac"), b"second"),
    ])
}

fn leftovers(journal: &Path) -> usize {
    let root = Arc::new(JournalRoot::open(journal).unwrap());
    observe_obligations(&root).unwrap().entries().len()
}

/// What the restore kept under another name.
fn kept(journal: &Path) -> Vec<String> {
    fs::read_dir(journal.join("health/offload"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.contains(SET_ASIDE_MARKER))
        .collect()
}

/// It's this journal now: complete, in use, and only the unexplained is kept.
fn assert_settled(journal: &Path, outcome: &RestoreOutcome) {
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(leftovers(journal), 0);
    let kept = kept(journal);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert!(
        kept[0].starts_with(&format!("{}.json{SET_ASIDE_MARKER}", "e".repeat(32))),
        "{kept:?}"
    );
    assert_eq!(
        fs::read(journal.join("health/offload").join(&kept[0])).unwrap(),
        HALF_WRITTEN.1
    );
    assert_eq!(
        fs::read(journal.join(RECORDING).join("b.flac")).unwrap(),
        b"second"
    );
    assert!(!restore_sweep::is_init_restore(journal));
    assert_eq!(
        read_whole_journal_restore(journal),
        WholeJournalRestoreReadiness::Absent
    );
}

#[test]
fn a_restore_finishes_whatever_its_backup_carried() {
    let journal = tempfile::tempdir().unwrap();
    let restic = everything();
    let outcome = restic.restore(journal.path());
    assert_settled(journal.path(), &outcome);
    assert_eq!(restic.ran("cat"), 1);
}

#[test]
fn a_backup_that_carried_nothing_is_asked_for_nothing_more() {
    let journal = tempfile::tempdir().unwrap();
    let restic = Carrying::new(&[LEDGER]);
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(restic.ran("cat"), 0);
}

/// A restore that already ended on them finishes when it is tried again, with
/// setup's marker and without it.
#[test]
fn a_restore_that_was_stuck_on_leftovers_finishes_on_the_next_try() {
    for marker in [true, false] {
        let journal = tempfile::tempdir().unwrap();
        let restic = everything();
        let stuck = with_shared_storage(|| restic.restore(journal.path()));
        assert_eq!(
            stuck.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert!(leftovers(journal.path()) > 0);
        assert!(matches!(
            read_whole_journal_restore(journal.path()),
            WholeJournalRestoreReadiness::Pending(_)
        ));
        let outcome = if marker {
            assert!(restore_sweep::is_init_restore(journal.path()));
            restic.restore(journal.path())
        } else {
            restore_sweep::finish_init_restore(journal.path());
            mobile_with(
                journal.path(),
                &restic,
                &Recorder::new(),
                &Maintenance,
                &restic.key,
                SNAPSHOT_ID,
                "/journal",
                &mut || Ok(()),
            )
        };
        assert_settled(journal.path(), &outcome);
    }
}

/// The backup holds this recording without its original, so the sweep would
/// take away an original put back before it.
#[test]
fn an_original_put_back_outlasts_the_sweep() {
    let journal = tempfile::tempdir().unwrap();
    let moved = folder("chronicle/20261009/camera/", "d");
    let digest = solstone_core_journal_io::media::digest_reader(&mut &ORIGINAL[..]).unwrap();
    let record = json!({
        "version": 1, "source": "120000_60_suffix", "name": "a.flac", "digest": digest,
    })
    .to_string();
    let mut restic = Carrying::new(&[
        (&format!("{moved}/removal-record"), record.as_bytes()),
        (&format!("{moved}/removal-original"), ORIGINAL),
        (&format!("{RECORDING}/notes.jsonl"), b"{}\n"),
    ]);
    restic.extras = vec![format!("{RECORDING}/a.flac")];
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(
        fs::read(journal.path().join(RECORDING).join("a.flac")).unwrap(),
        ORIGINAL
    );
    assert_eq!(leftovers(journal.path()), 0);
}

#[test]
fn a_file_nothing_explains_can_be_found_by_its_owner() {
    use solstone_core_retention::restore_intent::set_aside_here;
    let journal = tempfile::tempdir().unwrap();
    let odd = folder("chronicle/20261009/camera/", "e");
    let restic = Carrying::new(&[
        (&format!("{odd}/mystery.flac"), b"like no other"),
        (&format!("{RECORDING}/b.flac"), b"second"),
    ]);
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(outcome.untold, None);
    let aside = set_aside_here(journal.path()).unwrap();
    assert_eq!(aside.len(), 1, "{aside:?}");
    assert!(aside[0].ends_with("/mystery.flac"));
    assert_eq!(
        fs::read(journal.path().join(&aside[0])).unwrap(),
        b"like no other"
    );
}

#[test]
fn a_day_whose_record_is_damaged_is_told_with_the_restore() {
    let journal = tempfile::tempdir().unwrap();
    let restic = Carrying::new(&[("health/offload/20261009.jsonl", b"{damaged\n")]);
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    let untold = outcome.untold.expect("something to say");
    assert_eq!(untold.files, 0);
    assert!(untold.why.contains("20261009"), "{untold:?}");
}

/// When they can't be settled the restore still refuses, and the owner can
/// still leave it for a new journal.
#[test]
fn leftovers_that_cannot_be_settled_leave_the_way_to_start_over() {
    let journal = tempfile::tempdir().unwrap();
    // Nothing can be looked for in a file.
    let restic = Carrying::new(&[("health/offload", b"not a folder")]);
    for _ in 0..2 {
        let outcome = restic.restore(journal.path());
        assert_eq!(outcome.status, "error");
        assert_eq!(
            outcome.reason_code.as_deref(),
            Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
        );
        assert!(restore_sweep::is_init_restore(journal.path()));
    }
    restore_sweep::abandon_init_restore(journal.path()).unwrap();
    assert!(!journal.path().join("notes/from-backup.md").exists());
    assert_eq!(
        read_whole_journal_restore(journal.path()),
        WholeJournalRestoreReadiness::Absent
    );
    let outcome = Carrying::new(&[]).restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
}

/// Where the restore itself holds no lock, it takes one for this, and somebody
/// else's job in the way is a refusal like any other.
#[cfg(not(any(target_os = "linux", target_os = "android")))]
#[test]
fn a_job_in_the_way_refuses_and_the_next_try_finishes() {
    use solstone_core_journal_io::activity::ActivityLease;
    let journal = tempfile::tempdir().unwrap();
    let restic = everything();
    let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
    let working = ActivityLease::try_acquire(root).unwrap();
    let outcome = restic.restore(journal.path());
    assert_eq!(
        outcome.reason_code.as_deref(),
        Some(RESTORE_REASON_DESTINATION_ADMISSION_FAILED)
    );
    assert!(leftovers(journal.path()) > 0);
    assert!(restore_sweep::is_init_restore(journal.path()));
    drop(working);
    assert_settled(journal.path(), &restic.restore(journal.path()));
}

/// A backup that had read the recordings when `ORIGINAL` came back, and not yet
/// the record.
fn overtaken(more: &[(&str, &[u8])]) -> Carrying {
    let mut record = LEDGER.1.to_vec();
    // A minute after the backup in `catalog` began.
    let came_back = json!({
        "event_kind": "offload_restore_v2", "schema_version": 2, "time": 1_767_225_660,
        "day": "20261009", "stream": "camera", "segment": "120000_60",
        "operation_id": "came-back",
        "files": [{"witness_id": "witness-a", "name": "a.flac", "disposition": "published"}],
    });
    record.extend(format!("{came_back}\n").as_bytes());
    let notes = format!("{RECORDING}/notes.jsonl");
    let mut brings: Vec<(&str, &[u8])> = vec![(LEDGER.0, &record), (&notes, b"{}\n")];
    brings.extend(more);
    let mut restic = Carrying::new(&brings);
    restic.uploads = vec!["b".repeat(64)];
    restic
}

/// What the journal's record lists as only in the backup.
fn in_the_backup(journal: &Path) -> usize {
    use solstone_core_retention::archive_catalog::read_complete_catalog;
    let root = Arc::new(JournalRoot::open(journal).unwrap());
    let record = read_complete_catalog(&root).unwrap();
    let segments = record.days.iter().flat_map(|day| &day.segments);
    segments.map(|segment| segment.active.len()).sum()
}

fn restore_later(restic: &Carrying, journal: &Path) -> RestoreOutcome {
    mobile_with(
        journal,
        restic,
        &Recorder::new(),
        &Maintenance,
        &restic.key,
        SNAPSHOT_ID,
        "/journal",
        &mut || Ok(()),
    )
}

#[test]
fn what_came_back_while_the_backup_ran_is_in_the_backup_again() {
    for during_setup in [true, false] {
        // With a leftover beside it, and without.
        for more in [&[][..], &[HALF_WRITTEN]] {
            let journal = tempfile::tempdir().unwrap();
            let restic = overtaken(more);
            let outcome = if during_setup {
                restic.restore(journal.path())
            } else {
                restore_later(&restic, journal.path())
            };
            assert_eq!(outcome.status, "ok", "{outcome:?}");
            assert_eq!(in_the_backup(journal.path()), 1);
            assert_eq!(leftovers(journal.path()), 0);
            assert_eq!(restic.ran("cat"), 0);
        }
    }
}

#[test]
fn what_the_storage_no_longer_lists_is_not_in_the_backup_again() {
    let journal = tempfile::tempdir().unwrap();
    let mut restic = overtaken(&[]);
    restic.uploads.clear();
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(in_the_backup(journal.path()), 0);
}

/// Its folder was carried along, so it's here once that is put back.
#[test]
fn an_original_put_back_first_is_here() {
    let moved = folder("chronicle/20261009/camera/", "d");
    let digest = solstone_core_journal_io::media::digest_reader(&mut &ORIGINAL[..]).unwrap();
    let record = json!({
        "version": 1, "source": "120000_60_suffix", "name": "a.flac", "digest": digest,
    })
    .to_string();
    let journal = tempfile::tempdir().unwrap();
    let restic = overtaken(&[
        (&format!("{moved}/removal-record"), record.as_bytes()),
        (&format!("{moved}/removal-original"), ORIGINAL),
    ]);
    let outcome = restic.restore(journal.path());
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(
        fs::read(journal.path().join(RECORDING).join("a.flac")).unwrap(),
        ORIGINAL
    );
    assert_eq!(in_the_backup(journal.path()), 0);
}

/// The uploaded copies stay where they are, so nothing here stops a restore.
#[test]
fn a_restore_finishes_when_what_came_back_cant_be_looked_at() {
    let journal = tempfile::tempdir().unwrap();
    let restic = overtaken(&[]);
    let outcome = with_shared_storage(|| restic.restore(journal.path()));
    assert_eq!(outcome.status, "ok", "{outcome:?}");
    assert_eq!(in_the_backup(journal.path()), 0);

    #[cfg(unix)]
    {
        let journal = tempfile::tempdir().unwrap();
        let mut restic = overtaken(&[]);
        restic.read_only = true;
        let outcome = restic.restore(journal.path());
        set_mode(journal.path(), 0o700);
        assert_eq!(outcome.status, "ok", "{outcome:?}");
        assert_eq!(in_the_backup(journal.path()), 0);
    }

    // Where the restore holds no lock, somebody else can.
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        use solstone_core_journal_io::activity::ActivityLease;
        let journal = tempfile::tempdir().unwrap();
        let restic = overtaken(&[]);
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let _working = ActivityLease::try_acquire(root).unwrap();
        let outcome = restic.restore(journal.path());
        assert_eq!(outcome.status, "ok", "{outcome:?}");
        assert_eq!(in_the_backup(journal.path()), 0);
    }
}
