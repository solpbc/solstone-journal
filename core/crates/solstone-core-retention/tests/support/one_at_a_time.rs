// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An approval over several recordings checks them all first, then removes one
//! recording at a time. It never holds more than one of them open, and what it
//! did is on record whenever it stops.

use super::*;
use solstone_core_journal_io::activity::TeardownLease;
use solstone_core_journal_io::media::run_with_nth_media_hook;
use std::cell::RefCell;
use std::path::PathBuf;

/// Recordings with one original each, and one row for each on the list.
struct Several {
    f: Fixture,
    raws: Vec<PathBuf>,
}

/// Where a recording is in a list, when they're counted from 1.
fn place(recording: usize) -> usize {
    recording.checked_sub(1).unwrap()
}

impl Several {
    fn new(count: usize) -> Self {
        let mut f = Fixture::new();
        let mut raws = Vec::new();
        for recording in 1..=count {
            let target = crate::Target {
                dir: format!("prefix_07{recording:02}00_17_suffix"),
                ..f.target(false)
            };
            raws.push(f.raw(&target, "audio.flac", false));
            f.mark(target, &["audio.flac"], RemovalClass::PolicyRawRelease);
        }
        Self { f, raws }
    }

    fn run(&self, hook: impl FnMut(ReviewedCheckpoint, &Path)) -> ReviewedRemoval {
        self.f.with(self.f.checked(&self.f.marks), hook)
    }

    fn folder(&self, recording: usize) -> &Path {
        self.raws[place(recording)].parent().unwrap()
    }

    /// The recordings `found` is true for, counted from 1.
    fn which(&self, found: impl Fn(usize) -> bool) -> Vec<usize> {
        (1..=self.raws.len()).filter(|n| found(*n)).collect()
    }

    fn still_there(&self) -> Vec<usize> {
        self.which(|n| self.raws[place(n)].exists())
    }

    /// Those whose removal is on record in their own folder.
    fn recorded(&self) -> Vec<usize> {
        self.which(|n| {
            fs::read_to_string(self.folder(n).join("events.jsonl"))
                .is_ok_and(|events| events.lines().count() == 1)
        })
    }

    /// Those still on the list exactly as they were.
    fn listed(&self) -> Vec<usize> {
        let register = load_at_root(&self.f.root).unwrap();
        self.which(|n| {
            let mark = &self.f.marks[place(n)];
            register.marks.get(&mark.id) == Some(mark)
        })
    }

    /// Whether another job may have the journal now.
    fn free(&self) -> bool {
        TeardownLease::try_acquire(Arc::clone(&self.f.root)).is_ok()
    }
}

/// Which recording a checkpoint is about.
fn recording(path: &Path) -> usize {
    let folder = path.parent().unwrap().file_name().unwrap();
    folder.to_str().unwrap()[9..11].parse().unwrap()
}

fn reason(outcome: &Outcome, recording: usize) -> &str {
    let [left] = outcome.targets[place(recording)].not_removed.as_slice() else {
        panic!("{outcome:?}")
    };
    &left.reason
}

#[cfg(target_os = "linux")]
#[test]
fn approving_many_recordings_opens_no_more_files_than_approving_two() {
    let most_open = |count| {
        let several = Several::new(count);
        let root = several.f.root.canonical_path().to_owned();
        let mut most = 0;
        let run = several.run(|_, _| most = most.max(open_files(&root)));
        assert!(run.refusal().is_none(), "{:?}", run.refusal());
        assert!(several.still_there().is_empty());
        assert!(matches!(run.finish(), ReviewedRemovalFinish::Settled(_)));
        most
    };
    let few = most_open(2);
    assert!(few > 5, "the count sees nothing: {few}");
    assert_eq!(few, most_open(8));
}

/// All are checked before the first goes, and each is on record before the
/// next one is touched.
#[test]
fn an_approval_checks_them_all_and_then_works_on_one_at_a_time() {
    let several = Several::new(3);
    let steps = RefCell::new(Vec::new());
    let run = several.run(|step, path| {
        steps.borrow_mut().push(match step {
            ReviewedCheckpoint::Hashed => {
                assert_eq!(several.still_there(), [1, 2, 3]);
                ("checked", recording(path))
            }
            ReviewedCheckpoint::BeforeRaw => {
                assert_eq!(several.recorded().len(), recording(path) - 1);
                ("next", recording(path))
            }
            ReviewedCheckpoint::BeforeNote => ("note", recording(path)),
            ReviewedCheckpoint::AfterRaw => ("gone", recording(path)),
            ReviewedCheckpoint::BeforeBookkeeping => return,
            ReviewedCheckpoint::BeforeFinalCas => {
                assert_eq!(several.recorded(), [1, 2, 3]);
                assert_eq!(several.listed(), [1, 2, 3]);
                ("list", 0)
            }
        });
    });
    assert!(run.refusal().is_none());
    assert_eq!(
        steps.into_inner(),
        [
            ("checked", 1),
            ("checked", 2),
            ("checked", 3),
            ("next", 1),
            ("note", 1),
            ("gone", 1),
            ("next", 2),
            ("note", 2),
            ("gone", 2),
            ("next", 3),
            ("note", 3),
            ("gone", 3),
            ("list", 0),
        ]
    );
    assert!(several.listed().is_empty());
}

/// Something changes the second recording after its check, or keeps it busy.
/// It stays, and so does the one after it. The first is on record.
#[test]
fn a_recording_that_is_not_as_checked_stays_and_ends_the_run() {
    type Change = fn(&Several) -> Option<solstone_core_segment::output_attempt::OutputClaims>;
    let cases: [(&str, Change); 7] = [
        ("written over in place", |several| {
            fs::write(&several.raws[1], b"RAW").unwrap();
            None
        }),
        ("another original with the same bytes", |several| {
            fs::rename(&several.raws[1], several.f.path("aside.flac")).unwrap();
            fs::write(&several.raws[1], b"raw").unwrap();
            None
        }),
        ("another folder with the same files", |several| {
            let folder = several.folder(2);
            let aside = several.f.path("aside");
            fs::rename(folder, &aside).unwrap();
            fs::create_dir(folder).unwrap();
            for entry in fs::read_dir(&aside).unwrap() {
                let entry = entry.unwrap();
                fs::rename(entry.path(), folder.join(entry.file_name())).unwrap();
            }
            None
        }),
        ("a new file beside it", |several| {
            fs::write(several.folder(2).join("new.flac"), b"raw").unwrap();
            None
        }),
        ("deleted by the owner", |several| {
            fs::write(several.folder(2).join("tombstone.json"), b"{}").unwrap();
            None
        }),
        ("moved away", |several| {
            fs::rename(several.folder(2), several.f.path("aside")).unwrap();
            None
        }),
        ("something is writing to it", |several| {
            Some(
                solstone_core_segment::output_attempt::OutputClaims::discover(
                    several.folder(2),
                    LockOptions {
                        timeout: Duration::ZERO,
                        ..LockOptions::default()
                    },
                )
                .unwrap(),
            )
        }),
    ];
    for (case, change) in cases {
        let several = Several::new(3);
        let mut claims = None;
        let run = several.run(|step, path| {
            if step == ReviewedCheckpoint::AfterRaw && recording(path) == 1 {
                claims = change(&several);
            }
        });
        assert!(run.refusal().is_some(), "{case}");
        assert_eq!(run.attempts().len(), 1, "{case}");
        assert_eq!(run.outcome().removed_paths().count(), 1, "{case}");
        assert_eq!(reason(run.outcome(), 2), REVIEW_REFUSED, "{case}");
        assert_eq!(reason(run.outcome(), 3), REVIEW_HALTED, "{case}");
        assert!(run.outcome().halted.is_some(), "{case}");
        assert!(several.raws[2].exists(), "{case}");
        assert_eq!(
            several.raws[1].exists(),
            case != "moved away",
            "{case}: it's gone"
        );
        assert_eq!(several.recorded(), [1], "{case}");
        assert!(run.attempts()[0].marker().unwrap().is_ok(), "{case}");
        assert_eq!(several.listed(), [2, 3], "{case}");
        drop(claims);
        // What became of each one is known, so nothing is held for it.
        let ReviewedRemovalFinish::Settled(report) = run.finish() else {
            panic!("{case}: held")
        };
        assert!(report.completed().refusal().is_some(), "{case}");
        assert!(several.free(), "{case}");
    }
}

/// The folder that holds the day's marker is another one than was checked.
#[test]
fn another_health_folder_than_the_checked_one_ends_the_run_before_anything_goes() {
    let several = Several::new(2);
    let health = several.f.path(&crate::layout::day_health_rel("20260701"));
    let run = several.run(|step, path| {
        if step == ReviewedCheckpoint::Hashed && recording(path) == 2 {
            fs::rename(&health, several.f.path("aside")).unwrap();
            fs::create_dir(&health).unwrap();
        }
    });
    assert!(matches!(
        run.refusal(),
        Some(ReviewedRemovalRefusal::Changed)
    ));
    assert!(run.attempts().is_empty());
    assert_eq!(several.still_there(), [1, 2]);
    assert_eq!(several.listed(), [1, 2]);
    assert_eq!(reason(run.outcome(), 1), REVIEW_REFUSED);
    assert_eq!(reason(run.outcome(), 2), REVIEW_HALTED);
    assert!(matches!(run.finish(), ReviewedRemovalFinish::Settled(_)));
    assert!(several.free());
}

/// It changes after the last look at the folder. The removal compares the
/// original with what the first check saw, so it still stays.
#[test]
fn an_original_written_over_right_before_its_removal_stays() {
    let several = Several::new(3);
    let raw = several.raws[1].clone();
    let written = raw.clone();
    // The first folder made is the approval's own, then one for each removal.
    let (run, happened) = run_with_nth_media_hook(
        MediaPrimitive::StageCreated,
        3,
        move || fs::write(written, b"RAW"),
        || several.run(|_, _| {}),
    );
    assert!(happened);
    assert_eq!(fs::read(&raw).unwrap(), b"RAW");
    assert_eq!(run.outcome().removed_paths().count(), 1);
    assert_eq!(run.attempts().len(), 2);
    assert_ne!(
        run.attempts()[1].native().receipt().effect,
        RemovalEffect::Deleted
    );
    assert_eq!(several.still_there(), [2, 3]);
    assert_eq!(several.recorded(), [1]);
    assert_eq!(reason(run.outcome(), 3), REVIEW_HALTED);
}

/// The owner says "keep" for one that's still to come.
#[test]
fn a_row_that_left_the_list_is_never_removed() {
    let several = Several::new(3);
    let run = several.run(|step, path| {
        if step == ReviewedCheckpoint::AfterRaw && recording(path) == 1 {
            let mut register = load_at_root(&several.f.root).unwrap();
            register.marks.remove(&several.f.marks[1].id).unwrap();
            fs::write(
                several.f.path("health/retention-marks.json"),
                serde_json::to_vec(&register).unwrap(),
            )
            .unwrap();
        }
    });
    assert_eq!(several.still_there(), [2, 3]);
    assert_eq!(several.recorded(), [1]);
    assert_eq!(run.outcome().removed_paths().count(), 1);
    // Only something outside the journal can do this, so the list isn't
    // written again: the one that went is still on it, and the report says so.
    assert!(run.mutation().unwrap().is_err());
    assert!(run.outcome().targets[0].post_commit_failure.is_some());
}

/// A removal that can't be put on record ends the run. The ones before it are
/// in order, the ones after it untouched.
#[test]
fn a_removal_that_cannot_be_recorded_is_the_last_one() {
    let several = Several::new(3);
    let run = several.run(|step, path| {
        if step == ReviewedCheckpoint::AfterRaw && recording(path) == 2 {
            fs::create_dir(several.folder(2).join("events.jsonl")).unwrap();
        }
    });
    assert_eq!(several.still_there(), [3]);
    assert_eq!(several.recorded(), [1]);
    assert_eq!(run.attempts().len(), 2);
    assert_eq!(reason(run.outcome(), 3), REVIEW_HALTED);
    assert!(run.outcome().targets[1].post_commit_failure.is_some());
    let register = load_at_root(&several.f.root).unwrap();
    assert_eq!(register.marks.len(), 2);
    assert!(matches!(
        register.marks[&several.f.marks[1].id].state,
        MarkState::Failed(_)
    ));
    assert_eq!(several.listed(), [3]);
    assert!(run.outcome().halted.is_some());
    assert!(matches!(run.finish(), ReviewedRemovalFinish::Held(_)));

    // When it was the last one anyway, nothing was left because of it.
    let several = Several::new(2);
    let run = several.run(|step, path| {
        if step == ReviewedCheckpoint::AfterRaw && recording(path) == 2 {
            fs::create_dir(several.folder(2).join("events.jsonl")).unwrap();
        }
    });
    assert!(several.still_there().is_empty());
    assert_eq!(several.recorded(), [1]);
    assert!(run.outcome().targets[1].post_commit_failure.is_some());
    assert!(run.outcome().halted.is_none(), "{:?}", run.outcome());
}

/// Something else has the day's marker for a moment. That's no reason to stop.
#[test]
fn a_busy_day_marker_is_waited_for() {
    let several = Several::new(2);
    let health = FlatDirectory::open(
        &several.f.root,
        Path::new(&crate::layout::day_health_rel("20260701")),
    )
    .unwrap();
    let mut busy = None;
    let run = several.run(|step, _| {
        if step == ReviewedCheckpoint::BeforeBookkeeping && busy.is_none() {
            let held = acquire_existing_parent_lock_bound(
                &health,
                OsStr::new("stream.updated.lock"),
                Duration::ZERO,
                Duration::ZERO,
            )
            .unwrap();
            busy = Some(std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(200));
                drop(held);
            }));
        }
    });
    busy.unwrap().join().unwrap();
    assert!(run.refusal().is_none(), "{:?}", run.refusal());
    assert!(several.still_there().is_empty());
    assert!(several.listed().is_empty());
    assert!(matches!(run.finish(), ReviewedRemovalFinish::Settled(_)));
}

/// An answer the owner gives while an approval works gets its turn when the
/// list is up to date, and finds its row gone.
#[test]
fn a_keep_waits_until_the_approval_is_on_the_list() {
    let several = Several::new(3);
    let keep = several.f.checked(&several.f.marks[2..]);
    let health = FlatDirectory::open(&several.f.root, Path::new("health")).unwrap();
    let mut keep = Some(keep);
    let mut waiting = None;
    let mut looks = 0;
    let run = several.run(|step, _| {
        if step == ReviewedCheckpoint::Hashed {
            return;
        }
        // Nobody else gets the list from the first removal to the last write.
        looks += 1;
        assert!(
            acquire_existing_parent_lock_bound(
                &health,
                OsStr::new("retention-marks.json.lock"),
                Duration::ZERO,
                Duration::ZERO,
            )
            .is_err(),
            "{step:?}"
        );
        if let Some(keep) = keep.take() {
            waiting = Some(std::thread::spawn(move || {
                crate::mark_mutation::decline_reviewed(keep)
            }));
        }
    });
    assert_eq!(looks, 3 * 4 + 1);
    assert!(run.refusal().is_none());
    assert!(waiting.unwrap().join().unwrap().is_err());
    assert!(several.still_there().is_empty());
    assert!(load_at_root(&several.f.root).unwrap().marks.is_empty());
    assert!(matches!(
        run.mutation(),
        Some(Ok(BoundMutationOutcome::Published(_)))
    ));
}
