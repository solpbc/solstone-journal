// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

#![allow(clippy::disallowed_methods, reason = "the render harness drives node")]

use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::Command;

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tower::ServiceExt;

fn seeded_root() -> TempDir {
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/convey_home_seeded_journal");
    let copy = TempDir::new().expect("temporary journal");
    copy_tree(&source, copy.path());
    copy
}

fn copy_tree(source: &Path, destination: &Path) {
    fs::create_dir_all(destination).expect("destination creates");
    for entry in fs::read_dir(source).expect("source reads") {
        let entry = entry.expect("directory entry");
        let target = destination.join(entry.file_name());
        let kind = entry.file_type().expect("entry type");
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).expect("file copies");
        }
    }
}

/// The paths search has been asked to read again.
fn queued_keys(root: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join("indexer/todo")) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = entries
        .flatten()
        .filter_map(|entry| fs::read(entry.path()).ok())
        .filter_map(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .filter(|entry| entry["kind"] == "path")
        .filter_map(|entry| entry["key"].as_str().map(str::to_owned))
        .collect();
    keys.sort();
    keys
}

fn test_router(root: &Path) -> Router {
    let clock = solstone_core_home_web::Clock::fixed(
        jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 8, 14).at(22, 28, 35, 0))
            .unwrap(),
    );
    solstone_core_home_web::routes(
        root.to_path_buf(),
        clock,
        solstone_core_convey_shell::source_link::reference_is_moment,
    )
}

async fn get(router: Router, path: &str) -> (StatusCode, String, Option<String>, Vec<u8>) {
    let response = router
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let location = response
        .headers()
        .get(header::LOCATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body")
        .to_vec();
    (status, content_type, location, body)
}

async fn post(router: Router, path: &str, body: Value) -> (StatusCode, String, Vec<u8>) {
    let response = router
        .oneshot(
            Request::post(path)
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&body).expect("json bytes")))
                .expect("request"),
        )
        .await
        .expect("response");
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let body = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body")
        .to_vec();
    (status, content_type, body)
}

#[tokio::test]
async fn week_shell_serves_shell_html_for_trusted_week() {
    let journal = seeded_root();
    let router = test_router(journal.path());
    let (status, content_type, _, body) = get(router, "/app/home/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/html; charset=utf-8");
    let html = String::from_utf8(body).expect("utf8");
    assert!(html.contains("<!DOCTYPE html>"));
}

#[tokio::test]
async fn week_api_serves_valid_page_model() {
    let journal = seeded_root();
    let router = test_router(journal.path());
    let (status, content_type, _, body) = get(router, "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "application/json");
    let model: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(model["day"], "20260809");
    assert_eq!(model["title"], "week of august 9");
    assert_eq!(model["cells"].as_array().expect("cells").len(), 7);
    assert_eq!(
        model["missing_line"],
        "nothing in your journal from sunday, tuesday, wednesday, thursday, friday and saturday."
    );
    let rows = model["rows"].as_array().expect("rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["day_label"], "mon 10");
}

#[tokio::test]
async fn absent_weekly_reflection_serves_factual_fallback_when_activities_exist_and_404_when_empty()
{
    let journal = seeded_root();
    let root = journal.path();
    fs::create_dir_all(root.join("facets/work/activities")).unwrap();
    fs::write(
        root.join("facets/work/facet.json"),
        r#"{"name":"work","title":"Work"}"#,
    )
    .unwrap();
    fs::write(
        root.join("facets/work/activities/20190416.jsonl"),
        r#"{"id":"act_hist_1","start":"2019-04-16T10:00:00Z","end":"2019-04-16T10:30:00Z","title":"Reviewed bridge drawings","description":"Reviewed bridge drawings with Elena.","facet":"work","stream":"import.email","segments":["100000_0"]}"#,
    )
    .unwrap();
    let seg_dir = root.join("chronicle/20190416/import.email/100000_0");
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("transcript.md"), "Bridge drawings attached.").unwrap();

    let router = test_router(root);
    let (status, content_type, _, _) = get(router.clone(), "/app/home/week/20190414").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/html; charset=utf-8");

    let (status, content_type, _, body) = get(router.clone(), "/app/home/api/week/20190414").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "application/json");
    let model: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(model["day"], "20190414");
    assert_eq!(model["cells"].as_array().expect("cells").len(), 0);
    assert_eq!(model["rows"].as_array().expect("rows").len(), 1);
    assert_eq!(model["rows"][0]["leave_out_key"], Value::Null);

    let (status, _, _, _) = get(router.clone(), "/app/home/week/20190421").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _, _) = get(router, "/app/home/api/week/20190421").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn week_containment_and_absence_on_nonexistent_root() {
    let temp = TempDir::new().unwrap();
    let nonexistent_journal = temp.path().join("nonexistent_journal_root");
    let router = test_router(&nonexistent_journal);

    for stem in [
        "%2E%2E",
        "%2E%2E%5Cx",
        "%252e%252e",
        "%25252e%25252e",
        "20260231",
        "99999999",
    ] {
        let shell_url = format!("/app/home/week/{stem}");
        let (status, _, _, body) = get(router.clone(), &shell_url).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{shell_url}");
        assert!(
            String::from_utf8_lossy(&body).contains("your journal won't follow this link."),
            "{shell_url}"
        );
        assert!(!nonexistent_journal.exists());

        let api_url = format!("/app/home/api/week/{stem}");
        let (status, _, _, body) = get(router.clone(), &api_url).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{api_url}");
        assert!(
            String::from_utf8_lossy(&body).contains("your journal won't follow this link."),
            "{api_url}"
        );
        assert!(!nonexistent_journal.exists());

        let leave_out_url = format!("/app/home/api/week/{stem}/leave-out");
        let (status, _, body) = post(
            router.clone(),
            &leave_out_url,
            json!({ "key": "k1", "undo": false }),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{leave_out_url}");
        assert!(
            String::from_utf8_lossy(&body).contains("your journal won't follow this link."),
            "{leave_out_url}"
        );
        assert!(!nonexistent_journal.exists());
    }

    // Sunday 20260308 on nonexistent root -> Absent
    let (status, _, _, body) = get(router.clone(), "/app/home/week/20260308").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(String::from_utf8_lossy(&body).contains("it isn't in your journal."));
    assert!(!nonexistent_journal.exists());

    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260308").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(String::from_utf8_lossy(&body).contains("it isn't in your journal."));
    assert!(!nonexistent_journal.exists());

    let (status, _, body) = post(
        router,
        "/app/home/api/week/20260308/leave-out",
        json!({ "key": "k1", "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "couldn't leave this out. nothing changed.");
    assert!(!nonexistent_journal.exists());
}

#[tokio::test]
async fn week_untrusted_files_matrix() {
    let now = jiff::tz::Offset::UTC
        .to_timestamp(jiff::civil::date(2026, 8, 14).at(12, 0, 0, 0))
        .unwrap();
    let sun = "20260308";

    let test_cases = [
        // 1. Broken JSON syntax -> CouldntCheck (500)
        (
            "not valid json {",
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 2. Missing version -> CouldntCheck (500)
        (
            r#"{"days":[]}"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 3. Version string "1" -> CantShow (404)
        (
            r#"{"version":"1","days":[]}"#,
            StatusCode::NOT_FOUND,
            "your journal can't show this kind of source.",
            "the week of march 8 couldn't be read.",
        ),
        // 4. Version integer 2 -> CantShow (404)
        (
            r#"{"version":2,"days":[]}"#,
            StatusCode::NOT_FOUND,
            "your journal can't show this kind of source.",
            "the week of march 8 couldn't be read.",
        ),
        // 5. Non-briefing source kind -> CantShow (404)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m0"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": [
                    {"id":"m0","key":"k0","day":"20260308","text":"T","source":{"kind":"external","uri":"sol://ext"}}
                ]
            }"#,
            StatusCode::NOT_FOUND,
            "your journal can't show this kind of source.",
            "the week of march 8 couldn't be read.",
        ),
        // 6. 6 days in days array -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 7. 8 days in days array -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"},
                    {"day":"20260315","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 8. Unknown day state -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"unknown_state"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 9. Day date mismatch / non-consecutive / day outside week -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"},
                    {"day":"20260315","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 10. Shuffled days -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 11. Duplicate day in days array -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260308","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 12. Memory day outside week -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m0"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": [
                    {"id":"m0","key":"k0","day":"20260315","text":"T","source":{"kind":"briefing","uri":"sol://chronicle/20260315/talents/morning_briefing"}}
                ]
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 13. Memory day != day day -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m0"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": [
                    {"id":"m0","key":"k0","day":"20260309","text":"T","source":{"kind":"briefing","uri":"sol://chronicle/20260309/talents/morning_briefing"}}
                ]
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 14. Dangling memory ID -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m_dangling"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": []
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 15. Duplicate memory ID in memories -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m0"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": [
                    {"id":"m0","key":"k0","day":"20260308","text":"T1","source":{"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}},
                    {"id":"m0","key":"k1","day":"20260308","text":"T2","source":{"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}}
                ]
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
        // 16. Empty key field -> CouldntCheck (500)
        (
            r#"{
                "version": 1,
                "days": [
                    {"day":"20260308","state":"memory","memory_id":"m0"},
                    {"day":"20260309","state":"nothing_shared"},
                    {"day":"20260310","state":"nothing_shared"},
                    {"day":"20260311","state":"nothing_shared"},
                    {"day":"20260312","state":"nothing_shared"},
                    {"day":"20260313","state":"nothing_shared"},
                    {"day":"20260314","state":"nothing_shared"}
                ],
                "memories": [
                    {"id":"m0","key":"","day":"20260308","text":"T","source":{"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}}
                ]
            }"#,
            StatusCode::INTERNAL_SERVER_ERROR,
            "your journal couldn't check this source.",
            "the week of march 8 couldn't be read.",
        ),
    ];

    for (idx, (json_str, expected_status, expected_msg, expected_card_line)) in
        test_cases.into_iter().enumerate()
    {
        let temp = TempDir::new().unwrap();
        let weekly_dir = temp.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();
        fs::write(weekly_dir.join(format!("{sun}.json")), json_str).unwrap();

        let router = test_router(temp.path());

        // 1. week_shell
        let (status, _, _, body) = get(router.clone(), &format!("/app/home/week/{sun}")).await;
        assert_eq!(status, expected_status, "case {idx} week_shell status");
        assert!(
            String::from_utf8_lossy(&body).contains(expected_msg),
            "case {idx} week_shell body: {}",
            String::from_utf8_lossy(&body)
        );

        // 2. week_api
        let (status, _, _, body) = get(router.clone(), &format!("/app/home/api/week/{sun}")).await;
        assert_eq!(status, expected_status, "case {idx} week_api status");
        assert!(
            String::from_utf8_lossy(&body).contains(expected_msg),
            "case {idx} week_api body: {}",
            String::from_utf8_lossy(&body)
        );

        // 3. card
        let ctx = solstone_core_home::HomeContext::new(temp.path(), now);
        let card_val = solstone_core_home::weekly::card(&ctx);
        assert!(
            card_val["state"] != "week",
            "case {idx} card safely degraded to non-week state: {:?}",
            card_val
        );
        assert_eq!(
            card_val["line"], expected_card_line,
            "case {idx} card line: {:?}",
            card_val
        );
    }

    // 17. Self-symlink .md (no .json present) -> 500 / CouldntCheck & card line: "your week couldn't be checked."
    #[cfg(unix)]
    {
        let temp = TempDir::new().unwrap();
        let weekly_dir = temp.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();
        let symlink_path = weekly_dir.join(format!("{sun}.md"));
        std::os::unix::fs::symlink(format!("{sun}.md"), &symlink_path).unwrap();

        let router = test_router(temp.path());
        let (status, _, _, body) = get(router.clone(), &format!("/app/home/week/{sun}")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(
            String::from_utf8_lossy(&body).contains("your journal couldn't check this source.")
        );

        let (status, _, _, body) = get(router.clone(), &format!("/app/home/api/week/{sun}")).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert!(
            String::from_utf8_lossy(&body).contains("your journal couldn't check this source.")
        );

        let ctx = solstone_core_home::HomeContext::new(temp.path(), now);
        let card_val = solstone_core_home::weekly::card(&ctx);
        assert_eq!(card_val["state"], "unchecked");
        assert_eq!(card_val["line"], "your week couldn't be checked.");
    }

    // 18. Unreadable reflections/weekly directory -> card line: "your week couldn't be checked."
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let temp = TempDir::new().unwrap();
        let weekly_dir = temp.path().join("reflections/weekly");
        fs::create_dir_all(&weekly_dir).unwrap();
        fs::set_permissions(&weekly_dir, fs::Permissions::from_mode(0o000)).unwrap();

        let ctx = solstone_core_home::HomeContext::new(temp.path(), now);
        let card_val = solstone_core_home::weekly::card(&ctx);
        let _ = fs::set_permissions(&weekly_dir, fs::Permissions::from_mode(0o755));

        assert_eq!(card_val["state"], "unchecked");
        assert_eq!(card_val["line"], "your week couldn't be checked.");
    }
}

#[tokio::test]
async fn week_leave_out_and_undo_cycle_updates_disk_atomically() {
    let journal = seeded_root();
    let router = test_router(journal.path());

    // First fetch the model to get the memory key
    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    let key = model["rows"][0]["key"].as_str().expect("key").to_owned();

    // Leave out
    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(updated["rows"][0]["left_out"], true);
    assert!(updated["left_out_notice"].is_null());

    // Verify disk state
    let left_out_path = journal.path().join("health/week-left-out.json");
    assert!(left_out_path.exists());
    assert!(
        journal
            .path()
            .join("health/week-left-out.json.lock")
            .exists()
    );
    assert_eq!(updated["search_queued"], true);
    let left_out_disk: Value =
        serde_json::from_str(&fs::read_to_string(&left_out_path).unwrap()).unwrap();
    assert_eq!(left_out_disk["keys"][0], key);

    // Undo leave out
    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let reverted: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(reverted["rows"][0]["left_out"], false);
    assert!(reverted["left_out_notice"].is_null());
}

#[tokio::test]
async fn every_leave_out_call_queues_the_week_page_even_when_nothing_changes() {
    let journal = seeded_root();
    let router = test_router(journal.path());
    let (_, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    let model: Value = serde_json::from_slice(&body).unwrap();
    let key = model["rows"][0]["key"].as_str().unwrap().to_owned();
    let page = "reflections/weekly/20260809.md";
    let store = journal.path().join("health/week-left-out.json");
    let drained = || fs::remove_dir_all(journal.path().join("indexer/todo")).unwrap();

    let (status, _, _) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(queued_keys(journal.path()), [page]);
    let stored = fs::read(&store).unwrap();

    // The same leave-out again changes nothing and still queues the page, so
    // a retry after a lost queue puts search right.
    drained();
    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let repeated: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(repeated["search_queued"], true);
    assert_eq!(fs::read(&store).unwrap(), stored);
    assert_eq!(queued_keys(journal.path()), [page]);

    // A refused leave-out queues it too.
    drained();
    let (status, _, _) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": "not-on-this-page", "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(queued_keys(journal.path()), [page]);

    // Twin: the undo queues the page, and the store no longer names the key.
    drained();
    let (status, _, _) = post(
        router,
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(queued_keys(journal.path()), [page]);
    let after: Value = serde_json::from_slice(&fs::read(&store).unwrap()).unwrap();
    assert_eq!(after["keys"], json!([]));
}

#[tokio::test]
async fn country_changes_regroup_dates_but_saved_links_and_files_stay_exact() {
    let journal = TempDir::new().unwrap();
    let root = journal.path();
    let dir = root.join("reflections/weekly");
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(root.join("config")).unwrap();
    let days = [
        "20261227", "20261228", "20261229", "20261230", "20261231", "20270101", "20270102",
    ];
    let original = json!({
        "version":1, "week":{"start":days[0],"end":days[6]},
        "days":days.map(|d|json!({"day":d,"state":"nothing_shared"}))
    })
    .to_string();
    fs::write(dir.join("20261227.json"), &original).unwrap();
    fs::write(dir.join("20261227.md"), "saved").unwrap();
    let clock = solstone_core_home_web::Clock::fixed("2027-01-10T12:00:00Z".parse().unwrap());
    let router = solstone_core_home_web::routes(root.to_owned(), clock, |_| false);
    for (region, start, end, prev, next) in [
        ("ES", "20261228", "20270103", "20261221", "20270104"),
        ("EG", "20270102", "20270108", "20261226", "20270109"),
        ("US", "20261227", "20270102", "20261220", "20270103"),
    ] {
        fs::write(
            root.join("config/journal.json"),
            json!({"identity":{"region":region}}).to_string(),
        )
        .unwrap();
        for route in ["week/20261227", "weeks/20270102"] {
            assert_eq!(
                get(router.clone(), &format!("/app/home/{route}")).await.0,
                StatusCode::OK
            );
            let (status, _, _, body) = get(router.clone(), &format!("/app/home/api/{route}")).await;
            assert_eq!(status, StatusCode::OK);
            let model: Value = serde_json::from_slice(&body).unwrap();
            if route.starts_with("weeks/") {
                assert_eq!(model["day"], start);
                assert_eq!(model["cells"][6]["day"], end);
                assert_eq!(model["prev_href"], format!("/app/home/weeks/{prev}"));
                assert_eq!(model["next_href"], format!("/app/home/weeks/{next}"));
                // The saved page for the same seven days is this page.
                if start == "20261227" {
                    assert_eq!(model["links"], json!([]));
                } else {
                    assert_eq!(model["links"][0]["href"], "/app/home/week/20261227");
                }
            } else {
                assert_eq!(model["day"], days[0]);
                assert_eq!(model["cells"][6]["day"], days[6]);
                if start == "20261227" {
                    assert_eq!(model["links"], json!([]));
                    assert_eq!(model["prev_href"], format!("/app/home/weeks/{prev}"));
                    assert_eq!(model["next_href"], format!("/app/home/weeks/{next}"));
                } else {
                    assert_eq!(model["links"][0]["href"], "/app/home/weeks/20261230");
                }
            }
        }
    }
    let (_, _, _, body) = get(router.clone(), "/app/home/api/weeks/20270110").await;
    let model: Value = serde_json::from_slice(&body).unwrap();
    assert!(model["next_href"].is_null());
    assert_eq!(model["cells"].as_array().unwrap().len(), 1);
    assert_eq!(model["cells"][0]["state"], "uncovered");
    assert_eq!(model["cells"][0]["accessible_name"], "sunday 10");
    assert_eq!(
        get(router, "/app/home/api/weeks/20270117").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        fs::read_to_string(dir.join("20261227.json")).unwrap(),
        original
    );
    assert_eq!(
        fs::read_to_string(dir.join("20261227.md")).unwrap(),
        "saved"
    );
    assert_eq!(fs::read_dir(dir).unwrap().count(), 2);
    assert!(queued_keys(root).is_empty());
}

fn overlapping_week(root: &Path) -> Value {
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"identity":{"region":"EG"}}"#,
    )
    .unwrap();
    let older = root.join("reflections/weekly/20260809.json");
    let mut copy: Value = serde_json::from_slice(&fs::read(older).unwrap()).unwrap();
    copy["week"] = json!({"start":"20260810","end":"20260816"});
    let days = copy["days"].as_array_mut().unwrap();
    days.remove(0);
    days.push(json!({"day":"20260816","state":"nothing_shared"}));
    copy
}

#[tokio::test]
async fn unselected_memories_cannot_change_the_omission_store() {
    use solstone_core_home::weekly::{WeekJudgment, calendar_week};
    let journal = seeded_root();
    let root = journal.path();
    let path = root.join("reflections/weekly/20260809.json");
    let mut page: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let mut extra = page["memories"][0].clone();
    extra["id"] = json!("extra");
    extra["key"] = json!("unselected");
    extra["day"] = json!("20260801");
    page["memories"].as_array_mut().unwrap().push(extra);
    fs::write(path, page.to_string()).unwrap();
    let WeekJudgment::Page(selected) = calendar_week(root, jiff::civil::date(2026, 8, 9)) else {
        panic!("the selected days are valid");
    };
    assert!(!selected.memories.iter().any(|m| m.key == "unselected"));
    let router = test_router(root);
    let store = root.join("health/week-left-out.json");
    let before = fs::read(&store).ok();
    for route in ["week", "weeks"] {
        let (status, _, _) = post(
            router.clone(),
            &format!("/app/home/api/{route}/20260809/leave-out"),
            json!({"key":"unselected"}),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(fs::read(&store).ok(), before);
    }
}

#[tokio::test]
async fn hidden_selection_is_not_replaced_and_a_retry_repairs_search() {
    let journal = seeded_root();
    let root = journal.path();
    let mut copy = overlapping_week(root);
    copy["memories"][0]["key"] = json!("selected");
    copy["memories"][0]["text"] = json!("New selection");
    fs::write(
        root.join("reflections/weekly/20260810.json"),
        copy.to_string(),
    )
    .unwrap();
    let router = test_router(root);
    let todo = root.join("indexer/todo");
    fs::create_dir_all(todo.parent().unwrap()).unwrap();
    fs::write(&todo, "blocked").unwrap();
    for retry in [false, true] {
        if retry {
            fs::remove_file(&todo).unwrap();
        }
        let (status, _, body) = post(
            router.clone(),
            "/app/home/api/weeks/20260810/leave-out",
            json!({"key":"selected"}),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let saved: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(saved["search_queued"], retry);
        assert_eq!(saved["rows"].as_array().unwrap().len(), 1);
        assert_eq!(saved["rows"][0]["key"], "selected");
        assert_eq!(saved["rows"][0]["left_out"], true);
        assert!(saved["rows"][0]["text"].is_null());
    }
    assert_eq!(queued_keys(root), ["reflections/weekly/20260810.md"]);
}

/// The files search finds `word` in.
fn found_in(root: &Path, word: &str) -> Vec<String> {
    rusqlite::Connection::open(solstone_core_indexer_store::db::db_path(root))
        .unwrap()
        .prepare("SELECT path FROM chunks WHERE chunks MATCH ? ORDER BY path")
        .unwrap()
        .query_map([word], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

#[tokio::test]
async fn a_week_with_something_left_out_leaves_search_until_the_undo() {
    let journal = seeded_root();
    let root = journal.path();
    let page = "reflections/weekly/20260809.md";
    let other = "reflections/weekly/20260810.md";
    let memory = "20260810/default/090000_300/talents/audio.md";
    let copy = overlapping_week(root);
    fs::write(root.join(other).with_extension("json"), copy.to_string()).unwrap();
    for file in [
        page.to_owned(),
        other.to_owned(),
        format!("chronicle/{memory}"),
    ] {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "kestrelmemory came back on monday.\n").unwrap();
    }
    solstone_core_indexer_store::scan::scan_journal(root, true).unwrap();
    assert_eq!(found_in(root, "kestrelmemory"), [memory, page, other]);

    let router = test_router(root);
    let (_, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    let model: Value = serde_json::from_slice(&body).unwrap();
    let key = model["rows"][0]["key"].as_str().unwrap().to_owned();
    for (undo, left) in [(false, vec![memory]), (true, vec![memory, page, other])] {
        let (status, _, body) = post(
            router.clone(),
            "/app/home/api/weeks/20260810/leave-out",
            json!({ "key": key, "undo": undo }),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        let saved: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(saved["search_queued"], true);
        assert_eq!(saved["rows"][0]["left_out"], !undo);
        assert_eq!(queued_keys(root), [page, other]);
        let now = solstone_core_indexer_store::todo::DrainOptions {
            force: true,
            ..Default::default()
        };
        solstone_core_indexer_store::todo::drain(root, now).unwrap();
        assert_eq!(found_in(root, "kestrelmemory"), left, "undo {undo}");
    }
}

#[tokio::test]
async fn week_leave_out_disk_invariants() {
    let journal = seeded_root();
    let router = test_router(journal.path());

    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).unwrap();
    let key = model["rows"][0]["key"].as_str().unwrap();

    let week_path = journal.path().join("reflections/weekly/20260809.json");
    let week_bytes_before = fs::read(&week_path).expect("read week json before");

    fn list_files(root: &Path, current: &Path) -> Vec<std::path::PathBuf> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(current) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    files.extend(list_files(root, &p));
                } else {
                    files.push(p.strip_prefix(root).unwrap().to_path_buf());
                }
            }
        }
        files.sort();
        files
    }

    let files_before = list_files(journal.path(), journal.path());

    // Perform leave-out
    let (status, _, _) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let week_bytes_after = fs::read(&week_path).expect("read week json after");
    assert_eq!(
        week_bytes_before, week_bytes_after,
        "week json bytes unchanged"
    );

    let files_after = list_files(journal.path(), journal.path());
    let new_files: Vec<_> = files_after
        .into_iter()
        .filter(|p| !files_before.contains(p) && !p.starts_with("indexer"))
        .collect();

    let expected_new = vec![
        std::path::PathBuf::from("health/week-left-out.json"),
        std::path::PathBuf::from("health/week-left-out.json.lock"),
    ];
    assert_eq!(
        new_files, expected_new,
        "only health/week-left-out.json and lock created"
    );
    assert_eq!(
        queued_keys(journal.path()),
        ["reflections/weekly/20260809.md"]
    );

    let health_dir = journal.path().join("health");
    let lock_path = health_dir.join("week-left-out.json.lock");
    let data_path = health_dir.join("week-left-out.json");

    assert!(lock_path.exists(), "lock file exists");
    assert!(data_path.exists(), "data file exists");
    assert!(!health_dir.join("week-left-out.json.lock.lock").exists());

    // Perform undo
    let (status, _, _) = post(
        router,
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let week_bytes_after_undo = fs::read(&week_path).expect("read week json after undo");
    assert_eq!(
        week_bytes_before, week_bytes_after_undo,
        "week json bytes unchanged after undo"
    );
    assert!(lock_path.exists(), "lock file remains present after undo");
    assert!(data_path.exists(), "data file remains present after undo");
}

#[tokio::test]
async fn week_peek_moment_and_caption_resolution() {
    let temp = TempDir::new().unwrap();
    let weekly_dir = temp.path().join("reflections/weekly");
    fs::create_dir_all(&weekly_dir).unwrap();

    let json_str = r#"{
        "version": 1,
        "days": [
            {"day":"20260308","state":"memory","memory_id":"m_seg"},
            {"day":"20260309","state":"memory","memory_id":"m_act"},
            {"day":"20260310","state":"memory","memory_id":"m_fallback"},
            {"day":"20260311","state":"nothing_shared"},
            {"day":"20260312","state":"nothing_shared"},
            {"day":"20260313","state":"nothing_shared"},
            {"day":"20260314","state":"nothing_shared"}
        ],
        "memories": [
            {
                "id": "m_seg",
                "key": "k_seg",
                "day": "20260308",
                "text": "Segment text.",
                "source": {
                    "kind": "briefing",
                    "uri": "sol://chronicle/20260308/talents/morning_briefing",
                    "briefing_day": "20260308",
                    "refs": ["sol://facets/work/news/20260308", "sol://20260308/100000_300"]
                }
            },
            {
                "id": "m_act",
                "key": "k_act",
                "day": "20260309",
                "text": "Activity text.",
                "source": {
                    "kind": "briefing",
                    "uri": "sol://chronicle/20260309/talents/morning_briefing",
                    "briefing_day": "20260309",
                    "refs": ["sol://facets/work/activities/20260309#act1"]
                }
            },
            {
                "id": "m_fallback",
                "key": "k_fallback",
                "day": "20260310",
                "text": "Fallback text.",
                "source": {
                    "kind": "briefing",
                    "uri": "sol://chronicle/20260310/talents/morning_briefing",
                    "briefing_day": "20260310",
                    "refs": []
                }
            }
        ]
    }"#;
    fs::write(weekly_dir.join("20260308.json"), json_str).unwrap();

    let model = solstone_core_home::weekly::page_model(
        temp.path(),
        "20260308",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();
    let rows = model["rows"].as_array().unwrap();

    // 1. Segment reference selected as moment
    assert_eq!(rows[0]["peek_label"], "open that moment →");
    assert_eq!(
        rows[0]["peek_href"],
        "/source?ref=sol%3A%2F%2F20260308%2F100000_300"
    );
    assert_eq!(rows[0]["peek_caption"], "from the daily summary for sun 8");
    // No activity holds the moment, so "this isn't right" opens the day's
    // activities, where each one can be corrected.
    assert_eq!(rows[0]["menu_href"], "/app/activities/20260308");

    // 2. Activity reference selected as moment: it opens on the activity.
    assert_eq!(rows[1]["peek_label"], "open that moment →");
    assert_eq!(
        rows[1]["peek_href"],
        "/app/activities/20260309?facet=work#work/act1"
    );
    assert_eq!(rows[1]["peek_caption"], "from the daily summary for mon 9");
    // "this isn't right" opens the cited activity with its corrections open.
    assert_eq!(
        rows[1]["menu_href"],
        "/app/activities/20260309?facet=work&correct=1#work/act1"
    );

    // 3. Fallback when refs is empty -> the briefing itself. The card's heading
    // shows the day, so only the link's name repeats it.
    let words = |message| solstone_core_convey_http::window_catalog::text("en-US", message);
    assert_eq!(
        rows[2]["peek_label"],
        words("journal.window.home.week.peek.open.briefing")
    );
    assert_eq!(
        rows[2]["peek_href"],
        "/source?ref=sol%3A%2F%2Fchronicle%2F20260310%2Ftalents%2Fmorning_briefing"
    );
    assert_eq!(rows[2]["peek_caption"], Value::Null);
    assert_eq!(rows[2]["day_label"], "tue 10");
    assert!(rows[2]["peek_name"].as_str().unwrap().contains("tue 10"));
    assert_eq!(rows[2]["menu_href"], "/app/activities/20260310");
    // A link that says the day in its own words needs no other name.
    assert_eq!(rows[0]["peek_name"], Value::Null);
    assert_eq!(rows[1]["peek_name"], Value::Null);

    // A briefing of another day than the card's keeps saying which day it was.
    let other_day = json_str.replace(
        r#""briefing_day": "20260310""#,
        r#""briefing_day": "20260309""#,
    );
    fs::write(weekly_dir.join("20260308.json"), other_day).unwrap();
    let model = solstone_core_home::weekly::page_model(
        temp.path(),
        "20260308",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();
    let row = &model["rows"][2];
    assert_eq!(row["day_label"], "tue 10");
    assert!(row["peek_caption"].as_str().unwrap().contains("mon 9"));
    assert_eq!(row["peek_name"], Value::Null);
}

/// A week whose memories are a briefing bullet citing a moment inside an
/// activity, and one citing nothing, beside that day's activities.
#[tokio::test]
async fn a_week_memory_opens_the_activity_it_is_about() {
    let temp = TempDir::new().unwrap();
    let root = temp.path();
    for facet in ["work", "home"] {
        fs::create_dir_all(root.join(format!("facets/{facet}/activities"))).unwrap();
        fs::write(
            root.join(format!("facets/{facet}/facet.json")),
            format!(r#"{{"title":"{facet}"}}"#),
        )
        .unwrap();
    }
    let rows = |records: &[Value]| {
        records
            .iter()
            .map(|record| format!("{record}\n"))
            .collect::<String>()
    };
    fs::write(
        root.join("facets/work/activities/20260308.jsonl"),
        rows(&[
            json!({"id":"standup","activity":"meeting","title":"Standup","segments":["090000_300"],"stream":"default","story":{"body":"You went over the release checklist with Mina."}}),
            json!({"id":"demo","activity":"meeting","title":"Board demo rehearsal","segments":["140000_300"],"stream":"default","story":{"body":"Juliet ran the live demo and you gave the architecture overview."}}),
        ]),
    )
    .unwrap();
    // The demo's copy in another facet says the same thing; that is no doubt.
    fs::write(
        root.join("facets/home/activities/20260308.jsonl"),
        rows(&[json!({"id":"demo_copy","activity":"video","title":"Board demo rehearsal","segments":["140000_300"],"stream":"default","story":{"body":"Juliet ran the live demo."}})]),
    )
    .unwrap();
    fs::create_dir_all(root.join("reflections/weekly")).unwrap();
    let memory = |id: &str, day: &str, text: &str, refs: Value| json!({"id":id,"key":format!("k_{id}"),"day":day,"text":text,"source":{"kind":"briefing","uri":format!("sol://chronicle/{day}/talents/morning_briefing"),"briefing_day":day,"refs":refs}});
    let page = json!({
        "version": 1,
        "days": [
            {"day":"20260308","state":"memory","memory_id":"m_moment"},
            {"day":"20260309","state":"nothing_shared"},
            {"day":"20260310","state":"nothing_shared"},
            {"day":"20260311","state":"nothing_shared"},
            {"day":"20260312","state":"nothing_shared"},
            {"day":"20260313","state":"nothing_shared"},
            {"day":"20260314","state":"nothing_shared"}
        ],
        "memories": [memory("m_moment", "20260308", "You checked the release list.", json!(["sol://20260308/default/090000_300"]))],
    });
    fs::write(
        root.join("reflections/weekly/20260308.json"),
        page.to_string(),
    )
    .unwrap();
    let model = |root: &Path| {
        solstone_core_home::weekly::page_model(
            root,
            "20260308",
            2026,
            &solstone_core_convey_shell::source_link::reference_is_moment,
        )
        .unwrap()
    };
    let shown = model(root);
    assert_eq!(shown["rows"][0]["peek_label"], "open that moment →");
    assert_eq!(
        shown["rows"][0]["peek_href"],
        "/app/activities/20260308?facet=work#work/standup"
    );
    assert_eq!(
        shown["rows"][0]["menu_href"],
        "/app/activities/20260308?facet=work&correct=1#work/standup"
    );

    // A bullet that cites nothing is matched by the words it shares.
    let mut page = page;
    page["memories"] = json!([memory(
        "m_moment",
        "20260308",
        "You gave the architecture overview while Juliet ran the live demo.",
        json!([])
    )]);
    fs::write(
        root.join("reflections/weekly/20260308.json"),
        page.to_string(),
    )
    .unwrap();
    let shown = model(root);
    assert_eq!(
        shown["rows"][0]["peek_href"],
        "/source?ref=sol%3A%2F%2Fchronicle%2F20260308%2Ftalents%2Fmorning_briefing"
    );
    assert_eq!(
        shown["rows"][0]["menu_href"],
        "/app/activities/20260308?facet=work&correct=1#work/demo"
    );

    // Words two different activities share as much leave the choice to the
    // owner, on the day's activities.
    page["memories"] = json!([memory(
        "m_moment",
        "20260308",
        "Juliet and Mina met.",
        json!([])
    )]);
    fs::write(
        root.join("reflections/weekly/20260308.json"),
        page.to_string(),
    )
    .unwrap();
    assert_eq!(
        model(root)["rows"][0]["menu_href"],
        "/app/activities/20260308"
    );
}

#[tokio::test]
async fn week_concurrent_leave_out_requests_persist_all_keys() {
    let journal = TempDir::new().expect("temp journal");
    let weekly_dir = journal.path().join("reflections/weekly");
    fs::create_dir_all(&weekly_dir).expect("weekly dir");
    fs::write(
        weekly_dir.join("20260809.json"),
        r#"{
            "version": 1,
            "days": [
                {"day": "20260809", "state": "nothing_shared"},
                {"day": "20260810", "state": "memory", "memory_id": "m1"},
                {"day": "20260811", "state": "memory", "memory_id": "m2"},
                {"day": "20260812", "state": "memory", "memory_id": "m3"},
                {"day": "20260813", "state": "nothing_shared"},
                {"day": "20260814", "state": "nothing_shared"},
                {"day": "20260815", "state": "nothing_shared"}
            ],
            "memories": [
                {
                    "id": "m1",
                    "key": "k1_concurrent",
                    "day": "20260810",
                    "text": "Meeting with team.",
                    "source": {
                        "kind": "briefing",
                        "uri": "sol://chronicle/20260810/talents/morning_briefing",
                        "briefing_day": "20260810",
                        "refs": ["sol://20260810/100000_300"]
                    }
                },
                {
                    "id": "m2",
                    "key": "k2_concurrent",
                    "day": "20260811",
                    "text": "Code review.",
                    "source": {
                        "kind": "briefing",
                        "uri": "sol://chronicle/20260811/talents/morning_briefing",
                        "briefing_day": "20260811",
                        "refs": ["sol://20260811/100000_300"]
                    }
                },
                {
                    "id": "m3",
                    "key": "k3_concurrent",
                    "day": "20260812",
                    "text": "Design doc.",
                    "source": {
                        "kind": "briefing",
                        "uri": "sol://chronicle/20260812/talents/morning_briefing",
                        "briefing_day": "20260812",
                        "refs": ["sol://20260812/100000_300"]
                    }
                }
            ],
            "source": {
                "kind": "briefing",
                "uri": "sol://chronicle/20260809/talents/morning_briefing",
                "briefing_day": "20260809",
                "refs": []
            }
        }"#,
    )
    .expect("write week json");

    let router = test_router(journal.path());
    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    let rows = model["rows"].as_array().unwrap();
    let k1 = rows[0]["key"].as_str().unwrap();
    let k2 = rows[1]["key"].as_str().unwrap();
    let k3 = rows[2]["key"].as_str().unwrap();

    let mut handles = Vec::new();
    for key in [k1, k2, k3] {
        let r = router.clone();
        let key = key.to_string();
        handles.push(tokio::spawn(async move {
            post(
                r,
                "/app/home/api/week/20260809/leave-out",
                json!({ "key": key, "undo": false }),
            )
            .await
        }));
    }

    for h in handles {
        let (status, _, _) = h.await.unwrap();
        assert_eq!(status, StatusCode::OK);
    }

    let left_out_path = journal.path().join("health/week-left-out.json");
    let left_out_disk: Value =
        serde_json::from_str(&fs::read_to_string(&left_out_path).unwrap()).unwrap();
    let keys = left_out_disk["keys"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect::<Vec<_>>();
    assert!(keys.contains(&k1.to_string()));
    assert!(keys.contains(&k2.to_string()));
    assert!(keys.contains(&k3.to_string()));
}

#[tokio::test]
#[cfg(unix)]
async fn week_leave_out_fails_safely_when_left_out_file_is_unreadable() {
    use std::os::unix::fs::PermissionsExt;

    let journal = seeded_root();
    let router = test_router(journal.path());

    // Fetch model to get valid memory key
    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    let key = model["rows"][0]["key"].as_str().expect("key").to_owned();

    let health_dir = journal.path().join("health");
    fs::create_dir_all(&health_dir).expect("health dir");
    let left_out_path = health_dir.join("week-left-out.json");
    fs::write(&left_out_path, b"{}").expect("write");
    fs::set_permissions(&left_out_path, fs::Permissions::from_mode(0o000)).expect("mode 000");

    let (status, _, body) = post(
        router,
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;

    // Reset permissions so TempDir cleanup succeeds
    let _ = fs::set_permissions(&left_out_path, fs::Permissions::from_mode(0o644));

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    let json: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(json["error"], "couldn't leave this out. nothing changed.");

    let lock_path = health_dir.join("week-left-out.json.lock");
    assert!(lock_path.exists(), "lock file exists");
    let record_bytes = fs::read_to_string(&left_out_path).unwrap();
    assert_eq!(record_bytes, "{}", "record bytes still empty object");
}

#[tokio::test]
async fn week_leave_out_keeps_what_a_later_version_wrote_in_the_store() {
    let journal = seeded_root();
    let router = test_router(journal.path());
    let (status, _, _, body) = get(router.clone(), "/app/home/api/week/20260809").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    let key = model["rows"][0]["key"].as_str().expect("key").to_owned();

    let health_dir = journal.path().join("health");
    fs::create_dir_all(&health_dir).expect("health dir");
    let left_out_path = health_dir.join("week-left-out.json");
    fs::write(
        &left_out_path,
        br#"{"keys":["an-earlier-key",{"week":"20260802"}],"more":1}"#,
    )
    .expect("write");

    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(model["rows"][0]["left_out"], true);
    let stored = || -> Value {
        serde_json::from_slice(&fs::read(&left_out_path).expect("read")).expect("json")
    };
    let mut keys = vec![json!("an-earlier-key"), json!(key)];
    keys.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
    keys.push(json!({"week": "20260802"}));
    assert_eq!(stored(), json!({"keys": keys, "more": 1}));

    let (status, _, _) = post(
        router,
        "/app/home/api/week/20260809/leave-out",
        json!({ "key": key, "undo": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        stored(),
        json!({"keys": ["an-earlier-key", {"week": "20260802"}], "more": 1})
    );
}

#[tokio::test]
async fn week_api_uses_owner_local_year_for_title() {
    let journal = TempDir::new().expect("temp journal");
    let config_dir = journal.path().join("config");
    fs::create_dir_all(&config_dir).expect("config dir");
    fs::write(
        config_dir.join("journal.json"),
        r#"{"identity":{"timezone":"America/Los_Angeles"}}"#,
    )
    .expect("write config");

    let weekly_dir = journal.path().join("reflections/weekly");
    fs::create_dir_all(&weekly_dir).expect("weekly dir");
    fs::write(
        weekly_dir.join("20251228.json"),
        r#"{
            "version": 1,
            "days": [
                {"day": "20251228", "state": "nothing_shared"},
                {"day": "20251229", "state": "nothing_shared"},
                {"day": "20251230", "state": "nothing_shared"},
                {"day": "20251231", "state": "nothing_shared"},
                {"day": "20260101", "state": "nothing_shared"},
                {"day": "20260102", "state": "nothing_shared"},
                {"day": "20260103", "state": "nothing_shared"}
            ],
            "memories": [],
            "source": {
                "kind": "briefing",
                "uri": "chronicle/20251228/briefing.json",
                "briefing_day": "20251228",
                "refs": []
            },
            "intro": "no recorded activity this week"
        }"#,
    )
    .expect("write week json");

    let clock = solstone_core_home_web::Clock::fixed(
        jiff::tz::Offset::UTC
            .to_timestamp(jiff::civil::date(2026, 1, 1).at(7, 30, 0, 0))
            .unwrap(),
    );
    let router = solstone_core_home_web::routes(
        journal.path().to_path_buf(),
        clock,
        solstone_core_convey_shell::source_link::reference_is_moment,
    );

    let (status, _, _, body) = get(router, "/app/home/api/week/20251228").await;
    assert_eq!(status, StatusCode::OK);
    let model: Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(model["title"], "week of december 28");
}

fn said_week_json() -> String {
    r#"{
        "version": 1,
        "days": [
            {"day":"20260308","state":"memory","memory_id":"m0"},
            {"day":"20260309","state":"nothing_shared"},
            {"day":"20260310","state":"nothing_shared"},
            {"day":"20260311","state":"nothing_shared"},
            {"day":"20260312","state":"nothing_shared"},
            {"day":"20260313","state":"nothing_shared"},
            {"day":"20260314","state":"nothing_shared"}
        ],
        "memories": [{
            "id": "m0",
            "key": "memory-key",
            "day": "20260308",
            "text": "A memory.",
            "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
        }],
        "said": [{
            "id": "s-20260309-0",
            "key": "said-key",
            "day": "20260309",
            "quote": "I'll get you the deck",
            "source": {"kind":"activity","uri":"sol://facets/work/activities/20260309#meeting_1"}
        }]
    }"#
    .to_owned()
}

/// A saved quote shows only while the activity it cites still holds the owner
/// saying it: an admitted owner, that activity's recording, and the line
/// confirmed as the owner's. Records carry no title, so they add no week rows.
fn write_owner_said_evidence(root: &Path, quotes: &[(&str, &str)]) {
    let owner = root.join("entities/owner/entity.json");
    fs::create_dir_all(owner.parent().unwrap()).unwrap();
    fs::write(
        &owner,
        r#"{"id":"owner","type":"Person","name":"Ari","is_principal":true}"#,
    )
    .unwrap();
    for (day, quote) in quotes {
        let segment = root.join(format!("chronicle/{day}/mic/090000_300"));
        fs::create_dir_all(segment.join("talents")).unwrap();
        fs::write(
            segment.join("audio.jsonl"),
            json!({"start":"00:00:01","sentence_id":1,"speaker":1,"text":quote}).to_string(),
        )
        .unwrap();
        fs::write(
            segment.join("talents/speaker_labels.json"),
            r#"{"labels":[{"sentence_id":1,"speaker":"owner","method":"user_confirmed"}]}"#,
        )
        .unwrap();
        let activities = root.join(format!("facets/work/activities/{day}.jsonl"));
        fs::create_dir_all(activities.parent().unwrap()).unwrap();
        fs::write(
            activities,
            json!({"id":"meeting_1","stream":"mic","segments":["090000_300"]}).to_string(),
        )
        .unwrap();
    }
}

#[tokio::test]
async fn week_leave_out_accepts_a_said_key_and_refuses_the_others() {
    let journal = TempDir::new().unwrap();
    let weekly = journal.path().join("reflections/weekly");
    fs::create_dir_all(&weekly).unwrap();
    fs::write(weekly.join("20260308.json"), said_week_json()).unwrap();
    write_owner_said_evidence(journal.path(), &[("20260309", "I'll get you the deck")]);
    let router = test_router(journal.path());

    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260308/leave-out",
        json!({ "key": "neither", "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let refused: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        refused["error"],
        "couldn't leave this out. nothing changed."
    );

    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260308/leave-out",
        json!({ "key": "said-key", "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let updated: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(updated["said"]["days"][0]["rows"][0]["left_out"], true);
    assert_eq!(updated["said"]["days"][0]["rows"][0]["key"], "said-key");

    fs::write(
        weekly.join("20260308.json"),
        r#"{
            "version": 1,
            "days": [
                {"day":"20260308","state":"memory","memory_id":"m0"},
                {"day":"20260309","state":"nothing_shared"},
                {"day":"20260310","state":"nothing_shared"},
                {"day":"20260311","state":"nothing_shared"},
                {"day":"20260312","state":"nothing_shared"},
                {"day":"20260313","state":"nothing_shared"},
                {"day":"20260314","state":"nothing_shared"}
            ],
            "memories": [{
                "id": "m0",
                "key": "memory-key",
                "day": "20260308",
                "text": "A memory.",
                "source": {"kind":"briefing","uri":"sol://chronicle/20260308/talents/morning_briefing"}
            }],
            "said": null
        }"#,
    )
    .unwrap();
    let (status, _, body) = post(
        router.clone(),
        "/app/home/api/week/20260308/leave-out",
        json!({ "key": "said-key", "undo": false }),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let unreadable: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(
        unreadable["error"],
        "couldn't leave this out. nothing changed."
    );

    let config = journal.path().join("health");
    fs::create_dir_all(&config).unwrap();
    fs::write(config.join("week-left-out.json"), r#"{"keys":["ghost"]}"#).unwrap();
    let (status, _, _) = post(
        router,
        "/app/home/api/week/20260308/leave-out",
        json!({ "key": "ghost", "undo": true }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let stored: Value =
        serde_json::from_str(&fs::read_to_string(config.join("week-left-out.json")).unwrap())
            .unwrap();
    assert!(
        stored["keys"]
            .as_array()
            .unwrap()
            .iter()
            .all(|key| key != "ghost")
    );
}

#[test]
fn week_dom_contract() {
    match Command::new("node").arg("--version").output() {
        Err(error) if error.kind() == ErrorKind::NotFound => {
            panic!("week DOM harness requires node")
        }
        Err(error) => panic!("node availability probe failed: {error}"),
        Ok(output) if !output.status.success() => panic!(
            "node availability probe failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ),
        Ok(_) => {}
    }

    let temp = TempDir::new().unwrap();
    let root = temp.path();

    let fixture_json =
        include_str!("../../../../tests/fixtures/journal/reflections/weekly/20260308.json");
    // Weeks start on Monday here, so the saved Sunday pages link to the calendar.
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"identity":{"region":"ES"}}"#,
    )
    .unwrap();
    let weekly_dir = root.join("reflections/weekly");
    fs::create_dir_all(&weekly_dir).unwrap();

    let week_0301 = r#"{
        "version": 1,
        "days": [
            {"day": "20260301", "state": "nothing_shared"},
            {"day": "20260302", "state": "nothing_shared"},
            {"day": "20260303", "state": "nothing_shared"},
            {"day": "20260304", "state": "nothing_shared"},
            {"day": "20260305", "state": "nothing_shared"},
            {"day": "20260306", "state": "nothing_shared"},
            {"day": "20260307", "state": "nothing_shared"}
        ],
        "memories": []
    }"#;
    let week_0315 = r#"{
        "version": 1,
        "days": [
            {"day": "20260315", "state": "nothing_shared"},
            {"day": "20260316", "state": "nothing_shared"},
            {"day": "20260317", "state": "nothing_shared"},
            {"day": "20260318", "state": "nothing_shared"},
            {"day": "20260319", "state": "nothing_shared"},
            {"day": "20260320", "state": "nothing_shared"},
            {"day": "20260321", "state": "nothing_shared"}
        ],
        "memories": []
    }"#;
    let week_all_states = r#"{
        "version": 1,
        "days": [
            {"day": "20260322", "state": "memory", "memory_id": "m_active"},
            {"day": "20260323", "state": "memory", "memory_id": "m_left_out"},
            {"day": "20260324", "state": "nothing_shared"},
            {"day": "20260325", "state": "unreadable"},
            {"day": "20260326", "state": "not_ready"},
            {"day": "20260327", "state": "nothing_shared"},
            {"day": "20260328", "state": "nothing_shared"}
        ],
        "memories": [
            {
                "id": "m_active",
                "key": "k_active",
                "day": "20260322",
                "text": "Active memory text with [sol://20260322/100000_300](sol://20260322/100000_300)",
                "source": {
                    "kind": "briefing",
                    "uri": "sol://chronicle/20260322/talents/morning_briefing",
                    "briefing_day": "20260322",
                    "refs": ["sol://20260322/100000_300"]
                }
            },
            {
                "id": "m_left_out",
                "key": "k_left_out",
                "day": "20260323",
                "text": "Left out memory text",
                "source": {
                    "kind": "briefing",
                    "uri": "sol://chronicle/20260323/talents/morning_briefing",
                    "briefing_day": "20260323",
                    "refs": ["sol://20260323/100000_300"]
                }
            }
        ]
    }"#;
    let week_said = r#"{
        "version": 1,
        "days": [
            {"day": "20260329", "state": "memory", "memory_id": "m_said"},
            {"day": "20260330", "state": "nothing_shared"},
            {"day": "20260331", "state": "nothing_shared"},
            {"day": "20260401", "state": "nothing_shared"},
            {"day": "20260402", "state": "nothing_shared"},
            {"day": "20260403", "state": "nothing_shared"},
            {"day": "20260404", "state": "nothing_shared"}
        ],
        "memories": [{
            "id": "m_said",
            "key": "k_said_memory",
            "day": "20260329",
            "text": "A memory beside the quotes.",
            "source": {
                "kind": "briefing",
                "uri": "sol://chronicle/20260329/talents/morning_briefing",
                "briefing_day": "20260329",
                "refs": []
            }
        }],
        "said": [
            {
                "id": "s-20260330-0",
                "key": "said-mon",
                "day": "20260330",
                "quote": "I'll get you the deck",
                "source": {"kind": "activity", "uri": "sol://facets/work/activities/20260330#meeting_1"}
            },
            {
                "id": "s-20260331-0",
                "key": "said-tue",
                "day": "20260331",
                "quote": "let's go with blue then",
                "source": {"kind": "activity", "uri": "sol://facets/work/activities/20260331#meeting_1"}
            }
        ]
    }"#;
    fs::write(weekly_dir.join("20260301.json"), week_0301).unwrap();
    fs::write(weekly_dir.join("20260308.json"), fixture_json).unwrap();
    fs::write(weekly_dir.join("20260315.json"), week_0315).unwrap();
    fs::write(weekly_dir.join("20260322.json"), week_all_states).unwrap();
    fs::write(weekly_dir.join("20260329.json"), week_said).unwrap();
    write_owner_said_evidence(
        root,
        &[
            ("20260330", "I'll get you the deck"),
            ("20260331", "let's go with blue then"),
        ],
    );

    let model_primary = solstone_core_home::weekly::page_model(
        root,
        "20260308",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();

    let mut left_out_keys = std::collections::BTreeSet::new();
    left_out_keys.insert("b359922341f75193".to_string());
    left_out_keys.insert("k_left_out".to_string());
    left_out_keys.insert("said-tue".to_string());
    fs::create_dir_all(root.join("health")).unwrap();
    fs::write(
        root.join("health/week-left-out.json"),
        String::from_utf8(
            solstone_core_format::content::week_left_out::left_out_bytes(&left_out_keys),
        )
        .unwrap(),
    )
    .unwrap();
    let model_left_out = solstone_core_home::weekly::page_model(
        root,
        "20260308",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();
    let model_all_states = solstone_core_home::weekly::page_model(
        root,
        "20260322",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();
    let model_said = solstone_core_home::weekly::page_model(
        root,
        "20260329",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .unwrap();

    // Historical week 20190414 with factual activities and no weekly reflection JSON.
    fs::create_dir_all(root.join("facets/work/activities")).unwrap();
    fs::write(
        root.join("facets/work/facet.json"),
        r#"{"name":"work","title":"Work"}"#,
    )
    .unwrap();
    fs::write(
        root.join("facets/work/activities/20190416.jsonl"),
        r#"{"id":"act_hist_1","start":"2019-04-16T10:00:00Z","end":"2019-04-16T10:30:00Z","title":"Reviewed bridge drawings","description":"Reviewed bridge drawings with Elena.","facet":"work","stream":"import.email","segments":["100000_0"]}"#,
    )
    .unwrap();
    let seg_dir = root.join("chronicle/20190416/import.email/100000_0");
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("transcript.md"), "Bridge drawings attached.").unwrap();

    let model_factual = solstone_core_home::weekly::page_model(
        root,
        "20190414",
        2026,
        &solstone_core_convey_shell::source_link::reference_is_moment,
    )
    .expect("populated historical week builds factual fallback model");
    assert!(
        matches!(
            solstone_core_home::weekly::page_model(
                root,
                "20190421",
                2026,
                &solstone_core_convey_shell::source_link::reference_is_moment,
            ),
            Err(solstone_core_home::weekly::WeekJudgment::Absent)
        ),
        "empty historical week returns Absent so routes stay 404"
    );

    // Tombstoned week and path-traversal segments must also return Absent (404).
    fs::create_dir_all(root.join("chronicle/20190501/import.email/100000_0")).unwrap();
    fs::write(
        root.join("chronicle/20190501/import.email/100000_0/tombstone.json"),
        r#"{"deleted_at":1700000000000,"manifest":["transcript.md"]}"#,
    )
    .unwrap();
    fs::write(
        root.join("facets/work/activities/20190501.jsonl"),
        r#"{"id":"act_del","title":"Deleted","facet":"work","stream":"import.email","segments":["100000_0"]}
{"id":"act_trav","title":"Traversal","facet":"work","stream":"../../outside","segments":["../escape"]}"#,
    )
    .unwrap();
    assert!(
        !solstone_core_home::weekly::has_factual_week_data(root, "20190428"),
        "tombstoned and traversal-segment activities must not count as live factual week data"
    );
    assert!(
        matches!(
            solstone_core_home::weekly::page_model(
                root,
                "20190428",
                2026,
                &solstone_core_convey_shell::source_link::reference_is_moment,
            ),
            Err(solstone_core_home::weekly::WeekJudgment::Absent)
        ),
        "tombstoned historical week returns Absent (404)"
    );

    let models = json!({
        "primary": model_primary,
        "left_out": model_left_out,
        "all_states": model_all_states,
        "said": model_said,
        "factual": model_factual,
    });

    let models_path = root.join("models.json");
    fs::write(&models_path, serde_json::to_string(&models).unwrap()).unwrap();

    let output = Command::new("node")
        .arg(format!("{}/tests/week_dom.js", env!("CARGO_MANIFEST_DIR")))
        .arg(env!("CARGO_MANIFEST_DIR"))
        .arg(&models_path)
        .output()
        .expect("week DOM harness starts");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "week DOM harness failed:\nstdout:\n{}\nstderr:\n{}",
        stdout,
        String::from_utf8_lossy(&output.stderr),
    );
    assert!(
        stdout.starts_with("DOM CASES: ") && stdout.contains(" passed"),
        "week DOM harness did not report its internal case count:\n{stdout}"
    );
    println!("{}", stdout.trim());
}
