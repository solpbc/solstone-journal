// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
    response::IntoResponse,
};
use serde_json::{Value, json};
use solstone_core_convey_http::window_catalog::ENGLISH;
use solstone_core_journal_io::{
    JournalRoot,
    operational_log::{OplogFormat, create_oplog_at},
};
use std::io::Write;
use tower::ServiceExt;

fn corpus() -> Value {
    serde_json::from_slice(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/convey_health_corpus.json"
    )))
    .expect("health corpus")
}

#[cfg(feature = "full-tests")]
#[tokio::test(flavor = "current_thread")]
async fn history_confirmation_is_offered_only_for_the_owners_provider() {
    for (providers, services, available, thinking) in [
        (
            json!({"active":{"provider":"local"}}),
            json!({}),
            false,
            true,
        ),
        (
            json!({"active":{"provider":"openai","model":"model"}}),
            json!({}),
            true,
            true,
        ),
        (
            json!({"active":{"provider":"local"},"local":{"endpoint_url":"https://example.test","served_model_id":"model"}}),
            json!({}),
            true,
            true,
        ),
        (
            json!({"active":{"provider":"local"},"local":{"endpoint_url":"https://example.test/v1","served_model_id":"model","credential":"test"}}),
            json!({"confidential":{"endpoint_url":"https://example.test","served_model_id":"model","credential_fingerprint_sha256":"9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"}}),
            false,
            true,
        ),
        // No thinking chosen: a saved retry would never run.
        (json!({}), json!({}), false, false),
    ] {
        let root = crate::test_support::root();
        std::fs::write(
            root.path().join("config/journal.json"),
            serde_json::to_vec(&json!({
                "setup":{"completed_at":1700000000000_i64},
                "identity":{"timezone":"UTC"},
                "providers":providers,
                "services":services,
            }))
            .unwrap(),
        )
        .unwrap();
        let response = solstone_core_convey_shell::router(root.path().to_path_buf())
            .oneshot(
                Request::get("/app/health/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body["work"]["confirmation_available"], available);
        assert_eq!(body["work"]["history_confirmed"], false);
        assert_eq!(body["work"]["thinking_available"], thinking);
    }
}

#[test]
fn ac3_replays_all_captured_health_cases_through_the_shell() {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime")
        .block_on(async {
            let corpus = corpus();
            let phases = corpus["phases"].as_object().expect("phases");
            let mut total = 0;
            let mut paths = std::collections::BTreeSet::new();
            for (phase_name, phase) in phases {
                let root = crate::test_support::phase_root(phase_name);
                let router = solstone_core_convey_shell::router(root.path().to_path_buf());
                for case in phase["health"].as_array().expect("health cases") {
                    total += 1;
                    paths.insert(case["path"].as_str().expect("path").to_owned());
                    let response = router
                        .clone()
                        .oneshot(
                            Request::get(case["path"].as_str().expect("path"))
                                .body(Body::empty())
                                .expect("request"),
                        )
                        .await
                        .expect("response");
                    let expected = &case["response"];
                    assert_eq!(
                        response.status().as_u16(),
                        expected["status"].as_u64().expect("status") as u16,
                        "{phase_name} {}",
                        case["name"]
                    );
                    for (key, value) in expected["headers"].as_object().expect("headers") {
                        let wanted = value.as_str().map(|recorded| {
                            solstone_core_convey_shell::assets::served_type(
                                case["path"].as_str().expect("path"),
                                response.status().as_u16(),
                                recorded,
                            )
                        });
                        assert_eq!(
                            response.headers().get(key).and_then(|v| v.to_str().ok()),
                            wanted,
                            "{phase_name} {} header {key}",
                            case["name"]
                        );
                    }
                    let bytes = to_bytes(response.into_body(), usize::MAX)
                        .await
                        .expect("body");
                    let mut actual = if expected["body"].is_string() {
                        Value::String(String::from_utf8(bytes.to_vec()).expect("text body"))
                    } else {
                        serde_json::from_slice(&bytes).expect("JSON body")
                    };
                    let mut wanted = expected["body"].clone();
                    // Served presentation follows current assets after the navigation redesign.
                    if expected["status"] == 200 {
                        match case["name"].as_str() {
                            Some("index") => {
                                wanted = Value::String(
                                    String::from_utf8(solstone_core_convey_shell::assets::served_from_source(
                                        include_bytes!(
                                            "../../solstone-core-convey-shell/assets/static/shell.html"
                                        ),
                                    ))
                                    .expect("served shell is UTF-8"),
                                )
                            }
                            Some("workspace") => {
                                use solstone_core_system::stt_backend_choice::{
                                    SttRuntimeKind, stt_host_policy,
                                };
                                let applicable = matches!(
                                    stt_host_policy(std::env::consts::OS, std::env::consts::ARCH)
                                        .runtime_kind,
                                    Some(SttRuntimeKind::LinuxCpp | SttRuntimeKind::MacosCoreml)
                                );
                                let source = solstone_core_convey_shell::assets::served_from_source(
                                    include_bytes!("../assets/workspace.html"),
                                );
                                let html = String::from_utf8(source)
                                    .expect("served workspace is UTF-8")
                                    .replace(
                                        "{{SPEECH_SETUP_APPLICABLE}}",
                                        if applicable { "true" } else { "false" },
                                    );
                                wanted =
                                    Value::String(crate::assets::page(&html, cfg!(unix)));
                            }
                            _ => {}
                        }
                    }

                    if phase_name == "corrupt" {
                        replace_text(
                            &mut wanted,
                            "/var/tmp/solstone-convey-system-corpus/corrupt",
                            &root.path().display().to_string(),
                        );
                    }
                    if case["name"].as_str() == Some("static_health_js") {
                        replace_text(
                            &mut wanted,
                            "/app/observer/api/list",
                            "/app/network/api/observers",
                        );
                        replace_text(
                            &mut wanted,
                            "/app/network/api/observers",
                            "/app/network/api/clients",
                        );
                        replace_text(&mut wanted, "/app/tokens/api/usage", "/app/stats/api/usage");
                        actual = Value::String("<NORMALIZED_CLIENT_STATUS_SURFACE>".into());
                        wanted = Value::String("<NORMALIZED_CLIENT_STATUS_SURFACE>".into());
                    }
                    if case["name"].as_str() == Some("workspace") {
                        replace_text(&mut wanted, "/app/tokens/", "/app/stats/#tokens");
                        for (legacy, current) in [
                            ("/app/observer/", "/app/network/"),
                            ("registered-observers", "registered-clients"),
                            ("registered-observer", "registered-client"),
                            ("registeredObserversCard", "registeredClientsCard"),
                            ("registeredObserversStrip", "registeredClientsStrip"),
                            ("observersCard", "clientsCard"),
                            ("observersGrid", "clientsGrid"),
                            ("observers", "clients"),
                            ("observer-host", "client-host"),
                            ("observer-stream", "client-stream"),
                        ] {
                            replace_text(&mut wanted, legacy, current);
                        }
                    }
                    // Day 0: the captured corpus predates the not-yet split.
                    // No corpus phase chooses a way to think, so a phase with no
                    // summary file reads the awaiting-engine verdict (search makes
                    // no claim); a phase with one carries `not_yet: null`.
                    if case["name"].as_str() == Some("api_state") && expected["status"] == 200 {
                        #[cfg(any(unix, windows))]
                        {
                            assert!(actual["storage_privacy"]["private"].is_boolean());
                            assert!(actual["storage_privacy"]["consented"].is_boolean());
                            actual.as_object_mut().unwrap().remove("storage_privacy");
                        }
                        let summary_exists = root.path().join("stats.json").exists();
                        let backlog = wanted["backlog"].as_object_mut().expect("backlog");
                        if summary_exists {
                            backlog.insert("not_yet".into(), Value::Null);
                        } else {
                            backlog.insert("not_yet".into(), json!("awaiting_engine"));
                            backlog.insert(
                                "verdict".into(),
                                json!("your journal starts catching up once you choose where the thinking happens."),
                            );
                        }
                        // The corpus predates the measured index health value: its
                        // state, line, coverage and counts come from the index
                        // status, proved in the acceptance tests. The recorded
                        // observations below still compare exactly.
                        let state = actual["search_index"]["state"].as_str().unwrap_or("");
                        assert!(
                            ["ok", "behind", "failing", "building"].contains(&state),
                            "{phase_name} search_index state {state}"
                        );
                        for field in ["state", "text", "coverage", "index"] {
                            wanted["search_index"][field] = actual["search_index"][field].clone();
                        }
                        if let Some(diag) = actual
                            .get_mut("search_index")
                            .and_then(|s| s.get_mut("diagnostics"))
                        {
                            diag["window_start_ms"] = json!(0);
                            diag["window_end_ms"] = json!(0);
                        }
                        if let Some(diag) = wanted
                            .get_mut("search_index")
                            .and_then(|s| s.get_mut("diagnostics"))
                        {
                            diag["window_start_ms"] = json!(0);
                            diag["window_end_ms"] = json!(0);
                        }
                        if phase_name == "stats_unparseable"
                            && let Some(lines) = actual
                                .get_mut("search_index")
                                .and_then(|s| s.get_mut("diagnostics"))
                                .and_then(|diag| diag.get_mut("lines"))
                                .and_then(|lines| lines.as_array_mut())
                        {
                            for line in lines {
                                if line
                                    .as_str()
                                    .is_some_and(|s| s.starts_with("unreadable talent log"))
                                {
                                    // Only the temporary path and OS error text vary.
                                    *line = json!("unreadable talent log");
                                }
                            }
                        }
                    }
                    if case["name"].as_str() == Some("api_state") && expected["status"] == 200 {
                        // The dashboard omits per-segment search outcomes and raw
                        // indexing diagnostic logs; the shared evaluator still owns
                        // those detailed projections.
                        assert!(actual["search_index"].get("outcomes").is_none());
                        assert!(actual["search_index"].get("diagnostics").is_none());
                        let wanted_search = wanted["search_index"]
                            .as_object_mut()
                            .expect("search index");
                        wanted_search.remove("outcomes");
                        wanted_search.remove("diagnostics");
                        assert!(actual["work"]["inventory"].is_null());
                        assert!(actual["work"]["history_confirmed"].is_boolean());
                        actual.as_object_mut().unwrap().remove("work");
                        assert_eq!(actual["backlog"]["scope"], "recent days");
                        actual["backlog"].as_object_mut().unwrap().remove("scope");
                        assert_eq!(actual["backlog"]["degraded"], false);
                        actual["backlog"].as_object_mut().unwrap().remove("degraded");
                        assert!(actual["backlog"]["copy"]["action_redo_scratch"].is_string());
                        actual["backlog"]["copy"]["action_redo_scratch"] =
                            wanted["backlog"]["copy"]["action_redo_scratch"].clone();
                        assert!(actual["backlog"]["copy"]["bucket_description"].is_string());
                        actual["backlog"]["copy"]["bucket_description"] =
                            wanted["backlog"]["copy"]["bucket_description"].clone();
                        assert!(actual["integrity"]["state"].is_string());
                        assert!(actual["integrity"]["findings"].is_array());
                        actual.as_object_mut().unwrap().remove("integrity");
                        if !actual["journal_disk"].is_null() {
                            assert!(actual["journal_disk"]["free_bytes"].is_u64());
                            assert!(actual["journal_disk"]["total_bytes"].is_u64());
                            assert!(actual["journal_disk"]["percent_used"].is_u64());
                            assert!(actual["journal_disk"]["low"].is_boolean());
                        }
                        actual.as_object_mut().unwrap().remove("journal_disk");
                    }
                    // The info route names this machine; the corpus was captured on another.
                    if case["name"].as_str() == Some("api_info") && expected["status"] == 200 {
                        assert!(actual["hostname"].is_string());
                        actual["hostname"] = wanted["hostname"].clone();
                        for capability in [
                            "bundled_local_thinking",
                            "desktop_capture",
                            "terminal_speech_setup",
                            "same_computer_pairing",
                        ] {
                            assert!(actual["host_capabilities"][capability].is_boolean());
                        }
                        actual.as_object_mut().unwrap().remove("host_capabilities");
                        // Corpus requests carry no local connection identity.
                        assert_eq!(actual["local_tcp_programs"], false);
                        actual.as_object_mut().unwrap().remove("local_tcp_programs");
                    }
                    for pattern in case["normalized"]
                        .as_array()
                        .expect("normalized")
                        .iter()
                        .filter_map(Value::as_str)
                    {
                        replace(&mut actual, "response.body", pattern);
                        replace(&mut wanted, "response.body", pattern);
                    }
                    assert_eq!(
                        actual, wanted,
                        "{phase_name} {} {}",
                        case["name"], case["path"]
                    );
                }
            }
            assert_eq!(total, 70);
            assert_eq!(paths.len(), 10);
            assert!(
                paths
                    .iter()
                    .filter(|path| path.contains("/api/")
                        || path.ends_with("/")
                        || path.contains("workspace")
                        || path.contains("static")
                        || path.ends_with("background"))
                    .count()
                    >= 7
            );
        });
}

#[test]
fn ac16_health_static_uses_stats_usage_endpoint() {
    let asset = include_str!("../assets/static/health.js");
    assert!(asset.contains("/app/stats/api/usage?day="));
    assert!(!asset.contains("/app/tokens/api/usage?day="));
}

#[test]
fn ac17_health_static_uses_the_client_projection() {
    let asset = include_str!("../assets/static/health.js");
    assert!(asset.contains("/app/network/api/clients"));
    assert!(!asset.contains("/app/network/api/observers"));
    for field in [
        "capture_state",
        "last_accepted_ingest_at",
        "ingest_rejection",
        "reason_code",
    ] {
        assert!(asset.contains(field), "missing {field}");
    }
}

#[test]
fn ac16_health_token_link_targets_stats_token_section() {
    // The token figure moved out of the glance row and into the brain card's
    // processing disclosure (G3-106), so the link is built in health.js now.
    // The invariant is unchanged: the only path to token detail is the stats
    // token section, and the retired /app/tokens/ route is never linked.
    let workspace = include_str!("../assets/workspace.html");
    let script = include_str!("../assets/static/health.js");
    assert!(script.contains("'/app/stats/#tokens'"));
    assert!(!workspace.contains("href=\"/app/tokens/\""));
    assert!(!script.contains("/app/tokens/"));
}

fn replace(value: &mut Value, path: &str, pattern: &str) {
    if matches(path, pattern) {
        *value = Value::String("<NORMALIZED>".to_owned());
        return;
    }
    match value {
        Value::Object(map) => {
            for (key, value) in map {
                replace(value, &format!("{path}.{key}"), pattern)
            }
        }
        Value::Array(values) => {
            for value in values {
                replace(value, &format!("{path}.*"), pattern)
            }
        }
        _ => {}
    }
}

fn replace_text(value: &mut Value, from: &str, to: &str) {
    match value {
        Value::String(text) => *text = text.replace(from, to),
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| replace_text(value, from, to)),
        Value::Object(values) => values
            .values_mut()
            .for_each(|value| replace_text(value, from, to)),
        _ => {}
    }
}

fn matches(path: &str, pattern: &str) -> bool {
    let path = path.split('.').collect::<Vec<_>>();
    let pattern = pattern.split('.').collect::<Vec<_>>();
    path.len() == pattern.len()
        && path
            .iter()
            .zip(pattern)
            .all(|(value, expected)| expected == "*" || value == &expected)
}

#[tokio::test]
async fn reprocess_holds_back_the_journals_today_not_this_computers() {
    let root = crate::test_support::root();
    let now = jiff::Timestamp::now();
    let host_today = now
        .to_zoned_datetime(solstone_core_journal_config::host_zone())
        .date();
    let zone = ["Pacific/Kiritimati", "Etc/GMT+12"]
        .into_iter()
        .map(|name| solstone_core_time::zone(name).expect("zone"))
        .find(|zone| now.to_zoned_datetime(zone.clone()).date() != host_today)
        .expect("UTC+14 and UTC-12 never share a date");
    let owner_today = now.to_zoned_datetime(zone.clone()).date();
    let config_path = root.path().join("config/journal.json");
    let mut config: Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
    config["identity"]["timezone"] = json!(zone.iana_name());
    std::fs::write(&config_path, config.to_string()).unwrap();
    let reason = |day: jiff::civil::Date| {
        let root = root.path().to_owned();
        async move {
            let body = json!({"day": solstone_core_time::day_key(day), "flavor": "from-scratch"});
            let response = crate::actions::reprocess(root, Some(axum::Json(body)), ENGLISH).await;
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            body["reason_code"].as_str().unwrap_or_default().to_owned()
        }
    };
    let owner_reason = reason(owner_today).await;
    let host_reason = reason(host_today).await;
    if jiff::Timestamp::now().to_zoned_datetime(zone).date() != owner_today {
        return; // the journal's midnight passed mid-test
    }
    assert_eq!(owner_reason, "reprocess_past_only");
    // An empty past day is refused as unusable, before anything is sent.
    let expected = if host_today < owner_today {
        "invalid_day"
    } else {
        "reprocess_past_only"
    };
    assert_eq!(host_reason, expected);
}

#[tokio::test]
async fn ac14_reprocess_response_shapes() {
    let saved = crate::actions::response(
        "20240101",
        solstone_core_reprocess_cli::DayOutcome::WaitingForSupervisor,
        ENGLISH,
    );
    assert_eq!(saved.status(), StatusCode::OK);
    let saved: Value =
        serde_json::from_slice(&to_bytes(saved.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(saved["status"], "saved");
    for (outcome, status, reason) in [
        (
            solstone_core_reprocess_cli::DayOutcome::Malformed,
            StatusCode::BAD_REQUEST,
            "invalid_day",
        ),
        (
            solstone_core_reprocess_cli::DayOutcome::PastOnly,
            StatusCode::BAD_REQUEST,
            "reprocess_past_only",
        ),
        (
            solstone_core_reprocess_cli::DayOutcome::NoThinkingEngine,
            StatusCode::BAD_REQUEST,
            "reprocess_no_thinking_engine",
        ),
        (
            solstone_core_reprocess_cli::DayOutcome::Failed("disk failed".to_owned()),
            StatusCode::INTERNAL_SERVER_ERROR,
            "reprocess_failed",
        ),
    ] {
        let response = crate::actions::response("20240101", outcome, ENGLISH).into_response();
        assert_eq!(response.status(), status);
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(body["reason_code"], reason);
        assert_ne!(body.get("status"), Some(&json!("queued")));
    }
}

#[tokio::test]
async fn reprocess_with_no_engine_returns_bad_request_without_transport() {
    let root = crate::test_support::root();
    let day = "20260101";
    let now: jiff::Timestamp = "2026-01-03T12:00:00Z".parse().unwrap();
    let segment = root.path().join(format!("chronicle/{day}/090000_60"));
    std::fs::create_dir_all(&segment).unwrap();
    std::fs::write(segment.join("audio.jsonl"), "raw\n").unwrap();

    let calls = std::cell::Cell::new(0);
    let response = crate::actions::reprocess_with(
        root.path(),
        day,
        solstone_core_reprocess_cli::Flavor::FromScratch,
        now,
        &jiff::tz::TimeZone::UTC,
        ENGLISH,
        |_| {
            calls.set(calls.get() + 1);
            true
        },
    );
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["reason_code"], "reprocess_no_thinking_engine");
    assert_ne!(body.get("status"), Some(&json!("queued")));
    assert_eq!(calls.get(), 0);

    // A provider no thinking lane resolves is held by work discovery, so the
    // window refuses it the same way instead of reporting it queued.
    std::fs::create_dir_all(root.path().join("config")).unwrap();
    std::fs::write(
        root.path().join("config/journal.json"),
        serde_json::to_vec(&json!({"providers":{"active":{"provider":"none"}}})).unwrap(),
    )
    .unwrap();
    let response = crate::actions::reprocess_with(
        root.path(),
        day,
        solstone_core_reprocess_cli::Flavor::FromScratch,
        now,
        &jiff::tz::TimeZone::UTC,
        ENGLISH,
        |_| {
            calls.set(calls.get() + 1);
            true
        },
    );
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["reason_code"], "reprocess_no_thinking_engine");
    assert_eq!(calls.get(), 0);
}

#[tokio::test]
async fn ac6_absent_and_unparseable_stats_share_the_unknown_backlog() {
    async fn backlog(phase: &str) -> Value {
        let root = crate::test_support::phase_root(phase);
        let response = solstone_core_convey_shell::router(root.path().to_path_buf())
            .oneshot(
                Request::get("/app/health/api/state")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        serde_json::from_slice::<Value>(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
            .unwrap()["backlog"]
            .clone()
    }
    let absent = backlog("stats_absent").await;
    // Day 0: with no way to think chosen the nightly run is off, so an
    // absent summary is not yet due; an unreadable one stays unclear.
    assert_eq!(absent["not_yet"], "awaiting_engine");
    assert_eq!(absent["degraded"], false);
    let unparseable = backlog("stats_unparseable").await;
    assert!(unparseable["not_yet"].is_null());
    assert_eq!(unparseable["degraded"], false);
    assert_eq!(
        unparseable["verdict"],
        "it's unclear whether your journal is caught up right now."
    );
    // Once a way to think is chosen and the first night has passed, absent and
    // unparseable share the unknown backlog again.
    let root = crate::test_support::phase_root("stats_absent");
    std::fs::write(
        root.path().join("config/journal.json"),
        br#"{"setup":{"completed_at":1700000000000},"identity":{"name":"Corpus Owner","timezone":"UTC"},"providers":{"active":{"provider":"local"}}}"#,
    )
    .unwrap();
    let response = solstone_core_convey_shell::router(root.path().to_path_buf())
        .oneshot(
            Request::get("/app/health/api/state")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let engine_absent =
        serde_json::from_slice::<Value>(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
            .unwrap()["backlog"]
            .clone();
    assert_eq!(engine_absent, unparseable);
    assert_ne!(absent, backlog("established_populated").await);
}

#[tokio::test]
async fn ac12_retry_import_keeps_all_three_python_forms() {
    for (body, message) in [
        (json!({}), None),
        (
            json!({"import_id":"x"}),
            Some("Import retry will be available in a future update"),
        ),
        (
            json!({"import_id":"x","stage":"decode"}),
            Some("Import retry from stage decode will be available in a future update"),
        ),
    ] {
        let response = crate::actions::retry_import(Some(axum::Json(body)), ENGLISH).await;
        if let Some(message) = message {
            assert_eq!(response.status(), StatusCode::NOT_IMPLEMENTED);
            let body: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                    .unwrap();
            assert_eq!(body["message"], message);
        } else {
            assert_eq!(response.status(), StatusCode::BAD_REQUEST);
        }
    }
}

#[tokio::test]
async fn ac9_brain_missing_and_unavailable_stay_distinct() {
    async fn info(root: &std::path::Path) -> Value {
        let response = solstone_core_convey_shell::router(root.to_path_buf())
            .oneshot(
                Request::get("/app/health/api/info")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap()
    }
    let missing = crate::test_support::root();
    assert_eq!(
        info(missing.path()).await["brain"]["reason_code"],
        "brain_record_missing"
    );
    let unavailable = crate::test_support::root();
    let path = solstone_core_brain::brain_state_path(unavailable.path());
    std::fs::create_dir_all(&path).unwrap();
    let unavailable_info = info(unavailable.path()).await;
    assert_eq!(
        unavailable_info["brain"]["reason_code"],
        "brain_record_unavailable"
    );
    assert_eq!(
        unavailable_info["brain"]["action"],
        json!({"label":"check again","refresh":true})
    );
    let response = solstone_core_convey_shell::router(unavailable.path().to_path_buf())
        .oneshot(
            Request::post("/app/health/api/brain/check")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let check: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(check["brain"]["reason_code"], "brain_record_unavailable");
}

#[tokio::test]
async fn retired_restart_capture_route_is_not_found() {
    let root = crate::test_support::root();
    let response = solstone_core_convey_shell::router(root.path().to_path_buf())
        .oneshot(
            Request::post("/app/health/api/restart-capture")
                .body(Body::empty())
                .expect("request"),
        )
        .await
        .expect("response");
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[test]
fn ac15_brain_refresh_injects_a_request_on_every_call() {
    let root = crate::test_support::root();
    let calls = std::cell::RefCell::new(Vec::new());
    for _ in 0..2 {
        assert!(crate::brain::refresh_with(root.path(), |envelope| {
            calls.borrow_mut().push(envelope.clone());
            true
        }));
    }
    let calls = calls.into_inner();
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|call| call.tract == "supervisor"
        && call.event == "request"
        && call.extra["cmd"] == json!(["solstone", "journal", "brain", "refresh"])));
}

#[tokio::test]
async fn ac17_clients_payload_has_the_health_fields() {
    let root = crate::test_support::root();
    let directory = root.path().join("link");
    std::fs::create_dir_all(&directory).unwrap();
    let cid = "sha256:failing";
    std::fs::write(
        directory.join("authorized_clients.json"),
        json!([{
            "fingerprint": cid,
            "device_label": "failing",
            "paired_at": "2026-01-01T00:00:00Z",
            "instance_id": "fixture",
            "kind": "cert"
        }])
        .to_string(),
    )
    .unwrap();
    std::fs::write(
        directory.join("devices.json"),
        json!({cid: {
            "last_seen_at": "2026-01-01T00:00:00Z",
            "last_accepted_ingest_at": "2026-01-01T00:00:00Z",
            "ingest_rejection": {
                "reason_code": "ingest_rejected",
                "active_count": 1,
                "first": "2026-01-01T00:00:00Z",
                "latest": "2026-01-01T00:01:00Z"
            }
        }})
        .to_string(),
    )
    .unwrap();
    let response = solstone_core_convey_shell::router(root.path().to_path_buf())
        .oneshot(
            Request::get("/app/network/api/clients")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    let row = &body["clients"][0];
    for key in [
        "state",
        "group",
        "label",
        "reach",
        "capture_state",
        "capture_elapsed_ms",
        "failing",
        "cid",
        "display_label",
        "clock_skew",
        "last_seen_at",
        "last_accepted_ingest_at",
        "source_delivery",
    ] {
        assert!(row.get(key).is_some(), "missing {key}");
    }
    for key in ["reason_code", "active_count", "first", "latest"] {
        assert!(
            row["ingest_rejection"].get(key).is_some(),
            "missing ingest_rejection.{key}"
        );
    }
}

#[tokio::test]
async fn ac18_background_uses_shell_catch_all() {
    let root = crate::test_support::root();
    let response = solstone_core_convey_shell::router(root.path().to_path_buf())
        .oneshot(
            Request::get("/app/health/background")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
#[test]
fn ac8_errors_today_label_checks_both_count_and_scan_success() {
    assert_eq!(crate::errors_today_label(1, true, ENGLISH), "error today");
    for count in [0, 2, 5] {
        assert_eq!(
            crate::errors_today_label(count, true, ENGLISH),
            "errors today"
        );
    }
    // A one-item failed scan must take the explicit non-ok branch, rather than
    // accidentally inheriting the singular result from its count.
    assert_eq!(crate::errors_today_label(1, false, ENGLISH), "errors today");
    assert_eq!(crate::errors_today_label(0, false, ENGLISH), "errors today");
}

#[tokio::test]
async fn ac10_and_ac11_log_reads_are_whole_and_safely_classified() {
    async fn get(root: &std::path::Path, path: &str) -> (StatusCode, Value) {
        let response = solstone_core_convey_shell::router(root.to_path_buf())
            .oneshot(
                Request::get(format!("/app/health/api/log?path={path}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = response.status();
        let body =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        (status, body)
    }

    let root = crate::test_support::root();
    let health = root.path().join("chronicle/20240101/health");
    std::fs::create_dir_all(&health).unwrap();
    let content = "whole-file-log\n".repeat(10_000);
    assert!(content.len() > 100_000);
    std::fs::write(health.join("large.log"), &content).unwrap();
    let (status, body) = get(root.path(), "chronicle/20240101/health/large.log").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["content"], content);

    let outside = tempfile::tempdir().unwrap();
    let outside_file = outside.path().join("outside.log");
    std::fs::write(&outside_file, "outside").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside_file, health.join("escape.log")).unwrap();
    #[cfg(windows)]
    std::os::windows::fs::symlink_file(&outside_file, health.join("escape.log")).unwrap();
    let (status, body) = get(root.path(), "chronicle/20240101/health/escape.log").await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["reason_code"], "invalid_path");

    let (status, body) = get(root.path(), "chronicle/20240101/health/missing.log").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["reason_code"], "file_not_found");

    std::fs::create_dir(health.join("unreadable.log")).unwrap();
    let (status, body) = get(root.path(), "chronicle/20240101/health/unreadable.log").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["reason_code"], "file_read_failed");

    let opened = solstone_core_time::at_offset(
        "2024-01-01T12:00:00Z".parse().unwrap(),
        jiff::tz::Offset::UTC,
    );
    let mut writer = create_oplog_at(
        JournalRoot::open(root.path()).unwrap(),
        "service",
        "supervisor",
        OplogFormat::Log,
        &opened,
    )
    .unwrap();
    let leaf = writer.leaf_name().to_owned();
    writer.write_all(b"canonical service output\n").unwrap();
    drop(writer);
    let (status, body) = get(root.path(), &format!("chronicle/20240101/health/{leaf}")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        body["content"]
            .as_str()
            .is_some_and(|content| content.contains("canonical service output\n"))
    );
}

#[tokio::test]
async fn ac14_and_ac15_reprocess_handler_seam_submits_despite_backoff() {
    let root = crate::test_support::root();
    let config_dir = root.path().join("config");
    std::fs::create_dir_all(&config_dir).unwrap();
    std::fs::write(
        config_dir.join("journal.json"),
        serde_json::to_vec(&json!({"providers":{"active":{"provider":"local"}}})).unwrap(),
    )
    .unwrap();
    let day = "20260101";
    let now: jiff::Timestamp = "2026-01-03T12:00:00Z".parse().unwrap();
    let segment = root.path().join(format!("chronicle/{day}/090000_60"));
    std::fs::create_dir_all(&segment).unwrap();
    std::fs::write(segment.join("audio.jsonl"), "raw\n").unwrap();

    let health = root.path().join(format!("chronicle/{day}/health"));
    std::fs::create_dir_all(&health).unwrap();
    std::fs::write(health.join("stream.updated"), "").unwrap();

    let calls = std::cell::RefCell::new(Vec::new());
    let response = crate::actions::reprocess_with(
        root.path(),
        day,
        solstone_core_reprocess_cli::Flavor::FromScratch,
        now,
        &jiff::tz::TimeZone::UTC,
        ENGLISH,
        |envelope| {
            calls.borrow_mut().push(envelope.clone());
            true
        },
    );
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body, json!({"status":"queued","day":day}));
    let calls = calls.into_inner();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].tract, "supervisor");
    assert_eq!(calls[0].event, "drain");
    assert!(solstone_core_system::work_intent::read(root.path()).unwrap()[day].from_scratch);
    assert_eq!(calls[0].extra["day"], day);

    let fingerprint =
        solstone_core_system::catchup::read_raw_input_fingerprint(root.path(), day).unwrap();
    let retry_at = now.as_second() as f64 + 3_600.0;
    let daily_key = format!("{day}:daily-catchup");
    let state = json!({
        "version": 1,
        "entries": {
            daily_key: {
                "active": null,
                "next_retry_at": retry_at,
                "fingerprint": fingerprint,
            }
        }
    });
    let state_path = root.path().join("health/catchup-state.json");
    std::fs::create_dir_all(state_path.parent().unwrap()).unwrap();
    std::fs::write(&state_path, serde_json::to_vec(&state).unwrap()).unwrap();
    let calls = std::cell::Cell::new(0);
    let response = crate::actions::reprocess_with(
        root.path(),
        day,
        solstone_core_reprocess_cli::Flavor::ProcessNow,
        now,
        &jiff::tz::TimeZone::UTC,
        ENGLISH,
        |_| {
            calls.set(calls.get() + 1);
            true
        },
    );
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body, json!({"status":"queued","day":day}));
    assert_eq!(calls.get(), 1);
}

#[tokio::test]
async fn muted_daily_retry_from_an_open_page_keeps_the_hold() {
    use solstone_core_system::work_retry::{self, Unit};
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::create_dir_all(root.join("facets/work")).unwrap();
    std::fs::write(
        root.join("facets/work/facet.json"),
        r#"{"name":"work","muted":true}"#,
    )
    .unwrap();
    for (talent, facet) in [
        ("entities:entities_review", Some("work".to_string())),
        ("experiences_detect", None),
    ] {
        let unit = Unit::Daily {
            day: "20260101".into(),
            talent: talent.into(),
            facet,
        };
        work_retry::observe_held(root, &unit, "daily_owner_conflict", "old").unwrap();
        let id = unit.id().unwrap();
        let file = root.join("health/work-retry").join(format!("{id}.json"));
        let before = std::fs::read(&file).unwrap();
        let response =
            crate::actions::retry_work(root.into(), Some(axum::Json(json!({"unit":id}))), ENGLISH)
                .await;
        let status = response.status();
        let body: Value =
            serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap())
                .unwrap();
        assert_eq!(status, StatusCode::CONFLICT, "{body}");
        assert_eq!(body["status"], "held");
        assert_eq!(std::fs::read(&file).unwrap(), before);
    }
}

#[tokio::test]
async fn retry_work_saves_one_unit_and_refuses_stale_or_malformed_evidence() {
    use solstone_core_system::work_retry;
    let root = tempfile::tempdir().unwrap();
    let directory = root.path().join("chronicle/20260101/photos/120000_300");
    std::fs::create_dir_all(&directory).unwrap();
    std::fs::write(directory.join("photo.png"), b"source bytes").unwrap();
    let output = directory.join("photo.jsonl");
    let failed = json!({"raw":"photo.png", "_solstone_processing":{
        "schema":"solstone.processing.v1", "handler":"depict", "state":"failed", "reason_code":"analysis_failed", "attempts":3
    }});
    std::fs::write(&output, format!("{failed}\n")).unwrap();
    let evidence = work_retry::raw::inspect_output(root.path(), &output)
        .unwrap()
        .unwrap();
    work_retry::raw::observe(root.path(), &evidence).unwrap();
    let id = evidence.unit.id().unwrap();
    let post = || {
        crate::actions::retry_work(
            root.path().into(),
            Some(axum::Json(json!({"unit":id}))),
            ENGLISH,
        )
    };
    let response = post().await;
    assert_eq!(response.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["status"], "saved");
    let saved = work_retry::read(root.path(), &id).unwrap().unwrap();
    assert!(saved.owner.is_some());
    assert!(saved.attempt.is_none());
    assert_eq!(
        std::fs::read_to_string(&output).unwrap(),
        format!("{failed}\n")
    );
    let mut complete = failed.clone();
    complete["_solstone_processing"]["state"] = json!("analyzed");
    std::fs::write(&output, format!("{complete}\n")).unwrap();
    let response = post().await;
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["status"], "changed");
    assert_eq!(
        work_retry::read(root.path(), &id).unwrap().unwrap().owner,
        saved.owner
    );
    std::fs::write(&output, format!("{failed}\n")).unwrap();
    let permission_path = root
        .path()
        .join("health/work-retry")
        .join(format!("{id}.json"));
    std::fs::write(&permission_path, "unreadable permission").unwrap();
    assert_eq!(post().await.status(), StatusCode::CONFLICT);
    assert_eq!(
        std::fs::read_to_string(permission_path).unwrap(),
        "unreadable permission"
    );
    let response = crate::actions::retry_work(
        root.path().into(),
        Some(axum::Json(json!({"safety":true}))),
        ENGLISH,
    )
    .await;
    let body: Value =
        serde_json::from_slice(&to_bytes(response.into_body(), usize::MAX).await.unwrap()).unwrap();
    assert_eq!(body["status"], "held");
}
