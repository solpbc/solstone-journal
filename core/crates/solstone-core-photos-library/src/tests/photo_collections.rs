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
