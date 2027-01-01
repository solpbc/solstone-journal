// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};

use rusqlite::{Connection, params};
use serde_json::{Value, json};
use solstone_core_indexer_store::db::open_index;
use tower::ServiceExt;

use crate::api_router;

const DROPPED_SEARCH_FIELDS: &[&str] = &[
    "agent_icon_svg",
    "icon_svg",
    "agent_icon",
    "facet_color",
    "facet_emoji",
    "day_grid",
    "showing_days",
    "has_more",
    "facets",
    "talents",
];

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

#[test]
fn populated_corpus_replays_every_non_deviation_probe() {
    {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime")
            .block_on(async {
                let corpus = corpus();
                let fixture = seeded_journal();
                let today = today_day();
                let mut asserted = 0;
                let mut skipped = 0;
                for probe in corpus["phases"]["populated"]["search"]
                    .as_array()
                    .expect("probe array")
                {
                    let path = probe["path"].as_str().expect("probe path");
                    if path.starts_with("/app/search/api/day_results") {
                        skipped += 1;
                        continue;
                    }
                    let response = request(&fixture.root, &path.replace("<TODAY>", &today)).await;
                    assert_eq!(
                        response.status(),
                        probe["status"].as_u64().expect("status") as u16,
                        "{}",
                        probe["why"]
                    );
                    if !response.status().is_success() && probe["json"].is_object() {
                        assert_eq!(
                            response_json(response).await,
                            probe["json"],
                            "{} error body",
                            probe["why"]
                        );
                    }
                    asserted += 1;
                }
                let established = Fixture::established();
                for probe in corpus["phases"]["established"]["search"]
                    .as_array()
                    .expect("probe array")
                {
                    let router = solstone_core_convey_shell::session_gate::apply_layer(
                        api_router(established.root.clone()),
                        established.root.clone(),
                    );
                    let response = router
                        .oneshot(
                            Request::get(probe["path"].as_str().expect("path"))
                                .body(Body::empty())
                                .expect("request"),
                        )
                        .await
                        .expect("response");
                    assert_eq!(response.status(), StatusCode::OK);
                    asserted += 1;
                }
                assert_eq!(asserted, 25);
                assert_eq!(skipped, 2);
            });
    }
}

#[tokio::test]
async fn established_unestablished_and_corrupt_fixture_probes_use_session_gate() {
    let corpus = corpus();
    for (phase, root) in [
        ("unestablished", Fixture::unestablished()),
        ("established", Fixture::established()),
        ("corrupt", Fixture::corrupt()),
    ] {
        for probe in corpus["phases"][phase]["search"]
            .as_array()
            .expect("probe array")
        {
            let router = solstone_core_convey_shell::session_gate::apply_layer(
                api_router(root.root.clone()),
                root.root.clone(),
            );
            let response = router
                .oneshot(
                    Request::get(probe["path"].as_str().expect("path"))
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(
                response.status(),
                probe["status"].as_u64().expect("status") as u16,
                "{phase}: {}",
                probe["why"]
            );
        }
    }
}

#[tokio::test]
async fn search_sentinel_bounds_return_results_and_reversed_bounds_fail() {
    let fixture = seeded_journal();
    let success = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=needle&day_from=00000000&day_to=99999999",
        )
        .await,
    )
    .await;
    assert!(!success["days"].as_array().expect("days").is_empty());
    let failure = request(
        &fixture.root,
        "/app/search/api/search?q=needle&day_from=20260802&day_to=20260801",
    )
    .await;
    assert_eq!(failure.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn search_response_drops_only_the_declared_page_fields() {
    let fixture = seeded_journal();
    let response =
        response_json(request(&fixture.root, "/app/search/api/search?q=needle").await).await;
    assert!(!response["days"].as_array().expect("days").is_empty());
    assert_no_keys(&response, DROPPED_SEARCH_FIELDS);
}

#[tokio::test]
async fn read_cases_match_the_recorded_reason_codes() {
    let fixture = seeded_journal();
    for (path, status, reason) in [
        (
            "/app/search/api/read?path=20260731/talents/flow.md&agent=flow",
            StatusCode::BAD_REQUEST,
            "invalid_path",
        ),
        (
            "/app/search/api/read?path=entity_search:ada",
            StatusCode::BAD_REQUEST,
            "invalid_path",
        ),
        (
            "/app/search/api/read?path=20260731/talents/flow.md:3",
            StatusCode::BAD_REQUEST,
            "invalid_path",
        ),
        (
            "/app/search/api/read?path=20260731/talents/flow.md&max_bytes=1",
            StatusCode::BAD_REQUEST,
            "invalid_request_value",
        ),
        (
            "/app/search/api/read?path=../config/journal.json",
            StatusCode::BAD_REQUEST,
            "invalid_path",
        ),
        (
            "/app/search/api/read?path=20260731/talents/missing.md",
            StatusCode::NOT_FOUND,
            "file_not_found",
        ),
        (
            "/app/search/api/read?agent=missing&day=20260731",
            StatusCode::NOT_FOUND,
            "file_not_found",
        ),
    ] {
        let response = request(&fixture.root, path).await;
        assert_eq!(response.status(), status, "{path}");
        assert_eq!(response_json(response).await["reason_code"], reason);
    }
    for path in [
        "/app/search/api/read?path=20260731/talents/flow.md",
        "/app/search/api/read?agent=flow&day=20260731",
    ] {
        let response = response_json(request(&fixture.root, path).await).await;
        assert_eq!(
            response,
            json!({"path": "20260731/talents/flow.md", "content": "# Daily flow\n\nSeeded daily output.\n"})
        );
    }
}

#[tokio::test]
async fn read_rejects_path_like_agent() {
    let fixture = seeded_journal();
    let response = request(
        &fixture.root,
        "/app/search/api/read?agent=..%2F..%2Fetc%2Fpasswd&day=20260731",
    )
    .await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(response).await["reason_code"],
        "invalid_request_value"
    );
}

#[tokio::test]
async fn agents_day_segment_and_invalid_segment_match_the_fixture_contract() {
    let fixture = seeded_journal();
    let day =
        response_json(request(&fixture.root, "/app/search/api/agents?day=20260731").await).await;
    assert_eq!(day["daily"], json!([{ "name": "flow.md", "bytes": 35 }]));
    assert_eq!(
        day["segments"][0]["outputs"],
        json!([{ "name": "flow.md", "bytes": 39 }])
    );
    let segment = response_json(
        request(
            &fixture.root,
            "/app/search/api/agents?day=20260731&segment=090000_300",
        )
        .await,
    )
    .await;
    assert_eq!(
        segment,
        json!({"day": "20260731", "segment": "090000_300", "outputs": [{ "name": "flow.md", "bytes": 39 }]})
    );
    let invalid = request(
        &fixture.root,
        "/app/search/api/agents?day=20260731&segment=../x",
    )
    .await;
    assert_eq!(invalid.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        response_json(invalid).await["reason_code"],
        "invalid_request_value"
    );
}

/// What listing a segment's outputs and reading its `flow` answer.
async fn segment_answers(root: &Path, query: &str) -> [(StatusCode, Value); 2] {
    let mut answers = Vec::new();
    for route in ["agents?", "read?agent=flow&"] {
        let path = format!("/app/search/api/{route}day=20260731&{query}");
        let response = request(root, &path).await;
        answers.push((response.status(), response_json(response).await));
    }
    answers.try_into().expect("two answers")
}

async fn assert_both_refuse(root: &Path, query: &str, status: StatusCode, reason: &str) -> Value {
    let [listed, read] = segment_answers(root, query).await;
    for (name, answer) in [("agents", &listed), ("read", &read)] {
        assert_eq!(answer.0, status, "{name} {query}: {}", answer.1);
        assert_eq!(answer.1["reason_code"], reason, "{name} {query}");
    }
    assert_eq!(listed.1["detail"], read.1["detail"], "{query}");
    listed.1["detail"].clone()
}

async fn assert_both_answer(root: &Path, query: &str, content: &str) {
    let [listed, read] = segment_answers(root, query).await;
    assert_eq!(
        listed.1["outputs"],
        json!([{"name": "flow.md", "bytes": content.len()}]),
        "{query}"
    );
    assert_eq!(read.0, StatusCode::OK, "{query}: {}", read.1);
    assert_eq!(read.1["content"], content, "{query}");
}

#[tokio::test]
async fn a_segment_key_answers_only_when_it_names_one_folder() {
    let fixture = Fixture::new("segment-outputs");
    let root = &fixture.root;
    let day = root.join("chronicle/20260731");
    let flow = |folder: &str, text: &str| write(&day.join(folder).join("talents/flow.md"), text);
    flow("field/090000_300", "streamed");
    flow("100000_300", "direct");
    flow("phone/110000_300", "phone's");
    flow("110000_300", "the day's");
    flow("phone/120000_300", "plain");
    flow("phone/120000_300_summary", "named");
    fs::create_dir_all(day.join("field/130000_300")).unwrap();

    assert_both_answer(root, "segment=090000_300", "streamed").await;
    assert_both_answer(root, "segment=100000_300", "direct").await;
    assert_both_answer(root, "segment=100000_300&stream=", "direct").await;

    let bad = StatusCode::BAD_REQUEST;
    let refused = "invalid_request_value";
    let detail = assert_both_refuse(root, "segment=110000_300", bad, refused).await;
    for named in [
        "20260731/110000_300",
        "20260731/phone/110000_300",
        "_default",
    ] {
        assert!(detail.as_str().unwrap().contains(named), "{detail}");
    }
    assert_both_answer(root, "segment=110000_300&stream=phone", "phone's").await;
    assert_both_answer(root, "segment=110000_300&stream=_default", "the day's").await;

    // One stream holds both, so naming it settles nothing. A path does.
    for query in ["segment=120000_300", "segment=120000_300&stream=phone"] {
        let detail = assert_both_refuse(root, query, bad, refused).await;
        assert!(
            detail
                .as_str()
                .unwrap()
                .contains("20260731/phone/120000_300_summary"),
            "{detail}"
        );
    }
    let exact = request(
        root,
        "/app/search/api/read?path=20260731/phone/120000_300_summary/talents/flow.md",
    )
    .await;
    assert_eq!(response_json(exact).await["content"], "named");

    for query in [
        "segment=130000_300",
        "segment=140000_300",
        "segment=090000_300&stream=phone",
        "segment=090000_300&stream=absent",
    ] {
        let [listed, read] = segment_answers(root, query).await;
        assert_eq!(listed.0, StatusCode::OK, "{query}");
        assert_eq!(listed.1["outputs"], json!([]), "{query}");
        assert_eq!(read.0, StatusCode::NOT_FOUND, "{query}");
        assert_eq!(read.1["reason_code"], "file_not_found", "{query}");
    }

    for query in [
        "stream=field",
        "segment=090000_300&stream=..",
        "segment=090000_300&stream=field/090000_300",
        "segment=../field",
    ] {
        assert_both_refuse(root, query, bad, refused).await;
    }
    for query in [
        "path=20260731/field/090000_300/talents/flow.md&stream=field",
        "path=20260731/field/090000_300/talents/flow.md&segment=090000_300&stream=field",
        "path=20260731/field/090000_300/talents/flow.md&idx=0&entry_id=1&stream=field",
    ] {
        let response = request(root, &format!("/app/search/api/read?{query}")).await;
        assert_eq!(response.status(), bad, "{query}");
    }
}

#[cfg(unix)]
#[tokio::test]
async fn a_segment_key_is_not_settled_by_a_partial_or_outside_search() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let fixture = Fixture::new("segment-outputs-unread");
    let root = &fixture.root;
    let day = root.join("chronicle/20260731");
    write(&day.join("field/090000_300/talents/flow.md"), "streamed");
    let outside = Fixture::new("segment-outputs-outside");
    write(&outside.root.join("talents/flow.md"), "not the journal's");
    symlink(&outside.root, day.join("field/100000_300")).unwrap();
    assert_both_refuse(
        root,
        "segment=100000_300",
        StatusCode::BAD_REQUEST,
        "invalid_path",
    )
    .await;

    // The folder that can't be read could hold another match.
    let closed = day.join("phone");
    fs::create_dir_all(&closed).unwrap();
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read_dir(&closed).is_err() {
        let detail = assert_both_refuse(
            root,
            "segment=090000_300",
            StatusCode::INTERNAL_SERVER_ERROR,
            "file_read_failed",
        )
        .await;
        assert!(detail.as_str().unwrap().contains("phone"), "{detail}");
        assert_both_answer(root, "segment=090000_300&stream=field", "streamed").await;
    }
    fs::set_permissions(&closed, fs::Permissions::from_mode(0o755)).unwrap();
}

#[tokio::test]
async fn agents_list_nested_daily_outputs_in_reference_order() {
    let fixture = seeded_journal();
    write(
        &fixture
            .root
            .join("chronicle/20260731/talents/nested/child.md"),
        "child\n",
    );
    write(
        &fixture.root.join("chronicle/20260731/talents/nested.md"),
        "nested\n",
    );
    let response =
        response_json(request(&fixture.root, "/app/search/api/agents?day=20260731").await).await;
    assert_eq!(
        response["daily"],
        json!([
            {"name": "flow.md", "bytes": 35},
            {"name": "nested/child.md", "bytes": 6},
            {"name": "nested.md", "bytes": 7},
        ])
    );
}

#[tokio::test]
async fn day_results_is_absent_while_search_remains_live() {
    let fixture = seeded_journal();
    assert_eq!(
        request(&fixture.root, "/app/search/api/day_results?q=needle")
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    let search =
        response_json(request(&fixture.root, "/app/search/api/search?q=needle").await).await;
    assert!(!search["days"].as_array().expect("days").is_empty());
}

#[tokio::test]
async fn search_document_routes_serve_the_shell_workspace_and_redirect() {
    let fixture = seeded_journal();
    let shell = request(&fixture.root, "/app/search/").await;
    assert_eq!(shell.status(), StatusCode::OK);
    let workspace = request(&fixture.root, "/app/search/workspace").await;
    assert_eq!(workspace.status(), StatusCode::OK);
    let body = String::from_utf8(
        to_bytes(workspace.into_body(), usize::MAX)
            .await
            .expect("body")
            .to_vec(),
    )
    .expect("workspace UTF-8");
    assert!(body.contains("role=\"search\"") && body.contains("/app/search/api/search"));
    let bare = request(&fixture.root, "/app/search").await;
    assert!(bare.status().is_redirection());
    assert_eq!(
        bare.headers()
            .get("location")
            .and_then(|value| value.to_str().ok()),
        Some("/app/search/")
    );
}

#[tokio::test]
async fn session_gate_protects_search_document_routes() {
    for (root, expected_status) in [
        (Fixture::unestablished(), StatusCode::FOUND),
        (Fixture::established(), StatusCode::OK),
        (Fixture::corrupt(), StatusCode::INTERNAL_SERVER_ERROR),
    ] {
        for path in ["/app/search/"] {
            let response = solstone_core_convey_shell::session_gate::apply_layer(
                api_router(root.root.clone()),
                root.root.clone(),
            )
            .oneshot(Request::get(path).body(Body::empty()).expect("request"))
            .await
            .expect("response");
            assert_eq!(response.status(), expected_status, "{path}");
            if expected_status == StatusCode::FOUND {
                assert_eq!(
                    response
                        .headers()
                        .get("location")
                        .and_then(|value| value.to_str().ok()),
                    Some("/init")
                );
            }
        }
    }
}

fn corpus() -> Value {
    serde_json::from_str(include_str!("../../../fixtures/convey_records_corpus.json"))
        .expect("records corpus parses")
}

async fn request(root: &Path, path: &str) -> axum::response::Response {
    api_router(root.to_path_buf())
        .oneshot(Request::get(path).body(Body::empty()).expect("request"))
        .await
        .expect("response")
}

async fn response_json(response: axum::response::Response) -> Value {
    serde_json::from_slice(
        &to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body"),
    )
    .expect("JSON body")
}

fn assert_no_keys(value: &Value, forbidden: &[&str]) {
    match value {
        Value::Object(object) => {
            for (key, value) in object {
                assert!(!forbidden.contains(&key.as_str()), "unexpected field {key}");
                assert_no_keys(value, forbidden);
            }
        }
        Value::Array(values) => values
            .iter()
            .for_each(|value| assert_no_keys(value, forbidden)),
        _ => {}
    }
}

struct Fixture {
    root: PathBuf,
}

impl Fixture {
    fn unestablished() -> Self {
        Self::new("unestablished")
    }
    fn established() -> Self {
        let fixture = Self::new("established");
        write(
            &fixture.root.join("config/journal.json"),
            r#"{"setup":{"completed_at":1}}"#,
        );
        let connection = open_index(&fixture.root).expect("empty index opens");
        insert(&connection, "needle", "20260731", "flow", "field", 0);
        connection
            .execute(
                "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'complete', 0, 1)",
                [],
            )
            .expect("complete state");
        fixture
    }
    fn corrupt() -> Self {
        let fixture = Self::new("corrupt");
        write(&fixture.root.join("config/journal.json"), "not json");
        fixture
    }
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "solstone-records-web-{name}-{}-{}",
            std::process::id(),
            SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&root).expect("root creates");
        Self { root }
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

fn seeded_journal() -> Fixture {
    let fixture = Fixture::established();
    write(&fixture.root.join("config/journal.json"), &json!({"setup":{"completed_at":1}, "identity":{"preferred":"Corpus Owner", "name":"Corpus Owner", "timezone":"UTC"}, "agent":{"name":"Corpus Assistant"}}).to_string());
    write(
        &fixture.root.join("config/chat.json"),
        r#"{"thinking_surfaces":"on_tap"}"#,
    );
    write(
        &fixture.root.join("facets/work/facet.json"),
        r##"{"title":"Work","color":"#336699","emoji":"🧪"}"##,
    );
    let today = today_day();
    let base = jiff::tz::Offset::UTC
        .to_timestamp(
            solstone_core_time::parse_day(&today)
                .expect("today")
                .at(9, 0, 0, 0),
        )
        .expect("time")
        .as_millisecond();
    let events = [
        json!({"kind":"owner_message","ts":base,"text":"Please summarize the seeded record.","app":"chat","path":format!("/app/chat/{today}"),"facet":"work"}),
        json!({"kind":"sol_chat_request","ts":base+1000,"request_id":"seeded-threaded-request","summary":"Offer a seeded follow-up.","message":"A seeded request is ready.","category":"follow_up","dedupe":"seeded-threaded","dedupe_window":"24h","since_ts":base,"trigger_talent":"flow"}),
        json!({"kind":"sol_message","ts":base+2000,"use_id":"seeded-sol-use","text":"Here is the seeded response.","notes":"Seeded notes.","requested_target":null,"requested_task":null}),
        json!({"kind":"sol_chat_request_superseded","ts":base+3000,"request_id":"seeded-threaded-request","replaced_by":"seeded-unresolved-request"}),
        json!({"kind":"owner_chat_open","ts":base+4000,"request_id":"seeded-unresolved-request","surface":"chat"}),
        json!({"kind":"talent_queued","ts":base+5000,"use_id":"seeded-talent-use","name":"flow","task":"Inspect seeded records","queued_at":base+5000,"chat_use_id":"seeded-sol-use","ask":"Inspect seeded records","context":"seed corpus","location":"chat"}),
        json!({"kind":"talent_spawned","ts":base+6000,"use_id":"seeded-talent-use","name":"flow","task":"Inspect seeded records","started_at":base+6000}),
        json!({"kind":"talent_finished","ts":base+7000,"use_id":"seeded-talent-use","name":"flow","summary":"Seeded inspection completed."}),
        json!({"kind":"sol_chat_request","ts":base+8000,"request_id":"seeded-unresolved-request","summary":"An unresolved seeded request.","message":"Please open this unresolved request.","category":"follow_up","dedupe":"seeded-unresolved","dedupe_window":"24h","since_ts":base+7000,"trigger_talent":"flow"}),
    ]
    .iter()
    .map(serde_json::to_string)
    .collect::<Result<Vec<_>, _>>()
    .expect("events")
    .join("\n")
        + "\n";
    write(
        &fixture
            .root
            .join(format!("chronicle/{today}/chat/090000_300/chat.jsonl")),
        &events,
    );
    write(
        &fixture
            .root
            .join("chronicle/20260731/chat/140000_300/chat.jsonl"),
        "{\"kind\":\"owner_message\",\"ts\":1785476400000,\"text\":\"Historical seeded chat.\",\"app\":\"chat\",\"path\":\"/app/chat/20260731\",\"facet\":\"work\"}\n{\"kind\":\"sol_message\",\"ts\":1785476401000,\"use_id\":\"seeded-historical-use\",\"text\":\"Historical seeded response.\",\"notes\":\"\",\"requested_target\":null,\"requested_task\":null}\n",
    );
    write(
        &fixture
            .root
            .join("chronicle/20260916/chat/090000_300/chat.jsonl"),
        "{ invalid json\n",
    );
    write(
        &fixture.root.join("chronicle/20260731/talents/flow.md"),
        "# Daily flow\n\nSeeded daily output.\n",
    );
    write(
        &fixture
            .root
            .join("chronicle/20260731/field/090000_300/talents/flow.md"),
        "# Segment flow\n\nSeeded segment output.\n",
    );
    seed_index(&fixture.root);
    fixture
}

fn seed_index(root: &Path) {
    let connection = open_index(root).expect("index opens");
    for (content, day, agent, stream, index) in [
        ("needle result", "20260731", "flow", "field", 0),
        (
            "yesterday's meeting needle",
            "20260715",
            "meetings",
            "field",
            1,
        ),
        (
            "locale-probe captures a deterministic day",
            "20260731",
            "flow",
            "field",
            2,
        ),
        ("O'Brien and dogs", "20260731", "flow", "field", 3),
        (
            "nebula appears after relaxed matching",
            "20260801",
            "flow",
            "field",
            4,
        ),
    ] {
        insert(&connection, content, day, agent, stream, index);
    }
    connection.execute("REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'complete', 0, 5)", []).expect("complete state");
}

fn insert(
    connection: &Connection,
    content: &str,
    day: &str,
    agent: &str,
    stream: &str,
    index: i64,
) {
    connection.execute("INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?1, ?2, ?3, 'work', ?4, ?5, ?6, 'morning')", params![content, format!("{day}/{stream}/seed.md"), day, agent, stream, index]).expect("chunk inserts");
}

fn insert_with_path(
    connection: &Connection,
    content: &str,
    day: &str,
    agent: &str,
    stream: &str,
    path: &str,
    index: i64,
) {
    connection.execute("INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) VALUES (?1, ?2, ?3, 'work', ?4, ?5, ?6, 'morning')", params![content, path, day, agent, stream, index]).expect("chunk inserts");
}

fn write(path: &Path, source: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("parent creates");
    fs::write(path, source).expect("file writes");
}
/// Today in the seeded journal's configured zone, UTC.
fn today_day() -> String {
    solstone_core_time::day_key(
        jiff::Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date(),
    )
}

#[tokio::test]
async fn matched_entry_read_keeps_large_source_bounded_and_checks_reference() {
    let fixture = seeded_journal();
    let result =
        response_json(request(&fixture.root, "/app/search/api/search?q=needle").await).await;
    let hit = &result["days"][0]["results"][0];
    let path = hit["path"].as_str().unwrap();
    write(
        &fixture.root.join("chronicle").join(path),
        &"x".repeat(20000),
    );
    let query = format!(
        "/app/search/api/entry?path={path}&idx={}&entry_id={}",
        hit["idx"], hit["entry_id"]
    );
    let response = request(&fixture.root, &query).await;
    assert_eq!(response.status(), StatusCode::OK);
    let content = response_json(response).await;
    assert!(content["content"].as_str().unwrap().contains("needle"));
    let read_query = query.replace("/api/entry?", "/api/read?");
    let read_response = request(&fixture.root, &read_query).await;
    assert_eq!(read_response.status(), StatusCode::OK);
    assert_eq!(response_json(read_response).await, content);
    for invalid in [
        format!("/app/search/api/read?path={path}&idx={}", hit["idx"]),
        format!(
            "/app/search/api/read?path={path}&entry_id={}",
            hit["entry_id"]
        ),
        format!(
            "/app/search/api/read?idx={}&entry_id={}",
            hit["idx"], hit["entry_id"]
        ),
        format!("{read_query}&agent=pulse"),
        format!("{read_query}&day=20260731"),
        format!("{read_query}&segment=120000_300"),
        format!("{read_query}&max_bytes=0"),
        format!("/app/search/api/read?path={path}&idx=-1&entry_id=1"),
        format!("/app/search/api/read?path={path}&idx=0&entry_id=0"),
    ] {
        assert_eq!(
            request(&fixture.root, &invalid).await.status(),
            StatusCode::BAD_REQUEST,
            "{invalid}"
        );
    }
    assert_eq!(
        request(
            &fixture.root,
            &read_query.replace("entry_id=", "entry_id=999")
        )
        .await
        .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&fixture.root, &format!("/app/search/api/read?path={path}"))
            .await
            .status(),
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        request(&fixture.root, &query.replace("entry_id=", "entry_id=999"))
            .await
            .status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(
            &fixture.root,
            "/app/search/api/entry?path=x&idx=-1&entry_id=1"
        )
        .await
        .status(),
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test]
async fn reflection_search_hit_includes_week_url_when_page_exists() {
    let fixture = seeded_journal();
    let conn = open_index(&fixture.root).expect("index");
    let weekly_dir = fixture.root.join("reflections/weekly");
    fs::create_dir_all(&weekly_dir).expect("weekly dir");
    fs::write(
        weekly_dir.join("20260809.json"),
        r#"{
            "version": 1,
            "week": {
                "start": "20260809",
                "end": "20260815"
            },
            "days": [
                {"day": "20260809", "state": "nothing_shared"},
                {"day": "20260810", "state": "memory", "memory_id": "mem_1"},
                {"day": "20260811", "state": "nothing_shared"},
                {"day": "20260812", "state": "nothing_shared"},
                {"day": "20260813", "state": "nothing_shared"},
                {"day": "20260814", "state": "nothing_shared"},
                {"day": "20260815", "state": "nothing_shared"}
            ],
            "memories": [
                {
                    "id": "mem_1",
                    "key": "mem_key_1",
                    "day": "20260810",
                    "text": "Weekly memory test.",
                    "source": {
                        "kind": "briefing",
                        "uri": "chronicle/20260810/briefing.json",
                        "briefing_day": "20260810",
                        "refs": []
                    }
                }
            ]
        }"#,
    )
    .expect("write weekly json");
    for (page, text) in [
        ("20260809.md", "valid weekly needle"),
        ("20260105.md", "missing json weekly needle"),
    ] {
        fs::write(weekly_dir.join(page), text).expect("write weekly page");
    }

    // Case 1: weekly path with valid json -> has week_url
    insert_with_path(
        &conn,
        "valid weekly needle",
        "20260809",
        "reflection",
        "weekly",
        "reflections/weekly/20260809.md",
        10,
    );

    // Case 2: non-weekly reflection path -> absent
    insert_with_path(
        &conn,
        "daily reflection needle",
        "20260810",
        "reflection",
        "daily",
        "reflections/daily/20260810.md",
        11,
    );

    // Case 3: weekly path without json -> absent
    insert_with_path(
        &conn,
        "missing json weekly needle",
        "20260105",
        "reflection",
        "weekly",
        "reflections/weekly/20260105.md",
        12,
    );

    // Case 4: ordinary flow hit -> absent
    insert_with_path(
        &conn,
        "flow agent needle",
        "20260810",
        "flow",
        "field",
        "chronicle/20260810/field/flow.md",
        13,
    );

    let res1 = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=valid+weekly+needle",
        )
        .await,
    )
    .await;
    let hit1 = &res1["days"][0]["results"][0];
    assert_eq!(hit1["agent"], "reflection");
    assert_eq!(hit1["week_url"], "/app/home/week/20260809");

    let res2 = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=daily+reflection+needle",
        )
        .await,
    )
    .await;
    let hit2 = &res2["days"][0]["results"][0];
    assert_eq!(hit2["agent"], "reflection");
    assert!(hit2.get("week_url").is_none());

    let res3 = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=missing+json+weekly+needle",
        )
        .await,
    )
    .await;
    let hit3 = &res3["days"][0]["results"][0];
    assert_eq!(hit3["agent"], "reflection");
    assert!(hit3.get("week_url").is_none());

    let res4 =
        response_json(request(&fixture.root, "/app/search/api/search?q=flow+agent+needle").await)
            .await;
    let hit4 = &res4["days"][0]["results"][0];
    assert_eq!(hit4["agent"], "flow");
    assert!(hit4.get("week_url").is_none());
}

#[tokio::test]
async fn owner_search_shows_what_a_moment_says_twice_once_and_counts_it_once() {
    let fixture = Fixture::established();
    let connection = open_index(&fixture.root).unwrap();
    let add = |day: &str, key: &str, file: &str, content: &str, index: i64| {
        let path = format!("chronicle/{day}/field/{key}/talents/{file}.md");
        insert_with_path(&connection, content, day, file, "field", &path, index);
    };
    add(
        "20260801",
        "101300_300",
        "flow",
        "The kestrel nests by the mill.",
        0,
    );
    add(
        "20260801",
        "101300_300",
        "recap",
        "the kestrel nests by the mill",
        0,
    );
    add(
        "20260801",
        "141300_300",
        "flow",
        "The kestrel nests by the mill.",
        0,
    );
    let search = |params: &'static str| {
        let uri = format!("/app/search/api/search?q=kestrel{params}");
        let root = fixture.root.clone();
        async move { response_json(request(&root, &uri).await).await }
    };
    let counts = |body: &Value| {
        let days = body["days"].as_array().unwrap();
        let day = days.iter().find(|day| day["day"] == "20260801").unwrap();
        assert_eq!(day["showing"], day["results"].as_array().unwrap().len());
        [&body["total"], &day["total"], &day["showing"]].map(|count| count.as_u64().unwrap())
    };
    // The afternoon's is the morning's again, listed on it as another time.
    assert_eq!(counts(&search("&owner_view=true").await), [1, 1, 1]);
    // Other callers get every entry as it is.
    assert_eq!(counts(&search("").await), [3, 3, 3]);

    // Whichever output of the moment is the one shown, it has the other time.
    add(
        "20260802",
        "101300_300",
        "recap",
        "The kestrel nests by the mill.",
        0,
    );
    add(
        "20260802",
        "101300_300",
        "flow",
        "The kestrel nests by the mill.",
        0,
    );
    add(
        "20260802",
        "141300_300",
        "flow",
        "The kestrel nests by the mill.",
        0,
    );
    let body = search("&owner_view=true&day_from=20260802&day_to=20260802").await;
    let day = &body["days"][0];
    assert_eq!((&day["total"], &day["showing"]), (&json!(1), &json!(1)));
    assert_eq!(day["results"][0]["also"][0]["time"], "14:13:00", "{body}");

    // With more days than one page holds, the count at the top is of them all.
    for day in 1..=20 {
        let day = format!("202607{day:02}");
        add(&day, "101300_300", "flow", "A kestrel again.", 0);
    }
    assert_eq!(counts(&search("&owner_view=true").await), [26, 1, 1]);
    assert_eq!(counts(&search("").await), [26, 3, 3]);
}

#[tokio::test]
async fn owner_search_cites_the_current_message_and_utf8_offset() {
    let fixture = Fixture::new("message-passage");
    let file = fixture
        .root
        .join("chronicle/20260731/import.claude/101300_300/conversation_transcript.jsonl");
    let source = concat!(
        "{\"model\":\"test\"}\n",
        "{\"start\":\"00:00:00\",\"text\":\"\"}\n",
        "{\"start\":\"00:00:01\",\"speaker\":\"Ari\",\"text\":\"café kestrel\"}\n",
    );
    let prefix = format!("kestrelette {}café ", "first paragraph ".repeat(7000));
    let body = format!("{prefix}kestrel");
    let source = source.replace("café kestrel", &body);
    write(&file, &source);
    solstone_core_indexer_store::scan::scan_journal(&fixture.root, true).unwrap();
    let search = || async {
        response_json(
            request(
                &fixture.root,
                "/app/search/api/search?q=kestrel&owner_view=true",
            )
            .await,
        )
        .await
    };
    let data = search().await;
    let hit = &data["days"][0]["results"][0];
    assert_eq!(
        hit["conversation_item"]["content_kind"], "messages",
        "{data}"
    );
    assert_eq!(hit["message"]["offset"], prefix.len());
    assert_eq!(hit["message"]["author"], "Ari");
    assert!(
        hit["text"]
            .as_str()
            .unwrap()
            .contains("<strong>kestrel</strong>")
    );
    assert_eq!(
        hit["message"]["turn_id"],
        solstone_core_format::content::conversation::turn_id(
            "conversation_transcript.jsonl",
            1,
            &body
        )
    );
    assert!(hit["message"].get("sent_at").is_none());
    let normal =
        response_json(request(&fixture.root, "/app/search/api/search?q=kestrel").await).await;
    assert!(normal["days"][0]["results"][0].get("message").is_none());
    write(&file, &source.replace("kestrel", "different words"));
    let stale = search().await;
    assert!(stale["days"][0]["results"][0].get("message").is_none());
}

#[tokio::test]
async fn owner_search_cites_each_coding_session_beside_a_recording() {
    let fixture = Fixture::new("coding-passage");
    let segment = fixture.root.join("chronicle/20260731/laptop/101300_300");
    let turn = |text: &str| {
        format!(
            "{}\n{}\n",
            json!({"source": "coding"}),
            json!({"start": "10:13:00", "speaker": "You", "is_owner": true, "text": text}),
        )
    };
    let files = [
        ("claude_code_transcript.jsonl", "rename the kestrel module"),
        ("codex_transcript.jsonl", "café: tune the kestrel parser"),
    ];
    for (file, text) in files {
        write(&segment.join(file), &turn(text));
    }
    write(
        &segment.join("audio.jsonl"),
        "{\"model\":\"test\"}\n{\"start\":\"10:13:05\",\"text\":\"a kestrel outside\"}\n",
    );
    solstone_core_indexer_store::scan::scan_journal(&fixture.root, true).unwrap();
    let found = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=kestrel&owner_view=true",
        )
        .await,
    )
    .await;
    let cited = found["days"][0]["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| {
            let path = hit["path"].as_str().unwrap();
            (path.rsplit('/').next().unwrap(), &hit["message"])
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(cited.len(), 3, "{cited:?}");
    assert!(cited["audio.jsonl"].is_null(), "{cited:?}");
    for (file, text) in files {
        assert_eq!(cited[file]["file"], file);
        assert_eq!(cited[file]["offset"], text.find("kestrel").unwrap());
        assert_eq!(
            cited[file]["turn_id"],
            solstone_core_format::content::conversation::turn_id(file, 0, text)
        );
    }
}

#[tokio::test]
async fn selected_email_fixture_locates_second_paragraph_byte_offset_and_metadata() {
    let fixture = Fixture::new("selected-email-search");
    let file = fixture
        .root
        .join("chronicle/20260731/import.email/101600_300/conversation_transcript.jsonl");
    let header = serde_json::json!({
        "source": "email",
        "provider": "gmail",
        "first_sent_at": "2026-07-31T17:16:00Z",
        "last_sent_at": "2026-07-31T17:16:00Z",
        "email_schema": 1
    });
    let row = serde_json::json!({
        "start": "10:16:00",
        "source_ms": 1785518160000_i64,
        "sent_at": "2026-07-31T10:16:00-07:00",
        "speaker": "Robin",
        "is_owner": true,
        "to": ["Casey"],
        "cc": ["Lee"],
        "subject": null,
        "text": "Yes, the afternoon works.\n\nI've attached the revised agenda.",
        "reply_to": {
            "author": "Casey",
            "sent_at": "2026-07-30T16:20:00-07:00",
            "text": "Could we meet on Thursday afternoon?",
            "truncated": true
        },
        "truncated": false,
        "attachments": [
            { "name": "agenda.pdf", "item_ref": "fixture-document-01" },
            { "name": "site-photo.jpg" }
        ],
        "email": { "provider": "gmail", "key": "gm:1" }
    });
    write(&file, &format!("{header}\n{row}\n"));
    solstone_core_indexer_store::scan::scan_journal(&fixture.root, true).unwrap();

    let data = response_json(
        request(
            &fixture.root,
            "/app/search/api/search?q=attached&owner_view=true",
        )
        .await,
    )
    .await;
    let hit = &data["days"][0]["results"][0];
    assert_eq!(
        hit["conversation_item"]["content_kind"], "messages",
        "{data}"
    );
    assert_eq!(hit["conversation_item"]["source"], "email", "{data}");
    assert_eq!(hit["conversation_item"]["turn_count"], 1, "{data}");
    // "I've " is 5 bytes after byte 27 -> "attached" starts at byte 32 in row["text"].
    let expected_offset = "Yes, the afternoon works.\n\nI've ".len();
    assert_eq!(hit["message"]["offset"], expected_offset, "{data}");
    assert_eq!(hit["message"]["is_owner"], true);
    assert_eq!(hit["message"]["to"], serde_json::json!(["Casey"]));
    assert_eq!(hit["message"]["cc"], serde_json::json!(["Lee"]));
    assert_eq!(hit["message"]["reply_to"]["truncated"], true);
    assert_eq!(hit["message"]["attachments"][0]["name"], "agenda.pdf");
    assert_eq!(hit["message"]["attachments"][1]["name"], "site-photo.jpg");
}

#[tokio::test]
async fn search_says_it_is_rebuilding_only_while_a_full_pass_works_through_an_unfinished_index() {
    use solstone_core_indexer_todo::{Token, enqueue_token, read_entry, rewrite, root};
    let fixture = Fixture::new("rebuilding-line");
    write(
        &fixture.root.join("config/journal.json"),
        r#"{"setup":{"completed_at":1}}"#,
    );
    let note = fixture.root.join("chronicle/20260731/talents/note.md");
    write(&note, "# Note\n\nthe kestrel launch الشركة\n");
    solstone_core_indexer_store::scan::scan_journal(&fixture.root, true).expect("scan");
    let search = || async {
        response_json(request(&fixture.root, "/app/search/api/search?q=kestrel").await).await
    };
    assert!(search().await.get("rebuilding").is_none());

    let arabic = || async {
        // الشركة, as typed, is also available through the base index.
        response_json(
            request(
                &fixture.root,
                "/app/search/api/search?q=%D8%A7%D9%84%D8%B4%D8%B1%D9%83%D8%A9",
            )
            .await,
        )
        .await
    };
    let db = open_index(&fixture.root).unwrap();
    db.execute_batch("DELETE FROM arabic_chunks; UPDATE word_search_state SET cursor=9223372036854775807, legacy_complete=1;").unwrap();
    drop(db);
    assert!(arabic().await.get("rebuilding").is_none());

    // A full pass over a finished index, as a small merge queues: no line.
    enqueue_token(&fixture.root, Token::ScanFull).unwrap();
    assert!(search().await.get("rebuilding").is_none());

    let body = arabic().await;
    assert_eq!(body["total"], 1);
    assert_eq!(body["rebuilding"], true);

    // An unfinished index with its full pass still queued.
    solstone_core_indexer_store::db::reset_index(&fixture.root).expect("reset");
    solstone_core_indexer_store::scan::rescan_file(&fixture.root, &note).expect("rescan");
    let body = search().await;
    assert_eq!(body["rebuilding"], true);
    assert_eq!(body["total"], 1);

    // The pass keeps failing: Health says so, and search stops promising.
    let token = std::fs::read_dir(root(&fixture.root))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            read_entry(path, false)
                .ok()
                .flatten()
                .is_some_and(|entry| entry.key == Token::ScanFull.key())
        })
        .unwrap();
    let mut entry = read_entry(&token, false).unwrap().unwrap();
    entry.attempts = 3;
    rewrite(&token, &entry).unwrap();
    assert!(arabic().await.get("rebuilding").is_none());
    assert!(search().await.get("rebuilding").is_none());

    // The pass is gone, though a file that always fails left the build unfinished.
    std::fs::remove_file(&token).unwrap();
    assert!(search().await.get("rebuilding").is_none());
}

#[tokio::test]
async fn a_result_opened_after_its_file_was_indexed_again_reads_and_is_marked() {
    let fixture = Fixture::new("reindexed-entry");
    write(
        &fixture.root.join("config/journal.json"),
        r#"{"setup":{"completed_at":1}}"#,
    );
    let note = fixture.root.join("chronicle/20260731/talents/note.md");
    write(&note, "# Note\n\nthe kestrel launch\n");
    solstone_core_indexer_store::scan::scan_journal(&fixture.root, true).expect("scan");
    let result =
        response_json(request(&fixture.root, "/app/search/api/search?q=kestrel").await).await;
    let hit = &result["days"][0]["results"][0];
    let query = format!(
        "/app/search/api/entry?path={}&idx={}&entry_id={}",
        hit["path"].as_str().unwrap(),
        hit["idx"],
        hit["entry_id"]
    );
    let other = fixture.root.join("chronicle/20260731/talents/other.md");
    write(&other, "# Other\n\nunrelated\n");
    solstone_core_indexer_store::scan::rescan_file(&fixture.root, &other).expect("index other");
    write(&note, "# Note\n\nthe kestrel review\n");
    solstone_core_indexer_store::scan::rescan_file(&fixture.root, &note).expect("index again");

    let response = request(&fixture.root, &query).await;
    assert_eq!(response.status(), StatusCode::OK);
    let entry = response_json(response).await;
    assert!(
        entry["content"]
            .as_str()
            .unwrap()
            .contains("kestrel review")
    );
    assert_eq!(entry["reindexed_since_search"], json!(true));
}
