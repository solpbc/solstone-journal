// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use super::*;

#[cfg(target_os = "linux")]
mod passed_over;

fn selected() -> SegmentCatalog {
    let intent = crate::test_restore_intent::fixture(false);
    SegmentCatalog {
        day: intent.locator.target.day,
        stream: intent.locator.target.stream,
        segment: intent.locator.segment,
        active: vec![intent.witness],
        ..SegmentCatalog::default()
    }
}

fn records(segment: &SegmentCatalog) -> Vec<FileRecord> {
    segment
        .active
        .iter()
        .map(|witness| FileRecord {
            detail: 0,
            day: segment.day.clone(),
            stream: segment.stream.clone(),
            segment: segment.segment.clone(),
            witness: witness.clone(),
            disposition: RestoreDisposition::Unattempted,
            reason: Some("restore_held"),
            files: 0,
            bytes: 0,
            passed_over: false,
            stopped: false,
            said: None,
            unsettled: None,
            owner: FileOwner::None,
        })
        .collect()
}

#[test]
fn exact_directory_and_layout_select_each_witness_without_snapshot_union() {
    let temp = tempfile::tempdir().unwrap();
    let mut segment = selected();
    let exact = segment.active[0].segment_dir.clone().unwrap();
    std::fs::create_dir_all(
        temp.path()
            .join("chronicle")
            .join(&segment.day)
            .join(&segment.stream)
            .join(&exact),
    )
    .unwrap();
    let root = Arc::new(JournalRoot::open(temp.path()).unwrap());
    let discovered = discover(&root, &segment.day).unwrap();
    let original = records(&segment).remove(0);
    assert!(destination(&original, &discovered).is_ok());
    segment.active[0].layout = Some(SegmentLayout::Direct);
    assert_eq!(
        destination(&records(&segment)[0], &discovered),
        Err("segment_missing")
    );
    segment.active[0].layout = Some(SegmentLayout::Named);
    segment.active[0].segment_dir = Some(format!("{exact}_other"));
    assert_eq!(
        destination(&records(&segment)[0], &discovered),
        Err("segment_missing")
    );
    segment.active[0].repository_id = None;
    assert_eq!(
        destination(&records(&segment)[0], &[]),
        Err("archive_unbound")
    );
}

#[test]
fn selected_totals_refuse_overflow_before_any_effect() {
    let mut segment = selected();
    segment.active[0].file.bytes = u64::MAX;
    let mut other = segment.active[0].clone();
    other.file.name = "b.flac".into();
    other.file.bytes = 1;
    segment.active.push(other);
    assert_eq!(
        refused_selection("all", None, vec![segment]).unwrap_err(),
        "selection overflow"
    );
}

#[test]
fn unattempted_tail_and_already_present_do_not_earn_bytes() {
    let segment = selected();
    let mut report = refused_selection("all", None, vec![segment.clone()]).unwrap();
    let mut files = records(&segment);
    files[0].disposition = RestoreDisposition::AlreadyPresent;
    summarize(&mut report, &files);
    assert_eq!((report.files_restored, report.bytes_restored), (0, 0));
    assert_eq!(report.status, "refused");
    assert_eq!(report.reason.as_deref(), Some("restore_held"));
}

#[test]
fn what_was_said_names_twenty_files_counts_the_rest_and_stays_short() {
    let mut segment = selected();
    segment.active = vec![segment.active[0].clone(); 23];
    let mut files = records(&segment);
    for file in &mut files {
        file.said = Some("no answer".into());
    }
    let text = what_was_said(&files).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 21);
    assert!(
        lines[..20]
            .iter()
            .all(|line| line.ends_with("a.flac: no answer"))
    );
    assert_eq!(lines[20], "(+3)");
    // As long as what an owner can send, with both ends kept.
    for file in &mut files {
        file.said = Some("no answer".repeat(200));
    }
    let long = what_was_said(&files).unwrap();
    assert!(long.chars().count() <= 4_000);
    assert!(long.starts_with(&lines[0][..40]) && long.ends_with("(+3)"));
}

/// The way the backup tool opens a file: nobody may delete it meanwhile.
pub(crate) fn read_like_a_backup(file: &std::path::Path) -> Vec<u8> {
    let mut open = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        // FILE_SHARE_READ and FILE_SHARE_WRITE.
        open.share_mode(1 | 2);
    }
    let mut bytes = Vec::new();
    let mut file = open.read(true).open(file).unwrap();
    std::io::Read::read_to_end(&mut file, &mut bytes).unwrap();
    bytes
}

/// `back` is what the outcomes published.
pub(crate) fn check_actual_accounting(
    outcomes: Vec<(ArchiveWitness, DetachedTransaction)>,
    carrier: &Arc<RootActivityCarrier>,
    back: &[std::path::PathBuf],
    expected_files: u64,
    expected_bytes: u64,
    held: bool,
    settled_conflict: bool,
) {
    let mut segment = selected();
    let mut second = segment.active[0].clone();
    second.file.name = "b.flac".into();
    segment.active.push(second);
    let mut files = records(&segment);
    let mut stopped = false;
    for (file, (witness, outcome)) in files.iter_mut().zip(outcomes) {
        assert!(!stopped, "a held outcome must stop before the next read");
        file.witness = witness;
        stopped = file.accept(outcome, carrier);
    }
    assert_eq!(stopped, held);
    for file in back {
        read_like_a_backup(file);
    }
    let mut report = refused_selection("all", None, vec![segment]).unwrap();
    if held {
        report.reason_detail = Some("earlier discovery failure".into());
    }
    summarize(&mut report, &files);
    assert_eq!(
        (report.files_restored, report.bytes_restored),
        (expected_files, expected_bytes)
    );
    assert_eq!(
        report.status,
        if held || settled_conflict {
            "degraded"
        } else {
            "ok"
        }
    );
    if settled_conflict {
        assert_eq!(files[0].disposition, RestoreDisposition::Conflict);
        assert_eq!((files[0].files, files[0].bytes), (0, 0));
        assert_eq!(report.reason.as_deref(), Some("restore_conflict"));
        assert_eq!(report.segments_restored, 0);
    }
    if held {
        assert_eq!(files[1].disposition, RestoreDisposition::Unattempted);
        let FileOwner::Transaction(transaction) = &files[0].owner else {
            panic!("actual held transaction required");
        };
        let actual_hold = transaction.facts().hold.unwrap();
        let detail = report.reason_detail.as_deref().unwrap();
        assert!(detail.starts_with("earlier discovery failure"));
        assert!(detail.ends_with(&actual_hold));
    }
}

#[test]
fn legacy_only_refusal_precedes_capacity_and_mixed_legacy_does_not_inflate_stage_requirement() {
    let segment = selected();
    let mut files = records(&segment);
    files[0].witness.repository_id = None;
    files[0].witness.file.bytes = u64::MAX;
    assert_eq!(
        bound_maximum(
            &mut files,
            segment.active[0].repository_id.as_deref().unwrap()
        ),
        None
    );
    assert_eq!(files[0].reason, Some("archive_unbound"));
    files.extend(records(&segment));
    assert_eq!(
        bound_maximum(
            &mut files,
            segment.active[0].repository_id.as_deref().unwrap()
        ),
        Some(3)
    );
    assert_eq!(files[0].disposition, RestoreDisposition::Unattempted);
    assert!(matches!(files[0].owner, FileOwner::None));
}

/// A recording in the trash or erased leaves a tombstone where it was; there is
/// nothing to restore into, and it is left out, not reported.
#[test]
fn a_removed_recording_is_left_out_and_nothing_is_created() {
    let temp = tempfile::tempdir().unwrap();
    let segment = selected();
    let name = segment.active[0].segment_dir.clone().unwrap();
    let place = match segment.active[0].layout.unwrap() {
        SegmentLayout::Direct => temp.path().join("chronicle").join(&segment.day).join(&name),
        SegmentLayout::Named => temp
            .path()
            .join("chronicle")
            .join(&segment.day)
            .join(&segment.stream)
            .join(&name),
    };
    assert!(
        !removed_from_journal(temp.path(), &segment),
        "absent is not removed"
    );
    assert!(!place.exists(), "looking creates nothing");
    std::fs::create_dir_all(&place).unwrap();
    assert!(
        !removed_from_journal(temp.path(), &segment),
        "live is not removed"
    );
    std::fs::write(place.join("tombstone.json"), b"{}").unwrap();
    assert!(removed_from_journal(temp.path(), &segment));
}

/// One media archive holds an erased recording and a kept one: "restore this
/// day" selects only the kept one's media, and nothing of the erased one.
#[test]
fn restore_this_day_takes_only_what_the_owner_kept_out_of_a_shared_archive() {
    use solstone_core_retention::archive_catalog::OffloadFile;
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    let day = "20261101";
    let archive = "9".repeat(64);
    for key in ["090000_300", "091000_300"] {
        std::fs::create_dir_all(
            journal
                .join("chronicle")
                .join(day)
                .join("macbook")
                .join(key),
        )
        .unwrap();
        crate::ledger::v1_sample::append_v1_archive(
            journal,
            day,
            "macbook",
            key,
            &archive,
            &[OffloadFile {
                name: "audio.flac".into(),
                bytes: 10,
                sha256: "a".repeat(64),
            }],
            1,
        )
        .unwrap();
    }
    // The first was erased: only its tombstone stays where it was.
    std::fs::write(
        journal
            .join("chronicle")
            .join(day)
            .join("macbook/090000_300/tombstone.json"),
        b"{}",
    )
    .unwrap();
    let root = Arc::new(solstone_core_journal_io::JournalRoot::open(journal).unwrap());
    let (_, files) = select(&root, "day", Some(day)).unwrap();
    let segments: Vec<&str> = files.iter().map(|file| file.segment.as_str()).collect();
    assert_eq!(segments, ["091000_300"]);
}

/// A restored journal's record can say a file came back that its backup never
/// held. Once a restore lists it again it counts, and is there to bring back.
#[test]
fn what_a_restore_lists_again_counts_and_can_be_brought_back() {
    use solstone_core_journal_io::activity::ActivityLease;
    use solstone_core_retention::brought_back::{CopiedBackup, list_again};

    let (snapshot, sha256) = ("a".repeat(64), "b".repeat(64));
    let file = serde_json::json!({"name": "a.flac", "bytes": 7, "sha256": sha256});
    let mut stored = file.clone();
    stored["witness_id"] = "witness-a".into();
    stored["archive_path"] = "/stage/a.flac".into();
    stored["processing"] = serde_json::json!({"record": null, "has_analysis_row": true});
    let of = |mut line: serde_json::Value| {
        line["day"] = "20260101".into();
        line["stream"] = "camera".into();
        line["segment"] = "010000_001".into();
        format!("{line}\n")
    };
    let newer = [
        of(serde_json::json!({
            "event_kind": "offload_archive_v2", "schema_version": 2, "time": 1,
            "segment_dir": "010000_001", "layout": "named",
            "journal_id": "native-root-v1:unix:0000000000000001:0000000000000063",
            "manifest_id": "manifest-a", "repository_id": "c".repeat(64),
            "snapshot_id": snapshot, "files": [stored],
        })),
        of(serde_json::json!({
            "event_kind": "offload_restore_v2", "schema_version": 2, "time": 2,
            "operation_id": "operation-a",
            "files": [{"witness_id": "witness-a", "name": "a.flac", "disposition": "published"}],
        })),
    ];
    let older = [
        of(serde_json::json!({
            "event_kind": "offload", "time": 1, "snapshot_id": snapshot[..8], "files": [file],
        })),
        of(serde_json::json!({"event_kind": "restore", "time": 2})),
    ];
    for lines in [newer, older] {
        let journal = tempfile::tempdir().unwrap();
        let recording = journal.path().join("chronicle/20260101/camera/010000_001");
        std::fs::create_dir_all(recording).unwrap();
        let record = crate::ledger::ledger_path_for_day(journal.path(), "20260101").unwrap();
        std::fs::create_dir_all(record.parent().unwrap()).unwrap();
        std::fs::write(record, lines.concat()).unwrap();
        let root = Arc::new(JournalRoot::open(journal.path()).unwrap());
        let before = crate::ledger::earlier_offload(journal.path()).unwrap();
        assert_eq!((before.files, before.bytes), (0, 0));
        assert!(select(&root, "all", None).unwrap().1.is_empty());

        let activity = ActivityLease::try_acquire(Arc::clone(&root)).unwrap();
        let backup = CopiedBackup {
            began: 2,
            listed: [snapshot.clone()].into(),
        };
        assert_eq!(list_again(&activity, &backup).unwrap().listed, 1);
        drop(activity);

        let after = crate::ledger::earlier_offload(journal.path()).unwrap();
        assert_eq!((after.files, after.bytes), (1, 7));
        let files = select(&root, "all", None).unwrap().1;
        let [file] = &files[..] else {
            panic!("{}", files.len());
        };
        assert!(snapshot.starts_with(&file.witness.snapshot_id));
        assert_eq!(file.witness.file.sha256, sha256);
        // A restore uploads nothing. An older line can't be told from an exact
        // repeat unless its time moves.
        let moved = i64::from(file.witness.repository_id.is_none());
        assert_eq!(after.time, before.time + moved);
    }
}

#[test]
fn a_stop_does_not_hide_another_storage_in_the_same_segment() {
    for stopped in [0, 1] {
        let mut segment = selected();
        segment.active.push(segment.active[0].clone());
        let mut files = records(&segment);
        files[stopped].stopped = true;
        files[stopped].reason = Some("timeout");
        files[1 - stopped].reason = Some("repository_mismatch");
        let mut report = refused_selection("all", None, vec![segment]).unwrap();
        summarize(&mut report, &files);
        assert_eq!(report.reason.as_deref(), Some("timeout"));
        assert!(report.details[0].skipped_elsewhere);
    }
}
