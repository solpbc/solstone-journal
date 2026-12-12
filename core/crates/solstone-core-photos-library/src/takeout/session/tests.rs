// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::*;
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
