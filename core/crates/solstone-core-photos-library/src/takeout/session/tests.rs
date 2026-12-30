// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
use crate::tests::distinct_jpeg;
use base64::Engine as _;
use solstone_core_format::photo_collection::CaptureTimePrecision;

fn dated(instant: &str) -> TakeoutStill {
    TakeoutStill {
        capture_time: CaptureTimeEvidence::ExactInstant {
            instant: instant.into(),
            recorded_offset_seconds: Some(-3600),
            precision: CaptureTimePrecision::Second,
            provenance: CaptureTimeProvenance::Sidecar,
        },
        favorite: true,
        ..Default::default()
    }
}

fn send(s: &mut Session, j: &Path, action: Value) -> Result<Value, Failure> {
    s.apply(
        j,
        "device",
        "generation",
        Request {
            version: 2,
            run: Some("a".repeat(64)),
            review_id: s.0.as_ref().map(|a| a.review_id.clone()),
            action: serde_json::from_value(action).unwrap(),
        },
        || Some("e".repeat(64)),
    )
}

fn seal(j: &Path, resume: bool, anchor: i64) -> (Session, Value) {
    let mut s = Session::default();
    let batch = json!({"op":"batch","offset":0,"rows":[dated("2024-01-02T00:00:00Z"),
            dated("2023-09-01T00:00:00Z"),dated("2024-01-07T10:00:00Z"),dated("2023-05-01T00:00:00Z"),
            dated("2020-01-01T12:00:00Z")]});
    let mut ids = ["a", "b"].into_iter().skip(usize::from(resume));
    let start = s
        .apply(
            j,
            "device",
            "generation",
            Request {
                version: 2,
                review_id: None,
                run: resume.then(|| "a".repeat(64)),
                action: Action::Start {
                    total: 5,
                    fingerprint: "b".repeat(64),
                    local: LocalCounts {
                        duplicates: 1,
                        unsupported: 2,
                        unreadable: 1,
                        metadata_errors: 1,
                        trashed: 0,
                        ambiguous: 0,
                        input_kind: "folder".into(),
                        has_tgz: false,
                    },
                },
            },
            || ids.next().map(|v| if resume { "c" } else { v }.repeat(64)),
        )
        .unwrap();
    send(&mut s, j, batch).unwrap();
    send(&mut s, j, json!({"op":"seal"})).unwrap();
    let active = s.0.as_mut().unwrap();
    let plan = active.plan.take().unwrap();
    active
        .seal(plan, anchor, if resume { "f" } else { "d" }.repeat(64))
        .unwrap();
    let menu = s
        .dashboard(j, start["review_id"].as_str().unwrap())
        .unwrap();
    (s, menu)
}
fn decide(s: &mut Session, j: &Path, view: &Value, range: Option<&str>) -> Result<Value, Failure> {
    s.decide(
        j,
        ReviewAction {
            run_id: view["run_id"].as_str().unwrap().into(),
            action: if range.is_some() {
                "select_range"
            } else {
                "confirm_import"
            }
            .into(),
            range: range.map(String::from),
        },
        "9".repeat(64),
    )
}
fn with_no_offset(instant: &str) -> TakeoutStill {
    let mut still = dated(instant);
    let CaptureTimeEvidence::ExactInstant {
        recorded_offset_seconds,
        ..
    } = &mut still.capture_time
    else {
        unreachable!()
    };
    *recorded_offset_seconds = None;
    still
}

fn live_in(j: &Path, zone: &str) {
    std::fs::create_dir_all(j.join("config")).unwrap();
    std::fs::write(
        j.join("config/journal.json"),
        json!({"identity": {"timezone": zone}}).to_string(),
    )
    .unwrap();
}

/// The importer's scan of an export, up to the journal's answer to it.
fn scan(
    j: &Path,
    resume: bool,
    export: &str,
    rows: &[TakeoutStill],
) -> (Session, Result<Value, Failure>) {
    let mut s = Session::default();
    let start = json!({"op":"start","total":rows.len(),"fingerprint":export.repeat(64),"local":{
        "duplicates":0,"unsupported":0,"unreadable":0,"metadata_errors":0,"trashed":0,
        "ambiguous":0,"input_kind":"folder","has_tgz":false}});
    let mut ids = ["a", "b"].into_iter().skip(usize::from(resume));
    s.apply(
        j,
        "device",
        "generation",
        Request {
            version: 2,
            review_id: None,
            run: resume.then(|| "a".repeat(64)),
            action: serde_json::from_value(start).unwrap(),
        },
        || ids.next().map(|id| id.repeat(64)),
    )
    .unwrap();
    send(&mut s, j, json!({"op":"batch","offset":0,"rows":rows})).unwrap();
    let sealed = send(&mut s, j, json!({"op":"seal"}));
    (s, sealed)
}

fn confirm(s: &mut Session, j: &Path) -> Value {
    let review = s.0.as_ref().unwrap().review_id.clone();
    let view = s.dashboard(j, &review).unwrap();
    decide(s, j, &view, None).unwrap();
    send(s, j, json!({"op":"claim"})).unwrap()
}

fn copy(s: &mut Session, j: &Path, ordinal: u8) {
    let jpeg = base64::engine::general_purpose::STANDARD.encode(distinct_jpeg(ordinal));
    let original = format!("{:x}", Sha256::digest([ordinal]));
    let sent = json!({"op":"copy","ordinal":ordinal,"original_sha256":original,"jpeg":jpeg});
    assert_eq!(send(s, j, sent).unwrap()["result"], "received");
}

fn only_import(j: &Path) -> PathBuf {
    let mut imports = std::fs::read_dir(j.join("imports"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.join("import.json").is_file());
    let import = imports.next().unwrap();
    assert!(imports.next().is_none());
    import
}

/// Rewrites the import as a journal saved it before it kept the fingerprint.
fn as_saved_before(j: &Path) {
    let path = only_import(j).join("import.json");
    let mut saved: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let selection = saved["photo_selection"].as_object_mut().unwrap();
    selection.remove("fingerprint").unwrap();
    selection.insert("digest".into(), json!("d".repeat(64)));
    std::fs::write(path, saved.to_string()).unwrap();
}

/// Where each photo is, by position in the export.
fn places(j: &Path) -> BTreeMap<u64, String> {
    std::fs::read_to_string(only_import(j).join("selected-copies.jsonl"))
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str::<Value>(line).unwrap())
        .filter(|row| !row["result"].is_null())
        .map(|row| {
            let place = &row["coordinate"];
            assert!(
                j.join("chronicle")
                    .join(place["day"].as_str().unwrap())
                    .join("photos")
                    .join(place["segment"].as_str().unwrap())
                    .is_dir()
            );
            let day = place["day"].as_str().unwrap().to_owned();
            (row["ordinal"].as_u64().unwrap(), day)
        })
        .collect()
}

#[test]
fn an_interrupted_import_carries_on_when_the_owners_zone_changes() {
    // Evenings in Denver, which are already the next day in UTC.
    let rows = [
        with_no_offset("2026-11-20T03:30:00Z"),
        with_no_offset("2026-11-22T03:30:00Z"),
        with_no_offset("2026-11-24T03:30:00Z"),
    ];
    for older in [false, true] {
        for (zone, days) in [
            ("UTC", ["20261120", "20261122", "20261124"]),
            ("America/Denver", ["20261120", "20261121", "20261123"]),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let j = dir.path();
            live_in(j, "UTC");
            let (mut s, sealed) = scan(j, false, "b", &rows);
            sealed.unwrap();
            let claimed = confirm(&mut s, j);
            copy(&mut s, j, 0);
            drop(s);
            if older {
                as_saved_before(j);
            }

            live_in(j, zone);
            let (mut s, sealed) = scan(j, true, "b", &rows);
            assert_eq!(sealed.unwrap()["pending"], json!([1, 2]));
            let resumed = confirm(&mut s, j);
            assert_eq!(resumed["import_id"], claimed["import_id"]);
            copy(&mut s, j, 1);
            copy(&mut s, j, 2);
            let done = send(&mut s, j, json!({"op":"finish"})).unwrap();
            assert_eq!(done["complete"], true);
            assert_eq!(done["received"], 3);
            // The first stays on the day it was given.
            let days = [0, 1, 2].map(|i| (i, days[i as usize].to_owned()));
            assert_eq!(places(j), BTreeMap::from(days), "{older} {zone}");
        }
    }
}

#[test]
fn an_interrupted_import_never_goes_on_with_another_export() {
    let rows = [dated("2026-11-20T03:30:00Z"), dated("2026-11-22T03:30:00Z")];
    let dir = tempfile::tempdir().unwrap();
    let j = dir.path();
    let (mut s, sealed) = scan(j, false, "b", &rows);
    sealed.unwrap();
    confirm(&mut s, j);
    copy(&mut s, j, 0);
    drop(s);
    let (_, other) = scan(j, true, "c", &rows);
    assert_eq!(other, Err(Failure::Expired));
    let (_, same) = scan(j, true, "b", &rows);
    assert_eq!(same.unwrap()["pending"], json!([1]));
}

#[test]
fn an_interrupted_import_ends_when_the_number_of_photos_changes() {
    let two = [dated("2026-11-20T03:30:00Z"), dated("2026-11-22T03:30:00Z")];
    let mut three = two.to_vec();
    three.push(dated("2026-11-24T03:30:00Z"));
    for older in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let j = dir.path();
        let (mut s, sealed) = scan(j, false, "b", &two);
        sealed.unwrap();
        confirm(&mut s, j);
        copy(&mut s, j, 0);
        drop(s);
        if older {
            as_saved_before(j);
        }
        let (_, sealed) = scan(j, true, "b", &three);
        assert_eq!(sealed, Err(Failure::Expired), "{older}");
    }
}

#[test]
fn an_interrupted_import_ends_when_a_photo_it_started_is_no_longer_chosen() {
    let screenshot = TakeoutStill {
        screenshot: true,
        favorite: false,
        ..dated("2026-11-20T03:30:00Z")
    };
    let chosen = dated("2026-11-22T03:30:00Z");
    let before = [chosen.clone(), chosen.clone(), screenshot.clone()];
    let after = [screenshot, chosen.clone(), chosen];
    for (older, received) in [(false, true), (true, true), (false, false), (true, false)] {
        let dir = tempfile::tempdir().unwrap();
        let j = dir.path();
        let (mut s, sealed) = scan(j, false, "b", &before);
        assert_eq!(sealed.unwrap()["pending"], json!([0, 1]));
        confirm(&mut s, j);
        copy(&mut s, j, 0);
        drop(s);
        if older {
            as_saved_before(j);
        }
        if !received {
            // Stopped while the photo was being saved: only its first line is there.
            let path = only_import(j).join("selected-copies.jsonl");
            let lines = std::fs::read_to_string(&path).unwrap();
            let started = lines.split_inclusive('\n').next().unwrap();
            assert_ne!(started, lines);
            std::fs::write(&path, started).unwrap();
        }
        let (_, sealed) = scan(j, true, "b", &after);
        assert_eq!(sealed, Err(Failure::Expired), "{older} {received}");
    }
}

#[test]
fn a_still_with_no_offset_or_place_is_on_the_owners_day() {
    let dir = tempfile::tempdir().unwrap();
    live_in(dir.path(), "America/Denver");
    // 8:30 in the evening in Denver, and an hour behind UTC where one was taken.
    let recorded = dated("2026-11-20T03:30:00Z");
    let rows = [with_no_offset("2026-11-20T03:30:00Z"), recorded];
    let (s, sealed) = scan(dir.path(), false, "b", &rows);
    sealed.unwrap();
    let plan = s.0.as_ref().unwrap().plan.as_ref().unwrap();
    for (still, local) in [
        (0, "2026-11-19T20:30:00-07:00"),
        (1, "2026-11-20T02:30:00-01:00"),
    ] {
        let metadata = &plan.wanted[&still].metadata;
        assert_eq!(metadata.local_iso.as_deref(), Some(local));
        assert_eq!(metadata.timezone.as_deref(), Some("America/Denver"));
    }
}
#[test]
fn dashboard_cutoff_stale_tabs_and_resumed_scope() {
    let dir = tempfile::tempdir().unwrap();
    let j = dir.path();
    let anchor = "2024-02-01T00:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .as_second();
    let (mut s, menu) = seal(j, false, anchor);
    let opts = &menu["range_options"];
    for (i, n) in [5, 4, 3, 2].into_iter().enumerate() {
        assert_eq!(opts[i]["selected_photos"], n);
        assert_eq!(opts[i]["days"], n);
    }
    assert_eq!(opts[3]["earliest_date"], "2024-01-01");
    assert_eq!(menu["scanned_total"], 9);
    assert_eq!(
        send(&mut s, j, json!({"op":"claim"})),
        Err(Failure::Conflict)
    );
    let narrow = decide(&mut s, j, &menu, Some("30d")).unwrap();
    assert_eq!(narrow["days_count"], 2);
    assert_eq!(narrow["left_out"]["outside_range"], 3);
    assert_eq!(decide(&mut s, j, &menu, None), Err(Failure::Conflict));
    assert_eq!(
        send(&mut s, j, json!({"op":"status"})).unwrap()["review"],
        "waiting"
    );
    assert_eq!(
        decide(&mut s, j, &narrow, None).unwrap()["kind"],
        "confirmed"
    );
    assert!(!j.join("imports").exists());
    assert_eq!(
        send(&mut s, j, json!({"op":"status"})).unwrap()["pending"],
        json!([0, 2])
    );
    let claimed = send(&mut s, j, json!({"op":"claim"})).unwrap();
    assert_eq!(claimed["pending"], json!([0, 2]));
    assert_eq!(
        s.dashboard(j, &"b".repeat(64)).unwrap()["import_id"],
        claimed["import_id"]
    );
    assert_eq!(
        send(
            &mut s,
            j,
            json!({"op":"copy","ordinal":1,"original_sha256":"c".repeat(64),"jpeg":""})
        ),
        Err(Failure::Invalid)
    );
    drop(s);
    let later = anchor + 40 * 86400;
    let (mut s, resumed) = seal(j, true, later);
    assert_eq!(resumed["selected_range"], "30d");
    assert_eq!(resumed["range_options"].as_array().unwrap().len(), 1);
    assert_eq!(resumed["selected_count"], 2);
    assert_eq!(s.dashboard(j, &"b".repeat(64)).unwrap()["kind"], "idle");
    assert_eq!(decide(&mut s, j, &narrow, None), Err(Failure::Conflict));
    assert_eq!(
        decide(&mut s, j, &resumed, Some("all")),
        Err(Failure::Conflict)
    );
    assert_eq!(
        send(&mut s, j, json!({"op":"claim"})),
        Err(Failure::Conflict)
    );
    let stale = Request {
        version: 2,
        run: Some("a".repeat(64)),
        review_id: Some("b".repeat(64)),
        action: Action::Cancel,
    };
    assert_eq!(
        s.apply(j, "device", "generation", stale, || None),
        Err(Failure::Expired)
    );
    decide(&mut s, j, &resumed, None).unwrap();
    assert_eq!(send(&mut s, j, json!({"op":"claim"})).unwrap(), claimed);
    let (mut fresh, new) = seal(j, false, later);
    let empty = decide(&mut fresh, j, &new, Some("30d")).unwrap();
    assert_eq!(empty["can_confirm"], false);
    assert_eq!(decide(&mut fresh, j, &empty, None), Err(Failure::Conflict));
    assert_eq!(
        decide(&mut fresh, j, &empty, Some("all")).unwrap()["can_confirm"],
        true
    );
}

#[test]
fn only_the_reviewed_ordinals_survive_each_preset_and_expiry_revokes_approval() {
    let anchor = "2024-02-01T00:00:00Z"
        .parse::<Timestamp>()
        .unwrap()
        .as_second();
    for (range, expected) in [
        ("all", vec![0, 1, 2, 3, 4]),
        ("1y", vec![0, 1, 2, 3]),
        ("6m", vec![0, 1, 2]),
        ("30d", vec![0, 2]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let j = dir.path();
        let (mut session, initial) = seal(j, false, anchor);
        let choice = decide(&mut session, j, &initial, Some(range)).unwrap();
        assert_eq!(choice["selected_count"], expected.len());
        assert_eq!(choice["days_count"], expected.len());
        assert_eq!(choice["left_out"]["total"], 9 - expected.len());
        decide(&mut session, j, &choice, None).unwrap();
        let result = send(&mut session, j, json!({"op":"status"})).unwrap();
        assert_eq!(result["pending"], json!(expected));
        assert_eq!(result["days"], choice["days_count"]);
        // A newly booted machine may have less than IDLE on its monotonic clock.
        let Some(past) = Instant::now().checked_sub(IDLE) else {
            continue;
        };
        session.0.as_mut().unwrap().updated = past;
        assert_eq!(
            send(&mut session, j, json!({"op":"claim"})),
            Err(Failure::Expired)
        );
        assert!(!j.join("imports").exists());
    }
}
