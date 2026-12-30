// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! What the receipt takes in, what it refuses and how each refusal is typed.

use super::*;
use crate::holding::{WantedAssetStatus, load_wanted_state, save_wanted_state};
use solstone_core_format::content::{LIBRARY_PHOTO_INPUT, LIBRARY_PHOTO_RAW, LIBRARY_PHOTO_RESULT};

pub(super) fn photo_segments(journal: &Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    let Ok(days) = fs::read_dir(journal.join("chronicle")) else {
        return out;
    };
    for day in days.flatten() {
        if let Ok(segments) = fs::read_dir(day.path().join(PHOTOS_SOURCE)) {
            out.extend(segments.flatten().map(|s| s.path()).filter(|p| p.is_dir()));
        }
    }
    out.sort();
    out
}

/// The receipt's writes: photo segments and the wanted reservations.
pub(super) fn footprint(journal: &Path) -> (Vec<std::path::PathBuf>, Option<Vec<u8>>) {
    (
        photo_segments(journal),
        fs::read(holding_root(journal).join("wanted/state.json")).ok(),
    )
}

pub(super) fn set_up(journal: &Path, rows: Vec<ScanAssetRow>, range: RangeSpec) {
    let count = rows.len();
    scan_start(
        journal,
        "phone",
        "Phone",
        "iphone",
        "authorized",
        count,
        std_catalog(),
    )
    .unwrap();
    scan_batch(journal, "phone", 0, rows, Some(count)).unwrap();
    scan_finish(journal, "phone", Some(count), None, None, None).unwrap();
    choose_range(journal, &range).unwrap();
}

pub(super) fn kept(id: &str, at: &str) -> ScanAssetRow {
    ScanAssetRow {
        favorite: true,
        ..make_row(id, at, &[SMART_CAPTURED_BY_ME])
    }
}

pub(super) fn receive(
    journal: &Path,
    cid: &str,
    asset: &str,
) -> Result<CopyIngestOutcome, PhotoCopyError> {
    receive_photo_copy(journal, cid, asset, None, &distinct_jpeg(6), None)
}

fn fresh(outcome: Result<CopyIngestOutcome, PhotoCopyError>) -> String {
    match outcome {
        Ok(CopyIngestOutcome::Received {
            duplicate: false,
            receipt_id,
            ..
        }) => receipt_id,
        other => panic!("expected a new receipt, got {other:?}"),
    }
}

fn not_wanted(journal: &Path, asset: &str) {
    let before = footprint(journal);
    let outcome = receive(journal, "phone", asset);
    assert!(
        matches!(outcome, Err(PhotoCopyError::NotWanted(_))),
        "{asset}: {outcome:?}"
    );
    assert_eq!(footprint(journal), before, "{asset}");
}

fn selection_pending(journal: &Path, asset: &str, case: &str) {
    let before = footprint(journal);
    let outcome = receive(journal, "phone", asset);
    assert!(
        matches!(outcome, Err(PhotoCopyError::SelectionPending(_))),
        "{case} {asset}: {outcome:?}"
    );
    assert_eq!(footprint(journal), before, "{case} {asset}");
}

/// Run `check` with `state.json` edited by `edit`, then restore it.
fn with_state(journal: &Path, edit: impl FnOnce(&mut serde_json::Value), check: impl FnOnce()) {
    let path = holding_root(journal).join("state.json");
    let original = fs::read(&path).unwrap();
    let mut state: serde_json::Value = serde_json::from_slice(&original).unwrap();
    edit(&mut state);
    fs::write(&path, serde_json::to_vec(&state).unwrap()).unwrap();
    check();
    fs::write(&path, original).unwrap();
}

fn with_config(journal: &Path, config: &[u8], check: impl FnOnce()) {
    let path = journal.join("config/journal.json");
    let original = fs::read(&path).ok();
    fs::write(&path, config).unwrap();
    check();
    match original {
        Some(bytes) => fs::write(&path, bytes).unwrap(),
        None => fs::remove_file(&path).unwrap(),
    }
}

fn pending_states(journal: &Path, assets: &[&str]) {
    for asset in assets {
        with_state(
            journal,
            |s| s["scan_active"] = true.into(),
            || selection_pending(journal, asset, "scan active"),
        );
        with_state(
            journal,
            |s| s["scan_complete"] = false.into(),
            || selection_pending(journal, asset, "scan incomplete"),
        );
        with_state(
            journal,
            |s| {
                s.as_object_mut().unwrap().remove("chosen_range");
            },
            || selection_pending(journal, asset, "no range"),
        );
        for reason in [
            "access_limited",
            "access_off",
            "smart_album_contract_failed",
        ] {
            with_state(
                journal,
                |s| s["attention_reason"] = reason.into(),
                || selection_pending(journal, asset, reason),
            );
        }
        with_config(journal, br#"{"photos_library":{"enabled":false}}"#, || {
            selection_pending(journal, asset, "disabled")
        });
        with_config(journal, b"{not json", || {
            selection_pending(journal, asset, "unreadable config")
        });
    }
}

fn rows() -> Vec<ScanAssetRow> {
    let mut screenshot = make_row(
        "left-out",
        "2026-11-19T18:20:00Z",
        &[SMART_CAPTURED_BY_ME, SMART_SCREENSHOTS],
    );
    screenshot.screenshot = true;
    vec![
        kept("own", "2026-11-19T18:00:00Z"),
        ScanAssetRow {
            cloud_id: Some("cloud-expired".into()),
            ..kept("expired", "2026-11-19T18:01:00Z")
        },
        ScanAssetRow {
            cloud_id: Some("cloud-unleased".into()),
            ..kept("unleased", "2026-11-19T18:02:00Z")
        },
        kept("paused", "2026-11-19T18:03:00Z"),
        kept("after-off", "2026-11-19T18:04:00Z"),
        kept("old", "2020-01-01T12:00:00Z"),
        make_row("saved-1", "2026-11-19T18:10:00Z", &[SMART_RECENTLY_SAVED]),
        make_row("saved-2", "2026-11-19T18:11:00Z", &[SMART_RECENTLY_SAVED]),
        screenshot,
    ]
}

#[test]
fn receipt_accepts_any_selected_photo_and_types_each_refusal() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    set_up(
        journal,
        rows(),
        RangeSpec::Custom {
            since: "2026-11-01".into(),
            until: None,
        },
    );
    let decision = |id: &str| {
        crate::holding::load_decisions(journal)
            .unwrap()
            .into_iter()
            .find(|d| d.id == id)
            .unwrap()
            .decision
    };
    assert_eq!(decision("saved-1"), DecisionKind::StageOthersFaceCheck);
    assert_eq!(decision("left-out"), DecisionKind::LeftOut);
    assert_eq!(decision("old"), DecisionKind::Keep);

    // A lease that expired, a device that never held one, and a paused source.
    let leased = lease_wanted(journal, "phone", 20, None).unwrap();
    assert!(leased.wanted.iter().any(|w| w.asset_id == "expired"));
    let mut wanted = load_wanted_state(journal).unwrap();
    wanted.set(
        "expired".into(),
        WantedAssetStatus::Leased {
            cid: "phone".into(),
            leased_at: "2020-01-01T00:00:00Z".into(),
            expires_at: "2020-01-01T00:05:00Z".into(),
        },
    );
    save_wanted_state(journal, &wanted).unwrap();
    fresh(receive_photo_copy(
        journal,
        "tablet",
        "expired",
        Some("cloud-expired"),
        &distinct_jpeg(6),
        None,
    ));
    fresh(receive_photo_copy(
        journal,
        "laptop",
        "unleased",
        Some("cloud-unleased"),
        &distinct_jpeg(6),
        None,
    ));
    set_paused(journal, true).unwrap();
    fresh(receive(journal, "phone", "paused"));
    set_paused(journal, false).unwrap();

    // A conditional photo already received keeps its receipt after faces go off.
    let first = fresh(receive(journal, "phone", "saved-1"));
    fs::write(
        journal.join("config/journal.json"),
        br#"{"faces":{"enabled":true,"photo_match_enabled":false}}"#,
    )
    .unwrap();
    assert!(matches!(
        receive(journal, "phone", "saved-1"),
        Ok(CopyIngestOutcome::Received { duplicate: true, ref receipt_id, .. }) if *receipt_id == first
    ));
    not_wanted(journal, "saved-2");
    fs::remove_file(journal.join("config/journal.json")).unwrap();

    not_wanted(journal, "unknown");
    not_wanted(journal, "left-out");
    not_wanted(journal, "old");

    // Only a bad upload is invalid.
    let jpeg = distinct_jpeg(6);
    let mut tagged = jpeg[..2].to_vec();
    tagged.extend_from_slice(b"\xff\xe1\x00\x0aExif\0\0xx");
    tagged.extend_from_slice(&jpeg[2..]);
    let before = footprint(journal);
    assert!(matches!(
        receive_photo_copy(journal, "phone", "own", None, &tagged, None),
        Err(PhotoCopyError::Invalid(_))
    ));
    assert_eq!(footprint(journal), before);

    pending_states(journal, &["own"]);

    // Selection files exist but this asset has no decision in them yet.
    let decisions = holding_root(journal).join("selection/decisions.json");
    let aside = journal.join("decisions.json.aside");
    fs::rename(&decisions, &aside).unwrap();
    selection_pending(journal, "own", "no decision");
    fs::rename(&aside, &decisions).unwrap();

    turn_off(journal).unwrap();
    not_wanted(journal, "after-off");
    // Turning the source off withdrew the copy received before it; a resend is refused.
    not_wanted(journal, "expired");

    let unset = tempfile::tempdir().unwrap();
    selection_pending(unset.path(), "own", "no holding area");
    assert!(!holding_root(unset.path()).exists());
}

#[test]
fn an_unknown_or_left_out_asset_waits_while_the_source_is_unsettled() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    set_up(journal, rows(), RangeSpec::Preset("all".into()));
    not_wanted(journal, "unknown");
    not_wanted(journal, "left-out");
    pending_states(journal, &["unknown", "left-out"]);
}

#[test]
fn a_capture_time_the_importer_cannot_place_is_still_received() {
    // The lease ranks by the parsed instant, so it offers these assets; the
    // importer cannot place either clock and falls back to the receipt instant.
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    fs::create_dir_all(journal.join("config")).unwrap();
    fs::write(
        journal.join("config/journal.json"),
        r#"{"identity": {"timezone": "America/Denver"}}"#,
    )
    .unwrap();
    set_up(
        journal,
        vec![
            kept("minute-only", "2026-11-19T18:05"),
            kept("placeholder", "1970-01-01T00:00:00Z"),
        ],
        RangeSpec::Preset("all".into()),
    );
    let offered: Vec<_> = lease_wanted(journal, "phone", 20, None)
        .unwrap()
        .wanted
        .into_iter()
        .map(|w| w.asset_id)
        .collect();
    assert_eq!(offered.len(), 2, "{offered:?}");
    for asset in offered {
        let before = photo_segments(journal).len();
        let days = || {
            let now = jiff::Timestamp::now();
            now.to_zoned_datetime(solstone_core_time::zone("America/Denver").unwrap())
                .strftime("%Y%m%d")
                .to_string()
        };
        let early = days();
        fresh(receive(journal, "phone", &asset));
        let filed = photo_segments(journal);
        assert_eq!(filed.len(), before + 1);
        let arrived = [early, days()];
        for photo in filed {
            let day = photo.ancestors().nth(2).unwrap().file_name().unwrap();
            assert!(arrived.iter().any(|d| day == d.as_str()), "{photo:?}");
        }
    }
}

#[test]
fn every_offered_photo_is_received_from_the_leasing_device_or_another_after_expiry() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    seed_meeting_person(journal, "alice", "Alice", 3);
    let tokyo = |mut row: ScanAssetRow| {
        row.location = Some(AssetLocation {
            latitude: 35.6812,
            longitude: 139.7671,
            horizontal_accuracy_m: Some(10.0),
            altitude: None,
        });
        row
    };
    let mut rows = vec![
        kept("at-start", "2026-11-10T00:00:00Z"),
        kept("at-end", "2026-11-20T00:00:00Z"),
        kept("before-start", "2026-11-09T23:59:59Z"),
        kept("after-end", "2026-11-20T00:00:01Z"),
        tokyo(kept("tokyo-late", "2026-11-19T20:00:00Z")),
        tokyo(kept("tokyo-early", "2026-11-10T00:30:00Z")),
    ];
    for i in 0..6 {
        rows.push(kept(
            &format!("own-{i}"),
            &format!("2026-11-1{i}T12:00:00Z"),
        ));
        rows.push(make_row(
            &format!("saved-{i}"),
            &format!("2026-11-1{i}T12:10:00Z"),
            &[SMART_RECENTLY_SAVED],
        ));
    }
    for row in &mut rows {
        row.cloud_id = Some(format!("cloud-{}", row.id));
    }
    set_up(
        journal,
        rows,
        RangeSpec::Custom {
            since: "2026-11-10T00:00:00Z".into(),
            until: Some("2026-11-20T00:00:00Z".into()),
        },
    );
    not_wanted(journal, "before-start");
    not_wanted(journal, "after-end");

    let mut received = 0;
    let mut conditional = 0;
    for faces in [
        r#"{}"#,
        r#"{"faces":{"enabled":true,"photo_match_enabled":false}}"#,
    ] {
        fs::write(journal.join("config/journal.json"), faces).unwrap();
        let page = lease_wanted(journal, "phone", 100, None).unwrap();
        assert!(!page.backpressured);
        let (now, later) = page.wanted.split_at(page.wanted.len() / 2);
        for item in now {
            fresh(receive(journal, "phone", &item.asset_id));
            conditional += usize::from(item.reason_kind == "others_face_check");
        }
        let mut wanted = load_wanted_state(journal).unwrap();
        for item in later {
            wanted.set(
                item.asset_id.clone(),
                WantedAssetStatus::Leased {
                    cid: "phone".into(),
                    leased_at: "2020-01-01T00:00:00Z".into(),
                    expires_at: "2020-01-01T00:05:00Z".into(),
                },
            );
        }
        save_wanted_state(journal, &wanted).unwrap();
        for item in later {
            fresh(receive_photo_copy(
                journal,
                "tablet",
                &item.asset_id,
                item.cloud_id.as_deref(),
                &distinct_jpeg(6),
                None,
            ));
            conditional += usize::from(item.reason_kind == "others_face_check");
        }
        received += page.wanted.len();
    }
    // Both bounds, both zones and the conditional photos were all offered.
    assert_eq!(received, 4 + 12);
    assert!(conditional > 0);
}

#[test]
fn a_receipt_leaves_other_pending_photos_to_sense_after_a_selection_change() {
    let temp = tempfile::tempdir().unwrap();
    let journal = temp.path();
    set_up(
        journal,
        vec![
            kept("a", "2026-11-19T18:00:00Z"),
            kept("b", "2026-11-19T18:01:00Z"),
        ],
        RangeSpec::Preset("all".into()),
    );
    let b_receipt = fresh(receive(journal, "phone", "b"));
    let wanted = |asset| {
        load_wanted_state(journal)
            .unwrap()
            .assets
            .get(asset)
            .cloned()
    };
    let b_row = wanted("b");
    let b_dir = photo_segments(journal).remove(0);

    // A selection that no longer holds B, written before anything reconciled it.
    let path = holding_root(journal).join("selection/decisions.json");
    let mut decisions: Vec<serde_json::Value> =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    decisions.retain(|d| d["id"] != "b");
    fs::write(&path, serde_json::to_vec(&decisions).unwrap()).unwrap();

    fresh(receive(journal, "phone", "a"));
    assert_eq!(wanted("b"), b_row);
    assert!(b_dir.join(LIBRARY_PHOTO_INPUT).is_file());
    assert!(b_dir.join(LIBRARY_PHOTO_RAW).is_file());

    let detector = StubDetector {
        encoder: seed_meeting_person(journal, "p", "Person", 0),
        faces: vec![],
    };
    assert!(
        !process_raw_photo_with(
            journal,
            &b_dir.join(LIBRARY_PHOTO_RAW),
            &NoWire,
            &detector,
            &|| false
        )
        .unwrap()
    );
    assert_eq!(wanted("b"), None);
    let result: serde_json::Value =
        serde_json::from_slice(&fs::read(b_dir.join(LIBRARY_PHOTO_RESULT)).unwrap()).unwrap();
    assert_eq!(result["status"], "left_out");
    assert_eq!(result["reason"], "selection_changed");
    assert_eq!(result["receipt_id"], b_receipt.as_str());
    assert!(!b_dir.join(LIBRARY_PHOTO_RAW).exists());
}
