// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::{fs, io};

use axum::{
    Json,
    extract::{Path as AxumPath, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use solstone_core_convey_http::window_catalog::text;
use solstone_core_journal_io::{MalformedPolicy, ReadError, read_jsonl_with_report};

use crate::http::json_response;

pub async fn journal(
    locale: &str,
    journal_root: PathBuf,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    read_logs(
        locale,
        &journal_root.join("config/actions"),
        query.get("cursor").map(String::as_str),
    )
}

pub async fn facet(
    locale: &str,
    journal_root: PathBuf,
    AxumPath(facet_name): AxumPath<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    read_logs(
        locale,
        &journal_root.join("facets").join(facet_name).join("logs"),
        query.get("cursor").map(String::as_str),
    )
}

/// The newest day before `cursor` that has anything in it. Passing the returned
/// `next_cursor` back gives the one before that, so it is null once nothing
/// older is left to show.
fn read_logs(locale: &str, directory: &Path, cursor: Option<&str>) -> Response {
    let files = match log_files(directory, cursor) {
        Ok(files) => files,
        Err(error) => return unreadable(locale, detail(directory, &error), None),
    };
    let mut days = files.iter().filter_map(|(day, path)| {
        let rows = read_rows(path);
        (!rows.as_ref().is_ok_and(Vec::is_empty)).then_some((day, rows))
    });
    let Some((day, rows)) = days.next() else {
        return json_response(json!({"day": null, "entries": [], "next_cursor": null}));
    };
    let next_cursor = days.next().map(|_| day.as_str());
    match rows {
        Ok(rows) => json_response(json!({"day": day, "entries": rows, "next_cursor": next_cursor})),
        Err(detail) => unreadable(locale, detail, Some((day, next_cursor))),
    }
}

/// The day files before `cursor`, newest first. Only a missing folder has none.
fn log_files(directory: &Path, cursor: Option<&str>) -> io::Result<Vec<(String, PathBuf)>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if valid_log_name(&name) && cursor.is_none_or(|cursor| &name[..8] < cursor) {
            files.push((name[..8].to_owned(), entry.path()));
        }
    }
    files.sort_by(|left, right| right.0.cmp(&left.0));
    Ok(files)
}

/// A day's good rows, newest first. A day whose rows are all damaged fails with
/// the first one's error, so it is never taken for a day with nothing in it.
fn read_rows(path: &Path) -> Result<Vec<Value>, String> {
    let read = |on_error| {
        read_jsonl_with_report::<Value>(path, Vec::new(), on_error).map_err(|error| match error {
            ReadError::Io { source, .. } => detail(path, &source),
            ReadError::Malformed(error) => detail(
                path,
                &format!("row {}: {}", error.line.unwrap_or_default(), error.source),
            ),
        })
    };
    let report = read(MalformedPolicy::Skip)?;
    if report.records.is_empty() && report.malformed_line_count > 0 {
        read(MalformedPolicy::Raise)?;
    }
    Ok(report
        .records
        .into_iter()
        .rev()
        .map(|record| record.value)
        .collect())
}

/// What went wrong, by the file's own name. The path around it can name the
/// owner and the facet, and this goes into a report when they ask for help.
fn detail(path: &Path, error: &dyn std::fmt::Display) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    format!("{name}: {error}")
}

/// An unreadable day still says which day it is and how to reach the one before.
fn unreadable(locale: &str, detail: String, day: Option<(&str, Option<&str>)>) -> Response {
    let mut body = json!({
        "error": text(locale, "journal.window.settings.logs.response.unreadable"),
        "reason_code": "activity_log_unreadable",
        "detail": detail,
    });
    if let Some((day, next_cursor)) = day {
        body["day"] = json!(day);
        body["next_cursor"] = json!(next_cursor);
    }
    (StatusCode::INTERNAL_SERVER_ERROR, Json(body)).into_response()
}

fn valid_log_name(name: &str) -> bool {
    name.len() == 14
        && name.ends_with(".jsonl")
        && name[..8].bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use axum::http::StatusCode;
    use axum::{body::to_bytes, http::Request};
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use crate::test_support::{populated_root, shell_router};

    /// Both routes, each with the folder it reads in the populated journal.
    const ROUTES: [(&str, &str); 2] = [
        ("/app/settings/api/logs", "config/actions"),
        (
            "/app/settings/api/facet/work-life/logs",
            "facets/work-life/logs",
        ),
    ];

    async fn get(root: &Path, path: &str) -> (StatusCode, Value) {
        request(root, Request::get(path), None).await
    }

    async fn request(
        root: &Path,
        builder: axum::http::request::Builder,
        data: Option<Value>,
    ) -> (StatusCode, Value) {
        let response = shell_router(root)
            .oneshot(
                builder
                    .header("content-type", "application/json")
                    .body(data.map_or_else(axum::body::Body::empty, |data| {
                        axum::body::Body::from(data.to_string())
                    }))
                    .unwrap(),
            )
            .await
            .expect("response");
        let status = response.status();
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body");
        (status, serde_json::from_slice(&body).expect("JSON"))
    }

    #[tokio::test]
    async fn saved_settings_report_the_failed_history_write_without_exposing_values() {
        let root = crate::test_support::established_root();
        let root = root.path();
        let logs = root.join("config/actions");
        fs::write(&logs, "blocked").unwrap();
        let path = "/app/settings/api/config";
        let bio = json!({"section":"identity","data":{"bio":"private words"}});
        let token = json!({"section":"env","data":{"PLAUD_ACCESS_TOKEN":"private key"}});
        for (method, edit, field) in [
            (Request::put(path), bio.clone(), "bio"),
            (Request::post(path), token, "PLAUD_ACCESS_TOKEN"),
        ] {
            let (status, body) = request(root, method, Some(edit)).await;
            assert_eq!(status, 500);
            assert_eq!(body["reason_code"], "settings_operation_failed");
            assert_eq!(body["saved_fields"], json!([field]));
            assert_eq!(body["history_unconfirmed"], json!([field]));
            assert!(!body["detail"].as_str().unwrap().is_empty());
            assert!(!body.to_string().contains("private"));
            assert!(
                !body["detail"]
                    .as_str()
                    .unwrap()
                    .contains(&*root.to_string_lossy())
            );
        }
        let (_, read) = get(root, path).await;
        assert_eq!(read["identity"]["bio"], "private words");
        assert_eq!(read["env"]["PLAUD_ACCESS_TOKEN"], true);
        fs::remove_file(&logs).unwrap();
        assert_eq!(request(root, Request::put(path), Some(bio)).await.0, 200);
        assert!(
            get(root, ROUTES[0].0).await.1["entries"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn facet_history_stops_before_mute_or_fails_after_it() {
        let root = populated_root();
        let root = root.path();
        let path = "/app/settings/api/facet/work-life";
        let logs = root.join(ROUTES[1].1);
        fs::rename(&logs, root.join("previous")).unwrap();
        fs::write(&logs, "blocked").unwrap();
        let edit = json!({"description":"new words","icon":"","emoji":"🌱","muted":true});
        let put = async |edit| request(root, Request::put(path), Some(edit)).await;
        let (status, body) = put(edit.clone()).await;
        assert_eq!(status, 500);
        assert_eq!(body["mute"], "not_attempted");
        assert_eq!(body["history_unconfirmed"], body["saved_fields"]);
        let saved = body["saved_fields"].as_array().unwrap();
        assert_eq!(saved.len(), 3);
        for field in ["icon", "emoji", "description"] {
            assert!(saved.contains(&json!(field)));
        }
        let read = get(root, path).await.1;
        assert_eq!(read["config"]["description"], "new words");
        assert_eq!(read["config"]["muted"], false);
        assert!(read["config"].get("icon").is_none());
        // The same empty icon no longer counts as a change. Only mute is left.
        let (status, body) = put(edit.clone()).await;
        assert_eq!(status, 500);
        assert_eq!(body["saved_fields"], json!(["muted"]));
        assert_eq!(body["history_unconfirmed"], json!(["muted"]));
        assert_eq!(get(root, path).await.1["config"]["muted"], true);
        fs::remove_file(&logs).unwrap();
        assert_eq!(put(edit).await.0, 200);
        assert!(actions(&get(root, ROUTES[1].0).await.1).is_empty());
        assert_eq!(put(json!({"emoji":"🌳"})).await.0, 200);
        assert_eq!(actions(&get(root, ROUTES[1].0).await.1), ["facet_update"]);
    }

    #[tokio::test]
    async fn last_facet_refusal_keeps_the_first_edit_and_its_history() {
        let root = populated_root();
        let root = root.path();
        let route = "/app/settings/api/facet/work-life";
        fs::remove_dir_all(root.join("facets/zeta-project")).unwrap();
        let edit = json!({"title":"changed","muted":true});
        let (status, body) = request(root, Request::put(route), Some(edit)).await;
        assert_eq!(status, 409);
        assert_eq!(body["reason_code"], "last_enabled_facet");
        assert_eq!(body["saved_fields"], json!(["title"]));
        assert_eq!(body["mute"], "refused");
        assert!(body.get("history_unconfirmed").is_none());
        let read = get(root, route).await.1;
        assert_eq!(read["config"]["title"], "changed");
        assert_eq!(read["config"]["muted"], false);
        assert_eq!(actions(&get(root, ROUTES[1].0).await.1), ["facet_update"]);
    }

    /// Every answer from the first page on, each asked for with the cursor the
    /// one before gave.
    async fn load_all(root: &Path, route: &str) -> Vec<(StatusCode, Value)> {
        let mut answers = vec![get(root, route).await];
        while let Some(cursor) = answers.last().unwrap().1["next_cursor"].as_str() {
            assert!(answers.len() < 10, "{route} never reached its oldest day");
            let next = format!("{route}?cursor={cursor}");
            answers.push(get(root, &next).await);
        }
        answers
    }

    fn days(answers: &[(StatusCode, Value)]) -> Vec<&str> {
        answers
            .iter()
            .map(|(_, body)| body["day"].as_str().unwrap_or("none"))
            .collect()
    }

    fn actions(body: &Value) -> Vec<&str> {
        body["entries"]
            .as_array()
            .expect("entries")
            .iter()
            .filter_map(|row| row["action"].as_str())
            .collect()
    }

    fn day_file(root: &Path, folder: &str, day: &str) -> PathBuf {
        root.join(folder).join(format!("{day}.jsonl"))
    }

    #[tokio::test]
    async fn ac9_journal_and_facet_log_paging_match_measured_table() {
        let root = populated_root();
        for (path, day, expected, next) in [
            (
                "/app/settings/api/logs",
                Some("20260813"),
                vec!["identity_update"],
                Some("20260813"),
            ),
            (
                "/app/settings/api/logs?cursor=20260899",
                Some("20260813"),
                vec!["identity_update"],
                Some("20260813"),
            ),
            (
                "/app/settings/api/logs?cursor=20260812",
                Some("20260811"),
                vec!["probe_2", "probe_1", "probe_0"],
                Some("20260811"),
            ),
            (
                "/app/settings/api/logs?cursor=20260811",
                Some("20260810"),
                vec!["probe_1", "probe_0"],
                None,
            ),
            ("/app/settings/api/logs?cursor=20260810", None, vec![], None),
            (
                "/app/settings/api/facet/work-life/logs",
                Some("20260813"),
                vec!["activity_add", "activity_add", "facet_create"],
                Some("20260813"),
            ),
            (
                "/app/settings/api/facet/work-life/logs?cursor=20260814",
                Some("20260813"),
                vec!["activity_add", "activity_add", "facet_create"],
                Some("20260813"),
            ),
            (
                "/app/settings/api/facet/work-life/logs?cursor=20260812",
                Some("20260811"),
                vec!["probe_2", "probe_1", "probe_0"],
                Some("20260811"),
            ),
            (
                "/app/settings/api/facet/work-life/logs?cursor=20260810",
                None,
                vec![],
                None,
            ),
        ] {
            let (status, body) = get(root.path(), path).await;
            assert_eq!(status, StatusCode::OK, "{path}");
            assert_eq!(body["day"].as_str(), day, "{path}");
            assert_eq!(body["next_cursor"].as_str(), next, "{path}");
            assert_eq!(actions(&body), expected, "{path}");
        }
        for (route, _) in ROUTES {
            assert_eq!(
                days(&load_all(root.path(), route).await),
                ["20260813", "20260812", "20260811", "20260810"],
                "{route}"
            );
        }
    }

    #[tokio::test]
    async fn a_damaged_row_hides_only_itself_and_reading_changes_nothing() {
        // Cut off inside a character, with a good row after it that has no
        // newline yet.
        let damaged = b"{\"action\":\"first\"}\n{\"action\":\"\xe2\x82\n{\"action\":\"last\"}";
        for (route, folder) in ROUTES {
            for day in ["20260813", "20260812"] {
                let root = populated_root();
                let path = day_file(root.path(), folder, day);
                fs::write(&path, damaged).expect("damaged log");
                let names = || {
                    let mut names: Vec<_> = fs::read_dir(root.path().join(folder))
                        .expect("logs")
                        .map(|entry| entry.expect("entry").file_name())
                        .collect();
                    names.sort();
                    names
                };
                let before = names();
                let answers = load_all(root.path(), route).await;
                assert_eq!(
                    days(&answers),
                    ["20260813", "20260812", "20260811", "20260810"],
                    "{route} {day}"
                );
                let (status, body) = answers
                    .iter()
                    .find(|(_, body)| body["day"] == day)
                    .expect("the damaged day");
                assert_eq!(*status, StatusCode::OK, "{route} {day}");
                assert_eq!(actions(body), ["last", "first"], "{route} {day}");
                assert_eq!(fs::read(&path).expect("log"), damaged, "{route} {day}");
                assert_eq!(names(), before, "{route} {day}");
            }
        }
    }

    #[tokio::test]
    async fn a_day_that_cannot_be_read_says_so_and_leads_to_the_day_before() {
        for (route, folder) in ROUTES {
            for (case, says) in [("a folder", ""), ("only damage", "row 1: ")] {
                let root = populated_root();
                let path = day_file(root.path(), folder, "20260812");
                fs::remove_file(&path).expect("log");
                if case == "a folder" {
                    fs::create_dir(&path).expect("folder in the log's place");
                } else {
                    fs::write(&path, b"\xe2\x82\nnot a row\n").expect("damaged log");
                }
                let answers = load_all(root.path(), route).await;
                assert_eq!(
                    days(&answers),
                    ["20260813", "20260812", "20260811", "20260810"],
                    "{route} {case}"
                );
                let (status, body) = &answers[1];
                assert_eq!(*status, StatusCode::INTERNAL_SERVER_ERROR, "{route} {case}");
                assert!(
                    body["error"]
                        .as_str()
                        .is_some_and(|error| !error.is_empty())
                );
                assert_eq!(body["reason_code"], "activity_log_unreadable");
                assert_eq!(body["next_cursor"], "20260812");
                assert!(body.get("entries").is_none(), "{route} {case}: {body}");
                let detail = body["detail"].as_str().expect("detail");
                assert!(
                    detail.starts_with(&format!("20260812.jsonl: {says}"))
                        && detail.len() > "20260812.jsonl: ".len() + says.len(),
                    "{route} {case}: {detail}"
                );
                for private in [root.path().to_str().expect("root"), "work-life"] {
                    assert!(!detail.contains(private), "{route} {case}: {detail}");
                }
            }
        }
    }

    #[tokio::test]
    async fn the_oldest_day_unread_ends_the_paging() {
        for (route, folder) in ROUTES {
            let root = populated_root();
            fs::write(day_file(root.path(), folder, "20260810"), "not a row\n").expect("log");
            let answers = load_all(root.path(), route).await;
            let (status, body) = answers.last().expect("answers");
            assert_eq!(*status, StatusCode::INTERNAL_SERVER_ERROR, "{route}");
            assert_eq!(body["day"], "20260810", "{route}");
            assert_eq!(body["next_cursor"], Value::Null, "{route}");
        }
    }

    #[tokio::test]
    async fn a_day_with_no_rows_is_passed_over() {
        for (route, folder) in ROUTES {
            let root = populated_root();
            fs::write(day_file(root.path(), folder, "20260813"), "").expect("log");
            fs::write(day_file(root.path(), folder, "20260811"), "\n\n").expect("log");
            assert_eq!(
                days(&load_all(root.path(), route).await),
                ["20260812", "20260810"],
                "{route}"
            );
            // The oldest one has nothing to load either.
            fs::write(day_file(root.path(), folder, "20260810"), "").expect("log");
            assert_eq!(
                days(&load_all(root.path(), route).await),
                ["20260812"],
                "{route}"
            );
        }
    }

    #[tokio::test]
    async fn only_a_missing_folder_has_no_log() {
        for (route, folder) in ROUTES {
            let root = populated_root();
            let folder = root.path().join(folder);
            fs::remove_dir_all(&folder).expect("logs");
            assert_eq!(
                get(root.path(), route).await,
                (
                    StatusCode::OK,
                    json!({"day": null, "entries": [], "next_cursor": null})
                ),
                "{route}"
            );
            fs::write(&folder, "not a folder").expect("file in the folder's place");
            let (status, body) = get(root.path(), route).await;
            assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{route}");
            assert_eq!(body["reason_code"], "activity_log_unreadable", "{route}");
            assert!(body.get("day").is_none(), "{route}: {body}");
            assert!(body.get("next_cursor").is_none(), "{route}: {body}");
            let detail = body["detail"].as_str().expect("detail");
            assert!(
                !detail.contains(root.path().to_str().expect("root"))
                    && !detail.contains("work-life"),
                "{route}: {detail}"
            );
        }
    }
}
