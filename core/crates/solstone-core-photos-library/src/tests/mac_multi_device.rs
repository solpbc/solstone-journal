// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! M1 multi-device Apple Photo Library holding-area tests (D1–D7):
//! per-device scan storage, opaque `cloud_id` union across mixed OS modes,
//! alias-based lease routing, immediate `"gone"` release, unpair cleanup,
//! isolated `scan/changes` removals, per-device `attention_reason`,
//! multi-device `icloud_waiting` exponential backoff, legacy flat upgrade,
//! pending-Sense survival, and isolation beside a watched folder collection.

use super::*;
use crate::holding::{
    WantedAssetStatus, lease_wanted_at, load_decisions, load_wanted_state, mark_wanted_non_copy_at,
};
use crate::types::SelectionSummary;
use jiff::{SignedDuration, Timestamp};
use serde_json::json;
use solstone_core_format::content::LIBRARY_PHOTO_RAW;
use solstone_core_format::photo_collection::{
    CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance, CloudAvailability,
    FolderInterpretation, FolderOriginSignal, FolderPhotoCandidate, PhotoCollectionRef,
};

fn row_with_cloud(
    id: &str,
    cloud_id: Option<&str>,
    captured_at: &str,
    smart_subtypes: &[i64],
) -> ScanAssetRow {
    let mut r = make_row(id, captured_at, smart_subtypes);
    r.cloud_id = cloud_id.map(str::to_owned);
    r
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

#[test]
fn d1_mac_capable_device_kind_recorded_and_empty_kind_defaults_to_iphone() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();

    assert!(
        record_capable_device(journal, "sha256:mac-1", Some("Studio Mac"), Some("mac")).unwrap()
    );
    assert!(
        record_capable_device(journal, "sha256:phone-1", Some("iPhone"), Some("iphone")).unwrap()
    );
    assert!(record_capable_device(journal, "sha256:pad-1", Some("iPad"), Some("ipad")).unwrap());
    assert!(!record_capable_device(journal, "sha256:linux-1", Some("Box"), Some("linux")).unwrap());
    assert_eq!(
        capable_device_kinds(journal),
        vec!["iphone".to_owned(), "ipad".to_owned(), "mac".to_owned()]
    );

    // Empty device_kind preserves legacy iPhone default in devices.json.
    update_device_status(
        journal,
        "sha256:legacy-phone",
        Some("Old Phone"),
        Some(""),
        Some("authorized"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
    let dash = dashboard_state(journal).unwrap();
    let legacy = dash
        .devices
        .iter()
        .find(|d| d.cid == "sha256:legacy-phone")
        .unwrap();
    assert_eq!(legacy.kind, "iphone");
    assert_eq!(
        dash.capable_device_kinds,
        vec!["iphone".to_owned(), "ipad".to_owned(), "mac".to_owned()]
    );
}

#[test]
fn d2_d3_mixed_os_iphone27_and_mac15_union_prefers_higher_fidelity_and_dedupes_receipts() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:iphone27";
    let cid_mac = "sha256:mac15";

    // iPhone 27 (CapturedByMe):
    // - shared-own (C-OWN): Captured by Me -> Keep
    // - shared-saved (C-SAVED): Recently Saved -> LeftOut
    // - phone-only: no cloud_id -> Keep
    finish_device_scan(
        journal,
        cid_phone,
        "iPhone 27",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "ios-own-1",
                Some("C-OWN"),
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "ios-saved-1",
                Some("C-SAVED"),
                "2026-12-02T12:00:00Z",
                &[SMART_RECENTS, SMART_RECENTLY_SAVED],
            ),
            row_with_cloud(
                "ios-only-1",
                None,
                "2026-12-03T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Mac 15 (RecentsOnly — lacks both 1000000220 and 1000000218!):
    // - mac-own-1 (C-OWN): joins with ios-own-1 (no double count!)
    // - mac-saved-1 (C-SAVED): joins with ios-saved-1; iPhone 27's Saved (LeftOut) MUST win!
    // - mac-only-1 (separate local-only photo): kept via Mac 15 RecentsOnly!
    let summary = finish_device_scan(
        journal,
        cid_mac,
        "MacBook 15",
        "mac",
        Some(15),
        Some("macos"),
        recents_only_catalog(),
        vec![
            row_with_cloud(
                "mac-own-1",
                Some("C-OWN"),
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS],
            ),
            row_with_cloud(
                "mac-saved-1",
                Some("C-SAVED"),
                "2026-12-02T12:00:00Z",
                &[SMART_RECENTS],
            ),
            row_with_cloud(
                "mac-only-1",
                Some("mac-local-uuid:001:AAAA"),
                "2026-12-04T12:00:00Z",
                &[SMART_RECENTS],
            ),
        ],
    );

    // 4 distinct assets total (C-OWN, C-SAVED, ios-only-1, mac-only-1): 3 kept, 1 left out.
    assert_eq!(summary.total_assets, 4);
    assert_eq!(summary.kept, 3);
    assert_eq!(summary.left_out, 1);

    let decisions = load_decisions(journal).unwrap();
    let saved_dec = decisions
        .iter()
        .find(|d| d.cloud_id.as_deref() == Some("C-SAVED"))
        .unwrap();
    assert_eq!(saved_dec.decision, DecisionKind::LeftOut);
    assert!(saved_dec.in_saved);

    // Both devices' isolated scan directories persist on disk.
    assert!(
        device_scan_dir(journal, cid_phone)
            .join("batch-000000.json")
            .is_file()
    );
    assert!(
        device_scan_dir(journal, cid_mac)
            .join("batch-000000.json")
            .is_file()
    );

    // Mac receives ONLY its own assets using Mac's own local IDs; shared C-OWN has can_report_gone=false,
    // exclusive mac-only-1 has can_report_gone=true.
    let mac_lease = lease_wanted(journal, cid_mac, 10, None).unwrap();
    assert_eq!(mac_lease.wanted.len(), 2);
    let mac_only_item = mac_lease
        .wanted
        .iter()
        .find(|w| w.asset_id == "mac-only-1")
        .expect("mac-only-1 leased to mac");
    assert!(mac_only_item.can_report_gone);
    let mac_shared_item = mac_lease
        .wanted
        .iter()
        .find(|w| w.asset_id == "mac-own-1")
        .expect("mac-own-1 leased to mac with mac local id");
    assert!(!mac_shared_item.can_report_gone);
    assert_eq!(mac_shared_item.cloud_id.as_deref(), Some("C-OWN"));

    // Mac delivers C-OWN using `mac-own-1`; iPhone replaying `ios-own-1` with C-OWN hits duplicate receipt!
    let jpg = distinct_jpeg(11);
    let CopyIngestOutcome::Received {
        receipt_id: first_id,
        duplicate: false,
        ..
    } = receive_photo_copy(journal, cid_mac, "mac-own-1", Some("C-OWN"), &jpg, None).unwrap()
    else {
        panic!("expected fresh receipt from mac");
    };
    let CopyIngestOutcome::Received {
        receipt_id: replay_id,
        duplicate: true,
        ..
    } = receive_photo_copy(journal, cid_phone, "ios-own-1", Some("C-OWN"), &jpg, None).unwrap()
    else {
        panic!("expected duplicate receipt from iphone");
    };
    assert_eq!(first_id, replay_id);

    // Deleting SQLite cache and rebuilding from plain JSON produces identical decisions_sha256.
    fs::remove_file(sqlite_cache_path(journal)).unwrap();
    let rebuilt = rebuild_from_plain_json(journal).unwrap();
    assert_eq!(rebuilt.summary.decisions_sha256, summary.decisions_sha256);

    // Highest valid scan mode remains CapturedByMe owned by iPhone 27.
    let raw_state: serde_json::Value =
        serde_json::from_slice(&fs::read(holding_root(journal).join("state.json")).unwrap())
            .unwrap();
    assert_eq!(raw_state["last_valid_scan_cid"], cid_phone);
    assert_eq!(raw_state["last_valid_scan_mode"], "captured_by_me");
}

#[test]
fn d2_d3_pending_sense_received_survives_canonical_id_swap_when_higher_fidelity_device_joins() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_mac = "sha256:mac26";
    let cid_phone = "sha256:iphone27";

    // Mac 26 (RecentsMinusSaved) scans first and uploads a pending-Sense copy under `mac-local-1`.
    finish_device_scan(
        journal,
        cid_mac,
        "Mac 26",
        "mac",
        Some(26),
        Some("macos"),
        ios26_catalog(),
        vec![row_with_cloud(
            "mac-local-1",
            Some("CLOUD-SWAP-1"),
            "2026-12-01T15:00:00Z",
            &[SMART_RECENTS],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    let jpg = distinct_jpeg(22);
    let CopyIngestOutcome::Received {
        day,
        segment,
        duplicate: false,
        ..
    } = receive_photo_copy(
        journal,
        cid_mac,
        "mac-local-1",
        Some("CLOUD-SWAP-1"),
        &jpg,
        None,
    )
    .unwrap()
    else {
        panic!("expected pending raw receipt");
    };
    let seg_dir = journal
        .join("chronicle")
        .join(&day)
        .join(PHOTOS_SOURCE)
        .join(&segment);
    assert!(seg_dir.join(LIBRARY_PHOTO_RAW).is_file());

    // iPhone 27 (CapturedByMe) later joins with `ios-local-1` on the same `CLOUD-SWAP-1`.
    // Canonical ID swaps from `mac-local-1` -> `ios-local-1`.
    finish_device_scan(
        journal,
        cid_phone,
        "iPhone 27",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "ios-local-1",
            Some("CLOUD-SWAP-1"),
            "2026-12-01T15:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    let decisions = load_decisions(journal).unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].id, "ios-local-1");

    // Pending-Sense copy MUST NOT be cancelled as selection_changed and must land cleanly!
    assert!(seg_dir.join(LIBRARY_PHOTO_RAW).is_file());
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-swap", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &seg_dir.join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );
    assert!(read_photo_observation(&seg_dir).is_some());

    // Neither device should be re-asked for CLOUD-SWAP-1 after landing.
    assert!(
        lease_wanted(journal, cid_phone, 10, None)
            .unwrap()
            .wanted
            .is_empty()
    );
    assert!(
        lease_wanted(journal, cid_mac, 10, None)
            .unwrap()
            .wanted
            .is_empty()
    );
}

#[test]
fn d3_d4_disjoint_non_icloud_libraries_opaque_colon_cloud_ids_and_colliding_local_ids() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_a = "sha256:iphone-local";
    let cid_b = "sha256:mac-local";

    // Identical base64 suffix after `:001:`, distinct local UUID prefix -> MUST remain distinct!
    // Also identical local_id `DUP-LOCAL` with `cloud_id: None` -> MUST NOT merge on local ID!
    finish_device_scan(
        journal,
        cid_a,
        "iPhone Local",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "ios-colon-1",
                Some("11111111-1111-1111-1111-111111111111:001:SAMEFINGERPRINT=="),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    let summary = finish_device_scan(
        journal,
        cid_b,
        "Mac Local",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![
            row_with_cloud(
                "mac-colon-1",
                Some("22222222-2222-2222-2222-222222222222:001:SAMEFINGERPRINT=="),
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-04T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    assert_eq!(summary.total_assets, 4);
    assert_eq!(summary.kept, 4);

    // Mac receives ONLY its 2 local IDs (both with can_report_gone = true).
    let mac_page = lease_wanted(journal, cid_b, 10, None).unwrap();
    let mac_ids: Vec<&str> = mac_page
        .wanted
        .iter()
        .map(|w| w.asset_id.as_str())
        .collect();
    assert_eq!(mac_ids, vec!["DUP-LOCAL", "mac-colon-1"]);
    assert!(mac_page.wanted.iter().all(|w| w.can_report_gone));
    assert_eq!(mac_page.remaining, 0);

    // iPhone receives ONLY its 2 local IDs (both with can_report_gone = true).
    let phone_page = lease_wanted(journal, cid_a, 10, None).unwrap();
    let phone_ids: Vec<&str> = phone_page
        .wanted
        .iter()
        .map(|w| w.asset_id.as_str())
        .collect();
    assert_eq!(phone_ids, vec!["DUP-LOCAL", "ios-colon-1"]);
    assert!(phone_page.wanted.iter().all(|w| w.can_report_gone));
    assert_eq!(phone_page.remaining, 0);

    // Both devices uploading `DUP-LOCAL` produce two distinct receipts!
    let r_mac =
        receive_photo_copy(journal, cid_b, "DUP-LOCAL", None, &distinct_jpeg(31), None).unwrap();
    let r_ios =
        receive_photo_copy(journal, cid_a, "DUP-LOCAL", None, &distinct_jpeg(32), None).unwrap();
    match (r_mac, r_ios) {
        (
            CopyIngestOutcome::Received {
                receipt_id: id_m,
                duplicate: false,
                ..
            },
            CopyIngestOutcome::Received {
                receipt_id: id_i,
                duplicate: false,
                ..
            },
        ) => assert_ne!(id_m, id_i),
        other => panic!("expected two distinct fresh receipts, got {other:?}"),
    }
}

#[test]
fn d5_non_sole_gone_releases_lease_immediately_and_promotes_when_all_holders_gone() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-g";
    let cid_mac = "sha256:mac-g";
    let t0: Timestamp = "2026-12-08T12:00:00Z".parse().unwrap();

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "p-shared",
            Some("C-GONE"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![row_with_cloud(
            "m-shared",
            Some("C-GONE"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Mac leases `m-shared` and reports "gone" -> returns "deferred" AND releases lease immediately!
    let mac_lease = lease_wanted_at(journal, cid_mac, 5, None, t0).unwrap();
    assert_eq!(mac_lease.wanted.len(), 1);
    assert_eq!(mac_lease.wanted[0].asset_id, "m-shared");
    assert!(!mac_lease.wanted[0].can_report_gone);
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_mac, "m-shared", "gone", t0).unwrap(),
        "deferred"
    );

    // Mac is skipped via not_present_on (no tight retry loop).
    assert!(
        lease_wanted_at(journal, cid_mac, 5, None, t0)
            .unwrap()
            .wanted
            .is_empty()
    );

    // iPhone claims IMMEDIATELY at t0 (no 300 s zombie lease!).
    let phone_lease = lease_wanted_at(journal, cid_phone, 5, None, t0).unwrap();
    assert_eq!(phone_lease.wanted.len(), 1);
    assert_eq!(phone_lease.wanted[0].asset_id, "p-shared");

    // Re-scanning on Mac clears Mac's not_present_on entry (verify on a second asset or before iPhone goes gone).
    let st_mid = load_wanted_state(journal).unwrap();
    assert!(st_mid.not_present_on.values().any(|s| s.contains(cid_mac)));

    // Once iPhone (the last remaining holder) ALSO reports "gone", status promotes to global Gone!
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_phone, "p-shared", "gone", t0).unwrap(),
        "gone"
    );
    let st_end = load_wanted_state(journal).unwrap();
    assert!(matches!(
        st_end.assets.get("p-shared"),
        Some(WantedAssetStatus::Gone { .. })
    ));
    assert!(st_end.not_present_on.is_empty());
}

#[test]
fn d5_unpair_prunes_holding_device_and_restores_can_report_gone_on_survivor() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-keep";
    let cid_mac = "sha256:mac-unpair";
    write_authorized_clients(journal, &[cid_phone, cid_mac]);

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "p-1",
            Some("C-1"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![
            row_with_cloud(
                "m-1",
                Some("C-1"),
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "m-exclusive",
                None,
                "2026-12-02T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Mac holds an active lease on C-1 before unpair, and can_report_gone is false.
    let leased = lease_wanted(journal, cid_mac, 10, None).unwrap();
    assert_eq!(leased.wanted.len(), 2);
    assert!(
        !leased
            .wanted
            .iter()
            .find(|w| w.asset_id == "m-1")
            .unwrap()
            .can_report_gone
    );

    // Unpair Mac: prune authorization + holding device.
    write_authorized_clients(journal, &[cid_phone]);
    assert!(remove_unpaired_holding_device(journal, cid_mac).unwrap());
    assert!(!device_scan_dir(journal, cid_mac).exists());

    let dash = dashboard_state(journal).unwrap();
    assert_eq!(dash.devices.len(), 1);
    assert_eq!(dash.devices[0].cid, cid_phone);
    // Mac-exclusive asset was dropped; shared C-1 survives.
    let decisions = load_decisions(journal).unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].id, "p-1");

    // Mac's active lease on C-1 was released immediately and iPhone is now sole holder -> can_report_gone=true!
    let survivor = lease_wanted(journal, cid_phone, 10, None).unwrap();
    assert_eq!(survivor.wanted.len(), 1);
    assert_eq!(survivor.wanted[0].asset_id, "p-1");
    assert!(survivor.wanted[0].can_report_gone);
}

#[test]
fn d6_scan_changes_removed_id_on_mac_preserves_iphone_copy_and_pending_received() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-d6";
    let cid_mac = "sha256:mac-d6";

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "p-shared",
            Some("C-D6"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![
            row_with_cloud(
                "m-shared",
                Some("C-D6"),
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "m-only",
                None,
                "2026-12-02T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // iPhone submits a pending Received copy for C-D6.
    let CopyIngestOutcome::Received { day, segment, .. } = receive_photo_copy(
        journal,
        cid_phone,
        "p-shared",
        Some("C-D6"),
        &distinct_jpeg(41),
        None,
    )
    .unwrap() else {
        panic!("expected received");
    };
    let raw_file = journal
        .join("chronicle")
        .join(&day)
        .join(PHOTOS_SOURCE)
        .join(&segment)
        .join(LIBRARY_PHOTO_RAW);
    assert!(raw_file.is_file());

    // Mac removes BOTH `m-shared` (still on iPhone!) and `m-only` (Mac-exclusive).
    scan_changes_with_client(
        journal,
        cid_mac,
        Vec::new(),
        vec!["m-shared".to_owned(), "m-only".to_owned()],
        Some(std_catalog()),
        Some("authorized"),
        Some(0),
        Some(27),
        Some("macos"),
    )
    .unwrap();

    // iPhone's shared asset & pending Received copy MUST survive untouched; `m-only` becomes Gone!
    assert!(raw_file.is_file());
    let wanted = load_wanted_state(journal).unwrap();
    assert!(matches!(
        wanted.assets.get("p-shared"),
        Some(WantedAssetStatus::Received { .. })
    ));
    assert!(matches!(
        wanted.assets.get("m-only"),
        Some(WantedAssetStatus::Gone { .. })
    ));
    let decisions = load_decisions(journal).unwrap();
    assert_eq!(decisions.len(), 1);
    assert_eq!(decisions[0].id, "p-shared");
}

#[test]
fn d7_per_device_attention_isolates_healthy_sibling_and_survives_heartbeats() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-d7";
    let cid_mac = "sha256:mac-d7";

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "p-1",
            None,
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![row_with_cloud(
            "m-1",
            None,
            "2026-12-02T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Mac revokes Photos permission -> sets mac.attention_reason & top-level attention.
    update_device_status(
        journal,
        cid_mac,
        Some("Mac"),
        Some("mac"),
        Some("denied"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
    assert!(photos_needs_attention(journal));

    // iPhone's authorized heartbeat MUST NOT wipe Mac's warning!
    update_device_status(
        journal,
        cid_phone,
        Some("iPhone"),
        Some("iphone"),
        Some("authorized"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
    let dash = dashboard_state(journal).unwrap();
    assert_eq!(dash.attention_reason.as_deref(), Some("access_off"));
    assert_eq!(
        dash.devices
            .iter()
            .find(|d| d.cid == cid_mac)
            .unwrap()
            .attention_reason
            .as_deref(),
        Some("access_off")
    );
    assert!(
        dash.devices
            .iter()
            .find(|d| d.cid == cid_phone)
            .unwrap()
            .attention_reason
            .is_none()
    );

    // Mac is blocked from leasing; healthy iPhone keeps leasing & uploading!
    assert!(
        lease_wanted(journal, cid_mac, 10, None)
            .unwrap()
            .wanted
            .is_empty()
    );
    let phone_lease = lease_wanted(journal, cid_phone, 10, None).unwrap();
    assert_eq!(phone_lease.wanted.len(), 1);
    assert_eq!(phone_lease.wanted[0].asset_id, "p-1");
    let CopyIngestOutcome::Received { day, segment, .. } =
        receive_photo_copy(journal, cid_phone, "p-1", None, &distinct_jpeg(51), None).unwrap()
    else {
        panic!("healthy iphone must keep delivering while mac has access_off");
    };
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-d7", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &journal
                .join("chronicle")
                .join(&day)
                .join(PHOTOS_SOURCE)
                .join(&segment)
                .join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );

    // Previously scanned Mac hitting a smart-album 422 sets mac.attention_reason without touching iPhone.
    let err = scan_start(
        journal,
        cid_mac,
        "Mac",
        "mac",
        "authorized",
        1,
        ios26_catalog(),
    )
    .unwrap_err();
    assert!(is_smart_album_contract_error(&err));
    let dash2 = dashboard_state(journal).unwrap();
    assert_eq!(
        dash2.attention_reason.as_deref(),
        Some("smart_album_contract_failed")
    );
    assert_eq!(
        dash2
            .devices
            .iter()
            .find(|d| d.cid == cid_mac)
            .unwrap()
            .attention_reason
            .as_deref(),
        Some("smart_album_contract_failed")
    );
    assert!(
        device_scan_dir(journal, cid_phone)
            .join("batch-000000.json")
            .is_file()
    );
}

#[test]
fn icloud_waiting_two_device_exponential_backoff_and_immediate_peer_failover() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_a = "sha256:iphone-ic";
    let cid_b = "sha256:mac-ic";

    finish_device_scan(
        journal,
        cid_a,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "a-1",
            Some("C-IC"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_b,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![row_with_cloud(
            "b-1",
            Some("C-IC"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    let mut now: Timestamp = "2026-12-08T10:00:00Z".parse().unwrap();
    let advance = |t: Timestamp, secs: i64| t.checked_add(SignedDuration::from_secs(secs)).unwrap();

    // Round 1 (300 s): A fails -> B is immediately eligible at t+0s!
    assert_eq!(
        lease_wanted_at(journal, cid_a, 5, None, now)
            .unwrap()
            .wanted
            .len(),
        1
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_a, "a-1", "icloud_waiting", now).unwrap(),
        "icloud_waiting"
    );
    assert!(
        lease_wanted_at(journal, cid_a, 5, None, now)
            .unwrap()
            .wanted
            .is_empty()
    );
    // B claims immediately with zero cooldown.
    assert_eq!(
        lease_wanted_at(journal, cid_b, 5, None, now)
            .unwrap()
            .wanted
            .len(),
        1
    );
    assert_eq!(
        mark_wanted_non_copy_at(journal, cid_b, "b-1", "icloud_waiting", now).unwrap(),
        "icloud_waiting"
    );
    // Both blocked at +299s, eligible at +300s.
    assert!(
        lease_wanted_at(journal, cid_a, 5, None, advance(now, 299))
            .unwrap()
            .wanted
            .is_empty()
    );
    assert!(
        lease_wanted_at(journal, cid_b, 5, None, advance(now, 299))
            .unwrap()
            .wanted
            .is_empty()
    );

    // Subsequent rounds step 900 s (15 m) -> 3600 s (1 h) -> 21600 s (6 h) -> capped at 21600 s.
    now = advance(now, 300);
    for expected_wait in [900i64, 3_600, 21_600, 21_600] {
        assert_eq!(
            lease_wanted_at(journal, cid_a, 5, None, now)
                .unwrap()
                .wanted
                .len(),
            1
        );
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid_a, "a-1", "icloud_waiting", now).unwrap(),
            "icloud_waiting"
        );
        assert_eq!(
            lease_wanted_at(journal, cid_b, 5, None, now)
                .unwrap()
                .wanted
                .len(),
            1
        );
        assert_eq!(
            mark_wanted_non_copy_at(journal, cid_b, "b-1", "icloud_waiting", now).unwrap(),
            "icloud_waiting"
        );
        assert!(
            lease_wanted_at(journal, cid_a, 5, None, advance(now, expected_wait - 1))
                .unwrap()
                .wanted
                .is_empty(),
            "cid_a should stay backed off before {expected_wait}s"
        );
        assert!(
            lease_wanted_at(journal, cid_b, 5, None, advance(now, expected_wait - 1))
                .unwrap()
                .wanted
                .is_empty(),
            "cid_b should stay backed off before {expected_wait}s"
        );
        now = advance(now, expected_wait);
    }
    assert_eq!(
        lease_wanted_at(journal, cid_a, 5, None, now)
            .unwrap()
            .wanted
            .len(),
        1
    );
}

#[test]
fn legacy_flat_scan_upgrades_without_rescan_when_mac_joins_chosen_range() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let root = holding_root(journal);
    for sub in ["scan", "selection", "wanted"] {
        fs::create_dir_all(root.join(sub)).unwrap();
    }
    let cid_phone = "sha256:legacy-iphone";
    let cid_mac = "sha256:new-mac";

    // Seed pre-M1 flat layout with already-chosen range.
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
            "last_valid_scan_cid": cid_phone,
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
                cid_phone: {
                    "cid": cid_phone,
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
            "rows": [row_with_cloud(
                "legacy-ios-1",
                Some("C-LEG"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME]
            )]
        }))
        .unwrap(),
    )
    .unwrap();

    // First verify rebuild works directly from legacy flat files without forced rescan.
    let initial = rebuild_from_plain_json(journal).unwrap();
    assert_eq!(initial.summary.kept, 1);

    // Mac starts scanning: dashboard MUST stay "on" (not regress to setting_up/scanning)
    // AND iPhone MUST keep leasing its committed scan while Mac stages!
    scan_start_with_client(
        journal,
        cid_mac,
        "Studio Mac",
        "mac",
        "authorized",
        1,
        ios26_catalog(),
        true,
        Some("mac-s1"),
        Some(26),
        Some("macos"),
    )
    .unwrap();
    assert!(!root.join("scan/batch-000000.json").exists());
    assert!(
        device_scan_dir(journal, cid_phone)
            .join("batch-000000.json")
            .is_file()
    );
    assert_eq!(dashboard_state(journal).unwrap().state, "on");
    let mid_phone = lease_wanted(journal, cid_phone, 5, None).unwrap();
    assert_eq!(mid_phone.wanted.len(), 1);
    assert_eq!(mid_phone.wanted[0].asset_id, "legacy-ios-1");
    assert!(
        lease_wanted(journal, cid_mac, 5, None)
            .unwrap()
            .wanted
            .is_empty()
    );

    // Mac finishes with one new Mac-only photo; chosen_range stays "all" with zero re-ask!
    scan_batch_for_attempt(
        journal,
        cid_mac,
        0,
        vec![row_with_cloud(
            "mac-new-1",
            None,
            "2026-12-05T10:00:00Z",
            &[SMART_RECENTS],
        )],
        Some(1),
        Some("mac-s1"),
    )
    .unwrap();
    let merged = scan_finish_for_attempt(
        journal,
        cid_mac,
        Some(1),
        None,
        Some("authorized"),
        Some(0),
        Some("mac-s1"),
    )
    .unwrap();
    assert_eq!(merged.kept, 2);
    let dash = dashboard_state(journal).unwrap();
    assert_eq!(dash.state, "on");
    assert_eq!(dash.choice.range.as_deref(), Some("all"));
    assert_eq!(dash.progress.waiting_on_phone, 2);

    // Mac leases ONLY its new photo; SQLite deletion + rebuild reproduces exact SHA-256.
    let mac_lease = lease_wanted(journal, cid_mac, 5, None).unwrap();
    assert_eq!(mac_lease.wanted.len(), 1);
    assert_eq!(mac_lease.wanted[0].asset_id, "mac-new-1");
    fs::remove_file(sqlite_cache_path(journal)).unwrap();
    assert_eq!(
        rebuild_from_plain_json(journal)
            .unwrap()
            .summary
            .decisions_sha256,
        merged.decisions_sha256
    );
}

#[test]
fn shared_apple_library_and_folder_collection_stay_isolated() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-iso";
    let cid_mac = "sha256:mac-iso";
    let cid_linux = "sha256:linux-iso";

    // Enable folder_photos alongside default Apple library.
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        r#"{"photos_library":{"enabled":true},"folder_photos":{"enabled":true}}"#,
    )
    .unwrap();

    // Two-device Apple library under config/photos-library/.
    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "ios-1",
            Some("C-ISO"),
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    finish_device_scan(
        journal,
        cid_mac,
        "Mac",
        "mac",
        Some(27),
        Some("macos"),
        std_catalog(),
        vec![
            row_with_cloud(
                "mac-1",
                Some("C-ISO"),
                "2026-12-01T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "mac-local",
                None,
                "2026-12-02T12:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Separate watched folder under config/photos-collections/.
    let folder_col = PhotoCollectionRef::Folder {
        device_cid: cid_linux.to_owned(),
        folder_id: "trips".to_owned(),
    };
    folder_scan_start(
        journal,
        cid_linux,
        FolderScanStartRequest {
            folder_id: "trips".to_owned(),
            scan_id: Some("f1".to_owned()),
            activate: true,
            display_name: Some("Trips".to_owned()),
            device_name: Some("Linux".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: 1,
            interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
            keep_originals: Some(false),
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    let cand = FolderPhotoCandidate {
        candidate_id: "ios-1".to_owned(), // intentionally reuses Apple local ID!
        item_id: "ios-1".to_owned(),
        relative_path: "trip.jpg".to_owned(),
        media_type: "photo".to_owned(),
        capture_time: CaptureTimeEvidence::ExactInstant {
            instant: "2026-12-03T12:00:00Z".to_owned(),
            recorded_offset_seconds: Some(0),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
        origin_signal: FolderOriginSignal::TrustedCameraFolder,
        availability: CloudAvailability::LocalAvailable,
        file_bytes: Some(1024),
        revision: Some("rev-1".to_owned()),
        ..FolderPhotoCandidate::default()
    };
    let store = default_photo_receipt_store(journal);
    folder_scan_batch(
        journal,
        cid_linux,
        "trips",
        Some("f1"),
        0,
        vec![cand],
        Some(1),
    )
    .unwrap();
    folder_scan_finish(
        journal,
        cid_linux,
        "trips",
        Some("f1"),
        Some(1),
        None,
        None,
        None,
        None,
        store.as_ref(),
    )
    .unwrap();

    // Unpairing Mac must leave iPhone's Apple library AND Linux's watched folder untouched!
    assert!(remove_unpaired_holding_device(journal, cid_mac).unwrap());
    assert_eq!(load_decisions(journal).unwrap().len(), 1);
    assert!(
        collection_root(journal, &folder_col)
            .join("state.json")
            .is_file()
    );
    assert_eq!(
        lease_wanted(journal, cid_phone, 5, None)
            .unwrap()
            .wanted
            .len(),
        1
    );
}
