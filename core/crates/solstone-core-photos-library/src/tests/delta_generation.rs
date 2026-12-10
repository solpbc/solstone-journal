// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A row-changing `scan/changes` delta commits the device's inventory as a whole new
//! generation, so an interrupted write never leaves a partial inventory, and a removal
//! only marks an asset gone when the device actually stopped holding it.

use std::path::PathBuf;

use super::*;
use crate::holding::{
    FAIL_GENERATION_AFTER_BATCHES, WantedAssetStatus, device_scan_dir, load_decisions,
    load_wanted_state, rebuild_from_plain_json, remove_unpaired_holding_device,
};
use crate::types::SelectionSummary;
use solstone_core_format::content::LIBRARY_PHOTO_RAW;

const CID: &str = "sha256:generation-phone";

fn scanned_journal(n: usize) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    scan_start(
        journal,
        CID,
        "Phone",
        "iphone",
        "authorized",
        n,
        std_catalog(),
    )
    .unwrap();
    let rows: Vec<ScanAssetRow> = (0..n)
        .map(|i| {
            let mut row = make_row(
                &format!("a-{i:05}"),
                &distinct_day(i),
                &[SMART_CAPTURED_BY_ME],
            );
            row.cloud_id = Some(format!("cloud-{i:05}"));
            row
        })
        .collect();
    for (idx, chunk) in rows.chunks(1_000).enumerate() {
        scan_batch(journal, CID, idx as u32, chunk.to_vec(), Some(n)).unwrap();
    }
    scan_finish(journal, CID, Some(n), None, Some("authorized"), Some(0)).unwrap();
    choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();
    dir
}

/// A distinct capture day per row, so selection keeps every one of a small set.
fn distinct_day(i: usize) -> String {
    format!(
        "20{:02}-{:02}-{:02}T12:00:00Z",
        10 + i / 336,
        1 + (i / 28) % 12,
        1 + i % 28
    )
}

fn committed_row_ids(journal: &Path) -> Vec<String> {
    let dir = device_scan_dir(journal, CID);
    let mut ids = Vec::new();
    for entry in fs::read_dir(&dir).unwrap().filter_map(Result::ok) {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !(name.starts_with("batch-") && name.ends_with(".json")) {
            continue;
        }
        let batch: serde_json::Value =
            serde_json::from_slice(&fs::read(entry.path()).unwrap()).unwrap();
        for row in batch["rows"].as_array().unwrap() {
            ids.push(row["id"].as_str().unwrap().to_owned());
        }
    }
    ids.sort();
    ids
}

fn committed_items_total(journal: &Path) -> u64 {
    let meta: serde_json::Value =
        serde_json::from_slice(&fs::read(device_scan_dir(journal, CID).join("meta.json")).unwrap())
            .unwrap();
    meta["items_total"].as_u64().unwrap()
}

fn sibling(journal: &Path, suffix: &str) -> PathBuf {
    let committed = device_scan_dir(journal, CID);
    committed.with_file_name(format!(
        "{}{suffix}",
        committed.file_name().unwrap().to_string_lossy()
    ))
}

fn new_row(id: &str) -> ScanAssetRow {
    let mut row = make_row(id, "2026-12-09T12:00:00Z", &[SMART_CAPTURED_BY_ME]);
    row.cloud_id = Some(format!("cloud-{id}"));
    row
}

fn add(
    journal: &Path,
    rows: Vec<ScanAssetRow>,
    removed: Vec<String>,
) -> Result<SelectionSummary, String> {
    scan_changes(
        journal,
        CID,
        rows,
        removed,
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    )
}

#[test]
fn an_interrupted_delta_leaves_the_whole_inventory_and_its_retry_commits() {
    let dir = scanned_journal(2_500);
    let journal = dir.path();
    assert_eq!(committed_row_ids(journal).len(), 2_500);

    FAIL_GENERATION_AFTER_BATCHES.with(|f| f.set(Some(1)));
    let interrupted = add(journal, vec![new_row("fresh")], Vec::new());
    FAIL_GENERATION_AFTER_BATCHES.with(|f| f.set(None));
    assert!(interrupted.is_err(), "the injected failure must surface");
    assert_eq!(
        committed_row_ids(journal).len(),
        2_500,
        "no committed row may be lost"
    );
    assert_eq!(committed_items_total(journal), 2_500);

    // The phone never got a reply, so it sends the same delta again.
    add(journal, vec![new_row("fresh")], Vec::new()).expect("the retry must not ask for a rescan");
    let ids = committed_row_ids(journal);
    assert_eq!(ids.len(), 2_501);
    assert!(ids.contains(&"fresh".to_owned()));
    assert_eq!(committed_items_total(journal), 2_501);
    assert!(!sibling(journal, ".next").exists());
    assert!(!sibling(journal, ".old").exists());
}

#[test]
fn a_swap_cut_off_between_its_renames_is_restored_before_the_next_delta() {
    let dir = scanned_journal(3);
    let journal = dir.path();
    let committed = device_scan_dir(journal, CID);
    fs::rename(&committed, sibling(journal, ".old")).unwrap();

    add(journal, vec![new_row("after-crash")], Vec::new()).expect("must not answer scan restart");
    let ids = committed_row_ids(journal);
    assert_eq!(ids.len(), 4);
    assert!(!sibling(journal, ".old").exists());
}

#[test]
fn an_unfinished_generation_is_never_read_promoted_or_removed_by_readers() {
    let dir = scanned_journal(3);
    let journal = dir.path();
    let committed = device_scan_dir(journal, CID);
    let next = sibling(journal, ".next");
    fs::create_dir_all(&next).unwrap();
    for name in ["meta.json", "smart_albums.json"] {
        fs::copy(committed.join(name), next.join(name)).unwrap();
    }
    let stray = serde_json::json!({
        "batch_index": 0,
        "rows": [new_row("only-in-next")],
    });
    fs::write(
        next.join("batch-000000.json"),
        serde_json::to_vec(&stray).unwrap(),
    )
    .unwrap();
    let snapshot = |dir: &Path| -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<(String, Vec<u8>)> = fs::read_dir(dir)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    fs::read(e.path()).unwrap(),
                )
            })
            .collect();
        files.sort();
        files
    };
    let next_before = snapshot(&next);

    // A crash mid-swap with the committed dir moved aside, then a selection rebuild.
    fs::rename(&committed, sibling(journal, ".old")).unwrap();
    rebuild_from_plain_json(journal).unwrap();

    assert!(
        committed.is_dir(),
        "the backup is restored as the committed inventory"
    );
    assert_eq!(committed_row_ids(journal).len(), 3);
    let decisions = load_decisions(journal).unwrap();
    assert_eq!(
        decisions.len(),
        3,
        "rows of an unfinished generation are never read"
    );
    assert!(decisions.iter().all(|d| d.id != "only-in-next"));
    assert_eq!(
        snapshot(&next),
        next_before,
        "readers leave an unfinished generation alone"
    );
}

#[test]
fn removing_and_re_adding_an_asset_in_one_request_keeps_its_copy() {
    let dir = scanned_journal(2);
    let journal = dir.path();
    let CopyIngestOutcome::Received { day, segment, .. } = receive_photo_copy(
        journal,
        CID,
        "a-00000",
        Some("cloud-00000"),
        &distinct_jpeg(7),
        None,
    )
    .unwrap() else {
        panic!("expected a received copy");
    };
    let raw = journal
        .join("chronicle")
        .join(day)
        .join(PHOTOS_SOURCE)
        .join(segment)
        .join(LIBRARY_PHOTO_RAW);
    assert!(raw.is_file());

    let mut row = new_row("a-00000");
    row.cloud_id = Some("cloud-00000".to_owned());
    add(journal, vec![row], vec!["a-00000".to_owned()]).unwrap();

    assert!(committed_row_ids(journal).contains(&"a-00000".to_owned()));
    assert!(raw.is_file(), "the pending copy must not be cancelled");
    assert!(!matches!(
        load_wanted_state(journal).unwrap().assets.get("a-00000"),
        Some(WantedAssetStatus::Gone { .. })
    ));
}

#[test]
fn a_replay_after_a_crash_before_the_rebuild_still_marks_the_removal_gone() {
    let dir = scanned_journal(2);
    let journal = dir.path();
    let wanted_path = holding_root(journal).join("wanted/state.json");
    let aliases_path = holding_root(journal).join("selection/aliases.json");
    let wanted_before = fs::read(&wanted_path).ok();
    let aliases_before = fs::read(&aliases_path).unwrap();

    add(journal, Vec::new(), vec!["a-00001".to_owned()]).unwrap();
    assert!(!committed_row_ids(journal).contains(&"a-00001".to_owned()));

    // The inventory swap committed, but the crash came before the rebuild and the
    // wanted-state write: put those back as they were.
    fs::write(&aliases_path, &aliases_before).unwrap();
    match &wanted_before {
        Some(bytes) => fs::write(&wanted_path, bytes).unwrap(),
        None => {
            let _ = fs::remove_file(&wanted_path);
        }
    }
    add(journal, Vec::new(), vec!["a-00001".to_owned()]).unwrap();
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("a-00001"),
        Some(WantedAssetStatus::Gone { .. })
    ));
}

#[test]
fn unpair_removes_an_unfinished_generation() {
    let dir = scanned_journal(2);
    let journal = dir.path();
    let next = sibling(journal, ".next");
    fs::create_dir_all(&next).unwrap();
    fs::write(next.join("meta.json"), b"{}").unwrap();
    remove_unpaired_holding_device(journal, CID).unwrap();
    assert!(!next.exists());
}
