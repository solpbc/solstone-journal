// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use serde_json::{Map, Value, json};
use solstone_core_entity::{
    load_all_journal_entities, read_journal_principal, save_entity_identity,
};
use solstone_core_facets::{add_observation, save_facet_entity_link};
use solstone_core_import_sources::archive::{
    ArchiveMergeOptions, EntityDispositionKind, PrincipalAdoption, RetryDisposition,
    SegmentDispositionKind, merge_journal_archive, preview_size,
};
use solstone_core_import_sources::{ArchiveSafetyPhase, ImportSourcesError};
use solstone_core_journal_io::{
    HealthMarkerKind, HealthMarkerState, LockOptions, hold_lock, read_health_marker,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

static NEXT: AtomicUsize = AtomicUsize::new(0);

#[test]
fn creates_principal_claiming_entity_without_adopting_principal() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &source,
        "other",
        &json!({"id":"other","name":"Other Person","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);
    let result = merge_journal_archive(&archive, &target, &options, None).unwrap();
    assert_eq!(
        result.entity_dispositions[0].disposition,
        EntityDispositionKind::Created
    );
    assert_eq!(
        result.entity_dispositions[0].principal_adoption,
        PrincipalAdoption::ClearedOnCreate
    );
    assert_ne!(
        load_all_journal_entities(&target).unwrap()[0]
            .value
            .get("is_principal"),
        Some(&json!(true))
    );
}

#[test]
fn a_source_principal_flag_never_reaches_the_target_in_any_form() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (id, identity) in [
        (
            "office",
            json!({"id":"office","name":"Office","type":"Tool","is_principal":true}),
        ),
        (
            "ada",
            json!({"id":"ada","name":"Ada","type":"Person","is_principal":"yes"}),
        ),
    ] {
        let directory = source.join("entities").join(id);
        fs::create_dir_all(&directory).unwrap();
        fs::write(directory.join("entity.json"), identity.to_string()).unwrap();
    }
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);
    merge_journal_archive(&archive, &target, &options, None).unwrap();
    for id in ["office", "ada"] {
        let written: Value = serde_json::from_slice(
            &fs::read(target.join("entities").join(id).join("entity.json")).unwrap(),
        )
        .unwrap();
        assert!(written.get("is_principal").is_none(), "{id}: {written}");
    }
    assert_eq!(read_journal_principal(&target).unwrap(), None);
}

#[test]
fn identical_retry_is_noop_and_different_segment_lands_on_a_new_key() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(source.join("chronicle/20260811/120000_60")).unwrap();
    fs::write(source.join("chronicle/20260811/120000_60/value"), b"one").unwrap();
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);
    let archive_before = fs::read(&archive).unwrap();
    let archive_mtime = fs::metadata(&archive).unwrap().modified().unwrap();
    merge_journal_archive(&archive, &target, &options, None).unwrap();
    let segment = target.join("chronicle/20260811/120000_60");
    drop(hold_lock(segment.join("value"), LockOptions::default()).unwrap());
    assert!(segment.join("value.lock").is_file());
    fs::create_dir(segment.join("talents")).unwrap();
    fs::write(segment.join("talents/sense.md"), b"derived result").unwrap();
    fs::write(segment.join("events.jsonl"), b"saved event\n").unwrap();
    let before = fs::read(target.join("chronicle/20260811/120000_60/value")).unwrap();
    let preview = preview_size(&archive, &target).unwrap();
    assert!(preview.recordings.is_empty());
    assert_eq!(preview.skipped, 1);
    let second = merge_journal_archive(&archive, &target, &options, None).unwrap();
    assert_eq!(second.retry_disposition, RetryDisposition::IdempotentNoop);
    assert_eq!(second.entries_written, 0);
    assert_eq!(second.merge_summary.segments_skipped, preview.skipped);
    assert!(!target.join("chronicle/20260811/120000_61").exists());
    assert_eq!(
        fs::read(segment.join("talents/sense.md")).unwrap(),
        b"derived result"
    );
    assert_eq!(
        fs::read(segment.join("events.jsonl")).unwrap(),
        b"saved event\n"
    );
    assert_eq!(
        fs::read(target.join("chronicle/20260811/120000_60/value")).unwrap(),
        before
    );

    // Different material under a key this journal already holds lands on the
    // next key, as an upload would, and the merge completes.
    fs::write(source.join("chronicle/20260811/120000_60/value"), b"two").unwrap();
    let collision_archive = archive_from(&source, &tree.path);
    let collision = merge_journal_archive(&collision_archive, &target, &options, None).unwrap();
    assert_eq!(collision.retry_disposition, RetryDisposition::Applied);
    assert_eq!(collision.merge_summary.segments_copied, 1);
    assert_eq!(collision.merge_summary.segments_skipped, 0);
    assert!(collision.segment_dispositions.iter().any(|item| {
        item.day == "20260811"
            && item.stream == "_default"
            && item.key == "120000_60"
            && item.disposition
                == SegmentDispositionKind::CopiedToNewKey {
                    landed_segment: "120000_61".to_owned(),
                }
    }));
    assert_eq!(
        fs::read(target.join("chronicle/20260811/120000_60/value")).unwrap(),
        before
    );
    assert_eq!(
        fs::read(target.join("chronicle/20260811/120000_61/value")).unwrap(),
        b"two"
    );
    assert!(matches!(
        read_health_marker(&target, "20260811", HealthMarkerKind::Stream).unwrap(),
        HealthMarkerState::Versioned { marker, .. } if marker.generation == 2
    ));

    // Retrying that merge finds the material where it landed.
    let moved = target.join("chronicle/20260811/120000_61");
    drop(hold_lock(moved.join("value"), LockOptions::default()).unwrap());
    fs::create_dir(moved.join("talents")).unwrap();
    fs::write(moved.join("talents/activity.md"), b"later result").unwrap();
    let retry = merge_journal_archive(&collision_archive, &target, &options, None).unwrap();
    assert_eq!(retry.retry_disposition, RetryDisposition::IdempotentNoop);
    assert!(
        retry
            .segment_dispositions
            .iter()
            .all(|item| item.key != "120000_60"
                || item.disposition == SegmentDispositionKind::IdenticalExisting)
    );
    assert!(!target.join("chronicle/20260811/120000_62").exists());

    assert_eq!(fs::read(&archive).unwrap(), archive_before);
    assert_eq!(
        fs::metadata(&archive).unwrap().modified().unwrap(),
        archive_mtime
    );
}

#[test]
fn undoing_an_arriving_import_takes_its_moved_segment_and_leaves_the_one_that_was_here() {
    const HERE: &str = "20260101_000000";
    const ARRIVING: &str = "20260102_000000";
    const QUOTED: &str = "20260811/import.text/120000_300/note_transcript.md";
    let tree = TempTree::new();
    let (source, target) = (tree.path.join("source"), tree.path.join("target"));
    let place = |key: &str| format!("chronicle/20260811/import.text/{key}/note_transcript.md");
    for (root, id, words) in [(&target, HERE, "mine"), (&source, ARRIVING, "arriving")] {
        write(root, &place("120000_300"), words.as_bytes());
        write(root, &place("130000_300"), b"the same in both");
        // Another stream moves at that moment too.
        let event = "chronicle/20260811/import.ics/120000_300/event.md";
        write(root, event, words.as_bytes());
        let segment =
            |key: &str| json!({"day": "20260811", "stream": "import.text", "segment": key});
        let record = json!({
            "source_type": "text",
            "segments": [segment("120000_300"), segment("130000_300")],
            "all_created_files": ["20260811/import.text/120000_300/note_transcript.md"],
        });
        write(
            root,
            &format!("imports/{id}/imported.json"),
            record.to_string().as_bytes(),
        );
        // A note can quote a path, and it stays as the owner wrote it.
        let row = json!({
            "id": "one",
            "preview": QUOTED,
            "segments": [{"day": "20260811", "key": "120000_300"}],
        });
        write(
            root,
            &format!("imports/{id}/content_manifest.jsonl"),
            format!("{row}\n").as_bytes(),
        );
        // The owner's own file is brought across as it is.
        write(
            root,
            &format!("imports/{id}/note.json"),
            record.to_string().as_bytes(),
        );
    }
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);
    merge_journal_archive(&archive, &target, &options, None).unwrap();
    let words = |key: &str| fs::read_to_string(target.join(place(key))).ok();
    assert_eq!(words("120000_301").as_deref(), Some("arriving"));
    let brought =
        |name: &str| fs::read_to_string(target.join(format!("imports/{ARRIVING}/{name}"))).unwrap();
    for name in ["imported.json", "content_manifest.jsonl"] {
        assert!(brought(name).contains("120000_301"), "{name}");
        assert!(
            !brought(name).replace(QUOTED, "").contains("120000_300"),
            "{name}"
        );
    }
    assert!(!brought("imported.json").contains(QUOTED));
    assert!(brought("content_manifest.jsonl").contains(QUOTED));
    assert!(brought("imported.json").contains("130000_300"));
    assert!(brought("note.json").contains("120000_300"));

    // A record that didn't come across the first time still finds the segment.
    fs::remove_dir_all(target.join(format!("imports/{ARRIVING}"))).unwrap();
    merge_journal_archive(&archive, &target, &options, None).unwrap();
    assert!(brought("imported.json").contains("120000_301"));

    solstone_core_import::import_trash::Imports::new(
        &solstone_core_retention::NoIndex,
        &solstone_core_retention::made_from::NothingMade,
    )
    .trash(
        &target,
        ARRIVING,
        solstone_core_removals::Action::ImportDelete,
        solstone_core_removals::Surface::Cli,
    )
    .unwrap();
    assert_eq!(words("120000_301"), None);
    assert_eq!(words("120000_300").as_deref(), Some("mine"));
    assert_eq!(words("130000_300").as_deref(), Some("the same in both"));
}

#[test]
fn retry_preserves_missing_or_different_archived_files_as_a_separate_segment() {
    for changed in [
        "value",
        "talents/activity.md",
        "events.jsonl",
        "metadata/source.json",
    ] {
        let tree = TempTree::new();
        let source = tree.path.join("source");
        let target = tree.path.join("target");
        let relative = Path::new("chronicle/20260811/120000_60");
        for name in [
            "value",
            "talents/activity.md",
            "events.jsonl",
            "metadata/source.json",
        ] {
            let path = source.join(relative).join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, b"one").unwrap();
        }
        let archive = archive_from(&source, &tree.path);
        let options = options(&tree);
        merge_journal_archive(&archive, &target, &options, None).unwrap();
        let changed_path = target.join(relative).join(changed);
        if changed == "metadata/source.json" {
            fs::remove_file(&changed_path).unwrap();
        } else {
            fs::write(&changed_path, b"two").unwrap();
        }
        let preview = preview_size(&archive, &target).unwrap();
        assert_eq!(preview.recordings.len(), 1, "{changed}");
        assert_eq!(preview.skipped, 0, "{changed}");
        let result = merge_journal_archive(&archive, &target, &options, None).unwrap();
        assert_eq!(result.merge_summary.segments_copied, 1, "{changed}");
        assert_eq!(
            fs::read(target.join("chronicle/20260811/120000_61").join(changed)).unwrap(),
            b"one"
        );
        if changed == "metadata/source.json" {
            assert!(!changed_path.exists());
        } else {
            assert_eq!(fs::read(changed_path).unwrap(), b"two");
        }
    }
}

#[test]
fn a_segment_the_owner_removed_comes_back_and_a_removal_in_progress_is_skipped() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (segment, value) in [
        ("120000_60", "one"),
        ("130000_60", "two"),
        ("140000_60", "three"),
        ("150000_60", "four"),
    ] {
        fs::create_dir_all(source.join("chronicle/20260811").join(segment)).unwrap();
        fs::write(
            source
                .join("chronicle/20260811")
                .join(segment)
                .join("value"),
            value,
        )
        .unwrap();
    }
    // 160000_60 collides with live content at its own key; the next key ingest
    // would choose is one the owner removed.
    fs::create_dir_all(source.join("chronicle/20260811/160000_60")).unwrap();
    fs::write(source.join("chronicle/20260811/160000_60/value"), b"moved").unwrap();
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);

    // The owner removed one segment (only its tombstone holds its key), another
    // is mid-removal (its staged removal sits beside where it was), and a third
    // holds a tombstone beside other files (also part-way through).
    fs::create_dir_all(target.join("chronicle/20260811/120000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260811/120000_60/tombstone.json"),
        b"{}",
    )
    .unwrap();
    fs::create_dir_all(target.join("chronicle/20260811/.removing_130000_60")).unwrap();
    fs::create_dir_all(target.join("chronicle/20260811/150000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260811/150000_60/tombstone.json"),
        b"{}",
    )
    .unwrap();
    fs::write(target.join("chronicle/20260811/150000_60/audio.flac"), b"x").unwrap();
    fs::create_dir_all(target.join("chronicle/20260811/160000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260811/160000_60/value"),
        b"already here",
    )
    .unwrap();
    fs::create_dir_all(target.join("chronicle/20260811/160000_61")).unwrap();
    fs::write(
        target.join("chronicle/20260811/160000_61/tombstone.json"),
        b"{}",
    )
    .unwrap();

    let preview = preview_size(&archive, &target).unwrap();
    assert!(
        target
            .join("chronicle/20260811/120000_60/tombstone.json")
            .exists(),
        "preview writes nothing to the journal"
    );
    assert_eq!(preview.recordings.len(), 3);

    let result = merge_journal_archive(&archive, &target, &options, None).unwrap();
    let disposition = |key: &str| {
        result
            .segment_dispositions
            .iter()
            .find(|item| item.key == key)
            .unwrap()
            .disposition
            .clone()
    };
    assert_eq!(disposition("120000_60"), SegmentDispositionKind::Copied);
    assert_eq!(
        disposition("130000_60"),
        SegmentDispositionKind::DeletedByOwner
    );
    assert_eq!(disposition("140000_60"), SegmentDispositionKind::Copied);
    assert_eq!(
        disposition("150000_60"),
        SegmentDispositionKind::DeletedByOwner
    );
    assert_eq!(
        disposition("160000_60"),
        SegmentDispositionKind::CopiedToNewKey {
            landed_segment: "160000_61".to_owned()
        }
    );
    let day = target.join("chronicle/20260811");
    assert_eq!(fs::read(day.join("120000_60/value")).unwrap(), b"one");
    assert!(!day.join("120000_60/tombstone.json").exists());
    assert!(!day.join("120000_61").exists());
    assert!(!day.join("130000_60").exists());
    assert!(day.join(".removing_130000_60").is_dir());
    assert_eq!(fs::read(day.join("140000_60/value")).unwrap(), b"three");
    assert!(day.join("150000_60/tombstone.json").exists());
    assert!(!day.join("150000_60/value").exists());
    assert_eq!(
        fs::read(day.join("160000_60/value")).unwrap(),
        b"already here"
    );
    assert_eq!(fs::read(day.join("160000_61/value")).unwrap(), b"moved");
    assert!(!day.join("160000_61/tombstone.json").exists());
}

#[test]
fn a_moved_segment_never_takes_the_key_another_archive_segment_arrives_with() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (segment, value) in [("120000_60", "moved"), ("120000_61", "own key")] {
        let path = source.join("chronicle/20260811/device").join(segment);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("value"), value).unwrap();
    }
    fs::create_dir_all(target.join("chronicle/20260811/device/120000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260811/device/120000_60/value"),
        b"already here",
    )
    .unwrap();

    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    assert_eq!(result.retry_disposition, RetryDisposition::Applied);
    let stream = target.join("chronicle/20260811/device");
    assert_eq!(
        fs::read(stream.join("120000_60/value")).unwrap(),
        b"already here"
    );
    assert_eq!(
        fs::read(stream.join("120000_61/value")).unwrap(),
        b"own key"
    );
    assert_eq!(fs::read(stream.join("120000_62/value")).unwrap(), b"moved");
}

#[test]
fn a_segment_is_skipped_only_when_every_key_ingest_would_try_differs() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(source.join("chronicle/20260811/120000_60")).unwrap();
    fs::write(source.join("chronicle/20260811/120000_60/value"), b"new").unwrap();
    for duration in 60..60 + solstone_core_ingest_resolve::MAX_INGEST_SEGMENT_ATTEMPTS {
        let path = target
            .join("chronicle/20260811")
            .join(format!("120000_{duration}"));
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("value"), b"old").unwrap();
    }

    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    assert_eq!(result.retry_disposition, RetryDisposition::Incomplete);
    assert_eq!(result.merge_summary.segments_skipped, 1);
    assert_eq!(
        result.segment_dispositions[0].disposition,
        SegmentDispositionKind::DifferingContentCollision
    );
    assert!(!target.join("chronicle/20260811/120000_160").exists());
}

#[test]
fn archive_merge_dirties_exactly_the_days_with_published_segments() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (day, segment) in [("20260809", "090000_60"), ("20260810", "100000_60")] {
        let path = source.join("chronicle").join(day).join(segment);
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("audio.flac"), day.as_bytes()).unwrap();
    }
    fs::create_dir_all(target.join("chronicle/20260811/110000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260811/110000_60/audio.flac"),
        b"untouched",
    )
    .unwrap();

    let archive = archive_from(&source, &tree.path);
    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    for day in ["20260809", "20260810"] {
        assert!(matches!(
            read_health_marker(&target, day, HealthMarkerKind::Stream).unwrap(),
            HealthMarkerState::Versioned { marker, .. } if marker.generation == 1
        ));
    }
    assert!(matches!(
        read_health_marker(&target, "20260811", HealthMarkerKind::Stream).unwrap(),
        HealthMarkerState::Absent
    ));
}

#[test]
fn archive_marker_failure_is_terminal_after_published_content_is_preserved() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    let segment = source.join("chronicle/20260809/090000_60");
    fs::create_dir_all(&segment).unwrap();
    fs::write(segment.join("audio.flac"), b"published").unwrap();
    fs::create_dir_all(target.join("chronicle/20260809/health/stream.updated")).unwrap();

    let archive = archive_from(&source, &tree.path);
    let error = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap_err();

    match error {
        ImportSourcesError::MergePublishFailed { detail, .. } => {
            let (message, ..) = detail.context_fields().expect("a wrapped detail");
            assert_eq!(message.id(), "journal.cli.journal.archive.import.marker");
            assert!(detail.to_string().contains("20260809"), "{detail}");
        }
        other => panic!("expected MergePublishFailed, got {other:?}"),
    }
    assert_eq!(
        fs::read(target.join("chronicle/20260809/090000_60/audio.flac")).unwrap(),
        b"published"
    );
}

#[test]
fn ambiguous_and_id_colliding_entities_are_staged_for_later_review() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &target,
        "sam-one",
        &json!({"id":"sam-one","name":"Sam Same","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &target,
        "sam-two",
        &json!({"id":"sam-two","name":"Sam Same","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &target,
        "id-collision",
        &json!({"id":"id-collision","name":"Existing","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &source,
        "source-sam",
        &json!({"id":"source-sam","name":"Sam Same","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &source,
        "id-collision",
        &json!({"id":"id-collision","name":"","type":"Person"}),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert!(
        result
            .entity_dispositions
            .iter()
            .any(|item| item.disposition == EntityDispositionKind::StagedAmbiguous)
    );
    assert!(
        result
            .entity_dispositions
            .iter()
            .any(|item| item.disposition == EntityDispositionKind::StagedIdCollision),
        "{:?}",
        result.entity_dispositions
    );
    for item in result
        .entity_dispositions
        .iter()
        .filter_map(|item| item.staging_path.as_ref())
    {
        assert!(item.is_file());
    }
}

#[test]
fn an_archive_copy_the_owner_hid_adds_no_names_or_emails_to_one_shown_here() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &target,
        "dana-lee",
        &json!({"id":"dana-lee","name":"Dana Lee","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &source,
        "source-dana",
        &json!({"id":"source-dana","name":"Dana Lee","type":"Person","blocked":true,
            "aka":["Dee Lee"],"emails":["dana@example.test"]}),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert_eq!(
        result.entity_dispositions.len(),
        1,
        "{:?}",
        result.entity_dispositions
    );
    let dana = &result.entity_dispositions[0];
    assert_ne!(dana.disposition, EntityDispositionKind::Created, "{dana:?}");
    assert!(dana.fields_changed.is_empty(), "{dana:?}");
    let written = load_all_journal_entities(&target).unwrap();
    let here = written
        .iter()
        .find(|entity| entity.value.get("id") == Some(&json!("dana-lee")))
        .expect("the person shown here");
    assert!(
        here.value.get("aka").is_none_or(|aka| aka == &json!([])),
        "{}",
        here.value
    );
    assert!(
        here.value
            .get("emails")
            .is_none_or(|emails| emails == &json!([])),
        "{}",
        here.value
    );
}

#[test]
fn unrelated_names_are_created_rather_than_set_aside_as_near_matches() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &target,
        "ada-lovelace",
        &json!({"id":"ada-lovelace","name":"Ada Lovelace","type":"Person"}),
        None,
    )
    .unwrap();
    for (id, name) in [
        ("grace-hopper", "Grace Hopper"),
        ("alan-turing", "Alan Turing"),
    ] {
        save_entity_identity(
            &source,
            id,
            &json!({"id":id,"name":name,"type":"Person"}),
            None,
        )
        .unwrap();
    }
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert!(
        result
            .entity_dispositions
            .iter()
            .all(|item| item.disposition == EntityDispositionKind::Created),
        "{:?}",
        result.entity_dispositions
    );
    assert!(!target.join("entities/ambiguities.jsonl").exists());
}

#[test]
fn validation_refuses_unsafe_entries_and_busy_lock_reports_metadata_remedy() {
    let tree = TempTree::new();
    let unsafe_archive = tree.path.join("unsafe.zip");
    let mut writer = ZipWriter::new(File::create(&unsafe_archive).unwrap());
    writer
        .start_file("../escape", SimpleFileOptions::default())
        .unwrap();
    writer.write_all(b"no").unwrap();
    writer.finish().unwrap();
    let unsafe_error = merge_journal_archive(
        &unsafe_archive,
        &tree.path.join("target"),
        &options(&tree),
        None,
    )
    .unwrap_err();
    assert!(matches!(
        unsafe_error,
        ImportSourcesError::ArchiveUnsafeEntry {
            phase: ArchiveSafetyPhase::Validation,
            ..
        }
    ));
    let source = tree.path.join("source");
    fs::create_dir_all(source.join("chronicle/20260811/120000_60")).unwrap();
    fs::write(source.join("chronicle/20260811/120000_60/item"), b"x").unwrap();
    let archive = archive_from(&source, &tree.path);
    let target = tree.path.join("target");
    let protected = target.join("health/locks/archive-merge");
    let _lock = hold_lock(&protected, LockOptions::default()).unwrap();
    fs::write(
        target.join("health/locks/archive-merge.owner.json"),
        b"not-json",
    )
    .unwrap();
    let mut locked_options = options(&tree);
    locked_options.lock_options.timeout = std::time::Duration::ZERO;
    let lock_error = merge_journal_archive(&archive, &target, &locked_options, None).unwrap_err();
    match lock_error {
        ImportSourcesError::LockBusy {
            owner_metadata_path,
            owner,
            remedy,
            ..
        } => {
            assert_eq!(owner, None);
            assert!(owner_metadata_path.ends_with("archive-merge.owner.json"));
            assert!(remedy.to_string().contains("owner metadata"));
        }
        other => panic!("unexpected error: {other:?}"),
    }
}

#[test]
fn extraction_fails_partway_and_leaves_no_extraction_directory() {
    let tree = TempTree::new();
    let archive = tree.path.join("corrupt.zip");
    let mut writer = ZipWriter::new(File::create(&archive).unwrap());
    let stored = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    // The first safe entry becomes a regular file. The following safe descendant can pass
    // validation but cannot be extracted below that file, exercising the second layer.
    writer.start_file("chronicle", stored).unwrap();
    writer.write_all(b"not a directory").unwrap();
    writer
        .start_file("chronicle/20260811/120000_60/second", stored)
        .unwrap();
    writer.write_all(b"second").unwrap();
    writer.finish().unwrap();
    let result = merge_journal_archive(&archive, &tree.path.join("target"), &options(&tree), None);
    assert!(
        matches!(result, Err(ImportSourcesError::ExtractionFailed { .. })),
        "{result:?}"
    );
    let work = tree.path.join("work");
    assert!(
        !work.exists()
            || fs::read_dir(work).unwrap().all(|entry| !entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("extract-"))
    );
}

#[test]
fn facet_logs_and_activities_are_idempotent_on_retry() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(source.join("facets/work/logs")).unwrap();
    fs::create_dir_all(source.join("facets/work/activities")).unwrap();
    fs::write(
        source.join("facets/work/logs/events.log"),
        b"first\nsecond\n",
    )
    .unwrap();
    fs::write(
        source.join("facets/work/activities/events.jsonl"),
        b"{\"id\":\"activity-one\"}\n",
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);

    merge_journal_archive(&archive, &target, &options, None).unwrap();
    let log_path = target.join("facets/work/logs/events.log");
    let activity_path = target.join("facets/work/activities/events.jsonl");
    let log_before = fs::read(&log_path).unwrap();
    let activities_before = fs::read(&activity_path).unwrap();

    let retry = merge_journal_archive(&archive, &target, &options, None).unwrap();
    assert_eq!(fs::read(&log_path).unwrap(), log_before);
    assert_eq!(fs::read(&activity_path).unwrap(), activities_before);
    assert_eq!(retry.retry_disposition, RetryDisposition::IdempotentNoop);
}

#[test]
fn idless_activity_rows_are_idempotent_on_retry() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(source.join("facets/work/activities")).unwrap();
    fs::write(
        source.join("facets/work/activities/idless.jsonl"),
        b"{\"summary\":\"no id\"}\n",
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let options = options(&tree);

    merge_journal_archive(&archive, &target, &options, None).unwrap();
    let activity_path = target.join("facets/work/activities/idless.jsonl");
    let before = fs::read(&activity_path).unwrap();
    let retry = merge_journal_archive(&archive, &target, &options, None).unwrap();

    assert_eq!(fs::read(&activity_path).unwrap(), before);
    assert_eq!(retry.retry_disposition, RetryDisposition::IdempotentNoop);
}

#[test]
fn existing_facet_merges_entity_links_and_observations() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    let target_fields = Map::from_iter([("role".to_owned(), Value::String("owner".to_owned()))]);
    save_facet_entity_link(&target, "work", "existing", "existing", &target_fields).unwrap();

    let source_fields = Map::from_iter([("role".to_owned(), Value::String("member".to_owned()))]);
    save_facet_entity_link(
        &source,
        "work",
        "from-archive",
        "from-archive",
        &source_fields,
    )
    .unwrap();
    add_observation(
        &source,
        "work",
        "from-archive",
        "from archive",
        Some("2026-08-11"),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);

    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    let link: Value = serde_json::from_slice(
        &fs::read(target.join("facets/work/entities/from-archive/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "from-archive");
    assert_eq!(link["role"], "member");
    let observations =
        fs::read_to_string(target.join("facets/work/entities/from-archive/observations.jsonl"))
            .unwrap();
    assert!(observations.contains("from archive"));
}

#[test]
fn staged_entity_id_cannot_escape_the_staging_root() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for id in ["first", "second"] {
        save_entity_identity(
            &target,
            id,
            &json!({"id":id,"name":"Ambiguous Name","type":"Person"}),
            None,
        )
        .unwrap();
    }
    fs::create_dir_all(source.join("entities/safe")).unwrap();
    fs::write(
        source.join("entities/safe/entity.json"),
        br#"{"id":"../../../../escape","name":"Ambiguous Name","type":"Person"}"#,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);

    let error = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap_err();
    assert!(matches!(error, ImportSourcesError::StagingWrite { .. }));
    assert!(!tree.path.join("escape.json").exists());
}

#[test]
fn new_principal_claim_conflict_is_reported_without_adopting_the_claim() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &target,
        "owner",
        &json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &source,
        "new-person",
        &json!({"id":"new-person","name":"Qxjvplmzt","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    assert!(read_journal_principal(&target).unwrap().is_some());
    assert!(read_journal_principal(&source).unwrap().is_some());
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let disposition = result
        .entity_dispositions
        .iter()
        .find(|item| item.source_id == "new-person")
        .unwrap();
    assert_eq!(
        disposition.principal_adoption,
        PrincipalAdoption::ConflictReportedSeparately
    );
    assert_eq!(
        load_all_journal_entities(&target)
            .unwrap()
            .into_iter()
            .find(|entity| entity.id == "new-person")
            .unwrap()
            .value
            .get("is_principal"),
        None
    );
    let collision = result.principal_collision.unwrap();
    assert_eq!(collision.target_entity_id, "owner");
    assert_eq!(collision.source_entity_id, "new-person");
    assert_eq!(collision.target_name, "Owner");
    assert_eq!(collision.source_name, "Qxjvplmzt");
}

#[test]
fn staged_principal_claim_reports_collision_marked_staged() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (id, value) in [
        (
            "owner",
            json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
        ),
        (
            "sam-one",
            json!({"id":"sam-one","name":"Sam Same","type":"Person"}),
        ),
        (
            "sam-two",
            json!({"id":"sam-two","name":"Sam Same","type":"Person"}),
        ),
    ] {
        save_entity_identity(&target, id, &value, None).unwrap();
    }
    save_entity_identity(
        &source,
        "source-sam",
        &json!({"id":"source-sam","name":"Sam Same","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let disposition = result
        .entity_dispositions
        .iter()
        .find(|item| item.source_id == "source-sam")
        .unwrap();
    assert_eq!(
        disposition.disposition,
        EntityDispositionKind::StagedAmbiguous
    );
    assert_eq!(
        disposition.principal_adoption,
        PrincipalAdoption::ConflictReportedSeparately
    );
    let collision = result.principal_collision.unwrap();
    assert_eq!(collision.target_entity_id, "owner");
    assert_eq!(collision.source_entity_id, "source-sam");
    assert_eq!(collision.source_name, "Sam Same");
    assert!(collision.staged);
}

#[test]
fn same_name_principal_claim_reports_collision() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &target,
        "owner",
        &json!({"id":"owner","name":"Shared Name","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &source,
        "source-principal",
        &json!({"id":"source-principal","name":"Shared Name","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    let collision = result.principal_collision.unwrap();
    assert_eq!(collision.target_entity_id, "owner");
    assert_eq!(collision.source_entity_id, "source-principal");
    assert_eq!(collision.target_name, "Shared Name");
    assert_eq!(collision.source_name, "Shared Name");
}

#[test]
fn facet_failure_after_staged_segments_leaves_target_unchanged() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(target.join("chronicle/20260101/120000_60")).unwrap();
    fs::write(
        target.join("chronicle/20260101/120000_60/keep"),
        b"keep-day",
    )
    .unwrap();
    save_entity_identity(
        &target,
        "keep",
        &json!({"id":"keep","name":"Keep","type":"Person"}),
        None,
    )
    .unwrap();
    fs::create_dir_all(target.join("facets/keep")).unwrap();
    fs::write(
        target.join("facets/keep/facet.json"),
        b"{\"name\":\"keep\"}",
    )
    .unwrap();
    fs::create_dir_all(target.join("imports/keep")).unwrap();
    fs::write(target.join("imports/keep/file"), b"keep-import").unwrap();
    fs::create_dir_all(source.join("chronicle/20260311/120000_60")).unwrap();
    fs::write(
        source.join("chronicle/20260311/120000_60/value"),
        b"new-day",
    )
    .unwrap();
    save_entity_identity(
        &source,
        "fresh",
        &json!({"id":"fresh","name":"Fresh","type":"Person"}),
        None,
    )
    .unwrap();
    fs::create_dir_all(source.join("facets/keep/entities/bad")).unwrap();
    fs::write(
        source.join("facets/keep/entities/bad/entity.json"),
        b"not-json",
    )
    .unwrap();
    fs::create_dir_all(source.join("imports/new-id")).unwrap();
    fs::write(source.join("imports/new-id/file"), b"new-import").unwrap();
    let before = family_snapshot(&target);
    let archive = archive_from(&source, &tree.path);

    let error = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap_err();
    assert!(
        matches!(error, ImportSourcesError::FacetMerge { .. }),
        "{error:?}"
    );
    assert!(!matches!(
        error,
        ImportSourcesError::MergePublishFailed { .. }
    ));
    let mut after = family_snapshot(&target);
    // A segment claim keeps its stable lock entry even when publication rolls back.
    assert_eq!(
        after.remove("chronicle/20260311/120000_60.lock"),
        Some(Vec::new())
    );
    assert_eq!(after, before);
    let claimed_day = target.join("chronicle/20260311");
    let entries = fs::read_dir(&claimed_day)
        .unwrap()
        .map(|entry| entry.unwrap())
        .collect::<Vec<_>>();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].file_name(), "120000_60.lock");
    assert!(entries[0].file_type().unwrap().is_file());
    assert!(!claimed_day.join("120000_60").exists());
    assert!(find_named(&tree.path.join("work"), "publish-undo").is_none());
}

#[test]
fn extra_zip_members_are_skipped_and_absent_from_target() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(source.join("chronicle/20260311/120000_60")).unwrap();
    fs::write(source.join("chronicle/20260311/120000_60/value"), b"day").unwrap();
    fs::create_dir_all(source.join("health/pruning-runs")).unwrap();
    fs::write(source.join("health/pruning-runs/x.jsonl"), b"{}\n").unwrap();
    fs::write(source.join("_export.json"), b"{}").unwrap();
    fs::create_dir_all(source.join("identity")).unwrap();
    fs::write(source.join("identity/owner.md"), b"# owner").unwrap();
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert!(target.join("chronicle/20260311/120000_60/value").is_file());
    assert!(!target.join("health/pruning-runs").exists());
    assert!(!target.join("_export.json").exists());
    assert!(!target.join("identity").exists());
    let log = fs::read_to_string(&result.decision_log_path).unwrap();
    assert!(log.contains("\"state\":\"skipped\""));
    assert!(log.contains("_export.json"));
    assert!(log.contains("identity"));
    assert!(log.contains("health"));
}

fn family_snapshot(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut files = std::collections::BTreeMap::new();
    for family in ["chronicle", "entities", "facets", "imports"] {
        let path = root.join(family);
        if !path.exists() {
            continue;
        }
        fn visit(
            root: &Path,
            current: &Path,
            files: &mut std::collections::BTreeMap<String, Vec<u8>>,
        ) {
            let Ok(entries) = fs::read_dir(current) else {
                return;
            };
            for entry in entries.filter_map(Result::ok) {
                let ty = entry.file_type().ok();
                if ty.as_ref().is_some_and(std::fs::FileType::is_dir) {
                    visit(root, &entry.path(), files);
                } else if ty.as_ref().is_some_and(std::fs::FileType::is_file) {
                    let relative = entry
                        .path()
                        .strip_prefix(root)
                        .expect("under root")
                        .to_string_lossy()
                        .replace('\\', "/");
                    files.insert(relative, fs::read(entry.path()).unwrap());
                }
            }
        }
        visit(root, &path, &mut files);
    }
    files
}

fn find_named(root: &Path, name: &str) -> Option<PathBuf> {
    fn visit(current: &Path, name: &str) -> Option<PathBuf> {
        let entries = fs::read_dir(current).ok()?;
        for entry in entries.filter_map(Result::ok) {
            if entry.file_name() == name {
                return Some(entry.path());
            }
            if entry.file_type().ok()?.is_dir()
                && let Some(found) = visit(&entry.path(), name)
            {
                return Some(found);
            }
        }
        None
    }
    visit(root, name)
}

fn options(tree: &TempTree) -> ArchiveMergeOptions {
    ArchiveMergeOptions {
        working_root: tree.path.join("work"),
        ..ArchiveMergeOptions::default()
    }
}
fn archive_from(source: &Path, tree: &Path) -> PathBuf {
    let archive = tree.join(format!("{}.zip", NEXT.fetch_add(1, Ordering::Relaxed)));
    let mut writer = ZipWriter::new(File::create(&archive).unwrap());
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    fn add(writer: &mut ZipWriter<File>, root: &Path, current: &Path, options: SimpleFileOptions) {
        let mut entries = fs::read_dir(current)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            if entry.file_type().unwrap().is_dir() {
                add(writer, root, &path, options);
            } else {
                writer
                    .start_file(
                        path.strip_prefix(root)
                            .unwrap()
                            .to_string_lossy()
                            .replace('\\', "/"),
                        options,
                    )
                    .unwrap();
                writer.write_all(&fs::read(path).unwrap()).unwrap();
            }
        }
    }
    add(&mut writer, source, source, options);
    writer.finish().unwrap();
    archive
}
struct TempTree {
    path: PathBuf,
}
impl TempTree {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "solstone-archive-merge-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self { path }
    }
}
impl Drop for TempTree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.path).unwrap();
    }
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// A body window as a real import leaves one: rows, and nothing else.
fn body_window(root: &Path, day: &str, key: &str, row_id: &str) {
    let row = json!({"kind": "reading", "id": row_id, "source": "apple_health",
        "type": "HKQuantityTypeIdentifierHeartRate", "label": "heart rate", "value": "60",
        "at": format!("2026-01-10 09:00:00 -0700")});
    write(
        root,
        &format!("chronicle/{day}/import.apple_health/{key}/body.jsonl"),
        format!("{row}\n").as_bytes(),
    );
}

const APPLE_ZONE: &str = "imports/.apple_health-zone.json";
const DENVER: &[u8] = br#"{"zone":"America/Denver"}"#;
const NEW_YORK: &[u8] = br#"{"zone":"America/New_York"}"#;

#[test]
fn a_merged_body_source_keeps_its_zone_and_leaves_another_journals_run_state_behind() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    body_window(&source, "20260110", "090000_3600", "r1");
    write(&source, APPLE_ZONE, DENVER);
    for name in ["oura", "garmin", "strava"] {
        write(&source, &format!("imports/.{name}-zone.json"), DENVER);
    }
    write(&source, "imports/.apple_health-run/state.json", b"{}");
    write(&source, "imports/.oura-run/state.json", b"{}");
    write(&source, "imports/.garmin-run/state.json", b"{}");
    // Old bundles, native and Python-era, are carried as they always were.
    write(
        &source,
        "imports/body-01ARZ3NDEKTSV4RRFFQ69G5FAV/manifest.json",
        b"{}",
    );
    write(&source, "imports/20240101_120000/manifest.json", b"{}");

    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    for name in ["apple_health", "oura", "garmin", "strava"] {
        let zone = target.join(format!("imports/.{name}-zone.json"));
        assert_eq!(fs::read(zone).unwrap(), DENVER, "{name}");
    }
    assert!(
        target
            .join("chronicle/20260110/import.apple_health/090000_3600/body.jsonl")
            .is_file()
    );
    assert!(!target.join("imports/.apple_health-run").exists());
    assert!(!target.join("imports/.oura-run").exists());
    assert!(!target.join("imports/.garmin-run").exists());
    assert!(
        target
            .join("imports/body-01ARZ3NDEKTSV4RRFFQ69G5FAV/manifest.json")
            .is_file()
    );
    assert!(
        target
            .join("imports/20240101_120000/manifest.json")
            .is_file()
    );
    assert!(result.merge_summary.body_zones_differ.is_empty());
}

#[test]
fn a_zone_this_journal_already_holds_is_kept_and_a_different_one_is_counted_in_hours() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    body_window(&source, "20260110", "090000_3600", "r1");
    body_window(&source, "20260110", "100000_300", "r2");
    write(&source, APPLE_ZONE, NEW_YORK);
    write(&target, APPLE_ZONE, DENVER);

    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    assert_eq!(fs::read(target.join(APPLE_ZONE)).unwrap(), DENVER);
    // The windows merge anyway, and the summary says how much is on another clock.
    assert_eq!(result.merge_summary.body_zones_differ.len(), 1);
    assert_eq!(
        result.merge_summary.body_zones_differ[0].source,
        "Apple Health"
    );
    // An hour and five minutes of the clock: no more than that is claimed.
    assert_eq!(result.merge_summary.body_zones_differ[0].hours, 1);
}

/// The summary's line for windows arriving in New York's zone over Denver's.
fn zone_differs_after(windows: &[(&str, &str)], held: &[u8]) -> Vec<(String, u64)> {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    for (index, (day, key)) in windows.iter().enumerate() {
        body_window(&source, day, key, &format!("r{index}"));
    }
    write(&source, APPLE_ZONE, NEW_YORK);
    write(&target, APPLE_ZONE, held);
    let archive = archive_from(&source, &tree.path);
    merge_journal_archive(&archive, &target, &options(&tree), None)
        .unwrap()
        .merge_summary
        .body_zones_differ
        .into_iter()
        .map(|differs| (differs.source, differs.hours))
        .collect()
}

#[test]
fn hours_on_another_clock_count_each_stretch_once_and_a_day_score_none() {
    let line = zone_differs_after(
        &[
            ("20260110", "090000_3600"),
            ("20260110", "090000_3601"),
            ("20260110", "093000_300"),
            ("20260110", "000000_86400"),
        ],
        DENVER,
    );
    assert_eq!(line, [("Apple Health".to_owned(), 1)]);
}

#[test]
fn hours_on_another_clock_join_across_midnight() {
    let line = zone_differs_after(
        &[("20260110", "230000_7200"), ("20260111", "000000_3600")],
        DENVER,
    );
    assert_eq!(line, [("Apple Health".to_owned(), 2)]);
}

#[test]
fn less_than_an_hour_on_another_clock_is_still_said() {
    let line = zone_differs_after(&[("20260110", "090000_300")], DENVER);
    assert_eq!(line, [("Apple Health".to_owned(), 0)]);
}

#[test]
fn only_day_scores_on_another_clock_say_nothing() {
    assert!(zone_differs_after(&[("20260110", "000000_86400")], DENVER).is_empty());
}

#[test]
fn a_zone_this_journal_holds_but_cannot_read_is_not_called_different() {
    assert!(zone_differs_after(&[("20260110", "090000_3600")], b"not json").is_empty());
}

#[test]
fn the_same_zone_on_both_sides_says_nothing() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    body_window(&source, "20260110", "090000_3600", "r1");
    write(&source, APPLE_ZONE, DENVER);
    write(&target, APPLE_ZONE, DENVER);
    let archive = archive_from(&source, &tree.path);
    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert!(result.merge_summary.body_zones_differ.is_empty());
}

#[test]
fn a_body_window_landing_on_a_retired_card_steps_around_it_and_an_old_card_merges_as_ever() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    let card = "chronicle/20260110/import.apple_health/000000_300/day_summary_transcript.md";
    write(&target, card, b"# a retired card");
    body_window(&source, "20260110", "000000_300", "r1");
    write(&source, APPLE_ZONE, DENVER);
    // The archive's own card, on a day the target doesn't hold, comes in too.
    let other_card = "chronicle/20260111/import.apple_health/000000_300/day_summary_transcript.md";
    write(&source, other_card, b"# another retired card");

    let archive = archive_from(&source, &tree.path);
    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    assert!(target.join(card).is_file());
    assert!(
        target
            .join("chronicle/20260110/import.apple_health/000000_301/body.jsonl")
            .is_file()
    );
    assert!(target.join(other_card).is_file());
}

#[test]
fn a_journal_that_merged_the_same_hour_keeps_both_copies_on_the_grid() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    body_window(&source, "20260110", "090000_3600", "from-archive");
    body_window(&target, "20260110", "090000_3600", "from-here");
    write(&source, APPLE_ZONE, DENVER);
    write(&target, APPLE_ZONE, DENVER);

    let archive = archive_from(&source, &tree.path);
    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let stream = target.join("chronicle/20260110/import.apple_health");
    assert!(stream.join("090000_3600/body.jsonl").is_file());
    assert!(stream.join("090000_3601/body.jsonl").is_file());
}

#[test]
fn an_exported_journal_carries_its_body_zone_through_a_merge() {
    use solstone_core_journal_archive::{ArchiveSource, EncodeArchiveRequest, encode_archive};
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    fs::create_dir_all(&target).unwrap();
    body_window(&source, "20260110", "090000_3600", "r1");
    write(&source, APPLE_ZONE, DENVER);
    let archive = tree.path.join("portable.zip");
    let opened = ArchiveSource::open(&source).unwrap();
    encode_archive(
        &EncodeArchiveRequest {
            source: &opened,
            solstone_version: "2.0.0",
            exported_at: "2026-01-01T00:00:00Z",
            day_window: None,
        },
        &mut File::create(&archive).unwrap(),
    )
    .unwrap();
    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert_eq!(fs::read(target.join(APPLE_ZONE)).unwrap(), DENVER);
}

#[test]
fn an_entity_merged_away_in_this_journal_refuses_the_import_and_changes_nothing() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &source,
        "sunstone",
        &json!({"id":"sunstone","name":"Zzyzx Tangent","type":"Project"}),
        None,
    )
    .unwrap();
    // The journal merged `sunstone` away; nothing else matches the name.
    fs::create_dir_all(target.join("entities")).unwrap();
    fs::write(
        target.join("entities/retired.json"),
        serde_json::to_vec(
            &json!({"ids":{"sunstone":{"state":"merged","dir":"sunstone","successor":"solstone"}}}),
        )
        .unwrap(),
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);
    let error = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap_err();
    assert!(error.to_string().contains("'solstone'"), "{error}");
    assert!(!target.join("entities/sunstone").exists());
    assert!(load_all_journal_entities(&target).unwrap().is_empty());
}

fn tombstone(target: &Path, id: &str) {
    fs::create_dir_all(target.join("entities")).unwrap();
    fs::write(
        target.join("entities/retired.json"),
        serde_json::to_vec(&json!({"ids":{id:{"state":"deleted","dir":id}}})).unwrap(),
    )
    .unwrap();
}

fn linked_with_note(root: &Path, facet: &str, folder: &str, entity_id: &str) {
    save_facet_entity_link(root, facet, folder, entity_id, &Map::new()).unwrap();
    add_observation(root, facet, folder, "a note", Some("2026-08-11"), None).unwrap();
}

#[test]
fn an_entity_deleted_here_is_held_and_its_links_are_left_out() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (id, name) in [("bob", "Qqxq Bob"), ("carol", "Qqxq Carol")] {
        save_entity_identity(
            &source,
            id,
            &json!({"id":id,"name":name,"type":"Person"}),
            None,
        )
        .unwrap();
    }
    // `work` exists here, so links merge one by one; `team` is new, so it is
    // copied whole.
    save_facet_entity_link(&target, "work", "existing", "existing", &Map::new()).unwrap();
    for facet in ["work", "team"] {
        linked_with_note(&source, facet, "bob", "bob");
        linked_with_note(&source, facet, "carol", "carol");
    }
    tombstone(&target, "bob");
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert!(!target.join("entities/bob").exists());
    assert!(target.join("entities/carol/entity.json").is_file());
    assert!(result.entity_dispositions.iter().any(|item| {
        item.source_id == "bob" && item.disposition == EntityDispositionKind::StagedDeletedHere
    }));
    for facet in ["work", "team"] {
        assert!(
            !target.join(format!("facets/{facet}/entities/bob")).exists(),
            "{facet}"
        );
        assert!(
            target
                .join(format!("facets/{facet}/entities/carol/observations.jsonl"))
                .is_file(),
            "{facet}"
        );
    }
    assert_eq!(result.merge_summary.entity_links_skipped, 2);
}

#[test]
fn a_link_to_a_deleted_id_follows_the_entity_it_matched_unless_the_facet_has_it() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &source,
        "bob",
        &json!({"id":"bob","name":"Qqxq Bob","type":"Person"}),
        None,
    )
    .unwrap();
    // Here, `bob` was deleted and the owner added "Qqxq Bob" again.
    save_entity_identity(
        &target,
        "bob_2",
        &json!({"id":"bob_2","name":"Qqxq Bob","type":"Person"}),
        None,
    )
    .unwrap();
    tombstone(&target, "bob");
    save_facet_entity_link(&target, "work", "existing", "existing", &Map::new()).unwrap();
    save_facet_entity_link(&target, "home", "bob_2", "bob_2", &Map::new()).unwrap();
    linked_with_note(&source, "work", "bob", "bob");
    linked_with_note(&source, "home", "bob", "bob");
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    // `work` had no link to bob_2: the archive's link becomes one, in the
    // folder named by bob_2's id, with its note.
    let link: Value = serde_json::from_slice(
        &fs::read(target.join("facets/work/entities/bob_2/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "bob_2");
    assert!(!target.join("facets/work/entities/bob").exists());
    assert!(
        fs::read_to_string(target.join("facets/work/entities/bob_2/observations.jsonl"))
            .unwrap()
            .contains("a note")
    );
    // `home` already links bob_2: the note joins that link, no second one.
    assert!(!target.join("facets/home/entities/bob").exists());
    assert!(
        fs::read_to_string(target.join("facets/home/entities/bob_2/observations.jsonl"))
            .unwrap()
            .contains("a note")
    );
    assert_eq!(result.merge_summary.entity_links_skipped, 0);
    assert!(!target.join("entities/bob").exists());
}

#[test]
fn two_archive_links_to_a_deleted_id_become_one_link_to_the_entity_it_matched() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &source,
        "bob",
        &json!({"id":"bob","name":"Qqxq Bob","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &target,
        "bob_2",
        &json!({"id":"bob_2","name":"Qqxq Bob","type":"Person"}),
        None,
    )
    .unwrap();
    tombstone(&target, "bob");
    save_facet_entity_link(&target, "work", "existing", "existing", &Map::new()).unwrap();
    // The archive links `bob` from two folders.
    linked_with_note(&source, "work", "bob", "bob");
    linked_with_note(&source, "work", "robert", "bob");
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    let links: Vec<String> = fs::read_dir(target.join("facets/work/entities"))
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path().join("entity.json");
            let link: Value = serde_json::from_slice(&fs::read(path).ok()?).ok()?;
            Some(link["entity_id"].as_str()?.to_owned())
        })
        .filter(|id| id == "bob_2")
        .collect();
    assert_eq!(links.len(), 1);
    assert!(
        fs::read_to_string(target.join("facets/work/entities/bob_2/observations.jsonl"))
            .unwrap()
            .contains("a note")
    );
    assert_eq!(result.merge_summary.entity_links_skipped, 0);
}

#[test]
fn an_archives_entities_are_never_matched_against_each_other() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (id, name) in [("javier", "Javier"), ("javier_garcia", "Javier Garcia")] {
        save_entity_identity(
            &source,
            id,
            &json!({"id": id, "name": name, "type": "Person"}),
            None,
        )
        .unwrap();
    }
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert_eq!(
        result.merge_summary.entities_created, 2,
        "{:?}",
        result.entity_dispositions
    );
    assert_eq!(result.merge_summary.entities_staged, 0);
    let mut names: Vec<String> = load_all_journal_entities(&target)
        .unwrap()
        .into_iter()
        .map(|entity| entity.value["name"].as_str().unwrap().to_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["Javier", "Javier Garcia"]);

    // The same archive again finds each entity it brought, and adds nothing.
    let again = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    assert_eq!(again.merge_summary.entities_created, 0);
    assert_eq!(again.merge_summary.entities_staged, 0);
    assert_eq!(load_all_journal_entities(&target).unwrap().len(), 2);
}

#[test]
fn a_link_follows_its_entity_into_the_one_it_matched_by_name() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    save_entity_identity(
        &source,
        "ada",
        &json!({"id":"ada","name":"Qqxq Ada","type":"Person"}),
        None,
    )
    .unwrap();
    // Here, "Qqxq Ada" is `countess`, and `ada` is somebody else.
    save_entity_identity(
        &target,
        "countess",
        &json!({"id":"countess","name":"Qqxq Ada","type":"Person"}),
        None,
    )
    .unwrap();
    save_entity_identity(
        &target,
        "ada",
        &json!({"id":"ada","name":"Wrbnkq Zorp","type":"Person"}),
        None,
    )
    .unwrap();
    // `work` is a facet here too; `fresh` arrives with the archive.
    save_facet_entity_link(&target, "work", "existing", "existing", &Map::new()).unwrap();
    linked_with_note(&source, "work", "ada", "ada");
    linked_with_note(&source, "fresh", "ada", "ada");
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    for facet in ["work", "fresh"] {
        let link: Value = serde_json::from_slice(
            &fs::read(target.join(format!("facets/{facet}/entities/countess/entity.json")))
                .unwrap(),
        )
        .unwrap();
        assert_eq!(link["entity_id"], "countess", "{facet}");
        assert!(
            !target.join(format!("facets/{facet}/entities/ada")).exists(),
            "{facet}: the archive's note must not reach this journal's `ada`"
        );
        assert_eq!(notes_at(&target, facet, "countess").len(), 1, "{facet}");
    }
    assert_eq!(result.merge_summary.entity_links_skipped, 0);
}

fn notes_at(root: &Path, facet: &str, folder: &str) -> Vec<Value> {
    fs::read_to_string(root.join(format!(
        "facets/{facet}/entities/{folder}/observations.jsonl"
    )))
    .unwrap()
    .lines()
    .map(|line| serde_json::from_str(line).unwrap())
    .collect()
}

fn with_ada(source: &Path, target: &Path) {
    for root in [source, target] {
        save_entity_identity(
            root,
            "ada",
            &json!({"id":"ada","name":"Qqxq Ada","type":"Person"}),
            None,
        )
        .unwrap();
    }
    save_facet_entity_link(target, "work", "existing", "existing", &Map::new()).unwrap();
}

#[test]
fn an_imported_link_keeps_the_notes_already_written_under_its_folder() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    with_ada(&source, &target);
    // Notes written here for the name before it was linked in this facet.
    for note in ["first here", "second here"] {
        add_observation(&target, "work", "ada", note, Some("2026-08-01"), None).unwrap();
    }
    linked_with_note(&source, "work", "ada", "ada");
    let archive = archive_from(&source, &tree.path);

    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let link: Value = serde_json::from_slice(
        &fs::read(target.join("facets/work/entities/ada/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "ada");
    let notes = notes_at(&target, "work", "ada");
    let contents: Vec<&str> = notes
        .iter()
        .map(|note| note["content"].as_str().unwrap())
        .collect();
    assert_eq!(contents, ["first here", "second here", "a note"]);
    let ids: std::collections::BTreeSet<u64> = notes
        .iter()
        .map(|note| note["id"].as_u64().unwrap())
        .collect();
    assert_eq!(ids.len(), notes.len());
}

#[test]
fn an_import_keeps_this_journals_link_fields_and_adds_nothing_twice() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    with_ada(&source, &target);
    save_facet_entity_link(
        &target,
        "work",
        "ada",
        "ada",
        json!({"detached": true}).as_object().unwrap(),
    )
    .unwrap();
    linked_with_note(&source, "work", "ada", "ada");
    let archive = archive_from(&source, &tree.path);

    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
    let after_first = notes_at(&target, "work", "ada");
    merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let link: Value = serde_json::from_slice(
        &fs::read(target.join("facets/work/entities/ada/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["detached"], true, "the owner removed it here");
    assert_eq!(notes_at(&target, "work", "ada"), after_first);
    assert_eq!(after_first.len(), 1);
}

#[test]
fn an_import_never_files_one_entitys_notes_under_another_sharing_its_folder() {
    let tree = TempTree::new();
    let source = tree.path.join("source");
    let target = tree.path.join("target");
    for (id, name) in [("robert", "Qqxq Robert"), ("bob", "Qqxq Bob")] {
        for root in [&source, &target] {
            save_entity_identity(
                root,
                id,
                &json!({"id":id,"name":name,"type":"Person"}),
                None,
            )
            .unwrap();
        }
    }
    // Here, robert's link sits in a folder named `bob`, as older builds wrote it.
    save_facet_entity_link(&target, "work", "bob", "robert", &Map::new()).unwrap();
    add_observation(
        &target,
        "work",
        "bob",
        "robert here",
        Some("2026-08-01"),
        None,
    )
    .unwrap();
    // The archive links both, robert's folder sorting first.
    save_facet_entity_link(&source, "work", "a_robert", "robert", &Map::new()).unwrap();
    add_observation(
        &source,
        "work",
        "a_robert",
        "about robert",
        Some("2026-08-02"),
        None,
    )
    .unwrap();
    save_facet_entity_link(&source, "work", "bob_jones", "bob", &Map::new()).unwrap();
    add_observation(
        &source,
        "work",
        "bob_jones",
        "about bob",
        Some("2026-08-03"),
        None,
    )
    .unwrap();
    let archive = archive_from(&source, &tree.path);

    let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();

    let robert =
        fs::read_to_string(target.join("facets/work/entities/bob/observations.jsonl")).unwrap();
    assert!(robert.contains("about robert"));
    assert!(!robert.contains("about bob"), "{robert}");
    assert_eq!(result.merge_summary.entity_links_skipped, 1);
}

#[test]
fn portable_export_and_merge_preserve_colliding_owner_names() {
    use solstone_core_journal_archive::{ArchiveSource, EncodeArchiveRequest, encode_archive};
    use std::io::Read;
    for selected_id in ["cache", "indexer"] {
        let tree = TempTree::new();
        let source = tree.path.join("source");
        let target = tree.path.join("target");
        let mut kept = Vec::new();
        for id in [selected_id] {
            for family in ["entities", "facets"] {
                let (name, bytes) = if family == "entities" {
                    (
                        format!("{family}/{id}/entity.json"),
                        json!({"id":id,"name":id,"type":"Person"})
                            .to_string()
                            .into_bytes(),
                    )
                } else {
                    (
                        format!("{family}/{id}/facet.json"),
                        json!({"name":id,"title":id}).to_string().into_bytes(),
                    )
                };
                kept.push((name, bytes));
            }
        }
        for name in [
            "imports/item/original.key",
            "imports/health-dedupe.sqlite-notes/original.key",
            "imports/health-dedupe.sqlite-wal/original.key",
            "imports/health-dedupe.sqlite/original.key",
            "chronicle/20260101/indexer/120001_60.sqlite/original.key",
            "imports/item/.removing",
            "imports/item/notes.removing_original",
            "imports/item/cache/owner.sqlite",
            "chronicle/20260101/indexer/120000_60/slides.key",
            "chronicle/20260101/source/120000_60/audio.jsonl.lock",
            "chronicle/20260101/source/120000_60/.tmp_123_4.tmp",
        ] {
            kept.push((name.to_owned(), b"owner bytes".to_vec()));
        }
        let omitted = [
            "indexer/journal.sqlite",
            ".removing_root/owner.json",
            "chronicle/20260101/.removing_flat/owner.json",
            "chronicle/20260101/source/.removing_qualified/owner.json",
            "imports/item/deep/.removing_deep/owner.json",
            "chronicle/20260101/120000_60/.removing_original",
            "imports/.health-dedupe.sqlite.rebuild-journal",
            "chronicle/20260101/indexer/indexer.sqlite",
            "health/brain-fingerprint.key",
            "config/.tmp_123_4.tmp",
        ];
        for (name, bytes) in kept
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .chain(
                omitted
                    .iter()
                    .map(|name| (*name, b"synthetic secret".as_slice())),
            )
        {
            let path = source.join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        let credential_name = "mcp-endpoint/pop.ed25519.pk8";
        let source_credential = b"synthetic exported owner credential";
        let source_credential_path = source.join(credential_name);
        fs::create_dir_all(source_credential_path.parent().unwrap()).unwrap();
        fs::write(&source_credential_path, source_credential).unwrap();
        let archive = tree.path.join("portable.zip");
        let source = ArchiveSource::open(&source).unwrap();
        encode_archive(
            &EncodeArchiveRequest {
                source: &source,
                solstone_version: "2.0.0",
                exported_at: "2026-01-01T00:00:00Z",
                day_window: None,
            },
            &mut File::create(&archive).unwrap(),
        )
        .unwrap();
        let mut zip = zip::ZipArchive::new(File::open(&archive).unwrap()).unwrap();
        for (name, bytes) in &kept {
            let mut actual = Vec::new();
            zip.by_name(name).unwrap().read_to_end(&mut actual).unwrap();
            assert_eq!(&actual, bytes, "{name}");
        }
        let mut exported_credential = Vec::new();
        zip.by_name(credential_name)
            .unwrap()
            .read_to_end(&mut exported_credential)
            .unwrap();
        assert_eq!(exported_credential, source_credential);
        for name in omitted {
            assert!(zip.by_name(name).is_err(), "{name}");
        }
        drop(zip);
        let target_credential = target.join(credential_name);
        let receiving_credential = b"synthetic receiving owner credential";
        fs::create_dir_all(target_credential.parent().unwrap()).unwrap();
        fs::write(&target_credential, receiving_credential).unwrap();
        let merged = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
        assert_eq!(merged.merge_summary.entities_created, 1, "{merged:?}");
        assert_eq!(fs::read(&target_credential).unwrap(), receiving_credential);
        assert_eq!(
            fs::read(&source_credential_path).unwrap(),
            source_credential
        );
        for (name, bytes) in &kept {
            let actual =
                fs::read(target.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
            if name.starts_with("entities/") {
                let actual: Value = serde_json::from_slice(&actual).unwrap();
                assert_eq!(
                    actual["name"],
                    serde_json::from_slice::<Value>(bytes).unwrap()["name"]
                );
            } else if name.starts_with("facets/") {
                let actual: Value = serde_json::from_slice(&actual).unwrap();
                assert_eq!(
                    actual["title"],
                    serde_json::from_slice::<Value>(bytes).unwrap()["title"]
                );
            } else {
                assert_eq!(&actual, bytes, "{name}");
            }
        }
    }
}

#[test]
fn merge_journal_archive_restores_stored_and_deflated_png_members() {
    use solstone_core_journal_archive::{ArchiveSource, EncodeArchiveRequest, encode_archive};

    let tree = TempTree::new();
    let source_dir = tree.path.join("source");
    let target_dir = tree.path.join("target");
    let archive_path = tree.path.join("export.zip");
    fs::create_dir_all(source_dir.join("chronicle/20260401/120000_60")).unwrap();
    fs::create_dir_all(&target_dir).unwrap();

    let mut stored_png = Vec::with_capacity(96 * 1024 + 33);
    stored_png.extend_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR");
    stored_png.extend_from_slice(&[0_u8; 17]);
    let mut state = 0x517c_c1b7_2722_0a95_u64;
    for _ in 0..(96 * 1024) {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        stored_png.push((state >> 56) as u8);
    }

    let mut deflated_png = Vec::with_capacity(96 * 1024 + 33);
    deflated_png.extend_from_slice(b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR");
    deflated_png.extend_from_slice(&[0_u8; 17]);
    deflated_png.extend(std::iter::repeat_n(0x33_u8, 96 * 1024));

    let note = b"{\"kind\":\"note\",\"text\":\"portable\"}\n";
    fs::write(
        source_dir.join("chronicle/20260401/120000_60/screen.png"),
        &stored_png,
    )
    .unwrap();
    fs::write(
        source_dir.join("chronicle/20260401/120000_60/flat.png"),
        &deflated_png,
    )
    .unwrap();
    fs::write(
        source_dir.join("chronicle/20260401/120000_60/note.jsonl"),
        note,
    )
    .unwrap();

    let source = ArchiveSource::open(&source_dir).unwrap();
    encode_archive(
        &EncodeArchiveRequest {
            source: &source,
            solstone_version: "2.0.0",
            exported_at: "2026-04-01T00:00:00Z",
            day_window: None,
        },
        &mut File::create(&archive_path).unwrap(),
    )
    .unwrap();

    let mut zip = zip::ZipArchive::new(File::open(&archive_path).unwrap()).unwrap();
    assert_eq!(
        zip.by_name("chronicle/20260401/120000_60/screen.png")
            .unwrap()
            .compression(),
        zip::CompressionMethod::Stored
    );
    assert_eq!(
        zip.by_name("chronicle/20260401/120000_60/flat.png")
            .unwrap()
            .compression(),
        zip::CompressionMethod::Deflated
    );
    drop(zip);

    let merged = merge_journal_archive(&archive_path, &target_dir, &options(&tree), None).unwrap();
    assert!(merged.merge_summary.segments_copied >= 1, "{merged:?}");
    assert_eq!(
        fs::read(target_dir.join("chronicle/20260401/120000_60/screen.png")).unwrap(),
        stored_png
    );
    assert_eq!(
        fs::read(target_dir.join("chronicle/20260401/120000_60/flat.png")).unwrap(),
        deflated_png
    );
    assert_eq!(
        fs::read(target_dir.join("chronicle/20260401/120000_60/note.jsonl")).unwrap(),
        note
    );
}

/// The owner said "Austin" is the city. An archive's Austin nobody can tell
/// apart is set aside, and the answer stays as it was.
#[test]
fn an_archive_never_replaces_the_answer_about_a_place() {
    for answered in [false, true] {
        let tree = TempTree::new();
        let (source, target) = (tree.path.join("source"), tree.path.join("target"));
        for (root, id, name, kind) in [
            (&target, "austin_texas", "Austin Texas", "Place"),
            (&target, "austin_rivera", "Austin Rivera", "Person"),
            (&target, "austin_reed", "Austin Reed", "Person"),
            (&source, "austin", "Austin", "Person"),
        ] {
            let identity = json!({"id": id, "name": name, "type": kind});
            save_entity_identity(root, id, &identity, None).unwrap();
        }
        let questions = target.join("entities/ambiguities.jsonl");
        if answered {
            let scope = json!({"kind": "journal"});
            solstone_core_entity::record_ambiguity_observation(
                &target,
                &solstone_core_entity::AmbiguityObservation {
                    scope: scope.clone(),
                    query: "Austin".into(),
                    normalized_query: "austin".into(),
                    observed_tier: 6,
                    ranked_candidates: vec![
                        json!({"id":"austin_texas","name":"Austin Texas","tier":6,"score":90.0}),
                    ],
                    origin: json!({"lane": "speaker"}),
                },
            )
            .unwrap();
            solstone_core_entity::record_ambiguity_choice(
                &target,
                &solstone_core_entity::AmbiguityChoiceRequest {
                    scope,
                    query: "Austin".into(),
                    entity_id: "austin_texas".into(),
                    origin: None,
                },
                &[solstone_core_entity::AmbiguityChoiceEntity {
                    id: "austin_texas".into(),
                    blocked: false,
                }],
            )
            .unwrap();
        }
        let before = fs::read(&questions).ok();
        let archive = archive_from(&source, &tree.path);
        let result = merge_journal_archive(&archive, &target, &options(&tree), None).unwrap();
        assert_eq!(
            result.entity_dispositions[0].disposition,
            EntityDispositionKind::StagedAmbiguous
        );
        assert_eq!(fs::read(&questions).ok() == before, answered);
        assert!(questions.exists());
    }
}

struct Journals {
    tree: TempTree,
    source: PathBuf,
    target: PathBuf,
}

impl Journals {
    fn new() -> Self {
        let tree = TempTree::new();
        let (source, target) = (tree.path.join("source"), tree.path.join("target"));
        save_facet_entity_link(&target, "work", "existing", "existing", &Map::new()).unwrap();
        Self {
            tree,
            source,
            target,
        }
    }

    fn save(&self, root: &Path, id: &str, name: &str, kind: Option<&str>) {
        let mut identity = json!({"id": id, "name": name});
        if let Some(kind) = kind {
            identity["type"] = json!(kind);
        }
        save_entity_identity(root, id, &identity, None).unwrap();
    }

    fn here(&self, id: &str, name: &str, kind: &str) {
        self.save(&self.target, id, name, Some(kind));
    }

    fn archived(&self, id: &str, name: &str, kind: &str) {
        self.save(&self.source, id, name, Some(kind));
    }

    fn import(
        &self,
    ) -> Result<solstone_core_import_sources::archive::ArchiveMergeResult, ImportSourcesError> {
        let archive = archive_from(&self.source, &self.tree.path);
        merge_journal_archive(&archive, &self.target, &options(&self.tree), None)
    }

    /// What became of each archive entity: how, and where its links go.
    fn outcomes(&self) -> Vec<(EntityDispositionKind, Option<String>)> {
        let found = self.import().unwrap().entity_dispositions;
        found
            .into_iter()
            .map(|entity| (entity.disposition, entity.target_id))
            .collect()
    }

    fn ids(&self) -> Vec<String> {
        let mut ids: Vec<_> = load_all_journal_entities(&self.target)
            .unwrap()
            .into_iter()
            .map(|entity| entity.id)
            .collect();
        ids.sort();
        ids
    }

    fn entity(&self, id: &str) -> Value {
        let file = self.target.join(format!("entities/{id}/entity.json"));
        serde_json::from_slice(&fs::read(file).unwrap()).unwrap()
    }
}

/// The owner said these two aren't the same, so no name match joins them,
/// wherever that was said and even when a saved answer picks that one.
#[test]
fn an_archive_entity_never_joins_one_it_is_kept_separate_from() {
    use solstone_core_entity::test_refusals::{REFUSAL_STORES, keep_separate_in};
    for store in REFUSAL_STORES {
        for answered in [false, true] {
            let journals = Journals::new();
            journals.here("sam_vega", "Sam Vega", "Person");
            journals.archived("sam_other", "Sam Vega", "Person");
            if answered {
                answer(&journals.target, "Sam Vega", "sam_vega");
            }
            keep_separate_in(&journals.target, store, "sam_vega", "sam_other");
            assert_eq!(
                journals.outcomes(),
                [(EntityDispositionKind::Created, None)],
                "{store} {answered}"
            );
            assert_eq!(journals.ids(), ["sam_other", "sam_vega"]);
        }

        // Someone else of that name still can be the one.
        let journals = Journals::new();
        journals.here("sam_vega", "Sam Vega", "Person");
        journals.here("sam_two", "Sam Vega", "Person");
        journals.archived("sam_other", "Sam Vega", "Person");
        keep_separate_in(&journals.target, store, "sam_vega", "sam_other");
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::Skipped, Some("sam_two".to_owned()))],
            "{store}"
        );
    }
}

fn answer(root: &Path, name: &str, id: &str) {
    let scope = json!({"kind": "journal"});
    solstone_core_entity::record_ambiguity_observation(
        root,
        &solstone_core_entity::AmbiguityObservation {
            scope: scope.clone(),
            query: name.into(),
            normalized_query: name.to_lowercase(),
            observed_tier: 6,
            ranked_candidates: vec![json!({"id": id, "name": name, "tier": 6, "score": 90.0})],
            origin: json!({"lane": "test"}),
        },
    )
    .unwrap();
    solstone_core_entity::record_ambiguity_choice(
        root,
        &solstone_core_entity::AmbiguityChoiceRequest {
            scope,
            query: name.into(),
            entity_id: id.into(),
            origin: None,
        },
        &[solstone_core_entity::AmbiguityChoiceEntity {
            id: id.into(),
            blocked: false,
        }],
    )
    .unwrap();
}

/// Its own id leads to someone else here now and its name to somebody it's
/// kept separate from: it waits for the owner, and the rest comes in.
#[test]
fn an_archive_entity_with_nowhere_to_go_is_set_aside_alone() {
    let journals = Journals::new();
    journals.here("sam_vega", "Sam Vega", "Person");
    journals.here("grace", "Grace Lind", "Person");
    fs::write(
        journals.target.join("entities/retired.json"),
        br#"{"ids":{"sam_old":{"state":"merged","dir":"sam_old","successor":"grace"}}}"#,
    )
    .unwrap();
    solstone_core_entity::test_refusals::keep_separate_in(
        &journals.target,
        "duplicate",
        "sam_vega",
        "grace",
    );
    journals.archived("sam_old", "Sam Vega", "Person");
    journals.archived("zora", "Zora Quill", "Person");
    assert_eq!(
        journals.outcomes(),
        [
            (EntityDispositionKind::StagedIdCollision, None),
            (EntityDispositionKind::Created, None),
        ]
    );
    assert_eq!(journals.ids(), ["grace", "sam_vega", "zora"]);
}

#[test]
fn an_import_stops_when_what_is_kept_separate_cannot_be_read() {
    use solstone_core_entity::test_refusals::{REFUSAL_STORES, damage_refusals};
    for store in REFUSAL_STORES {
        let journals = Journals::new();
        journals.here("sam_vega", "Sam Vega", "Person");
        journals.archived("zora", "Zora Quill", "Person");
        damage_refusals(&journals.target, store);
        let error = journals.import().unwrap_err();
        assert!(
            matches!(error, ImportSourcesError::EntityMerge { .. }),
            "{store}: {error}"
        );
        assert_eq!(journals.ids(), ["sam_vega"], "{store}");
    }
}

/// A person and a tool, company or project of one name are two entities. The
/// newcomer gets an id nothing else here or in the archive has, and its links
/// and notes go with it. Importing the same archive again changes nothing.
#[test]
fn a_person_and_a_thing_of_one_name_stay_two_entities() {
    for thing in ["Tool", "Company", "Organization", "Project"] {
        for (held, arriving) in [(thing, "Person"), ("Person", thing)] {
            let case = format!("{arriving} into {held}");
            let journals = Journals::new();
            journals.here("atlas", "Atlas", held);
            linked_with_note(&journals.target, "work", "atlas", "atlas");
            journals.archived("atlas", "Atlas", arriving);
            journals.archived("atlas_2", "Boreal Finch", "Person");
            for facet in ["work", "fresh"] {
                linked_with_note(&journals.source, facet, "atlas", "atlas");
            }
            save_facet_entity_link(&journals.target, "work", "atlas_3", "atlas_3", &Map::new())
                .unwrap();
            let before = journals.entity("atlas");
            assert_eq!(
                journals.outcomes(),
                [
                    (EntityDispositionKind::Created, Some("atlas_4".to_owned())),
                    (EntityDispositionKind::Created, None),
                ],
                "{case}"
            );
            for again in [false, true] {
                if again {
                    journals.import().unwrap();
                }
                assert_eq!(journals.ids(), ["atlas", "atlas_2", "atlas_4"], "{case}");
                assert_eq!(journals.entity("atlas"), before, "{case}");
                let created = journals.entity("atlas_4");
                assert_eq!(created["id"], "atlas_4", "{case}");
                assert_eq!(created["type"], arriving, "{case}");
                for facet in ["work", "fresh"] {
                    let notes = notes_at(&journals.target, facet, "atlas_4");
                    assert_eq!(notes.len(), 1, "{case} {facet}");
                }
                assert_eq!(notes_at(&journals.target, "work", "atlas").len(), 1);
                assert!(!journals.target.join("facets/fresh/entities/atlas").exists());
            }
        }
    }
}

/// Someone here has another name since: what the archive says of them still
/// goes to their id, also when a company has the name they had.
#[test]
fn someone_renamed_since_keeps_their_id_beside_a_company_of_their_old_name() {
    for company in [false, true] {
        let journals = Journals::new();
        journals.here("jane_doe", "Mom", "Person");
        if company {
            journals.here("jane_studio", "Jane Doe", "Company");
        }
        let before = journals.ids();
        journals.archived("jane_doe", "Jane Doe", "Person");
        linked_with_note(&journals.source, "work", "jane_doe", "jane_doe");
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::StagedIdCollision, None)],
            "{company}"
        );
        assert_eq!(journals.ids(), before, "{company}");
        assert_eq!(journals.entity("jane_doe")["name"], "Mom");
        assert_eq!(notes_at(&journals.target, "work", "jane_doe").len(), 1);
    }
}

/// Importing again finds the entity an earlier import made beside one of another
/// kind, whatever the owner has done with it since.
#[test]
fn an_entity_made_beside_another_kind_is_known_when_it_is_imported_again() {
    let made = || {
        let journals = Journals::new();
        journals.here("jane_doe", "JD Planner", "Tool");
        journals.archived("jane_doe", "Jane Doe", "Person");
        for facet in ["work", "fresh"] {
            linked_with_note(&journals.source, facet, "jane_doe", "jane_doe");
        }
        let created = Some("jane_doe_2".to_owned());
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::Created, created)]
        );
        journals
    };
    let notes = |journals: &Journals| {
        ["work", "fresh"].map(|facet| notes_at(&journals.target, facet, "jane_doe_2").len())
    };

    let journals = made();
    journals.here("jane_doe_2", "Mom", "Person");
    assert_eq!(
        journals.outcomes(),
        [(
            EntityDispositionKind::Skipped,
            Some("jane_doe_2".to_owned())
        )]
    );
    assert_eq!(journals.ids(), ["jane_doe", "jane_doe_2"]);
    assert_eq!(journals.entity("jane_doe_2")["name"], "Mom");
    assert_eq!(notes(&journals), [1, 1]);

    let journals = made();
    fs::remove_dir_all(journals.target.join("entities/jane_doe_2")).unwrap();
    for facet in ["work", "fresh"] {
        let link = format!("facets/{facet}/entities/jane_doe_2");
        fs::remove_dir_all(journals.target.join(link)).unwrap();
    }
    tombstone(&journals.target, "jane_doe_2");
    let again = journals.import().unwrap();
    assert_eq!(
        again.entity_dispositions[0].disposition,
        EntityDispositionKind::StagedDeletedHere
    );
    assert_eq!(again.merge_summary.entity_links_skipped, 2);
    assert_eq!(journals.ids(), ["jane_doe"]);
    for id in ["jane_doe", "jane_doe_2", "jane_doe_3"] {
        let link = format!("facets/work/entities/{id}");
        assert!(!journals.target.join(link).exists(), "{id}");
    }
}

/// A newcomer without a name couldn't be found again, so it is held.
#[test]
fn an_entity_without_a_name_is_held_beside_one_of_another_kind() {
    let journals = Journals::new();
    journals.here("atlas", "Atlas", "Tool");
    journals.archived("atlas", "", "Person");
    for _ in 0..2 {
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::StagedIdCollision, None)]
        );
        assert_eq!(journals.ids(), ["atlas"]);
    }
}

/// The folder of that name can hold an entity whose id is another.
#[test]
fn a_folder_that_holds_another_kind_doesnt_keep_a_newcomer_out() {
    let journals = Journals::new();
    let here = json!({"id": "atlas_app", "name": "Atlas", "type": "Tool"});
    fs::create_dir_all(journals.target.join("entities/atlas")).unwrap();
    fs::write(
        journals.target.join("entities/atlas/entity.json"),
        here.to_string(),
    )
    .unwrap();
    journals.archived("atlas", "Atlas", "Person");
    linked_with_note(&journals.source, "work", "atlas", "atlas");
    for _ in 0..2 {
        journals.import().unwrap();
        assert_eq!(journals.ids(), ["atlas_2", "atlas_app"]);
        assert_eq!(journals.entity("atlas"), here);
        assert_eq!(notes_at(&journals.target, "work", "atlas_2").len(), 1);
        assert!(!journals.target.join("facets/work/entities/atlas").exists());
    }
}

/// An id of its own is kept, and a type nobody wrote down sets nobody apart.
#[test]
fn an_unwritten_type_still_matches_and_a_free_id_is_kept() {
    let journals = Journals::new();
    journals.here("atlas_tool", "Atlas", "Tool");
    journals.archived("atlas", "Atlas", "Person");
    assert_eq!(
        journals.outcomes(),
        [(EntityDispositionKind::Created, None)]
    );
    assert_eq!(journals.ids(), ["atlas", "atlas_tool"]);

    for (held, arriving) in [(Some("Tool"), None), (None, Some("Tool"))] {
        let journals = Journals::new();
        journals.save(&journals.target, "atlas", "Atlas", held);
        journals.save(&journals.source, "atlas", "Atlas", arriving);
        assert!(journals.import().is_ok());
        assert_eq!(journals.ids(), ["atlas"], "{arriving:?} into {held:?}");
    }
}

/// The owner changed what it is after the archive was made: still the same
/// entity, and it stays what they made it.
#[test]
fn an_archive_from_before_a_type_was_corrected_matches_the_same_entity() {
    for (first, archived, now) in [
        ("Person", "Person", "Tool"),
        ("Organization", "Company", "Person"),
    ] {
        let journals = Journals::new();
        journals.here("atlas", "Atlas", first);
        journals.here("atlas", "Atlas", now);
        journals.archived("atlas", "Atlas", archived);
        linked_with_note(&journals.source, "work", "atlas", "atlas");
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::Skipped, Some("atlas".to_owned()))],
            "{first} then {now}"
        );
        assert_eq!(journals.ids(), ["atlas"]);
        assert_eq!(journals.entity("atlas")["type"], now);
        assert_eq!(notes_at(&journals.target, "work", "atlas").len(), 1);
    }

    // Whether it ever was can't be told, so nothing is imported.
    let journals = Journals::new();
    journals.here("atlas", "Atlas", "Tool");
    let events = journals.target.join("entities/atlas/history/events");
    fs::create_dir_all(&events).unwrap();
    fs::write(events.join("00000000000000000009-vh_x.json"), "{broken").unwrap();
    journals.archived("atlas", "Atlas", "Person");
    assert!(journals.import().is_err());
    assert_eq!(journals.ids(), ["atlas"]);
}

/// The notes left out while the owner hadn't said who it was are added by
/// bringing the archive in again once they have.
#[test]
fn links_that_waited_are_added_by_importing_again_after_the_answer() {
    let journals = Journals::new();
    journals.here("jose_garcia", "José García", "Person");
    journals.archived("jose_garcia", "Jose Garcia", "Person");
    linked_with_note(&journals.source, "work", "jose_garcia", "jose_garcia");
    let first = journals.import().unwrap();
    assert_eq!(first.merge_summary.entity_links_skipped, 1);
    answer(&journals.target, "Jose Garcia", "jose_garcia");
    let asked = solstone_core_entity::read_ambiguities(
        &journals.target,
        solstone_core_journal_io::MalformedPolicy::Raise,
    )
    .unwrap();
    assert_eq!(
        asked.len(),
        1,
        "the import's own question is what was answered"
    );
    for _ in 0..2 {
        let again = journals.import().unwrap();
        assert_eq!(again.merge_summary.entity_links_skipped, 0);
        assert_eq!(notes_at(&journals.target, "work", "jose_garcia").len(), 1);
    }
}

/// "Jose Garcia" may be José García. Until the owner says so, the question
/// says it's only possible, and links that would land on José wait.
#[test]
fn links_of_someone_who_may_be_a_person_here_wait_for_the_answer() {
    for (id, skipped) in [("jose_garcia", 2), ("jose_g", 0)] {
        let journals = Journals::new();
        journals.here("jose_garcia", "José García", "Person");
        journals.archived(id, "Jose Garcia", "Person");
        for facet in ["work", "fresh"] {
            linked_with_note(&journals.source, facet, id, id);
        }
        let result = journals.import().unwrap();
        assert_eq!(
            result.entity_dispositions[0].disposition,
            EntityDispositionKind::StagedAmbiguous,
            "{id}"
        );
        assert_eq!(result.merge_summary.entity_links_skipped, skipped, "{id}");
        let asked = solstone_core_entity::read_ambiguities(
            &journals.target,
            solstone_core_journal_io::MalformedPolicy::Raise,
        )
        .unwrap();
        assert_eq!(
            asked[0]["origins"][0]["name_evidence"], "possible_person",
            "{id}"
        );
    }

    // Two people of exactly one name keep their links, which name the right one.
    let journals = Journals::new();
    journals.here("sam_one", "Sam Same", "Person");
    journals.here("sam_two", "Sam Same", "Person");
    journals.archived("sam_one", "Sam Same", "Person");
    linked_with_note(&journals.source, "work", "sam_one", "sam_one");
    let result = journals.import().unwrap();
    assert_eq!(result.merge_summary.entity_links_skipped, 0);
    assert_eq!(notes_at(&journals.target, "work", "sam_one").len(), 1);
}

/// The owner answers "no" to every question the journal is asking.
fn say_no(root: &Path) {
    let asked = solstone_core_entity::read_ambiguities(
        root,
        solstone_core_journal_io::MalformedPolicy::Raise,
    )
    .unwrap();
    for row in asked {
        solstone_core_entity::dismiss_ambiguity(root, row["ambiguity_id"].as_str().unwrap())
            .unwrap();
    }
}

/// Our José García, an archive's "Jose Garcia" under `id` with a note in two
/// facets, and any `others` we hold.
fn near_names(id: &str, others: &[(&str, &str)]) -> Journals {
    let journals = Journals::new();
    journals.here("jose_garcia", "José García", "Person");
    for (id, name) in others {
        journals.here(id, name, "Person");
    }
    journals.archived(id, "Jose Garcia", "Person");
    for facet in ["work", "fresh"] {
        linked_with_note(&journals.source, facet, id, id);
    }
    journals
}

/// The same, once the owner has said they are two people.
fn told_apart(id: &str, others: &[(&str, &str)]) -> Journals {
    let journals = near_names(id, others);
    // Until the owner answers, every import waits.
    for _ in 0..2 {
        assert_eq!(
            journals.outcomes(),
            [(EntityDispositionKind::StagedAmbiguous, None)],
            "{id}"
        );
    }
    say_no(&journals.target);
    journals
}

fn notes_if_any(journals: &Journals, id: &str) -> usize {
    ["work", "fresh"]
        .iter()
        .map(|facet| {
            let path = format!("facets/{facet}/entities/{id}/observations.jsonl");
            fs::read_to_string(journals.target.join(path)).map_or(0, |notes| notes.lines().count())
        })
        .sum()
}

#[test]
fn someone_the_owner_says_is_another_person_comes_in_on_their_own() {
    // A looser name here as well doesn't hold them for a question nobody can ask.
    let looser: &[(&str, &str)] = &[("jose", "Jose")];
    for others in [&[][..], looser] {
        for (id, came_in_as) in [("jose_garcia", "jose_garcia_2"), ("jose_g", "jose_g")] {
            let case = format!("{id} {others:?}");
            let journals = told_apart(id, others);
            let ours = journals.entity("jose_garcia");
            let moved_to = (id != came_in_as).then(|| came_in_as.to_owned());
            assert_eq!(
                journals.outcomes(),
                [(EntityDispositionKind::Created, moved_to)],
                "{case}"
            );
            for again in [false, true] {
                if again {
                    let result = journals.import().unwrap();
                    assert_eq!(result.merge_summary.entities_created, 0, "{case}");
                    assert_eq!(result.merge_summary.entities_staged, 0, "{case}");
                    assert_eq!(result.merge_summary.entity_links_skipped, 0, "{case}");
                }
                assert_eq!(journals.ids().len(), 2 + others.len(), "{case}");
                assert_eq!(journals.entity("jose_garcia"), ours, "{case}");
                assert_eq!(journals.entity(came_in_as)["name"], "Jose Garcia");
                assert_eq!(notes_if_any(&journals, came_in_as), 2, "{case}");
                assert_eq!(notes_if_any(&journals, "jose_garcia"), 0, "{case}");
                assert_eq!(notes_if_any(&journals, "jose"), 0, "{case}");
            }
        }
    }
}

#[test]
fn a_no_outlasts_a_new_spelling_and_a_new_name() {
    for (id, came_in_as) in [("jose_garcia", "jose_garcia_2"), ("jose_g", "jose_g")] {
        // Ours is spelled like theirs before they've come in, and after.
        for before in [true, false] {
            let case = format!("{id} {before}");
            let journals = told_apart(id, &[]);
            if !before {
                journals.import().unwrap();
            }
            journals.here("jose_garcia", "Jose Garcia", "Person");
            journals.import().unwrap();
            journals.import().unwrap();
            assert_eq!(journals.ids().len(), 2, "{case}");
            assert_eq!(notes_if_any(&journals, came_in_as), 2, "{case}");
            assert_eq!(notes_if_any(&journals, "jose_garcia"), 0, "{case}");
        }

        // Theirs is renamed since.
        let journals = told_apart(id, &[]);
        journals.import().unwrap();
        journals.here(came_in_as, "Pepe", "Person");
        for respelled in [false, true] {
            if respelled {
                journals.here("jose_garcia", "Jose Garcia", "Person");
            }
            assert_eq!(
                journals.outcomes(),
                [(EntityDispositionKind::Skipped, Some(came_in_as.to_owned()))],
                "{id} {respelled}"
            );
            assert_eq!(journals.ids().len(), 2, "{id}");
            assert_eq!(notes_if_any(&journals, came_in_as), 2, "{id}");
            assert_eq!(notes_if_any(&journals, "jose_garcia"), 0, "{id}");
        }
    }
}

#[test]
fn someone_brought_in_after_a_no_is_never_made_again() {
    let made = |id: &str| {
        let journals = told_apart(id, &[]);
        journals.import().unwrap();
        journals
    };
    let merge = |journals: &Journals, from: &str, into: &str, keep_source_as_aka: bool| {
        solstone_core_entity::commit_entity_merge(
            &journals.target,
            from,
            into,
            solstone_core_entity::EntityMergeOptions { keep_source_as_aka },
            &solstone_core_entity::unresolved_encoder(),
        )
        .unwrap();
    };

    // Merged into ours since, whether or not ours kept the name.
    for (id, came_in_as) in [("jose_garcia", "jose_garcia_2"), ("jose_g", "jose_g")] {
        for (keep_name, renamed) in [(false, false), (true, false), (false, true)] {
            let case = format!("{id} {keep_name} {renamed}");
            let journals = made(id);
            if renamed {
                journals.here(came_in_as, "Pepe", "Person");
            }
            merge(&journals, came_in_as, "jose_garcia", keep_name);
            for _ in 0..2 {
                let result = journals.import().unwrap();
                assert_eq!(result.merge_summary.entities_created, 0, "{case}");
                assert_eq!(journals.ids(), ["jose_garcia"], "{case}");
                assert_eq!(notes_if_any(&journals, "jose_garcia"), 2, "{case}");
            }
        }
    }

    // Ours merged into theirs, or theirs into someone else.
    for (id, came_in_as) in [("jose_garcia", "jose_garcia_2"), ("jose_g", "jose_g")] {
        for into_third in [false, true] {
            let case = format!("{id} {into_third}");
            let journals = made(id);
            let survivor = if into_third {
                journals.here("pepe", "Pepe", "Person");
                merge(&journals, came_in_as, "pepe", false);
                "pepe"
            } else {
                merge(&journals, "jose_garcia", came_in_as, false);
                came_in_as
            };
            let ids = journals.ids();
            for _ in 0..2 {
                let result = journals.import().unwrap();
                assert_eq!(result.merge_summary.entities_created, 0, "{case}");
                assert_eq!(journals.ids(), ids, "{case}");
                assert_eq!(notes_if_any(&journals, survivor), 2, "{case}");
            }
        }
    }

    // Deleted since.
    for (id, came_in_as) in [("jose_garcia", "jose_garcia_2"), ("jose_g", "jose_g")] {
        let journals = made(id);
        fs::remove_dir_all(journals.target.join("entities").join(came_in_as)).unwrap();
        for facet in ["work", "fresh"] {
            let link = format!("facets/{facet}/entities/{came_in_as}");
            fs::remove_dir_all(journals.target.join(link)).unwrap();
        }
        tombstone(&journals.target, came_in_as);
        let again = journals.import().unwrap();
        assert_eq!(
            again.entity_dispositions[0].disposition,
            EntityDispositionKind::StagedDeletedHere,
            "{id}"
        );
        assert_eq!(again.merge_summary.entity_links_skipped, 2, "{id}");
        assert_eq!(journals.ids(), ["jose_garcia"], "{id}");
    }

    // Matched to someone added by hand, under an id the archive never had, who
    // is deleted since: their links are left out, not filed under the archive's.
    let journals = told_apart("jose_g", &[]);
    journals.here("pepe", "Jose Garcia", "Person");
    journals.import().unwrap();
    fs::remove_dir_all(journals.target.join("entities/pepe")).unwrap();
    for facet in ["work", "fresh"] {
        fs::remove_dir_all(
            journals
                .target
                .join(format!("facets/{facet}/entities/pepe")),
        )
        .unwrap();
    }
    tombstone(&journals.target, "pepe");
    let again = journals.import().unwrap();
    assert_eq!(
        again.entity_dispositions[0].disposition,
        EntityDispositionKind::StagedDeletedHere
    );
    assert_eq!(again.merge_summary.entity_links_skipped, 2);

    // Ours merged away before they ever came in: that one waits, and the rest
    // of the import goes ahead.
    let journals = told_apart("jose_garcia", &[("pepe", "Pepe")]);
    merge(&journals, "jose_garcia", "pepe", false);
    assert_eq!(
        journals.outcomes(),
        [(EntityDispositionKind::StagedIdCollision, None)]
    );

    // A thing of that name from another archive isn't the person who came in.
    let journals = made("jose_garcia");
    let person = journals.entity("jose_garcia_2");
    journals.archived("jose_garcia", "Jose Garcia", "Tool");
    assert_eq!(
        journals.outcomes(),
        [(
            EntityDispositionKind::Created,
            Some("jose_garcia_3".to_owned())
        )]
    );
    assert_eq!(journals.entity("jose_garcia_2"), person);

    // A second folder of that id in the archive doesn't come in beside them.
    let journals = told_apart("jose_garcia", &[]);
    let folder = journals.source.join("entities/jose_old");
    fs::create_dir_all(&folder).unwrap();
    let second = json!({"id": "jose_garcia", "name": "Jose Garcia", "type": "Person"});
    fs::write(folder.join("entity.json"), second.to_string()).unwrap();
    let both = journals.import().unwrap();
    assert_eq!(both.entity_dispositions.len(), 2);
    assert_eq!(both.merge_summary.entities_created, 1);
    assert_eq!(journals.ids(), ["jose_garcia", "jose_garcia_2"]);

    // A record that can't be read waits rather than making them twice.
    let journals = made("jose_garcia");
    fs::write(
        journals.target.join("entities/jose_garcia_2/entity.json"),
        "{",
    )
    .unwrap();
    let again = journals.import().unwrap();
    assert_eq!(again.merge_summary.entities_created, 0);
    assert_eq!(again.merge_summary.entity_links_skipped, 2);
    assert!(!journals.target.join("entities/jose_garcia_3").exists());
    assert_eq!(notes_if_any(&journals, "jose_garcia"), 0);
}

/// A "no" speaks only of the people it was asked about, under that name.
#[test]
fn a_no_says_nothing_about_anyone_else() {
    // Somebody never asked about has the archive's id: its links still wait.
    let journals = Journals::new();
    journals.here("jose_garcia", "Mom", "Person");
    journals.here("pepe", "José García", "Person");
    journals.archived("jose_garcia", "Jose Garcia", "Person");
    for facet in ["work", "fresh"] {
        linked_with_note(&journals.source, facet, "jose_garcia", "jose_garcia");
    }
    assert_eq!(
        journals
            .import()
            .unwrap()
            .merge_summary
            .entity_links_skipped,
        2
    );
    say_no(&journals.target);
    for _ in 0..2 {
        let result = journals.import().unwrap();
        assert_eq!(result.merge_summary.entities_staged, 1);
        assert_eq!(result.merge_summary.entity_links_skipped, 2);
        assert_eq!(journals.ids(), ["jose_garcia", "pepe"]);
        assert_eq!(notes_if_any(&journals, "jose_garcia"), 0);
    }

    // A "no" under another name leaves this question open.
    let journals = near_names("jose_garcia", &[]);
    let row = solstone_core_entity::record_ambiguity_observation(
        &journals.target,
        &solstone_core_entity::AmbiguityObservation {
            scope: json!({"kind": "journal"}),
            query: "J. Garcia".into(),
            normalized_query: "j. garcia".into(),
            observed_tier: 6,
            ranked_candidates: vec![
                json!({"id": "jose_garcia", "name": "José García", "tier": 6, "score": 90.0}),
            ],
            origin: json!({"lane": "test"}),
        },
    )
    .unwrap();
    solstone_core_entity::dismiss_ambiguity(
        &journals.target,
        row["ambiguity_id"].as_str().unwrap(),
    )
    .unwrap();
    assert_eq!(
        journals.outcomes(),
        [(EntityDispositionKind::StagedAmbiguous, None)]
    );
}

/// What the import wrote down about whom it brought in is what later imports
/// go by.
#[test]
fn an_import_after_a_no_remembers_who_they_became() {
    let made = || {
        let journals = told_apart("jose_garcia", &[]);
        journals.import().unwrap();
        journals
    };
    let found = |journals: &Journals, as_id: &str| {
        let result = journals.import().unwrap();
        assert_eq!(result.merge_summary.entities_created, 0, "{as_id}");
        assert_eq!(notes_if_any(journals, as_id), 2);
        assert_eq!(notes_if_any(journals, "jose_garcia"), 0);
    };

    // The owner keeps the two apart: that's about the pair, not the copy.
    use solstone_core_entity::test_refusals::{REFUSAL_STORES, keep_separate_in};
    for store in REFUSAL_STORES {
        let journals = made();
        keep_separate_in(&journals.target, store, "jose_garcia", "jose_garcia_2");
        journals.here("jose_garcia_2", "Pepe", "Person");
        found(&journals, "jose_garcia_2");
    }

    // The archive renames them: their notes still don't go to ours.
    let journals = made();
    journals.archived("jose_garcia", "Pepe Botella", "Person");
    let renamed = journals.import().unwrap();
    assert_eq!(renamed.merge_summary.entity_links_skipped, 2);
    assert_eq!(notes_if_any(&journals, "jose_garcia"), 0);

    // Someone added here by hand under the archive's spelling is them, and
    // still is once renamed.
    let journals = told_apart("jose_garcia", &[]);
    journals.here("pepe", "Jose Garcia", "Person");
    found(&journals, "pepe");
    journals.here("pepe", "Pepe", "Person");
    found(&journals, "pepe");
    assert_eq!(journals.ids(), ["jose_garcia", "pepe"]);

    // An import cut off before it wrote that down writes it the next time.
    let journals = made();
    let rows = journals.target.join("entities/ambiguities.jsonl");
    let mut row: Value = serde_json::from_str(fs::read_to_string(&rows).unwrap().trim()).unwrap();
    assert!(row.as_object_mut().unwrap().remove("brought_in").is_some());
    fs::write(&rows, format!("{row}\n")).unwrap();
    found(&journals, "jose_garcia_2");
    journals.here("jose_garcia_2", "Pepe", "Person");
    found(&journals, "jose_garcia_2");
}

/// A company has the archive's id, and the one the owner said "no" about was
/// once saved under the archive's spelling.
#[test]
fn the_one_the_owner_said_no_about_is_never_an_earlier_copy() {
    let journals = Journals::new();
    journals.here("jose_garcia", "Acme", "Company");
    journals.here("jose_garcia_2", "Jose Garcia", "Person");
    journals.here("jose_garcia_2", "José García", "Person");
    journals.archived("jose_garcia", "Jose Garcia", "Person");
    for facet in ["work", "fresh"] {
        linked_with_note(&journals.source, facet, "jose_garcia", "jose_garcia");
    }
    assert_eq!(
        journals.outcomes(),
        [(EntityDispositionKind::StagedAmbiguous, None)]
    );
    say_no(&journals.target);
    assert_eq!(
        journals.outcomes(),
        [(
            EntityDispositionKind::Created,
            Some("jose_garcia_3".to_owned())
        )]
    );
    assert_eq!(notes_if_any(&journals, "jose_garcia_3"), 2);
    assert_eq!(notes_if_any(&journals, "jose_garcia_2"), 0);
}

/// While the journal is asking, the archive's notes go under nobody, however
/// loose the match.
#[test]
fn notes_wait_for_every_question_the_journal_asks() {
    let journals = Journals::new();
    journals.here("sam", "Jon Smithson", "Person");
    journals.archived("sam", "John Smithson", "Person");
    for facet in ["work", "fresh"] {
        linked_with_note(&journals.source, facet, "sam", "sam");
    }
    let asked = journals.import().unwrap();
    assert_eq!(
        asked.entity_dispositions[0].disposition,
        EntityDispositionKind::StagedAmbiguous
    );
    assert_eq!(asked.merge_summary.entity_links_skipped, 2);
    assert_eq!(notes_if_any(&journals, "sam"), 0);
    say_no(&journals.target);
    assert_eq!(
        journals.outcomes(),
        [(EntityDispositionKind::Created, Some("sam_2".to_owned()))]
    );
    assert_eq!(notes_if_any(&journals, "sam_2"), 2);
    assert_eq!(notes_if_any(&journals, "sam"), 0);
}
