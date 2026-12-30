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

    write_authorized_clients(journal, &[cid_mac, cid_phone]);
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

    update_device_status(
        journal,
        cid_mac,
        Some("Mac 26"),
        Some("mac"),
        Some("denied"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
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

    let proof_path = seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT);
    fs::remove_file(&proof_path).unwrap();
    process_raw_photo_with(
        journal,
        &seg_dir.join(LIBRARY_PHOTO_RAW),
        &SeqWire::new(vec![]),
        &detector,
        &|| false,
    )
    .unwrap();
    let proof: serde_json::Value = serde_json::from_slice(&fs::read(proof_path).unwrap()).unwrap();
    assert_eq!(proof["ingest_cid"], cid_mac);
    assert_ne!(proof["cloud_peer_supply"], true);
    // Restore access before checking both queues.
    update_device_status(
        journal,
        cid_mac,
        Some("Mac 26"),
        Some("mac"),
        Some("authorized"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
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

    // The Mac never saw the reply and sends the same request again. The cloud-merged
    // `m-shared` no longer resolves through the Mac's aliases, and a replay must not
    // mint a `Gone` of its own for it or touch the iPhone's pending copy.
    let wanted_path = holding_root(journal).join("wanted/state.json");
    let aliases_path = holding_root(journal).join("selection/aliases.json");
    let wanted_before = fs::read(&wanted_path).unwrap();
    let aliases_before = fs::read(&aliases_path).unwrap();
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
    assert!(raw_file.is_file());
    assert_eq!(fs::read(&wanted_path).unwrap(), wanted_before);
    assert_eq!(fs::read(&aliases_path).unwrap(), aliases_before);
    assert!(
        !load_wanted_state(journal)
            .unwrap()
            .assets
            .contains_key("m-shared")
    );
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

#[test]
fn colliding_local_ids_both_upload_orders_produce_independent_receipts_and_digests() {
    use sha2::{Digest, Sha256};

    let adv_ios = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let adv_mac = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    for mac_first in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_ios = "sha256:iphone-collide";
        let cid_mac = "sha256:mac-collide";
        write_authorized_clients(journal, &[cid_ios, cid_mac]);

        finish_device_scan(
            journal,
            cid_ios,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-04T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );

        let jpg_ios = distinct_jpeg(41);
        let jpg_mac = distinct_jpeg(42);
        let sha_ios = format!("{:x}", Sha256::digest(&jpg_ios));
        let sha_mac = format!("{:x}", Sha256::digest(&jpg_mac));
        assert_ne!(sha_ios, sha_mac);

        let upload = |cid: &str, bytes: &[u8], adv: &str| {
            receive_photo_copy_with_advisory_original(
                journal,
                cid,
                "DUP-LOCAL",
                None,
                bytes,
                None,
                Some(adv),
            )
            .unwrap()
        };

        let (out_mac, out_ios) = if mac_first {
            let m = upload(cid_mac, &jpg_mac, adv_mac);
            let i = upload(cid_ios, &jpg_ios, adv_ios);
            (m, i)
        } else {
            let i = upload(cid_ios, &jpg_ios, adv_ios);
            let m = upload(cid_mac, &jpg_mac, adv_mac);
            (m, i)
        };

        let (day_m, stream_m, seg_m, id_m) = match out_mac {
            CopyIngestOutcome::Received {
                day,
                stream,
                segment,
                receipt_id,
                duplicate: false,
                ..
            } => (day, stream, segment, receipt_id),
            other => panic!("mac_first={mac_first}: expected fresh Mac receipt, got {other:?}"),
        };
        let (day_i, stream_i, seg_i, id_i) = match out_ios {
            CopyIngestOutcome::Received {
                day,
                stream,
                segment,
                receipt_id,
                duplicate: false,
                ..
            } => (day, stream, segment, receipt_id),
            other => panic!("mac_first={mac_first}: expected fresh iPhone receipt, got {other:?}"),
        };
        assert_ne!(id_m, id_i, "mac_first={mac_first}: receipt IDs collided");
        assert_ne!(
            (&day_m, &seg_m),
            (&day_i, &seg_i),
            "mac_first={mac_first}: coordinates collided"
        );

        // Settle both copies via Sense.
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "p-col", "Person", 0),
            faces: vec![],
        };
        for (day, stream, seg) in [(&day_m, &stream_m, &seg_m), (&day_i, &stream_i, &seg_i)] {
            let raw_path = journal
                .join("chronicle")
                .join(day)
                .join(stream)
                .join(seg)
                .join(LIBRARY_PHOTO_RAW);
            assert!(
                process_raw_photo_with(
                    journal,
                    &raw_path,
                    &SeqWire::new(vec![]),
                    &detector,
                    &|| false,
                )
                .unwrap(),
                "mac_first={mac_first}: expected Sense keep for {day}/{seg}"
            );
            assert!(
                !journal
                    .join("chronicle")
                    .join(day)
                    .join(stream)
                    .join(seg)
                    .join(solstone_core_format::content::LIBRARY_PHOTO_INPUT)
                    .exists()
            );
        }

        // Settled digest lookup must return EACH device's exact preview & advisory original hash!
        let dig_m = persisted_default_apple_photo_digests(
            journal,
            cid_mac,
            &day_m,
            &stream_m,
            &seg_m,
            "DUP-LOCAL",
            None,
        )
        .expect("mac settled digests");
        assert_eq!(
            dig_m.preview.as_ref().unwrap().sha256,
            sha_mac,
            "mac_first={mac_first}: wrong preview hash for Mac settled coordinate"
        );
        assert_eq!(dig_m.original.as_ref().unwrap().sha256, adv_mac);

        let dig_i = persisted_default_apple_photo_digests(
            journal,
            cid_ios,
            &day_i,
            &stream_i,
            &seg_i,
            "DUP-LOCAL",
            None,
        )
        .expect("ios settled digests");
        assert_eq!(
            dig_i.preview.as_ref().unwrap().sha256,
            sha_ios,
            "mac_first={mac_first}: wrong preview hash for iPhone settled coordinate"
        );
        assert_eq!(dig_i.original.as_ref().unwrap().sha256, adv_ios);

        // Replaying with different bytes still resolves to each device's OWN receipt & coordinate.
        let junk_jpg = distinct_jpeg(99);
        match upload(cid_mac, &junk_jpg, adv_ios) {
            CopyIngestOutcome::Received {
                day,
                segment,
                receipt_id,
                duplicate: true,
                ..
            } => {
                assert_eq!(
                    (day, segment, receipt_id),
                    (day_m.clone(), seg_m.clone(), id_m.clone())
                );
            }
            other => panic!("mac_first={mac_first}: expected Mac duplicate, got {other:?}"),
        }
        match upload(cid_ios, &junk_jpg, adv_mac) {
            CopyIngestOutcome::Received {
                day,
                segment,
                receipt_id,
                duplicate: true,
                ..
            } => {
                assert_eq!(
                    (day, segment, receipt_id),
                    (day_i.clone(), seg_i.clone(), id_i.clone())
                );
            }
            other => panic!("mac_first={mac_first}: expected iPhone duplicate, got {other:?}"),
        }

        // Unpairing iPhone must keep Mac's disambiguated `dev:` canonical ID & settled receipt intact.
        write_authorized_clients(journal, &[cid_mac]);
        assert!(remove_unpaired_holding_device(journal, cid_ios).unwrap());
        let decisions = load_decisions(journal).unwrap();
        assert_eq!(decisions.len(), 1);
        assert!(decisions[0].id.starts_with("dev:"));
        assert!(
            lease_wanted(journal, cid_mac, 5, None)
                .unwrap()
                .wanted
                .is_empty(),
            "mac_first={mac_first}: settled Mac photo must not be re-leased after iPhone unpairs"
        );
    }

    // Surviving Mac that had NOT yet uploaded `DUP-LOCAL` before iPhone settled & unpaired
    // MUST still retain its `dev:` canonical ID, get leased `DUP-LOCAL`, upload & settle
    // independently, and read its own settled preview + advisory original digests!
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_ios = "sha256:iphone-unpair-surv";
        let cid_mac = "sha256:mac-unpair-surv";
        write_authorized_clients(journal, &[cid_ios, cid_mac]);

        finish_device_scan(
            journal,
            cid_ios,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        finish_device_scan(
            journal,
            cid_mac,
            "Mac",
            "mac",
            Some(27),
            Some("macos"),
            std_catalog(),
            vec![row_with_cloud(
                "DUP-LOCAL",
                None,
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );

        let jpg_ios = distinct_jpeg(43);
        let jpg_mac = distinct_jpeg(44);
        let sha_mac = format!("{:x}", Sha256::digest(&jpg_mac));
        let CopyIngestOutcome::Received {
            day: di,
            stream: sti,
            segment: si,
            ..
        } = receive_photo_copy_with_advisory_original(
            journal,
            cid_ios,
            "DUP-LOCAL",
            None,
            &jpg_ios,
            None,
            Some(adv_ios),
        )
        .unwrap()
        else {
            panic!("expected iPhone receipt");
        };
        let detector = StubDetector {
            encoder: seed_meeting_person(journal, "p-surv", "Person", 0),
            faces: vec![],
        };
        assert!(
            process_raw_photo_with(
                journal,
                &journal
                    .join("chronicle")
                    .join(&di)
                    .join(&sti)
                    .join(&si)
                    .join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false,
            )
            .unwrap()
        );

        // Now unpair iPhone BEFORE Mac uploads its `DUP-LOCAL`.
        write_authorized_clients(journal, &[cid_mac]);
        assert!(remove_unpaired_holding_device(journal, cid_ios).unwrap());
        let decisions = load_decisions(journal).unwrap();
        assert_eq!(decisions.len(), 1);
        assert!(decisions[0].id.starts_with("dev:"));

        let mac_lease = lease_wanted(journal, cid_mac, 5, None).unwrap();
        assert_eq!(mac_lease.wanted.len(), 1);
        assert_eq!(mac_lease.wanted[0].asset_id, "DUP-LOCAL");
        assert!(mac_lease.wanted[0].can_report_gone);

        let CopyIngestOutcome::Received {
            day: dm,
            stream: stm,
            segment: sm,
            duplicate: false,
            ..
        } = receive_photo_copy_with_advisory_original(
            journal,
            cid_mac,
            "DUP-LOCAL",
            None,
            &jpg_mac,
            None,
            Some(adv_mac),
        )
        .unwrap()
        else {
            panic!("surviving Mac must receive fresh receipt for its own DUP-LOCAL");
        };
        assert_ne!((&dm, &sm), (&di, &si));
        assert!(
            process_raw_photo_with(
                journal,
                &journal
                    .join("chronicle")
                    .join(&dm)
                    .join(&stm)
                    .join(&sm)
                    .join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let dig_m = persisted_default_apple_photo_digests(
            journal,
            cid_mac,
            &dm,
            &stm,
            &sm,
            "DUP-LOCAL",
            None,
        )
        .expect("surviving Mac digests");
        assert_eq!(dig_m.preview.as_ref().unwrap().sha256, sha_mac);
        assert_eq!(dig_m.original.as_ref().unwrap().sha256, adv_mac);
    }
}

#[test]
fn learn_cloud_alias_never_binds_across_colliding_bare_local_id() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_ios = "sha256:iphone-alias";
    let cid_mac = "sha256:mac-alias";
    write_authorized_clients(journal, &[cid_ios, cid_mac]);

    // iPhone settles bare `DUP-LOCAL` (no cloud_id).
    finish_device_scan(
        journal,
        cid_ios,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "DUP-LOCAL",
            None,
            "2026-12-01T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    let CopyIngestOutcome::Received {
        day: ios_day,
        stream: ios_stream,
        segment: ios_seg,
        ..
    } = receive_photo_copy(
        journal,
        cid_ios,
        "DUP-LOCAL",
        None,
        &distinct_jpeg(51),
        None,
    )
    .unwrap()
    else {
        panic!("expected iPhone receipt");
    };
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-al", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &journal
                .join("chronicle")
                .join(&ios_day)
                .join(&ios_stream)
                .join(&ios_seg)
                .join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );

    // Mac joins with colliding `DUP-LOCAL` that carries `cloud_id: Some("C-MAC-ONLY")`,
    // plus Mac's own `MAC-OWN` (initially no cloud_id).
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
                "DUP-LOCAL",
                Some("C-MAC-ONLY"),
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "MAC-OWN",
                None,
                "2026-12-04T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );

    // `C-MAC-ONLY` MUST NOT be bound to iPhone's `DUP-LOCAL` receipt!
    assert!(
        lookup_received(journal, "nonexistent", Some("C-MAC-ONLY"))
            .unwrap()
            .is_none(),
        "C-MAC-ONLY must never bind to iPhone's colliding DUP-LOCAL receipt"
    );

    // Mac is still asked for `DUP-LOCAL` (C-MAC-ONLY) and `MAC-OWN`.
    let mac_lease = lease_wanted(journal, cid_mac, 10, None).unwrap();
    let mac_ids: Vec<&str> = mac_lease
        .wanted
        .iter()
        .map(|w| w.asset_id.as_str())
        .collect();
    assert_eq!(mac_ids, vec!["MAC-OWN", "DUP-LOCAL"]);

    // Even after owner suppresses iPhone's `DUP-LOCAL`, Mac's `C-MAC-ONLY` still uploads cleanly!
    record_suppression_for_segment(journal, &ios_day, &ios_stream, &ios_seg).unwrap();
    let mac_out = receive_photo_copy(
        journal,
        cid_mac,
        "DUP-LOCAL",
        Some("C-MAC-ONLY"),
        &distinct_jpeg(52),
        None,
    )
    .unwrap();
    assert!(matches!(
        mac_out,
        CopyIngestOutcome::Received {
            duplicate: false,
            ..
        }
    ));

    // Positive control: Mac settles `MAC-OWN` (cloud_id: None), then later learns `C-MAC-LEARNED`
    // -> `C-MAC-LEARNED` MUST bind to Mac's own receipt!
    let CopyIngestOutcome::Received {
        day: mo_day,
        stream: mo_stream,
        segment: mo_seg,
        ..
    } = receive_photo_copy(journal, cid_mac, "MAC-OWN", None, &distinct_jpeg(53), None).unwrap()
    else {
        panic!("expected MAC-OWN receipt");
    };
    assert!(
        process_raw_photo_with(
            journal,
            &journal
                .join("chronicle")
                .join(&mo_day)
                .join(&mo_stream)
                .join(&mo_seg)
                .join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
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
                "DUP-LOCAL",
                Some("C-MAC-ONLY"),
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "MAC-OWN",
                Some("C-MAC-LEARNED"),
                "2026-12-04T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    let learned = lookup_received(journal, "unrelated", Some("C-MAC-LEARNED"))
        .unwrap()
        .expect("Mac's own learned cloud alias must bind");
    assert_eq!((learned.day, learned.segment), (mo_day, mo_seg));
}

#[test]
fn unpairing_last_scanned_device_clears_stale_requests_preserving_range_and_queued_uploads() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:sole-phone";
    let cid_unscanned_ipad = "sha256:unscanned-ipad";
    write_authorized_clients(journal, &[cid_phone, cid_unscanned_ipad]);

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "p-landed",
                Some("C-L"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-queued",
                Some("C-Q"),
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-unuploaded",
                Some("C-U"),
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Land p-landed via Sense.
    let CopyIngestOutcome::Received {
        day: ld,
        stream: ls,
        segment: lseg,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-landed",
        Some("C-L"),
        &distinct_jpeg(61),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-landed");
    };
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-last", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &journal
                .join("chronicle")
                .join(&ld)
                .join(&ls)
                .join(&lseg)
                .join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );

    // Queue p-queued (pending Sense).
    let CopyIngestOutcome::Received {
        day: qd,
        stream: qs,
        segment: qseg,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-queued",
        Some("C-Q"),
        &distinct_jpeg(62),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-queued");
    };

    // Lease p-unuploaded so an active stale lease also exists before unpair.
    let leased = lease_wanted(journal, cid_phone, 10, None).unwrap();
    assert_eq!(leased.wanted.len(), 1);
    assert_eq!(leased.wanted[0].asset_id, "p-unuploaded");

    // Unpair the LAST scanned device!
    write_authorized_clients(journal, &[cid_unscanned_ipad]);
    assert!(remove_unpaired_holding_device(journal, cid_phone).unwrap());

    // Zero stale decisions, zero stale requests to unscanned peer, zero waiting count!
    assert!(load_decisions(journal).unwrap().is_empty());
    let ipad_lease = lease_wanted(journal, cid_unscanned_ipad, 10, None).unwrap();
    assert!(ipad_lease.wanted.is_empty());
    assert_eq!(ipad_lease.remaining, 0);
    assert_eq!(ipad_lease.range.as_deref(), Some("all"));

    let dash = dashboard_state(journal).unwrap();
    assert_eq!(dash.progress.waiting_on_phone, 0);
    assert_eq!(dash.choice.range.as_deref(), Some("all"));
    assert_eq!(dash.progress.in_journal, 1);

    // Queued raw segment + Received wanted status are preserved; stale lease removed!
    let queued_raw = journal
        .join("chronicle")
        .join(&qd)
        .join(&qs)
        .join(&qseg)
        .join(LIBRARY_PHOTO_RAW);
    assert!(
        queued_raw.is_file(),
        "queued upload must not be destroyed on unpair"
    );
    let ws = load_wanted_state(journal).unwrap();
    assert!(matches!(
        ws.assets.get("p-queued"),
        Some(WantedAssetStatus::Received { .. })
    ));
    assert!(!ws.assets.contains_key("p-unuploaded"));

    // Owner's chosen range stays intact when the iPad later completes its own scan (never re-asked).
    finish_device_scan(
        journal,
        cid_unscanned_ipad,
        "iPad",
        "ipad",
        Some(27),
        Some("ipados"),
        std_catalog(),
        vec![row_with_cloud(
            "ipad-1",
            Some("C-Q"),
            "2026-12-02T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    let dash_after = dashboard_state(journal).unwrap();
    assert_eq!(dash_after.choice.range.as_deref(), Some("all"));
    assert_eq!(dash_after.state, "on");
    // Queued p-queued can now settle cleanly via Sense without re-uploading C-Q!
    assert!(
        process_raw_photo_with(
            journal,
            &queued_raw,
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );
}

#[test]
fn partial_legacy_flat_scan_never_attributed_to_previous_scanner_while_completed_preserved() {
    // Part A: Active partial pre-M1 flat scan owned by `cid_mac` while `last_valid_scan_cid = cid_phone`,
    // with a genuine pending `WantedAssetStatus::Received` receipt from `cid_phone` already on disk.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_phone = "sha256:prev-phone";
        let cid_mac = "sha256:active-mac";
        write_authorized_clients(journal, &[cid_phone, cid_mac]);

        // First establish a genuine prior scan + range + durable pending raw upload from `cid_phone`.
        finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_with_cloud(
                "phone-prev-0",
                Some("C-PART-0"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
        choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
        let CopyIngestOutcome::Received {
            day: pd,
            stream: ps,
            segment: pseg,
            ..
        } = receive_photo_copy(
            journal,
            cid_phone,
            "phone-prev-0",
            Some("C-PART-0"),
            &distinct_jpeg(81),
            None,
        )
        .unwrap()
        else {
            panic!("expected genuine pending receipt");
        };
        let pending_dir = journal.join("chronicle").join(&pd).join(&ps).join(&pseg);
        assert!(pending_dir.join(LIBRARY_PHOTO_RAW).is_file());

        // Now convert holding area to the exact pre-M1 on-disk state where `cid_mac` had wiped
        // flat `scan/` on `scan_start` and uploaded partial batch 0 before the journal upgraded!
        let root = holding_root(journal);
        fs::remove_dir_all(root.join("scan")).unwrap();
        let _ = fs::remove_file(root.join("selection/aliases.json"));
        let scan_dir = root.join("scan");
        fs::create_dir_all(&scan_dir).unwrap();
        fs::write(
            scan_dir.join("smart_albums.json"),
            serde_json::to_vec(&std_catalog()).unwrap(),
        )
        .unwrap();
        fs::write(
            scan_dir.join("batch-000000.json"),
            serde_json::to_vec(&json!({
                "batch_index": 0,
                "rows": [row_with_cloud(
                    "mac-partial-0",
                    Some("C-PART-0"),
                    "2026-12-01T10:00:00Z",
                    &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
                )]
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
                        "last_scan_at": "2026-12-01T09:00:00Z",
                        "os_major": 27,
                        "client_platform": "ios"
                    },
                    cid_mac: {
                        "cid": cid_mac,
                        "name": "Mac",
                        "kind": "mac",
                        "connected": true,
                        "access_state": "authorized",
                        "os_major": 27,
                        "client_platform": "macos"
                    }
                }
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("state.json"),
            serde_json::to_vec(&json!({
                "schema": 1,
                "paused": false,
                "scan_active": true,
                "scan_complete": true,
                "scan_paused": false,
                "scan_items_checked": 1,
                "scan_items_total": 2,
                "chosen_range": "all",
                "last_valid_scan_cid": cid_phone,
                "last_valid_scan_mode": "captured_by_me",
                "scan_os_major": 27,
                "scan_client_platform": "macos",
                "scan_owner": {
                    "cid": cid_mac,
                    "scan_id": "pre-m1-scan-1",
                    "last_batch_at": "2026-12-08T01:00:00Z"
                }
            }))
            .unwrap(),
        )
        .unwrap();

        // Mac continues batch 1 and finishes after upgrade -> attributed strictly to Mac, NEVER iPhone!
        scan_batch_for_attempt(
            journal,
            cid_mac,
            1,
            vec![row_with_cloud(
                "mac-partial-1",
                Some("C-PART-1"),
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
            Some(2),
            Some("pre-m1-scan-1"),
        )
        .unwrap();
        assert!(
            !device_scan_dir(journal, cid_phone).exists(),
            "partial legacy flat scan must NEVER be migrated into previous scanner iPhone's dir"
        );
        let summary = scan_finish_for_attempt(
            journal,
            cid_mac,
            Some(2),
            None,
            Some("authorized"),
            Some(0),
            Some("pre-m1-scan-1"),
        )
        .unwrap();
        assert_eq!(summary.total_assets, 2);
        assert!(!device_scan_dir(journal, cid_phone).exists());
        assert!(
            device_scan_dir(journal, cid_mac)
                .join("meta.json")
                .is_file()
        );
        assert_eq!(
            dashboard_state(journal).unwrap().choice.range.as_deref(),
            Some("all")
        );
        assert!(pending_dir.join(LIBRARY_PHOTO_RAW).is_file());
        assert!(matches!(
            load_wanted_state(journal)
                .unwrap()
                .assets
                .get("phone-prev-0"),
            Some(WantedAssetStatus::Received { .. })
        ));
    }

    // Part B: Abandoned partial legacy flat scan taken over by `cid_phone` must NOT keep partial rows.
    {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        let cid_phone = "sha256:takeover-phone";
        let cid_mac = "sha256:stalled-mac";
        write_authorized_clients(journal, &[cid_phone, cid_mac]);

        let root = holding_root(journal);
        let scan_dir = root.join("scan");
        fs::create_dir_all(&scan_dir).unwrap();
        fs::create_dir_all(root.join("selection")).unwrap();
        fs::create_dir_all(root.join("wanted")).unwrap();
        fs::write(
            scan_dir.join("smart_albums.json"),
            serde_json::to_vec(&std_catalog()).unwrap(),
        )
        .unwrap();
        fs::write(
            scan_dir.join("batch-000000.json"),
            serde_json::to_vec(&json!({
                "batch_index": 0,
                "rows": [row_with_cloud(
                    "mac-stale-partial",
                    Some("C-STALE"),
                    "2026-12-01T10:00:00Z",
                    &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
                )]
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            root.join("state.json"),
            serde_json::to_vec(&json!({
                "schema": 1,
                "paused": false,
                "scan_active": true,
                "scan_complete": true,
                "scan_paused": true,
                "scan_items_checked": 1,
                "scan_items_total": 5,
                "chosen_range": "all",
                "last_valid_scan_cid": cid_phone,
                "last_valid_scan_mode": "captured_by_me",
                "scan_owner": {
                    "cid": cid_mac,
                    "last_batch_at": "2020-01-01T00:00:00Z"
                }
            }))
            .unwrap(),
        )
        .unwrap();

        let summary = finish_device_scan(
            journal,
            cid_phone,
            "iPhone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_with_cloud(
                "phone-fresh",
                Some("C-FRESH"),
                "2026-12-05T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
        assert_eq!(summary.total_assets, 1);
        assert!(!device_scan_dir(journal, cid_mac).exists());
        assert_eq!(load_decisions(journal).unwrap()[0].id, "phone-fresh");
        assert_eq!(
            dashboard_state(journal).unwrap().choice.range.as_deref(),
            Some("all")
        );
    }
}

#[test]
fn a_third_device_starting_over_a_partial_flat_scan_credits_it_to_nobody() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let (last_valid, scanning, starting) = ("sha256:phone", "sha256:mac", "sha256:tablet");
    write_authorized_clients(journal, &[last_valid, scanning, starting]);
    let scan = holding_root(journal).join("scan");
    fs::create_dir_all(&scan).unwrap();
    fs::write(
        scan.join("smart_albums.json"),
        serde_json::to_vec(&std_catalog()).unwrap(),
    )
    .unwrap();
    fs::write(
        scan.join("batch-000000.json"),
        json!({
            "batch_index": 0,
            "rows": [make_row("partial", "2026-12-01T10:00:00Z", &[SMART_CAPTURED_BY_ME])],
        })
        .to_string(),
    )
    .unwrap();
    fs::write(
        holding_root(journal).join("state.json"),
        json!({
            "schema": 1,
            "paused": false,
            "scan_active": true,
            "scan_complete": true,
            "scan_paused": false,
            "scan_items_checked": 1,
            "scan_items_total": 5,
            "last_valid_scan_cid": last_valid,
            "last_valid_scan_mode": "captured_by_me",
            "scan_owner": { "cid": scanning, "last_batch_at": "2020-01-01T00:00:00Z" },
        })
        .to_string(),
    )
    .unwrap();

    finish_device_scan(
        journal,
        starting,
        "iPad",
        "ipad",
        Some(27),
        Some("ipados"),
        std_catalog(),
        vec![make_row(
            "fresh",
            "2026-12-05T10:00:00Z",
            &[SMART_CAPTURED_BY_ME],
        )],
    );
    for other in [last_valid, scanning] {
        assert!(!device_scan_dir(journal, other).exists(), "{other}");
    }
    let selected = load_decisions(journal).unwrap();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].id, "fresh");
}

#[test]
fn persisted_digests_returns_none_after_sense_leaves_photo_out() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:phone-leftout";
    write_authorized_clients(journal, &[cid_phone]);

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "noisy-1",
            None,
            "2026-12-01T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    let orig_jpg = distinct_jpeg(71);
    let CopyIngestOutcome::Received {
        day,
        stream,
        segment,
        receipt_id,
        ..
    } = receive_photo_copy(journal, cid_phone, "noisy-1", None, &orig_jpg, None).unwrap()
    else {
        panic!("expected raw receipt");
    };
    let seg_dir = journal
        .join("chronicle")
        .join(&day)
        .join(&stream)
        .join(&segment);
    // Simulate durable negative Sense verdict (`left_out` / `noise`) and finish cleanup.
    fs::write(
        seg_dir.join(solstone_core_format::content::LIBRARY_PHOTO_RESULT),
        serde_json::to_vec(&json!({
            "status": "left_out",
            "reason": "noise",
            "receipt_id": receipt_id,
            "ingest_cid": cid_phone,
        }))
        .unwrap(),
    )
    .unwrap();
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-lo", "Person", 0),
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
    assert!(read_photo_observation(&seg_dir).is_none());
    assert!(
        !seg_dir
            .join(solstone_core_format::content::LIBRARY_PHOTO_INPUT)
            .exists()
    );

    // Retry with completely different bytes yields duplicate LeftOut; digest helper MUST return None!
    let retry_jpg = distinct_jpeg(72);
    let replay = receive_photo_copy(journal, cid_phone, "noisy-1", None, &retry_jpg, None).unwrap();
    assert!(matches!(
        replay,
        CopyIngestOutcome::Received {
            duplicate: true,
            settled: Some(ref s),
            ..
        } if matches!(s.as_ref(), CopyIngestOutcome::LeftOut { .. })
    ));
    assert!(
        persisted_default_apple_photo_digests(
            journal, cid_phone, &day, &stream, &segment, "noisy-1", None
        )
        .is_none(),
        "must never fabricate digest from unpersisted retry bytes after Sense leaves photo out"
    );
}

#[test]
fn disjoint_replacement_after_last_unpair_gets_independent_receipt_while_erases_stay_scoped() {
    use sha2::{Digest, Sha256};

    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:old-phone-rep";
    let cid_ipad = "sha256:new-ipad-rep";
    write_authorized_clients(journal, &[cid_phone, cid_ipad]);

    finish_device_scan(
        journal,
        cid_phone,
        "Old iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "p-landed",
                Some("C-L"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-erased-local",
                None,
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-pending-collide",
                None,
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-rep", "Person", 0),
        faces: vec![],
    };
    let jpg_phone_1 = distinct_jpeg(83);
    let CopyIngestOutcome::Received {
        day: ld,
        stream: ls,
        segment: lseg,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-landed",
        Some("C-L"),
        &jpg_phone_1,
        None,
    )
    .unwrap()
    else {
        panic!("expected p-landed");
    };
    assert!(
        process_raw_photo_with(
            journal,
            &journal
                .join("chronicle")
                .join(&ld)
                .join(&ls)
                .join(&lseg)
                .join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );

    // Land and then owner-erase `p-erased-local` (removing chronicle segment completely).
    let CopyIngestOutcome::Received {
        day: ed,
        stream: es,
        segment: eseg,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-erased-local",
        None,
        &distinct_jpeg(84),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-erased-local");
    };
    let erased_dir = journal.join("chronicle").join(&ed).join(&es).join(&eseg);
    assert!(
        process_raw_photo_with(
            journal,
            &erased_dir.join(LIBRARY_PHOTO_RAW),
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );
    record_suppression_for_segment(journal, &ed, &es, &eseg).unwrap();
    fs::remove_dir_all(&erased_dir).unwrap();

    // Queue `p-pending-collide` (still pending Sense when Old iPhone unpairs).
    let CopyIngestOutcome::Received {
        day: qd,
        stream: qs,
        segment: qseg,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-pending-collide",
        None,
        &distinct_jpeg(85),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-pending-collide");
    };
    let old_pending_raw = journal
        .join("chronicle")
        .join(&qd)
        .join(&qs)
        .join(&qseg)
        .join(LIBRARY_PHOTO_RAW);

    // Unpair Old iPhone (last scanned device).
    write_authorized_clients(journal, &[cid_ipad]);
    assert!(remove_unpaired_holding_device(journal, cid_phone).unwrap());

    // Disjoint replacement iPad scans:
    // - `p-landed` (cloud_id: None) -> distinct photo, MUST be leased & accepted independently!
    // - `p-erased-local` (cloud_id: None) -> distinct photo, MUST NOT be suppressed by old phone's local erase!
    // - `p-pending-collide` (cloud_id: None) -> distinct photo, MUST coexist beside old phone's queued raw!
    // - `ipad-shared-dup` (cloud_id: Some("C-L")) -> proven shared cloud ID, MUST stay suppressed!
    finish_device_scan(
        journal,
        cid_ipad,
        "New iPad",
        "ipad",
        Some(27),
        Some("ipados"),
        std_catalog(),
        vec![
            row_with_cloud(
                "p-landed",
                None,
                "2026-12-06T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-erased-local",
                None,
                "2026-12-07T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-pending-collide",
                None,
                "2026-12-08T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "ipad-shared-dup",
                Some("C-L"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );

    let next = lease_wanted(journal, cid_ipad, 10, None).unwrap();
    let leased_ids: Vec<&str> = next.wanted.iter().map(|i| i.asset_id.as_str()).collect();
    assert_eq!(
        leased_ids,
        vec!["p-pending-collide", "p-erased-local", "p-landed"],
        "replacement iPad must lease all 3 distinct local assets and skip shared C-L: {next:?}"
    );
    assert_eq!(
        dashboard_state(journal).unwrap().progress.waiting_on_phone,
        3
    );

    // Upload & settle all 3 replacement iPad photos independently (plus verify old phone's pending survives & settles!).
    for (local_id, seed) in [
        ("p-landed", 89u8),
        ("p-erased-local", 90u8),
        ("p-pending-collide", 91u8),
    ] {
        let jpg = distinct_jpeg(seed);
        let expected_sha = format!("{:x}", Sha256::digest(&jpg));
        let CopyIngestOutcome::Received {
            day,
            stream,
            segment,
            duplicate: false,
            ..
        } = receive_photo_copy(journal, cid_ipad, local_id, None, &jpg, None).unwrap()
        else {
            panic!("expected fresh receipt for replacement iPad {local_id}");
        };
        assert!(
            process_raw_photo_with(
                journal,
                &journal
                    .join("chronicle")
                    .join(&day)
                    .join(&stream)
                    .join(&segment)
                    .join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &detector,
                &|| false,
            )
            .unwrap()
        );
        let dig = persisted_default_apple_photo_digests(
            journal, cid_ipad, &day, &stream, &segment, local_id, None,
        )
        .expect("replacement iPad digests");
        assert_eq!(dig.preview.unwrap().sha256, expected_sha);
    }

    // Old phone's queued pending `p-pending-collide` survived intact and settles cleanly!
    assert!(old_pending_raw.is_file());
    assert!(
        process_raw_photo_with(
            journal,
            &old_pending_raw,
            &SeqWire::new(vec![]),
            &detector,
            &|| false,
        )
        .unwrap()
    );

    // If Old iPhone ITSELF re-pairs and re-scans `p-erased-local`, its own owner-erase MUST remain suppressed!
    write_authorized_clients(journal, &[cid_ipad, cid_phone]);
    finish_device_scan(
        journal,
        cid_phone,
        "Old iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "p-erased-local",
            None,
            "2026-12-02T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    assert!(
        lease_wanted(journal, cid_phone, 10, None)
            .unwrap()
            .wanted
            .is_empty(),
        "old phone's own erased local photo must stay suppressed when old phone re-pairs"
    );
}

#[test]
fn pending_copy_after_unpair_survives_disjoint_successor_scan_and_settles() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid_phone = "sha256:sole-phone-disj";
    let cid_ipad = "sha256:successor-ipad-disj";
    write_authorized_clients(journal, &[cid_phone, cid_ipad]);

    finish_device_scan(
        journal,
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "p-queued-cloud",
                Some("C-Q-DISJ"),
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "p-queued-local",
                None,
                "2026-12-03T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    let CopyIngestOutcome::Received {
        day: d1,
        stream: s1,
        segment: g1,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-queued-cloud",
        Some("C-Q-DISJ"),
        &distinct_jpeg(92),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-queued-cloud");
    };
    let CopyIngestOutcome::Received {
        day: d2,
        stream: s2,
        segment: g2,
        ..
    } = receive_photo_copy(
        journal,
        cid_phone,
        "p-queued-local",
        None,
        &distinct_jpeg(93),
        None,
    )
    .unwrap()
    else {
        panic!("expected p-queued-local");
    };
    let raw1 = journal
        .join("chronicle")
        .join(&d1)
        .join(&s1)
        .join(&g1)
        .join(LIBRARY_PHOTO_RAW);
    let raw2 = journal
        .join("chronicle")
        .join(&d2)
        .join(&s2)
        .join(&g2)
        .join(LIBRARY_PHOTO_RAW);

    write_authorized_clients(journal, &[cid_ipad]);
    assert!(remove_unpaired_holding_device(journal, cid_phone).unwrap());

    // First pending copy can even finish Sense BEFORE any successor scans!
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-disj", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(journal, &raw2, &SeqWire::new(vec![]), &detector, &|| false)
            .unwrap(),
        "already-acknowledged upload must settle even before a successor device scans"
    );

    // Now a disjoint successor scans an unrelated library (no matching C-Q-DISJ).
    finish_device_scan(
        journal,
        cid_ipad,
        "iPad",
        "ipad",
        Some(27),
        Some("ipados"),
        std_catalog(),
        vec![row_with_cloud(
            "unrelated-id",
            None,
            "2026-12-06T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    assert!(
        raw1.is_file(),
        "rescan by unrelated library must not delete already-acknowledged photo"
    );
    assert!(
        process_raw_photo_with(journal, &raw1, &SeqWire::new(vec![]), &detector, &|| false)
            .unwrap(),
        "previously accepted photo must finish ordinary processing after unrelated successor scan"
    );
}

#[test]
fn unscanned_peer_cannot_lease_or_upload_another_devices_local_only_asset_but_can_supply_shared_cloud()
 {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let phone = "sha256:sole-phone-loc";
    let peer = "sha256:unscanned-ipad-loc";
    write_authorized_clients(journal, &[phone, peer]);

    finish_device_scan(
        journal,
        phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "phone-local",
                None,
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "phone-shared",
                Some("C-SHARED-OK"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Unscanned peer receives ONLY the shared cloud photo (via opaque `cloud:<sha256>` handle,
    // never `phone-local` or the phone's bare local ID), with can_report_gone=false.
    let lease = lease_wanted(journal, peer, 10, None).unwrap();
    assert_eq!(lease.wanted.len(), 1, "unexpected lease: {lease:?}");
    assert!(lease.wanted[0].asset_id.starts_with("cloud:"));
    assert_eq!(lease.wanted[0].cloud_id.as_deref(), Some("C-SHARED-OK"));
    assert!(!lease.wanted[0].can_report_gone);

    // Direct upload of `phone-local` (cloud_id: None) by the unscanned peer is refused as NotWanted!
    let refused = receive_photo_copy(journal, peer, "phone-local", None, &distinct_jpeg(94), None);
    assert!(
        matches!(refused, Err(crate::PhotoCopyError::NotWanted(_))),
        "unscanned peer must not fulfill another device's local-only id: {refused:?}"
    );

    // Pure local-only library -> unscanned peer gets an empty wanted list.
    let dir2 = tempfile::tempdir().unwrap();
    let j2 = dir2.path();
    write_authorized_clients(j2, &[phone, peer]);
    finish_device_scan(
        j2,
        phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "only-local",
            None,
            "2026-12-02T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(j2, &RangeSpec::Preset("all".into())).unwrap();
    assert!(lease_wanted(j2, peer, 10, None).unwrap().wanted.is_empty());
}

#[test]
fn pure_legacy_v1_bare_shard_not_claimed_by_replacement_scanner_after_unpair() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let old_phone = "sha256:legacy-phone-v1";
    let new_ipad = "sha256:replacement-ipad-v1";
    write_authorized_clients(journal, &[old_phone, new_ipad]);

    finish_device_scan(
        journal,
        old_phone,
        "Old Phone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "LEGACY-X",
            None,
            "2026-12-01T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    // Write a pure pre-C v1 suppressed bare shard with zero `lib_asset` refs and no segment on disk.
    record_received(
        journal,
        "LEGACY-X",
        None,
        &PhotoReceipt {
            schema: 1,
            day: "20261201".into(),
            stream: "photos".into(),
            segment: "100000_0".into(),
            received_at: "2026-12-01T10:05:00Z".into(),
            receipt_id: Some("legacy-rcpt-1".into()),
            source_sha256: None,
            source_bytes: None,
            owner_suppressed: true,
        },
    )
    .unwrap();

    // Unpair Old Phone -> sets `had_unpaired_scanner = true`.
    write_authorized_clients(journal, &[new_ipad]);
    assert!(remove_unpaired_holding_device(journal, old_phone).unwrap());

    // Disjoint replacement iPad scanning `LEGACY-X` (cloud_id: None) must NOT be suppressed
    // by the unproven historical bare v1 shard!
    finish_device_scan(
        journal,
        new_ipad,
        "New iPad",
        "ipad",
        Some(27),
        Some("ipados"),
        std_catalog(),
        vec![row_with_cloud(
            "LEGACY-X",
            None,
            "2026-12-05T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    let lease = lease_wanted(journal, new_ipad, 10, None).unwrap();
    assert_eq!(lease.wanted.len(), 1);
    assert_eq!(lease.wanted[0].asset_id, "LEGACY-X");
    let accepted = receive_photo_copy(
        journal,
        new_ipad,
        "LEGACY-X",
        None,
        &distinct_jpeg(95),
        None,
    )
    .unwrap();
    assert!(matches!(
        accepted,
        CopyIngestOutcome::Received {
            duplicate: false,
            ..
        }
    ));
}

#[test]
fn unscanned_peer_must_positively_match_cloud_id_for_copy_non_copy_and_replay() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let phone = "sha256:sole-phone-cloud";
    let peer = "sha256:unscanned-peer-cloud";
    write_authorized_clients(journal, &[phone, peer]);

    finish_device_scan(
        journal,
        phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![
            row_with_cloud(
                "phone-local",
                None,
                "2026-12-02T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
            row_with_cloud(
                "phone-shared",
                Some("C-SHARED-OK"),
                "2026-12-01T10:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            ),
        ],
    );
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    // Disjoint or omitted cloud_id from unscanned peer MUST fail closed with NotWanted
    // (both before and after SQLite cache rebuild).
    let disjoint = receive_photo_copy(
        journal,
        peer,
        "phone-shared",
        Some("C-DISJOINT"),
        &distinct_jpeg(96),
        None,
    );
    assert!(
        matches!(disjoint, Err(crate::PhotoCopyError::NotWanted(_))),
        "disjoint cloud_id must be rejected: {disjoint:?}"
    );
    let omitted = receive_photo_copy(
        journal,
        peer,
        "phone-shared",
        None,
        &distinct_jpeg(97),
        None,
    );
    assert!(
        matches!(omitted, Err(crate::PhotoCopyError::NotWanted(_))),
        "omitted cloud_id must be rejected: {omitted:?}"
    );

    // Peer lease emits an opaque `cloud:<sha256>` handle (never the phone's bare local ID),
    // protecting already-released clients whose `resolveWantedAsset` queries local ID first.
    let lease = lease_wanted(journal, peer, 10, None).unwrap();
    assert_eq!(lease.wanted.len(), 1);
    let item = &lease.wanted[0];
    assert!(item.asset_id.starts_with("cloud:"));
    assert_ne!(item.asset_id, "phone-shared");
    assert_eq!(item.cloud_id.as_deref(), Some("C-SHARED-OK"));
    assert!(!item.can_report_gone);

    // Non-copy with omitted or mismatched cloud_id stays deferred without releasing/mutating lease.
    assert_eq!(
        crate::mark_wanted_non_copy_with_cloud(
            journal,
            peer,
            &item.asset_id,
            None,
            "icloud_waiting"
        )
        .unwrap(),
        "deferred"
    );
    assert_eq!(
        crate::mark_wanted_non_copy_with_cloud(
            journal,
            peer,
            &item.asset_id,
            Some("C-DISJOINT"),
            "gone",
        )
        .unwrap(),
        "deferred"
    );
    assert_eq!(
        crate::mark_wanted_non_copy_with_cloud(journal, peer, "phone-shared", None, "gone")
            .unwrap(),
        "deferred"
    );
    assert!(matches!(
        load_wanted_state(journal).unwrap().assets.get("phone-shared"),
        Some(WantedAssetStatus::Leased { cid, .. }) if cid == peer
    ));

    // Omitted or mismatched cloud_id against the `cloud:<sha256>` handle also fails closed.
    assert!(matches!(
        receive_photo_copy(
            journal,
            peer,
            &item.asset_id,
            None,
            &distinct_jpeg(98),
            None
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));
    assert!(matches!(
        receive_photo_copy(
            journal,
            peer,
            &item.asset_id,
            Some("C-DISJOINT"),
            &distinct_jpeg(98),
            None,
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));

    // Positive control: exact matching cloud_id accepts and settles into the phone's shared row.
    let ok = receive_photo_copy(
        journal,
        peer,
        &item.asset_id,
        Some("C-SHARED-OK"),
        &distinct_jpeg(99),
        None,
    )
    .unwrap();
    assert!(matches!(
        ok,
        CopyIngestOutcome::Received {
            duplicate: false,
            ..
        }
    ));

    // Replaying with exact shared cloud_id returns duplicate: true for both peer and phone.
    let peer_dup = receive_photo_copy(
        journal,
        peer,
        &item.asset_id,
        Some("C-SHARED-OK"),
        &distinct_jpeg(99),
        None,
    )
    .unwrap();
    assert!(matches!(
        peer_dup,
        CopyIngestOutcome::Received {
            duplicate: true,
            ..
        }
    ));
    let phone_dup = receive_photo_copy(
        journal,
        phone,
        "phone-shared",
        None,
        &distinct_jpeg(99),
        None,
    )
    .unwrap();
    assert!(matches!(
        phone_dup,
        CopyIngestOutcome::Received {
            duplicate: true,
            ..
        }
    ));

    // Even after peer supplied C-SHARED-OK, peer replaying bare `phone-shared` with disjoint
    // or omitted cloud_id MUST still be rejected (no local alias minted on peer).
    assert!(matches!(
        receive_photo_copy(
            journal,
            peer,
            "phone-shared",
            Some("C-DISJOINT"),
            &distinct_jpeg(100),
            None
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));
    assert!(matches!(
        receive_photo_copy(
            journal,
            peer,
            "phone-shared",
            None,
            &distinct_jpeg(100),
            None
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));

    // Positive control: non-copy with exact matching cloud_id works for a leased peer item.
    finish_device_scan(
        journal,
        phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "phone-shared-2",
            Some("C-SHARED-2"),
            "2026-12-03T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    let lease2 = lease_wanted(journal, peer, 10, None).unwrap();
    assert_eq!(lease2.wanted.len(), 1);
    assert_eq!(
        crate::mark_wanted_non_copy_with_cloud(
            journal,
            peer,
            &lease2.wanted[0].asset_id,
            Some("C-SHARED-2"),
            "icloud_waiting",
        )
        .unwrap(),
        "icloud_waiting"
    );
}

#[test]
fn upgraded_legacy_flat_store_first_lease_and_copy_isolate_unscanned_peer_before_rebuild() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let root = holding_root(journal);
    for sub in ["scan", "selection", "wanted"] {
        fs::create_dir_all(root.join(sub)).unwrap();
    }
    let cid_phone = "sha256:legacy-iphone-flat";
    let cid_mac = "sha256:new-mac-flat";

    let rows = vec![
        row_with_cloud(
            "legacy-ios-local",
            None,
            "2026-12-01T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        ),
        row_with_cloud(
            "legacy-ios-cloud",
            Some("C-LEGACY-SHARED"),
            "2026-12-02T10:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        ),
    ];

    fs::write(
        root.join("state.json"),
        serde_json::to_vec(&serde_json::json!({
            "schema": 1,
            "scan_active": false,
            "scan_complete": true,
            "scan_paused": false,
            "scan_items_checked": 2,
            "scan_items_total": 2,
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
        serde_json::to_vec(&serde_json::json!({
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
        serde_json::to_vec(&serde_json::json!({
            "batch_index": 0,
            "rows": rows,
        }))
        .unwrap(),
    )
    .unwrap();

    // Generate genuine pre-M1 `selection/decisions.json` with NO `aliases.json` and NO SQLite cache.
    let reference = tempfile::tempdir().unwrap();
    finish_device_scan(
        reference.path(),
        cid_phone,
        "iPhone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        rows,
    );
    fs::copy(
        holding_root(reference.path()).join("selection/decisions.json"),
        root.join("selection/decisions.json"),
    )
    .unwrap();
    assert!(!root.join("selection/aliases.json").exists());
    write_authorized_clients(journal, &[cid_phone, cid_mac]);

    // First post-upgrade lease from unscanned Mac: MUST skip local-only `legacy-ios-local`,
    // and only offer shared `C-LEGACY-SHARED` via opaque `cloud:<sha256>` handle.
    let mac_lease = lease_wanted(journal, cid_mac, 10, None).unwrap();
    assert_eq!(mac_lease.wanted.len(), 1);
    assert_eq!(
        mac_lease.wanted[0].cloud_id.as_deref(),
        Some("C-LEGACY-SHARED")
    );
    assert!(mac_lease.wanted[0].asset_id.starts_with("cloud:"));
    assert!(!mac_lease.wanted[0].can_report_gone);

    // Unscanned Mac cannot post `legacy-ios-local` or `legacy-ios-cloud` without matching cloud_id.
    assert!(matches!(
        receive_photo_copy(
            journal,
            cid_mac,
            "legacy-ios-local",
            None,
            &distinct_jpeg(101),
            None
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));
    assert!(matches!(
        receive_photo_copy(
            journal,
            cid_mac,
            "legacy-ios-cloud",
            None,
            &distinct_jpeg(101),
            None
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));
    assert!(matches!(
        receive_photo_copy(
            journal,
            cid_mac,
            "legacy-ios-cloud",
            Some("C-OTHER"),
            &distinct_jpeg(101),
            None,
        ),
        Err(crate::PhotoCopyError::NotWanted(_))
    ));

    // Legacy owner iPhone resumes its own local-only queue seamlessly with raw local ID.
    let phone_lease = lease_wanted(journal, cid_phone, 10, None).unwrap();
    assert_eq!(phone_lease.wanted.len(), 1);
    assert_eq!(phone_lease.wanted[0].asset_id, "legacy-ios-local");
    assert!(phone_lease.wanted[0].can_report_gone);
    assert!(matches!(
        receive_photo_copy(
            journal,
            cid_phone,
            "legacy-ios-local",
            None,
            &distinct_jpeg(102),
            None,
        )
        .unwrap(),
        CopyIngestOutcome::Received {
            duplicate: false,
            ..
        }
    ));
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn strict_revocation_rebuilds_during_a_surviving_scan() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let (removed, active, peer) = ("sha256:retired", "sha256:scanning", "sha256:peer");
    write_authorized_clients(journal, &[removed, active, peer]);
    let row = |id: &str| {
        row_with_cloud(
            id,
            None,
            match id {
                "old" => "2026-12-03T12:00:00Z",
                "second" => "2026-12-02T12:00:00Z",
                _ => "2026-12-01T12:00:00Z",
            },
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )
    };
    for (cid, id) in [(removed, "old"), (active, "keep")] {
        finish_device_scan(
            journal,
            cid,
            "Phone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row(id)],
        );
    }
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();
    assert_eq!(load_decisions(journal).unwrap().len(), 2);
    assert_eq!(
        lease_wanted(journal, active, 10, None)
            .unwrap()
            .wanted
            .len(),
        1
    );
    scan_start_with_client(
        journal,
        active,
        "Phone",
        "iphone",
        "authorized",
        2,
        std_catalog(),
        true,
        None,
        Some(27),
        Some("ios"),
    )
    .unwrap();
    scan_batch(journal, active, 0, vec![row("replacement")], Some(1)).unwrap();
    write_authorized_clients(journal, &[active, peer]);
    let holding = holding_root(journal);
    let selection = holding.join("selection/decisions.json");
    let wanted = holding.join("wanted/state.json");
    let before = (fs::read(&selection).unwrap(), fs::read(&wanted).unwrap());
    let saved = dir.path().join("saved");
    let scanner = device_scan_dir(journal, active);
    let batch = fs::read_dir(&scanner)
        .unwrap()
        .map(Result::unwrap)
        .find(|e| e.file_name().to_str().unwrap().starts_with("batch-"))
        .unwrap()
        .path();
    for path in [scanner.join("meta.json"), batch] {
        fs::rename(&path, &saved).unwrap();
        std::os::unix::fs::symlink("broken", &path).unwrap();
        assert!(revoke_device(journal, removed).is_err());
        assert_eq!(
            (fs::read(&selection).unwrap(), fs::read(&wanted).unwrap()),
            before
        );
        fs::remove_file(&path).unwrap();
        fs::rename(&saved, &path).unwrap();
    }
    let state = || {
        serde_json::from_slice::<serde_json::Value>(&fs::read(holding.join("state.json")).unwrap())
            .unwrap()
    };
    let progress = state();
    revoke_device(journal, removed).unwrap();
    let after = state();
    for key in [
        "scan_owner",
        "scan_items_total",
        "scan_items_checked",
        "scan_active",
        "scan_os_major",
        "scan_client_platform",
    ] {
        assert_eq!(progress[key], after[key], "{key}");
    }
    assert_eq!(after["scan_active"], true);
    let remaining = load_decisions(journal).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id, "keep");
    assert!(
        lease_wanted(journal, peer, 10, None)
            .unwrap()
            .wanted
            .is_empty()
    );
    scan_batch(journal, active, 1, vec![row("second")], Some(2)).unwrap();
    scan_finish(journal, active, Some(2), None, Some("authorized"), Some(0)).unwrap();
    assert_eq!(load_decisions(journal).unwrap().len(), 2);
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn strict_revocation_keeps_legacy_attribution_until_flat_files_are_gone() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid = "sha256:old";
    write_authorized_clients(journal, &[cid]);
    finish_device_scan(
        journal,
        cid,
        "Phone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        vec![row_with_cloud(
            "old",
            None,
            "2026-12-01T12:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    let holding = holding_root(journal);
    let blocked = holding.join("scan/batch-000000.json");
    fs::create_dir(&blocked).unwrap();
    let state = holding.join("state.json");
    let before = fs::read(&state).unwrap();
    write_authorized_clients(journal, &[]);
    assert!(revoke_device(journal, cid).is_err());
    assert_eq!(before, fs::read(&state).unwrap());
    fs::remove_dir(&blocked).unwrap();
    fs::write(&blocked, b"stale copy").unwrap();
    revoke_device(journal, cid).unwrap();
    assert!(!blocked.exists());
    assert!(!device_scan_dir(journal, cid).exists());
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
fn strict_revocation_refuses_bad_migration_target_and_ambiguous_receipt() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let (removed, other) = ("sha256:retired", "sha256:other");
    write_authorized_clients(journal, &[removed, other]);
    for (cid, id) in [(removed, "gone"), (other, "exclusive")] {
        finish_device_scan(
            journal,
            cid,
            "Phone",
            "iphone",
            Some(27),
            Some("ios"),
            std_catalog(),
            vec![row_with_cloud(
                id,
                None,
                if cid == other {
                    "2026-12-01T12:00:00Z"
                } else {
                    "2026-12-02T12:00:00Z"
                },
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
    }
    write_authorized_clients(journal, &[other]);
    let root = holding_root(journal);
    let state = root.join("state.json");
    let mut saved: serde_json::Value = serde_json::from_slice(&fs::read(&state).unwrap()).unwrap();
    saved["last_valid_scan_cid"] = json!(other);
    fs::write(&state, saved.to_string()).unwrap();
    let survivor = device_scan_dir(journal, other);
    let meta = survivor.join("meta.json");
    let backup = journal.join("saved");
    let batch = fs::read_dir(&survivor)
        .unwrap()
        .map(Result::unwrap)
        .find(|e| e.file_name().to_str().unwrap().starts_with("batch-"))
        .unwrap()
        .path();
    let bytes = fs::read(&batch).unwrap();
    let flat = root.join("scan/batch-000000.json");
    fs::write(&flat, b"stale").unwrap();
    fs::rename(&meta, &backup).unwrap();
    std::os::unix::fs::symlink("broken", &meta).unwrap();
    assert!(revoke_device(journal, removed).is_err());
    assert_eq!(fs::read(&flat).unwrap(), b"stale");
    assert_eq!(fs::read(&batch).unwrap(), bytes);
    fs::remove_file(&meta).unwrap();
    fs::rename(backup, meta).unwrap();

    // The same survivor can instead be between swap renames with a
    // stale but well-formed inventory at the pre-upgrade location.
    let stale = device_scan_dir(journal, removed).join(batch.file_name().unwrap());
    assert_ne!(fs::read(&stale).unwrap(), bytes);
    fs::copy(stale, &flat).unwrap();
    fs::rename(&survivor, survivor.with_extension("old")).unwrap();

    let hash = crate::received::id_hash("asset", "exclusive");
    let file = journal
        .join("config/photos/received")
        .join(&hash[..2])
        .join(format!("{hash}.json"));
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, b"{").unwrap();
    let selection = root.join("selection/decisions.json");
    let before = fs::read(&selection).unwrap();
    assert!(revoke_device(journal, removed).is_err());
    assert_eq!(fs::read(&selection).unwrap(), before);
    assert_eq!(fs::read(&file).unwrap(), b"{");
    assert!(!flat.exists());
    fs::remove_file(&file).unwrap();
    revoke_device(journal, removed).unwrap();
    let verify_survivor = || {
        assert_eq!(fs::read(&batch).unwrap(), bytes);
        let remaining = load_decisions(journal).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].id, "exclusive");
    };
    verify_survivor();
    crate::holding::rebuild_from_plain_json(journal).unwrap();
    verify_survivor();
}

#[test]
fn apple_membership_follows_the_selected_id_and_device_mode() {
    let mut z = make_row("z", "2026-01-01T00:00:00Z", &[SMART_RECENTS]);
    z.source_type = Some("cloud_shared".into());
    let a = make_row("a", "2026-01-02T00:00:00Z", &[SMART_CAPTURED_BY_ME]);
    let phone = DeviceScanSlice {
        cid: "phone",
        rows: &[a, z.clone()],
        smart_catalog: Some(&std_catalog()),
        opts: &SmartAlbumContractOptions::strict(),
    };
    let mac = DeviceScanSlice {
        cid: "mac",
        rows: &[z],
        smart_catalog: Some(&recents_only_catalog()),
        opts: &SmartAlbumContractOptions {
            os_major: Some(15),
            client_platform: Some("macos".into()),
            ..Default::default()
        },
    };
    let select = |slices: &[DeviceScanSlice<'_>]| {
        let result = select_multi_device_library_rows(
            slices,
            &SelectionConfig::v2(),
            &OwnerCorrections::default(),
            &Default::default(),
            &Default::default(),
            str::to_owned,
            "UTC",
            GeoResolver::shared(),
        )
        .unwrap();
        assert_eq!(
            result.output.summary.decisions_sha256,
            crate::selection::canonical_sha256(&result.output.decisions)
        );
        result.output.decisions
    };
    let single = select(&[phone]);
    assert_eq!(single[0].id, "z");
    assert!(!single[0].in_cloud_shared);
    assert_eq!(single[1].id, "a");
    assert!(single[1].in_cbm);
    assert!(select(&[mac])[0].in_cloud_shared);
    let mixed = select(&[phone, mac]);
    assert_eq!(mixed[0].id, "dev:mac:z");
    assert!(mixed[0].in_cloud_shared);
    assert_eq!(mixed[1].id, "z");
    assert!(!mixed[1].in_cloud_shared);
    assert!(mixed[2].in_cbm);
    assert!(select(&[]).is_empty());
}

fn scan_phone(root: &Path, cid: &str, rows: Vec<ScanAssetRow>) {
    finish_device_scan(
        root,
        cid,
        "Phone",
        "iphone",
        Some(27),
        Some("ios"),
        std_catalog(),
        rows,
    );
}
fn apple_picture(local: &str, cloud: &str) -> ScanAssetRow {
    row_with_cloud(
        local,
        Some(cloud),
        "2026-12-05T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    )
}
fn accepted_apple(root: &Path, cid: &str, id: &str, cloud: Option<&str>) -> std::path::PathBuf {
    let CopyIngestOutcome::Received {
        day,
        stream,
        segment,
        ..
    } = receive_photo_copy(root, cid, id, cloud, &distinct_jpeg(204), None).unwrap()
    else {
        panic!("receipt")
    };
    root.join("chronicle")
        .join(day)
        .join(stream)
        .join(segment)
        .join(LIBRARY_PHOTO_RAW)
}
fn empty_detector(root: &Path) -> StubDetector {
    StubDetector {
        encoder: seed_meeting_person(root, "person", "Person", 3),
        faces: vec![],
    }
}

#[test]
fn apple_recovery_first_choice_retains_the_offline_floor() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let cid = "sha256:phone";
    write_authorized_clients(root, &[cid]);
    scan_phone(root, cid, vec![apple_picture("offline", "C")]);
    let none = RangeSpec::Preset("none".into());
    let all = RangeSpec::Preset("all".into());
    choose_range(root, &none).unwrap();
    set_paused(root, true).unwrap();
    let mut state = crate::holding::load_holding_state(root).unwrap();
    state.chosen_at = Some("2026-12-04T12:00:00Z".into());
    state.range_start_at = state.chosen_at.clone();
    fs::write(
        holding_root(root).join("state.json"),
        serde_json::to_vec(&state).unwrap(),
    )
    .unwrap();
    choose_range(root, &none).unwrap();
    let saved = crate::holding::load_holding_state(root).unwrap();
    assert_eq!(saved.chosen_at, state.chosen_at);
    assert_eq!(saved.range_start_at, state.range_start_at);
    assert!(saved.paused);
    assert!(choose_range(root, &all).is_err());
    set_paused(root, false).unwrap();
    assert_eq!(
        lease_wanted(root, cid, 10, None).unwrap().wanted[0].asset_id,
        "offline"
    );
    widen_range(root, &all).unwrap();
    assert!(choose_range(root, &none).is_err());
    turn_off(root).unwrap();
    scan_phone(root, cid, vec![apple_picture("offline", "C")]);
    choose_range(root, &all).unwrap();
}

#[test]
fn apple_recovery_own_cloud_receipt_is_not_a_duplicate() {
    for orphan in [false, true] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let (a, b) = ("sha256:a", "sha256:b");
        write_authorized_clients(root, &[a, b]);
        scan_phone(root, a, vec![apple_picture("x", "C")]);
        choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
        let raw = accepted_apple(root, a, "x", Some("C"));
        let detector = empty_detector(root);
        let read =
            || process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false);
        crate::raw::STOP_BEFORE_RESULT.set(true);
        assert_eq!(read().unwrap_err(), "interrupted before photo result");
        assert!(
            crate::received::lookup_cloud_only(root, "C")
                .unwrap()
                .is_some()
        );
        if orphan {
            write_authorized_clients(root, &[b]);
            remove_unpaired_holding_device(root, a).unwrap();
            scan_phone(root, b, vec![apple_picture("y", "D")]);
        } else {
            scan_phone(root, a, vec![apple_picture("x", "C")]);
        }
        assert!(raw.is_file(), "orphan {orphan}");
        assert!(read().unwrap());
        assert!(!raw.exists());
        assert!(
            crate::received::lookup_cloud_only(root, "C")
                .unwrap()
                .is_some()
        );
    }
}

#[test]
fn apple_recovery_authorized_peer_can_finish_after_access_loss() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (a, b) = ("sha256:a", "sha256:b");
    write_authorized_clients(root, &[a, b]);
    scan_phone(root, a, vec![apple_picture("x", "C")]);
    scan_phone(root, b, vec![apple_picture("y", "C")]);
    choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
    let raw = accepted_apple(root, a, "x", Some("C"));
    let detector = empty_detector(root);
    let read = || process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false);
    update_device_status(
        root,
        a,
        Some("Phone"),
        Some("iphone"),
        Some("denied"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
    set_paused(root, true).unwrap();
    assert!(!read().unwrap());
    assert!(raw.is_file());
    set_paused(root, false).unwrap();
    assert!(read().unwrap());
    assert!(!raw.exists());
    assert!(lease_wanted(root, b, 10, None).unwrap().wanted.is_empty());
}

#[test]
fn apple_recovery_unpaired_submitter_with_peer_and_unrelated_access_loss() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let (a, b, c) = ("sha256:a", "sha256:b", "sha256:c");
    write_authorized_clients(root, &[a, b, c]);
    scan_phone(root, a, vec![apple_picture("x", "C")]);
    scan_phone(root, b, vec![apple_picture("y", "C")]);
    scan_phone(
        root,
        c,
        vec![row_with_cloud(
            "z",
            Some("D"),
            "2026-12-06T08:00:00Z",
            &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
        )],
    );
    choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
    let raw = accepted_apple(root, a, "x", Some("C"));
    let detector = empty_detector(root);
    write_authorized_clients(root, &[b, c]);
    remove_unpaired_holding_device(root, a).unwrap();
    update_device_status(
        root,
        c,
        Some("Phone"),
        Some("iphone"),
        Some("denied"),
        Some(0),
        Some(false),
        Some(true),
    )
    .unwrap();
    let ready = generated(
        r#"{"description":"blue hills","visible_text":null,"belonging_class":"lived_moment"}"#,
    );
    assert!(
        process_raw_photo_with(
            root,
            &raw,
            &SeqWire::new(vec![Ok(ready)]),
            &detector,
            &|| false
        )
        .unwrap()
    );
    assert!(
        solstone_core_segment::photo_observation::read_photo_observation(raw.parent().unwrap())
            .is_some()
    );
}

#[test]
fn apple_recovery_favorite_reopens_a_face_rejection() {
    for (delta, cut) in [(false, false), (true, false), (true, true)] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let cid = "sha256:phone";
        write_authorized_clients(root, &[cid]);
        let detector = empty_detector(root);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"),r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#).unwrap();
        let own = apple_picture("owner", "C");
        let mut other = make_row("saved", "2026-12-05T12:20:00Z", &[SMART_RECENTLY_SAVED]);
        scan_phone(root, cid, vec![own.clone(), other.clone()]);
        choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
        let raw = accepted_apple(root, cid, "saved", None);
        crate::raw::STOP_AFTER_RESULT.set(cut);
        let finish =
            || process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false);
        if cut {
            assert!(finish().is_err());
        } else {
            assert!(finish().unwrap());
        }
        let wanted = || {
            lease_wanted(root, cid, 10, None)
                .unwrap()
                .wanted
                .iter()
                .any(|w| w.asset_id == "saved")
        };
        assert!(!wanted());
        other.favorite = true;
        if delta {
            scan_changes(
                root,
                cid,
                vec![other],
                vec![],
                None,
                Some("authorized"),
                Some(0),
            )
            .unwrap();
        } else {
            scan_phone(root, cid, vec![own, other]);
        }
        assert!(
            load_decisions(root)
                .unwrap()
                .iter()
                .any(|d| d.id == "saved" && d.decision == DecisionKind::Keep)
        );
        if cut {
            assert!(finish().unwrap());
        }
        assert!(wanted(), "delta {delta} cut {cut}");
        assert!(accepted_apple(root, cid, "saved", None).is_file());
    }
}

#[test]
fn apple_recovery_donor_marks_are_used_in_selection() {
    for (a, b) in [("sha256:a", "sha256:b"), ("sha256:b", "sha256:a")] {
        for keyword in [false, true] {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path();
            write_authorized_clients(root, &[a, b]);
            let winner = row_with_cloud(
                "phone",
                Some("C"),
                "2026-12-05T12:20:00Z",
                &[SMART_RECENTLY_SAVED],
            );
            scan_phone(root, a, vec![winner.clone()]);
            let mut donor = winner;
            donor.id = "peer".into();
            donor.extended = Some(if keyword {
                AssetExtended {
                    keywords: vec!["trip".into()],
                    ..Default::default()
                }
            } else {
                AssetExtended {
                    caption: Some("trip".into()),
                    ..Default::default()
                }
            });
            scan_phone(root, b, vec![donor]);
            let rows = load_decisions(root).unwrap();
            assert_eq!(rows.len(), 1);
            assert_eq!(rows[0].id, "phone");
            assert_eq!(rows[0].decision, DecisionKind::Keep, "{a} {keyword}");
            choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
            assert_eq!(
                lease_wanted(root, b, 1, None).unwrap().wanted[0].asset_id,
                "peer"
            );
        }
    }
}

#[test]
fn apple_recovery_peer_retry_does_not_own_the_scanners_local_id() {
    use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
    use solstone_core_generate::{RefusalReason, RefusedResponse};
    for scenario in ["scan first", "repair first", "old retry"] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let (a, b) = ("sha256:a", "sha256:b");
        write_authorized_clients(root, &[a, b]);
        let detector = empty_detector(root);
        scan_phone(root, a, vec![apple_picture("x", "C")]);
        choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
        let handle = lease_wanted(root, b, 1, None).unwrap().wanted[0]
            .asset_id
            .clone();
        let raw = accepted_apple(root, b, &handle, Some("C"));
        let wire = SeqWire::new(vec![Ok(GenerateResponse::Refused(RefusedResponse {
            id: None,
            reason: RefusalReason::AttestationStale,
            reason_code: None,
            retryable: true,
            blocking: false,
            reset_at_ms: None,
            provider: None,
            detail: "incomplete-json: unexpected eof".into(),
        }))]);
        assert!(process_raw_photo_with(root, &raw, &wire, &detector, &|| false).unwrap());
        let path = raw.parent().unwrap().join(LIBRARY_PHOTO_RESULT);
        let proof =
            || serde_json::from_slice::<serde_json::Value>(&fs::read(&path).unwrap()).unwrap();
        let mut retry = proof();
        assert_eq!(retry["cloud_peer_supply"], true);
        retry["retry_after"] = json!(1);
        fs::write(&path, serde_json::to_vec(&retry).unwrap()).unwrap();
        let ready = generated(
            r#"{"description":"blue hills","visible_text":null,"belonging_class":"lived_moment"}"#,
        );
        assert!(
            process_raw_photo_with(
                root,
                &raw,
                &SeqWire::new(vec![Ok(ready)]),
                &detector,
                &|| false
            )
            .unwrap()
        );
        assert_eq!(proof()["cloud_peer_supply"], true);
        if scenario == "old retry" {
            // Older retries retained the sender but lost the peer marker.
            let mut prior = proof();
            prior.as_object_mut().unwrap().remove("cloud_peer_supply");
            fs::write(&path, serde_json::to_vec(&prior).unwrap()).unwrap();
            // An old copy of the receipt still finds the evidence of a peer.
            let mut receipt = crate::received::lookup_cloud_only(root, "C")
                .unwrap()
                .unwrap();
            receipt.schema = 1;
            assert_eq!(crate::raw::receipt_owner_cid(root, &receipt), None);
        } else {
            fs::remove_file(&path).unwrap();
        }
        let repair = || {
            process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false)
                .unwrap();
            assert_eq!(proof()["cloud_peer_supply"], true);
        };
        if scenario == "repair first" {
            repair();
        }
        write_authorized_clients(root, &[b]);
        remove_unpaired_holding_device(root, a).unwrap();
        scan_phone(root, b, vec![apple_picture("x", "D")]);
        assert!(
            crate::received::lookup_cloud_only(root, "D")
                .unwrap()
                .is_none(),
            "crossed alias, {scenario}"
        );
        if scenario == "scan first" {
            repair();
        }
        assert!(
            crate::received::lookup_cloud_only(root, "D")
                .unwrap()
                .is_none()
        );
        assert_eq!(
            lease_wanted(root, b, 1, None).unwrap().wanted[0]
                .cloud_id
                .as_deref(),
            Some("D")
        );
    }
}

#[test]
fn apple_recovery_favorite_after_canonical_change() {
    for (delta, cut) in [(false, false), (true, false), (true, true)] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let cid = "sha256:phone";
        let peer = "sha256:peer";
        write_authorized_clients(root, &[cid, peer]);
        let detector = empty_detector(root);
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(root.join("config/journal.json"),r#"{"photos_library":{"enabled":true},"faces":{"enabled":true,"photo_match_enabled":true}}"#).unwrap();
        let own = apple_picture("owner", "C");
        let mut other = make_row("saved", "2026-12-05T12:20:00Z", &[SMART_RECENTLY_SAVED]);
        other.cloud_id = Some("cloud-saved".into());
        scan_phone(root, cid, vec![own.clone(), other.clone()]);
        choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
        let raw = accepted_apple(root, cid, "saved", Some("cloud-saved"));
        crate::raw::STOP_AFTER_RESULT.set(cut);
        let finish =
            || process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false);
        if cut {
            assert!(finish().is_err());
        } else {
            assert!(finish().unwrap());
        }
        other.id = "favorite".into();
        scan_phone(root, peer, vec![own.clone(), other.clone()]);
        write_authorized_clients(root, &[peer]);
        remove_unpaired_holding_device(root, cid).unwrap();
        let wanted = || {
            lease_wanted(root, peer, 10, None)
                .unwrap()
                .wanted
                .iter()
                .any(|w| w.asset_id == "favorite")
        };
        assert!(!wanted());
        other.favorite = true;
        if delta {
            scan_changes(
                root,
                peer,
                vec![other],
                vec![],
                None,
                Some("authorized"),
                Some(0),
            )
            .unwrap();
        } else {
            scan_phone(root, peer, vec![own, other]);
        }
        assert!(
            load_decisions(root)
                .unwrap()
                .iter()
                .any(|d| d.id == "favorite" && d.decision == DecisionKind::Keep)
        );
        if cut {
            assert!(finish().unwrap());
        }
        assert!(wanted(), "delta {delta} cut {cut}");
        assert!(accepted_apple(root, peer, "favorite", Some("cloud-saved")).is_file());
    }
}

/// Receipts saved before the segment index existed name no sources, so asking
/// who sent one must not read every other receipt. The status read asks once
/// for each photo.
#[test]
fn an_old_photos_sender_is_known_without_reading_the_other_receipts() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let cid = "sha256:phone";
    let receipt = kept_before_the_segment_index(root, cid, Some("C"));
    let received = root.join("config/photos/received");
    let other = received.join("ff");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join(format!("{}.json", "f".repeat(64))), "{").unwrap();

    assert_eq!(
        crate::raw::receipt_owner_cid(root, &receipt).as_deref(),
        Some(cid)
    );
}

/// One kept photo whose receipt is as it was before the segment index.
fn kept_before_the_segment_index(
    root: &Path,
    cid: &str,
    cloud: Option<&str>,
) -> crate::received::PhotoReceipt {
    write_authorized_clients(root, &[cid]);
    let detector = empty_detector(root);
    scan_phone(root, cid, vec![legacy_row(cloud)]);
    choose_range(root, &RangeSpec::Preset("all".into())).unwrap();
    let raw = accepted_apple(root, cid, "x", cloud);
    assert!(
        process_raw_photo_with(root, &raw, &SeqWire::new(vec![]), &detector, &|| false).unwrap()
    );
    let mut receipt = crate::received::lookup_received(root, "x", cloud)
        .unwrap()
        .unwrap();
    receipt.schema = 1;
    let received = root.join("config/photos/received");
    fs::remove_dir_all(&received).unwrap();
    solstone_core_segment::photo_receipt::JournalPhotoReceiptStore::new(root)
        .upsert_legacy_library_receipt("x", cloud, &receipt.to_record())
        .unwrap();
    fs::remove_dir_all(received.join("idx")).unwrap();
    receipt
}

fn legacy_row(cloud: Option<&str>) -> ScanAssetRow {
    row_with_cloud(
        "x",
        cloud,
        "2026-12-05T12:00:00Z",
        &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
    )
}

#[test]
fn an_old_local_photo_stays_with_its_sender_after_learning_a_cloud_id() {
    use solstone_core_format::content::LIBRARY_PHOTO_RESULT;

    for scenario in ["learned", "previous repair", "missing result"] {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let cid = "sha256:phone";
        let original = kept_before_the_segment_index(root, cid, None);
        scan_phone(root, cid, vec![legacy_row(Some("C"))]);
        let learned = crate::received::lookup_cloud_only(root, "C")
            .unwrap()
            .unwrap();
        assert!(original.same_receipt(&learned));
        let dir = root
            .join("chronicle")
            .join(&original.day)
            .join(&original.stream)
            .join(&original.segment);
        let result = dir.join(LIBRARY_PHOTO_RESULT);
        if scenario == "previous repair" {
            let mut proof: serde_json::Value =
                serde_json::from_slice(&fs::read(&result).unwrap()).unwrap();
            proof["cloud_peer_supply"] = json!(true);
            fs::write(&result, proof.to_string()).unwrap();
        } else if scenario == "missing result" {
            fs::remove_file(&result).unwrap();
            process_raw_photo_with(
                root,
                &dir.join(LIBRARY_PHOTO_RAW),
                &SeqWire::new(vec![]),
                &empty_detector(root),
                &|| false,
            )
            .unwrap();
            let proof: serde_json::Value =
                serde_json::from_slice(&fs::read(&result).unwrap()).unwrap();
            assert_ne!(proof["cloud_peer_supply"], true);
        }
        assert_eq!(
            crate::raw::receipt_owner_cid(root, &learned).as_deref(),
            Some(cid),
            "{scenario}"
        );
        scan_phone(root, cid, vec![legacy_row(None)]);
        assert!(lease_wanted(root, cid, 10, None).unwrap().wanted.is_empty());
        let other = "sha256:other";
        write_authorized_clients(root, &[cid, other]);
        scan_phone(
            root,
            other,
            vec![row_with_cloud(
                "x",
                Some("D"),
                "2026-12-06T09:00:00Z",
                &[SMART_RECENTS, SMART_CAPTURED_BY_ME],
            )],
        );
        assert!(
            crate::received::lookup_cloud_only(root, "D")
                .unwrap()
                .is_none()
        );
        let other_lease = lease_wanted(root, other, 10, None).unwrap();
        assert_eq!(
            other_lease.wanted.len(),
            1,
            "{scenario}: {:?} {:?}",
            load_decisions(root),
            load_wanted_state(root)
        );
    }
}
