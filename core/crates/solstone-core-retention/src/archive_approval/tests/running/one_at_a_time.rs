// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! An approval with a backup check reads every file back first, then removes
//! one recording at a time.

use super::*;
use solstone_core_journal_io::activity::TeardownLease;

impl Running {
    fn remove_at(
        &self,
        checked: crate::review_context::CheckedReviewContext,
        hook: impl FnMut(ReviewedCheckpoint, &Path),
    ) -> OwnedReviewedArchiveRun {
        let (read, _finish) = self.read();
        let (today, now) = today_and_now();
        remove_reviewed_with_owned_archive_at(checked, read, today, now, hook)
    }

    fn still_there(&self) -> Vec<String> {
        self.groups
            .iter()
            .flat_map(|group| {
                group
                    .mark
                    .proposal
                    .names
                    .iter()
                    .filter(|name| group.segment.join(name).exists())
            })
            .cloned()
            .collect()
    }

    /// Originals may also go by age from now on. This is such a row.
    fn aged(&self, backed_up: &Mark, name: &str) -> Mark {
        let path = self.journal.path().join("config/journal.json");
        let mut config: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        config["retention"] = json!({"raw_media":"processed"});
        fs::write(path, serde_json::to_vec(&config).unwrap()).unwrap();
        let names = vec![name.to_owned()];
        Mark {
            id: MarkId::derive(RemovalClass::PolicyRawRelease, &backed_up.target, &names),
            class: RemovalClass::PolicyRawRelease,
            proposal: Proposal {
                bytes: 10,
                reason: "old enough".into(),
                names,
            },
            offload: None,
            ..backed_up.clone()
        }
    }

    /// Put these on the list, in this order, and choose them all.
    fn choose(&self, rows: &[Mark]) -> crate::review_context::CheckedReviewContext {
        self.save(rows);
        let ids = rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>();
        let context = crate::review_context::read_review_context(&self.root, &ids).unwrap();
        crate::review_context::check_review_context(Arc::clone(&self.root), &context).unwrap()
    }

    /// Every line of one recording's log.
    pub(super) fn events(&self, group: usize) -> Vec<serde_json::Value> {
        fs::read_to_string(self.groups[group].segment.join("events.jsonl"))
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    /// The class of each removal that's on record, in one recording's folder.
    fn recorded(&self, group: usize) -> Vec<(String, String)> {
        self.events(group)
            .iter()
            .filter(|event| event["event"] == "original_deleted")
            .map(|event| {
                let text = |key: &str| event[key].as_str().unwrap().to_owned();
                (text("name"), text("class"))
            })
            .collect()
    }

    /// The files whose upload is on record as one to depend on.
    fn noted(&self, group: usize) -> Vec<String> {
        self.events(group)
            .iter()
            .filter(|event| event["event"] == "original_offloading")
            .map(|event| event["name"].as_str().unwrap().to_owned())
            .collect()
    }
}

fn settled(run: OwnedReviewedArchiveRun) -> crate::remove_marked::ReviewedArchiveReport {
    let OwnedReviewedArchiveFinish::Settled(settled) = run.finish() else {
        panic!("a known end is held")
    };
    settled.into_parts().1
}

/// What each row says is gone, by name.
fn removed(outcome: &crate::Outcome) -> Vec<Vec<&str>> {
    outcome
        .targets
        .iter()
        .map(|row| {
            row.removed
                .iter()
                .map(|path| path.as_str().rsplit('/').next().unwrap())
                .collect()
        })
        .collect()
}

#[cfg(target_os = "linux")]
#[test]
fn approving_many_recordings_opens_no_more_files_than_approving_two() {
    let names = (0..8).map(|n| format!("{n}.flac")).collect::<Vec<_>>();
    let most_open = |count: usize| {
        let each = names[..count]
            .iter()
            .map(|name| vec![name.as_str()])
            .collect::<Vec<_>>();
        let running = Running::new(&each.iter().map(Vec::as_slice).collect::<Vec<_>>());
        // The fixture keeps each folder open. The approval's own is what counts.
        let root = running.root.canonical_path().to_owned();
        let before = crate::remove_marked::reviewed_tests::open_files(&root);
        let mut most = 0;
        let run = running.remove_at(running.checked(), |_, _| {
            most = most.max(crate::remove_marked::reviewed_tests::open_files(&root));
        });
        assert!(run.refusal().is_none(), "{:?}", run.refusal());
        assert!(running.still_there().is_empty());
        assert_eq!(settled(run).archive_reads().len(), count);
        most - before
    };
    let few = most_open(2);
    assert!(few > 5, "the count sees nothing: {few}");
    assert_eq!(few, most_open(8));
}

/// The copies are closed long before the end. What was read is still told.
#[test]
fn every_file_that_was_read_back_is_in_the_report() {
    let running = Running::new(&[&["first.flac", "second.flac"], &["third.flac"]]);
    let report = settled(running.remove());
    let read = report
        .archive_reads()
        .iter()
        .map(|read| {
            assert_eq!(read.digest().sha256, read.file().sha256);
            assert_eq!(read.cleanup(), Some(Cleanup::Complete));
            read.file().name.as_str()
        })
        .collect::<Vec<_>>();
    assert_eq!(read, ["first.flac", "second.flac", "third.flac"]);
    running.assert_no_copy_is_left();
}

/// The owner stops it, or its time is up, after the first of three. The first
/// is on record and off the list. The others are as they were, also the one
/// that would go by age, without a look at the backup.
#[test]
fn a_stop_after_some_removals_leaves_the_list_right() {
    for stop in Stop::BOTH {
        let running = Running::new(&[&["first.flac"], &["second.flac"], &["third.flac"]]);
        let [first, second, third] = running.marks().try_into().unwrap();
        let second = running.aged(&second, "second.flac");
        let checked = running.choose(&[first, second.clone(), third.clone()]);
        let limits = running.limits.clone();
        let mut stopped = false;
        let run = running.remove_at(checked, |step, _| {
            if step == ReviewedCheckpoint::AfterRaw && !stopped {
                limits.stop(stop);
                stopped = true;
            }
        });
        assert!(stopped);
        assert!(run.refusal().is_some(), "{stop:?}");
        assert_eq!(run.attempts().len(), 1, "{stop:?}");
        assert_eq!(running.still_there(), ["second.flac", "third.flac"]);
        assert_eq!(
            running.recorded(0),
            [("first.flac".into(), "offload_raw_release".into())]
        );
        assert_eq!(running.noted(0), ["first.flac"]);
        assert!(running.events(1).is_empty() && running.events(2).is_empty());
        assert!(
            matches!(run.mutation(), Some(Ok(BoundMutationOutcome::Published(_)))),
            "{stop:?}: {:?}",
            run.mutation()
        );
        let left = [second, third]
            .map(|mark| (mark.id.clone(), mark))
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        assert_eq!(running.register().marks, left, "{stop:?}");
        assert!(run.outcome().targets[0].post_commit_failure.is_none());
    }
}

/// The first recording changes between its check and its removal, so nothing
/// was touched. That's a refusal, and the list isn't written.
#[test]
fn a_refusal_at_the_first_recording_touches_nothing() {
    let running = Running::new(&[&["first.flac"], &["second.flac"]]);
    let before = running.before();
    let sidecar = sidecar(&running.groups[0].segment, "first.flac");
    let mut checked = 0;
    let run = running.remove_at(running.checked(), |step, _| {
        checked += usize::from(step == ReviewedCheckpoint::Hashed);
        if checked == 2 && step == ReviewedCheckpoint::Hashed {
            fs::write(&sidecar, transcript("first.flac", false)).unwrap();
        }
    });
    assert!(
        matches!(run.refusal(), Some(ReviewedRemovalRefusal::Changed)),
        "{:?}",
        run.refusal()
    );
    assert!(run.attempts().is_empty());
    running.assert_untouched(&before);
    let OwnedReviewedArchiveFinish::Held(held) = run.finish() else {
        panic!("a refusal that touched nothing settled")
    };
    let (_read, report) = held
        .release_refused()
        .unwrap_or_else(|_| panic!("a refusal that touched nothing is kept"));
    assert_eq!(
        removed(report.completed().outcome()),
        [Vec::<&str>::new(), vec![]]
    );
}

/// Three rows: one by age and one by backup for the same recording, with
/// another recording's row between them. Each says what became of its own.
#[test]
fn rows_of_one_recording_share_its_removal_and_keep_their_own_outcome() {
    for changes in ["nothing", "the other recording", "its second file"] {
        let running = Running::new(&[&["first.flac", "second.flac"], &["third.flac"]]);
        let [backed_up, other] = running.marks().try_into().unwrap();
        let aged = running.aged(&backed_up, "first.flac");
        let checked = running.choose(&[aged, other.clone(), backed_up.clone()]);
        let change = match changes {
            "nothing" => None,
            "the other recording" => Some(sidecar(&running.groups[1].segment, "third.flac")),
            _ => Some(sidecar(&running.groups[0].segment, "second.flac")),
        };
        let run = running.remove_at(checked, |step, path| {
            if step == ReviewedCheckpoint::AfterRaw
                && path.ends_with("first.flac")
                && let Some(change) = &change
            {
                fs::write(change, b"").unwrap();
            }
        });
        let by_age = ("first.flac".to_owned(), "policy_raw_release".to_owned());
        let by_backup = ("second.flac".to_owned(), "offload_raw_release".to_owned());
        let left = |outcome: &crate::Outcome| {
            outcome
                .targets
                .iter()
                .map(|row| row.not_removed.len())
                .collect::<Vec<_>>()
        };
        let listed = |rows: &[&Mark]| {
            rows.iter()
                .map(|row| (row.id.clone(), (*row).clone()))
                .collect::<BTreeMap<_, _>>()
        };
        match changes {
            "nothing" => {
                assert!(run.refusal().is_none(), "{:?}", run.refusal());
                assert_eq!(
                    removed(run.outcome()),
                    [["first.flac"], ["third.flac"], ["second.flac"]]
                );
                assert_eq!(left(run.outcome()), [0, 0, 0]);
                assert_eq!(running.recorded(0), [by_age, by_backup]);
                // The first went by age, and the backup is to keep it as well.
                assert_eq!(running.noted(0), ["first.flac", "second.flac"]);
                assert!(running.register().marks.is_empty());
            }
            "the other recording" => {
                assert_eq!(
                    removed(run.outcome()),
                    [vec!["first.flac"], vec![], vec!["second.flac"]]
                );
                assert_eq!(left(run.outcome()), [0, 1, 0]);
                assert_eq!(running.recorded(0), [by_age, by_backup]);
                assert_eq!(running.register().marks, listed(&[&other]));
            }
            _ => {
                assert_eq!(removed(run.outcome()), [vec!["first.flac"], vec![], vec![]]);
                assert_eq!(left(run.outcome()), [0, 1, 1]);
                assert_eq!(running.recorded(0), [by_age]);
                let plan = PlannedMarkMutation::remainder(&backed_up, &["second.flac".to_owned()])
                    .unwrap();
                let remainder = plan.replacement().unwrap();
                assert_eq!(running.register().marks, listed(&[&other, remainder]));
            }
        }
        let report = settled(run);
        assert_eq!(report.completed().refusal().is_some(), changes != "nothing");
        assert_eq!(report.archive_reads().len(), 3);
        // Whoever admitted it ends it from here. No other owner is left.
        assert!(TeardownLease::try_acquire(Arc::clone(&running.root)).is_ok());
    }
}

/// The line that says which upload a removal depends on goes first. A log that
/// ends in a line cut short can't take it, so nothing of that recording is
/// removed, now or the next time, and its offer is still the owner's to decline.
#[test]
fn a_recording_whose_log_cant_take_a_line_is_left_and_the_others_are_finished() {
    let running = Running::new(&[
        &["first.flac", "second.flac"],
        &["third.flac"],
        &["fourth.flac"],
    ]);
    let cut = "{\"tract\":\"retention\"";
    let log = running.groups[0].segment.join("events.jsonl");
    fs::write(&log, cut).unwrap();
    let before = running.groups[0].observed();
    let [kept, ..] = &running.marks()[..] else {
        panic!("three offers")
    };

    let run = running.remove();
    assert!(run.refusal().is_none(), "{:?}", run.refusal());
    assert_eq!(run.attempts().len(), 2);
    assert_eq!(running.still_there(), ["first.flac", "second.flac"]);
    let refused = &run.outcome().targets[0];
    assert!(refused.removed.is_empty());
    let reasons = |row: &crate::TargetOutcome| {
        let left = row.not_removed.iter();
        left.map(|left| left.reason.clone()).collect::<Vec<_>>()
    };
    let said = reasons(refused);
    assert_eq!(said, [crate::remove_marked::REVIEW_REFUSED; 2]);
    assert_eq!(
        removed(run.outcome()),
        [vec![], vec!["third.flac"], vec!["fourth.flac"]]
    );
    drop(settled(run));

    // The same offer again, by itself.
    let checked = running.choose(std::slice::from_ref(kept));
    let run = running.remove_at(checked, |_, _| {});
    assert!(run.attempts().is_empty());
    assert_eq!(reasons(&run.outcome().targets[0]), said);
    drop(run);
    assert_eq!(running.groups[0].observed(), before);
    assert_eq!(fs::read_to_string(&log).unwrap(), cut);
    let offers = running.register().marks;
    assert_eq!(offers.values().collect::<Vec<_>>(), [kept]);
    let checked = running.choose(std::slice::from_ref(kept));
    let declined = crate::mark_mutation::decline_reviewed(checked).unwrap();
    let applied = matches!(
        &declined,
        crate::mark_mutation::BoundMutationOutcome::Published(_)
    );
    assert!(applied, "{declined:?}");
    assert!(running.register().marks.is_empty());
}

/// It stops with the line saved and the file not yet touched. The line stays, so
/// nothing takes the upload for one that nobody needs.
#[test]
fn an_approval_that_stops_after_its_line_leaves_the_file_and_the_line() {
    let running = std::rc::Rc::new(Running::new(&[&["first.flac"]]));
    let raw = running.groups[0].segment.join("first.flac");
    let (then, file) = (std::rc::Rc::clone(&running), raw.clone());
    let mut steps = Vec::new();
    let (run, stopped) = run_with_media_hook(
        MediaPrimitive::BeforeRemovalClaim,
        move || {
            assert!(file.is_file());
            assert_eq!(then.noted(0), ["first.flac"]);
            Err(std::io::Error::other("stopped"))
        },
        || {
            running.remove_at(running.checked(), |step, _| {
                if step == ReviewedCheckpoint::BeforeNote {
                    steps.push(running.noted(0));
                }
            })
        },
    );
    assert!(stopped);
    assert_eq!(steps, [Vec::<String>::new()]);
    assert_eq!(run.outcome().removed_paths().count(), 0);
    assert!(raw.is_file());
    assert_eq!(running.noted(0), ["first.flac"]);
    assert!(running.recorded(0).is_empty());
}
