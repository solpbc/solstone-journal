// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Bringing everything back against a scripted restic, also when some uploads
//! can't be read.

use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};

use sha2::{Digest, Sha256};
use solstone_core_backup::archive_activity::OwnedPreparedArchiveOperation;
use solstone_core_backup::archive_admission::{ArchiveBudget, ArchiveCancellation, Clock};
use solstone_core_backup_runtime::{
    DirectReadFinishOwner, UreqHttpTransport, admit_prepared_archive_owned_read_installed,
};
use solstone_core_journal_io::activity::ActivityLease;
use solstone_core_journal_io::activity_obligations::run_with_spoiled_looks;
use solstone_core_journal_io::locking::{LockOptions, hold_lock};
use solstone_core_journal_io::media::{
    MediaPrimitive, run_with_media_hook, run_with_nth_media_hook,
};
use solstone_core_retention::archive_catalog::OffloadFile;

use super::*;
use crate::run::tests::scripted::{Archive, open_handles};
use crate::run::tests::{CURRENT_NOW, CURRENT_REPO, CurrentFixture};

const DAY: &str = "20260101";

/// Runs out of time after this many more looks at it. Negative: never.
struct Clocked {
    left: AtomicI64,
    journal: std::path::PathBuf,
    /// The most files that were open in the journal at any look.
    most_open: AtomicUsize,
}

impl Clock for Clocked {
    fn now_unix(&self) -> i64 {
        self.most_open
            .fetch_max(open_handles(&self.journal), Ordering::SeqCst);
        match self.left.load(Ordering::SeqCst) {
            0 => CURRENT_NOW + 1_000_000,
            left => {
                self.left.store(left - 1, Ordering::SeqCst);
                CURRENT_NOW
            }
        }
    }
    fn iso_week(&self) -> u8 {
        1
    }
}

/// A journal whose recordings are only in its backup.
struct OnlyInBackup {
    fixture: CurrentFixture,
    archive: Archive,
    clock: Arc<Clocked>,
    cancel: ArchiveCancellation,
}

fn bytes(recording: usize) -> Vec<u8> {
    format!("recording {recording}").into_bytes()
}

fn key(recording: usize) -> String {
    // The fixture has recordings of its own before 10:00.
    format!("{}0000_001", 10 + recording)
}

fn snapshot(recording: usize) -> String {
    format!("{recording:02}").repeat(32)
}

impl OnlyInBackup {
    /// `new` recordings, then `old` ones that versions through 2.0.41 uploaded.
    fn new(new: usize, old: usize) -> Self {
        let fixture = CurrentFixture::new(SegmentLayout::Direct);
        let clock = Clocked {
            left: AtomicI64::new(-1),
            journal: fixture.journal.path().canonicalize().unwrap(),
            most_open: AtomicUsize::new(0),
        };
        let this = Self {
            fixture,
            archive: Archive::new(),
            clock: Arc::new(clock),
            cancel: ArchiveCancellation::new(),
        };
        this.fixture.save(&[]);
        std::fs::write(&this.fixture.ledger, b"").unwrap();
        for recording in 1..=new + old {
            if recording > new {
                this.old_upload(recording, &["audio.flac"]);
                continue;
            }
            let file = this.store(recording, &["audio.flac"]).remove(0);
            let path = format!("/stage/{recording}/{}", file.name);
            let mut stored = serde_json::to_value(&file).unwrap();
            stored["witness_id"] = format!("witness-{recording}").into();
            stored["archive_path"] = path.into();
            stored["processing"] = serde_json::json!({"record": null, "has_analysis_row": true});
            let line = serde_json::json!({
                "event_kind": "offload_archive_v2", "schema_version": 2, "time": recording,
                "day": DAY, "stream": "_default", "segment": key(recording),
                "segment_dir": key(recording), "layout": "direct",
                "journal_id": this.fixture.root.identity().observation_id(),
                "manifest_id": format!("manifest-{recording}"), "repository_id": CURRENT_REPO,
                "snapshot_id": snapshot(recording), "files": [stored],
            });
            solstone_core_journal_io::append_jsonl(&this.fixture.ledger, &line).unwrap();
        }
        this
    }

    /// One upload with these files, all with the recording's content.
    fn store(&self, recording: usize, names: &[&str]) -> Vec<OffloadFile> {
        std::fs::create_dir_all(self.recording(recording)).unwrap();
        let content = bytes(recording);
        let paths: Vec<String> = names
            .iter()
            .map(|name| format!("/stage/{recording}/{name}"))
            .collect();
        let files: Vec<_> = paths.iter().map(|path| (&**path, &*content)).collect();
        self.archive
            .restic
            .store(&snapshot(recording), &files)
            .unwrap();
        let file = |name: &&str| OffloadFile {
            name: (*name).into(),
            bytes: content.len() as u64,
            sha256: format!("{:x}", Sha256::digest(&content)),
        };
        names.iter().map(file).collect()
    }

    fn old_upload(&self, recording: usize, names: &[&str]) {
        crate::ledger::v1_sample::append_v1_archive(
            self.fixture.journal.path(),
            DAY,
            "_default",
            &key(recording),
            &snapshot(recording)[..8],
            &self.store(recording, names),
            recording as u64,
        )
        .unwrap();
    }

    fn recording(&self, recording: usize) -> std::path::PathBuf {
        let day = self.fixture.journal.path().join("chronicle").join(DAY);
        day.join(key(recording))
    }

    fn uploads(&self) -> std::path::PathBuf {
        let restic = self.archive.restic.program().parent().unwrap();
        restic.to_owned()
    }

    fn upload(&self, recording: usize) -> std::path::PathBuf {
        self.uploads().join(snapshot(recording)).join("audio.flac")
    }

    fn lose(&self, recordings: &[usize]) {
        for recording in recordings {
            std::fs::remove_file(self.upload(*recording)).unwrap();
        }
    }

    fn bring_back(&self) -> (OwnedRestoreRunOutcome, DirectReadFinishOwner) {
        self.bring_back_after(|| {})
    }

    /// With the backup open and nothing read yet, `before` comes first.
    fn bring_back_after(
        &self,
        before: impl FnOnce(),
    ) -> (OwnedRestoreRunOutcome, DirectReadFinishOwner) {
        let budget =
            ArchiveBudget::new_cancellable(self.clock.as_ref(), self.cancel.clone()).unwrap();
        let prepared = OwnedPreparedArchiveOperation::prepare(
            Arc::clone(&self.fixture.root),
            budget,
            self.clock.clone(),
        )
        .unwrap_or_else(|failure| panic!("preparation: {:?}", failure.reason()));
        let (read, outside) = admit_prepared_archive_owned_read_installed(
            prepared,
            CURRENT_REPO.into(),
            self.archive.restic.program(),
            "test",
            &UreqHttpTransport,
        )
        .unwrap_or_else(|failure| panic!("admission: {:?}", failure.error()))
        .into_parts();
        let now = u64::try_from(CURRENT_NOW).unwrap();
        before();
        (restore_owned_all(read, now), outside)
    }

    /// Bring everything back in a run that can't read some of it, to the end.
    fn bring_back_some(&self) -> Told {
        let (outcome, outside) = self.bring_back();
        let held = outcome.settle_direct().err().expect("a read failed");
        let (read, report) = held
            .release_refused()
            .unwrap_or_else(|held| panic!("the lock is kept: {:?}", held.report()));
        assert!(outside.finish_refused(read).released());
        assert!(self.another_may_start());
        let told = report.report();
        Told {
            status: told.status.clone(),
            reason: told.reason.clone().unwrap_or_default(),
            detail: told.reason_detail.clone(),
            back: told.files_restored,
            unreadable: told.files_unreadable,
            error: told.error_text.clone(),
            segments: told
                .details
                .iter()
                .map(|segment| segment.reason.clone().unwrap_or_default())
                .collect(),
            files: report
                .files()
                .map(|file| {
                    (
                        file.reason.unwrap_or_default().to_owned(),
                        file.said.map(str::to_owned),
                    )
                })
                .collect(),
        }
    }

    /// The recordings whose file is here, unchanged.
    fn here(&self) -> Vec<usize> {
        (1..14)
            .filter(|recording| {
                std::fs::read(self.recording(*recording).join("audio.flac"))
                    .is_ok_and(|found| found == bytes(*recording))
            })
            .collect()
    }

    /// Whether the next job may start.
    fn another_may_start(&self) -> bool {
        ActivityLease::try_acquire(Arc::clone(&self.fixture.root)).is_ok()
    }
}

/// What a run said at its end.
#[derive(Debug)]
struct Told {
    status: String,
    reason: String,
    detail: Option<String>,
    back: u64,
    unreadable: u64,
    /// What an owner can open.
    error: Option<String>,
    /// The reason of each recording.
    segments: Vec<String>,
    /// The reason of each file, and what the tool said about it.
    files: Vec<(String, Option<String>)>,
}

impl Told {
    fn reasons(&self) -> Vec<&str> {
        self.files
            .iter()
            .map(|(reason, _)| reason.as_str())
            .collect()
    }
}

#[test]
fn a_file_that_cannot_be_read_is_passed_over_and_named() {
    for lost in [
        vec![1],
        vec![3],
        vec![6],
        vec![2, 3, 5],
        vec![1, 2, 3, 4, 5, 6],
    ] {
        let backup = OnlyInBackup::new(6, 0);
        backup.lose(&lost);
        let told = backup.bring_back_some();
        let kept: Vec<usize> = (1..=6).filter(|n| !lost.contains(n)).collect();
        assert_eq!(backup.here(), kept, "{told:?}");
        assert_eq!(told.back, kept.len() as u64);
        assert_eq!(told.unreadable, lost.len() as u64);
        assert_eq!(told.status, "degraded");
        assert_eq!(told.reason, "file_unreadable");
        assert_eq!(told.detail, None, "each file is named with what was said");
        assert_eq!(told.segments, told.reasons());
        for (recording, (reason, said)) in (1..).zip(&told.files) {
            if lost.contains(&recording) {
                assert_eq!(reason, "file_unreadable");
                let said = said.as_deref().unwrap();
                assert!(said.contains("No such file"), "{said}");
            } else {
                assert_eq!((reason.as_str(), said), ("", &None));
            }
        }
    }
}

#[test]
fn a_second_run_says_the_same_until_the_upload_can_be_read() {
    let backup = OnlyInBackup::new(3, 0);
    let upload = std::fs::read(backup.upload(2)).unwrap();
    backup.lose(&[2]);
    assert_eq!(backup.bring_back_some().back, 2);
    let again = backup.bring_back_some();
    assert_eq!((again.back, again.reasons()), (0, vec!["file_unreadable"]));
    assert_eq!(again.status, "degraded");
    std::fs::write(backup.upload(2), upload).unwrap();
    let (outcome, outside) = backup.bring_back();
    assert_eq!(outcome.report().status, "ok");
    let (read, _) = outcome.settle_direct().unwrap_or_else(|_| panic!("held"));
    drop(outside.finish_owned(read));
    assert!(backup.another_may_start());
    assert_eq!(backup.here(), [1, 2, 3]);
}

#[test]
fn a_file_whose_content_changed_is_passed_over() {
    for (new, old) in [(3, 0), (0, 3)] {
        for (changed, says) in [
            ("RECORDING 1", "media size or SHA256 mismatch"),
            ("recording 1 and more", "media exceeds expected size"),
        ] {
            let backup = OnlyInBackup::new(new, old);
            std::fs::write(backup.upload(1), changed).unwrap();
            let told = backup.bring_back_some();
            assert_eq!(backup.here(), [2, 3]);
            let reason = ["file_unreadable", "legacy_verification_failed"][usize::from(old > 0)];
            assert_eq!(told.reasons(), [reason, "", ""]);
            assert_eq!(told.files[0].1.as_deref().unwrap(), says);
        }
    }
}

#[test]
fn what_stops_every_file_stops_the_run() {
    // The storage is gone, then what the tool names: no backup there, a lock,
    // a refused key, out of time. The storage answers right after those.
    for (stops, why, new, old) in [
        ("touch \"$here/fail-cat\"; exit 1", "restore_held"),
        ("exit 10", "repo_missing"),
        ("exit 11", "locked"),
        ("exit 12", "auth_failed"),
        ("exit 124", "timeout"),
    ]
    .into_iter()
    .flat_map(|(stops, why)| [(stops, why, 4, 0), (stops, why, 0, 4)])
    {
        for passed_over_first in [false, true] {
            let backup = OnlyInBackup::new(new, old);
            if passed_over_first {
                backup.lose(&[1]);
            }
            let first = usize::from(passed_over_first);
            // An upload of an old version is read once to look at it, then again.
            let reads_each = if old > 0 { 2 } else { 1 };
            let stopped_at = first + reads_each + 1;
            backup
                .archive
                .restic
                .during("dump", stopped_at, stops)
                .unwrap();
            let told = backup.bring_back_some();
            let case =
                format!("{stops}, {old} old, first passed over {passed_over_first}: {told:?}");
            assert_eq!(backup.here(), [first + 1], "{case}");
            assert_eq!(backup.archive.restic.ran("dump"), stopped_at, "{case}");
            assert_eq!(told.reason, why, "{case}");
            assert_eq!(told.unreadable, first as u64, "{case}");
            // The one it stopped at says why. Those after it were never tried.
            let mut after = ["restore_held"; 3];
            after[first] = why;
            assert_eq!(told.reasons()[first + 1..], after[first..], "{case}");
        }
    }
}

#[test]
fn a_run_says_what_stopped_it_and_not_that_an_earlier_day_was_never_tried() {
    let backup = OnlyInBackup::new(2, 0);
    // Older uploads come after the newer ones, whatever day they are from.
    backup.old_upload(0, &["audio.flac"]);
    backup.archive.restic.during("dump", 1, "exit 124").unwrap();
    let told = backup.bring_back_some();
    assert_eq!(told.reasons(), ["restore_held", "timeout", "restore_held"]);
    assert_eq!(told.reason, "timeout", "{told:?}");
    assert_eq!(told.segments, ["restore_held", "timeout", "restore_held"]);
}

#[test]
fn an_old_upload_comes_back_after_a_newer_one_was_passed_over() {
    let backup = OnlyInBackup::new(2, 3);
    backup.lose(&[1, 4]);
    let told = backup.bring_back_some();
    assert_eq!(backup.here(), [2, 3, 5]);
    let error = told.error.as_ref().unwrap();
    let names: Vec<&str> = error.lines().map(|line| &line[..38]).collect();
    assert_eq!(
        names,
        [
            "20260101/_default/110000_001/audio.fla",
            "20260101/_default/140000_001/audio.fla"
        ],
        "{error}"
    );
    assert_eq!(
        told.reasons(),
        ["file_unreadable", "", "", "legacy_read_failed", ""]
    );
    assert!(told.files[3].1.as_ref().unwrap().contains("No such file"));
}

#[test]
fn an_old_upload_with_a_file_that_cannot_be_read_counts_that_file_alone() {
    let backup = OnlyInBackup::new(1, 0);
    let two = ["audio.flac", "screen.webm"];
    backup.old_upload(2, &two);
    backup.old_upload(3, &two);
    std::fs::remove_file(backup.upload(2).with_file_name("screen.webm")).unwrap();
    let told = backup.bring_back_some();
    assert_eq!(backup.here(), [1, 3]);
    assert_eq!(
        told.reasons(),
        ["", "legacy_review_held", "legacy_read_failed", "", ""]
    );
    assert_eq!((&*told.reason, told.unreadable), ("legacy_read_failed", 1));
    assert_eq!(told.segments, ["", "legacy_read_failed", ""]);
    let error = told.error.unwrap();
    assert!(error.starts_with("20260101/_default/120000_001/screen.webm: "));
    assert!(!error.contains("audio.flac"), "{error}");

    // Without a listing that has them, no file of the upload can be read.
    let backup = OnlyInBackup::new(0, 0);
    backup.old_upload(1, &two);
    std::fs::write(backup.uploads().join(format!("{}.ls", snapshot(1))), "").unwrap();
    let told = backup.bring_back_some();
    assert_eq!((&*told.reason, told.unreadable), ("legacy_read_failed", 2));
}

#[test]
fn an_old_upload_held_back_by_a_file_that_is_here_names_that_file() {
    let backup = OnlyInBackup::new(0, 0);
    backup.old_upload(1, &["audio.flac", "screen.webm", "window.webm"]);
    // All are read to look at them, then the first comes back.
    let locked = "echo locked >&2; exit 11";
    backup.archive.restic.during("dump", 5, locked).unwrap();
    let told = backup.bring_back_some();
    assert_eq!((backup.here(), told.unreadable), (vec![1], 0), "{told:?}");
    let said = "20260101/_default/110000_001/screen.webm: locked";
    assert_eq!(told.error.as_deref(), Some(said));
    backup.lose(&[1]);
    let told = backup.bring_back_some();
    // One file couldn't be read, though it isn't one that was asked for.
    assert_eq!(told.reasons(), ["legacy_read_failed", "legacy_review_held"]);
    assert_eq!((&*told.reason, told.unreadable), ("legacy_read_failed", 1));
    let error = told.error.unwrap();
    let names = "20260101/_default/110000_001/screen.webm: audio.flac: ";
    assert!(error.starts_with(names), "{error}");
}

#[test]
fn a_file_is_named_when_the_tool_says_nothing_and_no_key_is_kept_when_it_does() {
    for (new, old) in [(2, 0), (0, 2)] {
        let backup = OnlyInBackup::new(new, old);
        backup.archive.restic.during("dump", 1, "exit 1").unwrap();
        let error = backup.bring_back_some().error.unwrap();
        let named = "20260101/_default/110000_001/audio.flac: the archive read command failed";
        assert_eq!(error, named);

        // The upload is there, and its listing doesn't have the file.
        let backup = OnlyInBackup::new(new, old);
        let listing = backup.uploads().join(format!("{}.ls", snapshot(1)));
        let whole = std::fs::read_to_string(&listing).unwrap();
        std::fs::write(&listing, whole.lines().next().unwrap()).unwrap();
        let told = backup.bring_back_some();
        assert_eq!((backup.here(), told.unreadable), (vec![2], 1), "{told:?}");
        let error = told.error.unwrap();
        assert!(error.starts_with("20260101/_default/110000_001/audio.flac: the "));

        let backup = OnlyInBackup::new(new, old);
        let says = "env > \"$here/env\"; cat \"$here/env\" >&2; echo refused >&2; exit 1";
        backup.archive.restic.during("dump", 1, says).unwrap();
        let error = backup.bring_back_some().error.unwrap();
        assert!(error.ends_with("refused"), "{error}");
        let env = std::fs::read_to_string(backup.uploads().join("env")).unwrap();
        for name in [
            "RESTIC_PASSWORD",
            "AWS_ACCESS_KEY_ID",
            "AWS_SECRET_ACCESS_KEY",
        ] {
            let line = env.lines().find_map(|line| line.strip_prefix(name));
            let key = line.unwrap().strip_prefix('=').unwrap();
            assert!(!key.is_empty() && !error.contains(key), "{name} is kept");
        }
    }
}

#[test]
fn a_problem_on_this_computer_is_never_a_file_that_could_not_be_read() {
    for (new, old) in [(3, 0), (0, 3)] {
        let backup = OnlyInBackup::new(new, old);
        let (told, happened) = run_with_media_hook(
            MediaPrimitive::FileSync,
            || Err(std::io::Error::other("the disk is gone")),
            || backup.bring_back_some(),
        );
        assert!(happened);
        assert_eq!(told.reasons(), ["restore_held"; 3], "{told:?}");
        assert_eq!((told.unreadable, told.back), (0, 0));
        assert!(told.error.unwrap().ends_with("the disk is gone"));
    }
}

#[test]
fn a_download_that_cannot_be_cleared_stops_the_run() {
    for (new, old) in [(3, 0), (0, 3)] {
        let backup = OnlyInBackup::new(new, old);
        backup.lose(&[1]);
        let ((outcome, _outside), happened) = run_with_media_hook(
            MediaPrimitive::StageUnlink,
            || Err(std::io::Error::other("busy")),
            || backup.bring_back(),
        );
        assert!(happened);
        let told = outcome.report();
        assert_eq!(told.reason.as_deref(), Some("restore_held"), "{told:?}");
        assert_eq!((told.files_unreadable, told.files_restored), (0, 0));
        assert!(backup.here().is_empty());
    }
}

#[test]
fn a_record_that_cannot_be_written_stops_the_run() {
    let backup = OnlyInBackup::new(0, 2);
    let read_only = format!("chmod 444 '{}'", backup.fixture.ledger.display());
    backup.archive.restic.during("dump", 1, &read_only).unwrap();
    let (outcome, _outside) = backup.bring_back();
    let reasons: Vec<_> = outcome.files().map(|file| file.reason).collect();
    assert_ne!(reasons[0], Some("restore_held"), "{reasons:?}");
    assert_eq!(reasons[1], Some("restore_held"), "{reasons:?}");
    assert_eq!(backup.archive.restic.ran("dump"), 1);
    assert!(backup.here().is_empty());
}

#[test]
fn what_held_the_run_is_said_once() {
    let backup = OnlyInBackup::new(2, 1);
    backup.archive.restic.during("dump", 1, "exit 11").unwrap();
    let told = backup.bring_back_some();
    let detail = told.detail.unwrap();
    assert!(!detail.contains("; "), "{detail}");
}

/// Bring back all, and stop it during the `nth` run of `command`.
fn stopped_during(backup: &OnlyInBackup, command: &str, nth: usize) -> Told {
    let asked = backup.uploads().join("asked-to-stop");
    let wait =
        "touch \"$here/asked-to-stop\"; while [ -e \"$here/asked-to-stop\" ]; do sleep 0.02; done";
    backup.archive.restic.during(command, nth, wait).unwrap();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            let started = std::time::Instant::now();
            while !asked.exists() && started.elapsed().as_secs() < 30 {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            backup.cancel.cancel();
        });
        backup.bring_back_some()
    })
}

#[test]
fn stopping_works_between_files_that_are_passed_over() {
    let backup = OnlyInBackup::new(6, 0);
    backup.lose(&[1, 2, 3, 4, 5, 6]);
    let told = stopped_during(&backup, "dump", 3);
    // Why it stopped goes first, and the count beside it.
    assert_eq!((&*told.reason, told.unreadable), ("restore_held", 2));
    assert_eq!(told.reasons()[1], "file_unreadable");
    assert_eq!(told.reasons()[2..], ["restore_held"; 4]);
    // What was said about the one before isn't said about this one.
    assert!(told.files[1].1.is_some());
    assert_eq!(told.files[2].1, None);
    assert_eq!(backup.archive.restic.ran("dump"), 3);

    // The same for an old upload after a newer one.
    let backup = OnlyInBackup::new(1, 1);
    backup.lose(&[1]);
    let listed = backup.archive.restic.ran("ls") + 2;
    let told = stopped_during(&backup, "ls", listed);
    assert_eq!(told.reasons()[0], "file_unreadable");
    assert!(told.files[0].1.is_some());
    assert_eq!(told.files[1].1, None, "{told:?}");
}

#[test]
fn time_running_out_at_the_end_never_keeps_the_lock() {
    for left in 0..1_000 {
        let backup = OnlyInBackup::new(2, 1);
        let (outcome, outside) = backup.bring_back();
        assert_eq!(backup.here(), [1, 2, 3]);
        backup.clock.left.store(left, Ordering::SeqCst);
        match outcome.settle_direct() {
            Ok((read, _)) => {
                assert!(left > 0);
                drop(outside.finish_owned(read));
                return assert!(backup.another_may_start());
            }
            Err(held) => {
                let (read, report) = held
                    .release_refused()
                    .unwrap_or_else(|_| panic!("the lock is kept with {left} looks left"));
                assert_eq!(report.report().files_restored, 3);
                drop(outside.finish_refused(read));
            }
        }
        assert!(backup.another_may_start(), "with {left} looks left");
    }
    panic!("it never settles");
}

#[test]
fn an_old_upload_that_cannot_be_read_does_not_keep_the_lock() {
    let backup = OnlyInBackup::new(2, 1);
    backup.lose(&[3]);
    let told = backup.bring_back_some();
    assert_eq!(backup.here(), [1, 2]);
    assert_eq!(told.reasons(), ["", "", "legacy_read_failed"]);
    assert_eq!((&*told.reason, told.unreadable), ("legacy_read_failed", 1));

    let backup = OnlyInBackup::new(2, 1);
    backup.lose(&[1, 3]);
    let told = backup.bring_back_some();
    assert_eq!((&*told.reason, told.unreadable), ("file_unreadable", 2));
}

#[test]
fn a_run_over_many_recordings_opens_no_more_files_than_one_over_two() {
    for (kind, unread) in [("new", false), ("new", true), ("old", false), ("old", true)] {
        let most_open = |recordings: usize| {
            let (new, old) = if kind == "new" {
                (recordings, 0)
            } else {
                (0, recordings)
            };
            let backup = OnlyInBackup::new(new, old);
            if unread {
                backup.lose(&(1..=recordings).collect::<Vec<_>>());
            }
            let (outcome, _outside) = backup.bring_back();
            let back = if unread { 0 } else { recordings as u64 };
            assert_eq!(outcome.report().files_restored, back);
            backup.clock.most_open.load(Ordering::SeqCst)
        };
        let few = most_open(2);
        assert!(few > 5, "the count sees nothing: {few}");
        assert_eq!(few, most_open(8), "{kind} uploads, unread: {unread}");
    }
}

/// Only a run that says it brought back everything settles. One that couldn't
/// lets go of the journal, but never while something of it may be left.
#[test]
fn what_is_left_of_a_recording_decides_whether_the_run_lets_go() {
    let still_there = |new, old, lost: &[usize], nth| {
        let backup = OnlyInBackup::new(new, old);
        backup.lose(lost);
        let (run, happened) = run_with_nth_media_hook(
            MediaPrimitive::StageRemove,
            nth,
            || Err(std::io::Error::other("busy")),
            || backup.bring_back(),
        );
        assert!(happened);
        (backup, run)
    };
    let passed_over = |claims: fn(&mut FileRecord)| {
        let backup = OnlyInBackup::new(1, 0);
        backup.lose(&[1]);
        let (mut outcome, outside) = backup.bring_back();
        assert!(matches!(outcome.files[0].owner, FileOwner::PassedOver(_)));
        claims(&mut outcome.files[0]);
        (backup, (outcome, outside))
    };
    let cases = [
        ("passed over", true, passed_over(|_| {})),
        (
            "passed over with something back",
            false,
            passed_over(|file| file.files = 1),
        ),
        (
            "begun with nothing to show for it",
            false,
            passed_over(|file| {
                file.owner = FileOwner::None;
                file.bytes = 1;
            }),
        ),
        ("its working folder", false, still_there(1, 0, &[1], 1)),
        (
            "the folder an older one is checked in",
            false,
            still_there(0, 1, &[1], 1),
        ),
    ];
    for (case, lets_go, (backup, (outcome, _outside))) in cases {
        assert_ne!(outcome.report().status, "ok", "{case}");
        let held = outcome.settle_direct().err().expect(case);
        let released = held.release_refused();
        assert_eq!(released.is_ok(), lets_go, "{case}");
        if !lets_go {
            assert!(!backup.another_may_start(), "{case}");
        }
    }
}

#[test]
fn an_old_upload_whose_line_cannot_be_written_says_why() {
    let backup = OnlyInBackup::new(0, 1);
    let records = backup.fixture.journal.path().join("health/offload");
    let busy = hold_lock(records.join("ledger"), LockOptions::default()).unwrap();
    let (outcome, _outside) = backup.bring_back();
    drop(busy);
    let told = outcome.report();
    assert_eq!(told.files_restored, 0, "{told:?}");
    let detail = told.reason_detail.as_deref();
    let text = told.error_text.as_deref().unwrap_or_default();
    assert!(text.ends_with(detail.unwrap()), "{told:?}");
}

/// The folder it's read back into can't be made, so it was never read.
#[test]
fn an_old_upload_without_room_for_its_folder_says_why() {
    let backup = OnlyInBackup::new(0, 1);
    // The first one is the run's own.
    let ((outcome, _outside), happened) = run_with_nth_media_hook(
        MediaPrimitive::StageCreated,
        2,
        || Err(std::io::Error::from_raw_os_error(28)),
        || backup.bring_back(),
    );
    assert!(happened);
    let told = outcome.report();
    let text = told.error_text.as_deref().unwrap_or_default();
    let expected = std::io::Error::from_raw_os_error(28).to_string();
    assert!(text.ends_with(&expected), "{told:?}");
}

/// Everything is back, and then the run can't end as it should. The terminal
/// says why, and never that it's done.
#[test]
fn the_terminal_says_why_a_run_that_brought_all_back_did_not_end_well() {
    type Stop = fn(&OnlyInBackup) -> std::io::Result<()>;
    // Each recording's folder is synced once with the file there, and once to
    // settle it. The run's own folder goes last.
    let settled = (MediaPrimitive::ParentSync, 4);
    let last = (MediaPrimitive::CarrierRetirementRootSync, 1);
    let full = std::io::Error::from_raw_os_error(28).to_string();
    let cases: [(_, Stop, Option<&str>); 3] = [
        (
            settled,
            |backup| {
                backup.clock.left.store(0, Ordering::SeqCst);
                Ok(())
            },
            Some("the archive operation deadline was reached"),
        ),
        (
            settled,
            |backup| {
                backup.cancel.cancel();
                Ok(())
            },
            None,
        ),
        (
            last,
            |_| Err(std::io::Error::from_raw_os_error(28)),
            Some(&full),
        ),
    ];
    for ((primitive, nth), stop, expected) in cases {
        let backup = Arc::new(OnlyInBackup::new(2, 0));
        crate::cli_restore::tests::RESTIC.set(Some(backup.archive.restic.program().to_owned()));
        let there = Arc::clone(&backup);
        let (run, happened) = run_with_nth_media_hook(
            primitive,
            nth,
            move || stop(&there),
            || {
                crate::cli_restore::run_cli_restore_with_cancellation(
                    backup.fixture.journal.path(),
                    backup.clock.clone(),
                    None,
                    backup.cancel.clone(),
                )
            },
        );
        assert!(happened, "{expected:?}");
        assert_eq!(backup.here(), [1, 2], "{expected:?}");
        assert!(!run.completed(), "{expected:?}");
        assert_eq!(run.result().error_text.as_deref(), expected);
    }
}

/// A running journal replaces a file somewhere whenever the run looks at the
/// whole journal: when it starts, before and after each recording, and at the
/// end. No single one stops it, for newer and for older uploads.
#[test]
fn a_listing_that_changes_during_any_one_look_stops_nothing() {
    for (new, old) in [(2, 0), (0, 2)] {
        let everything: Vec<_> = (1..=new + old).collect();
        let whole_run = |first, times| {
            let backup = OnlyInBackup::new(new, old);
            crate::cli_restore::tests::RESTIC.set(Some(backup.archive.restic.program().to_owned()));
            let ((run, back), looks) = run_with_spoiled_looks(first, times, || {
                let run = crate::cli_restore::run_cli_restore_with_cancellation(
                    backup.fixture.journal.path(),
                    backup.clock.clone(),
                    None,
                    backup.cancel.clone(),
                );
                (run, backup.here())
            });
            (run.completed(), back, looks)
        };
        let (completed, back, looks) = whole_run(1, 0);
        assert!(completed && back == everything);
        assert!(looks > 2 * everything.len(), "{looks}");
        let repeated = (1..=looks).filter(|nth| {
            let (completed, back, again) = whole_run(*nth, 1);
            assert!(completed && back == everything, "look {nth} of {looks}");
            again > looks
        });
        // All but the one for empty folders, whose failure stops nothing.
        assert_eq!(repeated.count(), looks - 1);
        // A journal that never holds still isn't one to work on.
        let (completed, back, _) = whole_run(1, usize::MAX);
        assert!(!completed && back.is_empty());
    }
}

/// Not even when nothing was read yet.
#[test]
fn being_asked_to_stop_is_no_error() {
    let backup = OnlyInBackup::new(1, 1);
    let (outcome, _outside) = backup.bring_back_after(|| backup.cancel.cancel());
    let told = outcome.report();
    assert_eq!((told.files_restored, told.error_text.as_deref()), (0, None));
    assert_ne!(told.status, "ok", "{told:?}");
}

/// The newer upload never starts, and the older one has nothing to add.
#[test]
fn settings_that_cannot_be_read_are_named_with_an_old_upload_too() {
    let backup = OnlyInBackup::new(1, 1);
    std::fs::remove_dir_all(backup.recording(2)).unwrap();
    let settings = backup.fixture.journal.path().join("config/journal.json");
    let mut without: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&settings).unwrap()).unwrap();
    without["backup"]["offload"] = serde_json::json!({"enabled":true});
    std::fs::write(&settings, serde_json::to_vec(&without).unwrap()).unwrap();
    let (outcome, _outside) = backup.bring_back();
    let told = outcome.report();
    assert_eq!((told.files_restored, backup.here().len()), (0, 0));
    let text = told.error_text.as_deref();
    let expected = "archive configuration could not be read";
    assert_eq!(text, Some(expected), "{told:?}");
}

#[test]
fn a_recording_that_cannot_be_settled_stops_the_run_and_is_not_done() {
    // The owner deletes it right then, or it isn't sure its working folder is gone.
    for (deleted, reason) in [
        (true, "settlement_destination_changed"),
        (false, "settlement_cleanup_unconfirmed"),
    ] {
        let backup = OnlyInBackup::new(2, 1);
        let tombstone = backup.recording(1).join("tombstone.json");
        let written = tombstone.clone();
        // Its folder is synced once with the file in place, and once to settle.
        let ((outcome, outside), happened) = run_with_nth_media_hook(
            MediaPrimitive::ParentSync,
            2,
            move || {
                if deleted {
                    std::fs::write(written, b"{}")
                } else {
                    Err(std::io::Error::other("busy"))
                }
            },
            || backup.bring_back(),
        );
        assert!(happened);
        let told = outcome.report();
        assert_eq!(told.status, "degraded", "{told:?}");
        assert_eq!(told.reason.as_deref(), Some("restore_held"));
        assert_eq!(told.reason_detail.as_deref(), Some(reason));
        // It's back, and nothing after it was read, the older upload included.
        assert_eq!((told.files_restored, told.segments_restored), (1, 0));
        assert_eq!(backup.here(), [1]);
        assert_eq!(backup.archive.restic.ran("dump"), 1);

        let held = outcome.settle_direct().err().expect("one isn't settled");
        assert!(matches!(
            held.refusal(),
            RestoreFinishRefusal::Native { file: Some(0), reason: said, .. } if said == reason
        ));
        assert!(!backup.another_may_start());
        let held = held.release_refused().err().expect("it still isn't");
        if deleted {
            // Asked again, it looks again.
            std::fs::remove_file(&tombstone).unwrap();
            let (read, report) = held.release_refused().unwrap_or_else(|_| panic!("held"));
            assert_eq!(report.report().status, "degraded");
            assert!(outside.finish_refused(read).released());
            assert!(backup.another_may_start());
        } else {
            assert!(held.release_refused().is_err());
            assert!(!backup.another_may_start());
        }
    }
}

#[test]
fn restores_the_part_of_a_day_in_the_open_backup_in_either_order() {
    for skipped in [1, 2, 3] {
        let b = OnlyInBackup::new(2, 0);
        let ledger = &b.fixture.ledger;
        let lines = std::fs::read_to_string(ledger).unwrap();
        let changed: String = lines
            .lines()
            .enumerate()
            .map(|(i, line)| {
                let mut value: serde_json::Value = serde_json::from_str(line).unwrap();
                if skipped & (1 << i) != 0 {
                    value["repository_id"] = "d".repeat(64).into();
                }
                format!("{value}\n")
            })
            .collect();
        std::fs::write(ledger, changed).unwrap();
        let (outcome, outside) = b.bring_back();
        let (read, report) = outcome
            .settle_direct()
            .unwrap_or_else(|h| panic!("{:?}", h.report()));
        drop(outside.finish_owned(read));
        let told = report.report();
        let expected: Vec<_> = (1..=2).filter(|i| skipped & (1 << (i - 1)) == 0).collect();
        assert_eq!(b.here(), expected);
        assert_eq!(told.files_restored, expected.len() as u64);
        assert_eq!(told.files_unreadable, 0);
        assert_ne!(told.status, "ok");
        assert!(told.details.iter().any(|s| s.skipped_elsewhere));
        assert!(b.another_may_start());
    }
}
