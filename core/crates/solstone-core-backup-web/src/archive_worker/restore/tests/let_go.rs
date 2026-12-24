// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Which bring-backs that ended keep the journal and which let go of it. Each
//! runs in its own worker, as from a page. Only the program its child runs is a
//! script.

use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use serde_json::Value;
use solstone_core_backup::archive_readback::scripted::{REPOSITORY_ID, ScriptedRestic};
use solstone_core_backup::bounded_child::lose_next_child;
use solstone_core_backup::{Destination, generate_and_store_keys, set_destination, set_enabled};
use solstone_core_journal_io::LockOptions;
use solstone_core_journal_io::locking::hold_lock;

use super::*;
use crate::test_support::{assert_next_job_clears_up, displace_lock};

const DAY: &str = "20261009";
const FILE: &str = "audio.flac";
/// In the order they come back.
const RECORDINGS: [&str; 3] = ["120000_60", "130000_60", "140000_60"];

/// A journal with three recordings whose originals are only in its backup.
struct BringingBack {
    restic: ScriptedRestic,
    deps: crate::BackupWebDeps,
    clock: Arc<AdjustableClock>,
    root: Arc<JournalRoot>,
    journal: tempfile::TempDir,
    _folder: tempfile::TempDir,
}

/// How the last one ended, as a page reads it.
type Ended = operation::Operation;

/// What stops it, and what puts that right again.
type Stop = (DispatchControl, Box<dyn FnOnce()>);

impl BringingBack {
    fn new() -> Self {
        Self::with_sizes(|bytes| bytes)
    }

    /// `size` says what the record has for a file of so many bytes.
    fn with_sizes(size: fn(u64) -> u64) -> Self {
        use sha2::{Digest, Sha256};
        let folder = tempfile::tempdir().unwrap();
        let journal = tempfile::tempdir().unwrap();
        let destination = Destination {
            repository: "s3:bucket/prefix".into(),
            backend: "s3".into(),
            credentials: json!({"access_key_id":"ACCESS","secret_access_key":"SECRET"})
                .as_object()
                .unwrap()
                .clone(),
        };
        set_destination(journal.path(), &destination).unwrap();
        generate_and_store_keys(journal.path()).unwrap();
        set_enabled(journal.path(), true).unwrap();
        let config = journal.path().join("config/journal.json");
        let mut settings: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
        settings["backup"]["offload"] = json!({"enabled":true,"floor_bytes":7});
        fs::write(&config, serde_json::to_vec(&settings).unwrap()).unwrap();
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let restic = ScriptedRestic::place(folder.path()).unwrap();
        let ledger = journal.path().join("health/offload");
        fs::create_dir_all(&ledger).unwrap();
        let day = journal.path().join("chronicle").join(DAY);
        fs::create_dir_all(day.join("health")).unwrap();
        for (index, recording) in RECORDINGS.into_iter().enumerate() {
            fs::create_dir_all(day.join(recording)).unwrap();
            let snapshot_id = format!("{}", index + 1).repeat(64);
            let archive_path = format!("/stage/{recording}/{FILE}");
            let content = recording.as_bytes();
            restic
                .store(&snapshot_id, &[(&archive_path, content)])
                .unwrap();
            let event = codec::Event::ArchiveV2 {
                schema_version: 2,
                time: 1,
                day: DAY.into(),
                stream: "_default".into(),
                segment: recording.into(),
                segment_dir: recording.into(),
                layout: SegmentLayout::Direct,
                journal_id: root.identity().observation_id(),
                manifest_id: format!("manifest-{recording}"),
                repository_id: REPOSITORY_ID.into(),
                snapshot_id,
                files: vec![ArchiveFileProof {
                    witness_id: format!("witness-{recording}"),
                    name: FILE.into(),
                    bytes: size(content.len() as u64),
                    sha256: format!("{:x}", Sha256::digest(content)),
                    archive_path,
                    processing: AcceptedProcessingObservation {
                        record: None,
                        has_analysis_row: true,
                    },
                }],
            };
            let ledger = ledger.join(format!("{DAY}.jsonl"));
            solstone_core_journal_io::append_jsonl(&ledger, &event).unwrap();
        }
        let clock = Arc::new(AdjustableClock(std::sync::atomic::AtomicI64::new(10_000)));
        let mut deps = crate::BackupWebDeps::new(journal.path().to_path_buf());
        deps.clock = clock.clone();
        deps.executable = journal.path().join("missing/bin/solstone");
        Self {
            restic,
            deps,
            clock,
            root,
            journal,
            _folder: folder,
        }
    }

    fn bring_back(&self, control: DispatchControl) -> Ended {
        DISPATCH.with(|dispatch| {
            *dispatch.borrow_mut() = DispatchControl {
                restic: Some(self.restic.program().to_owned()),
                ..control
            }
        });
        start(&self.deps, None).unwrap();
        join_pending(&self.deps.operations);
        self.shown()
    }

    fn shown(&self) -> Ended {
        let state = self.deps.operations.lock().unwrap();
        state.current.as_ref().unwrap().view.clone()
    }

    fn recording(&self, recording: usize) -> PathBuf {
        let day = self.journal.path().join("chronicle").join(DAY);
        day.join(RECORDINGS[recording - 1])
    }

    /// The recordings whose original is here, byte for byte.
    fn here(&self) -> Vec<usize> {
        (1..=RECORDINGS.len())
            .filter(|recording| {
                fs::read(self.recording(*recording).join(FILE))
                    .is_ok_and(|found| found == RECORDINGS[recording - 1].as_bytes())
            })
            .collect()
    }

    fn health(&self, name: &str) -> PathBuf {
        self.journal.path().join("health/offload").join(name)
    }

    fn settings(&self) -> PathBuf {
        self.journal.path().join("config/journal.json")
    }

    /// The journal takes the next job, and the page says that this one ended,
    /// and not that it's done.
    fn assert_let_go(&self, name: &str, ended: &Ended) {
        assert!(!operation::is_busy(&self.deps.operations), "{name}");
        assert!(operation::is_terminal(&ended.phase), "{name}: {ended:?}");
        assert_ne!(ended.phase, "done", "{name}: {ended:?}");
        assert!(ended.reason_code.is_some(), "{name}: {ended:?}");
        assert!(!ended.journal_held, "{name}");
        drop(ActivityLease::try_acquire(Arc::clone(&self.root)).unwrap());
        assert!(TeardownLease::try_acquire(Arc::clone(&self.root)).is_ok());
    }

    /// It ran, so it's also the last one the page remembers.
    fn assert_over(&self, name: &str, ended: &Ended) {
        self.assert_let_go(name, ended);
        // Settings that can't be read can't be written either.
        let settings: Value = match serde_json::from_slice(&fs::read(self.settings()).unwrap()) {
            Ok(settings) => settings,
            Err(_) => return assert_eq!(name, "the settings can't be read"),
        };
        let stored = &settings["backup"]["last_restore"];
        assert_eq!(stored["status"], *ended.phase, "{name}: {stored}");
        assert_eq!(stored["reason"], json!(ended.reason_code), "{name}");
        let text = stored.get("error_text").and_then(Value::as_str);
        assert_eq!(text, ended.error_text.as_deref(), "{name}");
        // It's shown, and sent with a report.
        let home = self.journal.path().to_str().unwrap();
        assert!(!text.is_some_and(|text| text.contains(home)), "{name}");
        let count = &ended.report.as_ref().unwrap()["files_restored"];
        assert_eq!(&stored["files_restored"], count, "{name}");
    }

    /// Nothing else gets the journal, and the page says that only a restart
    /// ends that.
    fn assert_held(&self, name: &str) {
        let ended = self.shown();
        assert_eq!(ended.phase, "restoring", "{name}: {ended:?}");
        assert!(ended.journal_held, "{name}: {ended:?}");
        assert!(ended.reason_code.is_some(), "{name}: {ended:?}");
        let clock: super::super::super::OwnedClock = self.clock.clone();
        blocked(&self.deps.operations, &self.root, &clock);
    }
}

fn restored(ended: &Ended) -> usize {
    let report = ended.report.as_ref().unwrap();
    usize::try_from(report["files_restored"].as_u64().unwrap()).unwrap()
}

fn fault(
    primitive: MediaPrimitive,
    nth: usize,
    fault: impl FnOnce() -> std::io::Result<()> + Send + 'static,
) -> DispatchControl {
    DispatchControl {
        fault: Some((primitive, nth, Box::new(fault))),
        ..Default::default()
    }
}

/// Stops the second of the three with its file in place. Each recording's
/// folder is synced once with the file there, and once to settle it.
fn with_the_second_in_place(
    fault: impl FnOnce() -> std::io::Result<()> + Send + 'static,
) -> DispatchControl {
    self::fault(MediaPrimitive::ParentSync, 3, fault)
}

/// The same, once nothing is left to bring back.
fn with_the_last_settled(
    fault: impl FnOnce() -> std::io::Result<()> + Send + 'static,
) -> DispatchControl {
    self::fault(MediaPrimitive::ParentSync, 6, fault)
}

fn time_is_over(clock: &AdjustableClock) -> std::io::Result<()> {
    let time = 10_000 + 6 * 60 * 60 + 1;
    clock.0.store(time, std::sync::atomic::Ordering::SeqCst);
    Ok(())
}

fn system(code: i32) -> std::io::Error {
    std::io::Error::from_raw_os_error(code)
}

fn nothing_to_mend() {}

/// Nothing can be written there until it's mended.
fn locked_away(place: PathBuf, from: u32) -> Stop {
    let mode = |place: &Path, mode| {
        fs::set_permissions(place, fs::Permissions::from_mode(mode)).unwrap();
    };
    let shut = place.clone();
    let closes = with_the_second_in_place(move || {
        mode(&shut, from & 0o555);
        Ok(())
    });
    (closes, Box::new(move || mode(&place, from)))
}

/// As when the app is updated right then.
fn replace_tool(backup: &BringingBack, nth: usize) {
    let shell = "cp \"$here/restic\" \"$here/newer\" && mv \"$here/newer\" \"$here/restic\"";
    backup.restic.during("dump", nth, shell).unwrap();
}

#[test]
fn a_bring_back_that_stopped_lets_go_and_the_next_one_brings_the_rest() {
    // The code of the system's error, or the text that is there instead.
    enum Said {
        System(i32),
        Text(&'static str),
        Nothing,
    }
    use Said::{Nothing, System, Text};
    type Case = (&'static str, usize, Said, fn(&BringingBack) -> Stop);
    let cases: [Case; 15] = [
        (
            "the settings don't say how much must stay free",
            0,
            Text("archive configuration could not be read"),
            |backup| {
                let settings = backup.settings();
                let before = fs::read(&settings).unwrap();
                let mut without: Value = serde_json::from_slice(&before).unwrap();
                without["backup"]["offload"] = json!({"enabled":true});
                fs::write(&settings, serde_json::to_vec(&without).unwrap()).unwrap();
                let mend = move || fs::write(settings, before).unwrap();
                (DispatchControl::default(), Box::new(mend))
            },
        ),
        ("the disk is full", 2, System(28), |_| {
            let full = with_the_second_in_place(|| Err(system(28)));
            (full, Box::new(nothing_to_mend))
        }),
        (
            "the recording is being written to",
            1,
            Text("Repair(ClaimsUnavailable)"),
            |backup| {
                let written = backup.recording(2).join("audio.jsonl");
                let busy = hold_lock(&written, LockOptions::default()).unwrap();
                (DispatchControl::default(), Box::new(move || drop(busy)))
            },
        ),
        ("it's stopped", 2, Nothing, |backup| {
            let slot = Arc::clone(&backup.deps.operations);
            let stopped = with_the_second_in_place(move || {
                cancel(&slot);
                Ok(())
            });
            (stopped, Box::new(nothing_to_mend))
        }),
        (
            "its time is over",
            2,
            Text("the archive operation deadline was reached"),
            |backup| {
                let clock = Arc::clone(&backup.clock);
                (
                    with_the_second_in_place(move || time_is_over(&clock)),
                    Box::new(nothing_to_mend),
                )
            },
        ),
        ("a working folder stays", 2, System(16), |_| {
            // Two of them go for each recording.
            let stays = fault(MediaPrimitive::StageRemove, 3, || Err(system(16)));
            (stays, Box::new(nothing_to_mend))
        }),
        (
            "the day's marker can't be written",
            2,
            System(13),
            |backup| {
                let day = backup.journal.path().join("chronicle").join(DAY);
                locked_away(day.join("health"), 0o755)
            },
        ),
        ("its own record can't be written", 2, System(13), |backup| {
            let records = backup.health("restore-intents");
            fs::create_dir_all(&records).unwrap();
            locked_away(records, 0o755)
        }),
        (
            "the record of the day can't be written",
            2,
            System(13),
            |backup| locked_away(backup.health(&format!("{DAY}.jsonl")), 0o644),
        ),
        ("it's stopped after the last one", 3, Nothing, |_| {
            let stopped = DispatchControl {
                cut: Some(Cut::CancelBeforeFinish),
                ..Default::default()
            };
            (stopped, Box::new(nothing_to_mend))
        }),
        (
            "it's stopped as the last one is settled",
            3,
            Nothing,
            |backup| {
                let slot = Arc::clone(&backup.deps.operations);
                let stopped = with_the_last_settled(move || {
                    cancel(&slot);
                    Ok(())
                });
                (stopped, Box::new(nothing_to_mend))
            },
        ),
        (
            "its time is over as the last one is settled",
            3,
            Text("the archive operation deadline was reached"),
            |backup| {
                let clock = Arc::clone(&backup.clock);
                (
                    with_the_last_settled(move || time_is_over(&clock)),
                    Box::new(nothing_to_mend),
                )
            },
        ),
        ("its folder at the root stays", 3, System(5), |_| {
            let stays = fault(MediaPrimitive::CarrierRetirementRootSync, 1, || {
                Err(system(5))
            });
            (stays, Box::new(nothing_to_mend))
        }),
        (
            "the settings can't be read",
            1,
            Text("archive configuration could not be read"),
            |backup| {
                let settings = backup.settings();
                let before = fs::read(&settings).unwrap();
                let shell = format!("printf '{{' > '{}'", settings.display());
                backup.restic.during("dump", 2, &shell).unwrap();
                let mend = move || fs::write(settings, before).unwrap();
                (DispatchControl::default(), Box::new(mend))
            },
        ),
        (
            "the backup tool changed after the last read",
            2,
            Text("the installed archive tool changed"),
            |backup| {
                replace_tool(backup, 3);
                (DispatchControl::default(), Box::new(nothing_to_mend))
            },
        ),
    ];
    for (name, came_back, said, prepare) in cases {
        let backup = BringingBack::new();
        let (control, mend) = prepare(&backup);
        let ended = backup.bring_back(control);
        backup.assert_over(name, &ended);
        assert_eq!(backup.here().len(), came_back, "{name}: {ended:?}");
        assert_eq!(restored(&ended), came_back, "{name}: {ended:?}");
        let text = ended.error_text.as_deref();
        match said {
            System(code) => {
                let expected = system(code).to_string();
                assert!(
                    text.is_some_and(|text| text.ends_with(&expected)),
                    "{name}: {text:?}"
                );
            }
            Text(expected) => assert!(
                text.is_some_and(|text| text.contains(expected)),
                "{name}: {text:?}"
            ),
            Nothing => assert_eq!(text, None, "{name}"),
        }

        mend();
        assert_next_job_clears_up(&backup.root);
        let here = backup.here();
        if here.len() == RECORDINGS.len() {
            // The record says so too, so there's nothing to start.
            assert!(start(&backup.deps, None).is_err(), "{name}");
            continue;
        }
        let again = backup.bring_back(DispatchControl::default());
        assert_eq!(again.phase, "done", "{name}: {again:?}");
        assert_eq!(backup.here(), [1, 2, 3], "{name}");
        assert_eq!(restored(&again), 3 - here.len(), "{name}: {again:?}");
        assert_next_job_clears_up(&backup.root);
    }
}

/// Looked at before a download starts, so nothing of it is ever begun.
#[test]
fn no_room_for_what_is_missing_lets_go_and_has_a_reason_of_its_own() {
    let backup = BringingBack::with_sizes(|_| 1 << 60);
    let ended = backup.bring_back(DispatchControl::default());
    backup.assert_over("no room", &ended);
    let reason = ended.reason_code.as_deref();
    assert_eq!(reason, Some("insufficient_free_space"), "{ended:?}");
    assert_eq!((backup.here().len(), backup.restic.ran("dump")), (0, 0));
    assert_next_job_clears_up(&backup.root);
}

/// Not even one whose file was back already when it stopped.
#[test]
fn a_recording_deleted_after_a_stop_stays_deleted() {
    let backup = BringingBack::new();
    let ledger = backup.health(&format!("{DAY}.jsonl"));
    let (control, mend) = locked_away(ledger, 0o644);
    let ended = backup.bring_back(control);
    backup.assert_over("the record of the day can't be written", &ended);
    assert_eq!(backup.here(), [1, 2]);
    mend();
    // The next job is the delete, so it's the one that clears up.
    assert_next_job_clears_up(&backup.root);
    assert_eq!(backup.here(), [1, 2]);

    for recording in [2, 3] {
        fs::write(backup.recording(recording).join("tombstone.json"), b"{}").unwrap();
    }
    fs::remove_file(backup.recording(2).join(FILE)).unwrap();
    let again = backup.bring_back(DispatchControl::default());
    assert_eq!(backup.here(), [1], "{again:?}");
}

/// Its record still names a place that isn't the one it wrote to, so nothing of
/// it is touched and the next job refuses.
#[test]
fn a_folder_that_was_replaced_meanwhile_keeps_the_file_and_its_record() {
    let backup = BringingBack::new();
    let (control, mend) = locked_away(backup.health(&format!("{DAY}.jsonl")), 0o644);
    let ended = backup.bring_back(control);
    backup.assert_over("the record of the day can't be written", &ended);
    mend();
    let folder = backup.recording(2);
    let aside = backup.journal.path().join("aside");
    fs::rename(&folder, &aside).unwrap();
    fs::create_dir(&folder).unwrap();
    fs::copy(aside.join(FILE), folder.join(FILE)).unwrap();
    let records = || {
        fs::read_dir(backup.health("restore-intents"))
            .unwrap()
            .count()
    };
    let before = records();
    assert!(before > 0);

    let again = backup.bring_back(DispatchControl::default());
    backup.assert_let_go("the record names another folder", &again);
    assert_eq!(again.reason_code.as_deref(), Some("failed"), "{again:?}");
    let text = again.error_text.as_deref();
    assert!(
        text.is_some_and(|text| text.contains("unfinished backup or restore work")),
        "{again:?}"
    );
    assert_eq!((backup.here(), records()), (vec![1, 2], before));
}

/// One that may still have a child or thread at work, or whose lock is no
/// longer the one it took, is the only reason to keep the journal.
#[test]
fn a_bring_back_that_may_still_be_at_work_keeps_the_journal() {
    type Case = (&'static str, fn(&BringingBack) -> DispatchControl);
    let cases: [Case; 4] = [
        ("a child that opens the backup was lost", |_| {
            fault(MediaPrimitive::StageCreated, 1, || {
                lose_next_child();
                Ok(())
            })
        }),
        ("a child that reads was lost", |_| {
            fault(MediaPrimitive::StageCreated, 2, || {
                lose_next_child();
                Ok(())
            })
        }),
        ("it unwound with a recording open", |_| {
            with_the_second_in_place(|| panic!("with a recording open"))
        }),
        ("it unwound at its very end", |_| {
            fault(MediaPrimitive::CarrierRetirementRootSync, 1, || {
                panic!("while its folder at the root goes")
            })
        }),
    ];
    for (name, prepare) in cases {
        let backup = BringingBack::new();
        backup.bring_back(prepare(&backup));
        backup.assert_held(name);
    }

    let backup = BringingBack::new();
    let displaced = displace_lock(backup.journal.path());
    let displaced = fault(MediaPrimitive::CarrierRetirementRootSync, 1, displaced);
    let ended = backup.bring_back(displaced);
    assert!(ended.journal_held, "{ended:?}");
    assert_ne!(ended.phase, "done");
    assert!(operation::is_busy(&backup.deps.operations));
    assert_eq!(backup.here(), [1, 2, 3]);
}

/// A return nobody waits for any more is kept, and says nothing for its
/// successor.
#[test]
fn a_bring_back_that_was_replaced_never_lets_go() {
    let backup = BringingBack::new();
    let shown = backup.bring_back(DispatchControl {
        cut: Some(Cut::Stale),
        ..Default::default()
    });
    assert_eq!(shown.report, Some(json!({"replacement":true})));
    assert!(!shown.journal_held);
    let slot = &backup.deps.operations;
    assert_eq!(slot.lock().unwrap().archive.retained().count(), 1);
    let clock: super::super::super::OwnedClock = backup.clock.clone();
    blocked(slot, &backup.root, &clock);
}
