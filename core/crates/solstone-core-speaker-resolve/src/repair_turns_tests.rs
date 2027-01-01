// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A repair that is stopped part way, and one that others write beside.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

use solstone_core_entity::{
    EncoderIdentity, VoiceprintItem, load_entity_voiceprints_file, save_voiceprints_batch,
    try_hold_entity_trust_lock,
};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_removals::{Action, Page, Surface, Unit};
use solstone_core_speaker_id::corrections::append_correction;
use tempfile::{TempDir, tempdir};

use super::*;
use crate::admission::tests::write_resolved_choice;
use crate::long_job::test_control;
use crate::repair_operations::{ledger_path, load_repair_ledger};

const DAY: &str = "20260101";
const OPERATION: &str = "repair_1";

fn entity(root: &Path, id: &str, kind: &str) {
    let dir = root.join("entities").join(id);
    fs::create_dir_all(&dir).unwrap();
    let identity = json!({"id": id, "name": id, "type": kind, "is_principal": id == "owner"});
    fs::write(dir.join("entity.json"), identity.to_string()).unwrap();
}

fn encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "test".to_owned(),
        sha256: "0".repeat(64),
        width: 256,
    }
}

fn add_sample(root: &Path, id: &str, sentence_id: i64) {
    sample(root, id, sentence_id, 9);
}

/// A sample of a voice, from the first recording.
fn sample(root: &Path, id: &str, sentence_id: i64, axis: usize) {
    let item = VoiceprintItem {
        embedding: test_control::voice(axis),
        metadata: json!({
            "day": DAY,
            "stream": "mic",
            "stream_layout": "named",
            "segment_key": "090000_300",
            "source": "audio",
            "sentence_id": sentence_id,
            "added_at": 1_788_000_000_000_i64,
        }),
    };
    save_voiceprints_batch(root, id, &[item], &encoder()).unwrap();
}

fn samples(root: &Path, id: &str) -> usize {
    load_entity_voiceprints_file(root, id).map_or(0, |archive| archive.rows)
}

fn segment(root: &Path, name: &str) -> PathBuf {
    root.join("chronicle").join(DAY).join("mic").join(name)
}

fn write_labels(root: &Path, name: &str, rows: Value) -> Vec<u8> {
    let path = labels_path(&segment(root, name));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let bytes = serde_json::to_vec(&json!({"labels": rows})).unwrap();
    fs::write(path, &bytes).unwrap();
    bytes
}

fn label_bytes(root: &Path, name: &str) -> Vec<u8> {
    fs::read(labels_path(&segment(root, name))).unwrap()
}

/// `(sentence, speaker, method)` of each label row.
fn rows(root: &Path, name: &str) -> Vec<(i64, Option<String>, String)> {
    let labels: Value = serde_json::from_slice(&label_bytes(root, name)).unwrap();
    let text = |row: &Value, field: &str| row[field].as_str().map(str::to_owned);
    labels["labels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["sentence_id"].as_i64().unwrap(),
                text(row, "speaker"),
                text(row, "method").unwrap_or_default(),
            )
        })
        .collect()
}

fn machine(sentence_id: i64, speaker: &str) -> Value {
    json!({"sentence_id": sentence_id, "speaker": speaker, "method": "acoustic", "confidence": "high"})
}

fn by_owner(sentence_id: i64, speaker: &str) -> Value {
    json!({"sentence_id": sentence_id, "speaker": speaker, "method": "user_assigned", "confidence": "high"})
}

/// One line, in the owner's voice.
fn embed(root: &Path, name: &str) {
    test_control::one_line(&segment(root, name), 0);
}

/// An owner with a voice, a person, and two things that aren't people but have
/// voice samples and labels.
fn journal() -> TempDir {
    let temp = tempdir().unwrap();
    let root = temp.path();
    entity(root, "owner", "Person");
    crate::owner_centroid::write_owner_centroid(
        root,
        "owner",
        &crate::owner_centroid::OwnerCentroidWriteInput {
            centroid: test_control::voice(0),
            cluster_size: 1,
            timestamp: "2026-08-08T00:00:00Z".into(),
            evidence_tier: "test".into(),
        },
    )
    .unwrap();
    entity(root, "mira", "Person");
    entity(root, "cafe", "Place");
    add_sample(root, "cafe", 1);
    add_sample(root, "cafe", 2);
    entity(root, "band", "Organization");
    add_sample(root, "band", 1);

    embed(root, "090000_300");
    write_labels(
        root,
        "090000_300",
        json!([machine(1, "cafe"), by_owner(2, "mira")]),
    );
    embed(root, "100000_300");
    write_labels(root, "100000_300", json!([machine(1, "band")]));
    correct(root, "100000_300");
    // Mira's voice, known from a line the owner says is mira's in a recording that is
    // repaired as well.
    sample(root, "mira", 2, 1);
    test_control::one_line(&segment(root, "105000_300"), 1);
    write_labels(root, "105000_300", json!([machine(1, "band")]));
    write_labels(
        root,
        "110000_300",
        json!([machine(1, "band"), machine(2, "mira")]),
    );
    write_labels(root, "120000_300", json!([machine(1, "mira")]));
    temp
}

/// The owner says sentence 1 was mira.
fn correct(root: &Path, name: &str) {
    let correction =
        json!({"sentence_id": 1, "original_speaker": "band", "corrected_speaker": "mira"});
    append_correction(
        &segment(root, name),
        correction.as_object().unwrap().clone(),
    )
    .unwrap();
}

fn run(root: &Path, is_resume: bool) -> Result<Value, String> {
    execute_repair_commit(root, OPERATION, is_resume, 1, &mut |_| {})
}

/// Run a repair while someone else writes between its survey and its first turn.
/// They can: the trust lock is free then.
fn run_beside(root: &Path, writes: impl Fn() + Sync) -> Value {
    execute_repair_commit(root, OPERATION, false, 1, &mut |_| {
        std::thread::scope(|scope| {
            scope.spawn(|| {
                drop(
                    try_hold_entity_trust_lock(root, Duration::ZERO)
                        .expect("the repair kept the trust lock after its survey"),
                );
                writes();
            });
        });
    })
    .unwrap()
}

/// Every file but the operation log, its side files and lock files.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    fn visit(dir: &Path, root: &Path, found: &mut BTreeMap<PathBuf, Vec<u8>>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let rel = path.strip_prefix(root).unwrap().to_path_buf();
            if path.is_dir() {
                visit(&path, root, found);
            } else if !rel.starts_with("health/locks")
                && !rel.starts_with("speakers")
                && path.extension().is_none_or(|kind| kind != "lock")
            {
                found.insert(rel, fs::read(&path).unwrap());
            }
        }
    }
    let mut found = BTreeMap::new();
    visit(root, root, &mut found);
    found
}

#[test]
fn a_repair_stopped_anywhere_and_resumed_ends_like_one_nobody_stopped() {
    let whole = journal();
    let before = files(whole.path());
    test_control::stop_after(None);
    let done = run(whole.path(), false).unwrap();
    let points = test_control::passed();
    assert_eq!(done["summary"]["clean"], true);
    let expected = files(whole.path());

    assert_eq!(
        samples(whole.path(), "cafe") + samples(whole.path(), "band"),
        0
    );
    let owner = || Some("owner".to_owned());
    let mira = || Some("mira".to_owned());
    let first = rows(whole.path(), "090000_300");
    assert_eq!((first[0].0, first[0].1.clone()), (1, owner()));
    assert_eq!(first[1], (2, mira(), "user_assigned".to_owned()));
    assert_eq!(
        rows(whole.path(), "100000_300"),
        [(1, mira(), "user_corrected".to_owned())]
    );
    let by_voice = rows(whole.path(), "105000_300");
    assert_eq!((by_voice[0].0, by_voice[0].1.clone()), (1, mira()));
    assert!(by_voice[0].2.starts_with("acoustic"), "{by_voice:?}");
    assert_eq!(rows(whole.path(), "110000_300"), []);
    assert_eq!(
        before[Path::new("chronicle/20260101/mic/120000_300/talents/speaker_labels.json")],
        label_bytes(whole.path(), "120000_300"),
    );

    // Two points a row and one a turn: two people and four recordings.
    let log = load_repair_ledger(whole.path()).unwrap();
    assert_eq!(log.len(), 12);
    assert_eq!(points, 2 * log.len() + 6);

    std::thread::scope(|scope| {
        for point in 0..points {
            let expected = &expected;
            scope.spawn(move || {
                let temp = journal();
                let root = temp.path();
                test_control::stop_after(Some(point));
                let stopped = catch_unwind(AssertUnwindSafe(|| run(root, false)));
                assert!(stopped.is_err(), "point {point} never came");
                let accepted = !load_repair_ledger(root).unwrap().is_empty();
                if accepted {
                    let status = query_repair_status(root, OPERATION).unwrap();
                    let ended = status["is_completed"] == true;
                    let word = if ended { "completed" } else { "interrupted" };
                    assert_eq!(status["status"], word, "point {point}");
                }
                let done = run(root, accepted).unwrap();
                assert_eq!(done["summary"]["clean"], true, "point {point}");
                assert_eq!(&files(root), expected, "point {point}");
            });
        }
    });
}

#[test]
fn what_others_write_between_the_survey_and_a_turn_survives() {
    let temp = journal();
    let root = temp.path();
    for name in ["130000_300", "140000_300", "150000_300", "160000_300"] {
        write_labels(root, name, json!([machine(1, "cafe")]));
    }
    embed(root, "170000_300");
    write_labels(root, "170000_300", json!([machine(1, "cafe")]));
    entity(root, "theo", "Place");
    add_sample(root, "theo", 1);
    write_labels(root, "180000_300", json!([machine(1, "theo")]));
    for (id, name) in [("pond", "181000_300"), ("pier", "182000_300")] {
        entity(root, id, "Place");
        write_labels(root, name, json!([machine(1, id)]));
    }

    let done = run_beside(root, || {
        // Labels: still in need of repair, and not any more.
        write_labels(
            root,
            "130000_300",
            json!([machine(1, "cafe"), by_owner(2, "mira")]),
        );
        // Someone new, added and named.
        entity(root, "noor", "Person");
        write_labels(root, "140000_300", json!([machine(1, "noor")]));
        // A correction.
        correct(root, "170000_300");
        // A person's type: theo is a person after all.
        entity(root, "theo", "Person");
        // Samples: one more, and one whose details changed.
        add_sample(root, "cafe", 3);
        solstone_core_entity::rewrite_voiceprint_metadata(root, "band", &encoder(), |details| {
            for row in details.iter_mut() {
                row["note"] = json!("changed");
            }
            details.len()
        })
        .unwrap();
        // A place goes to the trash, and another turns out to be mira: a person,
        // so its type is set before the two are merged.
        solstone_core_facets::entity_trash::Entities::new(&solstone_core_retention::NoIndex)
            .trash(root, "pond", Action::EntityDelete, SURFACE)
            .unwrap();
        entity(root, "pier", "Person");
        solstone_core_entity::commit_entity_merge(
            root,
            "pier",
            "mira",
            solstone_core_entity::EntityMergeOptions {
                keep_source_as_aka: true,
            },
            &encoder(),
        )
        .unwrap();
        // One recording goes to the trash, and the folder of another just goes.
        trash(root, "150000_300");
        fs::remove_dir_all(segment(root, "160000_300")).unwrap();
    });

    assert_eq!(done["status"], "completed");
    assert_eq!(done["summary"]["complete"], true);
    assert_eq!(done["summary"]["clean"], true);
    assert_eq!(rows(root, "181000_300"), []);
    assert_eq!(rows(root, "182000_300")[0].1.as_deref(), Some("mira"));
    let mira = |sentence, method: &str| (sentence, Some("mira".to_owned()), method.to_owned());
    assert_eq!(rows(root, "130000_300"), [mira(2, "user_assigned")]);
    assert_eq!(
        label_bytes(root, "140000_300"),
        serde_json::to_vec(&json!({"labels": [machine(1, "noor")]})).unwrap()
    );
    assert_eq!(rows(root, "170000_300"), [mira(1, "user_corrected")]);
    assert_eq!(samples(root, "theo"), 1);
    assert_eq!(rows(root, "180000_300")[0].1.as_deref(), Some("theo"));
    assert_eq!(samples(root, "cafe") + samples(root, "band"), 0);
    assert!(!segment(root, "160000_300").exists());
    let left = fs::read_dir(segment(root, "150000_300"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(left, ["tombstone.json"]);
}

const SURFACE: Surface = Surface::Web {
    page: Page::Speakers,
};

fn trash(root: &Path, name: &str) {
    let (day, stream) = (DAY.to_owned(), "mic".to_owned());
    solstone_core_retention::recording_trash::Recordings::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        root,
        &solstone_core_retention::Target {
            day: day.clone(),
            stream: stream.clone(),
            dir: name.to_owned(),
        },
        Unit::Segment {
            day,
            stream,
            segment: name.to_owned(),
        },
        Action::SegmentDelete,
        SURFACE,
    )
    .unwrap();
}

/// Someone named after the survey can turn out not to be a person, and a
/// recording can turn up. Neither is this repair's, and it says so.
#[test]
fn what_turns_up_while_a_repair_runs_is_counted_as_left() {
    let temp = journal();
    let root = temp.path();
    let done = run_beside(root, || {
        entity(root, "park", "Place");
        add_sample(root, "park", 1);
        write_labels(root, "190000_300", json!([machine(1, "park")]));
    });
    let left = json!({
        "complete": true, "clean": false,
        "planned_removals_count": 1, "planned_segments_count": 1,
        "left_alone": {},
    });
    assert_eq!(done["summary"], left);
    assert_eq!(
        query_repair_status(root, OPERATION).unwrap()["summary"],
        left
    );

    let again = execute_repair_commit(root, "repair_2", false, 1, &mut |_| {}).unwrap();
    assert_eq!(again["summary"]["clean"], true);
}

/// What one repair can't fix the next can't either. It stays as it was, is counted with
/// the reason, and doesn't keep anything else from being repaired.
#[test]
fn what_a_repair_cannot_fix_is_left_as_it_was_and_counted() {
    let temp = journal();
    let root = temp.path();
    // The owner's answer was given to an earlier transcript.
    let answered = json!({"labels": [machine(1, "cafe"), by_owner(2, "mira")], "source_sha256": "0".repeat(64)});
    fs::write(
        labels_path(&segment(root, "090000_300")),
        answered.to_string(),
    )
    .unwrap();
    // A correction of no line, a transcript that isn't text, voice data that isn't, voice
    // data with no voices in it, and a name the owner said is someone who is gone.
    for name in [
        "200000_300",
        "201000_300",
        "202000_300",
        "204000_300",
        "205000_300",
    ] {
        embed(root, name);
        write_labels(root, name, json!([machine(1, "cafe")]));
    }
    fs::write(
        corrections_path(&segment(root, "200000_300")),
        json!({"corrections": [{"sentence_id": "one", "corrected_speaker": "mira"}]}).to_string(),
    )
    .unwrap();
    fs::write(segment(root, "201000_300").join("audio.jsonl"), [0xff]).unwrap();
    fs::write(segment(root, "202000_300").join("audio.npz"), b"no").unwrap();
    let mut empty = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    empty
        .start_file("encoder.npy", zip::write::SimpleFileOptions::default())
        .unwrap();
    std::io::Write::write_all(&mut empty, &test_control::model()).unwrap();
    let empty = empty.finish().unwrap().into_inner();
    fs::write(segment(root, "204000_300").join("audio.npz"), empty).unwrap();
    let named = segment(root, "205000_300").join("talents/speakers.json");
    fs::write(named, r#"["Sam"]"#).unwrap();
    write_resolved_choice(root, "Sam", "gone");
    // Samples kept with something this version doesn't know.
    entity(root, "kiosk", "Place");
    add_sample(root, "kiosk", 1);
    let kiosk = root.join("entities/kiosk/voiceprints.npz");
    let archive = fs::OpenOptions::new().read(true).write(true).open(&kiosk);
    let mut archive = zip::ZipWriter::new_append(archive.unwrap()).unwrap();
    archive
        .start_file("later.npy", zip::write::SimpleFileOptions::default())
        .unwrap();
    archive.finish().unwrap();
    // This one the owner deletes, so nothing is left of it to count.
    write_labels(root, "203000_300", json!([machine(1, "cafe")]));

    let left = [
        "chronicle/20260101/mic/090000_300",
        "chronicle/20260101/mic/20",
        "entities/kiosk",
    ];
    let kept = |root: &Path| {
        let mut files = files(root);
        files.retain(|path, _| {
            let path = path.to_str().unwrap().replace('\\', "/");
            left.iter().any(|start| path.starts_with(start)) && !path.contains("203000_300")
        });
        files
    };
    let before = kept(root);
    let done = run_beside(root, || trash(root, "203000_300"));
    let summary = json!({
        "complete": true, "clean": false,
        "planned_removals_count": 1, "planned_segments_count": 6,
        "left_alone": {"older_transcript": 1, "recording_unusable": 5, "samples_unusable": 1},
    });
    assert_eq!(
        (&done["status"], &done["summary"]),
        (&json!("completed"), &summary)
    );
    assert_eq!(kept(root), before);
    assert_eq!(rows(root, "110000_300"), []);
    assert_eq!(samples(root, "cafe") + samples(root, "band"), 0);
    let status = query_repair_status(root, OPERATION).unwrap();
    assert_eq!(status["summary"], summary);

    let again = execute_repair_commit(root, "repair_2", false, 1, &mut |_| {}).unwrap();
    assert_eq!(again["summary"], summary);
    assert_eq!(kept(root), before);
}

/// Without knowing the owner or their voice nobody can be named, so a repair would clear
/// every name it came to. It doesn't start, or stops where it is.
#[test]
fn a_repair_that_cannot_tell_the_owner_changes_nothing_and_resumes() {
    type Damage = fn(&Path);
    let voice: Damage = |root| fs::write(root.join(OWNER_VOICE), b"no").unwrap();
    let identity: Damage = |root| {
        let person = json!({"id": "owner", "name": "owner", "type": "Person"});
        fs::write(root.join(OWNER), person.to_string()).unwrap();
    };
    for (damage, reason) in [
        (voice, OWNER_VOICE_UNREADABLE_REASON),
        (identity, OWNER_IDENTITY_INVALID_REASON),
    ] {
        // Before it starts.
        let temp = journal();
        let root = temp.path();
        damage(root);
        let before = files(root);
        let refused = run(root, false).unwrap_err();
        assert!(refused.contains(reason), "{refused}");
        assert_eq!(files(root), before);
        assert_eq!(load_repair_ledger(root).unwrap(), []);

        // While it runs: at a person's turn, and with no samples to remove at a recording's.
        for first_turn_is_a_recording in [false, true] {
            let temp = journal();
            let root = temp.path();
            if first_turn_is_a_recording {
                for id in ["cafe", "band"] {
                    fs::remove_file(root.join("entities").join(id).join("voiceprints.npz"))
                        .unwrap();
                }
            }
            let good = files(root);
            let mut damaged = BTreeMap::new();
            let stopped = execute_repair_commit(root, OPERATION, false, 1, &mut |_| {
                damage(root);
                damaged = files(root);
            });
            assert_eq!(stopped.unwrap_err(), reason);
            assert_eq!(files(root), damaged);
            let failures = |stage: &str| {
                let log = load_repair_ledger(root).unwrap();
                log.iter()
                    .filter(|row| matches!(row, RepairEvent::AttemptFailed { stage: at, retryable: true, .. } if at == stage))
                    .count()
            };
            assert_eq!(failures("execution"), 1);
            let status = query_repair_status(root, OPERATION).unwrap();
            assert_eq!(
                (&status["status"], &status["is_active"]),
                (&json!("failed"), &json!(false))
            );
            assert_eq!(status["latest_failure"]["detail"], reason);

            // Still so when it resumes, and then put right.
            assert!(run(root, true).unwrap_err().contains(reason));
            assert_eq!(failures("owner"), 1);
            for path in [OWNER, OWNER_VOICE] {
                fs::write(root.join(path), &good[Path::new(path)]).unwrap();
            }
            assert_eq!(run(root, true).unwrap()["summary"]["clean"], true);
        }
    }
}

const OWNER: &str = "entities/owner/entity.json";
const OWNER_VOICE: &str = "entities/owner/owner_centroid.npz";

/// An owner who never saved a voice has a journal that names nobody. A repair clears the
/// wrong names there, and keeps what the owner said and about which transcript.
#[test]
fn a_repair_finishes_for_an_owner_with_no_saved_voice() {
    let temp = journal();
    let root = temp.path();
    fs::remove_file(root.join(OWNER_VOICE)).unwrap();
    let about = "0".repeat(64);
    let answered = json!({"labels": [machine(1, "cafe"), by_owner(2, "mira")], "source": "audio", "source_sha256": about});
    let path = labels_path(&segment(root, "090000_300"));
    fs::write(&path, answered.to_string()).unwrap();

    let done = run(root, false).unwrap();
    assert_eq!(done["summary"]["clean"], true);
    assert_eq!(done["summary"]["left_alone"], json!({}));
    let mira = (2, Some("mira".to_owned()), "user_assigned".to_owned());
    assert_eq!(rows(root, "090000_300"), [mira]);
    let after: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(
        (&after["source"], &after["source_sha256"]),
        (&json!("audio"), &json!(about))
    );
    for name in ["100000_300", "105000_300", "110000_300"] {
        assert_eq!(rows(root, name), []);
    }
}

/// A merge that stopped part way has captured files a repair writes, so it is settled
/// first. While it can't be, nothing is written.
#[test]
fn a_half_done_merge_is_settled_before_a_repair_writes() {
    let temp = journal();
    let root = temp.path();
    let merge = root.join("health/entity-merge-recovery/state.json");
    let refused = execute_repair_commit(root, OPERATION, false, 1, &mut |_| {
        fs::create_dir_all(merge.parent().unwrap()).unwrap();
        fs::write(&merge, "{}").unwrap();
    });
    assert!(refused.is_err());
    let before = files(root);
    assert!(run(root, true).is_err());
    assert!(execute_repair_commit(root, "repair_2", false, 1, &mut |_| {}).is_err());
    assert_eq!(files(root), before);
    assert_eq!(rows(root, "110000_300").len(), 2);

    fs::write(&merge, r#"{"source_committed":true}"#).unwrap();
    assert_eq!(run(root, true).unwrap()["summary"]["clean"], true);
    assert!(!merge.exists());
}

/// Nobody can change the people or the recordings under a survey, or under a repair that has
/// worked out what to write and not written it yet.
#[test]
fn a_survey_and_a_recordings_turn_keep_entity_trust_to_the_end() {
    let temp = journal();
    let root = temp.path().to_path_buf();
    let held = Rc::new(Cell::new(0));
    let count = held.clone();
    let at = root.clone();
    test_control::look_with(move || {
        let writer = std::thread::scope(|scope| {
            let wait = || try_hold_entity_trust_lock(&at, Duration::ZERO).is_ok();
            scope.spawn(wait).join().unwrap()
        });
        count.set(count.get() + usize::from(!writer));
    });
    run(&root, false).unwrap();
    // Both surveys, and before and after each of four recordings' two log rows.
    assert_eq!(held.get(), 2 + 4 * 4);
}

/// An attempt reads as running until it has let go of the execution lock, so whoever sees it
/// stopped can resume it.
#[test]
fn a_repair_that_reads_as_stopped_can_be_resumed() {
    let temp = journal();
    let root = temp.path().to_path_buf();
    let identity = journal_identity(&root).unwrap();
    let stopped = Rc::new(Cell::new(false));
    let seen = stopped.clone();
    let at = root.clone();
    test_control::look_with(move || {
        if !RUNNING.read(identity, OPERATION, |is_running| is_running) {
            assert!(
                acquire_repair_lock(&at).is_ok(),
                "stopped, but not free yet"
            );
            seen.set(true);
        }
    });
    let attempt = execute_repair_commit(&root, OPERATION, false, 1, &mut |_| {
        fs::write(root.join(OWNER_VOICE), b"no").unwrap();
    });
    assert!(attempt.is_err());
    assert!(stopped.get());
}

/// One row of every kind, as saved before a repair looked again at each turn.
/// Its recording changed after the attempt wrote down what it meant to write.
#[test]
fn an_older_log_loads_and_its_operation_resumes() {
    let temp = journal();
    let root = temp.path();
    let zeros = "0".repeat(64);
    let log = format!(
        r#"{{"event":"accepted","schema_version":1,"operation_id":"repair_0","timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"attempt_started","schema_version":1,"operation_id":"repair_0","attempt_id":"attempt_0","timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"completed","schema_version":1,"operation_id":"repair_0","attempt_id":"attempt_0","summary":{{"complete":true,"clean":true,"planned_removals_count":0,"planned_segments_count":0}},"timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"accepted","schema_version":1,"operation_id":"repair_1","timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"attempt_started","schema_version":1,"operation_id":"repair_1","attempt_id":"attempt_1","timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"prepared","schema_version":1,"operation_id":"repair_1","attempt_id":"attempt_1","planned_segments":[{{"day":"20260101","stream_layout":"named","stream":"mic","segment_name":"090000_300","label_sha256":"{zeros}","corrections_sha256":"{zeros}"}}],"timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"write_intent","schema_version":1,"operation_id":"repair_1","attempt_id":"attempt_1","intent_id":"intent_1","day":"20260101","stream_layout":"named","stream":"mic","segment_name":"110000_300","expected_current_label_sha256":"{zeros}","expected_corrections_sha256":"{zeros}","intended_payload_sha256":"{zeros}","intended_payload":{{"labels":[]}},"timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"checkpoint","schema_version":1,"operation_id":"repair_1","attempt_id":"attempt_1","intent_id":"intent_0","day":"20260101","stream_layout":"named","stream":"mic","segment_name":"090000_300","timestamp":"2026-01-01T00:00:00Z"}}
{{"event":"attempt_failed","schema_version":1,"operation_id":"repair_1","attempt_id":"attempt_1","stage":"resume_matrix","detail":"resumable conflict","retryable":true,"timestamp":"2026-01-01T00:00:00Z"}}
"#
    );
    fs::create_dir_all(root.join("speakers")).unwrap();
    fs::write(ledger_path(root), &log).unwrap();
    assert_eq!(load_repair_ledger(root).unwrap().len(), 9);
    assert_eq!(
        query_repair_status(root, "repair_0").unwrap()["status"],
        "completed"
    );
    let failed = query_repair_status(root, OPERATION).unwrap();
    assert_eq!(failed["latest_failure"]["stage"], "resume_matrix");

    assert_eq!(run(root, true).unwrap()["summary"]["clean"], true);
    let after = fs::read_to_string(ledger_path(root)).unwrap();
    assert!(after.starts_with(&log), "a saved row changed");
    let superseded = load_repair_ledger(root).unwrap().into_iter().any(|row| {
        matches!(row, RepairEvent::WriteIntent { supersedes_intent_id: Some(id), stream_layout: SegmentLayout::Named, .. } if id == "intent_1")
    });
    assert!(
        superseded,
        "the new intent doesn't name the one it replaces"
    );
}

/// The log's last line can be cut short, inside a character or not, or only
/// lack its newline. None of those stops a job. A damaged line before it does.
#[test]
fn a_log_with_a_damaged_line_still_starts_resumes_and_answers() {
    let accepted = json!({"event": "accepted", "schema_version": 1, "operation_id": OPERATION, "timestamp": "2026-01-01T00:00:00Z"}).to_string();
    let started = json!({"event": "attempt_started", "schema_version": 1, "operation_id": OPERATION, "attempt_id": "attempt_é", "timestamp": "2026-01-01T00:00:00Z"}).to_string();
    let inside_a_character = started.find('é').unwrap() + 1;
    let (cut, split) = (
        &started.as_bytes()[..20],
        &started.as_bytes()[..inside_a_character],
    );
    let line = |bytes: &[u8]| [bytes, b"\n"].concat();
    let whole = line(accepted.as_bytes());

    for (what, log, attempt) in [
        ("cut", [&whole, cut].concat(), Value::Null),
        (
            "cut inside a character",
            [&whole, split].concat(),
            Value::Null,
        ),
        (
            "no newline",
            [&whole, started.as_bytes()].concat(),
            json!("attempt_é"),
        ),
    ] {
        // A new job reads the log the same way, so one shape stands for it.
        let starts_new = what == "cut inside a character";
        for (operation, is_resume) in [(OPERATION, true), ("repair_2", false)] {
            if !is_resume && !starts_new {
                continue;
            }
            let temp = journal();
            let root = temp.path();
            fs::create_dir_all(root.join("speakers")).unwrap();
            fs::write(ledger_path(root), &log).unwrap();
            let status = query_repair_status(root, OPERATION).unwrap();
            assert_eq!(status["latest_attempt_id"], attempt, "{what}");
            assert_eq!(
                fs::read(ledger_path(root)).unwrap(),
                log,
                "{what}: status wrote"
            );

            let done = execute_repair_commit(root, operation, is_resume, 1, &mut |_| {}).unwrap();
            assert_eq!(done["summary"]["clean"], true, "{what}");
            let kept = load_repair_ledger(root).unwrap();
            let kept_attempt = kept.iter().any(
                |row| matches!(row, RepairEvent::AttemptStarted { attempt_id, .. } if attempt_id == "attempt_é"),
            );
            assert_eq!(kept_attempt, attempt != Value::Null, "{what}");
        }
    }

    let temp = journal();
    let root = temp.path();
    let log = [line(split), whole].concat();
    fs::create_dir_all(root.join("speakers")).unwrap();
    fs::write(ledger_path(root), &log).unwrap();
    let before = files(root);
    assert!(query_repair_status(root, OPERATION).is_err());
    assert!(run(root, true).is_err());
    assert!(execute_repair_commit(root, "repair_2", false, 1, &mut |_| {}).is_err());
    assert_eq!(fs::read(ledger_path(root)).unwrap(), log);
    assert_eq!(files(root), before);
}

#[cfg(feature = "full-tests")]
#[test]
fn a_waiting_writer_gets_entity_trust_between_a_repairs_turns() {
    let temp = journal();
    let root = temp.path();
    for minute in 10..20 {
        write_labels(
            root,
            &format!("20{minute}00_300"),
            json!([machine(1, "cafe")]),
        );
    }
    test_control::assert_a_waiter_gets_in(
        root,
        || {
            let request = StartRepairRequest {
                operation_id: Some(OPERATION.to_owned()),
                commit: true,
                now_ms: 1,
            };
            assert!(matches!(
                launch_repair(root, request),
                Ok(RepairLaunch::Running(_))
            ));
        },
        || query_repair_status(root, OPERATION).unwrap()["status"] == "running",
    );
}
