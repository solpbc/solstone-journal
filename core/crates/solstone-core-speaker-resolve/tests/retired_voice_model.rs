// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recordings whose voice data came from the speaker model retired on
//! 2026-04-24 hold vectors from a different space. Their files carry no
//! encoder member. These contracts cover what the journal does with them.

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Value, json};
use solstone_core_entity::{EncoderIdentity, VoiceprintItem, save_voiceprints_batch};
use solstone_core_journal_io::SegmentLayout;
use solstone_core_npy::write_npy;
use solstone_core_speaker_resolve::backfill::{execute_backfill_member, plan_backfill_segments};
use solstone_core_speaker_resolve::backfill_operations::{
    BackfillCheckpointOutcome, BackfillSegmentKey,
};
use solstone_core_speaker_resolve::owner_centroid::{
    OwnerCentroidWriteInput, write_owner_centroid,
};
use solstone_core_speaker_resolve::resolve::{ResolveOutcome, resolve};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

static NEXT: AtomicUsize = AtomicUsize::new(0);

struct TempDir(PathBuf);
impl TempDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "solstone-retired-model-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).expect("temp");
        Self(path)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Model {
    Retired,
    Current,
}

/// 2026-11-01T00:00:00Z.
const NOW_MS: i64 = 1_793_491_200_000;

fn axis(index: usize) -> Vec<f32> {
    let mut values = vec![0.0; 256];
    values[index] = 1.0;
    values
}

/// A non-negative unit vector, the shape the retired model's output took.
fn flat_positive() -> Vec<f32> {
    vec![1.0 / 16.0; 256]
}

fn npz(path: &Path, rows: &[(i32, Vec<f32>)], model: Model) {
    let floats = rows
        .iter()
        .flat_map(|(_, row)| row.iter().flat_map(|value| value.to_le_bytes()))
        .collect::<Vec<_>>();
    let ids = rows
        .iter()
        .flat_map(|(id, _)| id.to_le_bytes())
        .collect::<Vec<_>>();
    let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer.start_file("embeddings.npy", options).unwrap();
    writer
        .write_all(&write_npy(
            "<f4",
            &format!("({}, 256)", rows.len()),
            &floats,
        ))
        .unwrap();
    writer.start_file("statement_ids.npy", options).unwrap();
    writer
        .write_all(&write_npy("<i4", &format!("({},)", rows.len()), &ids))
        .unwrap();
    if model == Model::Current {
        let name = "wespeaker-resnet34-256";
        let utf32 = name
            .chars()
            .flat_map(|c| u32::from(c).to_le_bytes())
            .collect::<Vec<_>>();
        writer.start_file("encoder.npy", options).unwrap();
        writer
            .write_all(&write_npy(&format!("<U{}", name.len()), "()", &utf32))
            .unwrap();
    }
    fs::write(path, writer.finish().unwrap().into_inner()).unwrap();
}

fn recording(root: &Path, day: &str) -> PathBuf {
    let path = root.join(format!("chronicle/{day}/mic/100000_300"));
    fs::create_dir_all(path.join("talents")).unwrap();
    path
}

fn labels(segment: &Path, value: &Value) {
    fs::write(
        segment.join("talents/speaker_labels.json"),
        value.to_string(),
    )
    .unwrap();
}

fn read_labels(segment: &Path) -> Value {
    serde_json::from_slice(&fs::read(segment.join("talents/speaker_labels.json")).unwrap()).unwrap()
}

fn entity(root: &Path, id: &str, name: &str, principal: bool) {
    let path = root.join("entities").join(id);
    fs::create_dir_all(&path).unwrap();
    fs::write(
        path.join("entity.json"),
        json!({"id":id,"name":name,"type":"Person","is_principal":principal}).to_string(),
    )
    .unwrap();
}

fn owner(root: &Path) {
    entity(root, "owner", "Owner", true);
    write_owner_centroid(
        root,
        "owner",
        &OwnerCentroidWriteInput {
            centroid: axis(0),
            cluster_size: 30,
            timestamp: "2026-10-01T00:00:00Z".into(),
            evidence_tier: "standard".into(),
        },
    )
    .unwrap();
}

fn encoder() -> EncoderIdentity {
    EncoderIdentity {
        id: "test".into(),
        sha256: "0".repeat(64),
        width: 256,
    }
}

fn key(day: &str) -> BackfillSegmentKey {
    BackfillSegmentKey {
        day: day.into(),
        stream_layout: SegmentLayout::Named,
        stream: "mic".into(),
        segment_key: "100000_300".into(),
    }
}

fn mtime(path: &Path) -> std::time::SystemTime {
    fs::metadata(path).unwrap().modified().unwrap()
}

#[test]
fn the_daily_catch_up_clears_names_on_retired_model_recordings_and_keeps_hand_names() {
    let t = TempDir::new();
    let root = t.path();
    owner(root);
    entity(root, "alice", "Alice", false);

    // An old recording an earlier update named by voice, beside hand names.
    let old = recording(root, "20260410");
    npz(
        &old.join("mic_audio.npz"),
        &(1..=6).map(|id| (id, flat_positive())).collect::<Vec<_>>(),
        Model::Retired,
    );
    let hand = json!([
        {"sentence_id":3,"speaker":"owner","confidence":"high","method":"user_assigned"},
        {"sentence_id":4,"speaker":"alice","confidence":"high","method":"user_confirmed"},
        {"sentence_id":5,"speaker":"alice","confidence":"high","method":"user_corrected"},
        {"sentence_id":6,"speaker":"alice","confidence":"high","method":"user_identified"}
    ]);
    let mut all = vec![
        json!({"sentence_id":1,"speaker":"alice","confidence":"high","method":"acoustic"}),
        json!({"sentence_id":2,"speaker":"owner","confidence":"high","method":"owner_centroid"}),
    ];
    all.extend(hand.as_array().unwrap().iter().cloned());
    labels(&old, &json!({"labels":all}));
    let corrections = old.join("talents/speaker_corrections.json");
    fs::write(&corrections, r#"{"corrections":[{"sentence_id":5}]}"#).unwrap();
    let owner_lines = root.join("talents/owner_line_labels.json");
    fs::create_dir_all(owner_lines.parent().unwrap()).unwrap();
    fs::write(&owner_lines, r#"{"lines":[]}"#).unwrap();
    let corrections_before = fs::read(&corrections).unwrap();
    let owner_lines_before = fs::read(&owner_lines).unwrap();

    // An old recording holding only hand names: nothing to clear.
    let hand_only = recording(root, "20260411");
    npz(
        &hand_only.join("mic_audio.npz"),
        &[(1, flat_positive())],
        Model::Retired,
    );
    labels(
        &hand_only,
        &json!({"labels":[{"sentence_id":1,"speaker":"owner","method":"user_assigned"}]}),
    );
    let hand_only_bytes = fs::read(hand_only.join("talents/speaker_labels.json")).unwrap();

    // An old recording with two sources; the first sorted one is old-model.
    let multi = recording(root, "20260412");
    npz(
        &multi.join("audio.npz"),
        &[(1, flat_positive())],
        Model::Retired,
    );
    npz(
        &multi.join("sys_audio.npz"),
        &[(1, axis(0))],
        Model::Current,
    );
    labels(
        &multi,
        &json!({"labels":[{"sentence_id":1,"speaker":"alice","method":"acoustic"}]}),
    );

    // A current recording with names: protected, untouched.
    let current = recording(root, "20261020");
    npz(
        &current.join("mic_audio.npz"),
        &[(1, axis(1))],
        Model::Current,
    );
    labels(
        &current,
        &json!({"labels":[{"sentence_id":1,"speaker":"alice","method":"acoustic"}]}),
    );
    let current_labels = current.join("talents/speaker_labels.json");
    let current_bytes = fs::read(&current_labels).unwrap();
    let current_mtime = mtime(&current_labels);

    // A current recording left with a placeholder before the voice was saved.
    let placeholder = recording(root, "20261021");
    fs::write(
        placeholder.join("mic_audio.jsonl"),
        "{}\n{\"sentence_id\":1,\"start\":0,\"text\":\"A current statement.\"}\n",
    )
    .unwrap();
    npz(
        &placeholder.join("mic_audio.npz"),
        &[(1, axis(0))],
        Model::Current,
    );
    labels(
        &placeholder,
        &json!({"labels":[],"skipped":true,"reason":"no_owner_centroid"}),
    );

    let plan = plan_backfill_segments(root, false).unwrap();
    let days = plan
        .to_process
        .iter()
        .map(|key| key.day.as_str())
        .collect::<Vec<_>>();
    assert_eq!(days, ["20260410", "20260412", "20261021"], "{plan:?}");
    assert_eq!(plan.retired_skipped, 1);
    assert_eq!(plan.protected_skipped, 1);

    match resolve(
        root,
        "20260412",
        "mic",
        "100000_300",
        SegmentLayout::Named,
        true,
        NOW_MS,
    )
    .unwrap()
    {
        ResolveOutcome::RetiredVoiceModel { source } => assert_eq!(source, "audio"),
        other => panic!("plan and resolve read the same file: {other:?}"),
    }

    for (day, dir) in [
        ("20260410", &old),
        ("20260412", &multi),
        ("20261021", &placeholder),
    ] {
        let (outcome, detail) = execute_backfill_member(root, &key(day), dir, true, false, NOW_MS);
        assert_eq!(
            outcome,
            BackfillCheckpointOutcome::Processed,
            "{day} {detail:?}"
        );
    }

    let cleared = read_labels(&old);
    assert_eq!(cleared["labels"], hand, "only the hand names stay");
    assert_eq!(cleared["skipped"], true);
    assert_eq!(cleared["reason"], "retired_voice_model");
    assert_eq!(read_labels(&multi)["labels"], json!([]));
    assert_eq!(fs::read(&corrections).unwrap(), corrections_before);
    assert_eq!(fs::read(&owner_lines).unwrap(), owner_lines_before);
    assert_eq!(
        fs::read(hand_only.join("talents/speaker_labels.json")).unwrap(),
        hand_only_bytes
    );
    assert_eq!(fs::read(&current_labels).unwrap(), current_bytes);
    assert_eq!(mtime(&current_labels), current_mtime);
    let restored = read_labels(&placeholder);
    assert_eq!(
        restored["labels"][0]["speaker"], "owner",
        "a current recording is named by voice again: {restored}"
    );

    // A second daily run has nothing left to clear.
    let old_labels = old.join("talents/speaker_labels.json");
    let old_mtime = mtime(&old_labels);
    let again = plan_backfill_segments(root, false).unwrap();
    assert!(again.to_process.is_empty(), "{again:?}");
    assert_eq!(mtime(&old_labels), old_mtime);
}

#[test]
fn an_unreadable_labels_file_on_a_retired_model_recording_is_left_alone() {
    let t = TempDir::new();
    let root = t.path();
    owner(root);
    let old = recording(root, "20260410");
    npz(
        &old.join("mic_audio.npz"),
        &[(1, flat_positive())],
        Model::Retired,
    );
    let path = old.join("talents/speaker_labels.json");
    fs::write(&path, b"{\"labels\":[{\"sentence_id\":1,").unwrap();
    let before = fs::read(&path).unwrap();

    let plan = plan_backfill_segments(root, false).unwrap();
    assert!(plan.to_process.is_empty());
    assert_eq!(plan.gap_skipped, 1);

    let result = solstone_core_speaker_id::labels::write_stub_labels_strict_checked(
        &old,
        "retired_voice_model",
        &|| Ok(()),
    );
    assert!(result.is_err(), "a clear never writes hand labels away");
    assert_eq!(fs::read(&path).unwrap(), before);
}

/// Midnight UTC of a `YYYYMMDD` day, in milliseconds.
fn added_at_ms(day: &str) -> i64 {
    match day {
        "20261020" => 1_792_454_400_000,
        "20260410" => 1_775_779_200_000,
        other => panic!("no timestamp for {other}"),
    }
}

/// Saves `count` rows for `entity_id` from `segment`, whose labels name the
/// person so each row counts as evidence.
fn rows_from(
    root: &Path,
    entity_ids: &[&str],
    day: &str,
    count: i64,
    vector: &[f32],
    model: Model,
) {
    let segment = recording(root, day);
    npz(
        &segment.join("mic_audio.npz"),
        &(1..=count)
            .map(|id| (i32::try_from(id).unwrap(), vector.to_vec()))
            .collect::<Vec<_>>(),
        model,
    );
    let evidence = entity_ids
        .iter()
        .map(|id| json!({"entity_id":id,"sources":["speakers"]}))
        .collect::<Vec<_>>();
    labels(
        &segment,
        &json!({"labels":[],"candidate_evidence":evidence}),
    );
    for entity_id in entity_ids {
        let items = (1..=count)
            .map(|id| VoiceprintItem {
                embedding: vector.to_vec(),
                metadata: json!({"day":day,"stream":"mic","stream_layout":"named",
                                 "segment_key":"100000_300","source":"mic_audio",
                                 "sentence_id":id,"added_at":added_at_ms(day)}),
            })
            .collect::<Vec<_>>();
        save_voiceprints_batch(root, entity_id, &items, &encoder()).unwrap();
    }
}

#[test]
fn a_voice_mostly_built_from_retired_model_rows_still_names_its_person() {
    let t = TempDir::new();
    let root = t.path();
    owner(root);
    entity(root, "bob", "Bob", false);
    entity(root, "carl", "Carl", false);
    // Bob: two current rows and many old ones. Carl: old rows only.
    rows_from(root, &["bob"], "20261020", 2, &axis(1), Model::Current);
    rows_from(
        root,
        &["bob", "carl"],
        "20260410",
        200,
        &flat_positive(),
        Model::Retired,
    );

    let target = recording(root, "20261031");
    npz(
        &target.join("mic_audio.npz"),
        &[(1, axis(1))],
        Model::Current,
    );
    fs::write(target.join("talents/speakers.json"), r#"["Bob","Carl"]"#).unwrap();
    let ResolveOutcome::Resolved(output) = resolve(
        root,
        "20261031",
        "mic",
        "100000_300",
        SegmentLayout::Named,
        true,
        NOW_MS,
    )
    .unwrap() else {
        panic!("expected resolved");
    };
    assert_eq!(
        output.labels[0].speaker.as_deref(),
        Some("bob"),
        "{:?}",
        output.labels
    );
    assert_eq!(output.metadata.voiceprint_versions.get("bob"), Some(&2));
    assert_eq!(
        output.metadata.voiceprint_versions.get("carl"),
        None,
        "a voice with only old-model rows names nobody"
    );
}
