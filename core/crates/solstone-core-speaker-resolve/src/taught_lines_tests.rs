// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What an owner answer does to a line they had taught.

use solstone_core_speaker_id::corrections::{append_correction, read_corrections};
use solstone_core_speaker_id::labels::patch_labels;

use super::*;
use crate::voiceprint_evidence::VoiceprintEvidence;

const KEY: &str = "120000_300";

fn row(key: &str, source: &str, sentence_id: i64) -> Value {
    json!({"day": DAY, "stream_layout": "named", "stream": STREAM, "segment_key": key,
        "source": source, "sentence_id": sentence_id, "added_at": 1, "last_seen_ts": 1})
}

fn save_sample(root: &Path, id: &str, key: &str, source: &str, sentence_id: i64) {
    solstone_core_entity::save_voiceprints_batch(
        root,
        id,
        &[VoiceprintItem {
            embedding: voice(sentence_id as usize - 1),
            metadata: row(key, source, sentence_id),
        }],
        &encoder(),
    )
    .unwrap();
}

/// What `teach_line` saves for a line: a sample, the label and a correction.
fn teach(root: &Path, key: &str, sentence_id: i64, id: &str) {
    let segment = segment_dir(root, key);
    save_sample(root, id, key, "audio", sentence_id);
    set_label(&segment, sentence_id, Some(id), "user_assigned");
    let correction = json!({"sentence_id": sentence_id, "original_speaker": null,
        "corrected_speaker": id, "original_method": null, "timestamp": 1});
    append_correction(&segment, correction.as_object().unwrap().clone()).unwrap();
}

fn set_label(segment: &Path, sentence_id: i64, speaker: Option<&str>, method: &str) {
    fs::create_dir_all(segment.join("talents")).unwrap();
    let fields = json!({"speaker": speaker, "confidence": "high", "method": method});
    let patch = (sentence_id, fields.as_object().unwrap().clone());
    patch_labels(segment, &[patch], true).unwrap();
}

/// `(speaker, confidence, method)` on a line's label.
fn label(segment: &Path, sentence_id: i64) -> [Value; 3] {
    let bytes = fs::read(segment.join("talents/speaker_labels.json")).unwrap();
    let payload: Value = serde_json::from_slice(&bytes).unwrap();
    let rows = payload["labels"].as_array().unwrap();
    let row = rows
        .iter()
        .find(|row| row["sentence_id"] == sentence_id)
        .unwrap();
    ["speaker", "confidence", "method"].map(|field| row[field].clone())
}

const NO_ONE: [Value; 3] = [Value::Null, Value::Null, Value::Null];

fn taught(id: &str) -> [Value; 3] {
    [json!(id), json!("high"), json!("user_assigned")]
}

/// A person's samples as `(segment, source, line, vector)`, in order.
fn samples(root: &Path, id: &str) -> Vec<(String, String, i64, Vec<f32>)> {
    let Ok(Some(archive)) = solstone_core_entity::try_load_entity_voiceprints_file(root, id) else {
        return Vec::new();
    };
    let mut out = archive
        .metadata
        .iter()
        .zip(archive.embeddings.chunks(256))
        .map(|(raw, vector)| {
            let row: Value = serde_json::from_str(raw).unwrap();
            let text = |key: &str| row[key].as_str().unwrap().to_owned();
            let line = row["sentence_id"].as_i64().unwrap();
            (text("segment_key"), text("source"), line, vector.to_vec())
        })
        .collect::<Vec<_>>();
    out.sort_by(|left, right| (&left.0, &left.1, left.2).cmp(&(&right.0, &right.1, right.2)));
    out
}

fn lines_of(root: &Path, id: &str) -> Vec<(String, String, i64)> {
    samples(root, id)
        .into_iter()
        .map(|(key, source, line, _)| (key, source, line))
        .collect()
}

fn counts(root: &Path, id: &str, sentence_id: i64) -> bool {
    VoiceprintEvidence::load(root).supports(id, &row(KEY, "audio", sentence_id))
}

fn at(key: &str, source: &str, line: i64) -> (String, String, i64) {
    (key.to_owned(), source.to_owned(), line)
}

#[test]
fn giving_a_taught_line_to_anyone_else_takes_back_only_what_it_taught() {
    for (answer, named) in [
        (person("bo"), Some("bo")),
        (LineSpeaker::Owner, Some("owner")),
        (LineSpeaker::Unknown, None),
    ] {
        let root = journal();
        let segment = segment(root.path(), KEY, 3);
        super::segment(root.path(), "121000_300", 3);
        teach(root.path(), KEY, 1, "ada");
        teach(root.path(), KEY, 2, "ada");
        teach(root.path(), "121000_300", 1, "ada");
        // The same line number of another source, and someone else's sample of
        // this very line: neither came from teaching it to ada.
        save_sample(root.path(), "ada", KEY, "sys_audio", 1);
        save_sample(root.path(), "cy", KEY, "audio", 1);
        assert!(counts(root.path(), "ada", 1));

        let set = set_owner_line_labels(root.path(), &[line(&segment, 1)], &answer).unwrap();

        assert_eq!(
            lines_of(root.path(), "ada"),
            [
                at(KEY, "audio", 2),
                at(KEY, "sys_audio", 1),
                at("121000_300", "audio", 1)
            ]
        );
        assert_eq!(lines_of(root.path(), "cy"), [at(KEY, "audio", 1)]);
        for id in ["bo", "owner"] {
            assert_eq!(lines_of(root.path(), id), [], "{id} is taught nothing");
        }
        assert_eq!(label(&segment, 1), NO_ONE);
        assert_eq!(label(&segment, 2), taught("ada"));
        assert!(!counts(root.path(), "ada", 1));
        assert!(counts(root.path(), "ada", 2));
        assert_eq!(entries(&segment)[0].speaker.as_deref(), named);

        // Undoing this answer finds who the owner had taught.
        let prior = set[0].prior.as_ref().unwrap();
        assert_eq!(prior.speaker.as_deref(), Some("ada"));
        assert!(prior.set_at < set[0].set_at, "{prior:?}");
        assert_eq!(prior.fingerprint, entries(&segment)[0].fingerprint);

        let log = read_corrections(&segment).unwrap();
        let last = log.last().unwrap();
        assert_eq!(last["sentence_id"], 1);
        assert_eq!(last["original_speaker"], "ada");
        assert_eq!(last["corrected_speaker"], Value::Null);
        assert_eq!(last["original_method"], "user_assigned");
        assert_eq!(last["correction_kind"], "teaching_withdrawn");
        // A voice brought back from the trash reads when each line was corrected.
        assert!(last["timestamp"].as_i64().unwrap() > 1, "{last}");
    }
}

#[test]
fn undoing_the_answer_names_the_person_again_and_teaches_nothing() {
    let root = journal();
    let segment = segment(root.path(), KEY, 1);
    teach(root.path(), KEY, 1, "ada");
    let set = set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
    let back = take_back(line(&segment, 1), &set[0].set_at, set[0].prior.clone());
    assert_eq!(
        revert(root.path(), &[back]),
        Ok(vec![RevertOutcome::Reverted])
    );
    assert_eq!(entries(&segment)[0].speaker.as_deref(), Some("ada"));
    assert_eq!(samples(root.path(), "ada"), []);
    assert_eq!(label(&segment, 1), NO_ONE);
}

#[test]
fn the_same_person_by_any_id_keeps_what_the_line_taught() {
    let root = journal();
    let segment = segment(root.path(), KEY, 2);
    teach(root.path(), KEY, 1, "ada");
    merge(root.path(), "bo", "ada");
    // A label a merge didn't reach still names the same person.
    set_label(&segment, 2, Some("bo"), "user_corrected");
    let before = tree(root.path());
    let lines = [line(&segment, 1), line(&segment, 2)];
    let set = set_owner_line_labels(root.path(), &lines, &person("ada")).unwrap();
    assert!(set.iter().all(|set| set.prior.is_none()));
    let store = PathBuf::from("chronicle/20260808/mic/120000_300/talents/owner_line_labels.json");
    let lock = store.with_file_name("owner_line_labels.json.lock");
    assert_eq!(
        changed_paths(&before, &tree(root.path())),
        BTreeSet::from([store, lock])
    );
}

#[test]
fn a_line_the_owner_did_not_teach_is_left_as_it_was() {
    let root = journal();
    let segment = segment(root.path(), KEY, 3);
    for (sentence_id, method) in [
        (1, "user_identified"),
        (2, "acoustic"),
        (3, "user_assigned"),
    ] {
        save_sample(root.path(), "ada", KEY, "audio", sentence_id);
        set_label(&segment, sentence_id, Some("ada"), method);
    }
    let labels = segment.join("talents/speaker_labels.json");
    let answer = |sentence_id| {
        let before = (fs::read(&labels).unwrap(), samples(root.path(), "ada"));
        let set = set_owner_line_labels(root.path(), &[line(&segment, sentence_id)], &person("bo"));
        assert_eq!(set.unwrap()[0].prior, None, "line {sentence_id}");
        let after = (fs::read(&labels).unwrap(), samples(root.path(), "ada"));
        assert_eq!(after, before, "line {sentence_id}");
        assert!(read_corrections(&segment).unwrap().is_empty());
    };
    answer(1);
    answer(2);
    // Labels from an earlier transcript number lines that aren't these ones.
    let mut payload: Value = serde_json::from_slice(&fs::read(&labels).unwrap()).unwrap();
    payload["source"] = json!("audio");
    payload["source_sha256"] = json!("0".repeat(64));
    fs::write(&labels, payload.to_string()).unwrap();
    answer(3);
}

#[test]
fn someone_since_deleted_can_still_be_corrected() {
    let root = journal();
    let segment = segment(root.path(), KEY, 1);
    teach(root.path(), KEY, 1, "ada");
    solstone_core_facets::delete_journal_entity(root.path(), "ada").unwrap();
    assert!(!root.path().join("entities/ada").exists());
    set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
    assert_eq!(entries(&segment)[0].speaker.as_deref(), Some("bo"));
    assert_eq!(label(&segment, 1), NO_ONE);
}

#[test]
fn someone_whose_record_is_damaged_is_not_taken_for_deleted() {
    let root = journal();
    let segment = segment(root.path(), KEY, 1);
    teach(root.path(), KEY, 1, "ada");
    let record = root.path().join("entities/ada/entity.json");
    let whole = fs::read(&record).unwrap();
    fs::write(&record, "{").unwrap();
    let before = (label(&segment, 1), read_corrections(&segment).unwrap());
    let answer = || set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo"));
    assert_eq!(answer().unwrap_err().reason_code(), "owner_line_unsaved");
    assert!(file_bytes(&segment).is_none());
    assert_eq!(
        (label(&segment, 1), read_corrections(&segment).unwrap()),
        before
    );
    fs::write(&record, whole).unwrap();
    assert_eq!(samples(root.path(), "ada").len(), 1);
    answer().unwrap();
    assert_eq!(samples(root.path(), "ada"), []);
}

/// Before answers took teaching back, one could sit over a line that still
/// taught. Giving it again settles the line.
#[test]
fn answering_an_already_answered_line_again_takes_its_teaching_back() {
    let root = journal();
    let segment = segment(root.path(), KEY, 1);
    let first = set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
    teach(root.path(), KEY, 1, "ada");
    let again = set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
    let prior = again[0].prior.as_ref().unwrap();
    assert_eq!(prior.set_at, first[0].set_at, "the earlier answer is kept");
    assert_eq!(samples(root.path(), "ada"), []);
    assert_eq!(label(&segment, 1), NO_ONE);
}

/// An earlier answer whose line has since been transcribed again is about
/// other words, so an undo goes back to who was taught.
#[test]
fn an_answer_for_other_words_is_not_what_an_undo_brings_back() {
    let root = journal();
    let segment = segment(root.path(), KEY, 1);
    set_owner_line_labels(root.path(), &[line(&segment, 1)], &LineSpeaker::Unknown).unwrap();
    let words = json!({"start": "00:00:01", "text": "other words", "sentence_id": 1});
    fs::write(
        segment.join("audio.jsonl"),
        jsonl(&[json!({"raw": "audio.flac"}), words]),
    )
    .unwrap();
    teach(root.path(), KEY, 1, "ada");
    let set = set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
    let prior = set[0].prior.as_ref().unwrap();
    assert_eq!(prior.speaker.as_deref(), Some("ada"));
}

/// A voice in the trash comes back if its line was corrected before it went,
/// and not if the owner corrected the line while it was away.
#[test]
fn a_trashed_voice_comes_back_only_if_no_line_of_it_was_corrected_since() {
    use solstone_core_removals::{Action, Page, Surface};
    use solstone_core_retention::NoIndex;
    use solstone_core_trash::TrashError;
    for corrected_first in [true, false] {
        let root = journal();
        let segment = segment(root.path(), KEY, 2);
        teach(root.path(), KEY, 1, "ada");
        teach(root.path(), KEY, 2, "ada");
        let correct = || {
            set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2));
        };
        let surface = || Surface::Web {
            page: Page::Speakers,
        };
        if corrected_first {
            correct();
        }
        let wiped =
            crate::speakers_trash::reset_voice(root.path(), surface(), "ada", true).unwrap();
        let id = wiped.trash.as_ref().unwrap().0.clone();
        assert_eq!(samples(root.path(), "ada"), []);
        if !corrected_first {
            correct();
        }
        let back = solstone_core_trash::attach(
            root.path(),
            &[&crate::speakers_trash::Speakers::new(&NoIndex)],
            &id,
            Action::Recover,
            surface(),
        );
        if corrected_first {
            back.unwrap();
            assert_eq!(lines_of(root.path(), "ada"), [at(KEY, "audio", 2)]);
        } else {
            let Err(TrashError::Held(reason)) = back else {
                panic!("not refused: {back:?}");
            };
            assert!(reason.contains("voice_corrected"), "{reason}");
            assert_eq!(samples(root.path(), "ada"), []);
        }
    }
}

/// A relabel that hears ada on the line again brings back neither the name nor
/// the sample.
#[test]
fn a_relabel_brings_back_neither_the_name_nor_the_sample() {
    let root = journal();
    let segment = recorded_segment(root.path());
    crate::owner_centroid::write_owner_centroid(
        root.path(),
        "owner",
        &crate::owner_centroid::OwnerCentroidWriteInput {
            centroid: voice(0),
            cluster_size: 36,
            timestamp: "2026-08-08T12:00:00+00:00".to_owned(),
            evidence_tier: "standard".to_owned(),
        },
    )
    .unwrap();
    // Two lines sound like ada; only the first was taught and given away.
    teach(root.path(), KEY, 2, "ada");
    set_owner_line_labels(root.path(), &[line(&segment, 2)], &LineSpeaker::Unknown).unwrap();
    let heard = |sentence_id| {
        json!({"sentence_id": sentence_id, "speaker": "ada", "confidence": "high",
            "method": "acoustic", "attribution_policy": 2})
    };
    let digest = {
        use sha2::Digest;
        format!(
            "{:x}",
            sha2::Sha256::digest(fs::read(segment.join("audio.jsonl")).unwrap())
        )
    };
    let metadata = json!({"source": "audio", "source_sha256": digest, "attribution_policy": 2});
    solstone_core_speaker_id::labels::write_full_labels(
        &segment,
        vec![heard(2), heard(3)],
        metadata.as_object().unwrap(),
    )
    .unwrap();
    assert_eq!(label(&segment, 2), NO_ONE);
    assert_eq!(label(&segment, 3)[0], "ada");

    let said = |sentence_id| crate::voiceprint_accumulation::AccumulationLabel {
        sentence_id,
        speaker: Some("ada".to_owned()),
        confidence: Some("high".to_owned()),
        method: Some("acoustic".to_owned()),
    };
    let request = crate::voiceprint_accumulation::AccumulationRequest {
        journal_root: root.path().to_path_buf(),
        day: DAY.to_owned(),
        stream_layout: solstone_core_journal_io::SegmentLayout::Named,
        stream: STREAM.to_owned(),
        segment_key: KEY.to_owned(),
        source: "audio".to_owned(),
        now_ms: 1,
        encoder: encoder(),
        labels: vec![said(2), said(3)],
        embeddings: [2, 3]
            .map(
                |sentence_id| crate::voiceprint_accumulation::AccumulationEmbedding {
                    sentence_id,
                    values: voice(sentence_id as usize - 1),
                },
            )
            .to_vec(),
        entity_ids: vec!["ada".to_owned()],
    };
    crate::voiceprint_accumulation::accumulate_voiceprints(&request).unwrap();
    assert_eq!(lines_of(root.path(), "ada"), [at(KEY, "audio", 3)]);
}

#[test]
fn a_line_given_away_no_longer_marks_the_owners_voice() {
    let root = journal();
    let segment = recorded_segment(root.path());
    teach(root.path(), KEY, 1, "owner");
    teach(root.path(), KEY, 2, "owner");
    let marks = || {
        let archive = solstone_core_entity::try_load_entity_voiceprints_file(root.path(), "owner")
            .unwrap()
            .unwrap();
        crate::owner_provisional::manual_owner_marks(root.path(), "owner", &archive)
            .lines
            .iter()
            .map(|line| line.sentence_id)
            .collect::<Vec<_>>()
    };
    assert_eq!(marks(), [1, 2]);
    set_owner_line_labels(root.path(), &[line(&segment, 2)], &person("ada")).unwrap();
    assert_eq!(marks(), [1]);
}

/// Everything a refused change must leave alone: the answers, the label, the
/// log and the samples.
type Kept = (
    Option<Vec<u8>>,
    [Value; 3],
    Vec<Value>,
    Vec<(String, String, i64, Vec<f32>)>,
);

fn kept(root: &Path, segment: &Path, sentence_id: i64) -> Kept {
    (
        file_bytes(segment),
        label(segment, sentence_id),
        read_corrections(segment).unwrap(),
        samples(root, "ada"),
    )
}

#[test]
fn a_change_that_fails_at_any_step_teaches_what_it_taught_before() {
    // Each step's lock can't be taken while a folder stands in its place.
    for blocked in [
        "entities/ada/voiceprints.npz.lock",
        "chronicle/20260808/mic/121000_300/talents/speaker_corrections.json.lock",
        "chronicle/20260808/mic/121000_300/talents/speaker_labels.json.lock",
        "then",
    ] {
        let root = journal();
        let first = segment(root.path(), KEY, 1);
        let second = segment(root.path(), "121000_300", 1);
        teach(root.path(), KEY, 1, "ada");
        teach(root.path(), "121000_300", 1, "ada");
        let before = [&first, &second].map(|segment| kept(root.path(), segment, 1));
        let lines = [line(&first, 1), line(&second, 1)];
        let change = |fails: bool| {
            set_owner_line_labels_checked_then(
                root.path(),
                &lines,
                &person("bo"),
                &|| Ok(()),
                |_| {
                    assert_eq!(samples(root.path(), "ada"), [], "{blocked}");
                    if fails {
                        Err("the edit wasn't saved")
                    } else {
                        Ok(())
                    }
                },
            )
        };

        let lock = root.path().join(blocked);
        if blocked == "then" {
            assert_eq!(change(true), Ok(Err("the edit wasn't saved")));
        } else {
            let _ = fs::remove_file(&lock);
            fs::create_dir(&lock).unwrap();
            let error = change(false).unwrap_err();
            assert_eq!(
                error.reason_code(),
                "owner_line_unsaved",
                "{blocked}: {error}"
            );
            assert!(
                !error.to_string().contains("put back"),
                "{blocked}: {error}"
            );
        }
        assert_eq!(
            [&first, &second].map(|segment| kept(root.path(), segment, 1)),
            before,
            "{blocked}"
        );

        if blocked != "then" {
            fs::remove_dir(&lock).unwrap();
        }
        assert_eq!(change(false), Ok(Ok(())), "{blocked}");
        assert_eq!(samples(root.path(), "ada"), [], "{blocked}");
        assert_eq!(label(&second, 1), NO_ONE, "{blocked}");
    }
}

#[test]
fn a_file_that_cannot_be_used_does_not_stop_the_answer() {
    let voices = "entities/ada/voiceprints.npz";
    for damage in ["unreadable samples", "samples in a newer form", "log"] {
        let root = journal();
        let segment = segment(root.path(), KEY, 1);
        teach(root.path(), KEY, 1, "ada");
        let path = match damage {
            "log" => segment.join("talents/speaker_corrections.json"),
            _ => root.path().join(voices),
        };
        if damage == "samples in a newer form" {
            let file = fs::File::options()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap();
            let mut archive = zip::ZipWriter::new_append(file).unwrap();
            archive
                .start_file("later.npy", zip::write::SimpleFileOptions::default())
                .unwrap();
            archive.finish().unwrap();
            assert!(counts(root.path(), "ada", 1));
        } else {
            fs::write(&path, "[]").unwrap();
        }
        let damaged = fs::read(&path).unwrap();
        set_owner_line_labels(root.path(), &[line(&segment, 1)], &person("bo")).unwrap();
        assert_eq!(fs::read(&path).unwrap(), damaged, "{damage} is left alone");
        assert_eq!(entries(&segment)[0].speaker.as_deref(), Some("bo"));
        assert_eq!(label(&segment, 1), NO_ONE, "{damage}");
        assert!(!counts(root.path(), "ada", 1), "{damage}");
    }
}

/// Routes hand over a segment as they found it: under the journal's path as
/// given, or with every link resolved.
#[cfg(unix)]
#[test]
fn a_journal_behind_a_link_takes_its_samples_back_too() {
    for resolved in [false, true] {
        let root = journal();
        let linked = tempfile::tempdir().unwrap();
        let link = linked.path().join("journal");
        std::os::unix::fs::symlink(root.path(), &link).unwrap();
        segment(root.path(), KEY, 1);
        teach(root.path(), KEY, 1, "ada");
        let mut segment = segment_dir(&link, KEY);
        if resolved {
            segment = segment.canonicalize().unwrap();
        }
        set_owner_line_labels(&link, &[line(&segment, 1)], &person("bo")).unwrap();
        assert_eq!(samples(root.path(), "ada"), [], "resolved: {resolved}");
        assert_eq!(label(&segment, 1), NO_ONE);
    }
}
