// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Recovery when a photo or watched-folder item previously marked `Gone` (or
//! recorded in `not_present_on`) is freshly observed as visible again in a
//! later delta or full scan, while preventing re-lease loops on untouched
//! inventory rows and preserving durable verdicts and transient states.

use jiff::Timestamp;
use serde_json::{Value, json};
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
    FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate, PhotoCollectionRef,
    WantedNonCopyReport, WantedNonCopyStatus,
};

use super::*;
use crate::collections::{
    FolderConfigureRequest, FolderScanStartRequest, collection_root, folder_collection_status_at,
    folder_configure, folder_scan_batch, folder_scan_changes, folder_scan_finish,
    folder_scan_start, lease_folder_wanted_at, lease_library_collection_wanted,
    library_collection_choose_range, library_collection_scan_batch,
    library_collection_scan_changes, library_collection_scan_finish, library_collection_scan_start,
    mark_folder_non_copy, mark_library_collection_non_copy,
};
use crate::holding::{
    FAIL_GENERATION_AFTER_BATCHES, WantedAssetStatus, device_scan_dir, file_fingerprint,
    lease_wanted_at, load_decisions, load_summary, load_wanted_state, mark_wanted_non_copy_at,
    rebuild_from_plain_json, remove_unpaired_holding_device, save_wanted_state,
};
use crate::types::SelectionSummary;

fn ts(raw: &str) -> Timestamp {
    raw.parse().expect("valid RFC3339 timestamp")
}

fn row_with_cloud(
    id: &str,
    cloud_id: Option<&str>,
    captured_at: &str,
    smart_subtypes: &[i64],
) -> ScanAssetRow {
    let mut row = make_row(id, captured_at, smart_subtypes);
    row.cloud_id = cloud_id.map(str::to_owned);
    row
}

fn os26_catalog() -> Vec<SmartAlbumCatalogEntry> {
    vec![
        SmartAlbumCatalogEntry {
            id: "sa-saved".to_owned(),
            subtype: SMART_RECENTLY_SAVED,
            title: Some("Recently Saved".to_owned()),
            count: 3,
        },
        SmartAlbumCatalogEntry {
            id: "sa-recents".to_owned(),
            subtype: SMART_RECENTS,
            title: Some("Recents".to_owned()),
            count: 20,
        },
    ]
}

#[allow(clippy::too_many_arguments)]
fn finish_device_scan(
    journal: &Path,
    cid: &str,
    name: &str,
    kind: &str,
    os_major: Option<u32>,
    platform: Option<&str>,
    catalog: Vec<SmartAlbumCatalogEntry>,
    rows: Vec<ScanAssetRow>,
) -> SelectionSummary {
    let total = rows.len();
    scan_start_with_client(
        journal,
        cid,
        name,
        kind,
        "authorized",
        total,
        catalog,
        true,
        None,
        os_major,
        platform,
    )
    .expect("scan_start");
    scan_batch(journal, cid, 0, rows, Some(total)).expect("scan_batch");
    scan_finish(journal, cid, Some(total), None, Some("authorized"), Some(0)).expect("scan_finish")
}

pub(super) fn folder_item(
    id: &str,
    rel_path: &str,
    utc_iso: &str,
    rev: &str,
) -> FolderPhotoCandidate {
    FolderPhotoCandidate {
        candidate_id: id.to_owned(),
        item_id: id.to_owned(),
        relative_path: rel_path.to_owned(),
        media_type: "photo".to_owned(),
        capture_time: CaptureTimeEvidence::ExactInstant {
            instant: utc_iso.to_owned(),
            recorded_offset_seconds: Some(0),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
        origin_signal: FolderOriginSignal::TrustedCameraFolder,
        availability: CloudAvailability::LocalAvailable,
        file_bytes: Some(1024),
        revision: Some(rev.to_owned()),
        ..FolderPhotoCandidate::default()
    }
}

pub(super) fn init_folder_journal() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir_all(dir.path().join("config")).unwrap();
    fs::write(
        dir.path().join("config/journal.json"),
        r#"{"folder_photos":{"enabled":true}}"#,
    )
    .unwrap();
    dir
}

pub(super) fn scan_and_configure_folder(
    journal: &Path,
    cid: &str,
    folder_id: &str,
    scan_id: &str,
    items: Vec<FolderPhotoCandidate>,
    configure: bool,
) {
    let store = default_photo_receipt_store(journal);
    let col = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };
    let total = items.len();
    folder_scan_start(
        journal,
        cid,
        FolderScanStartRequest {
            folder_id: folder_id.to_owned(),
            scan_id: Some(scan_id.to_owned()),
            activate: true,
            display_name: Some("Camera Folder".to_owned()),
            device_name: Some("Linux".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: total,
            interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
            keep_originals: Some(false),
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    folder_scan_batch(
        journal,
        cid,
        folder_id,
        Some(scan_id),
        0,
        items,
        Some(total),
    )
    .unwrap();
    folder_scan_finish(
        journal,
        cid,
        folder_id,
        Some(scan_id),
        Some(total),
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .unwrap();
    if configure {
        folder_configure(
            journal,
            &col,
            FolderConfigureRequest {
                display_name: None,
                interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
                keep_originals: Some(false),
                range: Some(RangeSpec::Preset("all".to_owned())),
                widen_range: None,
                initial_range: None,
                paused: None,
                turn_off: false,
                keep_candidate_ids: Vec::new(),
                drop_candidate_ids: Vec::new(),
                facet: None,
            },
            store.as_ref(),
        )
        .unwrap();
    }
}

#[test]
fn removal_in_scan_changes_clears_gone_when_re_added_in_later_delta() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid = "sha256:phone-origin-1";
    let now = ts("2026-12-10T12:00:00Z");

    let row_keep = row_with_cloud(
        "a-keep",
        Some("C-KEEP"),
        "2026-12-01T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_restore = row_with_cloud(
        "a-restore",
        Some("C-RESTORE"),
        "2026-12-02T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );

    finish_device_scan(
        journal,
        cid,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_keep, row_restore.clone()],
    );
    choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

    // Hide or delete `a-restore` in delta 1 -> marked Gone and removed from selection.
    scan_changes(
        journal,
        cid,
        Vec::new(),
        vec!["a-restore".to_owned()],
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    )
    .unwrap();
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("a-restore"),
        Some(WantedAssetStatus::Gone { .. })
    ));
    assert!(
        load_decisions(journal)
            .unwrap()
            .iter()
            .all(|d| d.id != "a-restore")
    );

    // Unhide or restore `a-restore` in delta 2 -> Gone clears across all surfaces.
    scan_changes(
        journal,
        cid,
        vec![row_restore],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    )
    .unwrap();

    assert!(
        load_decisions(journal)
            .unwrap()
            .iter()
            .any(|d| d.id == "a-restore" && d.decision == DecisionKind::Keep)
    );
    assert!(
        !load_wanted_state(journal)
            .unwrap()
            .assets
            .contains_key("a-restore")
    );

    let dash = dashboard_state_at(journal, None, now).unwrap();
    assert_eq!(dash.progress.chosen_total, 2);
    assert_eq!(dash.progress.arrived, 0);
    assert_eq!(dash.progress.waiting_on_phone, 2);
    assert_eq!(dash.substate, "bringing_in");

    let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
    let leased_ids: Vec<&str> = leased.wanted.iter().map(|w| w.asset_id.as_str()).collect();
    assert!(leased_ids.contains(&"a-restore"));
    assert!(leased_ids.contains(&"a-keep"));
}

#[test]
fn device_reported_gone_does_not_loop_and_clears_on_re_add_fast_path_and_post_removal() {
    let now = ts("2026-12-10T12:00:00Z");

    // Case A: device reports "gone" while asset remains in inventory, then re-adds exact same row
    // (taking the unchanged-row fast path without an intermediate removal delta).
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid = "sha256:phone-fast-path";
        let orig_row = row_with_cloud(
            "a-1",
            Some("C-1"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![orig_row.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid, "a-1", "gone", now).unwrap(),
            "gone"
        );

        // Must not re-lease in a loop while still in inventory.
        assert!(
            lease_wanted_at(journal, cid, 10, None, now)
                .unwrap()
                .wanted
                .is_empty()
        );
        let dash_gone = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash_gone.progress.arrived, 1);
        assert_eq!(dash_gone.progress.waiting_on_phone, 0);
        assert_eq!(dash_gone.substate, "steady");

        // An unrelated delta adding another photo must NOT clear `a-1`'s Gone.
        let other_row = row_with_cloud(
            "a-other",
            Some("C-OTHER"),
            "2026-12-03T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        scan_changes(
            journal,
            cid,
            vec![other_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));
        let leased_other = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        let other_ids: Vec<&str> = leased_other
            .wanted
            .iter()
            .map(|w| w.asset_id.as_str())
            .collect();
        assert_eq!(other_ids, vec!["a-other"]);

        // A hidden row for `a-1` must NOT clear `a-1`'s Gone.
        let mut hidden_row = orig_row.clone();
        hidden_row.hidden = true;
        scan_changes(
            journal,
            cid,
            vec![hidden_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Re-sending the exact original visible row takes the unchanged-row fast path
        // (decisions.json fingerprint does not change) and clears Gone.
        let dec_path = holding_root(journal).join("selection/decisions.json");
        let fp_before = file_fingerprint(&dec_path).unwrap();
        scan_changes(
            journal,
            cid,
            vec![orig_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(
            file_fingerprint(&dec_path).unwrap(),
            fp_before,
            "identical visible row must stay on the unchanged-row fast path"
        );
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .assets
                .contains_key("a-1")
        );

        let dash_back = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash_back.progress.arrived, 0);
        assert_eq!(dash_back.progress.waiting_on_phone, 2);
        assert_eq!(dash_back.substate, "bringing_in");

        let leased_back = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        assert_eq!(leased_back.wanted.len(), 1);
        assert_eq!(leased_back.wanted[0].asset_id, "a-1");
    }

    // Case B: device reports "gone", then removal delta removes it, then later delta re-adds it.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid = "sha256:phone-remove-then-add";
        let orig_row = row_with_cloud(
            "a-1",
            Some("C-1"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![orig_row.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        assert_eq!(
            lease_wanted_at(journal, cid, 10, None, now)
                .unwrap()
                .wanted
                .len(),
            1
        );
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid, "a-1", "gone", now).unwrap(),
            "gone"
        );

        scan_changes(
            journal,
            cid,
            Vec::new(),
            vec!["a-1".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        scan_changes(
            journal,
            cid,
            vec![orig_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        let dash = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash.progress.arrived, 0);
        assert_eq!(dash.progress.waiting_on_phone, 1);
        assert_eq!(dash.substate, "bringing_in");

        let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert_eq!(leased.wanted[0].asset_id, "a-1");
    }
}

#[test]
fn multi_device_all_holders_gone_and_not_present_on_clear_only_on_fresh_observation() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:a-phone";
    let cid_mac = "sha256:b-mac";
    let cid_ipad = "sha256:c-ipad";
    let now = ts("2026-12-10T12:00:00Z");
    write_authorized_clients(journal, &[cid_phone, cid_mac, cid_ipad]);

    let phone_row = row_with_cloud(
        "p-1",
        Some("C-MULTI"),
        "2026-12-01T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let mac_row = row_with_cloud(
        "m-1",
        Some("C-MULTI"),
        "2026-12-01T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let ipad_row = row_with_cloud(
        "i-1",
        Some("C-MULTI"),
        "2026-12-01T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![phone_row],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![mac_row.clone()],
    );
    finish_device_scan(
        journal,
        cid_ipad,
        "iPad",
        "ipad",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![ipad_row],
    );
    choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

    // Mac and iPad each lease and report "gone" -> recorded in not_present_on["p-1"].
    assert_eq!(
        lease_wanted_at(journal, cid_mac, 5, None, now)
            .unwrap()
            .wanted[0]
            .asset_id,
        "m-1"
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_mac, "m-1", "gone", now).unwrap(),
        "deferred"
    );
    assert_eq!(
        lease_wanted_at(journal, cid_ipad, 5, None, now)
            .unwrap()
            .wanted[0]
            .asset_id,
        "i-1"
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_ipad, "i-1", "gone", now).unwrap(),
        "deferred"
    );
    let st = load_wanted_state(journal).unwrap();
    let missing = st.not_present_on.get("p-1").expect("not_present_on entry");
    assert!(missing.contains(cid_mac));
    assert!(missing.contains(cid_ipad));

    // Negative twin: an unrelated delta on Mac must NOT clear Mac from not_present_on["p-1"].
    let mac_other = row_with_cloud(
        "m-other",
        Some("C-MAC-OTHER"),
        "2026-12-03T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    scan_changes_with_client(
        journal,
        cid_mac,
        vec![mac_other.clone()],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
        Some(27),
        Some("macos"),
    )
    .unwrap();
    assert!(
        load_wanted_state(journal)
            .unwrap()
            .not_present_on
            .get("p-1")
            .is_some_and(|s| s.contains(cid_mac) && s.contains(cid_ipad))
    );
    let mac_only_other = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
    assert_eq!(
        mac_only_other
            .wanted
            .iter()
            .map(|w| w.asset_id.as_str())
            .collect::<Vec<_>>(),
        vec!["m-other"]
    );

    // Positive twin (delta, unchanged-row fast path): Mac re-observing `m-1` clears Mac
    // from not_present_on["p-1"] while leaving iPad intact, and Mac leases `m-1` again.
    scan_changes_with_client(
        journal,
        cid_mac,
        vec![mac_row.clone()],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
        Some(27),
        Some("macos"),
    )
    .unwrap();
    let st_after_delta = load_wanted_state(journal).unwrap();
    let missing_after_delta = st_after_delta
        .not_present_on
        .get("p-1")
        .expect("iPad must remain in not_present_on");
    assert!(!missing_after_delta.contains(cid_mac));
    assert!(missing_after_delta.contains(cid_ipad));
    let mac_re_leased = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
    assert_eq!(mac_re_leased.wanted.len(), 1);
    assert_eq!(mac_re_leased.wanted[0].asset_id, "m-1");

    // Positive twin (full scan): Mac reports "gone" again, then completes a full scan
    // containing `m-1` -> Mac clears from not_present_on while iPad remains.
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_mac, "m-1", "gone", now).unwrap(),
        "deferred"
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![mac_row.clone(), mac_other.clone()],
    );
    let st_after_full = load_wanted_state(journal).unwrap();
    let missing_after_full = st_after_full
        .not_present_on
        .get("p-1")
        .expect("iPad must remain in not_present_on after Mac full scan");
    assert!(!missing_after_full.contains(cid_mac));
    assert!(missing_after_full.contains(cid_ipad));

    // All three holders report "gone" -> promotes to global Gone on canonical "p-1".
    assert_eq!(
        lease_wanted_at(journal, cid_mac, 10, None, now)
            .unwrap()
            .wanted[0]
            .asset_id,
        "m-1"
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_mac, "m-1", "gone", now).unwrap(),
        "deferred"
    );
    assert_eq!(
        lease_wanted_at(journal, cid_phone, 10, None, now)
            .unwrap()
            .wanted[0]
            .asset_id,
        "p-1"
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_phone, "p-1", "gone", now).unwrap(),
        "gone"
    );
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("p-1"),
        Some(WantedAssetStatus::Gone { .. })
    ));

    // Unrelated delta on Mac leaves global Gone intact and no holder leases `C-MULTI`.
    let mac_third = row_with_cloud(
        "m-third",
        Some("C-MAC-THIRD"),
        "2026-12-04T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    scan_changes_with_client(
        journal,
        cid_mac,
        vec![mac_third],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
        Some(27),
        Some("macos"),
    )
    .unwrap();
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("p-1"),
        Some(WantedAssetStatus::Gone { .. })
    ));
    assert!(
        lease_wanted_at(journal, cid_phone, 10, None, now)
            .unwrap()
            .wanted
            .is_empty()
    );
    assert!(
        lease_wanted_at(journal, cid_ipad, 10, None, now)
            .unwrap()
            .wanted
            .is_empty()
    );
    let mac_lease_unrelated = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
    assert_eq!(
        mac_lease_unrelated
            .wanted
            .iter()
            .map(|w| w.asset_id.as_str())
            .collect::<Vec<_>>(),
        vec!["m-third"]
    );

    // Mac (the non-canonical local-ID holder) re-observes `m-1` on the unchanged-row fast path ->
    // clears global Gone on canonical "p-1", leases `m-1`, and counts as waiting on dashboard.
    scan_changes_with_client(
        journal,
        cid_mac,
        vec![mac_row],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
        Some(27),
        Some("macos"),
    )
    .unwrap();
    assert!(
        !load_wanted_state(journal)
            .unwrap()
            .assets
            .contains_key("p-1")
    );
    let dash = dashboard_state_at(journal, None, now).unwrap();
    assert_eq!(dash.progress.arrived, 0);
    assert_eq!(dash.progress.waiting_on_phone, 3);
    assert_eq!(dash.substate, "bringing_in");

    let mac_recovered = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
    assert_eq!(mac_recovered.wanted.len(), 1);
    assert_eq!(mac_recovered.wanted[0].asset_id, "m-1");
}

#[test]
fn full_rescan_clears_gone_while_non_observing_rebuilds_and_omitted_rescans_do_not() {
    let now = ts("2026-12-10T12:00:00Z");

    // Full rescan clears Gone from both removal and device-reported origins.
    for from_removal in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_a = "sha256:phone-rescan";
        let cid_b = "sha256:mac-rescan";
        write_authorized_clients(journal, &[cid_a, cid_b]);

        let row_a = row_with_cloud(
            "a-1",
            Some("C-RESCAN-A"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let row_b = row_with_cloud(
            "b-1",
            Some("C-RESCAN-B"),
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid_a,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_a.clone()],
        );
        finish_device_scan(
            journal,
            cid_b,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![row_b.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        if from_removal {
            scan_changes(
                journal,
                cid_a,
                Vec::new(),
                vec!["a-1".to_owned()],
                Some(std_catalog()),
                Some("authorized"),
                Some(0),
            )
            .unwrap();
        } else {
            assert_eq!(
                lease_wanted_at(journal, cid_a, 10, None, now)
                    .unwrap()
                    .wanted[0]
                    .asset_id,
                "a-1"
            );
            assert_eq!(
                mark_wanted_non_copy_at(journal, cid_a, "a-1", "gone", now).unwrap(),
                "gone"
            );
        }
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Non-observing rebuild must keep Gone intact.
        rebuild_from_plain_json(journal).unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Full rescan omitting `a-1` or sending it hidden must keep Gone intact.
        let mut hidden_a = row_a.clone();
        hidden_a.hidden = true;
        finish_device_scan(
            journal,
            cid_a,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![hidden_a],
        );
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Unpairing another device while `cid_a` still has a committed scan must keep Gone intact.
        write_authorized_clients(journal, &[cid_a]);
        assert!(remove_unpaired_holding_device(journal, cid_b).unwrap());
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("a-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Full rescan containing visible `a-1` clears Gone on every surface.
        finish_device_scan(
            journal,
            cid_a,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_a],
        );
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .assets
                .contains_key("a-1")
        );
        let dash = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash.progress.arrived, 0);
        assert_eq!(dash.progress.waiting_on_phone, 1);
        assert_eq!(dash.substate, "bringing_in");
        let leased = lease_wanted_at(journal, cid_a, 10, None, now).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert_eq!(leased.wanted[0].asset_id, "a-1");
    }
}

#[test]
fn multi_device_collision_isolation_and_orphaned_cloud_alias_cleanup() {
    let now = ts("2026-12-10T12:00:00Z");

    // 1. Live & post-removal bare-ID collision isolation (disjoint local assets with cloud_id: None).
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_phone = "sha256:a-phone-col";
        let cid_mac = "sha256:b-mac-col";
        write_authorized_clients(journal, &[cid_phone, cid_mac]);

        let phone_row = row_with_cloud(
            "same-id",
            None,
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let mac_row = row_with_cloud(
            "same-id",
            None,
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![phone_row],
        );
        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![mac_row.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // Phone marks its bare `"same-id"` Gone via device report.
        assert_eq!(
            lease_wanted_at(journal, cid_phone, 10, None, now)
                .unwrap()
                .wanted[0]
                .asset_id,
            "same-id"
        );
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid_phone, "same-id", "gone", now).unwrap(),
            "gone"
        );

        // Mac sends an update for its distinct colliding `"same-id"` -> Phone's Gone stays intact.
        scan_changes_with_client(
            journal,
            cid_mac,
            vec![mac_row.clone()],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("macos"),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("same-id"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Post-removal variant: Phone removes `"same-id"` so `"same-id"` leaves aliases.json,
        // while Mac's canonical ID remains `dev:<mac>:same-id`. Mac updating `"same-id"`
        // must still NOT clear Phone's `"same-id"` Gone entry.
        scan_changes_with_client(
            journal,
            cid_phone,
            Vec::new(),
            vec!["same-id".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("same-id"),
            Some(WantedAssetStatus::Gone { .. })
        ));
        scan_changes_with_client(
            journal,
            cid_mac,
            vec![mac_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("macos"),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("same-id"),
            Some(WantedAssetStatus::Gone { .. })
        ));
    }

    // 2. D6 bare-ID removal collision — both live and post-unpair.
    for unpair_phone_first in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_phone = "sha256:a-phone-d6col";
        let cid_mac = "sha256:b-mac-d6col";
        write_authorized_clients(journal, &[cid_phone, cid_mac]);

        let phone_row = row_with_cloud(
            "same-id",
            None,
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let mac_row = row_with_cloud(
            "same-id",
            None,
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![phone_row],
        );
        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![mac_row],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // Phone uploads a pending Received copy on `"same-id"`.
        let CopyIngestOutcome::Received { day, segment, .. } = receive_photo_copy(
            journal,
            cid_phone,
            "same-id",
            None,
            &distinct_jpeg(71),
            None,
        )
        .unwrap() else {
            panic!("expected received copy");
        };
        let raw_file = journal
            .join("chronicle")
            .join(&day)
            .join(PHOTOS_SOURCE)
            .join(&segment)
            .join(LIBRARY_PHOTO_RAW);
        assert!(raw_file.is_file());

        if unpair_phone_first {
            // Unpair Phone: drops `"same-id"` from aliases.json while preserving Phone's
            // durable Received copy and keeping Mac disambiguated under `dev:<mac>:same-id`.
            write_authorized_clients(journal, &[cid_mac]);
            assert!(remove_unpaired_holding_device(journal, cid_phone).unwrap());
            assert!(raw_file.is_file());
        }

        // Mac removes its distinct untried colliding `"same-id"`.
        scan_changes_with_client(
            journal,
            cid_mac,
            Vec::new(),
            vec!["same-id".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("macos"),
        )
        .unwrap();

        assert!(
            raw_file.is_file(),
            "removing Mac's colliding asset must not cancel Phone's pending copy (unpair={unpair_phone_first})"
        );
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("same-id"),
            Some(WantedAssetStatus::Received { .. })
        ));
    }

    // 3. Orphaned cloud-alias Gone cleanup across canonical shift.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_mac = "sha256:mac-shift";
        let cid_phone = "sha256:phone-shift";
        write_authorized_clients(journal, &[cid_mac, cid_phone]);

        let mac_row = row_with_cloud(
            "m-1",
            Some("C-SHIFT"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let phone_row = row_with_cloud(
            "p-1",
            Some("C-SHIFT"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![mac_row.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // Mac alone removes `m-1` -> Gone stored under `"m-1"`.
        scan_changes_with_client(
            journal,
            cid_mac,
            Vec::new(),
            vec!["m-1".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("macos"),
        )
        .unwrap();
        assert!(matches!(
            load_wanted_state(journal).unwrap().assets.get("m-1"),
            Some(WantedAssetStatus::Gone { .. })
        ));

        // Phone scans `p-1` (`C-SHIFT`) -> canonical is `"p-1"`.
        finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![phone_row],
        );

        // Mac re-adds `m-1` (`C-SHIFT`) -> merges under `"p-1"` and clears orphaned `"m-1"` Gone.
        scan_changes_with_client(
            journal,
            cid_mac,
            vec![mac_row],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("macos"),
        )
        .unwrap();
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .assets
                .contains_key("m-1")
        );

        // Phone removes `p-1` -> canonical shifts back to `"m-1"` -> Mac still leases it and
        // dashboard counts it as waiting, not arrived.
        scan_changes_with_client(
            journal,
            cid_phone,
            Vec::new(),
            vec!["p-1".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        let dash = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash.progress.arrived, 0);
        assert_eq!(dash.progress.waiting_on_phone, 1);
        let leased = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert_eq!(leased.wanted[0].asset_id, "m-1");
    }

    // 4. Orphaned cloud-alias not_present_on cleanup across higher-mode canonical shift.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_mac = "sha256:a-mac-os26";
        let cid_mac2 = "sha256:b-mac2-os26";
        let cid_phone = "sha256:c-phone-os27";
        write_authorized_clients(journal, &[cid_mac, cid_mac2, cid_phone]);

        let mac_row = row_with_cloud(
            "m-1",
            Some("C-SHIFT-NP"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS],
        );
        let mac2_row = row_with_cloud(
            "m2-1",
            Some("C-SHIFT-NP"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS],
        );
        let phone_row = row_with_cloud(
            "p-1",
            Some("C-SHIFT-NP"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );

        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(26),
            Some("macos"),
            os26_catalog(),
            vec![mac_row.clone()],
        );
        finish_device_scan(
            journal,
            cid_mac2,
            "Studio Mac",
            "mac",
            Some(26),
            Some("macos"),
            os26_catalog(),
            vec![mac2_row],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        // Mac (canonical `"m-1"`) reports "gone" while Studio Mac still holds it -> not_present_on["m-1"] = {Mac}.
        assert_eq!(
            lease_wanted_at(journal, cid_mac, 10, None, now)
                .unwrap()
                .wanted[0]
                .asset_id,
            "m-1"
        );
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid_mac, "m-1", "gone", now).unwrap(),
            "deferred"
        );
        assert!(
            load_wanted_state(journal)
                .unwrap()
                .not_present_on
                .get("m-1")
                .is_some_and(|s| s.contains(cid_mac))
        );

        // Higher-fidelity OS 27 Phone joins -> canonical shifts from `"m-1"` to `"p-1"`,
        // leaving `not_present_on["m-1"] = {Mac}` orphaned.
        finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![phone_row],
        );
        assert!(
            load_decisions(journal)
                .unwrap()
                .iter()
                .any(|d| d.id == "p-1")
        );

        // Mac freshly observes `"m-1"` -> clears orphaned `not_present_on["m-1"]` for Mac.
        scan_changes_with_client(
            journal,
            cid_mac,
            vec![mac_row],
            Vec::new(),
            Some(os26_catalog()),
            Some("authorized"),
            Some(0),
            Some(26),
            Some("macos"),
        )
        .unwrap();
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .not_present_on
                .get("m-1")
                .is_some_and(|s| s.contains(cid_mac))
        );

        // Phone removes `p-1` and Studio Mac removes `m2-1` -> canonical shifts back to `"m-1"`.
        scan_changes_with_client(
            journal,
            cid_phone,
            Vec::new(),
            vec!["p-1".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        scan_changes_with_client(
            journal,
            cid_mac2,
            Vec::new(),
            vec!["m2-1".to_owned()],
            Some(os26_catalog()),
            Some("authorized"),
            Some(0),
            Some(26),
            Some("macos"),
        )
        .unwrap();
        let leased = lease_wanted_at(journal, cid_mac, 10, None, now).unwrap();
        assert_eq!(leased.wanted.len(), 1);
        assert_eq!(leased.wanted[0].asset_id, "m-1");
    }
}

#[test]
fn non_gone_statuses_and_failed_deltas_are_preserved() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid = "sha256:phone-preserve";
    let now = ts("2026-12-10T12:00:00Z");

    let row_noise = row_with_cloud(
        "a-noise",
        Some("C-NOISE"),
        "2026-12-01T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_noface = row_with_cloud(
        "a-noface",
        Some("C-NOFACE"),
        "2026-12-02T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_landed = row_with_cloud(
        "a-landed",
        Some("C-LANDED"),
        "2026-12-03T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_trashed = row_with_cloud(
        "a-trashed",
        Some("C-TRASHED"),
        "2026-12-04T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_received = row_with_cloud(
        "a-received",
        Some("C-RECEIVED"),
        "2026-12-05T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_leased = row_with_cloud(
        "a-leased",
        Some("C-LEASED"),
        "2026-12-06T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_icloud = row_with_cloud(
        "a-icloud",
        Some("C-ICLOUD"),
        "2026-12-07T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );
    let row_gone = row_with_cloud(
        "a-gone",
        Some("C-GONE"),
        "2026-12-08T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    );

    finish_device_scan(
        journal,
        cid,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_noise.clone(),
            row_noface.clone(),
            row_landed.clone(),
            row_trashed.clone(),
            row_received.clone(),
            row_leased.clone(),
            row_icloud.clone(),
            row_gone.clone(),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

    // Land `a-landed` and `a-trashed`, then trash `a-trashed`.
    let wire = SeqWire::new(vec![
        Ok(generated(
            r#"{"description":"Mountain view.","visible_text":null,"belonging_class":"lived_moment"}"#,
        )),
        Ok(generated(
            r#"{"description":"River walk.","visible_text":null,"belonging_class":"lived_moment"}"#,
        )),
    ]);
    let detector = StubDetector {
        encoder: Encoder {
            id: "opencv-sface-2021dec".to_owned(),
            sha256: "test-sface-sha256".to_owned(),
            width: faceprints::WIDTH,
        },
        faces: Vec::new(),
    };
    let CopyIngestOutcome::Landed { .. } = ingest_photo_copy_with(
        journal,
        cid,
        "a-landed",
        Some("C-LANDED"),
        &distinct_jpeg(11),
        None,
        &wire,
        &detector,
        &NativePublicationOperations,
    )
    .unwrap() else {
        panic!("expected a-landed to land");
    };
    let CopyIngestOutcome::Landed {
        day: trash_day,
        stream: trash_stream,
        segment: trash_seg,
    } = ingest_photo_copy_with(
        journal,
        cid,
        "a-trashed",
        Some("C-TRASHED"),
        &distinct_jpeg(12),
        None,
        &wire,
        &detector,
        &NativePublicationOperations,
    )
    .unwrap()
    else {
        panic!("expected a-trashed to land");
    };
    assert_eq!(
        trash_chosen_photos(
            journal,
            &[TrashSegmentRef {
                day: trash_day,
                stream: trash_stream,
                segment: trash_seg,
            }],
            None,
        )
        .unwrap()
        .moved,
        1
    );

    // Receive `a-received` (pending Sense).
    assert!(matches!(
        receive_photo_copy(
            journal,
            cid,
            "a-received",
            Some("C-RECEIVED"),
            &distinct_jpeg(13),
            None,
        )
        .unwrap(),
        CopyIngestOutcome::Received { .. }
    ));

    // Seed durable negative verdicts for `a-noise` and `a-noface`, and mark `a-gone` Gone.
    {
        let mut wanted = load_wanted_state(journal).unwrap();
        wanted.set(
            "a-noise".to_owned(),
            WantedAssetStatus::NoiseDropped {
                at: "2026-12-10T11:00:00Z".to_owned(),
                receipt: None,
                cloud_id: Some("C-NOISE".to_owned()),
            },
        );
        wanted.set(
            "a-noface".to_owned(),
            WantedAssetStatus::OthersNoFaceMatch {
                at: "2026-12-10T11:00:00Z".to_owned(),
                reason: None,
                receipt: None,
                cloud_id: Some("C-NOFACE".to_owned()),
            },
        );
        wanted.set(
            "a-gone".to_owned(),
            WantedAssetStatus::Gone {
                at: "2026-12-10T11:00:00Z".to_owned(),
            },
        );
        save_wanted_state(journal, &wanted).unwrap();
    }

    // Lease `a-icloud` and `a-leased`; mark `a-icloud` as icloud_waiting, keep `a-leased` leased.
    let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
    let mut leased_ids: Vec<&str> = leased.wanted.iter().map(|w| w.asset_id.as_str()).collect();
    leased_ids.sort_unstable();
    assert_eq!(leased_ids, vec!["a-icloud", "a-leased"]);
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid, "a-icloud", "icloud_waiting", now).unwrap(),
        "icloud_waiting"
    );

    // Remove noise, noface, landed, trashed in delta 1 -> verdicts & landed stay intact.
    scan_changes(
        journal,
        cid,
        Vec::new(),
        vec![
            "a-noise".to_owned(),
            "a-noface".to_owned(),
            "a-landed".to_owned(),
            "a-trashed".to_owned(),
        ],
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    )
    .unwrap();
    {
        let wanted = load_wanted_state(journal).unwrap();
        assert!(matches!(
            wanted.assets.get("a-noise"),
            Some(WantedAssetStatus::NoiseDropped { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-noface"),
            Some(WantedAssetStatus::OthersNoFaceMatch { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-landed"),
            Some(WantedAssetStatus::Landed { .. })
        ));
    }

    // Re-add noise, noface, landed, trashed + send visible rows (identical and updated) for
    // Received, Leased, IcloudWaiting -> none of those statuses may be dropped or re-leased.
    let mut updated_leased = row_leased.clone();
    updated_leased.favorite = true;
    scan_changes(
        journal,
        cid,
        vec![
            row_noise,
            row_noface,
            row_landed,
            row_trashed,
            row_received,
            updated_leased,
            row_icloud,
        ],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    )
    .unwrap();
    {
        let wanted = load_wanted_state(journal).unwrap();
        assert!(matches!(
            wanted.assets.get("a-noise"),
            Some(WantedAssetStatus::NoiseDropped { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-noface"),
            Some(WantedAssetStatus::OthersNoFaceMatch { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-received"),
            Some(WantedAssetStatus::Received { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-leased"),
            Some(WantedAssetStatus::Leased { .. })
        ));
        assert!(matches!(
            wanted.assets.get("a-icloud"),
            Some(WantedAssetStatus::IcloudWaiting { .. })
        ));
    }
    assert!(
        lease_wanted_at(journal, cid, 10, None, now)
            .unwrap()
            .wanted
            .is_empty()
    );

    // Contract-rejected delta and mid-generation failpoint delta must leave `a-gone` untouched.
    let bad_catalog = vec![SmartAlbumCatalogEntry {
        id: "sa-recents".to_owned(),
        subtype: SMART_RECENTS,
        title: Some("Recents".to_owned()),
        count: 10,
    }];
    assert!(
        scan_changes(
            journal,
            cid,
            vec![row_gone.clone()],
            Vec::new(),
            Some(bad_catalog),
            Some("authorized"),
            Some(0),
        )
        .is_err()
    );
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("a-gone"),
        Some(WantedAssetStatus::Gone { .. })
    ));

    // Clear contract attention with a valid empty delta so failpoint test can run cleanly.
    let mut row_gone_edited = row_gone;
    row_gone_edited.favorite = true;
    FAIL_GENERATION_AFTER_BATCHES.with(|f| f.set(Some(0)));
    let failed = scan_changes(
        journal,
        cid,
        vec![row_gone_edited],
        Vec::new(),
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
    );
    FAIL_GENERATION_AFTER_BATCHES.with(|f| f.set(None));
    assert!(failed.is_err());
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("a-gone"),
        Some(WantedAssetStatus::Gone { .. })
    ));
}

#[test]
fn crash_after_swap_before_rebuild_replay_clears_gone_normal_and_pre_m1_flat() {
    let now = ts("2026-12-10T12:00:00Z");

    // 1. Standard per-device layout crash-after-swap replay.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid = "sha256:phone-crash-replay";
        let row_keep = row_with_cloud(
            "a-keep",
            Some("C-KEEP"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let row_back = row_with_cloud(
            "a-back",
            Some("C-BACK"),
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        finish_device_scan(
            journal,
            cid,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_keep, row_back.clone()],
        );
        choose_range(journal, &RangeSpec::Preset("all".to_owned())).unwrap();

        scan_changes(
            journal,
            cid,
            Vec::new(),
            vec!["a-back".to_owned()],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();

        let root = holding_root(journal);
        let snap_dec = fs::read(root.join("selection/decisions.json")).unwrap();
        let snap_sum = fs::read(root.join("selection/summary.json")).unwrap();
        let snap_ali = fs::read(root.join("selection/aliases.json")).unwrap();
        let snap_wnt = fs::read(root.join("wanted/state.json")).unwrap();

        // First attempt commits the swapped inventory containing `a-back`, then simulate
        // a crash before selection/summary/aliases/wanted were updated.
        scan_changes(
            journal,
            cid,
            vec![row_back.clone()],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        fs::write(root.join("selection/decisions.json"), &snap_dec).unwrap();
        fs::write(root.join("selection/summary.json"), &snap_sum).unwrap();
        fs::write(root.join("selection/aliases.json"), &snap_ali).unwrap();
        fs::write(root.join("wanted/state.json"), &snap_wnt).unwrap();

        // Replay of the identical re-add delta must rebuild selection/summary/aliases and clear Gone.
        let summary = scan_changes(
            journal,
            cid,
            vec![row_back],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(summary.kept, 2);
        assert_eq!(load_summary(journal).unwrap().unwrap().kept, 2);
        assert!(
            load_decisions(journal)
                .unwrap()
                .iter()
                .any(|d| d.id == "a-back")
        );
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .assets
                .contains_key("a-back")
        );
        let dash = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash.progress.arrived, 0);
        assert_eq!(dash.progress.waiting_on_phone, 2);
        let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        assert!(leased.wanted.iter().any(|w| w.asset_id == "a-back"));
    }

    // 2. Genuine pre-M1 flat `scan/batch-000000.json` layout with `selection/aliases.json` absent.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let root = holding_root(journal);
        for sub in ["scan", "selection", "wanted"] {
            fs::create_dir_all(root.join(sub)).unwrap();
        }
        let cid = "sha256:phone-legacy-flat";
        let row_keep = row_with_cloud(
            "flat-keep",
            Some("C-FLAT-KEEP"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let row_back = row_with_cloud(
            "flat-back",
            Some("C-FLAT-BACK"),
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );

        // Seed pre-M1 flat state where `flat-back` was removed and marked Gone.
        let reference = tempfile::tempdir().unwrap();
        finish_device_scan(
            reference.path(),
            cid,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_keep.clone()],
        );
        let ref_root = holding_root(reference.path());
        fs::write(
            root.join("state.json"),
            serde_json::to_vec(&json!({
                "schema": 1,
                "scan_active": false,
                "scan_complete": true,
                "scan_paused": false,
                "scan_items_checked": 1,
                "scan_items_total": 1,
                "last_scan_at": "2026-12-01T12:00:00Z",
                "last_valid_scan_cid": cid,
                "last_valid_scan_mode": "captured_by_me",
                "chosen_range": "all",
                "chosen_at": "2026-12-01T12:01:00Z",
                "paused": false
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("devices.json"),
            serde_json::to_vec(&json!({
                "schema": 1,
                "devices": {
                    cid: {
                        "cid": cid,
                        "name": "iPhone",
                        "kind": "iphone",
                        "connected": true,
                        "access_state": "authorized",
                        "last_scan_at": "2026-12-01T12:00:00Z"
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("scan/smart_albums.json"),
            serde_json::to_vec(&std_catalog()).unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("scan/batch-000000.json"),
            serde_json::to_vec(&json!({
                "batch_index": 0,
                "rows": [row_keep],
            }))
            .unwrap(),
        )
        .unwrap();
        let snap_dec = fs::read(ref_root.join("selection/decisions.json")).unwrap();
        let snap_sum = fs::read(ref_root.join("selection/summary.json")).unwrap();
        fs::write(root.join("selection/decisions.json"), &snap_dec).unwrap();
        fs::write(root.join("selection/summary.json"), &snap_sum).unwrap();
        let mut wanted = load_wanted_state(journal).unwrap();
        wanted.set(
            "flat-back".to_owned(),
            WantedAssetStatus::Gone {
                at: "2026-12-02T12:00:00Z".to_owned(),
            },
        );
        save_wanted_state(journal, &wanted).unwrap();
        let snap_wnt = fs::read(root.join("wanted/state.json")).unwrap();
        assert!(!root.join("selection/aliases.json").exists());

        // First attempt migrates flat scan -> per-device dir and commits `flat-back`;
        // simulate crash before rebuild by restoring pre-rebuild selection & removing aliases.json.
        scan_changes(
            journal,
            cid,
            vec![row_back.clone()],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert!(
            device_scan_dir(journal, cid)
                .join("batch-000000.json")
                .is_file()
        );
        fs::write(root.join("selection/decisions.json"), &snap_dec).unwrap();
        fs::write(root.join("selection/summary.json"), &snap_sum).unwrap();
        fs::write(root.join("wanted/state.json"), &snap_wnt).unwrap();
        fs::remove_file(root.join("selection/aliases.json")).unwrap();

        // Replay of the re-add delta must rebuild selection + aliases.json and clear Gone.
        let summary = scan_changes(
            journal,
            cid,
            vec![row_back],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
        .unwrap();
        assert_eq!(summary.kept, 2);
        assert!(root.join("selection/aliases.json").is_file());
        assert!(
            load_decisions(journal)
                .unwrap()
                .iter()
                .any(|d| d.id == "flat-back")
        );
        assert!(
            !load_wanted_state(journal)
                .unwrap()
                .assets
                .contains_key("flat-back")
        );
        let dash = dashboard_state_at(journal, None, now).unwrap();
        assert_eq!(dash.progress.arrived, 0);
        assert_eq!(dash.progress.waiting_on_phone, 2);
        let leased = lease_wanted_at(journal, cid, 10, None, now).unwrap();
        assert!(leased.wanted.iter().any(|w| w.asset_id == "flat-back"));
    }
}

#[test]
fn folder_and_library_collections_clear_gone_on_fresh_observation() {
    let now = ts("2026-12-10T12:00:00Z");

    // 1. Watched photo folder: Origin 1 (remove + restore), Origin 2 (mark_folder_non_copy Gone
    //    -> delta same-rev AND full scan), negative-verdict & transient survival, defensive NonCopy::Gone.
    {
        let dir = init_folder_journal();
        let journal = dir.path();
        let store = default_photo_receipt_store(journal);
        let cid = "sha256:1111111111111111111111111111111111111111111111111111111111111111";
        let folder_id = "trip-folder";
        let col = PhotoCollectionRef::Folder {
            device_cid: cid.to_owned(),
            folder_id: folder_id.to_owned(),
        };

        let item_a = folder_item("f-a", "a.jpg", "2026-12-01T10:00:00Z", "rev-1");
        let item_b = folder_item("f-b", "b.jpg", "2026-12-02T10:00:00Z", "rev-1");
        let item_noise = folder_item("f-noise", "n.jpg", "2026-12-03T10:00:00Z", "rev-1");
        let item_noface = folder_item("f-noface", "nf.jpg", "2026-12-04T10:00:00Z", "rev-1");
        let item_leased = folder_item("f-leased", "l.jpg", "2026-12-05T10:00:00Z", "rev-1");
        let item_wait = folder_item("f-wait", "w.jpg", "2026-12-06T10:00:00Z", "rev-1");
        let item_recv = folder_item("f-recv", "r.jpg", "2026-12-07T10:00:00Z", "rev-1");
        let item_def_gone = folder_item("f-def", "d.jpg", "2026-12-08T10:00:00Z", "rev-1");

        scan_and_configure_folder(
            journal,
            cid,
            folder_id,
            "scan-1",
            vec![
                item_a.clone(),
                item_b.clone(),
                item_noise.clone(),
                item_noface.clone(),
                item_leased.clone(),
                item_wait.clone(),
                item_recv.clone(),
                item_def_gone.clone(),
            ],
            true,
        );

        // Seed NoiseDropped, OthersNoFaceMatch, pending Received (with raw file on disk),
        // and defensive NonCopy(Gone) in wanted/state.json.
        let recv_seg_dir = journal.join("chronicle/20261207/photos/seg-1");
        fs::create_dir_all(&recv_seg_dir).unwrap();
        fs::write(recv_seg_dir.join(LIBRARY_PHOTO_RAW), distinct_jpeg(81)).unwrap();
        fs::write(
            recv_seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
            br#"{"status":"pending"}"#,
        )
        .unwrap();
        let wanted_path = collection_root(journal, &col).join("wanted/state.json");
        fs::create_dir_all(wanted_path.parent().unwrap()).unwrap();
        let seed_wanted = json!({
            "schema": 1,
            "items": {
                "f-noise": { "kind": "noise_dropped", "at": "2026-12-10T10:00:00Z" },
                "f-noface": { "kind": "others_no_face_match", "at": "2026-12-10T10:00:00Z" },
                "f-recv": {
                    "kind": "received",
                    "receipt_id": "rcpt-f-recv",
                    "wanted_revision": "wrev-recv",
                    "delivery_mode": "preview_512",
                    "coordinate": { "day": "20261207", "stream": "photos", "segment": "seg-1" },
                    "received_at": "2026-12-10T10:00:00Z",
                    "candidate_revision": "rev-1"
                },
                "f-def": {
                    "kind": "non_copy",
                    "status": "gone",
                    "cid": cid,
                    "wanted_revision": "wrev-old",
                    "at": "2026-12-10T10:00:00Z"
                }
            }
        });
        fs::write(&wanted_path, serde_json::to_vec(&seed_wanted).unwrap()).unwrap();

        // Defensive NonCopy(Gone) is skipped by leasing and excluded from waiting_on_device
        // (only f-a, f-b, f-leased, f-wait, plus seeded Keep+OthersNoFaceMatch f-noface = 5;
        // f-noise is noise_dropped, f-recv is pending_analysis, and f-def is Gone).
        let status_initial =
            folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
        assert_eq!(status_initial.counts.pending_analysis, 1);
        assert_eq!(status_initial.counts.waiting_on_device, 5);
        let lease_initial =
            lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), now, store.as_ref())
                .unwrap();
        let mut leased_ids: Vec<&str> = lease_initial
            .wanted
            .iter()
            .map(|w| w.candidate_id.as_str())
            .collect();
        leased_ids.sort_unstable();
        assert_eq!(leased_ids, vec!["f-a", "f-b", "f-leased", "f-wait"]);

        // Report `f-b` Gone via mark_folder_non_copy and `f-wait` CloudWaiting.
        let wrev_b = lease_initial
            .wanted
            .iter()
            .find(|w| w.candidate_id == "f-b")
            .unwrap()
            .wanted_revision
            .clone();
        let wrev_wait = lease_initial
            .wanted
            .iter()
            .find(|w| w.candidate_id == "f-wait")
            .unwrap()
            .wanted_revision
            .clone();
        assert_eq!(
            mark_folder_non_copy(
                journal,
                cid,
                &WantedNonCopyReport {
                    collection: col.clone(),
                    candidate_id: "f-b".to_owned(),
                    submitter_local_id: Some("f-b".to_owned()),
                    wanted_revision: wrev_b,
                    status: WantedNonCopyStatus::Gone,
                    detail: None,
                    current_revision: None,
                },
            )
            .unwrap(),
            "gone"
        );
        assert_eq!(
            mark_folder_non_copy(
                journal,
                cid,
                &WantedNonCopyReport {
                    collection: col.clone(),
                    candidate_id: "f-wait".to_owned(),
                    submitter_local_id: Some("f-wait".to_owned()),
                    wanted_revision: wrev_wait,
                    status: WantedNonCopyStatus::CloudWaiting,
                    detail: None,
                    current_revision: None,
                },
            )
            .unwrap(),
            "cloud_waiting"
        );

        // Remove `f-a`, `f-noise`, `f-noface` in folder_scan_changes (Origin 1 + negative verdict survival).
        folder_scan_changes(
            journal,
            cid,
            folder_id,
            Vec::new(),
            vec![
                "f-a".to_owned(),
                "f-noise".to_owned(),
                "f-noface".to_owned(),
            ],
            Some(true),
            Some("authorized"),
            None,
            None,
            store.as_ref(),
        )
        .unwrap();
        let raw_after_rem: Value =
            serde_json::from_slice(&fs::read(&wanted_path).unwrap()).unwrap();
        assert_eq!(raw_after_rem["items"]["f-a"]["kind"], "gone");
        assert_eq!(raw_after_rem["items"]["f-noise"]["kind"], "noise_dropped");
        assert_eq!(
            raw_after_rem["items"]["f-noface"]["kind"],
            "others_no_face_match"
        );

        // Unrelated delta + hidden re-add must NOT clear `f-b`'s Gone, and same-revision
        // delta for `f-leased`/`f-wait`/`f-recv` must preserve those statuses.
        let item_other = folder_item("f-other", "o.jpg", "2026-12-09T10:00:00Z", "rev-1");
        let mut hidden_b = item_b.clone();
        hidden_b.hidden = true;
        folder_scan_changes(
            journal,
            cid,
            folder_id,
            vec![
                item_other.clone(),
                hidden_b,
                item_leased.clone(),
                item_wait.clone(),
                item_recv.clone(),
            ],
            Vec::new(),
            Some(false),
            Some("authorized"),
            None,
            None,
            store.as_ref(),
        )
        .unwrap();
        let raw_after_unrel: Value =
            serde_json::from_slice(&fs::read(&wanted_path).unwrap()).unwrap();
        assert_eq!(raw_after_unrel["items"]["f-b"]["kind"], "gone");
        assert_eq!(raw_after_unrel["items"]["f-leased"]["kind"], "leased");
        assert_eq!(raw_after_unrel["items"]["f-wait"]["kind"], "non_copy");
        assert_eq!(raw_after_unrel["items"]["f-recv"]["kind"], "received");
        let lease_unrel =
            lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), now, store.as_ref())
                .unwrap();
        assert_eq!(
            lease_unrel
                .wanted
                .iter()
                .map(|w| w.candidate_id.as_str())
                .collect::<Vec<_>>(),
            vec!["f-other"]
        );

        // Restore `f-a` (Origin 1), re-send `f-b` (Origin 2, same revision), re-send `f-def`
        // (defensive NonCopy::Gone), and verify waiting_on_device rises from 3 to 6.
        let status_before_restore =
            folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
        assert_eq!(status_before_restore.counts.waiting_on_device, 3);
        let (_, status_restored) = folder_scan_changes(
            journal,
            cid,
            folder_id,
            vec![item_a.clone(), item_b.clone(), item_def_gone.clone()],
            Vec::new(),
            Some(false),
            Some("authorized"),
            None,
            None,
            store.as_ref(),
        )
        .unwrap();
        // Waiting: f-a, f-b, f-def, f-leased, f-wait, f-other (6); f-recv is pending_analysis.
        assert_eq!(status_restored.counts.waiting_on_device, 6);
        // Restore `f-noise` and `f-noface` as well; neither may be re-leased.
        folder_scan_changes(
            journal,
            cid,
            folder_id,
            vec![item_noise.clone(), item_noface.clone()],
            Vec::new(),
            Some(false),
            Some("authorized"),
            None,
            None,
            store.as_ref(),
        )
        .unwrap();
        let lease_restored =
            lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), now, store.as_ref())
                .unwrap();
        let mut restored_ids: Vec<&str> = lease_restored
            .wanted
            .iter()
            .map(|w| w.candidate_id.as_str())
            .collect();
        restored_ids.sort_unstable();
        assert_eq!(restored_ids, vec!["f-a", "f-b", "f-def"]);

        // Now mark `f-b` Gone again and verify `folder_scan_finish` clears it while
        // preserving `f-leased`, `f-wait`, `f-recv`, `f-noise`, and `f-noface`.
        let wrev_b2 = lease_restored
            .wanted
            .iter()
            .find(|w| w.candidate_id == "f-b")
            .unwrap()
            .wanted_revision
            .clone();
        assert_eq!(
            mark_folder_non_copy(
                journal,
                cid,
                &WantedNonCopyReport {
                    collection: col.clone(),
                    candidate_id: "f-b".to_owned(),
                    submitter_local_id: Some("f-b".to_owned()),
                    wanted_revision: wrev_b2,
                    status: WantedNonCopyStatus::Gone,
                    detail: None,
                    current_revision: None,
                },
            )
            .unwrap(),
            "gone"
        );
        let status_before_finish =
            folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
        scan_and_configure_folder(
            journal,
            cid,
            folder_id,
            "scan-2",
            vec![
                item_a,
                item_b,
                item_def_gone,
                item_noise,
                item_noface,
                item_leased,
                item_wait,
                item_recv,
                item_other,
            ],
            false,
        );
        let raw_after_finish: Value =
            serde_json::from_slice(&fs::read(&wanted_path).unwrap()).unwrap();
        assert!(raw_after_finish["items"].get("f-b").is_none());
        assert_eq!(raw_after_finish["items"]["f-leased"]["kind"], "leased");
        assert_eq!(raw_after_finish["items"]["f-wait"]["kind"], "non_copy");
        assert_eq!(raw_after_finish["items"]["f-recv"]["kind"], "received");
        assert_eq!(
            raw_after_finish["items"]["f-noise"]["kind"],
            "noise_dropped"
        );
        assert_eq!(
            raw_after_finish["items"]["f-noface"]["kind"],
            "others_no_face_match"
        );
        let status_after_finish =
            folder_collection_status_at(journal, &col, store.as_ref(), now).unwrap();
        assert_eq!(
            status_after_finish.counts.waiting_on_device,
            status_before_finish.counts.waiting_on_device + 1
        );
        let lease_after_finish =
            lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), now, store.as_ref())
                .unwrap();
        assert_eq!(
            lease_after_finish
                .wanted
                .iter()
                .map(|w| w.candidate_id.as_str())
                .collect::<Vec<_>>(),
            vec!["f-b"]
        );
    }

    // 2. Non-primary library collection: mark_library_collection_non_copy("gone") + defensive
    //    NonCopy(Gone) -> unaffected by unrelated/hidden/contract-rejected calls, cleared by
    //    both `library_collection_scan_changes` and `library_collection_scan_finish`.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let store = default_photo_receipt_store(journal);
        let cid = "sha256:lib-col-device";
        let col = PhotoCollectionRef::Library {
            collection_id: "secondary-lib".to_owned(),
            provider: "apple_photos".to_owned(),
        };

        let row_1 = row_with_cloud(
            "lib-1",
            Some("C-LIB-1"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let row_def = row_with_cloud(
            "lib-def",
            Some("C-LIB-DEF"),
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );

        library_collection_scan_start(
            journal,
            &col,
            cid,
            "Secondary",
            "ios",
            "authorized",
            2,
            std_catalog(),
            true,
            Some("lib-scan-1"),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        library_collection_scan_batch(
            journal,
            &col,
            cid,
            0,
            vec![row_1.clone(), row_def.clone()],
            Some(2),
            Some("lib-scan-1"),
        )
        .unwrap();
        library_collection_scan_finish(
            journal,
            &col,
            cid,
            Some(2),
            None,
            Some("authorized"),
            Some(0),
            Some("lib-scan-1"),
        )
        .unwrap();
        library_collection_choose_range(journal, &col, &RangeSpec::Preset("all".to_owned()))
            .unwrap();

        // Seed defensive NonCopy(Gone) on `lib-def` -> skipped by lease_library_collection_wanted.
        let wanted_path = collection_root(journal, &col).join("wanted/state.json");
        fs::create_dir_all(wanted_path.parent().unwrap()).unwrap();
        fs::write(
            &wanted_path,
            serde_json::to_vec(&json!({
                "schema": 1,
                "items": {
                    "lib-def": {
                        "kind": "non_copy",
                        "status": "gone",
                        "cid": cid,
                        "wanted_revision": "wrev-old",
                        "at": "2026-12-10T10:00:00Z"
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let first_lease =
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref()).unwrap();
        assert_eq!(
            first_lease
                .wanted
                .iter()
                .map(|w| w.asset_id.as_str())
                .collect::<Vec<_>>(),
            vec!["lib-1"]
        );
        assert_eq!(
            mark_library_collection_non_copy(journal, &col, cid, "lib-1", "gone").unwrap(),
            "gone"
        );
        assert!(
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref())
                .unwrap()
                .wanted
                .is_empty()
        );

        // Unrelated delta, hidden re-add, and contract-rejected delta leave Gone intact.
        let row_other = row_with_cloud(
            "lib-other",
            Some("C-LIB-OTHER"),
            "2026-12-03T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        );
        let mut hidden_1 = row_1.clone();
        hidden_1.hidden = true;
        library_collection_scan_changes(
            journal,
            &col,
            cid,
            vec![row_other.clone(), hidden_1],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        let after_unrel =
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref()).unwrap();
        assert_eq!(
            after_unrel
                .wanted
                .iter()
                .map(|w| w.asset_id.as_str())
                .collect::<Vec<_>>(),
            vec!["lib-other"]
        );

        let bad_catalog = vec![SmartAlbumCatalogEntry {
            id: "sa-recents".to_owned(),
            subtype: SMART_RECENTS,
            title: Some("Recents".to_owned()),
            count: 2,
        }];
        assert!(
            library_collection_scan_changes(
                journal,
                &col,
                cid,
                vec![row_1.clone()],
                Vec::new(),
                Some(bad_catalog.clone()),
                Some("authorized"),
                Some(0),
                Some(27),
                Some("ios"),
            )
            .is_err()
        );
        assert!(
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref())
                .unwrap()
                .wanted
                .is_empty()
        );

        // Delta re-add clears both `lib-1` (Gone) and `lib-def` (defensive NonCopy::Gone).
        library_collection_scan_changes(
            journal,
            &col,
            cid,
            vec![row_1.clone(), row_def.clone()],
            Vec::new(),
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        let after_delta =
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref()).unwrap();
        let mut delta_ids: Vec<&str> = after_delta
            .wanted
            .iter()
            .map(|w| w.asset_id.as_str())
            .collect();
        delta_ids.sort_unstable();
        assert_eq!(delta_ids, vec!["lib-1", "lib-def"]);

        // Mark `lib-1` Gone again; verify contract-rejected `library_collection_scan_finish`
        // leaves Gone intact, then valid `library_collection_scan_finish` clears it.
        assert_eq!(
            mark_library_collection_non_copy(journal, &col, cid, "lib-1", "gone").unwrap(),
            "gone"
        );
        library_collection_scan_start(
            journal,
            &col,
            cid,
            "Secondary",
            "ios",
            "authorized",
            1,
            std_catalog(),
            true,
            Some("lib-scan-bad"),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        // Overwrite smart_albums.json with a broken catalog so select_library_rows_with_options fails.
        fs::write(
            collection_root(journal, &col).join("scan/smart_albums.json"),
            serde_json::to_vec(&bad_catalog).unwrap(),
        )
        .unwrap();
        library_collection_scan_batch(
            journal,
            &col,
            cid,
            0,
            vec![row_1.clone()],
            Some(1),
            Some("lib-scan-bad"),
        )
        .unwrap();
        assert!(
            library_collection_scan_finish(
                journal,
                &col,
                cid,
                Some(1),
                None,
                Some("authorized"),
                Some(0),
                Some("lib-scan-bad"),
            )
            .is_err()
        );
        let raw_after_bad_finish: Value =
            serde_json::from_slice(&fs::read(&wanted_path).unwrap()).unwrap();
        assert_eq!(raw_after_bad_finish["items"]["lib-1"]["kind"], "gone");

        // Valid full scan finish clears `lib-1` Gone and makes it leasable again.
        library_collection_scan_start(
            journal,
            &col,
            cid,
            "Secondary",
            "ios",
            "authorized",
            2,
            std_catalog(),
            true,
            Some("lib-scan-good"),
            Some(27),
            Some("ios"),
        )
        .unwrap();
        library_collection_scan_batch(
            journal,
            &col,
            cid,
            0,
            vec![row_1, row_def, row_other],
            Some(3),
            Some("lib-scan-good"),
        )
        .unwrap();
        library_collection_scan_finish(
            journal,
            &col,
            cid,
            Some(3),
            None,
            Some("authorized"),
            Some(0),
            Some("lib-scan-good"),
        )
        .unwrap();
        let after_good_finish =
            lease_library_collection_wanted(journal, &col, cid, 10, store.as_ref()).unwrap();
        assert_eq!(
            after_good_finish
                .wanted
                .iter()
                .map(|w| w.asset_id.as_str())
                .collect::<Vec<_>>(),
            vec!["lib-1"]
        );
    }
}

#[test]
fn interrupted_folder_delta_retains_tail_and_enrollment() {
    for after in [1, usize::MAX] {
        let tmp = init_folder_journal();
        let journal = tmp.path();
        let cid = "sha256:folder-restart";
        let fid = "camera";
        let col = PhotoCollectionRef::Folder {
            device_cid: cid.into(),
            folder_id: fid.into(),
        };
        let store = default_photo_receipt_store(journal);
        let items = (0..1001)
            .map(|i| {
                folder_item(
                    &format!("p{i:04}"),
                    &format!("{i}.jpg"),
                    "2026-12-01T10:00:00Z",
                    "one",
                )
            })
            .collect();
        scan_and_configure_folder(journal, cid, fid, "initial", items, true);
        let base = collection_root(journal, &col);
        let path = base.join("state.json");
        let mut state: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        state["keep_originals"] = json!(true);
        fs::write(&path, serde_json::to_vec(&state).unwrap()).unwrap();
        let apply = || {
            folder_scan_changes(
                journal,
                cid,
                fid,
                vec![folder_item(
                    "added",
                    "new.jpg",
                    "2020-01-01T00:00:00Z",
                    "two",
                )],
                vec![],
                Some(true),
                None,
                None,
                None,
                store.as_ref(),
            )
        };
        FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(Some(after)));
        let failed = apply();
        FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(None));
        assert!(failed.is_err());
        assert!(
            folder_collection_status_at(journal, &col, store.as_ref(), Timestamp::now()).is_err()
        );
        lease_folder_wanted_at(journal, cid, fid, 1, None, Timestamp::now(), store.as_ref())
            .unwrap();
        apply().unwrap();
        let state: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
        assert_eq!(state["scan_items_checked"], 1002);
        for key in ["prospective_arrival_ids", "prospective_original_ids"] {
            assert!(state[key].as_array().unwrap().contains(&json!("added")));
        }
        let tail = fs::read_to_string(base.join("scan/batch-000001.json")).unwrap();
        assert!(tail.contains("p1000"));
        fs::remove_file(base.join("scan/batch-000001.json")).unwrap();
        assert!(apply().is_err());
    }
}

#[test]
fn interrupted_date_edit_rebuilds_even_when_replayed_rows_match() {
    let tmp = tempfile::tempdir().unwrap();
    let journal = tmp.path();
    let cid = "sha256:phone-date";
    let make = |date| {
        row_with_cloud(
            "photo",
            Some("cloud"),
            date,
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )
    };
    finish_device_scan(
        journal,
        cid,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![make("2026-12-01T00:00:00Z")],
    );
    choose_range(
        journal,
        &RangeSpec::Custom {
            since: "2026-01-01".into(),
            until: None,
        },
    )
    .unwrap();
    let changed = "2020-01-01T00:00:00Z";
    let apply = || {
        scan_changes(
            journal,
            cid,
            vec![make(changed)],
            vec![],
            Some(std_catalog()),
            Some("authorized"),
            Some(0),
        )
    };
    FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(Some(usize::MAX)));
    let failed = apply();
    FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(None));
    assert!(failed.is_err());
    assert!(
        lease_wanted_at(journal, cid, 5, None, ts("2026-12-10T12:00:00Z"))
            .unwrap()
            .wanted
            .is_empty()
    );
    assert_eq!(
        load_decisions(journal).unwrap()[0].captured_at.as_deref(),
        Some(changed)
    );
    let fingerprint = || {
        crate::holding::file_fingerprint(&holding_root(journal).join("selection/decisions.json"))
            .unwrap()
            .unwrap()
    };
    let before = fingerprint();
    apply().unwrap();
    assert_eq!(fingerprint(), before);

    FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(Some(usize::MAX)));
    let failed = scan_changes(
        journal,
        cid,
        vec![row_with_cloud(
            "second",
            Some("other"),
            "2026-12-02T00:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
        vec![],
        Some(std_catalog()),
        Some("limited"),
        Some(2),
    );
    FAIL_GENERATION_AFTER_BATCHES.with(|cut| cut.set(None));
    assert!(failed.is_err());
    let batch = device_scan_dir(journal, cid).join("batch-000000.json");
    let data = fs::read(&batch).unwrap();
    fs::remove_file(&batch).unwrap();
    let lease = || lease_wanted_at(journal, cid, 5, None, ts("2026-12-10T12:05:00Z"));
    assert!(lease().is_err());
    fs::write(&batch, data).unwrap();
    assert!(lease().unwrap().wanted.is_empty());
    let state = crate::holding::load_holding_state(journal).unwrap();
    assert_eq!(state.scan_items_checked, 2);
    assert!(state.attention_reason.is_some());
}
