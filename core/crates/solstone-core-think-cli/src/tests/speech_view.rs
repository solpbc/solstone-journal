// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A change to who an activity's talents are told spoke is a changed input:
//! the talents run again, and nothing runs while what they read stands.

use super::*;

const DAY: &str = "20260813";
const KEY: &str = "090000_300";
const ID: &str = "meeting_090000_300";
const LINES: [&str; 3] = [
    r#"{"start":"00:00:01","speaker":1,"sentence_id":1,"text":"Let us begin"}"#,
    r#"{"start":"00:00:02","speaker":2,"sentence_id":2,"text":"I will send it"}"#,
    r#"{"start":"00:00:03","speaker":1,"sentence_id":3,"text":"Sounds good"}"#,
];

struct Meeting {
    _journal: tempfile::TempDir,
    _roots: tempfile::TempDir,
    context: context::ThinkContext,
    recorder: Arc<Recorder>,
    talents: (std::path::PathBuf, std::path::PathBuf),
}

impl Meeting {
    /// A meeting recorded on the phone, with Ada matched by voice on line 1.
    fn new() -> Self {
        let journal = tempdir().unwrap();
        let roots = tempdir().unwrap();
        let talents = talent_roots(
            roots.path(),
            &[(
                "participation",
                "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"activity\",\"priority\":1,\"output\":\"json\",\"activities\":[\"meeting\"]\n}",
            )],
        );
        let (context, recorder) = recorder_context(journal.path(), DAY, 1_786_615_200_000);
        let context = context.with_talent_roots(talents.0.clone(), talents.1.clone());
        for (id, name, principal) in [
            ("owner", "Olive Owner", true),
            ("ada", "Ada", false),
            ("pat", "Pat", false),
        ] {
            let dir = journal.path().join("entities").join(id);
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                serde_json::json!({"id":id,"name":name,"type":"Person","is_principal":principal})
                    .to_string(),
            )
            .unwrap();
        }
        let segment = journal
            .path()
            .join("chronicle")
            .join(DAY)
            .join("phone")
            .join(KEY);
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(segment.join("audio.jsonl"), LINES.join("\n") + "\n").unwrap();
        fs::write(
            segment.join("talents/sense.json"),
            r#"{"density":"active","content_type":"meeting","facets":[]}"#,
        )
        .unwrap();
        solstone_core_facets::create_facet(journal.path(), "work", "Work", "", "", "", None)
            .unwrap();
        let _ = solstone_core_facets::append_activity_record(
            journal.path(),
            "work",
            DAY,
            serde_json::json!({"id":ID,"activity":"meeting","facet":"work","stream":"phone","segments":[KEY]})
                .as_object()
                .unwrap()
                .clone(),
        )
        .unwrap();
        let meeting = Self {
            _journal: journal,
            _roots: roots,
            context,
            recorder,
            talents,
        };
        meeting.label(1, "ada", "acoustic");
        meeting
    }

    fn segment(&self) -> std::path::PathBuf {
        self.context
            .journal
            .join("chronicle")
            .join(DAY)
            .join("phone")
            .join(KEY)
    }

    /// Name `speaker` on `line`, and no one else.
    fn label(&self, line: i64, speaker: &str, method: &str) {
        fs::write(
            self.segment().join("talents/speaker_labels.json"),
            serde_json::json!({"labels":[{"sentence_id":line,"speaker":speaker,"method":method,"confidence":"high","attribution_policy":2}]})
                .to_string(),
        )
        .unwrap();
    }

    /// Line 1 demoted: Ada is only suggested there now.
    fn demote(&self) {
        fs::write(
            self.segment().join("talents/speaker_labels.json"),
            serde_json::json!({"labels":[{"sentence_id":1,"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":2}]})
                .to_string(),
        )
        .unwrap();
    }

    fn record(&self) -> Map<String, Value> {
        solstone_core_facets::get_activity_record(&self.context.journal, "work", DAY, ID)
            .unwrap()
            .unwrap()
    }

    /// The context a new pass thinks with: it reads voice names again.
    fn pass(&self) -> context::ThinkContext {
        self.context.next_pass()
    }

    fn current(&self) -> segment::SpeechView {
        segment::current_speech_view(&self.pass(), DAY, &self.record())
    }

    fn view(&self) -> Option<String> {
        self.current().unwrap()
    }

    fn changed(&self) -> bool {
        segment::activity_input_changed(&self.pass(), DAY, "work", ID, &self.record()).0
    }

    fn provenance(&self) -> std::path::PathBuf {
        segment::activity_provenance_path(&self.context, DAY, "work", ID)
    }

    fn stored_view(&self) -> Option<String> {
        let value: Value = serde_json::from_slice(&fs::read(self.provenance()).unwrap()).unwrap();
        value
            .get("speech_view")
            .and_then(Value::as_str)
            .map(str::to_owned)
    }

    /// Think the activity as `think --activity` does, without a refresh, and
    /// return how many talents were asked for since the fixture began.
    fn think(&self) -> usize {
        self.think_with(false)
    }

    fn think_with(&self, refresh: bool) -> usize {
        let context = self.pass();
        let mut log = test_log(&context, "activity");
        let result = activity::run(&context, &mut log, ID, "work", refresh, false, 1).unwrap();
        assert_eq!(result.failed, 0, "{result:?}");
        self.recorder.requests.lock().unwrap().len()
    }

    /// The transcript the activity's talents are given, with speakers named
    /// as they name them.
    fn rendered(&self) -> String {
        let sources = solstone_core_transcripts::Sources {
            transcripts: true,
            percepts: false,
            talents: solstone_core_transcripts::TalentSource::Disabled,
            voices: Some(solstone_core_talent_runtime::voice_names(&self.context.journal).unwrap()),
            heard_owner: None,
            candidate_labels: None,
            strava_tiles: false,
        };
        solstone_core_transcripts::cluster_span(
            &self.context.journal,
            DAY,
            &[KEY],
            &sources,
            Some("phone"),
        )
        .unwrap()
        .0
    }
}

#[test]
fn a_changed_speech_view_runs_the_talents_again_and_an_unchanged_one_runs_nothing() {
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let first = meeting.view();
    assert!(first.is_some());
    assert_eq!(meeting.stored_view(), first);
    assert!(!meeting.changed());

    // Unchanged: nothing runs, and the provenance stays byte for byte.
    let before = fs::read(meeting.provenance()).unwrap();
    assert_eq!(meeting.think(), 1);
    assert_eq!(fs::read(meeting.provenance()).unwrap(), before);

    // Line 1 reassigned from Ada to Pat: the talents run again on it.
    meeting.label(1, "pat", "acoustic");
    assert!(meeting.changed());
    assert_eq!(meeting.think(), 2);
    let second = meeting.view();
    assert_ne!(second, first);
    assert_eq!(meeting.stored_view(), second);
    assert!(!meeting.changed());
}

#[test]
fn a_provenance_from_before_views_were_kept_is_unchanged_and_stays_without_one() {
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let record = meeting.record();
    let hash = segment::compute_activity_input_hash(&meeting.context, DAY, &record).unwrap();
    segment::write_activity_provenance(&meeting.context, DAY, "work", ID, &hash, None).unwrap();
    let legacy = fs::read(meeting.provenance()).unwrap();
    meeting.demote();
    assert!(!meeting.changed());
    assert_eq!(meeting.think(), 1);
    assert_eq!(fs::read(meeting.provenance()).unwrap(), legacy);
    assert_eq!(meeting.stored_view(), None);
}

#[test]
fn a_view_that_cannot_be_read_is_unchanged_and_the_stored_view_survives() {
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let stored = fs::read(meeting.provenance()).unwrap();
    // Line 1 demoted, and the owner's answers can't be read: a folder sits
    // where the file goes, which no reader can read, a superuser included.
    meeting.demote();
    let answers = meeting.segment().join("talents/owner_line_labels.json");
    fs::create_dir_all(&answers).unwrap();
    assert!(meeting.current().is_err());
    assert!(!meeting.changed());
    assert_eq!(meeting.think(), 1);
    assert_eq!(fs::read(meeting.provenance()).unwrap(), stored);
    // Once it reads again, the change it hid runs the talents.
    fs::remove_dir(&answers).unwrap();
    assert!(meeting.changed());
    assert_eq!(meeting.think(), 2);
}

#[cfg(unix)]
#[test]
fn names_that_cannot_be_read_leave_the_view_unknown_and_run_nothing() {
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let stored = fs::read(meeting.provenance()).unwrap();
    // The people can't be read: their folder leads out of the journal.
    let entities = meeting.context.journal.join("entities");
    let aside = meeting.context.journal.join("entities-aside");
    fs::rename(&entities, &aside).unwrap();
    std::os::unix::fs::symlink(meeting._roots.path(), &entities).unwrap();
    assert!(meeting.current().is_err());
    assert!(!meeting.changed());
    assert_eq!(meeting.think(), 1);
    assert_eq!(fs::read(meeting.provenance()).unwrap(), stored);
    // Read again, they name who they named.
    fs::remove_file(&entities).unwrap();
    fs::rename(&aside, &entities).unwrap();
    assert!(!meeting.changed());
    assert_eq!(meeting.think(), 1);
}

#[test]
fn talents_that_run_while_the_view_cannot_be_read_keep_the_stored_view() {
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let stored = meeting.stored_view();
    assert!(stored.is_some());
    let answers = meeting.segment().join("talents/owner_line_labels.json");
    fs::create_dir_all(&answers).unwrap();
    assert!(meeting.current().is_err());
    // A refresh runs the talents whatever the view.
    assert_eq!(meeting.think_with(true), 2);
    assert_eq!(meeting.stored_view(), stored);
}

#[test]
fn a_backfill_relabel_regenerates_the_activity_with_the_new_names() {
    use solstone_core_system::owner_ask;
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    assert!(meeting.rendered().contains("Ada"), "{}", meeting.rendered());

    // The journal's own labelling demotes line 1, and asks as a backfill does.
    meeting.demote();
    owner_ask::ask_after_relabel(
        &meeting.context.journal,
        &[owner_ask::RelabelledSegment {
            day: DAY.into(),
            stream: "phone".into(),
            segment_key: KEY.into(),
        }],
        Some(owner_ask::RELABEL_CAUSE),
    );
    let pass = crate::owner_asks::AskPass::seed(
        &meeting.context.journal,
        &std::collections::BTreeMap::new(),
        Some((&meeting.talents.0, &meeting.talents.1)),
        solstone_core_system::work_policy::WorkPolicy {
            lane: solstone_core_system::work_policy::ThinkingLane::Bundled,
            history_confirmed: false,
            backfill_paused: false,
        },
        meeting.context.now_ms,
        &|| Ok(()),
    )
    .unwrap();
    assert!(pass.errors().is_empty(), "{:?}", pass.errors());
    let asks = owner_ask::read(&meeting.context.journal).unwrap();
    let ask = asks.values().next().unwrap();
    assert_eq!(ask.cause.as_deref(), Some(owner_ask::RELABEL_CAUSE));
    assert_eq!(ask.seeded.len(), 1);

    assert_eq!(meeting.think(), 2);
    assert!(
        !meeting.rendered().contains("Ada"),
        "{}",
        meeting.rendered()
    );
    assert_eq!(meeting.stored_view(), meeting.view());

    // The view sits beside the input fingerprint and never enters it, and
    // rebuilding the day accepts the provenance that carries it.
    let stored: Value = serde_json::from_slice(&fs::read(meeting.provenance()).unwrap()).unwrap();
    assert_eq!(
        stored["input_hash"].as_str(),
        segment::compute_activity_input_hash(&meeting.context, DAY, &meeting.record()).as_deref()
    );
    let receipts = crate::activity_work::rebuild_receipts(&meeting.context, DAY).unwrap();
    assert_eq!(receipts.len(), 1);
    let mut log = test_log(&meeting.context, "rebuild");
    crate::activity_work::reconcile_retained(&meeting.context, &mut log, 1).unwrap();
    assert_eq!(meeting.recorder.requests.lock().unwrap().len(), 2);
}

#[test]
fn spaced_line_answers_wake_after_quiet_and_at_the_limit() {
    use solstone_core_system::owner_ask;
    let meeting = Meeting::new();
    assert_eq!(meeting.think(), 1);
    let start = meeting.context.now_ms;
    let root = &meeting.context.journal;
    let answer = |at, name| {
        meeting.label(1, name, "user_assigned");
        owner_ask::with_fixed_clock(jiff::Timestamp::from_millisecond(at).unwrap(), || {
            owner_ask::ask_after_line(root, DAY, "phone", KEY).unwrap()
        });
    };
    let mut seeded = 0;
    let mut poll = |at| {
        let pass = crate::owner_asks::AskPass::seed(
            &meeting.context.journal,
            &std::collections::BTreeMap::new(),
            Some((&meeting.talents.0, &meeting.talents.1)),
            solstone_core_system::work_policy::WorkPolicy {
                lane: solstone_core_system::work_policy::ThinkingLane::Bundled,
                history_confirmed: false,
                backfill_paused: false,
            },
            at,
            &|| Ok(()),
        )
        .unwrap();
        assert!(pass.errors().is_empty(), "{:?}", pass.errors());

        let total: usize = owner_ask::read(root)
            .unwrap()
            .values()
            .map(|a| a.seeded.len())
            .sum();
        if total > seeded {
            seeded = total;
            meeting.think();
        }
        (
            pass.line_due_ms,
            meeting.recorder.requests.lock().unwrap().len(),
        )
    };
    for i in 0..10 {
        let at = start + i * 10_000;
        answer(at, if i % 2 == 0 { "ada" } else { "pat" });
        if i < 9 {
            assert_eq!(
                poll(at + 8_000),
                (Some((at + 15_000).min(start + 90_000)), 1)
            );
        }
    }
    assert_eq!(poll(start + 90_000), (None, 2));
    assert!(meeting.rendered().contains("Pat"));
    answer(start + 100_000, "ada");
    assert_eq!(poll(start + 114_999), (Some(start + 115_000), 2));
    assert_eq!(poll(start + 115_000), (None, 3));
    assert!(meeting.rendered().contains("Ada"));
}
