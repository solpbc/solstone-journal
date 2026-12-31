// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A stream's activities are written once its evidence has settled, on a
//! journal clock: segments arrive and are thought at set times, and every
//! file carries the time it was written.

use super::*;

mod experiences;

const DAY: &str = "20260813";
const MIDNIGHT: i64 = 1_786_579_200_000;
const MINUTE: i64 = 60_000;
const STREAM: &str = "watch";

fn at(hour: i64, minute: i64) -> i64 {
    MIDNIGHT + (hour * 60 + minute) * MINUTE
}

fn work() -> Value {
    serde_json::json!({"density":"active","content_type":"work","activity_summary":"work","facets":[{"facet":"work","level":"high","activity":"work"}]})
}

fn meeting() -> Value {
    serde_json::json!({"density":"active","content_type":"meeting","activity_summary":"meeting","facets":[{"facet":"work","level":"high","activity":"meeting"}]})
}

struct Bed {
    _dir: tempfile::TempDir,
    _roots: tempfile::TempDir,
    journal: std::path::PathBuf,
    talent_root: std::path::PathBuf,
    apps_root: std::path::PathBuf,
    recorder: Arc<Recorder>,
}

/// A journal in UTC with one facet and one activity talent; the window is on.
fn bed() -> Bed {
    bed_in("UTC")
}

/// The same journal, whose owner lives in `zone`.
fn bed_in(zone: &str) -> Bed {
    crate::settle::settle_at_once(false);
    let dir = tempdir().unwrap();
    let roots = tempdir().unwrap();
    let journal = dir.path().to_path_buf();
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        serde_json::json!({
            "identity": {"timezone": zone},
            "providers": {"active": {"provider": "openai", "model": "test-model"}},
        })
        .to_string(),
    )
    .unwrap();
    solstone_core_facets::create_facet(&journal, "work", "Work", "", "", "", None).unwrap();
    let (talent_root, apps_root) = talent_roots(
        roots.path(),
        &[(
            "participation",
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"json\",\"activities\":[\"work\"]\n}",
        )],
    );
    Bed {
        _dir: dir,
        _roots: roots,
        journal,
        talent_root,
        apps_root,
        recorder: Arc::new(Recorder::default()),
    }
}

impl Bed {
    fn context(&self, day: &str, now: i64) -> context::ThinkContext {
        let day_dir = day::create_day(&self.journal, day).unwrap();
        context::ThinkContext::new(&self.journal, day.to_owned(), day_dir, now)
            .unwrap()
            .with_boundary(self.recorder.clone())
            .with_talent_roots(self.talent_root.clone(), self.apps_root.clone())
    }

    fn segment(&self, day: &str, key: &str) -> std::path::PathBuf {
        self.journal
            .join("chronicle")
            .join(day)
            .join(STREAM)
            .join(key)
    }

    /// The segment arrives at `arrived`, is thought a minute later, and its
    /// live tail runs then.
    fn deliver(&self, day: &str, key: &str, sense: &Value, arrived: i64) {
        let dir = self.segment(day, key);
        fs::create_dir_all(dir.join("talents")).unwrap();
        let input = dir.join("audio.flac");
        fs::write(&input, b"audio").unwrap();
        set_ms(&input, arrived);
        let thought = arrived + MINUTE;
        let sense_path = dir.join("talents/sense.json");
        fs::write(&sense_path, serde_json::to_vec(sense).unwrap()).unwrap();
        set_ms(&sense_path, thought);
        let context = self.context(day, thought);
        let mut log = test_log(&context, "segment");
        segment::replay_activity_state(
            &context,
            &mut log,
            &[(key.to_owned(), Some(STREAM.to_owned()))],
            false,
            1,
            false,
            true,
        )
        .unwrap();
    }

    /// The supervisor's settle check at `now`.
    fn settle(&self, now: i64) {
        self.settle_on(DAY, now);
    }

    /// The same check, run on `today`.
    fn settle_on(&self, today: &str, now: i64) {
        let context = self.context(today, now);
        let mut log = test_log(&context, "settle");
        crate::settle::run(&context, &mut log, Some(STREAM), 1, false).unwrap();
    }

    /// Every record of the day: its ID and segments.
    fn records(&self, day: &str) -> Vec<(String, Vec<String>)> {
        solstone_core_facets::load_activity_records(&self.journal, "work", day, true)
            .unwrap()
            .into_iter()
            .map(|record| {
                (
                    record["id"].as_str().unwrap().to_owned(),
                    record["segments"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|segment| segment.as_str().unwrap().to_owned())
                        .collect(),
                )
            })
            .collect()
    }

    fn talent_requests(&self) -> usize {
        self.written_up().len()
    }

    /// The activities whose talent was asked for, in order.
    fn written_up(&self) -> Vec<String> {
        self.recorder
            .requests
            .lock()
            .unwrap()
            .iter()
            .filter(|request| request.name == "participation")
            .map(|request| {
                request.config["activity"]["id"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect()
    }
}

fn set_ms(path: &Path, ms: i64) {
    filetime::set_file_mtime(
        path,
        filetime::FileTime::from_unix_time(ms / 1000, ((ms % 1000) * 1_000_000) as u32),
    )
    .unwrap();
}

fn keys(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|key| (*key).to_owned()).collect()
}

/// Three live segments, then the seven that follow them relayed hours late,
/// newest first, three minutes apart: they span longer than the window, and
/// until the fifth arrives the stream shows a gap after the live three.
fn newest_first_backlog(bed: &Bed, check: &dyn Fn(&Bed, &str)) {
    for (key, arrived) in [
        ("090000_300", at(9, 6)),
        ("090500_300", at(9, 11)),
        ("091000_300", at(9, 16)),
    ] {
        bed.deliver(DAY, key, &work(), arrived);
    }
    for (key, arrived) in [
        ("094500_300", at(10, 30)),
        ("094000_300", at(10, 33)),
        ("093500_300", at(10, 36)),
        ("093000_300", at(10, 39)),
        ("092500_300", at(10, 42)),
        ("092000_300", at(10, 45)),
        ("091500_300", at(10, 48)),
    ] {
        bed.deliver(DAY, key, &work(), arrived);
        check(bed, key);
    }
}

#[test]
fn a_newest_first_backlog_across_a_gap_is_written_as_one_activity() {
    let bed = bed();
    newest_first_backlog(&bed, &|bed, key| {
        assert!(
            bed.records(DAY).is_empty(),
            "nothing is written once {key} is thought"
        );
    });
    // Once the backlog is in, nothing is written while the stream is not yet
    // quiet: the activity is still open.
    bed.settle(at(10, 55));
    assert!(bed.records(DAY).is_empty());
    // An hour after the stream went quiet, with no further segment, it is.
    bed.settle(at(11, 50));
    assert_eq!(
        bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&[
                "090000_300",
                "090500_300",
                "091000_300",
                "091500_300",
                "092000_300",
                "092500_300",
                "093000_300",
                "093500_300",
                "094000_300",
                "094500_300"
            ])
        )]
    );
    assert_eq!(bed.talent_requests(), 1);
}

/// With no window the same backlog writes the activity before its backlog
/// has arrived: the newest segment shows a gap the backlog is about to fill.
#[test]
fn with_no_window_the_backlog_is_written_before_it_has_arrived() {
    let bed = bed();
    crate::settle::settle_at_once(true);
    let first = std::cell::RefCell::new(None);
    newest_first_backlog(&bed, &|bed, _| {
        first.borrow_mut().get_or_insert_with(|| bed.records(DAY));
    });
    assert_eq!(
        first.into_inner().unwrap(),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300", "091000_300"])
        )]
    );
}

#[test]
fn a_lost_pending_file_restarts_the_clocks_and_drops_nothing() {
    let bed = bed();
    newest_first_backlog(&bed, &|_, _| {});
    fs::remove_dir_all(bed.journal.join("awareness/activity_settle")).unwrap();
    bed.settle(at(11, 50));
    assert_eq!(bed.records(DAY).len(), 1);
    assert_eq!(bed.records(DAY)[0].1.len(), 10);
}

#[test]
fn the_supervisor_is_told_when_the_next_check_is_due() {
    let bed = bed();
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    // The stream's open activity closes an hour after it goes quiet.
    assert!(crate::activity_settle_due(&bed.journal, at(10, 6)).is_empty());
    assert_eq!(
        crate::activity_settle_due(&bed.journal, at(10, 8)),
        [STREAM]
    );
    bed.settle(at(10, 8));
    assert_eq!(bed.records(DAY).len(), 1);
    assert!(crate::activity_settle_due(&bed.journal, i64::MAX).is_empty());
}

#[test]
fn a_backlog_of_the_previous_day_is_written_once_it_settles() {
    let bed = bed();
    let yesterday = "20260812";
    bed.deliver(DAY, "000500_300", &work(), at(0, 11));
    for (key, arrived) in [
        ("231000_300", at(8, 0)),
        ("230500_300", at(8, 2)),
        ("230000_300", at(8, 4)),
    ] {
        bed.deliver(yesterday, key, &work(), arrived);
        assert!(bed.records(yesterday).is_empty());
    }
    bed.settle(at(8, 11));
    assert_eq!(
        bed.records(yesterday),
        [(
            "work_230000_300".to_owned(),
            keys(&["230000_300", "230500_300", "231000_300"])
        )]
    );
}

#[test]
fn a_finished_days_last_activity_is_written_once_its_last_segment_settles() {
    let bed = bed();
    let yesterday = "20260812";
    // Thought at 23:59, so its activity is still open at midnight.
    bed.deliver(yesterday, "235500_300", &work(), at(0, -2));
    bed.settle(at(0, 0));
    assert!(bed.records(yesterday).is_empty());
    assert!(crate::activity_settle_holds_day(&bed.journal, yesterday));
    // Due five minutes after it was thought, not an hour.
    assert!(crate::activity_settle_due(&bed.journal, at(0, 3)).is_empty());
    assert_eq!(crate::activity_settle_due(&bed.journal, at(0, 4)), [STREAM]);
    // A segment sealed after midnight has arrived and is not yet thought: the
    // day is not finished until it has been quiet for the window.
    let straddler = bed.segment(yesterday, "235900_300");
    fs::create_dir_all(straddler.join("talents")).unwrap();
    fs::write(straddler.join("audio.flac"), b"audio").unwrap();
    set_ms(&straddler.join("audio.flac"), at(0, 2));
    bed.settle(at(0, 4));
    assert!(bed.records(yesterday).is_empty());
    assert_eq!(crate::activity_settle_due(&bed.journal, at(0, 7)), [STREAM]);
    bed.settle(at(0, 7));
    assert_eq!(
        bed.records(yesterday),
        [("work_235500_300".to_owned(), keys(&["235500_300"]))]
    );
    assert!(!crate::activity_settle_holds_day(&bed.journal, yesterday));
}

#[test]
fn a_day_stays_held_while_the_talents_of_what_was_written_there_run() {
    let bed = bed();
    let listed = crate::settle::list_publishing(
        &bed.journal,
        STREAM,
        std::collections::BTreeSet::from(["20260812".to_owned()]),
    )
    .unwrap();
    assert!(crate::activity_settle_holds_day(&bed.journal, "20260812"));
    assert!(!crate::activity_settle_holds_day(&bed.journal, DAY));
    fs::remove_file(&listed).unwrap();
    assert!(!crate::activity_settle_holds_day(&bed.journal, "20260812"));
    // Nothing written, nothing listed.
    assert!(
        crate::settle::list_publishing(&bed.journal, STREAM, std::collections::BTreeSet::new())
            .is_none()
    );
}

#[test]
fn continuous_capture_does_not_hold_back_an_activity_that_has_settled() {
    let bed = bed();
    let mut minute = 0;
    while minute <= 90 {
        let key = format!("{:02}{:02}00_300", 9 + minute / 60, minute % 60);
        let sense = if minute < 30 { work() } else { meeting() };
        bed.deliver(DAY, &key, &sense, at(9, minute + 6));
        minute += 5;
    }
    // The work activity ended at 09:41, when the second meeting segment was
    // thought, and has been written while capture went on. The first meeting
    // segment (09:30) peeled cleanly into the meeting span instead of bleeding
    // into work, so work keeps its six 09:00..=09:25 segments.
    let records = bed.records(DAY);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].0, "work_090000_300");
    assert_eq!(records[0].1.len(), 6);
    let written =
        solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, "work_090000_300")
            .unwrap()
            .unwrap();
    let settled_at = written["settled_at"].as_i64().unwrap();
    assert!(
        settled_at <= at(9, 56),
        "written {} min after 09:41",
        (settled_at - at(9, 41)) / MINUTE
    );
}

#[test]
fn a_record_written_before_this_publisher_is_never_extended_or_overlapped() {
    let bed = bed();
    // A fragment the earlier publisher wrote, under an ID the rebuilt
    // activity does not have.
    let mut seeded = Map::new();
    seeded.insert("id".to_owned(), Value::from("work_090500_300"));
    seeded.insert("activity".to_owned(), Value::from("work"));
    seeded.insert("facet".to_owned(), Value::from("work"));
    seeded.insert("stream".to_owned(), Value::from(STREAM));
    seeded.insert(
        "segments".to_owned(),
        serde_json::json!(["090500_300", "091000_300"]),
    );
    let _ =
        solstone_core_facets::append_activity_record(&bed.journal, "work", DAY, seeded).unwrap();
    let path = bed
        .journal
        .join(format!("facets/work/activities/{DAY}.jsonl"));
    let before = fs::read(&path).unwrap();
    for (key, arrived) in [
        ("090000_300", at(9, 6)),
        ("090500_300", at(9, 11)),
        ("091000_300", at(9, 16)),
    ] {
        bed.deliver(DAY, key, &work(), arrived);
    }
    bed.settle(at(11, 0));
    bed.settle(at(23, 59));
    assert_eq!(fs::read(&path).unwrap(), before);
    assert_eq!(bed.talent_requests(), 0);
}

#[test]
fn an_activity_this_publisher_wrote_grows_when_later_evidence_extends_it() {
    let bed = bed();
    // Two segments, a capture gap, then the stream's open activity.
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    bed.deliver(DAY, "090500_300", &work(), at(9, 11));
    bed.deliver(DAY, "093000_300", &work(), at(9, 36));
    bed.settle(at(9, 43));
    assert_eq!(
        bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300"])
        )]
    );
    assert_eq!(bed.talent_requests(), 1);
    // The gap's segments arrive two hours later and join both stretches into
    // one activity under the same ID.
    for (key, arrived) in [
        ("092500_300", at(11, 0)),
        ("092000_300", at(11, 1)),
        ("091500_300", at(11, 2)),
        ("091000_300", at(11, 3)),
    ] {
        bed.deliver(DAY, key, &work(), arrived);
    }
    bed.settle(at(12, 5));
    let records = bed.records(DAY);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].0, "work_090000_300");
    assert_eq!(records[0].1.len(), 7);
    let grown =
        solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, "work_090000_300")
            .unwrap()
            .unwrap();
    let edit = grown["edits"].as_array().unwrap().last().unwrap().clone();
    assert_eq!(edit["actor"], "activity");
    let mut fields = edit["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| field.as_str().unwrap())
        .collect::<Vec<_>>();
    fields.sort_unstable();
    assert_eq!(fields, ["active_entities", "level_avg", "segments"]);
    // Its talents read the new evidence.
    assert_eq!(bed.talent_requests(), 2);
}

#[test]
fn a_check_that_writes_nothing_logs_nothing() {
    let bed = bed();
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    bed.deliver(DAY, "090500_300", &work(), at(9, 11));
    bed.deliver(DAY, "093000_300", &work(), at(9, 36));
    for minute in [43, 44, 50, 59] {
        bed.settle(at(9, minute));
    }
    let detected = oplog_records(&bed.journal, DAY, "settle")
        .into_iter()
        .filter(|event| event["event"] == "activity.detected")
        .count();
    assert_eq!(detected, 1);
    assert_eq!(bed.records(DAY).len(), 1);
}

#[test]
fn a_burst_of_late_pieces_grows_an_activity_once() {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    bed.deliver(DAY, "091500_300", &work(), at(9, 21));
    bed.deliver(DAY, "092000_300", &idle, at(9, 26));
    bed.settle(at(9, 33));
    assert_eq!(bed.records(DAY)[0].1, keys(&["090000_300", "091500_300"]));
    assert_eq!(bed.talent_requests(), 1);
    // The two missing pieces arrive two minutes apart, long after.
    bed.deliver(DAY, "091000_300", &work(), at(11, 0));
    bed.deliver(DAY, "090500_300", &work(), at(11, 2));
    bed.settle(at(11, 10));
    assert_eq!(
        bed.records(DAY)[0].1,
        keys(&["090000_300", "090500_300", "091000_300", "091500_300"])
    );
    assert_eq!(bed.talent_requests(), 2, "one revision for the whole burst");
}

fn work_with(description: &str) -> Value {
    serde_json::json!({
        "density": "active",
        "content_type": "work",
        "activity_summary": description,
        "facets": [{"facet": "work", "level": "high", "activity": description}]
    })
}

#[test]
fn late_earlier_starting_segment_absorbs_settled_subset_and_preserves_owner_edits() {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    // Segments 09:05 and 09:10 settle first as work_090500_300.
    bed.deliver(DAY, "090500_300", &work_with("Reviewed PR."), at(9, 11));
    bed.deliver(DAY, "091000_300", &work_with("Merged PR."), at(9, 16));
    bed.deliver(DAY, "091500_300", &idle, at(9, 21));
    bed.settle(at(9, 28));
    assert_eq!(
        bed.records(DAY),
        [(
            "work_090500_300".to_owned(),
            keys(&["090500_300", "091000_300"])
        )]
    );

    // Owner edits title, details, and playback on the settled subset row.
    solstone_core_facets::update_activity_record(
        &bed.journal,
        "work",
        DAY,
        "work_090500_300",
        &Map::from_iter([
            ("title".to_owned(), Value::from("Release PR review")),
            (
                "details".to_owned(),
                Value::from("Owner note kept across fold"),
            ),
            ("playback".to_owned(), Value::Bool(true)),
        ]),
        "owner:update",
        "clarified span",
        "2026-08-13T09:30:00Z",
    )
    .unwrap()
    .unwrap();

    // Seed per-activity output directory, pending activity-work file, and
    // provenance receipt for the soon-to-be-absorbed row.
    let absorbed_dir = bed
        .journal
        .join(format!("facets/work/activities/{DAY}/work_090500_300"));
    fs::create_dir_all(&absorbed_dir).unwrap();
    fs::write(absorbed_dir.join("notes.md"), b"stale output").unwrap();
    let ctx = bed.context(DAY, at(9, 31));
    let _claim = crate::activity::enqueue(&ctx, "work_090500_300", "work", true).unwrap();
    drop(_claim);
    let prov = crate::segment::activity_provenance_path(&ctx, DAY, "work", "work_090500_300");
    assert!(prov.exists(), "initial settle wrote provenance receipt");
    assert!(
        crate::activity_work::snapshot_activity_work(&bed.journal, at(9, 32))
            .unfinished
            .iter()
            .any(|item| item.activity == "work_090500_300")
    );

    // Earlier-starting 09:00 arrives late and widens the span to [0900, 0905, 0910].
    bed.deliver(DAY, "090000_300", &work_with("Opened PR."), at(11, 0));
    bed.settle(at(11, 10));

    let records = bed.records(DAY);
    assert_eq!(
        records,
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300", "091000_300"])
        )]
    );
    let folded =
        solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, "work_090000_300")
            .unwrap()
            .unwrap();
    assert_eq!(folded["title"], "Release PR review");
    // Kept as the owner's, and known to have been written for the smaller one.
    let edits = folded["edits"].as_array().unwrap();
    assert_eq!(edits.last().unwrap()["carried_from"], "work_090500_300");
    assert!(!solstone_core_format::content::activity_field_own(
        &folded, "title"
    ));
    assert_eq!(folded["details"], "Owner note kept across fold");
    assert_eq!(folded["playback"], true);
    assert!(solstone_core_facets::activity_field_held(&folded, "title"));
    assert!(solstone_core_facets::activity_field_held(
        &folded, "details"
    ));
    assert!(solstone_core_facets::activity_field_held(
        &folded, "playback"
    ));
    assert!(!absorbed_dir.exists(), "absorbed outputs directory removed");
    assert!(!prov.exists(), "absorbed provenance receipt removed");
    let remaining_work = crate::activity_work::snapshot_activity_work(&bed.journal, at(11, 12));
    assert!(
        !remaining_work
            .unfinished
            .iter()
            .any(|item| item.activity == "work_090500_300"),
        "absorbed activity-work entry removed"
    );
    let queued = fs::read_dir(bed.journal.join("indexer/todo"))
        .unwrap()
        .filter_map(Result::ok)
        .filter_map(|entry| fs::read_to_string(entry.path()).ok())
        .collect::<Vec<_>>();
    assert!(
        queued
            .iter()
            .any(|entry| entry.contains(&format!("facets/work/activities/{DAY}.jsonl"))),
        "modified day JSONL queued for search reindex: {queued:?}"
    );
}

#[test]
fn gap_bridging_grows_earlier_updates_unheld_description_and_retires_later_subset() {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    // Two separate stretches separated by a >10m gap (09:10 end -> 09:25 start = 15m) both settle independently.
    bed.deliver(DAY, "090000_300", &work_with("Started parser."), at(9, 6));
    bed.deliver(DAY, "090500_300", &work_with("Drafted lexer."), at(9, 11));
    bed.deliver(DAY, "092500_300", &work_with("Added tests."), at(9, 31));
    bed.deliver(DAY, "093000_300", &work_with("Finished parser."), at(9, 36));
    bed.deliver(DAY, "093500_300", &idle, at(9, 41));
    bed.settle(at(9, 48));
    assert_eq!(
        bed.records(DAY),
        [
            (
                "work_090000_300".to_owned(),
                keys(&["090000_300", "090500_300"])
            ),
            (
                "work_092500_300".to_owned(),
                keys(&["092500_300", "093000_300"])
            ),
        ]
    );

    // Owner edits title on the earlier row and details on the later row.
    solstone_core_facets::update_activity_record(
        &bed.journal,
        "work",
        DAY,
        "work_090000_300",
        &Map::from_iter([("title".to_owned(), Value::from("Morning parser work"))]),
        "owner:update",
        "named span",
        "2026-08-13T09:50:00Z",
    )
    .unwrap()
    .unwrap();
    solstone_core_facets::update_activity_record(
        &bed.journal,
        "work",
        DAY,
        "work_092500_300",
        &Map::from_iter([
            ("title".to_owned(), Value::from("Later half title")),
            ("details".to_owned(), Value::from("Included edge cases")),
        ]),
        "owner:update",
        "added detail",
        "2026-08-13T09:51:00Z",
    )
    .unwrap()
    .unwrap();

    // Gap-bridging segments 09:10, 09:15, and 09:20 arrive late and join both stretches.
    bed.deliver(DAY, "091000_300", &work_with("Wired AST."), at(11, 0));
    bed.deliver(DAY, "091500_300", &work_with("Fixed borrow."), at(11, 1));
    bed.deliver(DAY, "092000_300", &work_with("Cleaned spans."), at(11, 2));
    bed.settle(at(11, 10));

    assert_eq!(
        bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&[
                "090000_300",
                "090500_300",
                "091000_300",
                "091500_300",
                "092000_300",
                "092500_300",
                "093000_300",
            ])
        )]
    );
    let grown =
        solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, "work_090000_300")
            .unwrap()
            .unwrap();
    // Target's own held title wins over the absorbed row's title.
    assert_eq!(grown["title"], "Morning parser work");
    // Unheld details from the absorbed row carry forward.
    assert_eq!(grown["details"], "Included edge cases");
    assert!(solstone_core_facets::activity_field_held(&grown, "details"));
    // Unheld description updates to the widened span's latest description.
    assert_eq!(grown["description"], "Finished parser.");
    let last_edit = grown["edits"].as_array().unwrap().last().unwrap();
    assert_eq!(last_edit["actor"], "activity");
    assert!(
        last_edit["fields"]
            .as_array()
            .unwrap()
            .iter()
            .any(|field| field == "description")
    );
}

#[test]
fn grow_preserves_owner_held_description_and_never_retires_other_streams() {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    // Another stream's settled row with the same subset segment stays untouched.
    let mut other_stream = Map::new();
    other_stream.insert("id".to_owned(), Value::from("work_phone_090500_300"));
    other_stream.insert("activity".to_owned(), Value::from("work"));
    other_stream.insert("facet".to_owned(), Value::from("work"));
    other_stream.insert("stream".to_owned(), Value::from("phone"));
    other_stream.insert("settled_at".to_owned(), Value::from(at(9, 20)));
    other_stream.insert("segments".to_owned(), serde_json::json!(["090500_300"]));
    let _ = solstone_core_facets::append_activity_record(&bed.journal, "work", DAY, other_stream)
        .unwrap();

    bed.deliver(DAY, "090000_300", &work_with("Initial."), at(9, 6));
    bed.deliver(DAY, "092000_300", &work_with("After gap."), at(9, 26));
    bed.deliver(DAY, "092500_300", &idle, at(9, 31));
    bed.settle(at(9, 38));

    solstone_core_facets::update_activity_record(
        &bed.journal,
        "work",
        DAY,
        "work_090000_300",
        &Map::from_iter([("description".to_owned(), Value::from("Owner description"))]),
        "owner:update",
        "held description",
        "2026-08-13T09:40:00Z",
    )
    .unwrap()
    .unwrap();

    bed.deliver(DAY, "090500_300", &work_with("Bridge 1."), at(11, 0));
    bed.deliver(DAY, "091000_300", &work_with("Bridge 2."), at(11, 1));
    bed.deliver(DAY, "091500_300", &work_with("Bridge 3."), at(11, 2));
    bed.settle(at(11, 10));

    let records = bed.records(DAY);
    assert!(
        records.iter().any(|(id, _)| id == "work_phone_090500_300"),
        "other stream's settled row stays untouched: {records:?}"
    );
    assert!(
        !records.iter().any(|(id, _)| id == "work_092000_300"),
        "same stream's absorbed subset row retired: {records:?}"
    );
    let grown =
        solstone_core_facets::get_activity_record(&bed.journal, "work", DAY, "work_090000_300")
            .unwrap()
            .unwrap();
    assert_eq!(grown["description"], "Owner description");
    assert_eq!(
        grown["segments"],
        serde_json::json!([
            "090000_300",
            "090500_300",
            "091000_300",
            "091500_300",
            "092000_300"
        ])
    );
}

/// The fold fixture: two segments settle as one activity, then a segment that
/// starts earlier arrives `late_by` after the day and the stream is checked.
/// Returns the day file's bytes before and after, and the talent requests
/// made by the late check.
fn late_earlier_segment(late_by: i64) -> (Bed, Vec<u8>, Vec<u8>, usize) {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    bed.deliver(DAY, "090500_300", &work_with("Reviewed PR."), at(9, 11));
    bed.deliver(DAY, "091000_300", &work_with("Merged PR."), at(9, 16));
    bed.deliver(DAY, "091500_300", &idle, at(9, 21));
    bed.settle(at(9, 28));
    let file = bed
        .journal
        .join(format!("facets/work/activities/{DAY}.jsonl"));
    let before = fs::read(&file).unwrap();
    let requests = bed.talent_requests();
    bed.deliver(
        DAY,
        "090000_300",
        &work_with("Opened PR."),
        at(11, 0) + late_by,
    );
    bed.settle(at(11, 10) + late_by);
    let after = fs::read(&file).unwrap();
    let made = bed.talent_requests() - requests;
    (bed, before, after, made)
}

#[test]
fn an_older_days_settled_activities_are_never_grown_folded_or_thought_again() {
    const DAYS: i64 = 24 * 60 * MINUTE;
    // Inside the last closed week the late segment still widens the activity.
    let (bed, before, after, _) = late_earlier_segment(3 * DAYS);
    assert_ne!(before, after);
    assert_eq!(
        bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300", "091000_300"])
        )]
    );

    // Past it, the day's file stays exactly as written and no talent runs.
    let (bed, before, after, made) = late_earlier_segment(10 * DAYS);
    assert_eq!(before, after);
    assert_eq!(made, 0);
    assert_eq!(
        bed.records(DAY),
        [(
            "work_090500_300".to_owned(),
            keys(&["090500_300", "091000_300"])
        )]
    );
    // Nothing is left to check there: the day is not looked at again.
    assert!(!crate::settle::holds_day(&bed.journal, DAY));
}

/// `day` at `hour:minute` on a clock in `zone`.
fn clock(zone: &str, day: &str, hour: i8, minute: i8) -> i64 {
    solstone_core_time::parse_day(day)
        .unwrap()
        .at(hour, minute, 0, 0)
        .in_tz(zone)
        .unwrap()
        .timestamp()
        .as_millisecond()
}

/// The last closed week is seven dates on the owner's calendar, also in the
/// week after a clock change, when seven dates are not 168 hours.
#[test]
fn a_late_recording_widens_the_seventh_closed_day_and_only_adds_to_the_eighth() {
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    let mut wrong = Vec::new();
    for (zone, today, hour, minute, seventh, eighth) in [
        ("UTC", "20260820", 11, 10, "20260813", "20260812"),
        ("America/Denver", "20260310", 0, 30, "20260303", "20260302"),
        ("America/Denver", "20261103", 23, 30, "20261027", "20261026"),
    ] {
        let now = clock(zone, today, hour, minute);
        for (day, widens) in [(seventh, true), (eighth, false)] {
            let bed = bed_in(zone);
            let on = |hour, minute| clock(zone, day, hour, minute);
            bed.deliver(day, "090500_300", &work(), on(9, 11));
            bed.deliver(day, "091000_300", &work(), on(9, 16));
            bed.deliver(day, "091500_300", &idle, on(9, 21));
            bed.settle_on(day, on(9, 28));
            let written = (
                "work_090500_300".to_owned(),
                keys(&["090500_300", "091000_300"]),
            );
            assert_eq!(
                bed.records(day),
                std::slice::from_ref(&written),
                "{zone} {day}"
            );
            let file = bed
                .journal
                .join(format!("facets/work/activities/{day}.jsonl"));
            let before = fs::read(&file).unwrap();
            let requests = bed.talent_requests();

            // One recording from just before that activity, one from hours after.
            bed.deliver(day, "090000_300", &work(), now - 12 * MINUTE);
            bed.deliver(day, "140000_300", &work(), now - 10 * MINUTE);
            bed.settle_on(today, now);

            let apart = ("work_140000_300".to_owned(), keys(&["140000_300"]));
            let expected = if widens {
                let widened = (
                    "work_090000_300".to_owned(),
                    keys(&["090000_300", "090500_300", "091000_300"]),
                );
                vec![widened, apart]
            } else {
                vec![written, apart]
            };
            // Only what is new or wider than it was is written up.
            let asked = expected
                .iter()
                .map(|(id, _)| id.clone())
                .filter(|id| id != "work_090500_300")
                .collect::<Vec<_>>();
            let mut found = bed.records(day);
            found.sort();
            let mut asked_for = bed.written_up().split_off(requests);
            asked_for.sort();
            let kept = fs::read(&file).unwrap().starts_with(&before);
            if found != expected || asked_for != asked || kept == widens {
                wrong.push(format!(
                    "{zone} {today} {hour:02}:{minute:02}, {day}: {found:?}, \
                     written up: {asked_for:?}, rows kept as written: {kept}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Yesterday is always checked, so an activity its last recording left open
/// is written even when what was pending is lost, whatever the clock did.
#[test]
fn yesterday_is_the_date_before_today_across_a_clock_change() {
    let zone = "America/Denver";
    let mut wrong = Vec::new();
    for (yesterday, today, hour, minute) in [
        ("20260308", "20260309", 0, 30),
        ("20261031", "20261101", 23, 30),
    ] {
        let bed = bed_in(zone);
        bed.deliver(
            yesterday,
            "235000_300",
            &work(),
            clock(zone, yesterday, 23, 56),
        );
        fs::remove_dir_all(bed.journal.join("awareness/activity_settle")).unwrap();
        assert!(bed.records(yesterday).is_empty());
        bed.settle_on(today, clock(zone, today, hour, minute));
        let found = bed.records(yesterday);
        if found != [("work_235000_300".to_owned(), keys(&["235000_300"]))] {
            wrong.push(format!("{today} {hour:02}:{minute:02}: {found:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn unsensed_interior_segment_never_bridges_and_holds_both_sides_including_open_tail() {
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});

    // Case A: Closed post-gap run (09:15 idle) with pending 09:05 interior segment
    // within LIVE_ORDER_HOLD_MS. Neither 09:00 nor 09:10 publishes early or bridges.
    let closed_bed = bed();
    closed_bed.deliver(DAY, "090000_300", &work_with("First errand."), at(9, 6));
    let mid = closed_bed.segment(DAY, "090500_300");
    fs::create_dir_all(mid.join("talents")).unwrap();
    fs::write(mid.join("audio.flac"), b"audio").unwrap();
    set_ms(&mid.join("audio.flac"), at(9, 11));
    closed_bed.deliver(DAY, "091000_300", &work_with("Second errand."), at(9, 16));
    closed_bed.deliver(DAY, "091500_300", &idle, at(9, 21));
    closed_bed.settle(at(9, 30));
    assert!(
        closed_bed.records(DAY).is_empty(),
        "both sides stay held while 0905 is pending: {:?}",
        closed_bed.records(DAY)
    );

    // When 09:05 finally senses as idle, both sides start their settle window
    // and publish as two distinct activities once SETTLE_WINDOW_MS elapses.
    let mid_sense = mid.join("talents/sense.json");
    fs::write(&mid_sense, serde_json::to_vec(&idle).unwrap()).unwrap();
    set_ms(&mid_sense, at(9, 31));
    closed_bed.settle(at(9, 40));
    closed_bed.settle(at(9, 46));
    assert_eq!(
        closed_bed.records(DAY),
        [
            ("work_090000_300".to_owned(), keys(&["090000_300"])),
            ("work_091000_300".to_owned(), keys(&["091000_300"])),
        ]
    );

    // Case B: Open-tail post-gap run (NO 09:15 idle). Even across supervisor idle
    // flush (after 5m) and QUIET_CLOSE_MS (1h), 09:10 stays held while 09:05 is
    // within LIVE_ORDER_HOLD_MS (2h); if 09:05 senses active, they merge into one.
    let tail_bed = bed();
    tail_bed.deliver(DAY, "090000_300", &work_with("Part one."), at(9, 6));
    let tail_mid = tail_bed.segment(DAY, "090500_300");
    fs::create_dir_all(tail_mid.join("talents")).unwrap();
    fs::write(tail_mid.join("audio.flac"), b"audio").unwrap();
    set_ms(&tail_mid.join("audio.flac"), at(9, 11));
    tail_bed.deliver(DAY, "091000_300", &work_with("Part two."), at(9, 16));
    // Supervisor idle flush after 5m: idle == true sets close_tail == true,
    // yet interior_gap_moving holds the bridged candidate while 09:05 is pending.
    let ctx_idle = tail_bed.context(DAY, at(9, 25));
    let mut log_idle = test_log(&ctx_idle, "settle");
    crate::settle::check(&ctx_idle, &mut log_idle, STREAM, true, false, 1).unwrap();
    assert!(
        tail_bed.records(DAY).is_empty(),
        "open tail must stay held across idle flush: {:?}",
        tail_bed.records(DAY)
    );
    // Past QUIET_CLOSE_MS (1h) but still inside LIVE_ORDER_HOLD_MS (2h): still held.
    tail_bed.settle(at(10, 20));
    assert!(
        tail_bed.records(DAY).is_empty(),
        "open tail must stay held across QUIET_CLOSE_MS while interior is <2h: {:?}",
        tail_bed.records(DAY)
    );
    // 09:05 now senses as active: all three merge into one activity on settle.
    tail_bed.deliver(DAY, "090500_300", &work_with("Bridge."), at(10, 25));
    tail_bed.settle(at(11, 35));
    assert_eq!(
        tail_bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300", "091000_300"])
        )]
    );
}

#[test]
fn leading_unsensed_location_only_tombstone_and_corrupt_sense_interior_cases() {
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});

    // 1. Leading unsensed segment does not latch a false split between 09:00 and 09:05.
    let leading_bed = bed();
    let lead = leading_bed.segment(DAY, "085500_300");
    fs::create_dir_all(lead.join("talents")).unwrap();
    fs::write(lead.join("audio.flac"), b"audio").unwrap();
    set_ms(&lead.join("audio.flac"), at(8, 56));
    leading_bed.deliver(DAY, "090000_300", &work_with("One."), at(9, 6));
    leading_bed.deliver(DAY, "090500_300", &work_with("Two."), at(9, 11));
    leading_bed.deliver(DAY, "091000_300", &idle, at(9, 16));
    // Past LIVE_ORDER_HOLD_MS for 08:55 -> 09:00 and 09:05 settle as ONE activity.
    leading_bed.settle(at(11, 30));
    assert_eq!(
        leading_bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "090500_300"])
        )]
    );

    // 2. Location-only interior segment does NOT split or stall for LIVE_ORDER_HOLD_MS.
    let loc_bed = bed();
    loc_bed.deliver(DAY, "090000_300", &work_with("Start."), at(9, 6));
    let loc_mid = loc_bed.segment(DAY, "090500_300");
    fs::create_dir_all(&loc_mid).unwrap();
    fs::write(
        loc_mid.join("location.jsonl"),
        b"{\"lat\":40.0,\"lon\":-105.0}\n",
    )
    .unwrap();
    set_ms(&loc_mid.join("location.jsonl"), at(9, 11));
    loc_bed.deliver(DAY, "091000_300", &work_with("Continue."), at(9, 16));
    loc_bed.deliver(DAY, "091500_300", &idle, at(9, 21));
    loc_bed.settle(at(9, 30));
    assert_eq!(
        loc_bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "091000_300"])
        )]
    );

    // 3. Deleted interior segment (tombstone.json) narrows without splitting or stalling 2h.
    let tomb_bed = bed();
    tomb_bed.deliver(DAY, "090000_300", &work_with("Start."), at(9, 6));
    let tomb_mid = tomb_bed.segment(DAY, "090500_300");
    fs::create_dir_all(&tomb_mid).unwrap();
    fs::write(tomb_mid.join("tombstone.json"), b"{}").unwrap();
    set_ms(&tomb_mid.join("tombstone.json"), at(9, 11));
    tomb_bed.deliver(DAY, "091000_300", &work_with("Continue."), at(9, 16));
    tomb_bed.deliver(DAY, "091500_300", &idle, at(9, 21));
    tomb_bed.settle(at(9, 30));
    assert_eq!(
        tomb_bed.records(DAY),
        [(
            "work_090000_300".to_owned(),
            keys(&["090000_300", "091000_300"])
        )]
    );

    // 4. Corrupt and semantically invalid interior sense.json hold consistently
    // across Pass 1 and Pass 2 (within LIVE_ORDER_HOLD_MS) without publishing
    // a bridged activity while repair/rethink can still resolve 09:05; once
    // 09:05 is replaced with idle sense, both sides publish cleanly as two
    // distinct activities.
    for bad_sense in [b"not valid json".as_slice(), b"{}".as_slice()] {
        let bad_bed = bed();
        bad_bed.deliver(DAY, "090000_300", &work_with("Before."), at(9, 6));
        let bad_mid = bad_bed.segment(DAY, "090500_300");
        fs::create_dir_all(bad_mid.join("talents")).unwrap();
        fs::write(bad_mid.join("audio.flac"), b"audio").unwrap();
        set_ms(&bad_mid.join("audio.flac"), at(9, 11));
        fs::write(bad_mid.join("talents/sense.json"), bad_sense).unwrap();
        set_ms(&bad_mid.join("talents/sense.json"), at(9, 12));
        bad_bed.deliver(DAY, "091000_300", &work_with("After."), at(9, 16));
        bad_bed.deliver(DAY, "091500_300", &idle, at(9, 21));
        // Pass 1 (within 2h): held consistently even before/during durable set-aside.
        bad_bed.settle(at(9, 30));
        assert!(bad_bed.records(DAY).is_empty());
        // Pass 2 (still within 2h): still held consistently.
        bad_bed.settle(at(9, 40));
        assert!(bad_bed.records(DAY).is_empty());
        // Once 09:05 resolves as idle, both sides settle as two distinct activities.
        let recovered = bad_mid.join("talents/sense.json");
        fs::write(&recovered, serde_json::to_vec(&idle).unwrap()).unwrap();
        set_ms(&recovered, at(9, 41));
        bad_bed.settle(at(9, 50));
        bad_bed.settle(at(9, 56));
        assert_eq!(
            bad_bed.records(DAY),
            [
                ("work_090000_300".to_owned(), keys(&["090000_300"])),
                ("work_091000_300".to_owned(), keys(&["091000_300"])),
            ]
        );
    }
}

/// The last of `STREAM`'s segments the saved activity state holds.
fn saved_segment(bed: &Bed) -> String {
    let path =
        solstone_core_system::activity_state::activity_state_path(&bed.journal, Some(STREAM));
    let state: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
    state["last_segment_key"].as_str().unwrap().to_owned()
}

#[test]
fn a_segment_that_never_gets_sense_does_not_hold_back_the_live_tail() {
    type Files<'a> = &'a [(&'a str, &'a str)];
    let kinds: [(&str, Files, bool); 5] = [
        ("still being thought", &[("audio.flac", "audio")], true),
        (
            "deleted",
            &[("tombstone.json", "{}"), ("audio.flac", "audio")],
            false,
        ),
        (
            "transactions",
            &[("transaction_rows.jsonl", "{\"payee\":\"CEDAR CAFE\"}\n")],
            false,
        ),
        (
            "location only",
            &[("location.jsonl", "{\"lat\":40.0,\"lon\":-105.0}\n")],
            false,
        ),
        (
            "unpublished glow",
            &[("glow.json", "{}"), ("glow-0.gwav", "voice")],
            false,
        ),
    ];
    let mut wrong = Vec::new();
    for (kind, files, holds) in kinds {
        let bed = bed();
        bed.deliver(DAY, "090000_300", &work(), at(9, 6));
        let between = bed.segment(DAY, "090500_300");
        fs::create_dir_all(&between).unwrap();
        for (name, text) in files {
            fs::write(between.join(name), text).unwrap();
            set_ms(&between.join(name), at(9, 11));
        }
        bed.deliver(DAY, "091000_300", &work(), at(9, 16));
        let expected = if holds { "090000_300" } else { "091000_300" };
        if saved_segment(&bed) != expected {
            wrong.push(kind);
        }
    }
    assert_eq!(wrong, Vec::<&str>::new());
}

#[test]
fn an_activity_whose_talents_were_never_queued_is_written_up_by_the_next_check() {
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    let bed = bed();
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    bed.deliver(DAY, "090500_300", &idle, at(9, 11));
    bed.deliver(DAY, "100000_300", &meeting(), at(10, 6));
    bed.deliver(DAY, "100500_300", &idle, at(10, 11));
    bed.settle(at(11, 30));
    let written = bed.records(DAY);
    assert_eq!(written.len(), 2, "{written:?}");
    assert_eq!(bed.written_up(), ["work_090000_300"]);
    let health = bed
        .journal
        .join("chronicle")
        .join(DAY)
        .join("health/talent-provenance/activity-inputs/work");
    let forget = || {
        let _ = fs::remove_dir_all(&health);
        let _ = fs::remove_dir_all(bed.journal.join("health/activity-work"));
    };
    let check = |now| {
        let context = bed.context(DAY, now);
        crate::settle::note(&context, STREAM, &[DAY]).unwrap();
        bed.settle(now);
    };
    // The check stopped after the activities were written and before their
    // talents were queued. The one no talent reads stays as it is.
    forget();
    check(at(11, 40));
    assert_eq!(bed.written_up(), ["work_090000_300", "work_090000_300"]);
    check(at(11, 50));
    assert_eq!(bed.talent_requests(), 2);
    // Work that was queued belongs to its own retry.
    forget();
    let context = bed.context(DAY, at(12, 0));
    drop(activity::enqueue(&context, "work_090000_300", "work", false).unwrap());
    assert!(crate::activity_work::has_work_record(&context, "work", "work_090000_300").unwrap());
    check(at(12, 0));
    assert_eq!(bed.talent_requests(), 2);
    assert_eq!(bed.records(DAY), written);
}

#[test]
fn an_activity_written_without_its_prompts_is_written_up_by_the_next_check() {
    let bed = bed();
    let idle = serde_json::json!({"density":"idle","content_type":"idle","facets":[]});
    bed.deliver(DAY, "090000_300", &work(), at(9, 6));
    bed.deliver(DAY, "090500_300", &idle, at(9, 11));
    let context = bed.context(DAY, at(11, 30));
    let mut log = test_log(&context, "settle");
    for _ in 0..2 {
        crate::settle::note(&context, STREAM, &[DAY]).unwrap();
        crate::settle::run(&context, &mut log, Some(STREAM), 1, true).unwrap();
        assert_eq!(bed.records(DAY).len(), 1);
        assert_eq!(bed.talent_requests(), 0);
    }
    crate::settle::note(&context, STREAM, &[DAY]).unwrap();
    bed.settle(at(11, 40));
    assert_eq!(bed.written_up(), ["work_090000_300"]);
}
