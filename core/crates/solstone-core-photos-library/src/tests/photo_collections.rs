// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Fixture-driven tests for the Apple input adapter, folder input adapter,
//! source-neutral photo selector, legacy lifecycle, and upgrade/restart
//! compatibility of pre-existing pending photo copies.

use std::collections::BTreeMap;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use solstone_core_callosum::{
    DeviceIngestEvent, DurableEvent, FileDescriptor, append_durable_event,
};
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT};
use solstone_core_format::photo_collection::{
    CandidateAuthorship, CaptureTimeEvidence, CaptureTimePrecision, CaptureTimeProvenance,
    CaptureTimeQualification, CloudAvailability, FolderInterpretation, FolderPhotoCandidate,
    MetadataProvenance, RatedValue,
};
use solstone_core_segment::photo_receipt::{
    PHOTO_RECEIPT_SCHEMA_V1, PhotoReceiptRecord, ReceiptAliasKey,
};

use super::*;
use crate::apple_adapter::{select_library_rows, validate_smart_album_contract};
use crate::folder_adapter::select_folder_candidates;
use crate::holding::{WantedAssetStatus, load_wanted_state};
use crate::received::id_hash;
use crate::selection::left_out_bucket;
use crate::types::{
    AssetDecision, LeftOutRecord, MomentRecord, RoutinePlacesModel, SelectionSummary,
};

const PUBLISHED_FIXTURES: &str = include_str!(
    "../../../../../docs/openapi/client-ingest-contract/fixtures/photo-collections.json"
);

fn load_fixtures() -> Value {
    serde_json::from_str(PUBLISHED_FIXTURES).expect("parse published photo-collections fixture")
}

#[test]
fn apple_adapter_matches_pre_change_32233bd407_oracle_identically() {
    let fixtures = load_fixtures();
    let oracle = &fixtures["apple_selection_oracle"];
    let catalog: Vec<SmartAlbumCatalogEntry> =
        serde_json::from_value(oracle["smart_catalog"].clone()).expect("catalog");
    let corrections: OwnerCorrections =
        serde_json::from_value(oracle["corrections"].clone()).expect("corrections");
    let rows: Vec<ScanAssetRow> = serde_json::from_value(oracle["rows"].clone()).expect("rows");

    let expected_summary: SelectionSummary =
        serde_json::from_value(oracle["expected"]["summary"].clone()).expect("summary");
    let expected_decisions: Vec<AssetDecision> =
        serde_json::from_value(oracle["expected"]["decisions"].clone()).expect("decisions");
    let expected_left_out: Vec<LeftOutRecord> =
        serde_json::from_value(oracle["expected"]["left_out"].clone()).expect("left_out");
    let expected_moments: Vec<MomentRecord> =
        serde_json::from_value(oracle["expected"]["moments"].clone()).expect("moments");
    let expected_routine: RoutinePlacesModel =
        serde_json::from_value(oracle["expected"]["routine_places"].clone()).expect("routine");

    let actual = select_library_rows(
        &rows,
        &SelectionConfig::v2(),
        &corrections,
        Some(&catalog),
        GeoResolver::shared(),
    )
    .expect("oracle selection succeeds");

    // Guard oracle richness so the equivalence proof cannot go vacuous.
    assert!(actual.routine_places.routine_count >= 1);
    assert!(
        actual
            .routine_places
            .clusters
            .iter()
            .any(|c| c.is_routine && c.coarse_place.is_some()),
        "bundled area-tier lookup must resolve coarse_place"
    );
    let by_id: BTreeMap<&str, &AssetDecision> = actual
        .decisions
        .iter()
        .map(|d| (d.id.as_str(), d))
        .collect();
    assert_eq!(
        by_id["burst-p1-non"].detail,
        "Non-representative frame of an own burst"
    );
    assert_eq!(by_id["burst-r3-a"].detail, "Non-selected burst frame");
    assert_eq!(by_id["dual-unmarked"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["dual-unmarked"].reason, "recently_saved");
    assert_eq!(by_id["dual-marked"].decision, DecisionKind::Keep);
    assert_eq!(
        by_id["dual-marked"].admitted_via_mark_source.as_deref(),
        Some("recently_saved")
    );
    assert_eq!(
        by_id["dual-marked-neighbor"].decision,
        DecisionKind::StageOthersFaceCheck
    );
    assert_eq!(by_id["fav-pair-1"].decision, DecisionKind::Keep);
    assert_eq!(by_id["fav-pair-2"].decision, DecisionKind::Keep);

    // Exact pre-change SHA-256 digests captured on unmodified 32233bd407.
    assert_eq!(
        actual.summary.decisions_sha256,
        "982c11a94cbf5dadc3d2feb883e54c0ad0a94320af5542aa1b27575213de22f0"
    );
    assert_eq!(
        actual.summary.left_out_sha256,
        "2c61d443d486acdfdb6a4cfa6ce62acb514e0092a96e068e70d445d9860fff8f"
    );
    assert_eq!(
        actual.summary.moments_sha256,
        "ebc06e2416fbe7d5e0ce17375ab46368448cedae2d2284e7b959c27aa84e1b98"
    );

    assert_eq!(actual.decisions, expected_decisions);
    assert_eq!(actual.left_out, expected_left_out);
    assert_eq!(actual.moments, expected_moments);
    assert_eq!(actual.routine_places, expected_routine);
    assert_eq!(actual.summary, expected_summary);
}

#[test]
fn apple_adapter_album_drift_negative_cases_fail_loudly() {
    let fixtures = load_fixtures();
    let cases = fixtures["apple_album_drift_negative_cases"]
        .as_array()
        .expect("drift cases");
    assert_eq!(cases.len(), 4);
    for case in cases {
        let id = case["id"].as_str().expect("id");
        let catalog: Option<Vec<SmartAlbumCatalogEntry>> = if case["smart_catalog"].is_null() {
            None
        } else {
            Some(serde_json::from_value(case["smart_catalog"].clone()).expect("catalog"))
        };
        let rows: Vec<ScanAssetRow> = serde_json::from_value(case["rows"].clone()).expect("rows");
        let needle = case["expected_error_substring"].as_str().expect("needle");

        let Err(err) = validate_smart_album_contract(&rows, catalog.as_deref()) else {
            panic!("{id}: validate must fail");
        };
        assert!(
            err.0.contains(needle),
            "{id}: expected '{needle}' in '{}'",
            err.0
        );
        let Err(err2) = select_library_rows(
            &rows,
            &SelectionConfig::v2(),
            &OwnerCorrections::default(),
            catalog.as_deref(),
            GeoResolver::shared(),
        ) else {
            panic!("{id}: select_library_rows must fail");
        };
        assert!(err2.0.contains(needle), "{id}");
    }
}

#[test]
fn folder_adapter_personal_collection_truthfulness() {
    let fixtures = load_fixtures();
    let block = &fixtures["folder_selection_fixtures"]["personal_collection"];
    let interp: FolderInterpretation =
        serde_json::from_value(block["interpretation"].clone()).expect("interpretation");
    let corrections: OwnerCorrections =
        serde_json::from_value(block["corrections"].clone()).expect("corrections");
    let candidates: Vec<FolderPhotoCandidate> =
        serde_json::from_value(block["candidates"].clone()).expect("candidates");

    let out = select_folder_candidates(
        &candidates,
        interp,
        &SelectionConfig::v2(),
        &corrections,
        GeoResolver::shared(),
    );
    let by_id: BTreeMap<&str, &crate::selection::PhotoDecision> =
        out.decisions.iter().map(|d| (d.id.as_str(), d)).collect();

    // GPS-located LocalWallTime resolved before routine-place learning.
    assert_eq!(out.routine_places.routine_count, 1);
    assert_eq!(
        out.routine_places.home_timezone.as_deref(),
        Some("America/Denver")
    );
    let h1 = by_id["pf-home-1"];
    assert_eq!(
        h1.time_qualification,
        CaptureTimeQualification::ResolvedFromLocation
    );
    assert_eq!(h1.tz_source.as_deref(), Some("location_resolved_local"));
    assert_eq!(h1.timezone.as_deref(), Some("America/Denver"));
    assert!(h1.captured_at.is_some());
    assert!(h1.coarse_place.is_some());

    // ExactInstant with recorded_offset survives nearby GPS photo (90 min away in Tokyo)
    // and preserves UTC midnight date rollover (2026-05-12T02:30Z - 04:00 -> 2026-05-11).
    let off = by_id["pf-recorded-offset-rollover"];
    assert_eq!(off.tz_source.as_deref(), Some("recorded_offset"));
    assert_eq!(off.timezone, None);
    assert_eq!(off.utc_offset_seconds, Some(-14400));
    assert_eq!(off.local_date.as_deref(), Some("2026-05-11"));
    assert_eq!(off.local_iso.as_deref(), Some("2026-05-11T22:30:00-04:00"));

    // LocalWithoutOffset clock domain stays isolated from interleaved ExactInstant.
    let lp1 = by_id["pf-local-pair-1"];
    let lp2 = by_id["pf-local-pair-2"];
    let ei = by_id["pf-exact-interleaved"];
    assert_eq!(
        lp1.time_qualification,
        CaptureTimeQualification::LocalWithoutOffset
    );
    assert_eq!(lp1.timezone, None);
    assert_eq!(lp1.utc_offset_seconds, None);
    assert_eq!(lp1.captured_at, None);
    assert_eq!(lp1.tz_source.as_deref(), Some("local_without_offset"));
    assert_eq!(lp1.local_iso.as_deref(), Some("2026-06-01T09:00:00"));
    assert_eq!(lp1.moment_id, lp2.moment_id);
    assert_ne!(lp1.moment_id, ei.moment_id);
    // lp1 and lp2 are 4 s apart -> collapsed into one close group despite interleaved ei.
    assert!(
        (lp1.decision == DecisionKind::Keep
            && lp2.collapsed_into.as_deref() == Some("pf-local-pair-1"))
            || (lp2.decision == DecisionKind::Keep
                && lp1.collapsed_into.as_deref() == Some("pf-local-pair-2")),
        "interleaved exact instant must neither split nor merge local_without_offset pair"
    );
    assert_eq!(ei.decision, DecisionKind::Keep);
    assert_eq!(
        ei.time_qualification,
        CaptureTimeQualification::ExactInstant
    );

    // Distinct civil timestamps (never epoch 0.0).
    let next_day = by_id["pf-local-next-day"];
    assert_eq!(next_day.local_date.as_deref(), Some("2026-06-02"));
    assert!(next_day.captured_ts > lp1.captured_ts);
    assert!(lp1.captured_ts > 0.0);

    // Minute-precision LocalWithoutOffset skips 10 s close collapse, joins 5-minute moment.
    let m1 = by_id["pf-minute-1"];
    let m2 = by_id["pf-minute-2"];
    assert_eq!(m1.decision, DecisionKind::Keep);
    assert_eq!(m2.decision, DecisionKind::Keep);
    assert_eq!(m1.moment_id, m2.moment_id);
    assert!(m1.moment_id.is_some());

    // Day-precision LocalWithoutOffset skips both collapse and sub-day moments.
    let d1 = by_id["pf-day-1"];
    let d2 = by_id["pf-day-2"];
    assert_eq!(d1.decision, DecisionKind::Keep);
    assert_eq!(d2.decision, DecisionKind::Keep);
    assert_eq!(d1.moment_id, None);
    assert_eq!(d2.moment_id, None);
    assert_eq!(d1.local_hm, None);

    // Two undated photos sharing identical bulk-copy file_modified_at stay separate LeftOut.
    for id in ["pf-undated-bulk-1", "pf-undated-bulk-2"] {
        let u = by_id[id];
        assert_eq!(u.decision, DecisionKind::LeftOut, "{id}");
        assert_eq!(u.reason, "missing_capture_date", "{id}");
        assert_eq!(u.time_qualification, CaptureTimeQualification::Missing);
        assert_eq!(u.local_date, None);
        assert_eq!(u.local_iso, None);
        assert_eq!(u.local_hm, None);
        assert_eq!(u.timezone, None);
        assert_eq!(u.utc_offset_seconds, None);
        assert_eq!(u.tz_source, None);
        assert_eq!(u.moment_id, None);
        assert_eq!(u.collapsed_into, None);
    }

    // Undated photo with positive XMP rating preserves owner marks for review UI.
    let ur = by_id["pf-undated-rated"];
    assert_eq!(ur.decision, DecisionKind::LeftOut);
    assert_eq!(ur.reason, "missing_capture_date");
    assert!(ur.owner_marked);
    assert_eq!(ur.owner_marks, vec!["rating".to_owned()]);

    // Undated photo with explicit keep_assets override is kept individually ungrouped.
    let uo = by_id["pf-undated-override"];
    assert_eq!(uo.decision, DecisionKind::Keep);
    assert_eq!(uo.moment_id, None);
    assert_eq!(uo.collapsed_into, None);
    assert_eq!(uo.owner_marks, vec!["owner_rule".to_owned()]);

    // Malformed EXIF timestamps degrade to missing_capture_date (never epoch 0).
    for id in ["pf-malformed-zeros", "pf-malformed-feb30"] {
        let m = by_id[id];
        assert_eq!(m.decision, DecisionKind::LeftOut, "{id}");
        assert_eq!(m.reason, "missing_capture_date", "{id}");
        assert_eq!(m.time_qualification, CaptureTimeQualification::Missing);
    }

    // Cloud-only placeholder still runs metadata selection normally.
    let cloud = by_id["pf-cloud-only"];
    assert_eq!(cloud.decision, DecisionKind::Keep);
    assert_eq!(cloud.reason, "collection_photo_single");
    assert_eq!(cloud.availability, CloudAvailability::CloudOnly);

    // Solo personal-collection photo keeps collection_photo_single (not own_photo_single).
    let solo = by_id["pf-solo-collection"];
    assert_eq!(solo.decision, DecisionKind::Keep);
    assert_eq!(solo.reason, "collection_photo_single");
    assert_eq!(solo.authorship, CandidateAuthorship::PersonalCollection);

    // Bucket mapping preserves all 6 Apple buckets and keeps new folder buckets distinct.
    assert_eq!(left_out_bucket("uncertain_authorship"), Some("uncertain"));
    assert_eq!(left_out_bucket("missing_capture_date"), Some("undated"));
    assert_eq!(left_out_bucket("rejected_rating"), Some("rejected"));
    assert_eq!(left_out_bucket("recently_saved"), Some("saved_and_shared"));
    assert_eq!(left_out_bucket("burst_non_pick"), Some("near_duplicates"));
    assert_eq!(left_out_bucket("moment_capped"), Some("busy_moments"));
    assert_eq!(left_out_bucket("screenshot"), Some("screenshots"));
    assert_eq!(left_out_bucket("video"), Some("videos"));
    assert_eq!(left_out_bucket("noise"), Some("noise"));
    assert_eq!(left_out_bucket("hidden"), None);
}

#[test]
fn folder_adapter_mixed_folder_ambiguous_sidecars_and_non_finite_ratings() {
    let fixtures = load_fixtures();
    let block = &fixtures["folder_selection_fixtures"]["mixed_folder"];
    let interp: FolderInterpretation =
        serde_json::from_value(block["interpretation"].clone()).expect("interpretation");
    let corrections: OwnerCorrections =
        serde_json::from_value(block["corrections"].clone()).expect("corrections");
    let mut candidates: Vec<FolderPhotoCandidate> =
        serde_json::from_value(block["candidates"].clone()).expect("candidates");

    // Add non-finite rating candidate (cannot appear in JSON) to confirm safe handling.
    let nan_cand = FolderPhotoCandidate {
        candidate_id: "mx-nan-rating".to_owned(),
        item_id: "mx-item-nan".to_owned(),
        relative_path: "2026/07/nan.jpg".to_owned(),
        media_type: "photo".to_owned(),
        capture_time: CaptureTimeEvidence::ExactInstant {
            instant: "2026-07-20T12:00:00Z".to_owned(),
            recorded_offset_seconds: None,
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::EmbeddedExif,
        },
        rating: Some(RatedValue {
            value: f64::NAN,
            provenance: MetadataProvenance::EmbeddedXmp,
        }),
        ..FolderPhotoCandidate::default()
    };
    assert!(nan_cand.validate().is_err());
    candidates.push(nan_cand);

    let out = select_folder_candidates(
        &candidates,
        interp,
        &SelectionConfig::v2(),
        &corrections,
        GeoResolver::shared(),
    );
    let by_id: BTreeMap<&str, &crate::selection::PhotoDecision> =
        out.decisions.iter().map(|d| (d.id.as_str(), d)).collect();

    assert_eq!(by_id["mx-exif-only"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["mx-exif-only"].reason, "uncertain_authorship");
    assert!(!by_id["mx-exif-only"].owner_marked);

    let pos = by_id["mx-rated-pos"];
    assert_eq!(pos.decision, DecisionKind::Keep);
    assert!(pos.admitted_via_owner_mark);
    assert_eq!(
        pos.admitted_via_mark_source.as_deref(),
        Some("uncertain_authorship")
    );
    assert_eq!(pos.reason, "owner_marked:rating");

    assert_eq!(by_id["mx-rated-zero"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["mx-rated-zero"].reason, "uncertain_authorship");

    let cam = by_id["mx-trusted-cam"];
    assert_eq!(cam.decision, DecisionKind::Keep);
    assert_eq!(cam.reason, "own_photo_single");
    assert_eq!(cam.authorship, CandidateAuthorship::ConfirmedOwn);

    // Screenshot hard exclusion takes precedence over TrustedCameraFolder.
    assert_eq!(by_id["mx-trusted-cam-ss"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["mx-trusted-cam-ss"].reason, "screenshot");

    // Negative XMP rating stays LeftOut("rejected_rating"), never staged for face check.
    assert_eq!(by_id["mx-rated-neg-near"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["mx-rated-neg-near"].reason, "rejected_rating");

    // Unmarked mixed photo near TrustedCameraFolder own moment stages for face check.
    let near = by_id["mx-near-trusted"];
    assert_eq!(near.decision, DecisionKind::StageOthersFaceCheck);
    assert_eq!(near.reason, "uncertain_authorship");
    assert_eq!(near.near_moment_id, cam.moment_id);

    // Ambiguous sidecar drops positive sidecar rating, caption, and keywords.
    let amb_pos = by_id["mx-ambig-pos-sidecar"];
    assert_eq!(amb_pos.decision, DecisionKind::LeftOut);
    assert_eq!(amb_pos.reason, "uncertain_authorship");
    assert!(!amb_pos.owner_marked);

    // Ambiguous sidecar drops negative sidecar rating while preserving embedded caption.
    let amb_neg = by_id["mx-ambig-neg-sidecar-keep-embedded"];
    assert_eq!(amb_neg.decision, DecisionKind::Keep);
    assert_eq!(amb_neg.reason, "owner_marked:caption");

    // Ambiguous sidecar drops sidecar capture date.
    let amb_date = by_id["mx-ambig-sidecar-date"];
    assert_eq!(amb_date.decision, DecisionKind::LeftOut);
    assert_eq!(amb_date.reason, "missing_capture_date");

    // Unique sidecar rating is honored.
    assert_eq!(by_id["mx-unique-sidecar-pos"].decision, DecisionKind::Keep);
    assert_eq!(by_id["mx-unique-sidecar-pos"].reason, "owner_marked:rating");

    // Non-finite rating neither marks nor rejects.
    assert_eq!(by_id["mx-nan-rating"].decision, DecisionKind::LeftOut);
    assert_eq!(by_id["mx-nan-rating"].reason, "uncertain_authorship");
}

#[test]
fn current_library_scan_selection_wanted_receipt_path_on_published_fixture() {
    let fixtures = load_fixtures();
    let oracle = &fixtures["apple_selection_oracle"];
    let catalog: Vec<SmartAlbumCatalogEntry> =
        serde_json::from_value(oracle["smart_catalog"].clone()).expect("catalog");
    let rows: Vec<ScanAssetRow> = serde_json::from_value(oracle["rows"].clone()).expect("rows");

    let temp = tempfile::tempdir().expect("tempdir");
    let journal = temp.path();

    scan_start(
        journal,
        "cid-iphone-1",
        "iPhone",
        "iphone",
        "authorized",
        rows.len(),
        catalog,
    )
    .expect("scan_start");
    scan_batch(journal, "cid-iphone-1", 0, rows, None).expect("scan_batch");
    scan_finish(journal, "cid-iphone-1", None, None, None, None).expect("scan_finish");
    choose_range(journal, &RangeSpec::Preset("all".to_owned())).expect("choose_range");

    let page = lease_wanted(journal, "cid-iphone-1", 10, None).expect("lease_wanted");
    assert!(!page.wanted.is_empty());
    assert!(page.wanted.iter().all(|w| w.can_report_gone));
    // Hidden assets were filtered out at ingest and never appear in wanted.
    assert!(
        !page
            .wanted
            .iter()
            .any(|w| w.asset_id.starts_with("ex-hidden-"))
    );

    let first = &page.wanted[0];
    let jpg = distinct_jpeg(11);
    let outcome = receive_photo_copy(journal, "cid-iphone-1", &first.asset_id, None, &jpg, None)
        .expect("receive_photo_copy");
    let receipt_id = match outcome {
        CopyIngestOutcome::Received {
            duplicate: false,
            receipt_id,
            ..
        } => receipt_id,
        other => panic!("expected fresh receipt, got {other:?}"),
    };
    let dup = receive_photo_copy(journal, "cid-iphone-1", &first.asset_id, None, &jpg, None)
        .expect("duplicate upload");
    assert!(matches!(
        dup,
        CopyIngestOutcome::Received {
            duplicate: true,
            receipt_id: rid,
            ..
        } if rid == receipt_id
    ));

    // Legacy id_hash matches solstone-core-segment ReceiptAliasKey verbatim.
    assert_eq!(
        id_hash("asset", &first.asset_id),
        ReceiptAliasKey::LegacyLibraryAsset {
            local_id: first.asset_id.clone()
        }
        .alias_key_hash()
    );
    assert_eq!(
        id_hash("cloud", "cloud-shared-001"),
        ReceiptAliasKey::AppleCloud {
            cloud_id: "cloud-shared-001".to_owned()
        }
        .alias_key_hash()
    );
}

#[test]
fn pre_existing_pending_items_survive_and_reconcile_across_upgrade_restart() {
    let temp = tempfile::tempdir().expect("tempdir");
    let journal = temp.path();
    let root = holding_root(journal);
    fs::create_dir_all(root.join("scan")).unwrap();
    fs::create_dir_all(root.join("selection")).unwrap();
    fs::create_dir_all(root.join("wanted")).unwrap();

    // Literal pre-change on-disk holding layout with two Received entries listed
    // in `pending_assets` (one kept across upgrade, one dropped by corrections)
    // plus one Leased entry and `selection_version` omitted/null so rebuild runs
    // `reconcile_selection` across `pending_assets`.
    fs::write(
        root.join("state.json"),
        serde_json::to_vec(&json!({
            "schema": 1,
            "scan_active": false,
            "scan_complete": true,
            "scan_paused": false,
            "scan_items_checked": 3,
            "scan_items_total": 3,
            "scan_earliest_item_at": "2026-11-19T18:00:00Z",
            "last_scan_at": "2026-11-19T18:05:00Z",
            "chosen_range": "all",
            "chosen_at": "2026-11-19T18:05:00Z",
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
                "phone": {
                    "cid": "phone",
                    "name": "iPhone",
                    "kind": "iphone",
                    "connected": true,
                    "access_state": "authorized"
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("scan").join("smart_albums.json"),
        serde_json::to_vec(&json!([
            {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 3},
            {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0},
            {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 3}
        ]))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("scan").join("batch-000000.json"),
        serde_json::to_vec(&json!({
            "batch_index": 0,
            "rows": [
                {
                    "id": "keep-pending",
                    "capturedAt": "2026-11-19T18:00:00Z",
                    "mediaType": "photo",
                    "favorite": true,
                    "albums": [{"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}]
                },
                {
                    "id": "drop-pending",
                    "capturedAt": "2026-11-19T18:01:00Z",
                    "mediaType": "photo",
                    "favorite": true,
                    "albums": [{"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}]
                },
                {
                    "id": "still-leased",
                    "capturedAt": "2026-11-19T18:02:00Z",
                    "mediaType": "photo",
                    "favorite": true,
                    "albums": [{"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}]
                }
            ]
        }))
        .unwrap(),
    )
    .unwrap();
    // Flip `drop-pending` to LeftOut via owner correction so rebuild reconciles it.
    fs::write(
        root.join("selection").join("corrections.json"),
        serde_json::to_vec(&json!({
            "version": 1,
            "always_albums": [],
            "never_albums": [],
            "keep_assets": [],
            "drop_assets": ["drop-pending"],
            "place_routine_overrides": {}
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(root.join("selection").join("decisions.json"), b"[]").unwrap();

    let keep_jpg = distinct_jpeg(21);
    let drop_jpg = distinct_jpeg(22);
    let keep_sha = format!("{:x}", Sha256::digest(&keep_jpg));
    let drop_sha = format!("{:x}", Sha256::digest(&drop_jpg));

    let keep_seg = journal
        .join("chronicle")
        .join("20261119")
        .join("photos")
        .join("180000_01");
    let drop_seg = journal
        .join("chronicle")
        .join("20261119")
        .join("photos")
        .join("180100_01");
    fs::create_dir_all(&keep_seg).unwrap();
    fs::create_dir_all(&drop_seg).unwrap();

    let keep_receipt = json!({
        "schema": 1,
        "day": "20261119",
        "stream": "photos",
        "segment": "180000_01",
        "received_at": "2026-11-19T18:00:05Z",
        "receipt_id": "rcpt-keep-1",
        "source_sha256": keep_sha,
        "source_bytes": keep_jpg.len(),
        "owner_suppressed": false
    });
    let drop_receipt = json!({
        "schema": 1,
        "day": "20261119",
        "stream": "photos",
        "segment": "180100_01",
        "received_at": "2026-11-19T18:01:05Z",
        "receipt_id": "rcpt-drop-1",
        "source_sha256": drop_sha,
        "source_bytes": drop_jpg.len(),
        "owner_suppressed": false
    });

    for (seg, aid, at, jpg, sha, rcpt) in [
        (
            &keep_seg,
            "keep-pending",
            "2026-11-19T18:00:00Z",
            &keep_jpg,
            &keep_sha,
            &keep_receipt,
        ),
        (
            &drop_seg,
            "drop-pending",
            "2026-11-19T18:01:00Z",
            &drop_jpg,
            &drop_sha,
            &drop_receipt,
        ),
    ] {
        fs::write(seg.join(LIBRARY_PHOTO_RAW), jpg).unwrap();
        fs::write(
            seg.join(LIBRARY_PHOTO_INPUT),
            serde_json::to_vec(&json!({
                "asset_id": aid,
                "cloud_id": null,
                "cid": "phone",
                "device": "iPhone",
                "sha256": sha,
                "bytes": jpg.len(),
                "receipt": rcpt,
                "metadata": {
                    "decision": "keep",
                    "cloud_id": null,
                    "timezone": "UTC",
                    "local_iso": at,
                    "captured_at": at,
                    "caption": null,
                    "original_filename": null,
                    "camera": null,
                    "latitude": null,
                    "longitude": null,
                    "horizontal_accuracy_m": null
                },
                "overrides": null
            }))
            .unwrap(),
        )
        .unwrap();
        fs::write(
            seg.join(LIBRARY_PHOTO_RESULT),
            serde_json::to_vec(&json!({
                "status": "pending",
                "receipt_id": rcpt["receipt_id"],
                "ingest_cid": "phone",
                "input_received_at": rcpt["received_at"]
            }))
            .unwrap(),
        )
        .unwrap();
        let ingest = DeviceIngestEvent {
            record_type: "device_ingest".into(),
            record_version: 1,
            outcome: "accepted".into(),
            protocol_version: 3,
            cid: "phone".into(),
            source: PHOTOS_SOURCE.into(),
            stream: PHOTOS_SOURCE.into(),
            day: "20261119".into(),
            segment: rcpt["segment"].as_str().unwrap().to_owned(),
            meta: serde_json::Map::from_iter([(
                "receipt_id".to_owned(),
                rcpt["receipt_id"].clone(),
            )]),
            extra: Default::default(),
            files: vec![FileDescriptor {
                submitted: LIBRARY_PHOTO_RAW.into(),
                written: LIBRARY_PHOTO_RAW.into(),
                size: jpg.len() as u64,
                sha256: (*sha).clone(),
                extra: Default::default(),
            }],
        };
        append_durable_event(seg, &DurableEvent::DeviceIngest(ingest)).unwrap();
    }

    // Legacy v1 receipt on disk omitting `"schema"` (plus additive unknown field).
    let legacy_hash = id_hash("asset", "keep-pending");
    let legacy_dir = journal
        .join("config")
        .join("photos")
        .join("received")
        .join(&legacy_hash[..2]);
    fs::create_dir_all(&legacy_dir).unwrap();
    let legacy_path = legacy_dir.join(format!("{legacy_hash}.json"));
    fs::write(
        &legacy_path,
        serde_json::to_vec(&json!({
            "day": "20261119",
            "stream": "photos",
            "segment": "180000_01",
            "received_at": "2026-11-19T18:00:05Z",
            "receipt_id": "rcpt-keep-1",
            "source_sha256": keep_sha,
            "source_bytes": keep_jpg.len(),
            "owner_suppressed": false,
            "legacy_extra": true
        }))
        .unwrap(),
    )
    .unwrap();

    fs::write(
        root.join("wanted").join("state.json"),
        serde_json::to_vec(&json!({
            "schema": 1,
            "assets": {
                "keep-pending": {
                    "kind": "received",
                    "receipt": keep_receipt,
                    "cloud_id": null,
                    "bytes": keep_jpg.len(),
                    "conditional": false
                },
                "drop-pending": {
                    "kind": "received",
                    "receipt": drop_receipt,
                    "cloud_id": null,
                    "bytes": drop_jpg.len(),
                    "conditional": false
                },
                "still-leased": {
                    "kind": "leased",
                    "cid": "phone",
                    "leased_at": "2026-11-19T18:02:00Z",
                    "expires_at": "2099-01-01T00:00:00Z"
                }
            },
            "pending_assets": ["keep-pending", "drop-pending"]
        }))
        .unwrap(),
    )
    .unwrap();

    // Simulate restart/upgrade with no SQLite cache present.
    assert!(!sqlite_cache_path(journal).exists());
    rebuild_from_plain_json(journal).expect("rebuild_from_plain_json");

    // Verify `selection_version` advanced on disk.
    let raw_wanted: Value =
        serde_json::from_slice(&fs::read(root.join("wanted").join("state.json")).unwrap()).unwrap();
    assert!(
        raw_wanted
            .get("selection_version")
            .is_some_and(|v| !v.is_null()),
        "selection_version must be stamped after reconcile_selection"
    );

    let wanted = load_wanted_state(journal).expect("load_wanted_state");
    assert!(matches!(
        wanted.assets.get("keep-pending"),
        Some(WantedAssetStatus::Received { .. })
    ));
    assert!(
        !wanted.assets.contains_key("drop-pending"),
        "companion Received item flipped to LeftOut must be cancelled by reconcile_revision"
    );
    assert!(matches!(
        wanted.assets.get("still-leased"),
        Some(WantedAssetStatus::Leased { .. })
    ));
    assert!(!drop_seg.join(LIBRARY_PHOTO_RAW).exists());
    let drop_res: Value =
        serde_json::from_slice(&fs::read(drop_seg.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    assert_eq!(drop_res["status"], "left_out");

    // Duplicate upload of the surviving pending item returns duplicate.
    let dup = receive_photo_copy(journal, "phone", "keep-pending", None, &keep_jpg, None)
        .expect("duplicate pending upload");
    assert!(matches!(
        dup,
        CopyIngestOutcome::Received {
            duplicate: true,
            receipt_id,
            ..
        } if receipt_id == "rcpt-keep-1"
    ));

    // Legacy v1 receipt on disk (omitting "schema") deserializes cleanly into
    // PhotoReceiptRecord before settlement rewrites the shard.
    let raw_legacy_text = fs::read_to_string(&legacy_path).unwrap();
    assert!(!raw_legacy_text.contains("\"schema\""));
    let parsed_legacy: PhotoReceiptRecord =
        serde_json::from_str(&raw_legacy_text).expect("parse legacy v1 receipt");
    assert_eq!(parsed_legacy.schema, PHOTO_RECEIPT_SCHEMA_V1);
    assert_eq!(parsed_legacy.verified_original_sha256(), None);
    assert_eq!(
        parsed_legacy.effective_preview_sha256(),
        Some(keep_sha.as_str())
    );
    assert_eq!(
        legacy_hash,
        ReceiptAliasKey::LegacyLibraryAsset {
            local_id: "keep-pending".to_owned()
        }
        .alias_key_hash()
    );

    // Pending item settles cleanly through process_raw_photo_with.
    let wire = SeqWire::new(vec![]);
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-upg", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &keep_seg.join(LIBRARY_PHOTO_RAW),
            &wire,
            &detector,
            &|| false,
        )
        .expect("settle pending photo")
    );
    let after = load_wanted_state(journal).unwrap();
    assert!(matches!(
        after.assets.get("keep-pending"),
        Some(WantedAssetStatus::Landed { .. })
    ));
}

fn folder_cand(id: &str, rel_path: &str, utc_iso: &str) -> FolderPhotoCandidate {
    use solstone_core_format::photo_collection::FolderOriginSignal;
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
        revision: Some("rev-1".to_owned()),
        ..FolderPhotoCandidate::default()
    }
}

#[test]
fn ac4_multi_collection_isolation_and_concurrent_shared_local_42() {
    use solstone_core_format::photo_collection::{
        DeliveryMode, PhotoCollectionRef, RenditionIdentity, RenditionKind,
    };

    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config").join("journal.json"),
        r#"{"folder_photos":{"enabled":true}}"#,
    )
    .unwrap();
    let store = default_photo_receipt_store(journal);

    let cid_apple = "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    let cid_android = "sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let cid_linux_a = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
    let cid_linux_b = "sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";

    // Canonical default Apple library maps directly to config/photos-library/.
    let apple_col = PhotoCollectionRef::default_apple_library();
    assert_eq!(collection_root(journal, &apple_col), holding_root(journal));

    let android_col = PhotoCollectionRef::Library {
        collection_id: "android-cloud-b".to_owned(),
        provider: "android_media".to_owned(),
    };
    let folder_a1 = PhotoCollectionRef::Folder {
        device_cid: cid_linux_a.to_owned(),
        folder_id: "photos-1".to_owned(),
    };
    let folder_a2 = PhotoCollectionRef::Folder {
        device_cid: cid_linux_a.to_owned(),
        folder_id: "photos-2".to_owned(),
    };
    let folder_b1 = PhotoCollectionRef::Folder {
        device_cid: cid_linux_b.to_owned(),
        folder_id: "photos-1".to_owned(),
    };
    let folder_b2 = PhotoCollectionRef::Folder {
        device_cid: cid_linux_b.to_owned(),
        folder_id: "photos-2".to_owned(),
    };

    let smart_catalog = vec![
        SmartAlbumCatalogEntry {
            id: "sa-recents".into(),
            subtype: 209,
            title: Some("Recents".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-cbm".into(),
            subtype: 1_000_000_220,
            title: Some("Captured by Me".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-saved".into(),
            subtype: 1_000_000_218,
            title: Some("Recently Saved".into()),
            count: 0,
        },
    ];
    let shared_row = || ScanAssetRow {
        id: "SHARED-LOCAL-42".to_owned(),
        captured_at: Some("2026-12-01T15:00:00Z".to_owned()),
        media_type: "photo".to_owned(),
        albums: vec![
            AssetAlbumRef {
                id: "sa-recents".into(),
                kind: "smart".into(),
                subtype: 209,
                title: None,
            },
            AssetAlbumRef {
                id: "sa-cbm".into(),
                kind: "smart".into(),
                subtype: 1_000_000_220,
                title: None,
            },
        ],
        ..ScanAssetRow::default()
    };

    // 1. Seed Apple default library + android-cloud-b + 3 folders, ALL containing SHARED-LOCAL-42.
    scan_start(
        journal,
        cid_apple,
        "iPhone",
        "iphone",
        "authorized",
        1,
        smart_catalog.clone(),
    )
    .unwrap();
    scan_batch(journal, cid_apple, 0, vec![shared_row()], Some(1)).unwrap();
    scan_finish(journal, cid_apple, Some(1), None, None, None).unwrap();
    choose_range(journal, &RangeSpec::Preset("all".into())).unwrap();

    library_collection_scan_start(
        journal,
        &android_col,
        cid_android,
        "Pixel",
        "android",
        "authorized",
        1,
        smart_catalog.clone(),
        true,
        Some("and-1"),
        None,
        None,
    )
    .unwrap();
    library_collection_scan_batch(
        journal,
        &android_col,
        cid_android,
        0,
        vec![shared_row()],
        Some(1),
        Some("and-1"),
    )
    .unwrap();
    library_collection_scan_finish(
        journal,
        &android_col,
        cid_android,
        Some(1),
        None,
        Some("authorized"),
        None,
        Some("and-1"),
    )
    .unwrap();
    library_collection_choose_range(journal, &android_col, &RangeSpec::Preset("all".into()))
        .unwrap();

    let seed_folder = |cid: &str, fid: &str, col: &PhotoCollectionRef| {
        folder_scan_start(
            journal,
            cid,
            FolderScanStartRequest {
                folder_id: fid.to_owned(),
                scan_id: Some("s1".to_owned()),
                activate: true,
                display_name: Some(fid.to_owned()),
                device_name: Some("Linux".to_owned()),
                device_kind: Some("linux".to_owned()),
                access_state: "authorized".to_owned(),
                total_items: 2,
                interpretation: None,
                keep_originals: None,
                facet: None,
                recognized_export: None,
            },
        )
        .unwrap();
        folder_scan_batch(
            journal,
            cid,
            fid,
            Some("s1"),
            0,
            vec![
                FolderPhotoCandidate {
                    favorite: true,
                    ..folder_cand("SHARED-LOCAL-42", "shared.jpg", "2026-12-01T15:00:00Z")
                },
                FolderPhotoCandidate {
                    favorite: true,
                    ..folder_cand("SECOND-SAME-SEC", "second.jpg", "2026-12-01T15:00:00Z")
                },
            ],
            Some(2),
        )
        .unwrap();
        folder_scan_finish(
            journal,
            cid,
            fid,
            Some("s1"),
            Some(2),
            None,
            Some("authorized"),
            Some(0),
            None,
            store.as_ref(),
        )
        .unwrap();
        folder_configure(
            journal,
            col,
            FolderConfigureRequest {
                display_name: None,
                interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
                keep_originals: None,
                range: Some(RangeSpec::Preset("all".into())),
                widen_range: None,
                paused: None,
                turn_off: false,
                keep_candidate_ids: Vec::new(),
                drop_candidate_ids: Vec::new(),
                facet: None,
            },
            store.as_ref(),
        )
        .unwrap();
    };
    seed_folder(cid_linux_a, "photos-1", &folder_a1);
    seed_folder(cid_linux_a, "photos-2", &folder_a2);
    seed_folder(cid_linux_b, "photos-1", &folder_b1);
    seed_folder(cid_linux_b, "photos-2", &folder_b2);

    // Lease pending work on every collection.
    assert_eq!(
        lease_wanted(journal, cid_apple, 10, None)
            .unwrap()
            .wanted
            .len(),
        1
    );
    let and_w =
        lease_library_collection_wanted(journal, &android_col, cid_android, 10, store.as_ref())
            .unwrap();
    assert_eq!(and_w.wanted.len(), 1);
    let a1_w =
        lease_folder_wanted(journal, cid_linux_a, "photos-1", 10, None, store.as_ref()).unwrap();
    assert_eq!(a1_w.wanted.len(), 2);
    let a2_w =
        lease_folder_wanted(journal, cid_linux_a, "photos-2", 10, None, store.as_ref()).unwrap();
    assert_eq!(a2_w.wanted.len(), 2);
    let b1_w =
        lease_folder_wanted(journal, cid_linux_b, "photos-1", 10, None, store.as_ref()).unwrap();
    assert_eq!(b1_w.wanted.len(), 2);

    // Snapshot untouched sibling wanted states before isolation mutations.
    let apple_wanted_before =
        fs::read(holding_root(journal).join("wanted").join("state.json")).unwrap();
    let android_wanted_before = fs::read(
        collection_root(journal, &android_col)
            .join("wanted")
            .join("state.json"),
    )
    .unwrap();

    // 2. Rescan on a1, grant loss on a2, turn_off on b1, unpair of cid_linux_b.
    folder_scan_start(
        journal,
        cid_linux_a,
        FolderScanStartRequest {
            folder_id: "photos-1".to_owned(),
            scan_id: Some("rescan-2".to_owned()),
            activate: true,
            display_name: None,
            device_name: None,
            device_kind: None,
            access_state: "authorized".to_owned(),
            total_items: 2,
            interpretation: None,
            keep_originals: None,
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    folder_scan_batch(
        journal,
        cid_linux_a,
        "photos-1",
        Some("rescan-2"),
        0,
        vec![
            FolderPhotoCandidate {
                favorite: true,
                ..folder_cand("SHARED-LOCAL-42", "shared.jpg", "2026-12-01T15:00:00Z")
            },
            FolderPhotoCandidate {
                favorite: true,
                ..folder_cand("SECOND-SAME-SEC", "second.jpg", "2026-12-01T15:00:00Z")
            },
        ],
        Some(2),
    )
    .unwrap();
    folder_scan_finish(
        journal,
        cid_linux_a,
        "photos-1",
        Some("rescan-2"),
        Some(2),
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .unwrap();

    let a2_stat = folder_update_status(
        journal,
        cid_linux_a,
        FolderStatusUpdateRequest {
            folder_id: "photos-2".to_owned(),
            display_name: None,
            device_name: None,
            device_kind: None,
            access_state: Some("unavailable".to_owned()),
            attention_code: Some("volume_offline".to_owned()),
            attention_detail: Some("external drive unplugged".to_owned()),
            waiting_count: None,
            scan_paused: None,
            source_enabled: None,
            recognized_export: None,
        },
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(
        a2_stat.attention.as_ref().map(|a| a.code.as_str()),
        Some("volume_offline")
    );

    folder_configure(
        journal,
        &folder_b1,
        FolderConfigureRequest {
            display_name: None,
            interpretation: None,
            keep_originals: None,
            range: None,
            widen_range: None,
            paused: None,
            turn_off: true,
            keep_candidate_ids: Vec::new(),
            drop_candidate_ids: Vec::new(),
            facet: None,
        },
        store.as_ref(),
    )
    .unwrap();
    let removed_b = remove_unpaired_device_collections(journal, cid_linux_b).unwrap();
    assert_eq!(removed_b, 1);
    assert!(!collection_root(journal, &folder_b1).exists());
    assert!(!collection_root(journal, &folder_b2).exists());

    // Sibling collections remain byte-identical & intact.
    assert_eq!(
        fs::read(holding_root(journal).join("wanted").join("state.json")).unwrap(),
        apple_wanted_before
    );
    assert_eq!(
        fs::read(
            collection_root(journal, &android_col)
                .join("wanted")
                .join("state.json")
        )
        .unwrap(),
        android_wanted_before
    );
    assert!(
        collection_root(journal, &folder_a1)
            .join("state.json")
            .is_file()
    );
    assert!(
        collection_root(journal, &folder_a2)
            .join("state.json")
            .is_file()
    );

    // Bring folder_a2 back online after verifying volume_offline attention was isolated.
    let a2_back = folder_update_status(
        journal,
        cid_linux_a,
        FolderStatusUpdateRequest {
            folder_id: "photos-2".to_owned(),
            display_name: None,
            device_name: None,
            device_kind: None,
            access_state: Some("authorized".to_owned()),
            attention_code: None,
            attention_detail: None,
            waiting_count: None,
            scan_paused: None,
            source_enabled: None,
            recognized_export: None,
        },
        store.as_ref(),
    )
    .unwrap();
    assert!(a2_back.attention.is_none());

    // 3. Concurrent delivery of SHARED-LOCAL-42 on the EXACT same capture second across
    //    2 distinct collections AND 2 candidates in the same collection -> distinct coordinates,
    //    and staging dir names satisfy copy_excluded(...) == true.
    assert!(solstone_core_journal_io::copy_excludes::copy_excluded(
        "chronicle/20261201/photos/.library-photo-0123456789abcdef-fedcba9876543210"
    ));

    let wrev_a1_shared = a1_w
        .wanted
        .iter()
        .find(|w| w.candidate_id == "SHARED-LOCAL-42")
        .unwrap()
        .wanted_revision
        .clone();
    let wrev_a1_second = a1_w
        .wanted
        .iter()
        .find(|w| w.candidate_id == "SECOND-SAME-SEC")
        .unwrap()
        .wanted_revision
        .clone();
    let wrev_a2_shared = a2_w
        .wanted
        .iter()
        .find(|w| w.candidate_id == "SHARED-LOCAL-42")
        .unwrap()
        .wanted_revision
        .clone();

    let jpg_1 = distinct_jpeg(10);
    let jpg_2 = distinct_jpeg(20);
    let jpg_3 = distinct_jpeg(30);
    let deliver = |col: &PhotoCollectionRef, cand_id: &str, wrev: &str, bytes: &[u8]| {
        let s = default_photo_receipt_store(journal);
        receive_collection_photo_copy(
            journal,
            &CollectionPhotoCopyRequest {
                collection: col,
                submitter_cid: cid_linux_a,
                device_name: Some("Linux"),
                candidate_id: cand_id,
                submitter_local_id: Some(cand_id),
                cloud_id: None,
                wanted_revision: Some(wrev),
                delivery_mode: DeliveryMode::Preview512,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Preview,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                sender_original_sha256: None,
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
                bytes,
                submitted_filename: LIBRARY_PHOTO_RAW,
                overrides: None,
                owner_zone: None,
                now_ms: None,
            },
            s.as_ref(),
        )
    };

    let (o1, o2, o3) = std::thread::scope(|s| {
        let h1 = s.spawn(|| deliver(&folder_a1, "SHARED-LOCAL-42", &wrev_a1_shared, &jpg_1));
        let h2 = s.spawn(|| deliver(&folder_a2, "SHARED-LOCAL-42", &wrev_a2_shared, &jpg_2));
        let h3 = s.spawn(|| deliver(&folder_a1, "SECOND-SAME-SEC", &wrev_a1_second, &jpg_3));
        (
            h1.join().unwrap().expect("a1 shared"),
            h2.join().unwrap().expect("a2 shared"),
            h3.join().unwrap().expect("a1 second"),
        )
    });
    assert_eq!(o1.coordinate.day, "20261201");
    assert_eq!(o2.coordinate.day, "20261201");
    assert_eq!(o3.coordinate.day, "20261201");
    assert_ne!(o1.coordinate.segment, o2.coordinate.segment);
    assert_ne!(o1.coordinate.segment, o3.coordinate.segment);
    assert_ne!(o2.coordinate.segment, o3.coordinate.segment);
}

#[test]
fn ac5_sole_device_omitted_catalog_before_scan_complete_returns_scan_restart_without_mutation() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let cid = "sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

    // Start scan without finishing (scan_complete == false), then expire lease or leave incomplete.
    let catalog = vec![
        SmartAlbumCatalogEntry {
            id: "sa-recents".into(),
            subtype: 209,
            title: Some("Recents".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-cbm".into(),
            subtype: 1_000_000_220,
            title: Some("Captured by Me".into()),
            count: 1,
        },
        SmartAlbumCatalogEntry {
            id: "sa-saved".into(),
            subtype: 1_000_000_218,
            title: Some("Recently Saved".into()),
            count: 0,
        },
    ];
    scan_start_with_client(
        journal,
        cid,
        "Phone",
        "iphone",
        "authorized",
        1,
        catalog,
        true,
        Some("s1"),
        Some(27),
        Some("ios"),
    )
    .unwrap();
    // Simulate an interrupted scan that stopped without finishing (scan_active = false, scan_complete = false).
    let state_path = holding_root(journal).join("state.json");
    let mut st: Value = serde_json::from_slice(&fs::read(&state_path).unwrap()).unwrap();
    st["scan_active"] = json!(false);
    st["scan_complete"] = json!(false);
    st["scan_owner"] = Value::Null;
    fs::write(&state_path, serde_json::to_vec(&st).unwrap()).unwrap();

    let smart_before = fs::read(holding_root(journal).join("scan").join("smart_albums.json")).ok();
    let decisions_before = fs::read(
        holding_root(journal)
            .join("selection")
            .join("decisions.json"),
    )
    .ok();
    let wanted_before = fs::read(holding_root(journal).join("wanted").join("state.json")).ok();

    let err = scan_changes_with_client(
        journal,
        cid,
        vec![],
        vec!["any-id".to_owned()],
        None,
        None,
        None,
        Some(27),
        Some("ios"),
    )
    .expect_err("sole-device omitted-catalog scan_changes before scan_complete must fail");
    assert_eq!(err, SCAN_RESTART);
    assert_eq!(
        fs::read(holding_root(journal).join("scan").join("smart_albums.json")).ok(),
        smart_before
    );
    assert_eq!(
        fs::read(
            holding_root(journal)
                .join("selection")
                .join("decisions.json")
        )
        .ok(),
        decisions_before
    );
    assert_eq!(
        fs::read(holding_root(journal).join("wanted").join("state.json")).ok(),
        wanted_before
    );
}

#[test]
fn ac7_interrupted_upgrade_legacy_pending_drains_and_interrupted_folder_scan_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    let root = holding_root(journal);
    let cid_linux = "sha256:ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
    let store = default_photo_receipt_store(journal);

    // 1. Seed literal pre-B config/photos-library/ + pending library_photo.jpg + legacy v1 receipt (no "schema").
    fs::create_dir_all(root.join("scan")).unwrap();
    fs::create_dir_all(root.join("selection")).unwrap();
    fs::create_dir_all(root.join("wanted")).unwrap();
    let keep_jpg = distinct_jpeg(77);
    let keep_sha = format!("{:x}", Sha256::digest(&keep_jpg));
    let keep_seg = journal
        .join("chronicle")
        .join("20261125")
        .join("photos")
        .join("180000_01");
    fs::create_dir_all(&keep_seg).unwrap();
    fs::write(keep_seg.join(LIBRARY_PHOTO_RAW), &keep_jpg).unwrap();
    let keep_receipt = json!({
        "day": "20261125",
        "stream": "photos",
        "segment": "180000_01",
        "received_at": "2026-11-25T18:00:05Z",
        "receipt_id": "rcpt-upg-keep",
        "source_sha256": keep_sha,
        "source_bytes": keep_jpg.len(),
        "owner_suppressed": false
    });
    fs::write(
        keep_seg.join(LIBRARY_PHOTO_INPUT),
        serde_json::to_vec(&json!({
            "asset_id": "upg-keep",
            "cloud_id": null,
            "cid": "phone",
            "device": "iPhone",
            "sha256": keep_sha,
            "bytes": keep_jpg.len(),
            "receipt": keep_receipt,
            "metadata": {
                "decision": "keep",
                "cloud_id": null,
                "timezone": "UTC",
                "local_iso": "2026-11-25T18:00:00Z",
                "captured_at": "2026-11-25T18:00:00Z",
                "caption": null,
                "original_filename": "IMG_UPG.JPG",
                "camera": "Apple iPhone",
                "latitude": null,
                "longitude": null,
                "horizontal_accuracy_m": null
            },
            "overrides": null
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        keep_seg.join(LIBRARY_PHOTO_RESULT),
        serde_json::to_vec(&json!({
            "status": "pending",
            "receipt_id": "rcpt-upg-keep",
            "ingest_cid": "phone",
            "input_received_at": "2026-11-25T18:00:05Z"
        }))
        .unwrap(),
    )
    .unwrap();
    append_durable_event(
        &keep_seg,
        &DurableEvent::DeviceIngest(DeviceIngestEvent {
            record_type: "device_ingest".into(),
            record_version: 1,
            outcome: "accepted".into(),
            protocol_version: 3,
            cid: "phone".into(),
            source: PHOTOS_SOURCE.into(),
            stream: PHOTOS_SOURCE.into(),
            day: "20261125".into(),
            segment: "180000_01".into(),
            meta: serde_json::Map::from_iter([("receipt_id".to_owned(), json!("rcpt-upg-keep"))]),
            extra: Default::default(),
            files: vec![FileDescriptor {
                submitted: LIBRARY_PHOTO_RAW.into(),
                written: LIBRARY_PHOTO_RAW.into(),
                size: keep_jpg.len() as u64,
                sha256: keep_sha.clone(),
                extra: Default::default(),
            }],
        }),
    )
    .unwrap();
    let legacy_hash = id_hash("asset", "upg-keep");
    let legacy_dir = journal
        .join("config")
        .join("photos")
        .join("received")
        .join(&legacy_hash[..2]);
    fs::create_dir_all(&legacy_dir).unwrap();
    fs::write(
        legacy_dir.join(format!("{legacy_hash}.json")),
        serde_json::to_vec(&keep_receipt).unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("state.json"),
        serde_json::to_vec(&json!({
            "schema": 1,
            "scan_active": false,
            "scan_complete": true,
            "scan_paused": false,
            "scan_items_checked": 1,
            "scan_items_total": 1,
            "scan_earliest_item_at": "2026-11-25T18:00:00Z",
            "last_scan_at": "2026-11-25T18:05:00Z",
            "chosen_range": "all",
            "chosen_at": "2026-11-25T18:05:00Z",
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
                "phone": {
                    "cid": "phone",
                    "name": "iPhone",
                    "kind": "iphone",
                    "connected": true,
                    "access_state": "authorized"
                }
            }
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("scan").join("smart_albums.json"),
        serde_json::to_vec(&json!([
            {"id": "sa-cbm", "subtype": 1000000220, "title": "Captured by Me", "count": 1},
            {"id": "sa-saved", "subtype": 1000000218, "title": "Recently Saved", "count": 0},
            {"id": "sa-recents", "subtype": 209, "title": "Recents", "count": 1}
        ]))
        .unwrap(),
    )
    .unwrap();
    fs::write(
        root.join("scan").join("batch-000000.json"),
        serde_json::to_vec(&json!({
            "batch_index": 0,
            "rows": [{
                "id": "upg-keep",
                "capturedAt": "2026-11-25T18:00:00Z",
                "mediaType": "photo",
                "favorite": true,
                "albums": [{"id": "sa-cbm", "kind": "smart", "subtype": 1000000220, "title": "Captured by Me"}]
            }]
        }))
        .unwrap(),
    )
    .unwrap();
    fs::write(root.join("selection").join("decisions.json"), b"[]").unwrap();
    fs::write(
        root.join("wanted").join("state.json"),
        serde_json::to_vec(&json!({
            "schema": 1,
            "assets": {
                "upg-keep": {
                    "kind": "received",
                    "receipt": keep_receipt,
                    "cloud_id": null,
                    "bytes": keep_jpg.len(),
                    "conditional": false
                }
            },
            "pending_assets": ["upg-keep"]
        }))
        .unwrap(),
    )
    .unwrap();

    // 2. Seed an interrupted folder scan (scan_active = true, partial batch-000000.json).
    let folder_col = solstone_core_format::photo_collection::PhotoCollectionRef::Folder {
        device_cid: cid_linux.to_owned(),
        folder_id: "interrupted-f".to_owned(),
    };
    folder_scan_start(
        journal,
        cid_linux,
        FolderScanStartRequest {
            folder_id: "interrupted-f".to_owned(),
            scan_id: Some("crashed-scan-1".to_owned()),
            activate: true,
            display_name: Some("Interrupted".to_owned()),
            device_name: Some("Linux".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: 50,
            interpretation: None,
            keep_originals: None,
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    folder_scan_batch(
        journal,
        cid_linux,
        "interrupted-f",
        Some("crashed-scan-1"),
        0,
        vec![folder_cand(
            "stale-partial",
            "stale.jpg",
            "2026-11-01T10:00:00Z",
        )],
        Some(1),
    )
    .unwrap();
    assert!(
        collection_root(journal, &folder_col)
            .join("scan")
            .join("batch-000000.json")
            .is_file()
    );

    // 3. Reload after restart: rebuild legacy holding & drain pending photo through process_raw_photo_with...
    rebuild_from_plain_json(journal).expect("rebuild legacy holding across upgrade");
    let wire = SeqWire::new(vec![]);
    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p-upg2", "Person", 0),
        faces: vec![],
    };
    assert!(
        process_raw_photo_with(
            journal,
            &keep_seg.join(LIBRARY_PHOTO_RAW),
            &wire,
            &detector,
            &|| false,
        )
        .expect("legacy pending photo settles cleanly after restart")
    );
    let wanted_after = load_wanted_state(journal).unwrap();
    assert!(matches!(
        wanted_after.assets.get("upg-keep"),
        Some(WantedAssetStatus::Landed { .. })
    ));

    // 4. ...and the interrupted folder scan recovers cleanly on a fresh scan/start with new scan_id!
    folder_scan_start(
        journal,
        cid_linux,
        FolderScanStartRequest {
            folder_id: "interrupted-f".to_owned(),
            scan_id: Some("fresh-scan-2".to_owned()),
            activate: true,
            display_name: Some("Interrupted".to_owned()),
            device_name: Some("Linux".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: 1,
            interpretation: None,
            keep_originals: None,
            facet: None,
            recognized_export: None,
        },
    )
    .expect("same-device fresh scan/start must recover interrupted folder scan");
    folder_scan_batch(
        journal,
        cid_linux,
        "interrupted-f",
        Some("fresh-scan-2"),
        0,
        vec![folder_cand(
            "fresh-item",
            "fresh.jpg",
            "2026-12-01T10:00:00Z",
        )],
        Some(1),
    )
    .unwrap();
    let (_, status) = folder_scan_finish(
        journal,
        cid_linux,
        "interrupted-f",
        Some("fresh-scan-2"),
        Some(1),
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(status.counts.scanned_total, 1);
    assert_eq!(status.history_estimates.get("all").unwrap().photos, 1);
    let configured = folder_configure(
        journal,
        &folder_col,
        FolderConfigureRequest {
            display_name: None,
            interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
            keep_originals: None,
            range: Some(RangeSpec::Preset("all".into())),
            widen_range: None,
            paused: None,
            turn_off: false,
            keep_candidate_ids: Vec::new(),
            drop_candidate_ids: Vec::new(),
            facet: None,
        },
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(configured.counts.selected, 1);
}

#[test]
fn edited_revision_survives_lease_expiry_and_revision_changed_retry_while_unchanged_and_trashed_stay_suppressed()
 {
    use jiff::{SignedDuration, Timestamp};
    use solstone_core_format::photo_collection::{
        DeliveryMode, PhotoCollectionRef, RenditionIdentity, RenditionKind, WantedNonCopyReport,
        WantedNonCopyStatus,
    };
    use solstone_core_segment::photo_receipt::PhotoSuppressionTarget;

    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path();
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config").join("journal.json"),
        r#"{"folder_photos":{"enabled":true}}"#,
    )
    .unwrap();
    let store = default_photo_receipt_store(journal);

    let cid = "sha256:9999999999999999999999999999999999999999999999999999999999999999";
    let folder_id = "camera-edits";
    let col = PhotoCollectionRef::Folder {
        device_cid: cid.to_owned(),
        folder_id: folder_id.to_owned(),
    };

    let make_item = |id: &str, path: &str, ts: &str, rev: &str| {
        let mut c = folder_cand(id, path, ts);
        c.revision = Some(rev.to_owned());
        c
    };

    // 1. Scan & configure folder with 3 items: editable, unchanged, and soon-to-be-trashed.
    folder_scan_start(
        journal,
        cid,
        FolderScanStartRequest {
            folder_id: folder_id.to_owned(),
            scan_id: Some("edit-scan-1".to_owned()),
            activate: true,
            display_name: Some("Camera Edits".to_owned()),
            device_name: Some("Linux".to_owned()),
            device_kind: Some("linux".to_owned()),
            access_state: "authorized".to_owned(),
            total_items: 3,
            interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
            keep_originals: Some(true),
            facet: None,
            recognized_export: None,
        },
    )
    .unwrap();
    folder_scan_batch(
        journal,
        cid,
        folder_id,
        Some("edit-scan-1"),
        0,
        vec![
            make_item("item-edit", "a.jpg", "2026-12-01T10:00:00Z", "rev-A"),
            make_item("item-unchanged", "u.jpg", "2026-12-01T11:00:00Z", "rev-1"),
            make_item("item-trashed", "t.jpg", "2026-12-01T12:00:00Z", "rev-T1"),
        ],
        Some(3),
    )
    .unwrap();
    folder_scan_finish(
        journal,
        cid,
        folder_id,
        Some("edit-scan-1"),
        Some(3),
        None,
        Some("authorized"),
        Some(0),
        None,
        store.as_ref(),
    )
    .unwrap();
    folder_configure(
        journal,
        &col,
        FolderConfigureRequest {
            display_name: None,
            interpretation: Some(FolderInterpretation::PersonalPhotoCollection),
            keep_originals: Some(true),
            range: Some(RangeSpec::Preset("all".into())),
            widen_range: None,
            paused: None,
            turn_off: false,
            keep_candidate_ids: Vec::new(),
            drop_candidate_ids: Vec::new(),
            facet: None,
        },
        store.as_ref(),
    )
    .unwrap();

    // 2. Lease & deliver all 3 items at their initial revisions (Original mode).
    let t0 = Timestamp::now();
    let initial =
        lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), t0, store.as_ref()).unwrap();
    assert_eq!(initial.wanted.len(), 3);

    let deliver_original = |cand_id: &str, wrev: &str, bytes: &[u8]| {
        receive_collection_photo_copy(
            journal,
            &CollectionPhotoCopyRequest {
                collection: &col,
                submitter_cid: cid,
                candidate_id: cand_id,
                submitter_local_id: Some(cand_id),
                cloud_id: None,
                wanted_revision: Some(wrev),
                delivery_mode: DeliveryMode::Original,
                rendition: RenditionIdentity {
                    rendition_kind: RenditionKind::Original,
                    revision: None,
                    edit_id: None,
                    parent_original_sha256: None,
                    transform_reason: None,
                },
                submitted_filename: "photo_original.jpg",
                bytes,
                sender_original_sha256: None,
                overrides: None,
                owner_zone: None,
                now_ms: None,
                device_name: Some("Linux"),
                facet: None,
                folder_event_link: None,
                conditional_face_check: false,
            },
            store.as_ref(),
        )
    };

    let bytes_a = distinct_jpeg(31);
    let bytes_u = distinct_jpeg(32);
    let bytes_t = distinct_jpeg(33);
    let mut coord_a = None;
    let mut coord_t = None;
    for w in &initial.wanted {
        let bytes = match w.candidate_id.as_str() {
            "item-edit" => &bytes_a,
            "item-unchanged" => &bytes_u,
            "item-trashed" => &bytes_t,
            other => panic!("unexpected candidate {other}"),
        };
        let out = deliver_original(&w.candidate_id, &w.wanted_revision, bytes).unwrap();
        assert!(!out.duplicate);
        if w.candidate_id == "item-edit" {
            coord_a = Some(out.coordinate);
        } else if w.candidate_id == "item-trashed" {
            coord_t = Some(out.coordinate);
        }
    }
    let coord_a = coord_a.unwrap();
    let coord_t = coord_t.unwrap();

    // Owner trashes `item-trashed`.
    assert!(
        store
            .mark_owner_suppressed(&PhotoSuppressionTarget::Segment(coord_t))
            .unwrap()
            >= 1
    );

    // All 3 are now suppressed (2 Live, 1 OwnerSuppressed); nothing wanted.
    let quiet =
        lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), t0, store.as_ref()).unwrap();
    assert!(quiet.wanted.is_empty());
    assert_eq!(quiet.remaining, 0);

    // 3. Edit `item-edit` from rev-A -> rev-B (and edit trashed item T1 -> T2);
    // leave `item-unchanged` untouched at rev-1.
    let (_, status_after_edit) = folder_scan_changes(
        journal,
        cid,
        folder_id,
        vec![
            make_item("item-edit", "a.jpg", "2026-12-01T10:00:00Z", "rev-B"),
            make_item("item-trashed", "t.jpg", "2026-12-01T12:00:00Z", "rev-T2"),
        ],
        Vec::new(),
        Some(false),
        Some("authorized"),
        None,
        None,
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(
        status_after_edit.counts.waiting_on_device, 1,
        "only the edited live item should wait on device; unchanged & trashed stay suppressed"
    );
    let trashed_wrev = compute_wanted_revision(
        status_after_edit.selection_revision.as_deref().unwrap(),
        "item-trashed",
        DeliveryMode::Original,
        Some("rev-T2"),
    );
    assert!(
        matches!(
            deliver_original("item-trashed", &trashed_wrev, &distinct_jpeg(71)),
            Err(PhotoCopyError::NotWanted(_))
        ),
        "owner-trashed item must stay suppressed on upload even after an edit"
    );

    // 4. First lease for rev-B (overwrites wanted.items[item-edit] with Leased!).
    let t1 = t0.checked_add(SignedDuration::from_secs(10)).unwrap();
    let lease_b1 =
        lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), t1, store.as_ref()).unwrap();
    assert_eq!(lease_b1.wanted.len(), 1);
    assert_eq!(lease_b1.wanted[0].candidate_id, "item-edit");
    let wrev_b = lease_b1.wanted[0].wanted_revision.clone();

    // Simulate lost first lease: before expiry, item stays leased (remaining = 1).
    let t_before_exp = t1.checked_add(SignedDuration::from_secs(60)).unwrap();
    let mid = lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        10,
        Some(300),
        t_before_exp,
        store.as_ref(),
    )
    .unwrap();
    assert!(mid.wanted.is_empty());
    assert_eq!(mid.remaining, 1);

    // Status while leased still reports waiting_on_device == 1 (never fooled by A's Live receipt).
    let status_leased =
        folder_collection_status_at(journal, &col, store.as_ref(), t_before_exp).unwrap();
    assert_eq!(status_leased.counts.waiting_on_device, 1);

    // 5. After lease expiry, rev-B MUST be re-leased while unchanged A & trashed T stay suppressed!
    let t_expired = t1.checked_add(SignedDuration::from_secs(400)).unwrap();
    let lease_b2 = lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        10,
        Some(300),
        t_expired,
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(
        lease_b2.wanted.len(),
        1,
        "expired lease for edited rev-B must be re-leased despite rev-A's live receipt"
    );
    assert_eq!(lease_b2.wanted[0].candidate_id, "item-edit");
    assert_eq!(lease_b2.wanted[0].wanted_revision, wrev_b);

    // 6. Client reports non-copy `revision_changed` during rev-B lease; verify
    // immediate retry works (no cooldown stall and never suppressed by rev-A).
    let ack = mark_folder_non_copy(
        journal,
        cid,
        &WantedNonCopyReport {
            collection: col.clone(),
            candidate_id: "item-edit".to_owned(),
            submitter_local_id: Some("item-edit".to_owned()),
            wanted_revision: wrev_b.clone(),
            status: WantedNonCopyStatus::RevisionChanged,
            detail: Some("edited again before upload".to_owned()),
            current_revision: Some("rev-C".to_owned()),
        },
    )
    .unwrap();
    assert_eq!(ack, "revision_changed");

    let t_rev_retry = t_expired.checked_add(SignedDuration::from_secs(5)).unwrap();
    let lease_after_non_copy = lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        10,
        Some(300),
        t_rev_retry,
        store.as_ref(),
    )
    .unwrap();
    assert_eq!(
        lease_after_non_copy.wanted.len(),
        1,
        "revision_changed non-copy must immediately allow re-lease despite rev-A's live receipt"
    );
    assert_eq!(lease_after_non_copy.wanted[0].candidate_id, "item-edit");

    // 7. Client reports `scan/changes` updating item-edit to rev-C, leases rev-C,
    // and delivers distinct new pixels.
    folder_scan_changes(
        journal,
        cid,
        folder_id,
        vec![make_item(
            "item-edit",
            "a.jpg",
            "2026-12-01T10:00:00Z",
            "rev-C",
        )],
        Vec::new(),
        Some(false),
        Some("authorized"),
        None,
        None,
        store.as_ref(),
    )
    .unwrap();
    let t_c = t_rev_retry
        .checked_add(SignedDuration::from_secs(5))
        .unwrap();
    let lease_c =
        lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), t_c, store.as_ref())
            .unwrap();
    assert_eq!(lease_c.wanted.len(), 1);
    assert_eq!(lease_c.wanted[0].candidate_id, "item-edit");
    let wrev_c = lease_c.wanted[0].wanted_revision.clone();
    assert_ne!(wrev_c, wrev_b);

    let bytes_c = distinct_jpeg(99);
    let out_c = deliver_original("item-edit", &wrev_c, &bytes_c).unwrap();
    assert!(!out_c.duplicate, "edited rev-C must land as a new receipt");
    assert_ne!(
        out_c.coordinate, coord_a,
        "edited rev-C must not collide with or overwrite rev-A"
    );

    // HTTP retry of rev-C returns duplicate pointing at rev-C's coordinate (not rev-A!).
    let retry_c = deliver_original("item-edit", &wrev_c, &bytes_c).unwrap();
    assert!(retry_c.duplicate);
    assert_eq!(retry_c.coordinate, out_c.coordinate);
    assert_eq!(retry_c.receipt_id, out_c.receipt_id);

    // After rev-C delivery, nothing remains wanted (neither item-edit nor unchanged nor trashed).
    let t_done = t_c.checked_add(SignedDuration::from_secs(10)).unwrap();
    let after_c = lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        10,
        Some(300),
        t_done,
        store.as_ref(),
    )
    .unwrap();
    assert!(after_c.wanted.is_empty());
    assert_eq!(after_c.remaining, 0);
    let status_done = folder_collection_status_at(journal, &col, store.as_ref(), t_done).unwrap();
    assert_eq!(status_done.counts.waiting_on_device, 0);

    // 8. Metadata-only edit (rev-D with identical original bytes to rev-C) leases once,
    // deduplicates cleanly on verified original digest, and never loops.
    folder_scan_changes(
        journal,
        cid,
        folder_id,
        vec![make_item(
            "item-edit",
            "a.jpg",
            "2026-12-01T10:00:00Z",
            "rev-D",
        )],
        Vec::new(),
        Some(false),
        Some("authorized"),
        None,
        None,
        store.as_ref(),
    )
    .unwrap();
    let t_d = t_done.checked_add(SignedDuration::from_secs(10)).unwrap();
    let lease_d =
        lease_folder_wanted_at(journal, cid, folder_id, 10, Some(300), t_d, store.as_ref())
            .unwrap();
    assert_eq!(lease_d.wanted.len(), 1);
    let wrev_d = lease_d.wanted[0].wanted_revision.clone();
    let out_d = deliver_original("item-edit", &wrev_d, &bytes_c).unwrap();
    assert!(out_d.duplicate);
    assert_eq!(out_d.coordinate, out_c.coordinate);

    let after_d = lease_folder_wanted_at(
        journal,
        cid,
        folder_id,
        10,
        Some(300),
        t_d.checked_add(SignedDuration::from_secs(10)).unwrap(),
        store.as_ref(),
    )
    .unwrap();
    assert!(after_d.wanted.is_empty());
    assert_eq!(after_d.remaining, 0);
}
