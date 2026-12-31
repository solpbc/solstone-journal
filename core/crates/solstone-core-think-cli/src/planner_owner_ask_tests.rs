// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Work discovery for the owner's asks to think a corrected day again.

use super::*;
use solstone_core_system::owner_ask::{self, AskedActivity};
use solstone_core_system::queue::{ProcessState, ProcessStateProbe, TaskQueueOptions};

struct NoProcesses;
impl ProcessStateProbe for NoProcesses {
    fn state(&self, _: u32) -> ProcessState {
        panic!("unready fixture must not launch")
    }
}

fn queue(journal: &Path) -> TaskQueue {
    TaskQueue::new(TaskQueueOptions {
        #[cfg(windows)]
        read_file_grants: Vec::new(),
        journal_root: journal.into(),
        cap_resolver: Arc::new(solstone_core_system::cap::DefaultCapResolver::default()),
        process_state_probe: Arc::new(NoProcesses),
        queue_sink: None,
        process_sink: None,
        ready: false,
        before_deadline_commit: None,
        child_environment: BTreeMap::new(),
        task_binary: None,
    })
}

fn journal() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("config")).unwrap();
    std::fs::write(
        root.path().join("config/journal.json"),
        serde_json::json!({
            "identity": {"timezone": "UTC"},
            "providers": {"active": {"provider": "local", "model": "fixture"}}
        })
        .to_string(),
    )
    .unwrap();
    root
}

fn days_ago(days: i64) -> String {
    solstone_core_time::day_key(
        jiff::Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date()
            .checked_sub(jiff::Span::new().days(days))
            .unwrap(),
    )
}

/// A recorded, sensed segment and a reading activity over it.
fn activity(root: &Path, day: &str, id: &str, key: &str) -> AskedActivity {
    let segment = root.join("chronicle").join(day).join("notes").join(key);
    std::fs::create_dir_all(segment.join("talents")).unwrap();
    std::fs::write(
        segment.join("audio.jsonl"),
        "{\"start\":\"00:00:01\",\"text\":\"Read about the garden.\"}\n",
    )
    .unwrap();
    std::fs::write(
        segment.join("talents/sense.json"),
        r#"{"density":"active","content_type":"reading","facets":[]}"#,
    )
    .unwrap();
    let _ = solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None);
    let _ = solstone_core_facets::append_activity_record(
        root,
        "work",
        day,
        serde_json::json!({"id": id, "activity": "reading", "facet": "work", "stream": "notes", "segments": [key]})
            .as_object()
            .unwrap()
            .clone(),
    )
    .unwrap();
    AskedActivity {
        facet: "work".into(),
        activity: id.into(),
    }
}

/// Segments sensed and thought on their current input, as a closed day's are.
fn thought(root: &Path, day: &str, keys: &[&str]) {
    use solstone_core_journal_io::{
        JournalRoot,
        operational_log::{OplogFormat, create_oplog_at},
    };
    use std::io::Write;
    let mut log = create_oplog_at(
        JournalRoot::open(root).unwrap(),
        "think",
        "segment",
        OplogFormat::Jsonl,
        &solstone_core_time::at_offset(
            solstone_core_time::parse_day(day)
                .unwrap()
                .at(12, 0, 0, 0)
                .to_zoned_datetime(jiff::tz::TimeZone::UTC)
                .unwrap()
                .timestamp(),
            jiff::tz::Offset::UTC,
        ),
    )
    .unwrap();
    let sensed = jiff::Timestamp::now().as_millisecond() + 3_600_000;
    for key in keys {
        let segment = root.join("chronicle").join(day).join("notes").join(key);
        std::fs::create_dir_all(&segment).unwrap();
        std::fs::write(
            segment.join("audio.jsonl"),
            "{\"start\":\"00:00:01\",\"text\":\"A meeting about a garden.\"}\n",
        )
        .unwrap();
        let row = serde_json::json!({"event":"sense.complete","ts":sensed,"mode":"segment","stream":"notes","segment":key,"density":"idle"});
        writeln!(log, "{row}").unwrap();
    }
}

/// Each thought segment's saved outputs published, so the day is ready.
fn published(root: &Path, day: &str, keys: &[&str]) {
    for key in keys {
        let segment = root.join("chronicle").join(day).join("notes").join(key);
        let newest = solstone_core_system_health::newest_segment_input_ms(&segment).unwrap();
        solstone_core_system::segment_publication::publish(root, &segment, newest, |_, _| Ok(()))
            .unwrap();
    }
}

fn work_record(root: &Path, day: &str, asked: &AskedActivity) -> PathBuf {
    use sha2::{Digest, Sha256};
    let identity = crate::ActivityRetry {
        day: day.into(),
        facet: asked.facet.clone(),
        activity: asked.activity.clone(),
    };
    root.join("health/activity-work").join(format!(
        "{:x}.json",
        Sha256::digest(serde_json::to_vec(&identity).unwrap())
    ))
}

fn edit_record(path: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    let mut record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    edit(&mut record);
    std::fs::write(path, record.to_string()).unwrap();
}

fn briefing(root: &Path, day: &str) -> daily_coverage::UnitCoverage {
    daily_coverage::read_daily_coverage(root, day)
        .unwrap()
        .units
        .into_iter()
        .find(|unit| unit.identity.name == "morning_briefing")
        .expect("the briefing is a daily unit")
}

/// A briefing accepted at `revision`, its last attempt left as `status`.
fn accept_briefing(
    root: &Path,
    day: &str,
    revision: &str,
    committed_at_ms: i64,
    status: solstone_core_journal_io::DailyUnitStatus,
) {
    let unit = briefing(root, day);
    let mut record = solstone_core_journal_io::DailyUnitRecord::new(
        unit.identity.clone(),
        revision,
        &unit.contract_digest,
    );
    record.status = status;
    record.accepted = Some(solstone_core_journal_io::AcceptedDailyResult {
        evidence_revision: revision.into(),
        contract_digest: unit.contract_digest.clone(),
        status: solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
        packet_digest: Some("a".repeat(64)),
        generated_result: Some(serde_json::json!({"response": "done", "output": "done"})),
        receipts: Vec::new(),
        committed_at_ms,
    });
    solstone_core_journal_io::save_daily_unit_record(root, &record).unwrap();
}

fn asks(root: &Path) -> Vec<owner_ask::OwnerAsk> {
    owner_ask::read(root).unwrap().into_values().collect()
}

fn inventory(root: &Path) -> WorkInventory {
    solstone_core_system::work_inventory::read(root)
        .unwrap()
        .unwrap()
}

fn daily_for(plan: &[(String, WorkBand)], day: &str) -> bool {
    plan.iter().any(|(reference, _)| {
        reference == &format!("supervisor-work-{day}-daily")
            || reference.starts_with(&format!("supervisor-retry-daily-{day}-"))
    })
}

/// Every task one pass would hand the queue, in rank order, with its band.
fn plan(root: &Path, queue: &TaskQueue) -> Vec<(String, WorkBand)> {
    let backlog = reconcile_pass(root, queue, &AtomicBool::new(false), false).unwrap();
    backlog
        .offered
        .iter()
        .map(|task| {
            (
                task.request.reference.clone(),
                task.request.priority.unwrap().band,
            )
        })
        .collect()
}

fn without(plan: &[(String, WorkBand)], reference: &str) -> Vec<(String, WorkBand)> {
    plan.iter()
        .filter(|(r, _)| r != reference)
        .cloned()
        .collect()
}

fn activity_reference(day: &str, asked: &AskedActivity) -> String {
    let unit = Unit::Activity {
        day: day.into(),
        facet: asked.facet.clone(),
        activity: asked.activity.clone(),
        talent: "activity".into(),
    };
    format!("supervisor-activity-{day}-{}", unit.id().unwrap())
}

#[cfg(feature = "full-tests")]
#[test]
fn an_experience_ask_is_ranked_and_started_until_its_own_story_is_current() {
    let root = journal();
    let journal = root.path();
    let day = "20260304";
    activity(journal, day, "reading_100000", "100000_300");
    assert!(
        solstone_core_system_health::day_unpublished_segments(journal, day)
            .unwrap()
            .is_none()
    );
    let exp = owner_ask::AskedExperience {
        facet: "work".into(),
        anchor_day: day.into(),
        experience_id: "exp_garden".into(),
    };
    let dir = journal.join("facets/work/experiences");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("20260304.jsonl");
    let write_story = |composed_at: Option<&str>| {
        std::fs::write(
            &file,
            serde_json::json!({
                "id": exp.experience_id, "primary_facet": exp.facet, "anchor_day": day,
                "started_at": "2026-03-04 10:00", "ended_at": "2026-03-04 11:00",
                "activities": [
                    {"day":day, "id":"missing", "stream":"notes", "facet":"home"},
                    {"day":day, "id":"reading_100000", "stream":"old_stream_name"}
                ],
                "composed_at": composed_at
            })
            .to_string(),
        )
        .unwrap();
    };
    let asked_at = "2026-03-05T00:00:00Z"
        .parse::<jiff::Timestamp>()
        .unwrap()
        .as_millisecond();
    write_story(None);
    let record = |when| {
        owner_ask::record_experiences(journal, day, std::slice::from_ref(&exp), None, when).unwrap()
    };
    let first = record(asked_at);
    let queue = queue(journal);
    let offered = || {
        reconcile_pass(journal, &queue, &AtomicBool::new(false), false)
            .unwrap()
            .offered
    };
    std::fs::write(&file, b"{").unwrap();
    assert!(
        offered()
            .iter()
            .all(|t| !t.request.reference.starts_with("supervisor-owner-exp-"))
    );
    assert!(
        owner_ask::read(journal).unwrap()[&first.id]
            .experiences
            .contains(&exp)
    );
    write_story(None);
    let task = offered()
        .into_iter()
        .find(|t| {
            t.request
                .cmd
                .as_wire()
                .iter()
                .any(|arg| arg == "--experience")
        })
        .unwrap();
    let owed = || still_owed(journal, &task, None, &|| Ok(())).unwrap();
    assert!(
        owed(),
        "the story can run while daily work waits for a segment"
    );
    write_story(Some("2026-03-05T00:00:00Z"));
    assert!(!owed(), "a story just composed satisfies the queued ask");
    let second = record(asked_at + 1);
    assert!(owed(), "a newer ask wants a new composition");
    owner_ask::update(journal, &second.id, |_| Some(None)).unwrap();
    assert!(!owed());
    assert!(
        offered()
            .iter()
            .all(|t| t.request.reference != task.request.reference)
    );
    assert!(!owner_ask::read(journal).unwrap().contains_key(&first.id));
    write_story(None);
    assert!(!owed(), "a stale queue entry alone cannot request a story");
    let orphan = owner_ask::record_experiences(
        journal,
        day,
        std::slice::from_ref(&exp),
        Some("detect"),
        asked_at + 2,
    )
    .unwrap();
    assert!(!crate::owner_asks::asked_days(journal, true).contains_key(day));
    assert!(crate::owner_asks::asked_days(journal, false).contains_key(day));
    let manual = record(asked_at + 3);
    assert!(crate::owner_asks::asked_days(journal, true).contains_key(day));
    owner_ask::update(journal, &manual.id, |_| Some(None)).unwrap();
    let sources = journal.join("facets/work/activities/20260304.jsonl");
    std::fs::write(&sources, b"{").unwrap();
    assert!(still_owed(journal, &task, None, &|| Ok(())).is_err());
    let _ = offered();
    assert!(owner_ask::read(journal).unwrap().contains_key(&orphan.id));
    std::fs::write(
        &sources,
        br#"{"id":"reading_100000","segments":["invalid"]}"#,
    )
    .unwrap();
    assert!(!owed(), "composition needs a segment with a usable time");
    std::fs::remove_file(sources).unwrap();
    assert!(
        !owed(),
        "a stored reference cannot compose a missing activity"
    );
    for _ in 0..2 {
        assert!(
            offered()
                .iter()
                .all(|t| t.request.reference != task.request.reference)
        );
    }
    assert!(!owner_ask::read(journal).unwrap().contains_key(&orphan.id));
}

#[test]
fn an_ask_runs_exactly_its_activity_in_band_two_as_a_full_refresh() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let sibling = activity(root.path(), &day, "reading_100000_300", "100000_300");
    let elsewhere = activity(
        root.path(),
        &days_ago(91),
        "reading_090000_300",
        "090000_300",
    );
    let queue = queue(root.path());
    let before = plan(root.path(), &queue);
    owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), false, 1).unwrap();
    let after = plan(root.path(), &queue);
    let reference = activity_reference(&day, &asked);
    assert!(
        after.contains(&(reference.clone(), WorkBand::Waiting)),
        "{after:?}"
    );
    assert_eq!(without(&after, &reference), before);
    let record: serde_json::Value =
        serde_json::from_slice(&std::fs::read(work_record(root.path(), &day, &asked)).unwrap())
            .unwrap();
    assert_eq!(record["refresh"], true);
    assert!(!work_record(root.path(), &day, &sibling).exists());
    assert!(!work_record(root.path(), &days_ago(91), &elsewhere).exists());
    assert_eq!(asks(root.path())[0].seeded, BTreeSet::from([asked]));
}

#[test]
fn an_asked_day_with_its_activity_work_queued_is_owner_work_until_it_leaves() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert!(owner_days_in_queue(root.path(), &queue, true).is_empty());
    owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), true, 1).unwrap();
    plan(root.path(), &queue);
    assert!(queue.contains_reference(&activity_reference(&day, &asked)));
    assert_eq!(
        owner_days_in_queue(root.path(), &queue, true),
        BTreeSet::from([(day, None)])
    );
    queue.replace_discovered(Vec::new());
    assert!(owner_days_in_queue(root.path(), &queue, true).is_empty());
}

#[test]
fn an_ask_on_today_keeps_today_in_band_one_and_adds_no_daily_work() {
    let root = journal();
    let day = days_ago(0);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let queue = queue(root.path());
    let before = plan(root.path(), &queue);
    owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), true, 1).unwrap();
    let after = plan(root.path(), &queue);
    let reference = activity_reference(&day, &asked);
    assert!(
        after.contains(&(reference.clone(), WorkBand::Now)),
        "{after:?}"
    );
    assert_eq!(without(&after, &reference), before);
    assert!(
        before.iter().all(|(_, band)| *band == WorkBand::Now),
        "{before:?}"
    );
}

#[test]
fn a_journal_without_asks_plans_exactly_as_with_the_ask_reader_disabled() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300", "100000_300"]);
    activity(
        root.path(),
        &days_ago(3),
        "reading_090000_300",
        "090000_300",
    );
    let queue = queue(root.path());
    let without_file = plan(root.path(), &queue);
    let report = inventory(root.path());
    assert!(report.owner_asks.is_none());
    assert!(
        !report
            .unreadable
            .iter()
            .any(|e| e.starts_with("owner asks:"))
    );
    crate::owner_asks::READER_DISABLED.with(|disabled| disabled.set(true));
    let disabled = plan(root.path(), &queue);
    crate::owner_asks::READER_DISABLED.with(|disabled| disabled.set(false));
    assert_eq!(without_file, disabled);
    assert!(daily_for(&without_file, &day));
}

#[test]
fn a_damaged_or_newer_store_plans_as_none_and_is_reported() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let queue = queue(root.path());
    let none = plan(root.path(), &queue);
    for bytes in [
        "{".to_owned(),
        serde_json::json!({"version": owner_ask::STORE_VERSION + 1, "asks": {}}).to_string(),
    ] {
        std::fs::write(root.path().join("health/owner-asks.json"), &bytes).unwrap();
        assert_eq!(plan(root.path(), &queue), none);
        let report = inventory(root.path());
        assert!(report.owner_asks.unwrap().unreadable);
        assert!(
            report
                .unreadable
                .iter()
                .any(|e| e.starts_with("owner asks:"))
        );
        assert!(!owner_ask::thawed(root.path(), &day));
        assert!(matches!(
            owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), true, 1),
            Err(owner_ask::AskError::Unreadable(_))
        ));
        assert!(!work_record(root.path(), &day, &asked).exists());
        assert_eq!(
            std::fs::read_to_string(root.path().join("health/owner-asks.json")).unwrap(),
            bytes
        );
    }
}

#[test]
fn the_day_waits_for_its_asked_activity_however_its_work_stands() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300", "100000_300"]);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let queue = queue(root.path());
    assert!(daily_for(&plan(root.path(), &queue), &day));
    owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), true, 1).unwrap();
    let record = work_record(root.path(), &day, &asked);
    let activity_task = activity_reference(&day, &asked);
    // The seeding pass, and the next one before the queue has run anything.
    for _ in 0..2 {
        let plan = plan(root.path(), &queue);
        assert!(plan.iter().any(|(r, _)| *r == activity_task), "{plan:?}");
        assert!(!daily_for(&plan, &day), "{plan:?}");
    }
    assert!(queue.contains_reference(&activity_task));
    assert!(
        inventory(root.path())
            .holds
            .iter()
            .any(|hold| hold.day == day && hold.reason == "owner_ask_activities")
    );
    // Its talents dispatched and running.
    edit_record(&record, |r| {
        r["uses"] = serde_json::json!({"participation": "1"})
    });
    assert!(!daily_for(&plan(root.path(), &queue), &day));
    // A failure that reached no endpoint waits out its backoff, so the
    // activity is not even offered; the day still waits.
    edit_record(&record, |r| {
        r["uses"] = serde_json::json!({});
        r["attempts"] = serde_json::json!(1);
        r["next_attempt_ms"] = serde_json::json!(i64::MAX);
    });
    let waiting = plan(root.path(), &queue);
    assert!(
        !waiting.iter().any(|(r, _)| *r == activity_task),
        "{waiting:?}"
    );
    assert!(!daily_for(&waiting, &day));
    // Parked work no longer holds the day.
    edit_record(&record, |r| r["parked"] = r["remaining"].clone());
    assert!(daily_for(&plan(root.path(), &queue), &day));
    // Nor does work that finished; its daily work then passes admission.
    std::fs::remove_file(&record).unwrap();
    let backlog = reconcile_pass(root.path(), &queue, &AtomicBool::new(false), false).unwrap();
    assert!(
        backlog
            .offered
            .iter()
            .any(|task| task.request.reference == format!("supervisor-work-{day}-daily")),
        "{:?}",
        backlog
            .offered
            .iter()
            .map(|t| &t.request.reference)
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_frozen_briefing_regenerates_while_thawed_and_freezes_again_once_current() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    accept_briefing(
        root.path(),
        &day,
        "earlier evidence",
        1,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    let frozen = briefing(root.path(), &day);
    assert!(frozen.state.is_current());
    assert_eq!(
        frozen.earlier_version,
        Some(daily_coverage::AcceptedReuse::FrozenBriefing)
    );
    // An ask without a thaw leaves it frozen.
    let plain = activity(root.path(), &day, "reading_090000_300", "090000_300");
    owner_ask::record(root.path(), &day, &[plain], false, 1).unwrap();
    assert!(briefing(root.path(), &day).state.is_current());
    // A thaw makes it owed, and it stays owed through a pass.
    owner_ask::record(root.path(), &day, &[], true, 2).unwrap();
    assert!(briefing(root.path(), &day).state.is_owed());
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert!(asks(root.path()).iter().any(|a| a.thaw && !a.thaw_done));
    // A briefing committed after the ask from an older packet is still owed.
    accept_briefing(
        root.path(),
        &day,
        "a packet prepared before the ask",
        jiff::Timestamp::now().as_millisecond(),
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    plan(root.path(), &queue);
    assert!(briefing(root.path(), &day).state.is_owed());
    assert!(asks(root.path()).iter().any(|a| a.thaw && !a.thaw_done));
    // Accepted at the current evidence: the thaw ends and the day freezes again.
    let current = briefing(root.path(), &day).evidence_revision;
    accept_briefing(
        root.path(),
        &day,
        &current,
        jiff::Timestamp::now().as_millisecond(),
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    std::fs::remove_dir_all(root.path().join("health/activity-work")).unwrap();
    plan(root.path(), &queue);
    assert!(asks(root.path()).iter().all(|a| !a.thaw || a.thaw_done));
    assert!(!owner_ask::thawed(root.path(), &day));
    thought(root.path(), &day, &["100000_300"]);
    let later = briefing(root.path(), &day);
    assert_ne!(later.evidence_revision, current);
    assert_eq!(
        later.earlier_version,
        Some(daily_coverage::AcceptedReuse::FrozenBriefing)
    );
}

#[test]
fn an_unchanged_or_capped_briefing_ends_the_thaw() {
    for capped in [false, true] {
        let root = journal();
        let day = days_ago(90);
        thought(root.path(), &day, &["090000_300"]);
        let current = briefing(root.path(), &day).evidence_revision;
        if capped {
            accept_briefing(
                root.path(),
                &day,
                "earlier evidence",
                1,
                solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            );
            let unit = briefing(root.path(), &day);
            let mut record =
                solstone_core_journal_io::load_daily_unit_record(root.path(), &unit.identity)
                    .unwrap()
                    .unwrap();
            record.evidence_revision = current.clone();
            record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
            record.reason_code = Some("model_not_found".into());
            record.failure_count = 1;
            solstone_core_journal_io::save_daily_unit_record(root.path(), &record).unwrap();
        } else {
            accept_briefing(
                root.path(),
                &day,
                &current,
                1,
                solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
            );
        }
        let ask = owner_ask::record(root.path(), &day, &[], true, 2).unwrap();
        let queue = queue(root.path());
        let plan = plan(root.path(), &queue);
        assert!(!daily_for(&plan, &day), "{plan:?}");
        // The week page for that long-ended week is absent, so the step ends
        // and the finished ask is removed.
        assert!(!owner_ask::read(root.path()).unwrap().contains_key(&ask.id));
        let progress = inventory(root.path()).owner_asks.unwrap();
        assert_eq!(progress.thaw_capped, u64::from(capped));
        assert_eq!(progress.week_unfinished.get("page_absent"), Some(&1));
        assert!(!owner_ask::thawed(root.path(), &day));
    }
}

#[test]
fn a_later_ask_still_holding_activities_keeps_an_earlier_thaw_open() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    let current = briefing(root.path(), &day).evidence_revision;
    accept_briefing(
        root.path(),
        &day,
        &current,
        1,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    let a = owner_ask::record(root.path(), &day, &[], true, 2).unwrap();
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), false, 3).unwrap();
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert!(!owner_ask::read(root.path()).unwrap()[&a.id].thaw_done);
    // The asked activity's work finishes; then the briefing is accepted.
    std::fs::remove_file(work_record(root.path(), &day, &asked)).unwrap();
    let current = briefing(root.path(), &day).evidence_revision;
    accept_briefing(
        root.path(),
        &day,
        &current,
        jiff::Timestamp::now().as_millisecond(),
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    plan(root.path(), &queue);
    assert!(!owner_ask::read(root.path()).unwrap().contains_key(&a.id));
}

#[test]
fn a_thawed_briefing_after_a_capped_attempt_retries_once_through_its_retry() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    published(root.path(), &day, &["090000_300"]);
    accept_briefing(
        root.path(),
        &day,
        "evidence zero",
        1,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    let unit = briefing(root.path(), &day);
    let mut record = solstone_core_journal_io::load_daily_unit_record(root.path(), &unit.identity)
        .unwrap()
        .unwrap();
    record.evidence_revision = "evidence one".into();
    record.status = solstone_core_journal_io::DailyUnitStatus::Capped;
    record.reason_code = Some("schema_invalid".into());
    record.failure_count = 3;
    solstone_core_journal_io::save_daily_unit_record(root.path(), &record).unwrap();
    let retry = |plan: &[(String, WorkBand)]| {
        plan.iter()
            .filter(|(r, _)| r.starts_with(&format!("supervisor-retry-daily-{day}-")))
            .count()
    };
    let queue = queue(root.path());
    assert_eq!(retry(&plan(root.path(), &queue)), 0);
    owner_ask::record(root.path(), &day, &[], true, 2).unwrap();
    let thawed = plan(root.path(), &queue);
    assert_eq!(retry(&thawed), 1, "{thawed:?}");
    assert!(thawed.iter().any(|(r, band)| r.starts_with("supervisor-retry-daily-") && *band == WorkBand::Waiting));
    let after = solstone_core_journal_io::load_daily_unit_record(root.path(), &unit.identity)
        .unwrap()
        .unwrap();
    assert_eq!(after.failure_count, 3);
    assert_eq!(after.evidence_revision, "evidence one");
    assert_eq!(
        after.status,
        solstone_core_journal_io::DailyUnitStatus::Capped
    );
}

#[test]
fn a_catchup_backoff_holds_the_day_only_when_earned_after_the_ask() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    let fingerprint =
        solstone_core_system::catchup::read_raw_input_fingerprint(root.path(), &day).unwrap();
    let backoff = |last_attempt_at: f64| {
        std::fs::create_dir_all(root.path().join("health")).unwrap();
        std::fs::write(
            root.path().join("health/catchup-state.json"),
            serde_json::json!({"version": 1, "entries": {format!("{day}:daily-catchup"): {
                "day": day, "command_kind": "daily-catchup", "last_attempt_at": last_attempt_at,
                "next_retry_at": 1e12, "fingerprint": fingerprint, "reason_code": "daily_failed"
            }}})
            .to_string(),
        )
        .unwrap();
    };
    let queue = queue(root.path());
    backoff(1000.0);
    assert!(!daily_for(&plan(root.path(), &queue), &day));
    owner_ask::record(root.path(), &day, &[], true, 1_000_001).unwrap();
    assert!(daily_for(&plan(root.path(), &queue), &day));
    backoff(1001.0);
    assert!(!daily_for(&plan(root.path(), &queue), &day));
}

/// A request to process a day, whether made as one or left by an unsuccessful
/// rebuild, waives only the retry wait the day earned before it. A day it
/// cannot finish, such as one whose last owed units conflict with the owner,
/// then rests on its own wait instead of running again as each run ends.
#[test]
fn a_process_request_waives_only_the_retry_wait_earned_before_it() {
    let root = journal();
    let day = days_ago(90);
    thought(root.path(), &day, &["090000_300"]);
    let fingerprint =
        solstone_core_system::catchup::read_raw_input_fingerprint(root.path(), &day).unwrap();
    let backoff = |last_attempt_at: f64| {
        std::fs::create_dir_all(root.path().join("health")).unwrap();
        std::fs::write(
            root.path().join("health/catchup-state.json"),
            serde_json::json!({"version": 1, "entries": {format!("{day}:daily-catchup"): {
                "day": day, "command_kind": "daily-catchup", "last_attempt_at": last_attempt_at,
                "next_retry_at": 1e12, "fingerprint": fingerprint, "reason_code": "daily_catchup_failed"
            }}})
            .to_string(),
        )
        .unwrap();
    };
    let after_the_request = || jiff::Timestamp::now().as_second() as f64 + 60.0;
    let queue = queue(root.path());
    backoff(1000.0);
    assert!(!daily_for(&plan(root.path(), &queue), &day));

    // Owed-only: the request runs the day once past its earlier wait.
    work_intent::register(root.path(), &day, false).unwrap();
    assert!(daily_for(&plan(root.path(), &queue), &day));
    // That run left the day owed: the request stays, and the day rests.
    backoff(after_the_request());
    assert!(!daily_for(&plan(root.path(), &queue), &day));
    assert!(!work_intent::read(root.path()).unwrap()[&day].from_scratch);
    // A resting day no longer takes every turn from an older requested day.
    let older = days_ago(91);
    thought(root.path(), &older, &["090000_300"]);
    work_intent::register(root.path(), &older, false).unwrap();
    let planned = plan(root.path(), &queue);
    assert!(daily_for(&planned, &older));
    assert!(!daily_for(&planned, &day));

    // A rebuild that did not finish becomes the same request, and rests the same way.
    backoff(1000.0);
    let rebuild = work_intent::register(root.path(), &day, true).unwrap();
    let lease = work_intent::claim_from_scratch(root.path(), &day, &rebuild.id).unwrap();
    work_intent::finish_from_scratch(root.path(), &day, &rebuild.id, false).unwrap();
    drop(lease);
    let demoted = work_intent::read(root.path()).unwrap()[&day].clone();
    assert_eq!(demoted.id, rebuild.id);
    assert_eq!(demoted.state, work_intent::IntentState::Queued);
    assert!(!demoted.from_scratch);
    assert!(daily_for(&plan(root.path(), &queue), &day));
    backoff(after_the_request());
    assert!(!daily_for(&plan(root.path(), &queue), &day));

    // A request saved by an earlier build carries no time, and waives nothing.
    let path = root.path().join("health/work-intent.json");
    edit_record(&path, |store| {
        store["days"][&day]
            .as_object_mut()
            .unwrap()
            .remove("asked_at_ms");
    });
    backoff(1000.0);
    assert!(!daily_for(&plan(root.path(), &queue), &day));
}

#[test]
fn owner_intents_leave_asks_alone_and_hold_them_until_they_end() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let ask = owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), true, 1).unwrap();
    let store = || std::fs::read(root.path().join("health/owner-asks.json")).unwrap();
    let saved = store();
    work_intent::register(root.path(), &day, false).unwrap();
    assert_eq!(store(), saved);
    let rebuild = work_intent::register(root.path(), &day, true).unwrap();
    assert_eq!(store(), saved);
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert_eq!(owner_ask::read(root.path()).unwrap()[&ask.id], ask);
    assert!(!work_record(root.path(), &day, &asked).exists());
    let waiting = |reason: &str| {
        inventory(root.path())
            .owner_asks
            .unwrap()
            .pending
            .iter()
            .any(|p| p.id == ask.id && p.waiting_on == reason)
    };
    assert!(waiting("from_scratch"));
    let lease = work_intent::claim_from_scratch(root.path(), &day, &rebuild.id).unwrap();
    plan(root.path(), &queue);
    assert!(waiting("from_scratch"), "a live rebuild holds the ask");
    work_intent::stop_rebuilds(root.path()).unwrap();
    drop(lease);
    assert_eq!(store(), saved);
    plan(root.path(), &queue);
    assert!(waiting("owner_stopped"));
    assert!(!work_record(root.path(), &day, &asked).exists());
    let next = work_intent::register(root.path(), &day, true).unwrap();
    let lease = work_intent::claim_from_scratch(root.path(), &day, &next.id).unwrap();
    // An unsuccessful rebuild becomes the ordinary ask, which holds no ask.
    work_intent::finish_from_scratch(root.path(), &day, &next.id, false).unwrap();
    drop(lease);
    assert_eq!(store(), saved);
    plan(root.path(), &queue);
    assert!(work_record(root.path(), &day, &asked).exists());
    assert!(
        owner_ask::read(root.path()).unwrap()[&ask.id]
            .to_seed
            .is_empty()
    );
}

#[test]
fn an_asked_activity_whose_work_is_set_aside_leaves_the_ask_as_dropped() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let ask = owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), false, 1).unwrap();
    let queue = queue(root.path());
    plan(root.path(), &queue);
    let seeded = owner_ask::read(root.path()).unwrap()[&ask.id].clone();
    assert_eq!(seeded.seeded, BTreeSet::from([asked.clone()]));
    // Still running, it stays seeded.
    plan(root.path(), &queue);
    assert_eq!(owner_ask::read(root.path()).unwrap()[&ask.id], seeded);

    edit_record(&work_record(root.path(), &day, &asked), |record| {
        record["blocked"] = serde_json::json!({"reason_code": "fixture", "message": "fixture"});
    });
    plan(root.path(), &queue);
    let dropped = owner_ask::read(root.path()).unwrap()[&ask.id].clone();
    assert!(dropped.seeded.is_empty(), "{dropped:?}");
    assert_eq!(
        dropped.dropped,
        BTreeMap::from([(crate::owner_asks::ACTIVITY_SET_ASIDE.to_owned(), 1)])
    );
}

#[test]
fn an_activity_that_cannot_run_again_is_dropped_and_counted() {
    let root = journal();
    let day = days_ago(90);
    let real = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let missing = AskedActivity {
        facet: "work".into(),
        activity: "reading_110000_300".into(),
    };
    let broken = activity(root.path(), &day, "reading_100000_300", "100000_300");
    std::fs::create_dir_all(root.path().join("health/activity-work")).unwrap();
    std::fs::write(work_record(root.path(), &day, &broken), "{").unwrap();
    let ask = owner_ask::record(
        root.path(),
        &day,
        &[real.clone(), missing, broken],
        false,
        1,
    )
    .unwrap();
    // A held claim is a running activity: its name stays for a later pass.
    let context = crate::context::ThinkContext::new(
        root.path(),
        day.clone(),
        root.path().join("chronicle").join(&day),
        1,
    )
    .unwrap();
    let claim_path =
        crate::segment::activity_provenance_path(&context, &day, &real.facet, &real.activity);
    std::fs::create_dir_all(claim_path.parent().unwrap()).unwrap();
    let claim = solstone_core_journal_io::hold_lock(&claim_path, Default::default()).unwrap();
    let queue = queue(root.path());
    plan(root.path(), &queue);
    let held = owner_ask::read(root.path()).unwrap()[&ask.id].clone();
    assert_eq!(held.to_seed, BTreeSet::from([real.clone()]));
    assert_eq!(held.dropped.get("activity_missing"), Some(&1));
    assert_eq!(held.dropped.get("work_record_unreadable"), Some(&1));
    drop(claim);
    plan(root.path(), &queue);
    let seeded = owner_ask::read(root.path()).unwrap()[&ask.id].clone();
    assert!(seeded.to_seed.is_empty());
    assert_eq!(seeded.seeded, BTreeSet::from([real]));
    assert_eq!(
        inventory(root.path())
            .owner_asks
            .unwrap()
            .dropped
            .values()
            .sum::<u64>(),
        2
    );
}

#[test]
fn an_asked_activity_offered_again_through_its_retry_takes_band_two() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    let ask = owner_ask::record(root.path(), &day, std::slice::from_ref(&asked), false, 1).unwrap();
    let queue = queue(root.path());
    plan(root.path(), &queue);
    // Every talent failed again and again and was parked on an older input.
    edit_record(&work_record(root.path(), &day, &asked), |r| {
        r["parked"] = r["remaining"].clone();
        r["input_hash"] = serde_json::json!("an older input");
    });
    let retries = |plan: &[(String, WorkBand)]| {
        plan.iter()
            .filter(|(r, _)| r.starts_with(&format!("supervisor-retry-talent-{day}-")))
            .map(|(_, band)| *band)
            .collect::<Vec<_>>()
    };
    let asked_plan = plan(root.path(), &queue);
    let bands = retries(&asked_plan);
    assert!(!bands.is_empty(), "{asked_plan:?}");
    assert!(bands.iter().all(|band| *band == WorkBand::Waiting));
    owner_ask::update(root.path(), &ask.id, |_| Some(None)).unwrap();
    let bands = retries(&plan(root.path(), &queue));
    assert!(!bands.is_empty());
    assert!(bands.iter().all(|band| *band > WorkBand::Waiting));
}

const WEEK: [&str; 3] = ["20260809", "20260812", "20260815"];
const WEEK_TASK: &str = "supervisor-owner-week-20260809";

fn page(root: &Path, generated_at_ms: Option<i64>) {
    august_page(root, 9, generated_at_ms);
}

fn august_page(root: &Path, first: u8, generated_at_ms: Option<i64>) {
    let days = (first..=first + 6)
        .map(|d| serde_json::json!({"day": format!("202608{d:02}"), "state": "nothing_shared"}))
        .collect::<Vec<_>>();
    let mut body = serde_json::json!({
        "version": 1,
        "week": {"start": format!("202608{first:02}"), "end": format!("202608{:02}", first+6)},
        "selection": {"status": "none", "model": null},
        "intro": [], "memories": [], "days": days, "said": []
    });
    if let Some(at) = generated_at_ms {
        body["generated_at"] = serde_json::json!(solstone_core_time::utc_z(
            jiff::Timestamp::from_millisecond(at).unwrap(),
            solstone_core_time::Precision::Millis,
        ));
    }
    let path = root.join(format!("reflections/weekly/202608{first:02}.json"));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body.to_string()).unwrap();
}

/// Thought days whose briefings are current, each with a thaw ask.
fn settled_week(root: &Path, committed_at_ms: i64, asked_at_ms: i64) {
    // Facet declarations are part of every briefing's contract.
    let _ = solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None);
    for day in WEEK {
        thought(root, day, &["090000_300"]);
        let current = briefing(root, day).evidence_revision;
        accept_briefing(
            root,
            day,
            &current,
            committed_at_ms,
            solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
        );
        owner_ask::record(root, day, &[], true, asked_at_ms).unwrap();
    }
}

fn week_task(plan: &[(String, WorkBand)]) -> Vec<WorkBand> {
    plan.iter()
        .filter(|(r, _)| r == WEEK_TASK)
        .map(|(_, band)| *band)
        .collect()
}

fn week_steps(root: &Path) -> Vec<owner_ask::WeekStep> {
    asks(root)
        .into_iter()
        .map(|ask| ask.week_pages["20260809"].clone())
        .collect()
}

fn mark_week(root: &Path, key: &str, content: &str) {
    use sha2::{Digest, Sha256};
    let dir = root.join("reflections/weekly");
    let hash = |bytes: &[u8]| format!("{:x}", Sha256::digest(bytes));
    let marker = solstone_core_journal_io::week_publication_path(root, key);
    std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
    std::fs::write(dir.join(format!("{key}.md")), content).unwrap();
    let document = std::fs::read(dir.join(format!("{key}.json"))).unwrap();
    let receipt = serde_json::json!({
        "markdown": hash(content.as_bytes()),
        "document": hash(&document),
    });
    std::fs::write(marker, receipt.to_string()).unwrap();
}

#[test]
fn overlapping_weeks_follow_each_job_and_recheck_after_a_second_delete() {
    let root = journal();
    let root = root.path();
    let day = "20260812";
    let monday = "supervisor-owner-week-20260810";
    thought(root, day, &["090000_300"]);
    let _ = solstone_core_facets::create_facet(root, "work", "Work", "", "", "", None);
    accept_briefing(
        root,
        day,
        &briefing(root, day).evidence_revision,
        30,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    for first in [5, 9, 10, 13] {
        august_page(root, first, Some(20));
    }
    august_page(root, 8, Some(40));
    let trash = |item, at| owner_ask::record_for_trash(root, day, "op", item, &[], at).unwrap();
    let ask = trash("one", 10);
    let queue = queue(root);
    let hold = work_intent::register(root, day, false).unwrap();
    work_intent::stop_rebuilds(root).unwrap();
    assert!(week_task(&plan(root, &queue)).is_empty());
    assert!(asks(root)[0].week_pages.is_empty());
    work_intent::retire_current(root, day, &hold.id).unwrap();
    let backlog = reconcile_pass(root, &queue, &AtomicBool::new(false), false).unwrap();
    let runs = backlog
        .offered
        .iter()
        .filter(|task| task.request.reference.starts_with("supervisor-owner-week-"))
        .map(|task| (task.request.reference.as_str(), task.request.day.as_deref()))
        .collect::<Vec<_>>();
    assert_eq!(runs.len(), 2);
    assert!(runs.contains(&(WEEK_TASK, Some("20260815"))));
    assert!(runs.contains(&(monday, Some("20260816"))));
    let watched = owner_days_in_queue(root, &queue, true);
    assert!(watched.contains(&(day.into(), Some(WEEK_TASK.into()))));
    assert!(watched.contains(&(day.into(), Some(monday.into()))));
    let repair = backlog
        .offered
        .iter()
        .find(|task| task.request.reference == monday)
        .unwrap();
    let owed = |task| still_owed(root, task, None, &|| Ok(())).unwrap();
    assert!(owed(repair));
    let mut legacy = repair.clone();
    let mut argv = legacy.request.cmd.as_wire().to_vec();
    argv.truncate(argv.len() - 2);
    legacy.request.cmd = solstone_core_system::request::TaskArgv::from_wire(argv).unwrap();
    assert!(!owed(&legacy));
    assert!(!crate::owner_asks::week_still_owed(root, "20260816", "20260809").unwrap());
    let hold = work_intent::register(root, day, false).unwrap();
    work_intent::stop_rebuilds(root).unwrap();
    assert!(!owed(repair));
    assert!(
        owner_ask::pending_week_days(root, "20260810")
            .unwrap()
            .is_empty()
    );
    work_intent::retire_current(root, day, &hold.id).unwrap();
    assert_eq!(
        owner_ask::pending_week_days(root, "20260810").unwrap(),
        BTreeMap::from([(day.into(), 10)])
    );
    assert!(owner_ask::week_pending(root, "20260810").unwrap());
    assert!(!owner_ask::week_pending(root, "20260808").unwrap());
    assert!(!owner_ask::week_pending(root, "20260807").unwrap());
    assert!(crate::owner_asks::week_still_owed(root, "20260816", "20260810").unwrap());
    assert_eq!(trash("two", 25).id, ask.id);
    assert!(!crate::owner_asks::week_still_owed(root, "20260816", "20260810").unwrap());
    plan(root, &queue);
    assert!(queue.contains_reference(monday));

    std::fs::write(root.join("reflections/weekly/20260809.md"), "updated").unwrap();
    page(root, Some(50));
    let next = plan(root, &queue);
    assert!(week_task(&next).is_empty());
    assert!(owner_work_in_queue(&queue, day, Some(monday)));
    assert!(!owner_work_in_queue(&queue, day, Some(WEEK_TASK)));
    let pending = owner_ask::trash_pending(root).unwrap();
    assert!(!pending.weeks.contains("20260809"));
    assert!(
        std::fs::read_dir(root.join("indexer/todo"))
            .unwrap()
            .flatten()
            .any(|entry| {
                std::fs::read_to_string(entry.path())
                    .is_ok_and(|hint| hint.contains("reflections/weekly/20260809.md"))
            })
    );
    assert!(pending.weeks.contains("20260810"));
    assert!(!crate::owner_asks::week_still_owed(root, "20260815", "20260809").unwrap());
    assert!(crate::owner_asks::week_still_owed(root, "20260816", "20260810").unwrap());
    owner_ask::update(root, &ask.id, |current| {
        let mut next = current.clone();
        let step = next.week_pages.get_mut("20260810").unwrap();
        step.attempts = crate::owner_asks::WEEK_ATTEMPTS;
        step.counted_at_ms = None;
        Some(Some(next))
    })
    .unwrap();
    plan(root, &queue);
    assert_eq!(
        asks(root)[0].week_pages["20260810"].attempts,
        crate::owner_asks::WEEK_ATTEMPTS + 1
    );
    let path = root.join("reflections/weekly/20260810.json");
    std::fs::remove_file(&path).unwrap();
    std::fs::create_dir(&path).unwrap();
    assert!(!owed(repair));
    plan(root, &queue);
    assert!(!queue.contains_reference(monday));
    assert!(!owner_ask::week_pending(root, "20260810").unwrap());
    assert!(
        owner_ask::trash_pending(root)
            .unwrap()
            .weeks
            .contains("20260810")
    );
    assert_eq!(
        inventory(root).owner_asks.unwrap().pending[0].waiting_on,
        "page_unreadable"
    );
    std::fs::remove_dir(&path).unwrap();
    let markdown = path.with_extension("md");
    std::fs::write(&markdown, "original").unwrap();
    for damaged in [None, Some("{"), Some(r#"{"version":2}"#)] {
        if let Some(bytes) = damaged {
            std::fs::write(&path, bytes).unwrap();
        }
        plan(root, &queue);
        assert!(!queue.contains_reference(monday));
        assert!(!crate::owner_asks::repairable(root, "20260810"));
        assert!(
            owner_ask::trash_pending(root)
                .unwrap()
                .weeks
                .contains("20260810")
        );
        assert_eq!(std::fs::read_to_string(&markdown).unwrap(), "original");
    }
    august_page(root, 10, Some(60));
    let marker = solstone_core_journal_io::week_publication_path(root, "20260810");
    std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
    std::fs::write(&marker, "pending").unwrap();
    plan(root, &queue);
    assert!(!queue.contains_reference(monday));
    mark_week(root, "20260810", "corrected");
    plan(root, &queue);
    assert!(queue.contains_reference(monday));
    assert!(owed(repair));
    assert!(
        owner_ask::trash_pending(root)
            .unwrap()
            .weeks
            .contains("20260810")
    );
    std::fs::remove_file(marker).unwrap();
    plan(root, &queue);
    assert!(!root.join("reflections/weekly/20260807.json").exists());
    assert!(!root.join("reflections/weekly/20260807.md").exists());
    assert!(asks(root).is_empty());
    assert!(!crate::owner_asks::week_still_owed(root, "20260816", "20260810").unwrap());
}

#[test]
fn overlapping_week_correction_waits_for_publication_and_only_resumes_its_own_markdown() {
    let root = journal();
    let root = root.path();
    let queue = queue(root);
    settled_week(root, 1, 10);
    page(root, Some(20));
    let start = "20260809";
    let marker = solstone_core_journal_io::week_publication_path(root, start);
    std::fs::create_dir_all(marker.parent().unwrap()).unwrap();
    let markdown = root.join("reflections/weekly/20260809.md");
    let json = root.join("reflections/weekly/20260809.json");
    let content = "partial week";
    mark_week(root, start, content);
    let owed = || crate::owner_asks::week_still_owed(root, "20260815", start).unwrap();

    // JSON was replaced but publication did not finish.
    assert_eq!(week_task(&plan(root, &queue)), [WorkBand::Waiting]);
    assert!(owed());
    // Restart well after the final ordinary attempt. The writer still
    // needs the ask to finish publication and make the page visible.
    for ask in asks(root) {
        owner_ask::update(root, &ask.id, |current| {
            let mut next = current.clone();
            let step = next.week_pages.get_mut(start).unwrap();
            step.attempts = crate::owner_asks::WEEK_ATTEMPTS;
            step.counted_at_ms = Some(1);
            Some(Some(next))
        })
        .unwrap();
    }
    assert_eq!(week_task(&plan(root, &queue)), [WorkBand::Waiting]);
    assert!(owed());
    std::fs::remove_file(&json).unwrap();
    assert_eq!(week_task(&plan(root, &queue)), [WorkBand::Waiting]);
    assert!(owed());

    // A changed file cannot use the previous offer, even before another pass.
    std::fs::write(&markdown, "different").unwrap();
    assert!(!owed());
    assert!(week_task(&plan(root, &queue)).is_empty());
    assert!(!asks(root).is_empty());
    std::fs::write(&markdown, content).unwrap();
    std::fs::write(&json, r#"{"version":2}"#).unwrap();
    assert!(week_task(&plan(root, &queue)).is_empty());
    assert!(!asks(root).is_empty());
    assert!(!owner_ask::week_pending(root, start).unwrap());

    page(root, Some(30));
    assert!(!crate::owner_asks::repairable(root, start));
    mark_week(root, start, content);
    assert_eq!(week_task(&plan(root, &queue)), [WorkBand::Waiting]);
    std::fs::remove_file(marker).unwrap();
    assert!(week_task(&plan(root, &queue)).is_empty());
    assert!(asks(root).is_empty());
}

#[test]
fn overlapping_week_offer_waits_for_every_reopened_day() {
    let root = journal();
    let root = root.path();
    settled_week(root, 1, 10);
    page(root, Some(2));
    august_page(root, 6, Some(2));
    for day in ["20260812", "20260815"] {
        owner_ask::record_for_trash(root, day, "op", "first", &[], 10).unwrap();
    }
    let queue = queue(root);
    let days = || owner_ask::pending_week_days(root, "20260809").unwrap();
    plan(root, &queue);
    assert_eq!(days().len(), 3);
    let day = "20260815";
    let asked = activity(root, day, "reading_100000_300", "100000_300");
    owner_ask::record_for_trash(root, day, "op", "second", std::slice::from_ref(&asked), 20)
        .unwrap();
    assert!(days().is_empty());
    assert!(owner_ask::week_pending(root, "20260806").unwrap());
    assert!(week_task(&plan(root, &queue)).is_empty());
    assert!(days().is_empty());
    assert!(owner_ask::week_pending(root, "20260806").unwrap());
    std::fs::remove_file(work_record(root, day, &asked)).unwrap();
    plan(root, &queue);
    accept_briefing(
        root,
        day,
        &briefing(root, day).evidence_revision,
        30,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    assert_eq!(week_task(&plan(root, &queue)), [WorkBand::Waiting]);
    assert_eq!(
        days(),
        BTreeMap::from([
            ("20260809".into(), 10),
            ("20260812".into(), 10),
            ("20260815".into(), 20)
        ])
    );
}

#[test]
fn overlapping_week_corrections_keep_independent_limits_and_report_the_failed_copy() {
    let root = journal();
    let root = root.path();
    let queue = queue(root);
    settled_week(root, 1, 10);
    // An old open ask has already tried Sunday three times.
    for ask in asks(root) {
        owner_ask::update(root, &ask.id, |current| {
            let mut next = current.clone();
            next.week.attempts = 3;
            Some(Some(next))
        })
        .unwrap();
    }
    page(root, Some(1));
    august_page(root, 10, Some(1));
    std::fs::create_dir(root.join("reflections/weekly/20260811.json")).unwrap();
    let pass = plan(root, &queue);
    assert!(week_task(&pass).is_empty());
    assert!(queue.contains_reference("supervisor-owner-week-20260810"));
    assert_eq!(asks(root).len(), 2);
    august_page(root, 10, Some(100));
    plan(root, &queue);
    assert!(asks(root).is_empty());
    let progress = inventory(root).owner_asks.unwrap();
    assert_eq!(
        progress.week_unfinished,
        BTreeMap::from([
            ("attempts_exhausted".into(), 2),
            ("page_unreadable".into(), 2)
        ])
    );
}

#[test]
fn asks_across_an_ended_week_remake_its_page_once_every_day_is_settled() {
    let root = journal();
    let now = jiff::Timestamp::now().as_millisecond();
    // One day's facet makes daily outputs other than its briefing owed there.
    thought(root.path(), "20260812", &["090000_300"]);
    std::fs::create_dir_all(
        root.path()
            .join("chronicle/20260812/notes/090000_300/talents"),
    )
    .unwrap();
    std::fs::write(
        root.path()
            .join("chronicle/20260812/notes/090000_300/talents/facets.json"),
        r#"[{"facet":"work"}]"#,
    )
    .unwrap();
    settled_week(root.path(), 1, now - 60_000);
    page(root.path(), Some(now - 120_000));
    // The last day still waits for an asked activity.
    let asked = activity(root.path(), "20260815", "reading_100000_300", "100000_300");
    owner_ask::record(
        root.path(),
        "20260815",
        std::slice::from_ref(&asked),
        false,
        now - 60_000,
    )
    .unwrap();
    let queue = queue(root.path());
    assert!(week_task(&plan(root.path(), &queue)).is_empty());
    // Other daily outputs of the day stay owed; only briefings decide the week.
    assert!(
        daily_coverage::read_daily_coverage(root.path(), "20260812")
            .unwrap()
            .state
            .is_owed()
    );
    // Its work finishes and the day's briefing is made again from it.
    std::fs::remove_file(work_record(root.path(), "20260815", &asked)).unwrap();
    assert!(week_task(&plan(root.path(), &queue)).is_empty());
    let current = briefing(root.path(), "20260815").evidence_revision;
    accept_briefing(
        root.path(),
        "20260815",
        &current,
        now - 30_000,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    let backlog = reconcile_pass(root.path(), &queue, &AtomicBool::new(false), false).unwrap();
    let tasks = backlog
        .offered
        .iter()
        .filter(|task| task.request.reference == WEEK_TASK)
        .collect::<Vec<_>>();
    assert_eq!(tasks.len(), 1);
    assert_eq!(
        tasks[0].request.cmd.as_wire()[tasks[0].request.cmd.as_wire().len() - 6..],
        [
            "think",
            "--day",
            "20260815",
            "--weekly",
            "--repair-week",
            "20260809"
        ]
    );
    assert_eq!(tasks[0].request.priority.unwrap().band, WorkBand::Waiting);
    assert!(queue.contains_reference(WEEK_TASK));
    // The page run is the owner's work on every asked day of the week, so
    // its end starts the pass that sees the page.
    let owner_days = owner_days_in_queue(root.path(), &queue, true);
    for day in WEEK {
        assert!(
            owner_days.contains(&(day.into(), Some(WEEK_TASK.into()))),
            "{owner_days:?}"
        );
    }
    assert!(
        week_steps(root.path())
            .iter()
            .all(|step| step.attempts == 1)
    );
    // The page is made after the asks: every step ends and the asks are done.
    page(
        root.path(),
        Some(jiff::Timestamp::now().as_millisecond() + 1),
    );
    assert!(week_task(&plan(root.path(), &queue)).is_empty());
    assert!(asks(root.path()).is_empty());
}

#[test]
fn a_page_made_from_a_briefing_older_than_the_last_one_is_made_again() {
    let root = journal();
    let now = jiff::Timestamp::now().as_millisecond();
    // The ask came first; the page was built before the latest briefing commit.
    settled_week(root.path(), now - 10_000, now - 30_000);
    page(root.path(), Some(now - 20_000));
    let queue = queue(root.path());
    assert_eq!(
        week_task(&plan(root.path(), &queue)),
        vec![WorkBand::Waiting]
    );
    // Twin: a page built after both ends the step.
    page(root.path(), Some(now - 5_000));
    assert!(week_task(&plan(root.path(), &queue)).is_empty());
    assert!(asks(root.path()).is_empty());
}

#[test]
fn a_page_that_cannot_be_trusted_or_read_ends_the_step_without_a_run() {
    for (case, reason) in [
        ("absent", "page_absent"),
        ("malformed", "page_malformed"),
        ("unshowable", "page_unshowable"),
        ("untrusted", "page_untrusted"),
        ("unreadable", "page_unreadable"),
    ] {
        let root = journal();
        let now = jiff::Timestamp::now().as_millisecond();
        settled_week(root.path(), 1, now - 60_000);
        let weekly = root.path().join("reflections/weekly");
        std::fs::create_dir_all(&weekly).unwrap();
        match case {
            "absent" => {}
            "malformed" => std::fs::write(weekly.join("20260809.json"), "{").unwrap(),
            "unshowable" => std::fs::write(weekly.join("20260809.md"), "a page").unwrap(),
            "untrusted" => {
                std::fs::write(weekly.join("20260809.json"), r#"{"version":2}"#).unwrap()
            }
            _ => std::fs::create_dir_all(weekly.join("20260809.json")).unwrap(),
        }
        let queue = queue(root.path());
        assert!(week_task(&plan(root.path(), &queue)).is_empty(), "{case}");
        assert!(asks(root.path()).is_empty(), "{case}");
        let progress = inventory(root.path()).owner_asks.unwrap();
        assert_eq!(progress.week_unfinished.get(reason), Some(&3), "{case}");
    }
}

#[test]
fn an_ask_in_a_week_that_has_not_ended_queues_no_page_run() {
    let root = journal();
    let day = days_ago(0);
    thought(root.path(), &day, &["090000_300"]);
    let queue = queue(root.path());
    // A first pass settles today's daily inputs; then every other step is
    // done, so only the week holds the ask.
    plan(root.path(), &queue);
    let current = briefing(root.path(), &day).evidence_revision;
    accept_briefing(
        root.path(),
        &day,
        &current,
        1,
        solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
    );
    let ask = owner_ask::record(root.path(), &day, &[], true, 1).unwrap();
    let plan = plan(root.path(), &queue);
    assert!(
        !plan
            .iter()
            .any(|(r, _)| r.starts_with("supervisor-owner-week-"))
    );
    let after = owner_ask::read(root.path()).unwrap()[&ask.id].clone();
    assert!(after.thaw_done);
    assert_eq!(after.week.ended, None);
}

#[test]
fn a_page_run_is_offered_every_pass_and_counted_at_most_once_an_hour_up_to_three() {
    let root = journal();
    let now = jiff::Timestamp::now().as_millisecond();
    settled_week(root.path(), 1, now - 60_000);
    page(root.path(), Some(now - 120_000));
    let queue = queue(root.path());
    // Queued and not started, across three passes.
    for _ in 0..3 {
        assert_eq!(
            week_task(&plan(root.path(), &queue)),
            vec![WorkBand::Waiting]
        );
        assert!(queue.contains_reference(WEEK_TASK));
    }
    assert!(
        week_steps(root.path())
            .iter()
            .all(|step| step.attempts == 1)
    );
    // One run finished without making the page newer; three more passes.
    queue.replace_discovered(Vec::new());
    page(root.path(), Some(now - 110_000));
    for _ in 0..3 {
        assert_eq!(
            week_task(&plan(root.path(), &queue)),
            vec![WorkBand::Waiting]
        );
    }
    assert!(
        week_steps(root.path())
            .iter()
            .all(|step| step.attempts == 1)
    );
    // An hour on, a second and third attempt are counted; then the bound ends it.
    for expected in [2, 3] {
        for ask in asks(root.path()) {
            owner_ask::update(root.path(), &ask.id, |current| {
                let mut next = current.clone();
                next.week_pages.get_mut("20260809").unwrap().counted_at_ms =
                    Some(now - crate::owner_asks::WEEK_ATTEMPT_SPACING_MS);
                Some(Some(next))
            })
            .unwrap();
        }
        assert_eq!(
            week_task(&plan(root.path(), &queue)),
            vec![WorkBand::Waiting]
        );
        assert!(
            week_steps(root.path())
                .iter()
                .all(|step| step.attempts == expected)
        );
    }
    for ask in asks(root.path()) {
        owner_ask::update(root.path(), &ask.id, |current| {
            let mut next = current.clone();
            next.week_pages.get_mut("20260809").unwrap().counted_at_ms =
                Some(now - crate::owner_asks::WEEK_ATTEMPT_SPACING_MS);
            Some(Some(next))
        })
        .unwrap();
    }
    assert!(week_task(&plan(root.path(), &queue)).is_empty());
    assert!(asks(root.path()).is_empty());
    let progress = inventory(root.path()).owner_asks.unwrap();
    assert_eq!(progress.week_unfinished.get("attempts_exhausted"), Some(&3));
}

/// The journal's own relabelling of a segment, as a backfill asks after it.
fn relabel(root: &Path, day: &str, key: &str) {
    owner_ask::ask_after_relabel(
        root,
        &[owner_ask::RelabelledSegment {
            day: day.into(),
            stream: "notes".into(),
            segment_key: key.into(),
        }],
        Some(owner_ask::RELABEL_CAUSE),
    );
}

fn day_context(root: &Path, day: &str) -> crate::context::ThinkContext {
    crate::context::ThinkContext::new(
        root,
        day.into(),
        root.join("chronicle").join(day),
        jiff::Timestamp::now().as_millisecond(),
    )
    .unwrap()
}

/// The activity's talents ran on what it reads now, with the speech view
/// they read kept, or before views were kept.
fn ran(root: &Path, day: &str, asked: &AskedActivity, keep_view: bool) {
    let context = day_context(root, day);
    let record =
        solstone_core_facets::get_activity_record(root, &asked.facet, day, &asked.activity)
            .unwrap()
            .unwrap();
    let hash = crate::segment::compute_activity_input_hash(&context, day, &record).unwrap();
    let view = crate::segment::current_speech_view(&context, day, &record).unwrap();
    assert!(view.is_some());
    crate::segment::write_activity_provenance(
        &context,
        day,
        &asked.facet,
        &asked.activity,
        &hash,
        view.as_deref().filter(|_| keep_view),
    )
    .unwrap();
}

fn configure(root: &Path, provider: &str, processing: serde_json::Value) {
    std::fs::write(
        root.join("config/journal.json"),
        serde_json::json!({
            "identity": {"timezone": "UTC"},
            "providers": {"active": {"provider": provider, "model": "fixture"}},
            "processing": processing,
        })
        .to_string(),
    )
    .unwrap();
}

fn position(plan: &[(String, WorkBand)], reference: &str) -> usize {
    plan.iter()
        .position(|(r, _)| r == reference)
        .unwrap_or_else(|| panic!("{reference} not in {plan:?}"))
}

#[test]
fn a_relabel_seeds_what_it_changed_and_retires_the_rest_unrun() {
    let root = journal();
    let (old_day, current_day, never_day) = (days_ago(30), days_ago(40), days_ago(50));
    // Ran before views were kept: a relabel runs it, however old.
    let old = activity(root.path(), &old_day, "reading_090000_300", "090000_300");
    ran(root.path(), &old_day, &old, false);
    // Ran on the speech it reads now: a relabel that names the same people
    // runs nothing.
    let current = activity(
        root.path(),
        &current_day,
        "reading_090000_300",
        "090000_300",
    );
    ran(root.path(), &current_day, &current, true);
    // Never ran: a relabel never starts its talents.
    let never = activity(root.path(), &never_day, "reading_090000_300", "090000_300");
    for day in [&old_day, &current_day, &never_day] {
        relabel(root.path(), day, "090000_300");
    }
    assert_eq!(asks(root.path()).len(), 3);
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert!(work_record(root.path(), &old_day, &old).exists());
    assert!(!work_record(root.path(), &current_day, &current).exists());
    assert!(!work_record(root.path(), &never_day, &never).exists());
    let left = asks(root.path());
    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].day, old_day);
    assert_eq!(left[0].seeded, BTreeSet::from([old.clone()]));

    // The activity's work ran; a second relabel on the open ask runs it again.
    std::fs::remove_file(work_record(root.path(), &old_day, &old)).unwrap();
    relabel(root.path(), &old_day, "090000_300");
    let merged = asks(root.path());
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].to_seed, BTreeSet::from([old.clone()]));
    plan(root.path(), &queue);
    assert!(work_record(root.path(), &old_day, &old).exists());
}

#[test]
fn a_relabel_whose_speech_view_cannot_be_read_runs_nothing() {
    let root = journal();
    let day = days_ago(30);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    ran(root.path(), &day, &asked, true);
    // Who spoke can't be read: a folder where the owner's answers belong.
    let answers = root
        .path()
        .join("chronicle")
        .join(&day)
        .join("notes/090000_300/talents/owner_line_labels.json");
    std::fs::create_dir_all(&answers).unwrap();
    let record =
        solstone_core_facets::get_activity_record(root.path(), "work", &day, &asked.activity)
            .unwrap()
            .unwrap();
    assert!(
        crate::segment::current_speech_view(&day_context(root.path(), &day), &day, &record)
            .is_err()
    );
    relabel(root.path(), &day, "090000_300");
    let queue = queue(root.path());
    plan(root.path(), &queue);
    assert!(!work_record(root.path(), &day, &asked).exists());
    assert!(asks(root.path()).is_empty());
}

#[test]
fn a_correction_runs_below_the_owners_work_and_above_backlog_newest_day_first() {
    let root = journal();
    let (newer_day, older_day, owner_day, recent_day) =
        (days_ago(30), days_ago(45), days_ago(60), days_ago(3));
    let newer = activity(root.path(), &newer_day, "reading_090000_300", "090000_300");
    let older = activity(root.path(), &older_day, "reading_090000_300", "090000_300");
    let owned = activity(root.path(), &owner_day, "reading_090000_300", "090000_300");
    let recent = activity(root.path(), &recent_day, "reading_090000_300", "090000_300");
    ran(root.path(), &newer_day, &newer, false);
    ran(root.path(), &older_day, &older, false);
    relabel(root.path(), &newer_day, "090000_300");
    relabel(root.path(), &older_day, "090000_300");
    owner_ask::record(
        root.path(),
        &owner_day,
        std::slice::from_ref(&owned),
        false,
        1,
    )
    .unwrap();
    // A recent day's activity work, in its own band 3.
    crate::activity::enqueue(
        &day_context(root.path(), &recent_day),
        &recent.activity,
        &recent.facet,
        false,
    )
    .unwrap()
    .unwrap();
    let queue = queue(root.path());
    let planned = plan(root.path(), &queue);
    let at = |day: &str, asked: &AskedActivity| position(&planned, &activity_reference(day, asked));
    let (newer_at, older_at) = (at(&newer_day, &newer), at(&older_day, &older));
    assert_eq!(planned[newer_at].1, WorkBand::Waiting);
    assert_eq!(planned[older_at].1, WorkBand::Waiting);
    assert_eq!(planned[at(&recent_day, &recent)].1, WorkBand::Recent);
    assert!(at(&owner_day, &owned) < newer_at, "{planned:?}");
    assert!(newer_at < older_at, "{planned:?}");
    assert!(
        planned[older_at + 1..]
            .iter()
            .all(|(_, band)| *band > WorkBand::Waiting),
        "{planned:?}"
    );

    // An owner ask on a correction's day gives it the owner's place again.
    owner_ask::record(
        root.path(),
        &older_day,
        std::slice::from_ref(&older),
        false,
        2,
    )
    .unwrap();
    let planned = plan(root.path(), &queue);
    assert!(
        position(&planned, &activity_reference(&older_day, &older))
            < position(&planned, &activity_reference(&newer_day, &newer)),
        "{planned:?}"
    );
}

#[test]
fn a_correction_on_an_old_day_runs_only_where_its_own_band_may_spend_and_never_holds_it() {
    for (provider, processing, runs) in [
        ("openai", serde_json::json!({}), false),
        (
            "openai",
            serde_json::json!({"history_confirmed": true}),
            true,
        ),
        ("local", serde_json::json!({"backfill_paused": true}), false),
        ("local", serde_json::json!({}), true),
    ] {
        let root = journal();
        let day = days_ago(30);
        let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
        ran(root.path(), &day, &asked, false);
        configure(root.path(), provider, processing.clone());
        relabel(root.path(), &day, "090000_300");
        let planned = plan(root.path(), &queue(root.path()));
        let case = format!("{provider} {processing}: {planned:?}");
        assert_eq!(
            planned
                .iter()
                .any(|(r, _)| r == &activity_reference(&day, &asked)),
            runs,
            "{case}"
        );
        // Spend that isn't permitted retires the ask, so nothing waits on it.
        assert_eq!(asks(root.path()).is_empty(), !runs, "{case}");
        assert_eq!(
            work_record(root.path(), &day, &asked).exists(),
            runs,
            "{case}"
        );
    }
}

#[test]
fn a_correction_never_waives_the_days_retry_wait() {
    let root = journal();
    let day = days_ago(90);
    let asked = activity(root.path(), &day, "reading_090000_300", "090000_300");
    thought(root.path(), &day, &["090000_300"]);
    let fingerprint =
        solstone_core_system::catchup::read_raw_input_fingerprint(root.path(), &day).unwrap();
    std::fs::create_dir_all(root.path().join("health")).unwrap();
    std::fs::write(
        root.path().join("health/catchup-state.json"),
        serde_json::json!({"version": 1, "entries": {format!("{day}:daily-catchup"): {
            "day": day, "command_kind": "daily-catchup", "last_attempt_at": 1000.0,
            "next_retry_at": 1e12, "fingerprint": fingerprint, "reason_code": "daily_failed"
        }}})
        .to_string(),
    )
    .unwrap();
    // The relabelled activity has finished its work, so nothing holds the day.
    ran(root.path(), &day, &asked, false);
    relabel(root.path(), &day, "090000_300");
    let queue = queue(root.path());
    plan(root.path(), &queue);
    std::fs::remove_file(work_record(root.path(), &day, &asked)).unwrap();
    assert_eq!(asks(root.path()).len(), 1);
    assert!(!daily_for(&plan(root.path(), &queue), &day));
    // The owner's own ask does waive it.
    owner_ask::record(root.path(), &day, &[], true, 1_000_001).unwrap();
    assert!(daily_for(&plan(root.path(), &queue), &day));
}

/// A recording whose transcription failed for good with `reason`.
#[cfg(feature = "full-tests")]
fn failed_recording(root: &Path, day: &str, key: &str, reason: &str) -> PathBuf {
    let segment = root.join("chronicle").join(day).join("notes").join(key);
    std::fs::create_dir_all(&segment).unwrap();
    std::fs::write(segment.join("audio.wav"), "a recording").unwrap();
    let header = serde_json::json!({"raw": "audio.wav", "_solstone_processing": {
        "schema": "solstone.processing.v1", "handler": "transcribe",
        "state": "failed", "reason_code": reason, "attempts": 3
    }});
    std::fs::write(segment.join("audio.jsonl"), format!("{header}\n")).unwrap();
    segment.join("audio.wav")
}

#[cfg(feature = "full-tests")]
#[test]
fn an_ordinary_ask_ends_when_its_day_is_left_only_with_steps_it_cannot_retry() {
    // No declared fix covers `no_audio_stream`, so unchanged media has no retry
    // left. `corrupt_input` still has its declared fix's one retry, and
    // `analysis_failed` takes one from the owner's ask.
    for reason in ["no_audio_stream", "corrupt_input", "analysis_failed"] {
        let root = journal();
        let day = days_ago(90);
        let _ = solstone_core_facets::create_facet(root.path(), "work", "Work", "", "", "", None);
        // Both segments sensed and published, as the owner's were; one
        // recording's transcription failed for good.
        thought(root.path(), &day, &["090000_300", "100000_300"]);
        let source = failed_recording(root.path(), &day, "100000_300", reason);
        published(root.path(), &day, &["090000_300", "100000_300"]);
        let current = briefing(root.path(), &day).evidence_revision;
        accept_briefing(
            root.path(),
            &day,
            &current,
            1,
            solstone_core_journal_io::DailyUnitStatus::CommittedNoOutput,
        );
        assert!(!briefing(root.path(), &day).state.is_owed());
        // A damaged retry record elsewhere in the journal is reported, and
        // holds no ask on this day.
        let damaged = root.path().join("health/work-retry");
        std::fs::create_dir_all(&damaged).unwrap();
        std::fs::write(damaged.join(format!("{}.json", "0".repeat(64))), "{").unwrap();
        work_intent::register(root.path(), &day, false).unwrap();
        let queue = queue(root.path());
        let retry = format!("supervisor-retry-raw-{day}-");
        let retried = |plan: &[(String, WorkBand)]| plan.iter().any(|(r, _)| r.starts_with(&retry));
        let offered = plan(root.path(), &queue);
        assert!(
            inventory(root.path())
                .holds
                .iter()
                .any(|hold| hold.day == day && hold.retry_unit.is_some()),
            "{reason}"
        );
        assert!(!inventory(root.path()).unreadable.is_empty());
        let asked = work_intent::read(root.path()).unwrap().contains_key(&day);
        if reason == "no_audio_stream" {
            // Retrying unchanged media can't help, so the ask has nothing left.
            assert!(!retried(&offered), "{offered:?}");
            assert!(!asked, "the ask stays queued on a step it cannot retry");
            // The step still waits for new input, ask or no ask.
            std::fs::write(&source, "a replaced recording").unwrap();
            assert!(retried(&plan(root.path(), &queue)));
        } else {
            // The step has one more try, so the ask waits for that.
            assert!(retried(&offered), "{offered:?}");
            assert!(asked);
            let output = source.with_extension("jsonl");
            let context = work_retry::raw::context_for_output(root.path(), &output, "transcribe")
                .unwrap()
                .unwrap();
            let attempt =
                work_retry::raw::consume_context(root.path(), &output, "transcribe", &context)
                    .unwrap()
                    .unwrap();
            // While that try runs, the ask still waits for it.
            assert!(!retried(&plan(root.path(), &queue)));
            assert!(work_intent::read(root.path()).unwrap().contains_key(&day));
            // It failed again: nothing is left to try, so the ask ends and the
            // step stays set aside.
            let unit =
                work_retry::raw::unit_for_output(root.path(), &output, "transcribe").unwrap();
            work_retry::finish(root.path(), &unit, &attempt, Some(reason)).unwrap();
            assert!(!retried(&plan(root.path(), &queue)));
            assert!(!work_intent::read(root.path()).unwrap().contains_key(&day));
            assert!(
                inventory(root.path())
                    .holds
                    .iter()
                    .any(|hold| hold.day == day && hold.retry_unit.is_some())
            );
        }
    }
}
