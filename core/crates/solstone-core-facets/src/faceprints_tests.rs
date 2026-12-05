// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc
#![allow(clippy::disallowed_methods, clippy::unwrap_used)]
use serde_json::{Map, Value, json};
use solstone_core_entity::faceprints::{self, accumulation};
use std::{fs, path::Path};

pub(crate) fn fixture(root: &Path) {
    crate::create_facet(root, "work", "Work", "", "", "", None).unwrap();
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":true}}"#,
    )
    .unwrap();
    for (id, name, owner) in [
        ("owner", "Owner", true),
        ("a", "Person A", false),
        ("b", "Person B", false),
    ] {
        let dir = root.join("entities").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("entity.json"),serde_json::to_vec(&json!({"id":id,"name":name,"type":"Person","is_principal":owner,"aka":if owner {vec!["Owner"]}else{vec!["Tile Alias"]}})).unwrap()).unwrap();
    }
    let seg = root.join("chronicle/20261101/screen/090000_300");
    fs::create_dir_all(&seg).unwrap();
    let screen = seg.join("screen.jsonl");
    fs::write(&screen,format!("{{}}\n{}\n",json!({"frame_id":1,"content":{"meeting":{"participants":[{"name":"Tile Alias","box_2d":[0,0,500,500]},{"name":"Owner","box_2d":[500,500,1000,1000]}]}}}))).unwrap();
    let prefix = accumulation::source_prefix("screen.webm");
    let mut body = format!(
        "{}\n",
        json!({"schema_version":1,"source_name":"screen.webm","embeddings":format!("{prefix}-test.npy"),"screen_body_sha256":solstone_core_segment::screen_body_digest(&screen).unwrap(),"embedder":{"id":"synthetic","sha256":"0".repeat(64),"width":128}})
    );
    let mut values = vec![];
    fs::create_dir(seg.join(format!("{prefix}-crops"))).unwrap();
    for (i, name) in ["Tile Alias", "Owner"].iter().enumerate() {
        let crop = format!("{prefix}-crops/1-{i}-synthetic.jpg");
        fs::write(seg.join(&crop), [1, 2, 3]).unwrap();
        body += &format!(
            "{}\n",
            json!({"frame_id":1,"face_idx":i,"emb_row":i,"box":[0,0,100,100],"quality":0.9,"det_score":0.99,"category":"meeting","label":{"participant_name":name,"text":name},"in_box":i,"crop":crop})
        );
        let mut e = vec![0f32; 128];
        e[i] = 1.;
        values.extend(e.into_iter().flat_map(f32::to_le_bytes));
    }
    fs::write(
        seg.join(format!("{prefix}-test.npy")),
        solstone_core_npy::write_npy("<f4", "(2, 128)", &values),
    )
    .unwrap();
    fs::write(seg.join(format!("{prefix}.jsonl")), body).unwrap();
}
pub(crate) fn rows(root: &Path, id: &str) -> usize {
    faceprints::load(root, id)
        .unwrap()
        .0
        .map_or(0, |a| a.faces.len())
}
pub(crate) fn patch(id: &str) -> Map<String, Value> {
    Map::from_iter([(
        "participation".into(),
        json!([{"name":"Full Person Name","entity_id":id}]),
    )])
}

#[test]
fn participation_writer_reconciles_owner_edit_and_undo_with_principal_absent_from_participation() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let _ = crate::append_activity_record(root,"work","20261101",json!({"id":"meeting_090000","activity":"meeting","segments":["090000_300"],"stream":"screen"}).as_object().unwrap().clone()).unwrap();
    assert_eq!(rows(root, "owner"), 1);
    assert_eq!(rows(root, "a"), 0);
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "meeting_090000",
        &patch("a"),
        "participation",
        "post hook",
        "now",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 1);
    assert_eq!(rows(root, "owner"), 1);
    crate::update_activity_record_with(
        root,
        "work",
        "20261101",
        "meeting_090000",
        |_| Some(patch("b")),
        "speaker-resolution",
        "resolved",
        "later",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(rows(root, "b"), 1);
    let update = crate::update_activity_record(
        root,
        "work",
        "20261101",
        "meeting_090000",
        &patch("a"),
        "owner:update",
        "choose",
        "later-still",
    )
    .unwrap()
    .unwrap();
    assert_eq!(rows(root, "a"), 1);
    assert_eq!(rows(root, "b"), 0);
    let edit = update["edits"].as_array().unwrap().last().unwrap();
    let pos = update["edits"].as_array().unwrap().len() - 1;
    crate::remove_activity_edit(
        root,
        "work",
        "20261101",
        "meeting_090000",
        pos,
        edit["timestamp"].as_str().unwrap(),
        edit["actor"].as_str().unwrap(),
        "removed",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(rows(root, "b"), 1);
}

#[test]
fn stale_binding_never_fails_publication_and_maintenance_replays_current_assignment() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let seg = root.join("chronicle/20261101/screen/090000_300");
    let screen = seg.join("screen.jsonl");
    let original = fs::read(&screen).unwrap();
    let original_text = std::str::from_utf8(&original).unwrap();
    let mut changed: Value = serde_json::from_str(original_text.lines().nth(1).unwrap()).unwrap();
    changed["revision"] = json!(1);
    fs::write(&screen, format!("{{}}\n{changed}\n")).unwrap();
    let _ = crate::append_activity_record(root,"work","20261101",json!({"id":"meeting_090000","activity":"meeting","segments":["090000_300"],"participation":[{"name":"Tile Alias","entity_id":"a"}]}).as_object().unwrap().clone()).unwrap();
    assert_eq!(rows(root, "a"), 0);
    // A retained manifest still qualifies when the legacy row names no
    // stream and the recording itself is gone.
    assert!(!seg.join("screen.webm").exists());
    fs::write(&screen, original).unwrap();
    crate::reconcile_faceprints(root).unwrap();
    assert_eq!(rows(root, "a"), 1);
    assert_eq!(rows(root, "owner"), 1);
    assert_eq!(crate::reconcile_faceprints(root).unwrap(), 0);
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .unwrap();
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "meeting_090000",
        &patch("b"),
        "owner:update",
        "choose",
        "now",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 1);
    assert_eq!(rows(root, "b"), 0);
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":true}}"#,
    )
    .unwrap();
    crate::reconcile_faceprints(root).unwrap();
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(rows(root, "b"), 1);
}

#[test]
fn real_removal_door_drops_inferred_rows_but_keeps_choice_and_clear_removes_all_face_data() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let _ = crate::append_activity_record(root,"work","20261101",json!({"id":"meeting","activity":"meeting","segments":["090000_300"],"stream":"screen","participation":[{"name":"Tile Alias","entity_id":"a"}]}).as_object().unwrap().clone()).unwrap();
    let face = faceprints::load(root, "a").unwrap().0.unwrap().faces[0].clone();
    faceprints::choose(root, "a", &face.metadata.key).unwrap();
    let outcome = solstone_core_retention::door::remove_segments(
        root,
        &[solstone_core_retention::receipt::Target {
            day: "20261101".into(),
            stream: "screen".into(),
            dir: "090000_300".into(),
        }],
        "now",
        solstone_core_retention::RemovalReason::OwnerSegmentDelete,
        "test",
    );
    assert!(
        outcome.targets.iter().all(|t| t.not_removed.is_empty()),
        "{outcome:?}"
    );
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(
        faceprints::confirmed_photo(root, "a").unwrap(),
        Some(vec![1, 2, 3])
    );
    // Replaying the activity cannot restore a removed recording's rows.
    crate::reconcile_faceprints(root).unwrap();
    assert_eq!(rows(root, "a"), 0);
    // Include retained sidecars in a second live segment for the clear operation.
    let other = root
        .join("chronicle")
        .join("20261101")
        .join("screen")
        .join("100000_300");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("screen.jsonl"), b"{}\n").unwrap();
    fs::write(other.join(".faces-v1-synthetic.jsonl"), b"{}").unwrap();
    fs::write(root.join("entities/a/keep.txt"), b"keep").unwrap();
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .unwrap();
    fs::write(
        root.join("entities/a/.tmp_123_2.tmp"),
        b"private face state",
    )
    .unwrap();
    fs::write(
        other.join(".describe-stage-test-2.tmp"),
        b"private embeddings",
    )
    .unwrap();
    assert!(accumulation::clear(root, solstone_core_removals::Surface::Cli).unwrap() > 0);
    assert!(!root.join("entities/a/.tmp_123_2.tmp").exists());
    assert!(!other.join(".describe-stage-test-2.tmp").exists());
    assert!(root.join("entities/a/keep.txt").is_file());
    assert!(faceprints::load(root, "a").unwrap().0.is_none());
    assert_eq!(faceprints::confirmed_photo(root, "a").unwrap(), None);
    assert!(!other.join(".faces-v1-synthetic.jsonl").exists());
    let history = solstone_core_removals::history(root, 100).unwrap();
    assert!(
        history
            .entries
            .iter()
            .any(|e| e.unit == solstone_core_removals::Unit::Faces)
    );
}

#[test]
fn choosing_a_missing_crop_refuses_without_committing_a_photo() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let _ = crate::append_activity_record(root,"work","20261101",json!({"id":"meeting","activity":"meeting","segments":["090000_300"],"stream":"screen","participation":[{"name":"Tile Alias","entity_id":"a"}]}).as_object().unwrap().clone()).unwrap();
    let f = faceprints::load(root, "a").unwrap().0.unwrap().faces[0].clone();
    fs::remove_file(
        faceprints::crop_path(root, &f.metadata.key, f.metadata.crop.as_deref().unwrap()).unwrap(),
    )
    .unwrap();
    assert!(faceprints::choose(root, "a", &f.metadata.key).is_err());
    assert!(
        faceprints::load(root, "a")
            .unwrap()
            .1
            .decision
            .photo
            .is_none()
    );
}

fn publish_meeting(root: &Path) {
    let _ = crate::append_activity_record(root, "work", "20261101", json!({"id":"meeting","activity":"meeting","segments":["090000_300"],"stream":"screen","participation":[{"name":"Tile Alias","entity_id":"a"}]}).as_object().unwrap().clone()).unwrap();
}
fn target() -> solstone_core_retention::receipt::Target {
    solstone_core_retention::receipt::Target {
        day: "20261101".into(),
        stream: "screen".into(),
        dir: "090000_300".into(),
    }
}
#[test]
fn recovery_scan_ignores_merge_backups_and_removes_their_stale_activity_refs() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    publish_meeting(root);
    let backup = root.join("facets/.facet-merge-test.source/activities");
    fs::create_dir_all(&backup).unwrap();
    fs::copy(
        root.join("facets/work/facet.json"),
        backup.parent().unwrap().join("facet.json"),
    )
    .unwrap();
    fs::rename(
        root.join("facets/work/activities/20261101.jsonl"),
        backup.join("20261101.jsonl"),
    )
    .unwrap();
    crate::reconcile_faceprints(root).unwrap();
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(rows(root, "owner"), 0);
}
#[test]
fn restoring_a_person_after_recording_deletion_prunes_inference_while_disabled() {
    use solstone_core_removals::{Action, Surface, Unit};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    publish_meeting(root);
    let face = faceprints::load(root, "a").unwrap().0.unwrap().faces[0].clone();
    let undo = faceprints::choose(root, "a", &face.metadata.key).unwrap();
    let index = solstone_core_retention::notify::NoIndex;
    let entities = crate::entity_trash::Entities::new(&index);
    let person = entities
        .trash(root, "a", Action::EntityDelete, Surface::Cli)
        .unwrap();
    let recordings = solstone_core_retention::recording_trash::Recordings::new(
        &index,
        &solstone_core_retention::made_from::NothingMade,
    );
    recordings
        .trash(
            root,
            &target(),
            Unit::Segment {
                day: "20261101".into(),
                stream: "screen".into(),
                segment: "090000_300".into(),
            },
            Action::SegmentDelete,
            Surface::Cli,
        )
        .unwrap();
    assert_eq!(rows(root, "owner"), 0);
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .unwrap();
    solstone_core_trash::attach(
        root,
        &[&entities],
        &person.id,
        Action::Recover,
        Surface::Cli,
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 0);
    assert_eq!(
        faceprints::confirmed_photo(root, "a").unwrap(),
        Some(vec![1, 2, 3])
    );
    faceprints::undo(root, "a", &undo).unwrap();
    assert_eq!(faceprints::confirmed_photo(root, "a").unwrap(), None);
}
#[test]
fn clearing_scrubs_trashed_people_and_recordings_before_recovery() {
    use solstone_core_removals::{Action, Surface, Unit};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    publish_meeting(root);
    let face = faceprints::load(root, "a").unwrap().0.unwrap().faces[0].clone();
    faceprints::choose(root, "a", &face.metadata.key).unwrap();
    let index = solstone_core_retention::notify::NoIndex;
    let entities = crate::entity_trash::Entities::new(&index);
    fs::write(
        root.join("entities/a/.tmp_123_1.tmp"),
        b"private face state",
    )
    .unwrap();
    fs::write(
        root.join("chronicle/20261101/screen/090000_300/.describe-stage-test-1.tmp"),
        b"private embeddings",
    )
    .unwrap();
    let person = entities
        .trash(root, "a", Action::EntityDelete, Surface::Cli)
        .unwrap();
    let recordings = solstone_core_retention::recording_trash::Recordings::new(
        &index,
        &solstone_core_retention::made_from::NothingMade,
    );
    let recording = recordings
        .trash(
            root,
            &target(),
            Unit::Segment {
                day: "20261101".into(),
                stream: "screen".into(),
                segment: "090000_300".into(),
            },
            Action::SegmentDelete,
            Surface::Cli,
        )
        .unwrap();
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .unwrap();
    accumulation::clear(root, Surface::Cli).unwrap();
    solstone_core_trash::attach(
        root,
        &[&entities],
        &person.id,
        Action::Recover,
        Surface::Cli,
    )
    .unwrap();
    solstone_core_trash::attach(
        root,
        &[&recordings],
        &recording.id,
        Action::Recover,
        Surface::Cli,
    )
    .unwrap();
    assert!(faceprints::load(root, "a").unwrap().0.is_none());
    assert_eq!(faceprints::confirmed_photo(root, "a").unwrap(), None);
    assert!(!root.join("entities/a/.tmp_123_1.tmp").exists());
    assert!(
        !root
            .join("chronicle/20261101/screen/090000_300/.describe-stage-test-1.tmp")
            .exists()
    );
    for entry in fs::read_dir(root.join("chronicle/20261101/screen/090000_300")).unwrap() {
        let entry = entry.unwrap();
        if entry
            .file_name()
            .to_string_lossy()
            .starts_with(".faces-v1-")
        {
            // Empty retained crop directories contain no face material.
            if entry.file_type().unwrap().is_dir() {
                assert!(fs::read_dir(entry.path()).unwrap().next().is_none());
            } else {
                // Permanent coordination sidecars contain no face payload.
                assert!(entry.file_name().to_string_lossy().ends_with(".lock"));
                assert_eq!(entry.metadata().unwrap().len(), 0);
            }
        }
    }
}
#[test]
fn clear_fences_first_publication_and_refuses_busy_trash_before_deleting() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    publish_meeting(root);
    let other = root
        .join("chronicle")
        .join("20261101")
        .join("screen")
        .join("100000_300");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("screen.jsonl"), b"{}\n").unwrap();
    let busy = solstone_core_segment::output_attempt::OutputClaims::discover(
        &other,
        solstone_core_journal_io::LockOptions::default(),
    )
    .unwrap();
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":false}}"#,
    )
    .unwrap();
    let busy_trash = solstone_core_trash::hold_payload_scrub(root).unwrap();
    assert!(accumulation::clear(root, solstone_core_removals::Surface::Cli).is_err());
    assert_eq!(rows(root, "a"), 1);
    drop(busy_trash);
    assert!(accumulation::clear(root, solstone_core_removals::Surface::Cli).is_err());
    drop(busy);
    accumulation::clear(root, solstone_core_removals::Surface::Cli).unwrap();
    assert!(faceprints::load(root, "a").unwrap().0.is_none());
}
#[test]
fn deletion_cleanup_refuses_coordinator_and_raw_lock_contention_even_before_first_archive() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    let (ready, wait) = std::sync::mpsc::channel();
    let (release, done) = std::sync::mpsc::channel();
    let other_root = root.to_owned();
    let worker = std::thread::spawn(move || {
        let _trust = solstone_core_entity::hold_entity_trust_lock(&other_root).unwrap();
        ready.send(()).unwrap();
        let _ = done.recv_timeout(std::time::Duration::from_secs(5));
    });
    wait.recv().unwrap();
    let before = std::time::Instant::now();
    assert!(faceprints::remove_segment_rows(root, "chronicle/20261101/screen/090000_300").is_err());
    assert!(before.elapsed() < std::time::Duration::from_secs(1));
    release.send(()).unwrap();
    worker.join().unwrap();
    let _raw = solstone_core_entity::hold_entity_trust_lock_raw_for_test(root).unwrap();
    assert!(faceprints::remove_segment_rows(root, "chronicle/20261101/screen/090000_300").is_err());
}

#[test]
fn unresolved_merge_recovery_refuses_recording_deletion_before_any_source_moves() {
    use solstone_core_removals::{Action, Surface, Unit};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);
    publish_meeting(root);
    let recovery = root.join("health/entity-merge-recovery");
    fs::create_dir_all(&recovery).unwrap();
    fs::write(recovery.join("state.json"), b"invalid").unwrap();
    let recordings = solstone_core_retention::recording_trash::Recordings::new(
        &solstone_core_retention::notify::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    );
    assert!(
        recordings
            .trash(
                root,
                &target(),
                Unit::Segment {
                    day: "20261101".into(),
                    stream: "screen".into(),
                    segment: "090000_300".into()
                },
                Action::SegmentDelete,
                Surface::Cli
            )
            .is_err()
    );
    assert!(
        root.join("chronicle/20261101/screen/090000_300/screen.jsonl")
            .is_file()
    );
    assert_eq!(rows(root, "a"), 1);
    let direct = solstone_core_retention::door::remove_segments(
        root,
        &[target()],
        "now",
        solstone_core_retention::RemovalReason::OwnerSegmentDelete,
        "test",
    );
    assert!(direct.targets.iter().any(|r| !r.not_removed.is_empty()));
    assert!(
        root.join("chronicle/20261101/screen/090000_300/screen.jsonl")
            .is_file()
    );
}

fn seed_photo_face_fixture(
    root: &Path,
    day: &str,
    segments: &[&str],
    initial_personal_coords: bool,
) {
    if !root.join("facets/work/facet.json").is_file() {
        crate::create_facet(root, "work", "Work", "", "", "", None).unwrap();
    }
    if !root.join("facets/personal/facet.json").is_file() {
        crate::create_facet(root, "personal", "Personal", "", "", "", None).unwrap();
    }
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        br#"{"faces":{"enabled":true,"photo_match_enabled":true}}"#,
    )
    .unwrap();
    for id in std::iter::once("a".to_owned()).chain((0..25).map(|i| format!("extra_{i:02}"))) {
        let dir = root.join("entities").join(&id);
        if !dir.join("entity.json").is_file() {
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join("entity.json"),
                serde_json::to_vec(
                    &json!({"id": id, "name": format!("Person {id}"), "type": "Person"}),
                )
                .unwrap(),
            )
            .unwrap();
        }
    }
    let encoder = faceprints::Encoder {
        id: "synthetic".into(),
        sha256: "0".repeat(64),
        width: faceprints::WIDTH,
    };
    let mut emb = vec![0.0_f32; faceprints::WIDTH];
    emb[0] = 1.0;
    for (idx, seg) in segments.iter().enumerate() {
        fs::create_dir_all(root.join("chronicle").join(day).join("photos").join(seg)).unwrap();
        let mut activities = std::collections::BTreeSet::new();
        if initial_personal_coords {
            activities
                .insert(serde_json::to_string(&["personal", day, &format!("p_{idx}")]).unwrap());
        }
        let face = faceprints::Face {
            embedding: emb.clone(),
            metadata: faceprints::Metadata {
                schema_version: 1,
                key: faceprints::FaceKey {
                    day: day.into(),
                    stream: "photos".into(),
                    stream_layout: "named".into(),
                    segment_key: (*seg).into(),
                    source_name: "original.jpg".into(),
                    frame_id: 0,
                    face_idx: idx,
                },
                activities,
                source: faceprints::Source::Photo,
                label_text: None,
                quality: 0.9,
                det_score: 0.95,
                face_w: 64.0,
                category: "photo".into(),
                crop: None,
                added_at: "2026-11-01T00:00:00Z".into(),
                rejected: false,
            },
        };
        let seg_rel = format!("chronicle/{day}/photos/{seg}");
        faceprints::record_photo_faces(
            root,
            &seg_rel,
            &encoder,
            &std::collections::BTreeMap::from([("a".into(), vec![face])]),
        )
        .unwrap();
    }
}

fn photo_face_coords(
    root: &Path,
    entity_id: &str,
    day: &str,
    seg: &str,
) -> std::collections::BTreeSet<String> {
    faceprints::load(root, entity_id)
        .unwrap()
        .0
        .unwrap()
        .faces
        .into_iter()
        .find(|f| f.metadata.key.day == day && f.metadata.key.segment_key == seg)
        .unwrap()
        .metadata
        .activities
}

#[test]
fn photo_activity_appends_and_deferred_batch_bound_entity_scans_and_sync_coordinates() {
    use solstone_core_entity::test_instrumentation as counters;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let segs: Vec<String> = (0..10).map(|i| format!("1200{i:02}_0")).collect();
    let seg_refs: Vec<&str> = segs.iter().map(String::as_str).collect();
    seed_photo_face_fixture(root, "20261101", &seg_refs, true);

    // Immediate appends: 1 listing and 1 archive-holder identity read per append
    // (never quadratic in N and never reading the 25 non-face entities).
    counters::reset_test_counters();
    for (idx, seg) in seg_refs.iter().enumerate() {
        let _ = crate::append_activity_record(
            root,
            "work",
            "20261101",
            json!({
                "id": format!("photo_{idx}"),
                "activity": "photography",
                "stream": "photos",
                "segments": [seg],
            })
            .as_object()
            .unwrap()
            .clone(),
        )
        .unwrap();
    }
    assert_eq!(counters::entities_dir_listing_count(), 10);
    assert_eq!(counters::identity_read_count(), 10);
    for (idx, seg) in seg_refs.iter().enumerate() {
        let coords = photo_face_coords(root, "a", "20261101", seg);
        assert!(coords.contains(
            &serde_json::to_string(&["work", "20261101", &format!("photo_{idx}")]).unwrap()
        ));
        assert!(coords.contains(
            &serde_json::to_string(&["personal", "20261101", &format!("p_{idx}")]).unwrap()
        ));
    }

    // Deferred batch replay: 1 listing and 1 archive-holder identity read total across all 10 appends.
    seed_photo_face_fixture(root, "20261102", &seg_refs, false);
    counters::reset_test_counters();
    let mut pending = crate::PendingPhotoFacetSync::default();
    for (idx, seg) in seg_refs.iter().enumerate() {
        let _ = crate::append_activity_record_checked_deferring_photo_sync(
            root,
            "work",
            "20261102",
            json!({
                "id": format!("batch_{idx}"),
                "activity": "photography",
                "stream": "photos",
                "segments": [seg],
            })
            .as_object()
            .unwrap()
            .clone(),
            &mut pending,
            || Ok(()),
        )
        .unwrap();
    }
    assert_eq!(counters::entities_dir_listing_count(), 0);
    assert_eq!(counters::identity_read_count(), 0);
    pending.flush(root);
    assert_eq!(counters::entities_dir_listing_count(), 1);
    assert_eq!(counters::identity_read_count(), 1);
    for (idx, seg) in seg_refs.iter().enumerate() {
        let coords = photo_face_coords(root, "a", "20261102", seg);
        assert_eq!(
            coords,
            std::collections::BTreeSet::from([serde_json::to_string(&[
                "work",
                "20261102",
                &format!("batch_{idx}")
            ])
            .unwrap()])
        );
    }
    // Second flush is drained and performs zero scans.
    counters::reset_test_counters();
    pending.flush(root);
    assert_eq!(counters::entities_dir_listing_count(), 0);
    assert_eq!(counters::identity_read_count(), 0);
}

#[test]
fn non_photo_non_meeting_write_performs_zero_face_scans_even_with_photo_rows_in_day() {
    use solstone_core_entity::test_instrumentation as counters;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    seed_photo_face_fixture(root, "20261101", &["120000_0"], true);
    let _ = crate::append_activity_record(
        root,
        "work",
        "20261101",
        json!({
            "id": "photo_0",
            "activity": "photography",
            "stream": "photos",
            "segments": ["120000_0"],
        })
        .as_object()
        .unwrap()
        .clone(),
    )
    .unwrap();

    counters::reset_test_counters();
    let _ = crate::append_activity_record(
        root,
        "work",
        "20261101",
        json!({
            "id": "writing_0",
            "activity": "writing",
            "stream": "screen",
            "segments": ["130000_300"],
        })
        .as_object()
        .unwrap()
        .clone(),
    )
    .unwrap();
    assert_eq!(counters::entities_dir_listing_count(), 0);
    assert_eq!(counters::identity_read_count(), 0);
    assert!(
        photo_face_coords(root, "a", "20261101", "120000_0")
            .contains(&serde_json::to_string(&["work", "20261101", "photo_0"]).unwrap())
    );
}

#[test]
fn photo_facet_sync_tracks_hide_unhide_sibling_remove_edit_corrupt_absent_and_reconcile_repair() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    seed_photo_face_fixture(root, "20261101", &["120000_0"], true);

    let p0 = serde_json::to_string(&["personal", "20261101", "p_0"]).unwrap();
    let w1 = serde_json::to_string(&["work", "20261101", "w1"]).unwrap();
    let w2 = serde_json::to_string(&["work", "20261101", "w2"]).unwrap();
    for id in ["w1", "w2"] {
        let _ = crate::append_activity_record(
            root,
            "work",
            "20261101",
            json!({
                "id": id,
                "activity": "photography",
                "stream": "photos",
                "segments": ["120000_0"],
            })
            .as_object()
            .unwrap()
            .clone(),
        )
        .unwrap();
    }
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone(), w1.clone(), w2.clone()])
    );

    // Hide w1 -> removes only w1, preserving w2 and personal.
    crate::set_activity_hidden(
        root,
        "work",
        "20261101",
        "w1",
        true,
        "owner",
        Some("hide"),
        "t1",
    )
    .unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone(), w2.clone()])
    );

    // Unhide w1 -> restores w1.
    crate::set_activity_hidden(
        root,
        "work",
        "20261101",
        "w1",
        false,
        "owner",
        Some("unhide"),
        "t2",
    )
    .unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone(), w1.clone(), w2.clone()])
    );

    // Remove w1 via remake_activity_day -> keeps w2 and personal.
    crate::remake_activity_day(root, "work", "20261101", |rows| {
        let kept: Vec<_> = rows
            .iter()
            .filter(|r| r.get("id").and_then(Value::as_str) != Some("w1"))
            .cloned()
            .collect();
        (Some(kept), ())
    })
    .unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone(), w2.clone()])
    );

    // Edit w2's segments away -> clears work completely while keeping personal.
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "w2",
        &Map::from_iter([("segments".into(), json!(["129999_0"]))]),
        "owner:update",
        "move",
        "t3",
    )
    .unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone()])
    );

    // Corrupt JSONL line (`kept` non-empty) must defer without wiping existing coordinates.
    let _ = crate::append_activity_record(
        root,
        "work",
        "20261101",
        json!({
            "id": "w1",
            "activity": "photography",
            "stream": "photos",
            "segments": ["120000_0"],
        })
        .as_object()
        .unwrap()
        .clone(),
    )
    .unwrap();
    let day_file = root.join("facets/work/activities/20261101.jsonl");
    let mut raw = fs::read_to_string(&day_file).unwrap();
    raw.push_str("{corrupt json line\n");
    fs::write(&day_file, raw).unwrap();
    let seg_set = std::collections::BTreeSet::from(["chronicle/20261101/photos/120000_0".into()]);
    let changed = |facet: &str| {
        std::collections::BTreeMap::from([(
            (facet.to_owned(), "20261101".to_owned()),
            seg_set.clone(),
        )])
    };
    crate::sync_photo_segment_facets(root, &changed("work")).unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261101", "120000_0"),
        std::collections::BTreeSet::from([p0.clone(), w1.clone()])
    );

    // Absent/deleted facet clears its stale coordinates without resurrecting its directory.
    let stale_deleted = serde_json::to_string(&["deleted_facet", "20261101", "d1"]).unwrap();
    faceprints::sync_photo_face_activities(
        root,
        &std::collections::BTreeMap::from([(
            "chronicle/20261101/photos/120000_0".to_owned(),
            std::collections::BTreeMap::from([(
                ("deleted_facet".to_owned(), "20261101".to_owned()),
                faceprints::PhotoFacetCoordinates::Replace(std::collections::BTreeSet::from([
                    stale_deleted.clone(),
                ])),
            )]),
        )]),
    )
    .unwrap();
    assert!(photo_face_coords(root, "a", "20261101", "120000_0").contains(&stale_deleted));
    crate::sync_photo_segment_facets(root, &changed("deleted_facet")).unwrap();
    assert!(!photo_face_coords(root, "a", "20261101", "120000_0").contains(&stale_deleted));
    assert!(!root.join("facets/deleted_facet").exists());

    // Simulated SIGKILL before batch flush: `reconcile_faceprints` repairs missing photo coords.
    // First remove the corrupt line so `reconcile_faceprints` can walk `work`.
    let clean: String = fs::read_to_string(&day_file)
        .unwrap()
        .lines()
        .filter(|line| serde_json::from_str::<Value>(line).is_ok())
        .map(|line| format!("{line}\n"))
        .collect();
    fs::write(&day_file, clean).unwrap();

    seed_photo_face_fixture(root, "20261103", &["150000_0"], false);
    let mut dropped_pending = crate::PendingPhotoFacetSync::default();
    let _ = crate::append_activity_record_checked_deferring_photo_sync(
        root,
        "work",
        "20261103",
        json!({
            "id": "w_sigkill",
            "activity": "photography",
            "stream": "photos",
            "segments": ["150000_0"],
        })
        .as_object()
        .unwrap()
        .clone(),
        &mut dropped_pending,
        || Ok(()),
    )
    .unwrap();
    drop(dropped_pending); // never flushed, simulating hard process kill
    assert!(photo_face_coords(root, "a", "20261103", "150000_0").is_empty());

    crate::reconcile_faceprints(root).unwrap();
    assert_eq!(
        photo_face_coords(root, "a", "20261103", "150000_0"),
        std::collections::BTreeSet::from([serde_json::to_string(&[
            "work",
            "20261103",
            "w_sigkill"
        ])
        .unwrap()])
    );
}

#[test]
fn meeting_transitions_and_removal_still_reconcile_faces() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    fixture(root);

    // Start as a non-meeting -> no meeting faces accumulated.
    let _ = crate::append_activity_record(
        root,
        "work",
        "20261101",
        json!({
            "id": "row_1",
            "activity": "writing",
            "segments": ["090000_300"],
            "stream": "screen",
            "participation": [{"name": "Tile Alias", "entity_id": "a"}],
        })
        .as_object()
        .unwrap()
        .clone(),
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 0);

    // Transition non-meeting -> meeting -> accumulates faces.
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "row_1",
        &Map::from_iter([("activity".into(), json!("meeting"))]),
        "owner:update",
        "was meeting",
        "t1",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 1);

    // Transition meeting -> non-meeting -> removes meeting faces.
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "row_1",
        &Map::from_iter([("activity".into(), json!("writing"))]),
        "owner:update",
        "not meeting",
        "t2",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 0);

    // Restore meeting, then delete via remake_activity_day -> removes meeting faces.
    crate::update_activity_record(
        root,
        "work",
        "20261101",
        "row_1",
        &Map::from_iter([("activity".into(), json!("meeting"))]),
        "owner:update",
        "meeting again",
        "t3",
    )
    .unwrap();
    assert_eq!(rows(root, "a"), 1);
    crate::remake_activity_day(root, "work", "20261101", |_| (Some(Vec::new()), ())).unwrap();
    assert_eq!(rows(root, "a"), 0);
}

/// Records one `Source::Photo` face per holder on a photo segment, in a single
/// publication so every holder keeps its row.
fn record_photo_segment_faces(
    root: &Path,
    day: &str,
    seg: &str,
    holders: &[(&str, std::collections::BTreeSet<String>)],
) {
    fs::create_dir_all(root.join("chronicle").join(day).join("photos").join(seg)).unwrap();
    let encoder = faceprints::Encoder {
        id: "synthetic".into(),
        sha256: "0".repeat(64),
        width: faceprints::WIDTH,
    };
    let mut emb = vec![0.0_f32; faceprints::WIDTH];
    emb[0] = 1.0;
    let faces = holders
        .iter()
        .enumerate()
        .map(|(idx, (holder, activities))| {
            let face = faceprints::Face {
                embedding: emb.clone(),
                metadata: faceprints::Metadata {
                    schema_version: 1,
                    key: faceprints::FaceKey {
                        day: day.into(),
                        stream: "photos".into(),
                        stream_layout: "named".into(),
                        segment_key: seg.into(),
                        source_name: "original.jpg".into(),
                        frame_id: 0,
                        face_idx: idx,
                    },
                    activities: activities.clone(),
                    source: faceprints::Source::Photo,
                    label_text: None,
                    quality: 0.9,
                    det_score: 0.95,
                    face_w: 64.0,
                    category: "photo".into(),
                    crop: None,
                    added_at: "2026-11-01T00:00:00Z".into(),
                    rejected: false,
                },
            };
            ((*holder).to_owned(), vec![face])
        })
        .collect();
    faceprints::record_photo_faces(
        root,
        &format!("chronicle/{day}/photos/{seg}"),
        &encoder,
        &faces,
    )
    .unwrap();
}

/// Appends a photo activity whose deferred coordinate sync is never flushed,
/// as when the process is killed before the end of a replay.
fn append_photo_activity_unsynced(root: &Path, facet: &str, day: &str, id: &str, segs: &[&str]) {
    let mut dropped = crate::PendingPhotoFacetSync::default();
    let _ = crate::append_activity_record_checked_deferring_photo_sync(
        root,
        facet,
        day,
        json!({"id": id, "activity": "photography", "stream": "photos", "segments": segs})
            .as_object()
            .unwrap()
            .clone(),
        &mut dropped,
        || Ok(()),
    )
    .unwrap();
}

#[test]
fn full_reconcile_repairs_photo_coordinates_for_many_holders_facets_and_days_in_one_archive_pass() {
    use solstone_core_entity::test_instrumentation as counters;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    seed_photo_face_fixture(root, "20261101", &[], false);
    crate::create_facet(root, "family", "Family", "", "", "", None).unwrap();
    let facets = ["family", "personal", "work"];
    let days = ["20261101", "20261102"];
    let segs = ["120000_0", "120001_0"];
    let holders = ["a", "extra_00"];
    for day in days {
        for seg in segs {
            let rows: Vec<_> = holders
                .iter()
                .map(|h| (*h, std::collections::BTreeSet::new()))
                .collect();
            record_photo_segment_faces(root, day, seg, &rows);
        }
        for facet in facets {
            append_photo_activity_unsynced(root, facet, day, &format!("{facet}_{day}"), &segs);
        }
    }
    assert!(photo_face_coords(root, "extra_00", "20261102", "120001_0").is_empty());

    counters::reset_test_counters();
    crate::reconcile_faceprints(root).unwrap();
    // The photo self-heal lists once for its target census and once for a
    // single sync pass over all six facet-days. The meeting walk then lists
    // once for its archived-coordinate census and once for the identity census
    // of its candidates (the photo rows the self-heal just tagged).
    assert_eq!(counters::entities_dir_listing_count(), 4);
    for holder in holders {
        for day in days {
            for seg in segs {
                let expected: std::collections::BTreeSet<String> = facets
                    .iter()
                    .map(|facet| {
                        serde_json::to_string(&[*facet, day, &format!("{facet}_{day}")]).unwrap()
                    })
                    .collect();
                assert_eq!(
                    photo_face_coords(root, holder, day, seg),
                    expected,
                    "holder={holder} day={day} seg={seg}"
                );
            }
        }
    }
}

#[test]
fn full_reconcile_syncs_readable_photo_rows_past_a_corrupt_day_line() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let day = "20261101";
    seed_photo_face_fixture(root, day, &[], false);
    let coord = |facet: &str, id: &str| serde_json::to_string(&[facet, day, id]).unwrap();
    // A coordinate naming another day of the same facet, with no row behind it.
    let stray = serde_json::to_string(&["work", "20261031", "z"]).unwrap();
    record_photo_segment_faces(
        root,
        day,
        "120000_0",
        &[(
            "a",
            std::collections::BTreeSet::from([
                coord("work", "maybe"),
                coord("work", "w_hidden"),
                stray.clone(),
            ]),
        )],
    );
    record_photo_segment_faces(
        root,
        day,
        "120001_0",
        &[(
            "a",
            std::collections::BTreeSet::from([coord("personal", "gone")]),
        )],
    );
    append_photo_activity_unsynced(root, "work", day, "w0", &["120000_0"]);
    append_photo_activity_unsynced(root, "personal", day, "p0", &["120001_0"]);
    let day_file = root
        .join("facets/work/activities")
        .join(format!("{day}.jsonl"));
    let mut raw = fs::read_to_string(&day_file).unwrap();
    raw.push_str(&format!(
        "{}\n",
        json!({"id": "w_hidden", "activity": "photography", "stream": "photos",
               "segments": ["120000_0"], "hidden": true})
    ));
    raw.push_str("{corrupt json line\n");
    fs::write(&day_file, raw).unwrap();
    assert!(photo_face_coords(root, "a", day, "120000_0").contains(&coord("work", "w_hidden")));

    // Meeting reconciliation still defers on the unreadable line.
    assert!(crate::reconcile_faceprints(root).is_err());
    // The corrupt day syncs its readable rows both ways (`w0` added, hidden
    // `w_hidden` removed) and keeps `maybe`, which the unreadable line may be.
    // The stray is cleared by its own facet-day, which has no rows.
    assert_eq!(
        photo_face_coords(root, "a", day, "120000_0"),
        std::collections::BTreeSet::from([coord("work", "maybe"), coord("work", "w0")])
    );
    // A healthy facet-day is repaired exactly, stale coordinate removed.
    assert_eq!(
        photo_face_coords(root, "a", day, "120001_0"),
        std::collections::BTreeSet::from([coord("personal", "p0")])
    );
}

#[test]
fn replay_flush_syncs_every_facet_of_a_day_in_one_archive_pass() {
    use solstone_core_entity::test_instrumentation as counters;

    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let day = "20261101";
    seed_photo_face_fixture(root, day, &["120000_0", "120001_0"], false);
    counters::reset_test_counters();
    let mut pending = crate::PendingPhotoFacetSync::default();
    for (facet, seg) in [("work", "120000_0"), ("personal", "120001_0")] {
        let _ = crate::append_activity_record_checked_deferring_photo_sync(
            root,
            facet,
            day,
            json!({"id": facet, "activity": "photography", "stream": "photos", "segments": [seg]})
                .as_object()
                .unwrap()
                .clone(),
            &mut pending,
            || Ok(()),
        )
        .unwrap();
    }
    pending.flush(root);
    assert_eq!(counters::entities_dir_listing_count(), 1);
    for (facet, seg) in [("work", "120000_0"), ("personal", "120001_0")] {
        assert_eq!(
            photo_face_coords(root, "a", day, seg),
            std::collections::BTreeSet::from(
                [serde_json::to_string(&[facet, day, facet]).unwrap()]
            )
        );
    }
}

#[test]
fn photo_append_onto_a_day_with_a_corrupt_line_still_adds_its_coordinate() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let day = "20261101";
    seed_photo_face_fixture(root, day, &["120000_0", "120001_0"], false);
    let append = |id: &str, seg: &str| {
        let _ = crate::append_activity_record(
            root,
            "work",
            day,
            json!({"id": id, "activity": "photography", "stream": "photos", "segments": [seg]})
                .as_object()
                .unwrap()
                .clone(),
        )
        .unwrap();
    };
    append("w0", "120000_0");
    let day_file = root
        .join("facets/work/activities")
        .join(format!("{day}.jsonl"));
    let mut raw = fs::read_to_string(&day_file).unwrap();
    raw.push_str("{corrupt json line\n");
    fs::write(&day_file, raw).unwrap();

    append("w1", "120001_0");
    assert_eq!(
        photo_face_coords(root, "a", day, "120001_0"),
        std::collections::BTreeSet::from([serde_json::to_string(&["work", day, "w1"]).unwrap()])
    );
    assert!(
        fs::read_to_string(&day_file)
            .unwrap()
            .contains("{corrupt json line")
    );
}

#[test]
fn photo_append_still_syncs_other_holders_when_one_archive_is_unreadable() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let day = "20261101";
    seed_photo_face_fixture(root, day, &[], false);
    record_photo_segment_faces(
        root,
        day,
        "120000_0",
        &[
            ("a", std::collections::BTreeSet::new()),
            ("extra_00", std::collections::BTreeSet::new()),
        ],
    );
    let unreadable = root.join("entities/a/faceprints.npz");
    fs::write(&unreadable, b"not an archive").unwrap();

    let _ = crate::append_activity_record(
        root,
        "work",
        day,
        json!({"id": "w0", "activity": "photography", "stream": "photos", "segments": ["120000_0"]})
            .as_object()
            .unwrap()
            .clone(),
    )
    .unwrap();
    assert_eq!(
        photo_face_coords(root, "extra_00", day, "120000_0"),
        std::collections::BTreeSet::from([serde_json::to_string(&["work", day, "w0"]).unwrap()])
    );
    assert_eq!(fs::read(&unreadable).unwrap(), b"not an archive");
}
