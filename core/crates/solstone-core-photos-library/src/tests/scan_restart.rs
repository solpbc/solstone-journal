// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! A new Apple library scan starts from an empty list or not at all.

use super::*;
use crate::holding::load_decisions;
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const PHONE: &str = "sha256:phone";
const TABLET: &str = "sha256:tablet";

/// Ids of different lengths fall on different days, so none share a moment.
fn row(id: &str) -> ScanAssetRow {
    let captured_at = format!("2026-11-{:02}T18:00:00Z", id.len());
    make_row(id, &captured_at, &[SMART_CAPTURED_BY_ME])
}

fn start(journal: &Path, device: &str, attempt: &str) -> Result<(), String> {
    scan_start_with_activation(
        journal,
        device,
        "Device",
        "iphone",
        "authorized",
        1,
        std_catalog(),
        true,
        Some(attempt),
    )
}

fn batch(journal: &Path, device: &str, attempt: &str, index: u32, id: &str) -> Result<(), String> {
    scan_batch_for_attempt(journal, device, index, vec![row(id)], None, Some(attempt)).map(drop)
}

fn finish(journal: &Path, device: &str, attempt: &str) -> Result<(), String> {
    scan_finish_for_attempt(journal, device, None, None, None, None, Some(attempt)).map(drop)
}

fn staging(journal: &Path, device: &str) -> PathBuf {
    holding::device_scan_dir(journal, device).with_extension("staging")
}

fn finished_list(journal: &Path, device: &str) -> BTreeMap<PathBuf, Vec<u8>> {
    fs::read_dir(holding::device_scan_dir(journal, device))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .map(|path| (path.clone(), fs::read(path).unwrap()))
        .collect()
}

fn state(journal: &Path) -> serde_json::Value {
    serde_json::from_slice(&fs::read(holding_root(journal).join("state.json")).unwrap()).unwrap()
}

/// A directory whose entries can't be removed until this is dropped.
struct Stuck(PathBuf);

impl Stuck {
    fn new(dir: PathBuf) -> Self {
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o500)).unwrap();
        Self(dir)
    }
}

impl Drop for Stuck {
    fn drop(&mut self) {
        // A failing test may have moved it, and a panic here would abort the rest.
        let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o700));
    }
}

/// Both devices have a finished list, then the phone abandons a two-batch rescan.
fn abandoned_rescan(journal: &Path) {
    write_authorized_clients(journal, &[PHONE, TABLET]);
    for (device, id) in [(TABLET, "tablet-photo"), (PHONE, "phone-photo")] {
        start(journal, device, "finished").unwrap();
        batch(journal, device, "finished", 0, id).unwrap();
        finish(journal, device, "finished").unwrap();
    }
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    start(journal, PHONE, "abandoned").unwrap();
    batch(journal, PHONE, "abandoned", 0, "phone-photo").unwrap();
    batch(journal, PHONE, "abandoned", 1, "old-tail").unwrap();
}

#[test]
fn a_list_that_cannot_be_cleared_never_joins_the_next_scan() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    abandoned_rescan(journal);
    let lists = [PHONE, TABLET].map(|device| finished_list(journal, device));

    let stuck = Stuck::new(staging(journal, PHONE));
    assert_eq!(start(journal, PHONE, "next").unwrap_err(), SCAN_RESTART);

    // Neither attempt can add to or finish what was left behind.
    let after = state(journal);
    assert_eq!(after["scan_active"], false);
    assert!(after["scan_owner"].is_null());
    let refused = || {
        for (attempt, index) in [("abandoned", 2), ("next", 0)] {
            assert_eq!(
                batch(journal, PHONE, attempt, index, "late").unwrap_err(),
                SCAN_RESTART
            );
            assert_eq!(finish(journal, PHONE, attempt).unwrap_err(), SCAN_RESTART);
        }
        assert_eq!(
            [PHONE, TABLET].map(|device| finished_list(journal, device)),
            lists
        );
    };
    refused();

    // Both devices keep working from the last finished lists.
    for (device, id) in [(TABLET, "tablet-photo"), (PHONE, "phone-photo")] {
        let wanted = lease_wanted(journal, device, 5, None).unwrap().wanted;
        assert!(wanted.iter().any(|w| w.asset_id == id), "{device}");
        assert!(matches!(
            receive_photo_copy(
                journal,
                device,
                id,
                None,
                &distinct_jpeg(id.len() as u8),
                None
            )
            .unwrap(),
            CopyIngestOutcome::Received {
                duplicate: false,
                ..
            }
        ));
    }

    // The same holds when a removal stopped part way through.
    drop(stuck);
    fs::remove_file(staging(journal, PHONE).join("batch-000000.json")).unwrap();
    assert!(staging(journal, PHONE).join("batch-000001.json").is_file());
    refused();

    scan_changes(
        journal,
        TABLET,
        vec![row("tablet-photo"), row("tablet-addition")],
        vec![],
        None,
        None,
        None,
    )
    .unwrap();
    let selected = || {
        load_decisions(journal)
            .unwrap()
            .into_iter()
            .map(|d| d.id)
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert!(selected().contains("tablet-addition"));

    // Once the list can be cleared, the same attempt starts empty.
    start(journal, PHONE, "next").unwrap();
    batch(journal, PHONE, "next", 0, "phone-new").unwrap();
    finish(journal, PHONE, "next").unwrap();
    assert_eq!(
        selected(),
        ["phone-new", "tablet-addition", "tablet-photo"]
            .map(str::to_owned)
            .into()
    );
    assert!(
        !finished_list(journal, PHONE)
            .keys()
            .any(|path| path.ends_with("batch-000001.json"))
    );
}

#[test]
fn a_repeated_start_of_the_active_attempt_keeps_both_batches() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    start(journal, PHONE, "only").unwrap();
    batch(journal, PHONE, "only", 0, "first").unwrap();
    start(journal, PHONE, "only").unwrap();
    batch(journal, PHONE, "only", 1, "second").unwrap();
    finish(journal, PHONE, "only").unwrap();
    let mut ids: Vec<_> = holding::load_scan_rows(journal)
        .unwrap()
        .into_iter()
        .map(|r| r.id)
        .collect();
    ids.sort();
    assert_eq!(ids, ["first", "second"]);
}

#[test]
fn another_devices_leftovers_do_not_stop_a_scan() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let leftover = staging(journal, TABLET);
    fs::create_dir_all(&leftover).unwrap();
    fs::write(leftover.join("batch-000000.json"), b"{}").unwrap();
    let _stuck = Stuck::new(leftover.clone());
    start(journal, PHONE, "scan").unwrap();
    batch(journal, PHONE, "scan", 0, "photo").unwrap();
    finish(journal, PHONE, "scan").unwrap();
    assert!(leftover.join("batch-000000.json").is_file());
}

#[test]
fn a_library_that_never_finished_a_scan_still_reads_as_scanning() {
    for paused in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        start(journal, PHONE, "abandoned").unwrap();
        batch(journal, PHONE, "abandoned", 0, "photo").unwrap();
        update_device_status(
            journal,
            PHONE,
            None,
            None,
            None,
            None,
            Some(paused),
            Some(true),
        )
        .unwrap();
        let _stuck = Stuck::new(staging(journal, PHONE));
        assert_eq!(start(journal, PHONE, "next").unwrap_err(), SCAN_RESTART);
        assert_eq!(
            finish(journal, PHONE, "abandoned").unwrap_err(),
            SCAN_RESTART
        );
        let page = dashboard_state(journal).unwrap();
        assert_eq!(
            (page.state.as_str(), page.substate.as_str()),
            ("setting_up", "scanning")
        );
        assert_eq!(
            photos_catalog_status(journal).state,
            PhotosCatalogState::SettingUp
        );
    }
}
