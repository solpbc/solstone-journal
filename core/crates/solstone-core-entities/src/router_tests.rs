// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::http::Request;
use rusqlite::Connection;
use serde_json::{Value, json};
use solstone_core_convey_http::identity::{AccessBasis, Carrier};
use solstone_core_convey_http::window_catalog;
use solstone_core_entity::{AmbiguityObservation, record_ambiguity_observation};
use solstone_core_indexer_store::{db::db_path, scan::scan_journal};
use tower::ServiceExt;

// Criterion 3 named correctness pins:
// - read: `journal_entity_reads_identity`
// - mutation: `update_description_updates_attached_entity`
// - ambiguity operation: `resolve_ambiguity_resolves_facet_scoped_choice`
// - resolution door: `resolve_exact_match_is_read_only`
// - second store-touching route: `detect_resolves_a_slug_variant_to_the_canonical_name`

static NEXT: AtomicU64 = AtomicU64::new(0);
struct Journal(PathBuf);
impl Journal {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "entities-routes-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&p).unwrap();
        Self(p)
    }
    fn path(&self) -> &Path {
        &self.0
    }
}
impl Drop for Journal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn write(root: &Path, relative: &str, value: Value) {
    let p = root.join(relative);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(p, serde_json::to_vec(&value).unwrap()).unwrap();
}
fn write_raw(root: &Path, relative: &str, value: &[u8]) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, value).unwrap();
}
fn seed_entity(root: &Path, id: &str, name: &str) {
    write(
        root,
        &format!("entities/{id}/entity.json"),
        json!({"id":id,"name":name,"type":"Person"}),
    );
}
fn seed_facet_entity(root: &Path, facet: &str, id: &str) {
    write(
        root,
        &format!("facets/{facet}/entities/{id}/entity.json"),
        json!({"entity_id":id}),
    );
}

fn seed_search_entity(root: &Path, id: &str, name: &str, entity_type: &str, aka: &[&str]) {
    write(
        root,
        &format!("entities/{id}/entity.json"),
        json!({"id":id,"name":name,"type":entity_type,"aka":aka}),
    );
}

fn seed_search_facet(root: &Path, facet: &str, id: &str, description: &str, tags: &[&str]) {
    write(
        root,
        &format!("facets/{facet}/facet.json"),
        json!({"title":facet}),
    );
    write(
        root,
        &format!("facets/{facet}/entities/{id}/entity.json"),
        json!({"entity_id":id,"description":description,"tags":tags,"last_seen":"20260105"}),
    );
}

fn seed_search_detected(root: &Path, facet: &str, day: &str, rows: &[Value]) {
    let contents = rows
        .iter()
        .map(|row| serde_json::to_string(row).unwrap() + "\n")
        .collect::<String>();
    write_raw(
        root,
        &format!("facets/{facet}/entities/{day}.jsonl"),
        contents.as_bytes(),
    );
}

fn scan_search_journal(root: &Path) {
    scan_journal(root, true).expect("scan search journal");
}

fn set_search_index_building(root: &Path) {
    let connection = Connection::open(db_path(root)).expect("open search index");
    connection
        .execute(
            "UPDATE index_build_state SET state='building' WHERE id=1",
            [],
        )
        .expect("mark search index building");
}

fn search_item_ids(body: &Value) -> Vec<&str> {
    body["items"]
        .as_array()
        .expect("search items")
        .iter()
        .map(|item| item["entity_id"].as_str().expect("entity id"))
        .collect()
}
fn seed_divergent(root: &Path, relationship: Value, identity: Value) {
    write(root, "entities/dir-b/entity.json", identity);
    write(root, "facets/work/entities/rel-c/entity.json", relationship);
}
fn seed_divergent_observation(root: &Path) {
    write_raw(
        root,
        "facets/work/entities/rel-c/observations.jsonl",
        br#"{"id":1,"content":"seen","source_day":"20260810"}
"#,
    );
}
fn divergent_identity() -> Value {
    json!({"id":"id-a","name":"Ada Lovelace","type":"Person"})
}
fn seed_facet_candidate(root: &Path, name_key: &str, name: &str, status: &str) {
    write(
        root,
        "facets/review-candidates.jsonl",
        json!({"name_key":name_key,"name":name,"status":status,"count":1}),
    );
}
async fn call(root: &Path, uri: &str) -> (u16, Value) {
    let mut request = Request::get(uri).body(Body::empty()).unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn post(root: &Path, uri: &str, body: Value) -> (u16, Value) {
    let mut request = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn post_with_access(
    root: &Path,
    uri: &str,
    body: Value,
    access: AccessBasis,
) -> (u16, Value) {
    let mut request = Request::post(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(access);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn post_without_body(root: &Path, uri: &str) -> (u16, Value) {
    let mut request = Request::post(uri).body(Body::empty()).unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn put(root: &Path, uri: &str, body: Value) -> (u16, Value) {
    let mut request = Request::put(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn put_without_body(root: &Path, uri: &str) -> (u16, Value) {
    let mut request = Request::put(uri).body(Body::empty()).unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn delete(root: &Path, uri: &str) -> (u16, Value) {
    let mut request = Request::delete(uri).body(Body::empty()).unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}
async fn delete_json(root: &Path, uri: &str, body: Value) -> (u16, Value) {
    let mut request = Request::delete(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

async fn delete_json_status(root: &Path, uri: &str, body: Value) -> (u16, Vec<u8>) {
    let mut request = Request::delete(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    request.extensions_mut().insert(AccessBasis::Localhost);
    let response = crate::router(root).oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, bytes.to_vec())
}

async fn request_without_access_basis(
    router: &axum::Router,
    method: &str,
    uri: &str,
    body: &str,
) -> (u16, String) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    let response = router.clone().oneshot(request).await.unwrap();
    let status = response.status().as_u16();
    let body = String::from_utf8(
        to_bytes(response.into_body(), usize::MAX)
            .await
            .unwrap()
            .to_vec(),
    )
    .unwrap();
    (status, body)
}

async fn response_value(response: axum::response::Response) -> (u16, Value) {
    let status = response.status().as_u16();
    let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (status, serde_json::from_slice(&bytes).unwrap())
}

/// Assert an oracle refusal at the call site that is named in the failure
/// message.  Keeping the source-site label next to every assertion makes the
/// criterion-4 matrix reviewable without relying on a test name alone.
fn assert_oracle_refusal(site: &str, actual: (u16, Value), code: &str, status: u16) {
    let (actual_status, body) = actual;
    assert_eq!(actual_status, status, "{site}: status");
    assert_eq!(body["reason_code"], code, "{site}: reason code");
}

fn assert_success_envelope(route: &str, body: &Value, expected: &Value) {
    assert_eq!(
        body["success"],
        json!(true),
        "{route}: missing success envelope"
    );
    for (key, value) in expected.as_object().expect("{route}: expected object") {
        assert_eq!(body[key], *value, "{route}: {key}");
    }
}

fn assert_no_success_envelope(route: &str, body: &Value) {
    assert!(
        body.get("success").is_none(),
        "{route}: unexpected success envelope"
    );
}

#[tokio::test]
async fn index_plate_routes_validate_pagination_before_search_index_checks() {
    let journal = Journal::new();
    for route in ["network", "history", "overview"] {
        assert_oracle_refusal(
            &format!("index_plate:{route}:invalid-limit"),
            call(
                journal.path(),
                &format!("/app/entities/api/{route}?limit=not-an-integer"),
            )
            .await,
            "invalid_request_value",
            400,
        );
    }
    assert_oracle_refusal(
        "index_plate:network:valid-limit",
        call(journal.path(), "/app/entities/api/network?limit=7").await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "index_plate:history:valid-limit",
        call(journal.path(), "/app/entities/api/history?limit=7").await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "index_plate:overview:valid-limit",
        call(journal.path(), "/app/entities/api/overview?limit=7").await,
        "edge_index_unavailable",
        503,
    );

    assert_oracle_refusal(
        "index_plate:search:bad-limit-falls-back",
        call(
            journal.path(),
            "/app/entities/api/search?limit=not-an-integer",
        )
        .await,
        "entity_search_index_unavailable",
        503,
    );
}

#[tokio::test]
async fn entity_search_combines_index_agents_and_applies_filters() {
    let journal = Journal::new();
    seed_search_entity(
        journal.path(),
        "ada",
        "Ada Lovelace",
        "Person",
        &["Enchantress"],
    );
    seed_search_entity(journal.path(), "dora", "Dora", "Person", &[]);
    seed_search_facet(
        journal.path(),
        "work",
        "ada",
        "Solves complexity puzzles",
        &["compiler"],
    );
    seed_search_facet(
        journal.path(),
        "personal",
        "ada",
        "Keeps poetry notes",
        &["poetry"],
    );
    seed_search_facet(
        journal.path(),
        "work",
        "dora",
        "Tracks exploration",
        &["field"],
    );
    seed_search_detected(
        journal.path(),
        "work",
        "20260105",
        &[json!({"type":"Person","name":"Dora","description":"nightwatch mention"})],
    );
    scan_search_journal(journal.path());

    for query in ["Ada", "Enchantress", "complexity", "compiler"] {
        let (status, body) = call(
            journal.path(),
            &format!("/app/entities/api/search?query={query}"),
        )
        .await;
        assert_eq!(status, 200, "{query}");
        assert_eq!(search_item_ids(&body), vec!["ada"], "{query}");
    }
    let (status, detected) =
        call(journal.path(), "/app/entities/api/search?query=nightwatch").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&detected), vec!["dora"]);

    let (status, deduplicated) = call(journal.path(), "/app/entities/api/search?query=Dora").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&deduplicated), vec!["dora"]);

    let (status, filtered) = call(
        journal.path(),
        "/app/entities/api/search?query=Ada&type=Person&facet=work",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&filtered), vec!["ada"]);
    assert_eq!(
        filtered["items"][0]["description"],
        "Solves complexity puzzles"
    );
    assert_eq!(filtered["items"][0]["facets"], json!(["work"]));

    let (status, since) = call(
        journal.path(),
        "/app/entities/api/search?type=Person&facet=work&since=20260105",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&since), vec!["dora"]);

    let (status, uppercase_facet_since) = call(
        journal.path(),
        "/app/entities/api/search?type=Person&facet=WORK&since=20260105",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(uppercase_facet_since, since);
}

#[tokio::test]
async fn entity_search_finds_an_entity_by_its_label() {
    let j = Journal::new();
    for (id, name, label) in [
        ("ada", "Ada", Some("sister")),
        ("bo", "Bo", None),
        ("cy", "Cy", None),
        ("sol", "Sol", Some("sister")),
    ] {
        let mut identity = json!({"id": id, "name": name, "type": "Person"});
        if let Some(label) = label {
            identity["label"] = json!({"text": label, "set_by": "owner", "at": 1});
        }
        if id == "sol" {
            identity["is_principal"] = json!(true);
        }
        write(j.path(), &format!("entities/{id}/entity.json"), identity);
    }
    seed_search_facet(j.path(), "work", "cy", "Ada's sister", &[]);
    scan_search_journal(j.path());
    // Written since that scan, so the index doesn't have it yet.
    let label = json!({"text": "Step sister", "set_by": "owner", "at": 2});
    let bo = json!({"id": "bo", "name": "Bo", "type": "Person", "label": label});
    write(j.path(), "entities/bo/entity.json", bo);

    // The label itself, then what the index finds, then longer labels. The
    // owner's own entity has no label.
    let (status, body) = call(j.path(), "/app/entities/api/search?query=SISTER").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&body), ["ada", "cy", "bo"]);
    assert_eq!(body["items"][0]["label"], "sister");
    assert!(body["items"][1].get("label").is_none());

    let (_, first) = call(j.path(), "/app/entities/api/search?query=sister&limit=1").await;
    assert_eq!(search_item_ids(&first), ["ada"]);
    let (_, tools) = call(j.path(), "/app/entities/api/search?query=sister&type=Tool").await;
    assert_eq!(tools, json!({"items": []}));
    let (_, work) = call(j.path(), "/app/entities/api/search?query=sister&facet=work").await;
    assert_eq!(search_item_ids(&work), ["cy"]);
}

#[tokio::test]
async fn entity_search_excludes_truthy_detached_facet_relationships() {
    let journal = Journal::new();
    seed_search_entity(journal.path(), "ada", "Ada", "Person", &[]);
    seed_search_facet(
        journal.path(),
        "work",
        "ada",
        "detachedrelationship",
        &["detachedtag"],
    );
    write(
        journal.path(),
        "facets/work/entities/ada/entity.json",
        json!({
            "entity_id":"ada",
            "description":"detachedrelationship",
            "tags":["detachedtag"],
            "last_seen":"20260105",
            "detached":"yes",
        }),
    );
    scan_search_journal(journal.path());

    let (status, listing) = call(journal.path(), "/app/entities/api/search").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&listing), vec!["ada"]);
    assert_eq!(listing["items"][0]["description"], "");
    assert_eq!(listing["items"][0]["facets"], json!([]));

    let (status, facet_filtered) =
        call(journal.path(), "/app/entities/api/search?facet=work").await;
    assert_eq!(status, 200);
    assert_eq!(facet_filtered, json!({"items":[]}));

    let (status, searched) = call(
        journal.path(),
        "/app/entities/api/search?query=detachedrelationship&facet=work",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(searched, json!({"items":[]}));
}

#[tokio::test]
async fn entity_search_no_query_ordering_and_limit_compatibility() {
    let journal = Journal::new();
    for index in 0..21 {
        let name = format!("Entity {index:02}");
        seed_search_entity(
            journal.path(),
            &format!("entity-{index:02}"),
            &name,
            "Person",
            &[],
        );
    }
    scan_search_journal(journal.path());

    let (status, defaulted) = call(journal.path(), "/app/entities/api/search").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&defaulted).len(), 20);
    assert_eq!(search_item_ids(&defaulted)[0], "entity-00");

    let (status, fallback) = call(
        journal.path(),
        "/app/entities/api/search?limit=not-a-number",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&fallback).len(), 20);

    let (status, bounded) = call(journal.path(), "/app/entities/api/search?limit=1").await;
    assert_eq!(status, 200);
    assert_eq!(search_item_ids(&bounded), vec!["entity-00"]);

    assert_oracle_refusal(
        "entity_search:invalid-since",
        call(journal.path(), "/app/entities/api/search?since=not-a-day").await,
        "invalid_request_value",
        400,
    );
}

#[tokio::test]
async fn entity_search_refuses_unavailable_busy_stale_and_activity_evidence() {
    let unavailable = Journal::new();
    assert_oracle_refusal(
        "entity_search:unavailable",
        call(unavailable.path(), "/app/entities/api/search?query=needle").await,
        "entity_search_index_unavailable",
        503,
    );
    assert_oracle_refusal(
        "entity_search:untokenizable-still-checks-index",
        call(
            unavailable.path(),
            "/app/entities/api/search?query=%F0%9F%93%85",
        )
        .await,
        "entity_search_index_unavailable",
        503,
    );

    let busy = Journal::new();
    seed_search_entity(busy.path(), "busy", "Busy", "Person", &[]);
    scan_search_journal(busy.path());
    set_search_index_building(busy.path());
    assert_oracle_refusal(
        "entity_search:busy",
        call(busy.path(), "/app/entities/api/search").await,
        "entity_search_index_busy",
        503,
    );

    let current_missing_from_index = Journal::new();
    seed_search_entity(
        current_missing_from_index.path(),
        "indexed",
        "Indexed",
        "Person",
        &[],
    );
    scan_search_journal(current_missing_from_index.path());
    seed_search_entity(
        current_missing_from_index.path(),
        "current",
        "Current",
        "Person",
        &[],
    );
    assert_oracle_refusal(
        "entity_search:current-missing-from-index",
        call(
            current_missing_from_index.path(),
            "/app/entities/api/search",
        )
        .await,
        "entity_search_index_stale",
        503,
    );

    let indexed_missing_from_current = Journal::new();
    seed_search_entity(
        indexed_missing_from_current.path(),
        "indexed",
        "Indexed",
        "Person",
        &[],
    );
    scan_search_journal(indexed_missing_from_current.path());
    fs::remove_file(
        indexed_missing_from_current
            .path()
            .join("entities/indexed/entity.json"),
    )
    .unwrap();
    assert_oracle_refusal(
        "entity_search:indexed-missing-from-current",
        call(
            indexed_missing_from_current.path(),
            "/app/entities/api/search",
        )
        .await,
        "entity_search_index_stale",
        503,
    );

    let activity = Journal::new();
    seed_search_entity(activity.path(), "ada", "Ada", "Person", &[]);
    seed_search_detected(
        activity.path(),
        "work",
        "20260105",
        &[json!({"type":"Person","name":"Ada","description":"valid"})],
    );
    scan_search_journal(activity.path());
    write_raw(
        activity.path(),
        "facets/work/entities/20260105.jsonl",
        b"not json\n",
    );
    assert_oracle_refusal(
        "entity_search:activity-unavailable",
        call(activity.path(), "/app/entities/api/search?since=20260105").await,
        "entity_search_activity_unavailable",
        503,
    );
}

#[tokio::test]
async fn entity_search_reports_healthy_empty_results_and_recovers_after_merge_rescan() {
    let empty = Journal::new();
    seed_search_entity(empty.path(), "ada", "Ada", "Person", &[]);
    scan_search_journal(empty.path());
    let (status, response) = call(empty.path(), "/app/entities/api/search?query=unmatched").await;
    assert_eq!(status, 200);
    assert_eq!(response, json!({"items":[]}));

    let merged = Journal::new();
    seed_search_entity(merged.path(), "source", "Source", "Person", &["Source"]);
    seed_search_entity(merged.path(), "target", "Target", "Person", &[]);
    scan_search_journal(merged.path());
    seed_open_merge_candidate(merged.path()).await;
    let (status, accepted) = post(
        merged.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(accepted["status"], "accepted");

    assert_oracle_refusal(
        "entity_search:accepted-merge-before-rescan",
        call(merged.path(), "/app/entities/api/search?query=Source").await,
        "entity_search_index_stale",
        503,
    );

    scan_search_journal(merged.path());
    for query in ["Source", "Target"] {
        let (status, response) = call(
            merged.path(),
            &format!("/app/entities/api/search?query={query}"),
        )
        .await;
        assert_eq!(status, 200, "{query}");
        assert_eq!(search_item_ids(&response), vec!["target"], "{query}");
    }
}

fn save_person(root: &Path, dir: &str, name: &str) {
    solstone_core_entity::save_entity_identity(
        root,
        dir,
        &json!({"id":dir,"name":name,"type":"Person"}),
        None,
    )
    .unwrap();
}

fn rewrite_written_id(root: &Path, dir: &str, written_id: &str) {
    let path = root.join(format!("entities/{dir}/entity.json"));
    let mut identity: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    identity["id"] = json!(written_id);
    fs::write(path, serde_json::to_vec(&identity).unwrap()).unwrap();
}

fn seed_edge_rows(root: &Path, rows: &[(&str, &str, &str, Option<&str>, &str)]) {
    let connection = solstone_core_indexer_store::db::open_index(root).expect("seed native schema");
    for (src, dst, kind, day, path) in rows {
        connection
            .execute(
                "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES(?,?,?,?,?,?,?,'work','test',?,?,?, ?, ?)",
                rusqlite::params![src, dst, kind, 0i64, None::<&str>, None::<&str>, day, path, None::<&str>, path, Some(1i64), 1i64],
            )
            .expect("seed edge");
    }
}

fn assert_unresolved(actual: (u16, Value), query: &str) {
    let (status, body) = actual;
    assert_eq!(status, 200, "unresolved status");
    assert_eq!(body["resolved"], Value::Null, "resolved");
    assert_eq!(body["query"], query, "query");
    assert!(body["candidates"].is_array(), "candidates");
}

#[tokio::test]
async fn index_plate_network_returns_neighbors_for_a_directory_hit() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "works-with",
            Some("20260501"),
            "a",
        )],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada",
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.get("reason_code").is_none());
    assert_eq!(
        value_keys(&body),
        BTreeSet::from(
            [
                "entity_id",
                "reference_day",
                "filters",
                "limit",
                "evidence_limit",
                "total_neighbors",
                "evidence_class_totals",
                "neighbors"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(body["entity_id"], "person-ada");
    assert_eq!(body["limit"], 25);
    assert_eq!(body["evidence_limit"], 5);
    assert_eq!(body["neighbors"][0]["entity_id"], "person-bob");
    assert_eq!(body["neighbors"][0]["evidence_class"], "semantic");
    assert_eq!(body["neighbors"][0]["count"], 1);
    assert!(body["neighbors"][0]["kinds"]["works-with"]["weighted"].is_number());
}

#[tokio::test]
async fn network_plate_includes_horizon_only_for_principal_dir() {
    let journal = Journal::new();
    save_person(journal.path(), "owner-dir", "Owner");
    let owner_path = journal.path().join("entities/owner-dir/entity.json");
    let mut owner: Value = serde_json::from_slice(&fs::read(&owner_path).unwrap()).unwrap();
    owner["id"] = json!("written-owner");
    owner["is_principal"] = json!(true);
    fs::write(&owner_path, serde_json::to_vec(&owner).unwrap()).unwrap();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(
        journal.path(),
        &[(
            "owner-dir",
            "person-ada",
            "works-with",
            Some("20260501"),
            "a",
        )],
    );
    solstone_core_facets::create_facet(
        journal.path(),
        "work",
        "work",
        "Description",
        "blue",
        "💼",
        None,
    )
    .unwrap();
    let detected = journal.path().join("facets/work/entities/20260601.jsonl");
    fs::create_dir_all(detected.parent().unwrap()).unwrap();
    fs::write(&detected, "{\"name\":\"Ada\",\"segments\":[\"seg-1\"]}\n").unwrap();
    fs::create_dir_all(journal.path().join("chronicle/20260101")).unwrap();
    fs::create_dir_all(journal.path().join("chronicle/20260201")).unwrap();
    fs::create_dir_all(journal.path().join("chronicle/20260301")).unwrap();

    let (status, principal) =
        call(journal.path(), "/app/entities/api/network?entity=owner-dir").await;
    assert_eq!(status, 200);
    assert_eq!(principal["horizon_day"], "20260601");
    assert_eq!(
        principal["horizon_note"],
        crate::compose_connections_horizon_note(3)
    );
    assert!(
        principal["horizon_note"]
            .as_str()
            .unwrap()
            .contains("{day}")
    );

    let (status, other) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada",
    )
    .await;
    assert_eq!(status, 200);
    assert!(other.get("horizon_day").is_none());
    assert!(other.get("horizon_note").is_none());

    let (status, by_written_id) = call(
        journal.path(),
        "/app/entities/api/network?entity=written-owner",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(by_written_id["entity_id"], "owner-dir");
    assert_eq!(by_written_id["horizon_day"], "20260601");
}

#[tokio::test]
async fn index_plate_network_exact_hit_uses_directory_when_written_id_differs() {
    let journal = Journal::new();
    save_person(journal.path(), "dir-ada", "Ada Lovelace");
    rewrite_written_id(journal.path(), "dir-ada", "written-ada");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[("dir-ada", "person-bob", "works-with", Some("20260501"), "a")],
    );
    for query in ["dir-ada", "written-ada"] {
        let (status, body) = call(
            journal.path(),
            &format!("/app/entities/api/network?entity={query}"),
        )
        .await;
        assert_eq!(status, 200, "{query}");
        assert_eq!(body["entity_id"], "dir-ada", "{query}");
        assert_eq!(body["neighbors"][0]["entity_id"], "person-bob", "{query}");
    }
}

#[tokio::test]
async fn index_plate_history_returns_pair_evidence() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "mentioned",
            Some("20260501"),
            "a",
        )],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=person-ada&peer=person-bob",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["entity_id"], "person-ada");
    assert_eq!(body["peer_id"], "person-bob");
    assert_eq!(body["evidence"][0]["kind"], "mentioned");
    assert_eq!(body["evidence"][0]["day"], "20260501");
    assert_eq!(body["evidence_class"], "semantic");
}

#[tokio::test]
async fn index_plate_history_scheduled_with_only_is_scheduled() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "scheduled-with",
            Some("20260501"),
            "a",
        )],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=person-ada&peer=person-bob",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["evidence"][0]["kind"], "scheduled-with");
    assert_eq!(body["evidence_class"], "scheduled");
}

#[tokio::test]
async fn index_plate_history_without_peer_uses_principal_directory() {
    let journal = Journal::new();
    save_person(journal.path(), "owner-dir", "Owner");
    let owner_path = journal.path().join("entities/owner-dir/entity.json");
    let mut owner: Value = serde_json::from_slice(&fs::read(&owner_path).unwrap()).unwrap();
    owner["id"] = json!("written-owner");
    owner["is_principal"] = json!(true);
    fs::write(&owner_path, serde_json::to_vec(&owner).unwrap()).unwrap();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "owner-dir",
            "spoke-with",
            Some("20260501"),
            "a",
        )],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=person-ada",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["entity_id"], "person-ada");
    assert_eq!(body["peer_id"], "owner-dir");
    assert_eq!(body["evidence"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn index_plate_history_without_peer_or_principal_is_invalid_request() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=person-ada",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body["reason_code"], "invalid_request_value");
    assert_eq!(
        body["detail"],
        "history requires PEER because no principal entity is configured"
    );
}

#[tokio::test]
async fn index_plate_overview_returns_ranked_entities() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    solstone_core_entity::save_entity_identity(
        journal.path(),
        "person-cara",
        &json!({"id": "person-cara", "name": "Cara"}),
        None,
    )
    .unwrap();
    seed_edge_rows(
        journal.path(),
        &[
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            (
                "person-ada",
                "person-cara",
                "mentioned",
                Some("20260502"),
                "b",
            ),
        ],
    );
    let (status, body) = call(journal.path(), "/app/entities/api/overview").await;
    assert_eq!(status, 200);
    assert_eq!(body["totals"]["edges"], 2);
    assert!(!body["entities"].as_array().unwrap().is_empty());
    let ada = body["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entity| entity["entity_id"] == "person-ada")
        .expect("ada is ranked");
    assert_eq!(ada["type"], "Person");
    let cara = body["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entity| entity["entity_id"] == "person-cara")
        .expect("cara is ranked");
    assert_eq!(cara["type"], Value::Null);
}

/// A deleted entity's connections stay indexed under its id. Overview and
/// network leave that id out, so every id they list is one network resolves.
#[tokio::test]
async fn connections_list_only_ids_network_resolves_after_a_delete() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    save_person(root, "kineviz", "Kineviz");
    seed_edge_rows(
        root,
        &[
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            ("person-ada", "kineviz", "works-with", Some("20260502"), "b"),
            ("person-bob", "kineviz", "mentioned", Some("20260503"), "c"),
        ],
    );
    solstone_core_facets::delete_journal_entity(root, "kineviz").unwrap();

    let (status, overview) = call(root, "/app/entities/api/overview").await;
    assert_eq!(status, 200, "{overview}");
    let ids: Vec<String> = overview["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entity| entity["entity_id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(ids, vec!["person-ada", "person-bob"]);
    assert_eq!(overview["totals"]["entities"], 2);
    for id in &ids {
        let (status, network) = call(root, &format!("/app/entities/api/network?entity={id}")).await;
        assert_eq!(status, 200, "{network}");
        assert_eq!(network["entity_id"], id.as_str(), "{network}");
        assert_eq!(network["total_neighbors"], 1, "{network}");
        assert_ne!(network["neighbors"][0]["entity_id"], "kineviz");
    }
}

/// Ada knows Bob and Cara, Bob knows Cara, and Dan knows only Cara.
fn seed_hideable_connections(root: &Path) {
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    save_person(root, "person-cara", "Cara");
    save_person(root, "person-dan", "Dan");
    seed_edge_rows(
        root,
        &[
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            (
                "person-ada",
                "person-cara",
                "spoke-with",
                Some("20260502"),
                "b",
            ),
            (
                "person-cara",
                "person-bob",
                "works-with",
                Some("20260503"),
                "c",
            ),
            (
                "person-dan",
                "person-cara",
                "works-with",
                Some("20260504"),
                "d",
            ),
        ],
    );
}

async fn set_hidden(root: &Path, id: &str, hidden: bool) {
    let action = if hidden { "block" } else { "unblock" };
    let (status, body) = post(
        root,
        &format!("/app/entities/api/journal/entity/{id}/{action}"),
        json!({}),
    )
    .await;
    assert_eq!(status, 200, "{action} {id}: {body}");
}

async fn connections_of(root: &Path, id: &str) -> Value {
    let (status, network) = call(root, &format!("/app/entities/api/network?entity={id}")).await;
    assert_eq!(status, 200, "{network}");
    network
}

fn entity_ids(rows: &Value) -> Vec<&str> {
    rows.as_array()
        .unwrap()
        .iter()
        .map(|row| row["entity_id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn connections_leave_out_a_hidden_person_and_their_count() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    assert_eq!(
        connections_of(root, "person-ada").await["total_neighbors"],
        2
    );
    set_hidden(root, "person-cara", true).await;

    let network = connections_of(root, "person-ada").await;
    assert_eq!(entity_ids(&network["neighbors"]), ["person-bob"]);
    assert_eq!(network["total_neighbors"], 1);
    let classes: u64 = network["evidence_class_totals"]
        .as_object()
        .unwrap()
        .values()
        .map(|count| count.as_u64().unwrap())
        .sum();
    assert_eq!(classes, 1, "{network}");
    assert!(!network.to_string().contains("Cara"), "{network}");
}

#[tokio::test]
async fn someone_connected_only_to_a_hidden_person_has_no_connections() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    set_hidden(root, "person-cara", true).await;

    let network = connections_of(root, "person-dan").await;
    assert_eq!(network["total_neighbors"], 0, "{network}");
    assert_eq!(network["neighbors"], json!([]));
    assert_eq!(network["evidence_class_totals"], json!({}));
}

#[tokio::test]
async fn history_with_a_hidden_person_gives_no_name_or_count() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    set_hidden(root, "person-cara", true).await;

    let (status, history) = call(
        root,
        "/app/entities/api/history?entity=person-ada&peer=person-cara",
    )
    .await;
    assert_eq!(status, 200, "{history}");
    assert_eq!(history["total"], 0, "{history}");
    assert_eq!(history["evidence"], json!([]));
    assert!(!history.to_string().contains("Cara"), "{history}");

    let (status, visible) = call(
        root,
        "/app/entities/api/history?entity=person-ada&peer=person-bob",
    )
    .await;
    assert_eq!(status, 200, "{visible}");
    assert_eq!(visible["total"], 1);
}

#[tokio::test]
async fn overview_leaves_out_a_hidden_person() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    set_hidden(root, "person-cara", true).await;

    let (status, overview) = call(root, "/app/entities/api/overview").await;
    assert_eq!(status, 200, "{overview}");
    // Dan's only connection was to the hidden person.
    assert_eq!(
        entity_ids(&overview["entities"]),
        ["person-ada", "person-bob"]
    );
    assert_eq!(overview["totals"]["entities"], 2);
}

/// The people still listed must not show by their numbers that someone is
/// missing.
#[tokio::test]
async fn overview_counts_leave_out_what_was_shared_with_a_hidden_person() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    set_hidden(root, "person-cara", true).await;

    let (_, overview) = call(root, "/app/entities/api/overview").await;
    let ada = overview["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entity| entity["entity_id"] == "person-ada")
        .unwrap();
    assert_eq!(ada["count"], 1, "{ada}");
    assert!(ada["kinds"].get("spoke-with").is_none(), "{ada}");
    assert_eq!(overview["totals"]["edges"], 1, "{overview}");
    assert!(
        !overview["kinds"].to_string().contains("spoke-with"),
        "{overview}"
    );
}

/// Rows can hold the folder's name or the id written inside it.
#[tokio::test]
async fn connections_leave_out_a_hidden_person_under_their_folder_and_their_id() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    save_person(root, "cara-folder", "Cara");
    rewrite_written_id(root, "cara-folder", "person-cara");
    let day = Some("20260501");
    seed_edge_rows(
        root,
        &[
            ("person-ada", "person-bob", "works-with", day, "a"),
            ("person-ada", "cara-folder", "works-with", day, "b"),
            ("person-ada", "person-cara", "works-with", day, "c"),
        ],
    );
    set_hidden(root, "person-cara", true).await;

    let network = connections_of(root, "person-ada").await;
    assert_eq!(entity_ids(&network["neighbors"]), ["person-bob"]);
    assert_eq!(network["total_neighbors"], 1);
    let (_, overview) = call(root, "/app/entities/api/overview").await;
    assert_eq!(
        entity_ids(&overview["entities"]),
        ["person-ada", "person-bob"]
    );
    assert_eq!(overview["totals"]["edges"], 1);
}

/// Cara absorbed an older record of hers, and rows still name that one.
async fn seed_merged_and_hidden(root: &Path) {
    seed_hideable_connections(root);
    save_person(root, "person-cara-old", "Cara Old");
    let day = Some("20260505");
    seed_edge_rows(
        root,
        &[
            ("person-ada", "person-cara-old", "works-with", day, "e"),
            ("person-cara", "person-cara-old", "works-with", day, "f"),
        ],
    );
    merge_people(root, "person-cara-old", "person-cara").await;
    set_hidden(root, "person-cara", true).await;
}

async fn merge_people(root: &Path, source: &str, target: &str) {
    let (status, merged) = post(
        root,
        "/app/entities/api/merge",
        json!({"source_slug":source,"target_slug":target,"commit":true}),
    )
    .await;
    assert_eq!(status, 200, "{merged}");
}

#[tokio::test]
async fn connections_leave_out_ids_merged_into_a_hidden_person() {
    let journal = Journal::new();
    let root = journal.path();
    seed_merged_and_hidden(root).await;

    let network = connections_of(root, "person-ada").await;
    assert_eq!(entity_ids(&network["neighbors"]), ["person-bob"]);
    let (_, overview) = call(root, "/app/entities/api/overview").await;
    assert_eq!(
        entity_ids(&overview["entities"]),
        ["person-ada", "person-bob"]
    );
    // The row between Cara's two records is left out once, not twice.
    assert_eq!(overview["totals"]["edges"], 1, "{overview}");
}

/// A merge records its survivor's name, which history gives before any other.
#[tokio::test]
async fn history_never_names_a_hidden_person_who_absorbed_a_merge() {
    let journal = Journal::new();
    let root = journal.path();
    seed_merged_and_hidden(root).await;

    for (entity, peer) in [("person-ada", "person-cara"), ("person-cara", "person-ada")] {
        let (status, history) = call(
            root,
            &format!("/app/entities/api/history?entity={entity}&peer={peer}"),
        )
        .await;
        assert_eq!(status, 200, "{history}");
        assert_eq!(history["total"], 0, "{history}");
        assert_eq!(history["evidence"], json!([]));
        assert_eq!(history["peer_name"], Value::Null, "{history}");
    }
}

#[tokio::test]
async fn a_hidden_person_does_not_use_up_the_connection_limit() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    let day = Some("20260506");
    seed_edge_rows(
        root,
        &[
            ("person-ada", "person-cara", "works-with", day, "e"),
            ("person-ada", "person-cara", "works-with", day, "f"),
        ],
    );
    let first = "/app/entities/api/network?entity=person-ada&limit=1";
    let (_, before) = call(root, first).await;
    assert_eq!(entity_ids(&before["neighbors"]), ["person-cara"]);

    set_hidden(root, "person-cara", true).await;
    let (_, network) = call(root, first).await;
    assert_eq!(entity_ids(&network["neighbors"]), ["person-bob"]);
    assert_eq!(network["total_neighbors"], 1);
}

#[tokio::test]
async fn a_hidden_persons_own_connections_are_empty() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    set_hidden(root, "person-cara", true).await;

    let network = connections_of(root, "person-cara").await;
    assert_eq!(network["total_neighbors"], 0, "{network}");
    assert_eq!(network["neighbors"], json!([]));
}

/// Dan was with Cara, and a place came up. With her hidden only the place is
/// left, and a place never says that anyone was there.
#[tokio::test]
async fn overview_classes_people_without_what_they_shared_with_a_hidden_person() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-cara", "Cara");
    save_person(root, "person-dan", "Dan");
    seed_typed_entity(root, "rome", "Rome", "Place");
    let day = Some("20260501");
    seed_edge_rows(
        root,
        &[
            ("person-dan", "rome", "co-present", day, "a"),
            ("person-dan", "person-cara", "co-present", day, "b"),
        ],
    );
    let class_of_dan = async || {
        let (_, overview) = call(root, "/app/entities/api/overview").await;
        let entities = overview["entities"].as_array().unwrap();
        entities
            .iter()
            .find(|entity| entity["entity_id"] == "person-dan")
            .unwrap()["evidence_class"]
            .clone()
    };
    assert_eq!(class_of_dan().await, "attendance");
    set_hidden(root, "person-cara", true).await;
    assert_eq!(class_of_dan().await, "came-up");
}

/// Cara's id is also the name of Finch's folder. A row holding that word is
/// Finch's, whichever of the two is hidden.
#[tokio::test]
async fn hiding_a_person_leaves_the_folder_named_like_their_id_alone() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "cara-folder", "Cara");
    save_person(root, "finch", "Finch");
    rewrite_written_id(root, "cara-folder", "finch");
    rewrite_written_id(root, "finch", "person-finch");
    let day = Some("20260501");
    seed_edge_rows(
        root,
        &[
            ("person-ada", "cara-folder", "works-with", day, "a"),
            ("person-ada", "finch", "works-with", day, "b"),
        ],
    );

    for (hidden, left) in [("finch", "finch"), ("person-finch", "cara-folder")] {
        set_hidden(root, hidden, true).await;
        let network = connections_of(root, "person-ada").await;
        assert_eq!(entity_ids(&network["neighbors"]), [left], "{hidden}");
        set_hidden(root, hidden, false).await;
    }
}

/// Every condition of these reads binds by position, so one that is out of
/// place reads as a wrong count and never as an error.
#[tokio::test]
async fn connection_filters_combine_with_hidden_and_merged_people() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    save_person(root, "person-bob-old", "Bob Old");
    save_person(root, "person-cara", "Cara");
    save_person(root, "person-cara-old", "Cara Old");
    let (ada, bob, bob_old) = ("person-ada", "person-bob", "person-bob-old");
    let day = Some("20260502");
    seed_edge_rows(
        root,
        &[
            (ada, bob, "works-with", Some("20260501"), "kept"),
            (ada, bob_old, "works-with", day, "kept from the merge"),
            (ada, "person-cara", "works-with", day, "hidden"),
            (ada, "person-cara-old", "works-with", day, "hidden, merged"),
            (bob, bob_old, "works-with", day, "one person"),
            (ada, bob, "spoke-with", day, "another kind"),
            (ada, bob, "works-with", Some("20260601"), "another day"),
            (ada, bob, "works-with", day, "another facet"),
        ],
    );
    Connection::open(db_path(root))
        .unwrap()
        .execute(
            "UPDATE edges SET facet='home' WHERE path='another facet'",
            [],
        )
        .unwrap();
    merge_people(root, bob_old, bob).await;
    merge_people(root, "person-cara-old", "person-cara").await;
    set_hidden(root, "person-cara", true).await;

    let filters = "kinds=works-with&facet=work&day_from=20260501&day_to=20260531";
    let (_, overview) = call(root, &format!("/app/entities/api/overview?{filters}")).await;
    assert_eq!(overview["totals"], json!({"edges": 2, "entities": 2}));
    assert_eq!(overview["kinds"]["works-with"]["count"], 2, "{overview}");
    assert_eq!(entity_ids(&overview["entities"]), [ada, bob]);
    for entity in overview["entities"].as_array().unwrap() {
        assert_eq!(entity["count"], 2, "{entity}");
    }
    let (_, network) = call(
        root,
        &format!("/app/entities/api/network?entity={ada}&{filters}"),
    )
    .await;
    assert_eq!(entity_ids(&network["neighbors"]), [bob]);
    assert_eq!(network["neighbors"][0]["count"], 2, "{network}");
    let (_, history) = call(
        root,
        &format!("/app/entities/api/history?entity={ada}&peer={bob}&{filters}"),
    )
    .await;
    assert_eq!(history["total"], 2, "{history}");
}

/// Without the entities nobody can say who is hidden, so every stored id
/// would be listed.
#[cfg(unix)]
#[tokio::test]
async fn overview_refuses_like_a_network_when_entities_cannot_be_read() {
    let journal = Journal::new();
    let root = journal.path();
    seed_hideable_connections(root);
    let outside = Journal::new();
    fs::rename(root.join("entities"), outside.path().join("entities")).unwrap();
    std::os::unix::fs::symlink(outside.path().join("entities"), root.join("entities")).unwrap();

    let (network_status, network) = call(root, "/app/entities/api/network?entity=person-ada").await;
    let (status, overview) = call(root, "/app/entities/api/overview").await;
    assert_ne!(network_status, 200, "{network}");
    assert_eq!(status, network_status, "{overview}");
    assert_eq!(overview["reason_code"], network["reason_code"]);
}

/// An entry both people attended, indexed by a real scan: hiding takes effect
/// at once, a later scan doesn't bring them back, and unhiding needs none.
#[tokio::test]
async fn hiding_a_person_changes_scanned_connections_without_another_scan() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    save_person(root, "person-cara", "Cara");
    write_raw(
        root,
        "facets/work/activities/20260501.jsonl",
        concat!(
            r#"{"id":"planning","activity":"meeting","title":"Planning","participation":["#,
            r#"{"entity_id":"person-ada","name":"Ada Lovelace","role":"attendee"},"#,
            r#"{"entity_id":"person-bob","name":"Bob","role":"attendee"},"#,
            r#"{"entity_id":"person-cara","name":"Cara","role":"attendee"}]}"#,
            "\n"
        )
        .as_bytes(),
    );
    scan_search_journal(root);
    let before = connections_of(root, "person-ada").await;
    assert_eq!(before["total_neighbors"], 2, "{before}");

    set_hidden(root, "person-cara", true).await;
    let hidden = connections_of(root, "person-ada").await;
    assert_eq!(entity_ids(&hidden["neighbors"]), ["person-bob"]);
    scan_search_journal(root);
    let scanned = connections_of(root, "person-ada").await;
    assert_eq!(entity_ids(&scanned["neighbors"]), ["person-bob"]);

    set_hidden(root, "person-cara", false).await;
    assert_eq!(connections_of(root, "person-ada").await, before);
}

/// Hiding also queues an index update, which drops what was found by the hidden
/// person's name. Unhiding brings back what was saved by id at once, and the
/// rest with the next update.
#[tokio::test]
async fn unhiding_a_person_brings_every_connection_back_once_the_index_catches_up() {
    let journal = Journal::new();
    let root = journal.path();
    seed_work_facet(root);
    for (id, name) in [
        ("person-ada", "Ada Lovelace"),
        ("person-bob", "Bob Ellery"),
        ("person-cara", "Cara Quill"),
    ] {
        save_person(root, id, name);
        seed_facet_entity(root, "work", id);
    }
    write_raw(
        root,
        "facets/work/activities/20260501.jsonl",
        concat!(
            r#"{"id":"planning","activity":"meeting","title":"Planning","participation":["#,
            r#"{"entity_id":"person-ada","name":"Ada Lovelace","role":"attendee"},"#,
            r#"{"entity_id":"person-bob","name":"Bob Ellery","role":"attendee"},"#,
            r#"{"entity_id":"person-cara","name":"Cara Quill","role":"attendee"}]}"#,
            "\n"
        )
        .as_bytes(),
    );
    write_raw(
        root,
        "facets/work/entities/20260502.jsonl",
        concat!(
            r#"{"type":"Person","name":"Ada Lovelace","segments":["090000_300"]}"#,
            "\n",
            r#"{"type":"Person","name":"Cara Quill","segments":["090000_300"]}"#,
            "\n"
        )
        .as_bytes(),
    );
    scan_search_journal(root);
    let read = async || {
        let network = connections_of(root, "person-ada").await;
        let history = "/app/entities/api/history?entity=person-ada&peer=person-cara";
        let (_, history) = call(root, history).await;
        let (_, overview) = call(root, "/app/entities/api/overview").await;
        [network, history, overview]
    };
    let index_catches_up = || {
        let report = solstone_core_indexer_store::todo::drain_now(root).unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
    };
    index_catches_up();
    let before = read().await;
    assert_eq!(before[1]["total"], 2, "{}", before[1]);

    set_hidden(root, "person-cara", true).await;
    let hidden = read().await;
    assert_eq!(entity_ids(&hidden[0]["neighbors"]), ["person-bob"]);
    assert_eq!(hidden[1]["total"], 0);
    assert_eq!(
        entity_ids(&hidden[2]["entities"]),
        ["person-ada", "person-bob"]
    );
    index_catches_up();
    assert_eq!(read().await, hidden);

    set_hidden(root, "person-cara", false).await;
    let [network, history, _] = read().await;
    assert_eq!(network["total_neighbors"], 2, "{network}");
    assert_eq!(history["total"], 1, "{history}");
    index_catches_up();
    assert_eq!(read().await, before);
}

/// Hidden through the pages an owner uses, a person or a name without one, so
/// that each queues the update that takes its connections from someone else.
#[tokio::test]
async fn hiding_someone_leaves_a_namesakes_connections_as_they_were() {
    let journal = Journal::new();
    let root = journal.path();
    seed_work_facet(root);
    for (id, name) in [
        ("person-ada", "Ada Lovelace"),
        ("person-sam", "Sam"),
        ("person-rivera", "Sam Rivera"),
        ("person-alex", "Alex"),
    ] {
        save_person(root, id, name);
        seed_facet_entity(root, "work", id);
    }
    for (day, name) in [
        ("20260502", "Sam Rivera"),
        ("20260503", "Sam"),
        ("20260504", "Alex Quill"),
        ("20260505", "Alex"),
    ] {
        let entry = ["Ada Lovelace", name]
            .map(|name| {
                json!({"type": "Person", "name": name, "segments": ["090000_300"]}).to_string()
            })
            .join("\n");
        write_raw(
            root,
            &format!("facets/work/entities/{day}.jsonl"),
            format!("{entry}\n").as_bytes(),
        );
    }
    scan_search_journal(root);
    let index_catches_up = || {
        let report = solstone_core_indexer_store::todo::drain_now(root).unwrap();
        assert_eq!(report.failed, 0, "{report:?}");
    };
    let shared = async |peer: &str| {
        let history = format!("/app/entities/api/history?entity=person-ada&peer={peer}");
        call(root, &history).await.1
    };
    index_catches_up();
    let sam = shared("person-sam").await;
    assert_eq!(sam["total"], 1, "{sam}");
    assert_eq!(shared("person-rivera").await["total"], 1);
    assert_eq!(shared("person-alex").await["total"], 2);

    set_hidden(root, "person-rivera", true).await;
    index_catches_up();
    assert_eq!(shared("person-sam").await, sam);
    set_hidden(root, "person-rivera", false).await;
    index_catches_up();
    assert_eq!(shared("person-sam").await, sam);
    assert_eq!(shared("person-rivera").await["total"], 1);

    for (action, total) in [("hide", 1), ("unhide", 2)] {
        let (status, body) = post(
            root,
            &format!("/app/entities/api/work/detected/{action}"),
            json!({"name": "Alex Quill"}),
        )
        .await;
        assert_eq!(status, 200, "{body}");
        index_catches_up();
        assert_eq!(shared("person-alex").await["total"], total, "{action}");
    }
}

#[tokio::test]
async fn sharing_an_entry_with_a_stored_place_is_read_as_coming_up() {
    let journal = Journal::new();
    let root = journal.path();
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-bob", "Bob");
    solstone_core_entity::save_entity_identity(
        root,
        "rome",
        &json!({"id":"rome","name":"Rome","type":"Place"}),
        None,
    )
    .unwrap();
    seed_edge_rows(
        root,
        &[
            ("person-ada", "rome", "co-present", Some("20260501"), "a"),
            (
                "person-ada",
                "person-bob",
                "co-present",
                Some("20260501"),
                "b",
            ),
        ],
    );
    let (_, network) = call(root, "/app/entities/api/network?entity=person-ada").await;
    let row = |id: &str| {
        network["neighbors"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["entity_id"] == id)
            .unwrap_or_else(|| panic!("{id}: {network}"))
            .clone()
    };
    assert_eq!(row("rome")["evidence_class"], "came-up");
    assert_eq!(row("rome")["with_place"], true);
    assert_eq!(row("person-bob")["evidence_class"], "attendance");
    assert_eq!(row("person-bob").get("with_place"), None);

    for (peer, class) in [("rome", "came-up"), ("person-bob", "attendance")] {
        let (status, history) = call(
            root,
            &format!("/app/entities/api/history?entity=person-ada&peer={peer}"),
        )
        .await;
        assert_eq!(status, 200, "{history}");
        assert_eq!(history["evidence_class"], class, "{history}");
    }
}

#[tokio::test]
async fn index_plate_unresolved_entity_returns_candidates() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(journal.path(), &[]);
    assert_unresolved(
        call(journal.path(), "/app/entities/api/network?entity=Nobody").await,
        "Nobody",
    );
    assert_unresolved(
        call(
            journal.path(),
            "/app/entities/api/history?entity=Nobody&peer=person-ada",
        )
        .await,
        "Nobody",
    );
}

#[tokio::test]
async fn index_plate_pagination_runs_before_resolution_or_index_reads() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "works-with",
            Some("20260501"),
            "a",
        )],
    );
    assert_oracle_refusal(
        "index_plate:network:invalid-limit-before-resolve",
        call(
            journal.path(),
            "/app/entities/api/network?entity=person-ada&limit=not-an-integer",
        )
        .await,
        "invalid_request_value",
        400,
    );
}

#[tokio::test]
async fn index_plate_kinds_repeated_and_comma_separated_match() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    save_person(journal.path(), "person-cara", "Cara");
    seed_edge_rows(
        journal.path(),
        &[
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            (
                "person-ada",
                "person-cara",
                "mentioned",
                Some("20260501"),
                "b",
            ),
        ],
    );
    let repeated = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada&kinds=works-with&kinds=mentioned",
    )
    .await;
    let csv = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada&kinds=works-with,mentioned",
    )
    .await;
    assert_eq!(repeated.0, 200);
    assert_eq!(csv.0, 200);
    assert_eq!(repeated.1, csv.1);
    assert_eq!(repeated.1["total_neighbors"], 2);
}

#[tokio::test]
async fn index_plate_unknown_kind_is_invalid_after_resolution() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(journal.path(), &[]);
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada&kinds=not-a-kind",
    )
    .await;
    assert_oracle_refusal(
        "index_plate:network:unknown-kind",
        (status, body.clone()),
        "invalid_request_value",
        400,
    );
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("not-a-kind"),
        "detail names the bad kind: {}",
        body["detail"]
    );
}

#[tokio::test]
async fn index_plate_missing_index_is_edge_index_unavailable() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    let before = solstone_core_indexer_store::todo::inspect(journal.path()).unwrap();
    assert_oracle_refusal(
        "index_plate:network:missing-index",
        call(
            journal.path(),
            "/app/entities/api/network?entity=person-ada",
        )
        .await,
        "edge_index_unavailable",
        503,
    );
    assert!(
        !journal.path().join("indexer/journal.sqlite").exists(),
        "GET must not create the search database"
    );
    assert_eq!(
        solstone_core_indexer_store::todo::inspect(journal.path()).unwrap(),
        before
    );
}

#[tokio::test]
async fn leftover_edge_repair_files_do_not_block_connections() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "works-with",
            Some("20260501"),
            "a",
        )],
    );
    // Written by earlier versions, which repaired connections in the background.
    for dir in ["jobs", "progress", "failures"] {
        write(
            journal.path(),
            &format!("health/entity-edge-repair/{dir}/merge-m1.json"),
            json!({"operation":"merge","merge_id":"m1","generation":1,"enqueued_at":1}),
        );
    }
    for route in [
        "/app/entities/api/network?entity=person-ada",
        "/app/entities/api/history?entity=person-ada&peer=person-bob",
        "/app/entities/api/overview",
    ] {
        let (status, body) = call(journal.path(), route).await;
        assert_eq!(status, 200, "{route}");
        assert!(body.get("edge_repair_state").is_none(), "{route}");
    }
}

/// Connections indexed before `person-ada-old` is merged into `person-ada`.
fn seed_merge_connections(root: &Path) {
    save_person(root, "person-ada", "Ada Lovelace");
    save_person(root, "person-ada-old", "Ada L.");
    save_person(root, "person-bob", "Bob");
    save_person(root, "person-carol", "Carol");
    seed_edge_rows(
        root,
        &[
            (
                "person-ada-old",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            (
                "person-carol",
                "person-ada-old",
                "knows",
                Some("20260502"),
                "b",
            ),
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260503"),
                "c",
            ),
            (
                "person-ada-old",
                "person-ada",
                "works-with",
                Some("20260504"),
                "d",
            ),
        ],
    );
}

async fn assert_merged_connections_combined(root: &Path) {
    let (status, network) = call(root, "/app/entities/api/network?entity=person-ada").await;
    assert_eq!(status, 200, "{network}");
    let peers: Vec<(String, i64)> = network["neighbors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| {
            (
                n["entity_id"].as_str().unwrap().to_owned(),
                n["count"].as_i64().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        peers,
        vec![("person-bob".to_owned(), 2), ("person-carol".to_owned(), 1)]
    );

    let (status, from_bob) = call(root, "/app/entities/api/network?entity=person-bob").await;
    assert_eq!(status, 200);
    assert_eq!(from_bob["total_neighbors"], 1);
    assert_eq!(from_bob["neighbors"][0]["entity_id"], "person-ada");
    assert_eq!(from_bob["neighbors"][0]["count"], 2);
    assert_eq!(from_bob["neighbors"][0]["name"], "Ada Lovelace");

    let (status, history) = call(
        root,
        "/app/entities/api/history?entity=person-ada&peer=person-bob",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(history["total"], 2);
    for row in history["evidence"].as_array().unwrap() {
        assert_eq!(row["src"], "person-ada");
    }

    let (status, overview) = call(root, "/app/entities/api/overview").await;
    assert_eq!(status, 200);
    assert_eq!(overview["totals"]["edges"], 3);
    let ids: Vec<&str> = overview["entities"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["entity_id"].as_str().unwrap())
        .collect();
    assert!(!ids.contains(&"person-ada-old"), "{ids:?}");
    let ada = overview["entities"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["entity_id"] == "person-ada")
        .unwrap();
    assert_eq!(ada["count"], 3);
}

#[tokio::test]
async fn connections_combine_a_merged_entity_as_soon_as_the_merge_commits() {
    let journal = Journal::new();
    seed_merge_connections(journal.path());
    let (status, merged) = post(
        journal.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"person-ada-old","target_slug":"person-ada","commit":true}),
    )
    .await;
    assert_eq!(status, 200, "{merged}");
    assert_merged_connections_combined(journal.path()).await;
}

#[tokio::test]
async fn connections_still_combine_through_the_merge_log_when_the_record_is_damaged() {
    let journal = Journal::new();
    seed_merge_connections(journal.path());
    let (status, merged) = post(
        journal.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"person-ada-old","target_slug":"person-ada","commit":true}),
    )
    .await;
    assert_eq!(status, 200, "{merged}");
    fs::write(journal.path().join("entities/retired.json"), b"{nope").unwrap();
    assert_merged_connections_combined(journal.path()).await;
}

#[tokio::test]
async fn index_plate_network_resolves_a_unique_name_to_the_directory() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    seed_edge_rows(
        journal.path(),
        &[(
            "person-ada",
            "person-bob",
            "works-with",
            Some("20260501"),
            "a",
        )],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/network?entity=Ada%20Lovelace",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["entity_id"], "person-ada");
    assert_eq!(body["neighbors"][0]["entity_id"], "person-bob");
}

#[test]
fn require_existing_entity_dir_refuses_a_missing_identity() {
    let journal = Journal::new();
    let error =
        crate::router::require_existing_entity_dir(journal.path(), "ghost".to_owned()).unwrap_err();
    match error {
        crate::router::IndexPlateError::OperationFailed(detail) => {
            assert_eq!(detail, "resolved entity is not a journal entity");
        }
        _ => panic!("expected operation failed"),
    }
}

#[tokio::test]
async fn index_plate_history_resolves_names_on_both_sides() {
    let journal = Journal::new();
    save_person(journal.path(), "p-1", "Grace Hopper");
    save_person(journal.path(), "p-2", "Alan Turing");
    seed_edge_rows(
        journal.path(),
        &[("p-1", "p-2", "works-with", Some("20260501"), "a")],
    );
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=Grace%20Hopper&peer=Alan%20Turing",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["entity_id"], "p-1");
    assert_eq!(body["peer_id"], "p-2");
}

#[tokio::test]
async fn index_plate_ambiguous_name_returns_candidates_without_writing_ambiguities() {
    let journal = Journal::new();
    save_person(journal.path(), "sarah-connor", "Sarah Connor");
    save_person(journal.path(), "sarah-lee", "Sarah Lee");
    let ambiguities = journal.path().join("entities/ambiguities.jsonl");
    let before = fs::read(&ambiguities).ok();
    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=Sarah").await;
    assert_eq!(status, 200);
    assert_ne!(status, 501);
    assert!(status < 400);
    assert_eq!(body["resolved"], Value::Null);
    assert_eq!(body["query"], "Sarah");
    let candidates = body["candidates"].as_array().expect("candidates");
    assert!(candidates.len() >= 2);
    assert!(
        candidates.iter().all(|candidate| {
            candidate.get("id").is_some()
                && candidate.get("name").is_some()
                && candidate.get("type").is_some()
        }),
        "candidates carry id/name/type: {candidates:?}"
    );
    assert_eq!(fs::read(&ambiguities).ok(), before);
    assert!(!ambiguities.exists());
}

#[tokio::test]
async fn index_plate_network_and_history_require_entity_param() {
    let journal = Journal::new();
    for path in [
        "/app/entities/api/network",
        "/app/entities/api/network?entity=",
        "/app/entities/api/history",
        "/app/entities/api/history?entity=",
    ] {
        let (status, body) = call(journal.path(), path).await;
        assert_oracle_refusal(
            &format!("index_plate:missing-entity:{path}"),
            (status, body.clone()),
            "missing_required_field",
            400,
        );
        assert_eq!(body["detail"], "entity is required", "{path}");
    }
    assert!(!journal.path().join("indexer").exists());
}

#[tokio::test]
async fn index_plate_negative_limit_is_invalid_request() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(journal.path(), &[]);
    assert_oracle_refusal(
        "index_plate:network:negative-limit",
        call(
            journal.path(),
            "/app/entities/api/network?entity=person-ada&limit=-1",
        )
        .await,
        "invalid_request_value",
        400,
    );
}

#[tokio::test]
async fn index_plate_network_bounds_reject_before_resolution() {
    let journal = Journal::new();
    let cases = [
        ("limit=-1", "limit must be between 0 and 100"),
        ("limit=101", "limit must be between 0 and 100"),
        (
            "evidence_limit=-1",
            "evidence_limit must be between 0 and 5",
        ),
        ("evidence_limit=6", "evidence_limit must be between 0 and 5"),
        (
            "limit=9223372036854775808",
            "limit must be between 0 and 100",
        ),
        (
            "evidence_limit=9223372036854775808",
            "evidence_limit must be between 0 and 5",
        ),
        (
            "limit=-9223372036854775809",
            "limit must be between 0 and 100",
        ),
    ];
    for (query_param, expected_detail) in cases {
        let (status, body) = call(
            journal.path(),
            &format!("/app/entities/api/network?entity=Nobody&{query_param}"),
        )
        .await;
        assert_eq!(status, 400, "for query param: {query_param}");
        assert_eq!(body["reason_code"], "invalid_request_value");
        assert_eq!(body["error"], "Entity request refused");
        assert_eq!(body["detail"], expected_detail);
        assert!(!journal.path().join("indexer").exists());
    }

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=Nobody&limit=101",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["resolved"], Value::Null);
    assert_eq!(body["query"], "Nobody");
    assert!(!body.to_string().contains("must be between"));

    let (status, body) = call(journal.path(), "/app/entities/api/overview?limit=101").await;
    assert_eq!(status, 503);
    assert_eq!(body["reason_code"], "edge_index_unavailable");
    assert!(
        !body["detail"]
            .as_str()
            .unwrap_or("")
            .contains("must be between")
    );
}

#[tokio::test]
async fn index_plate_network_empty_index_returns_zero_neighbors() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    seed_edge_rows(journal.path(), &[]);
    let (status, body) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["total_neighbors"], 0);
    assert_eq!(body["neighbors"], json!([]));
}

#[tokio::test]
async fn index_plate_include_principal_toggles_principal_neighbor() {
    let journal = Journal::new();
    save_person(journal.path(), "person-ada", "Ada Lovelace");
    save_person(journal.path(), "person-bob", "Bob");
    solstone_core_entity::save_entity_identity(
        journal.path(),
        "owner-dir",
        &json!({"id":"owner-dir","name":"Owner","type":"Person","is_principal":true}),
        None,
    )
    .unwrap();
    seed_edge_rows(
        journal.path(),
        &[
            (
                "person-ada",
                "person-bob",
                "works-with",
                Some("20260501"),
                "a",
            ),
            (
                "person-ada",
                "owner-dir",
                "spoke-with",
                Some("20260501"),
                "b",
            ),
        ],
    );
    let neighbor_ids = |body: &Value| {
        body["neighbors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|neighbor| neighbor["entity_id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let (_, omitted) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada",
    )
    .await;
    assert!(!neighbor_ids(&omitted).contains(&"owner-dir".to_owned()));
    assert!(neighbor_ids(&omitted).contains(&"person-bob".to_owned()));
    let (_, excluded) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada&include_principal=False",
    )
    .await;
    assert!(!neighbor_ids(&excluded).contains(&"owner-dir".to_owned()));
    let (_, included) = call(
        journal.path(),
        "/app/entities/api/network?entity=person-ada&include_principal=True",
    )
    .await;
    assert!(neighbor_ids(&included).contains(&"owner-dir".to_owned()));
}

#[tokio::test]
async fn representative_routes_require_an_access_basis_extension() {
    // Every route handler must extract AccessBasis before it can apply its currently-permissive
    // access check. These representative paths span entity reads, mutations, curation, and delete.
    let journal = Journal::new();
    let router = crate::router(journal.path());
    for (method, uri, body) in [
        ("GET", "/app/entities/api/state", ""),
        ("GET", "/app/curation/api/facet/candidates", ""),
        ("DELETE", "/app/entities/api/journal/entity/a", ""),
    ] {
        let (status, _) = request_without_access_basis(&router, method, uri, body).await;
        assert_eq!(
            status, 500,
            "{method} {uri} must reject a request with no AccessBasis extension"
        );
    }
}

#[tokio::test]
async fn access_gate_missing_basis_uses_axums_extension_rejection_across_route_families() {
    // Every handler is required to extract AccessBasis, even while require_access is permissive.
    let journal = Journal::new();
    let router = crate::router(journal.path());
    let expected = "Missing request extension: Extension of type \
`solstone_core_convey_http::identity::AccessBasis` was not found. Perhaps you forgot to add it? \
See `axum::Extension`.";
    for (method, uri, body) in [
        ("GET", "/app/entities/api/state", ""),
        (
            "POST",
            "/app/entities/api/work/observe",
            r#"{"name":"Alice","content":"seen"}"#,
        ),
        ("GET", "/app/curation/api/facet/candidates", ""),
        ("DELETE", "/app/entities/api/journal/entity/a", ""),
    ] {
        let (status, rejection) = request_without_access_basis(&router, method, uri, body).await;
        assert_eq!(status, 500, "{method} {uri}: missing AccessBasis status");
        assert_eq!(
            rejection, expected,
            "{method} {uri}: missing AccessBasis rejection body"
        );
    }
}

fn synthetic_lock_timeout() -> solstone_core_entity::LockError {
    solstone_core_entity::LockError::Timeout(solstone_core_entity::LockTimeout {
        path: PathBuf::from("health/locks/test"),
        timeout: Duration::from_millis(1),
    })
}

#[tokio::test]
async fn state_has_copy_and_attendance() {
    let j = Journal::new();
    let (_, v) = call(j.path(), "/app/entities/api/state").await;
    assert_eq!(
        v["attendance_kinds"],
        json!(["attended-with", "co-present", "scheduled-with"])
    );
    for key in [
        "ENT_SCOPE_SHOWING",
        "ENT_SCOPE_EMPTY_TITLE",
        "ENT_SCOPE_EMPTY_BODY",
        "ENT_SCOPE_EMPTY_ACTION",
        "ENT_SCOPE_FACET_MISSING",
    ] {
        let value = v["entities_copy"][key].as_str();
        assert!(
            value.is_some_and(|value| !value.is_empty()),
            "missing or empty scope copy key: {key}"
        );
    }
    for key in [
        "ENT_CONN_ROW_META_SCHEDULED",
        "ENT_CONN_CALENDAR_ONLY",
        "ENT_CONN_SUMMARY_CALENDAR",
    ] {
        let value = v["entities_copy"][key].as_str();
        assert!(
            value.is_some_and(|value| !value.is_empty()),
            "missing or empty copy key: {key}"
        );
    }
}
#[tokio::test]
async fn types_are_exact() {
    let j = Journal::new();
    let (_, v) = call(j.path(), "/app/entities/api/types").await;
    assert_eq!(
        v["types"],
        json!([{"name":"Person"},{"name":"Company"},{"name":"Project"},{"name":"Tool"},{"name":"Place"}])
    );
}
#[tokio::test]
async fn facet_lists_attached() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (_, v) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(v["attached"][0]["name"], "Alice");
    assert!(v["attached"][0].get("observation_count").is_some());
}
#[tokio::test]
async fn facet_list_checks_voiceprint_in_resolved_entity_directory() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/old_directory/entity.json",
        json!({"id":"effective_id","name":"Alice","type":"Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/old_directory/entity.json",
        json!({"entity_id":"effective_id"}),
    );
    write_raw(
        j.path(),
        "entities/old_directory/voiceprints.npz",
        b"native",
    );
    let (_, listed) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(listed["attached"][0]["id"], "effective_id");
    assert_eq!(listed["attached"][0]["has_voiceprint"], true);
}
#[tokio::test]
async fn detected_has_total() {
    let j = Journal::new();
    write(
        j.path(),
        "facets/work/entities/20260101.jsonl",
        json!({"name":"Bob","type":"Person"}),
    );
    let (_, v) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(v["total"], 1);
}
#[tokio::test]
async fn merge_candidates_filter() {
    let j = Journal::new();
    fs::create_dir_all(j.path().join("entities")).unwrap();
    fs::write(
        j.path().join("entities/review-candidates.jsonl"),
        "{\"facet\":\"work\",\"status\":\"open\"}\n{\"facet\":\"home\",\"status\":\"open\"}\n",
    )
    .unwrap();
    let (_, v) = call(
        j.path(),
        "/app/entities/api/merge-candidates?facet=work&status=open",
    )
    .await;
    assert_eq!(v["total"], 1);
}
#[tokio::test]
async fn curation_candidates_have_total() {
    let j = Journal::new();
    fs::create_dir_all(j.path().join("facets")).unwrap();
    fs::write(
        j.path().join("facets/review-candidates.jsonl"),
        "{\"name_key\":\"work\"}\n",
    )
    .unwrap();
    let (_, v) = call(j.path(), "/app/curation/api/facet/candidates").await;
    assert_eq!(v["total"], 1);
}
#[tokio::test]
async fn journal_entity_reads_identity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (_, v) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(v["entity"]["name"], "Alice");
}
#[tokio::test]
async fn journal_entity_missing_refuses() {
    let j = Journal::new();
    let (s, v) = call(j.path(), "/app/entities/api/journal/entity/nope").await;
    assert_eq!(s, 404);
    assert_eq!(v["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn update_journal_entity_persists_name_change() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/journal/entity/a",
        json!({"name":"Alicia"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["success"], true);
    assert_eq!(response["entity"]["name"], "Alicia");
    let (_, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(entity["entity"]["name"], "Alicia");
}

#[tokio::test]
async fn update_journal_entity_skips_noop_without_touching_storage() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/a/entity.json",
        json!({"id":"a","name":"Alice","type":"Person","updated_at":123}),
    );
    let path = j.path().join("entities/a/entity.json");
    let before = fs::read(&path).unwrap();
    let (status, response) = put(
        j.path(),
        "/app/entities/api/journal/entity/a",
        json!({"name":"Alice"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        response,
        json!({"success":true,"message":"No changes made"})
    );
    assert_eq!(fs::read(path).unwrap(), before);
}

#[tokio::test]
async fn update_journal_entity_parses_comma_delimited_akas() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (_, response) = put(
        j.path(),
        "/app/entities/api/journal/entity/a",
        json!({"aka":" Al, Ally, , A. "}),
    )
    .await;
    assert_eq!(response["entity"]["aka"], json!(["Al", "Ally", "A."]));
    let (_, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(entity["entity"]["aka"], json!(["Al", "Ally", "A."]));
}

#[tokio::test]
async fn update_journal_entity_refuses_invalid_type() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (_, response) = put(
        j.path(),
        "/app/entities/api/journal/entity/a",
        json!({"type":"Organization"}),
    )
    .await;
    assert_eq!(response["reason_code"], "invalid_entity_type");
}

#[tokio::test]
async fn update_journal_entity_refuses_unknown_entity() {
    let j = Journal::new();
    let (status, response) = put(
        j.path(),
        "/app/entities/api/journal/entity/missing",
        json!({"name":"Alice"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

fn seed_person_in(root: &Path, folder: &str, id: &str, name: &str) {
    write(
        root,
        &format!("entities/{folder}/entity.json"),
        json!({"id":id,"name":name,"type":"Person","aka":[format!("{name} alias")]}),
    );
}

fn person_folders(root: &Path) -> Vec<String> {
    let mut names = fs::read_dir(root.join("entities"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with('.') && root.join("entities").join(name).is_dir())
        .collect::<Vec<_>>();
    names.sort();
    names
}

fn person(root: &Path, folder: &str) -> Value {
    serde_json::from_slice(&fs::read(root.join(format!("entities/{folder}/entity.json"))).unwrap())
        .unwrap()
}

#[tokio::test]
async fn update_journal_entity_edits_the_folder_it_names_and_no_other() {
    let j = Journal::new();
    // One folder's id is the name of another person's folder, and another's
    // names no folder.
    seed_person_in(j.path(), "a", "b", "One");
    seed_person_in(j.path(), "c", "a", "Two");
    seed_person_in(j.path(), "e", "f", "Three");
    let bystander = fs::read(j.path().join("entities/c/entity.json")).unwrap();

    for (folder, id) in [("a", "b"), ("e", "f")] {
        let uri = format!("/app/entities/api/journal/entity/{folder}");
        let (status, response) = put(
            j.path(),
            &uri,
            json!({"name":"New","type":"Person","aka":[]}),
        )
        .await;
        assert_eq!((status, &response["success"]), (200, &json!(true)));
        let saved = person(j.path(), folder);
        assert_eq!(
            (&saved["id"], &saved["name"], &saved["aka"]),
            (&json!(id), &json!("New"), &json!([]))
        );
        let (_, read) = call(j.path(), &uri).await;
        assert_eq!(read["entity"]["name"], "New");
        assert_eq!(
            solstone_core_entity::read_visible_history(j.path(), folder)
                .unwrap()
                .len(),
            1
        );
    }
    assert_eq!(
        fs::read(j.path().join("entities/c/entity.json")).unwrap(),
        bystander
    );
    assert!(
        solstone_core_entity::read_visible_history(j.path(), "c")
            .unwrap()
            .is_empty()
    );
    assert_eq!(person_folders(j.path()), ["a", "c", "e"]);
}

#[tokio::test]
async fn update_journal_entity_refuses_the_folder_a_shared_id_doesnt_name() {
    let j = Journal::new();
    seed_person_in(j.path(), "a", "shared", "One");
    seed_person_in(j.path(), "c", "shared", "Two");
    let named = solstone_core_entity::read_identity_map(j.path())
        .unwrap()
        .resolved["shared"]
        .clone();
    let other = if named == "a" { "c" } else { "a" };
    let before = [person(j.path(), "a"), person(j.path(), "c")];

    let (status, response) = put(
        j.path(),
        &format!("/app/entities/api/journal/entity/{other}"),
        json!({"name":"New"}),
    )
    .await;
    assert_eq!(status, 500);
    assert_eq!(response["reason_code"], "entity_operation_failed");
    assert_eq!([person(j.path(), "a"), person(j.path(), "c")], before);

    let (status, _) = put(
        j.path(),
        &format!("/app/entities/api/journal/entity/{named}"),
        json!({"name":"New"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(person(j.path(), &named)["name"], "New");
    assert_ne!(person(j.path(), other)["name"], "New");
    assert_eq!(person_folders(j.path()), ["a", "c"]);
}

#[test]
fn an_edit_is_refused_when_its_folder_changed_after_it_was_read() {
    let j = Journal::new();
    let read = |folder: &str| {
        solstone_core_entity::read_entity_identity(j.path(), folder)
            .unwrap()
            .unwrap()
            .value()
            .clone()
    };
    let save = |folder: &str, before: &Value| {
        let mut after = before.clone();
        after["name"] = json!("New");
        solstone_core_entity::save_entity_identity_in_folder(j.path(), folder, before, &after)
    };
    seed_person_in(j.path(), "a", "a", "Alice");
    let before = read("a");

    // Another change landed first.
    seed_person_in(j.path(), "a", "a", "Alicia");
    assert!(save("a", &before).unwrap().is_none());
    assert_eq!(person(j.path(), "a")["name"], "Alicia");

    // Another person took the folder.
    seed_person_in(j.path(), "a", "other", "Alice");
    assert!(save("a", &before).unwrap().is_none());
    assert_eq!(person(j.path(), "a")["name"], "Alice");

    // The folder is gone, and no edit brings it back.
    fs::remove_dir_all(j.path().join("entities/a")).unwrap();
    assert!(save("a", &before).unwrap().is_none());
    assert!(!j.path().join("entities/a").exists());

    seed_person_in(j.path(), "a", "a", "Alice");
    assert!(save("a", &before).unwrap().unwrap().changed);
    assert_eq!(person(j.path(), "a")["name"], "New");
}

/// Two edits that overlap: the second read the entity before the first saved.
#[tokio::test]
async fn an_edit_that_lost_to_another_says_the_entity_changed() {
    let j = Journal::new();
    seed_person_in(j.path(), "a", "a", "Alice");
    let read = || {
        solstone_core_entity::read_entity_identity(j.path(), "a")
            .unwrap()
            .unwrap()
            .value()
            .clone()
    };
    let save = |before: &Value| {
        let mut after = before.clone();
        after["name"] = json!("Second");
        let saved =
            solstone_core_entity::save_entity_identity_in_folder(j.path(), "a", before, &after);
        crate::router::identity_edit_response(saved, after)
    };
    let before = read();
    let (status, _) = put(
        j.path(),
        "/app/entities/api/journal/entity/a",
        json!({"name":"First"}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, answer) = response_value(save(&before)).await;
    assert_eq!(
        (status, &answer["reason_code"]),
        (409, &json!("entity_changed"))
    );
    assert_eq!(person(j.path(), "a")["name"], "First");

    // A record that can't be read didn't change: it's damaged.
    let current = read();
    write_raw(j.path(), "entities/a/entity.json", b"{");
    let (status, answer) = response_value(save(&current)).await;
    assert_eq!(status, 500);
    assert_ne!(answer["reason_code"], "entity_changed");
}

#[tokio::test]
async fn your_own_entity_stays_a_person() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/ines/entity.json",
        json!({"id":"ines","name":"Ines","type":"Person","is_principal":true}),
    );
    write(j.path(), "facets/work/facet.json", json!({"title":"Work"}));
    seed_facet_entity(j.path(), "work", "ines");
    let one = "/app/entities/api/journal/entity/ines";
    let in_facet = "/app/entities/api/work/update";
    for (uri, body) in [
        (one, json!({"name":"Ines B","type":"Tool"})),
        (
            in_facet,
            json!({"old_name":"Ines","new_name":"Ines B","type":"Tool"}),
        ),
    ] {
        let (status, answer) = put(j.path(), uri, body).await;
        assert_eq!(status, 400, "{uri}: {answer}");
        let kept = person(j.path(), "ines");
        assert_eq!(kept["name"], "Ines", "{uri}");
        assert_eq!(kept["type"], "Person", "{uri}");
        assert_eq!(kept["is_principal"], true, "{uri}");
    }
    let (status, _) = put(j.path(), one, json!({"name":"Ines B","type":"Person"})).await;
    assert_eq!(status, 200);
    assert_eq!(person(j.path(), "ines")["is_principal"], true);
}

#[tokio::test]
async fn legacy_type_survives_edits_but_cannot_be_assigned_or_restored() {
    let j = Journal::new();
    let root = j.path();
    let url = "/app/entities/api/journal/entity/a";
    let version = solstone_core_entity::save_entity_identity(
        root,
        "a",
        &json!({"id":"a","name":"Alice","type":"Book"}),
        None,
    )
    .unwrap()
    .event
    .unwrap()["version_id"]
        .clone();
    let link = |kind: &str| json!({"entity_id":"a","folder":"a","name":"Alice","type":kind});
    assert_eq!(
        post(root, "/app/entities/api/work", link("Animal")).await.1["reason_code"],
        "invalid_entity_type"
    );
    assert_eq!(
        post(root, "/app/entities/api/work", link("Book")).await.0,
        201
    );
    let (status, entity) = put(root, url, json!({"aka":"Al"})).await;
    assert_eq!(status, 200);
    assert_eq!(entity["entity"]["type"], "Book");
    let (_, bad) = put(
        root,
        "/app/entities/api/work/update",
        json!({"old_name":"Alice","new_name":"Bob","type":"Vehicle"}),
    )
    .await;
    assert_eq!(bad["reason_code"], "invalid_entity_type");
    assert_eq!(put(root, url, json!({"type":"Company"})).await.0, 200);
    let (_, bad) = post(
        root,
        &format!("{url}/restore"),
        json!({"version_id":version}),
    )
    .await;
    assert_eq!(bad["reason_code"], "invalid_entity_type");
    let (_, saved) = call(root, url).await;
    assert_eq!(saved["entity"]["type"], "Company");
    assert_eq!(saved["entity"]["name"], "Alice");
}

#[tokio::test]
async fn restore_journal_entity_version_restores_a_history_snapshot() {
    let j = Journal::new();
    let before = json!({"id":"a","name":"Before","type":"Person"});
    let version = solstone_core_entity::save_entity_identity(j.path(), "a", &before, None)
        .unwrap()
        .event
        .unwrap()["version_id"]
        .as_str()
        .unwrap()
        .to_owned();
    solstone_core_entity::save_entity_identity(
        j.path(),
        "a",
        &json!({"id":"a","name":"After","type":"Person"}),
        None,
    )
    .unwrap();

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/restore",
        json!({"version_id":version}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["restored"], true);
    assert_eq!(response["entity"]["name"], "Before");
    assert_eq!(response["event"]["kind"], "restore");
    let (_, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(entity["entity"]["name"], "Before");
}

#[tokio::test]
async fn restore_journal_entity_version_refuses_unknown_entity() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/missing/restore",
        json!({"version_id":"v1"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn restore_journal_entity_version_refuses_unknown_version() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/restore",
        json!({"version_id":"missing"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn restore_journal_entity_version_requires_version_id() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/restore",
        json!({}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn restore_journal_entity_version_refuses_hidden_entity() {
    let j = Journal::new();
    let version = solstone_core_entity::save_entity_identity(
        j.path(),
        "a",
        &json!({"id":"a","name":"Before","type":"Person"}),
        Some(&solstone_core_entity::EntityOperationContext {
            kind: solstone_core_entity::EntityOperationKind::Create,
            caller: Value::Null,
            actor: Value::Null,
            metadata: json!({}),
        }),
    )
    .unwrap()
    .event
    .unwrap()["version_id"]
        .as_str()
        .unwrap()
        .to_owned();

    post(
        j.path(),
        "/app/entities/api/journal/entity/a/block",
        json!({}),
    )
    .await;

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/restore",
        json!({"version_id": version}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "entity_blocked");
}

#[tokio::test]
async fn block_journal_entity_fails_with_record_damaged_on_corrupt_relationship() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let bad_file = j.path().join("facets/work/entities/a/entity.json");
    fs::write(&bad_file, b"not valid json").unwrap();

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/block",
        json!({}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_record_damaged");
    let detail = response["detail"].as_str().unwrap();
    assert_eq!(detail, "facets/work/entities/a/entity.json");
    assert!(!detail.contains(j.path().to_str().unwrap()));
}

#[tokio::test]
async fn block_journal_entity_blocks_and_detaches_facet_links() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/block",
        json!({}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["facets_detached"], json!(["work"]));
    let (_, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(entity["entity"]["blocked"], true);
    let links =
        solstone_core_facets::list_scoped_facet_entities(j.path(), "work", true, true).unwrap();
    assert_eq!(links.len(), 1);
    assert!(links[0].detached);
}

#[tokio::test]
async fn block_journal_principal_is_operation_failed_at_bad_request() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/owner/entity.json",
        json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
    );
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/owner/block",
        json!({}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "entity_operation_failed");
}

#[tokio::test]
async fn unblock_journal_entity_clears_blocked_state() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (_, blocked) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/block",
        json!({}),
    )
    .await;
    assert_eq!(blocked["facets_detached"], json!(["work"]));
    let (status, event) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/unblock",
        json!({}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(event["kind"], "update");
    let (_, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(entity["entity"]["blocked"], false);
}

#[tokio::test]
async fn unblock_open_entity_is_operation_failed_at_bad_request() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/unblock",
        json!({}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "entity_operation_failed");
}

#[tokio::test]
async fn bulk_routes_pairing_peer_rejected_with_agent_unavailable() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");

    let peer = AccessBasis::PairingPeer {
        carrier: Carrier::Direct,
    };

    let (status, response) = post_with_access(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-peer-test", "ids": ["a"]}),
        peer.clone(),
    )
    .await;
    assert_eq!(status, 503);
    assert_eq!(response["reason_code"], "agent_unavailable");

    let (status, response) = post_with_access(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-peer-test", "limit": 10}),
        peer,
    )
    .await;
    assert_eq!(status, 503);
    assert_eq!(response["reason_code"], "agent_unavailable");
}

#[tokio::test]
async fn bulk_routes_missing_required_fields_return_bad_request() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");

    // Block missing operation
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"ids": ["a"]}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "missing_required_field");

    // Block missing ids
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-op"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "missing_required_field");

    // Unblock missing operation
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"limit": 10}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "missing_required_field");

    // Unblock missing limit
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-op"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn bulk_routes_invalid_request_values_and_types_return_bad_request() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");

    // Block non-object body
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!("not an object"),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Block operation not string
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": 123, "ids": ["a"]}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Block ids not array
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-op", "ids": "a"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Block ids element not string
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-op", "ids": [123]}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Block ids empty
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-op", "ids": []}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Unblock non-object body
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!([1, 2, 3]),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Unblock operation not string
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": true, "limit": 10}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Unblock limit not integer
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-op", "limit": "10"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");

    // Unblock limit zero
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-op", "limit": 0}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn bulk_undo_unused_operation_then_block_same_operation_fails_with_operation_undone() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");

    // Undo unused operation
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-unused-then-block", "limit": 10}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["restored"].as_array().unwrap().len(), 0);

    // Block with same operation fails with 409 operation_undone
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-unused-then-block", "ids": ["a"]}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "operation_undone");
}

#[tokio::test]
async fn bulk_block_principal_entity_protected() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    write(
        j.path(),
        "entities/owner/entity.json",
        json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
    );

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-protect-principal", "ids": ["a", "owner"]}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "principal_entity_protected");
}

#[tokio::test]
async fn bulk_block_fails_with_entity_record_damaged_on_corrupt_relationship() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let bad_file = j.path().join("facets/work/entities/a/entity.json");
    fs::write(&bad_file, b"not valid json").unwrap();

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-damaged-rel", "ids": ["a"]}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_record_damaged");
    let detail = response["detail"].as_str().unwrap();
    assert_eq!(detail, "facets/work/entities/a/entity.json");
    assert!(!detail.contains(j.path().to_str().unwrap()));
}

#[tokio::test]
async fn bulk_block_and_unblock_localhost_success() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation": "bulk-happy-path", "ids": ["a"]}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["hidden"], json!(["a"]));
    assert!(response["already_hidden"].as_array().unwrap().is_empty());

    let (status, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(status, 200);
    assert_eq!(entity["entity"]["blocked"], true);

    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation": "bulk-happy-path", "limit": 10}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["restored"].as_array().unwrap().len(), 1);
    assert_eq!(response["restored"][0]["id"], "a");

    let (status, entity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(status, 200);
    assert_eq!(entity["entity"]["blocked"], false);
}

#[tokio::test]
async fn journal_lists_entities() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_entity(j.path(), "b", "Bob");
    let (_, v) = call(j.path(), "/app/entities/api/journal").await;
    assert_eq!(v["entities"].as_array().unwrap().len(), 2);
}

fn seed_typed_entity(root: &Path, id: &str, name: &str, entity_type: &str) {
    write(
        root,
        &format!("entities/{id}/entity.json"),
        json!({"id":id,"name":name,"type":entity_type}),
    );
}

fn summary_ids(body: &Value) -> Vec<String> {
    body["items"]
        .as_array()
        .expect("items is an array")
        .iter()
        .map(|item| item["id"].as_str().expect("item id").to_owned())
        .collect()
}

fn seed_residue_typed_journal(root: &Path) {
    seed_typed_entity(root, "a", "Alice", "Person");
    seed_typed_entity(root, "b", "Acme", "Company");
    seed_typed_entity(root, "c", "Residue", "*3. misc/notes/todo triage (11");
    seed_typed_entity(root, "d", "Today", "Today (Fri)");
}

#[tokio::test]
async fn an_entity_with_no_type_is_listed_with_people() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/ada/entity.json",
        json!({"id": "ada", "name": "Ada"}),
    );
    seed_typed_entity(j.path(), "acme", "Acme", "Organization");
    let (status, people) = call(j.path(), "/app/entities/api/journal/summary?type=person").await;
    assert_eq!(status, 200);
    assert_eq!(summary_ids(&people), ["ada"]);
    assert_eq!(people["folder_counts"]["people"], 1);
    assert_eq!(people["folder_counts"]["other"], 0);
}

#[tokio::test]
async fn journal_summary_buckets_residue_types_and_keeps_the_stored_value() {
    let j = Journal::new();
    seed_residue_typed_journal(j.path());
    let (status, v) = call(j.path(), "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    assert_eq!(v["entity_total"], 4);
    assert_eq!(v["total"], 4);
    let buckets: Vec<(&str, u64)> = v["type_counts"]
        .as_array()
        .expect("type_counts is an array")
        .iter()
        .map(|row| {
            (
                row["bucket"].as_str().expect("bucket"),
                row["count"].as_u64().expect("count"),
            )
        })
        .collect();
    assert_eq!(buckets, vec![("person", 1), ("company", 1), ("other", 2)]);
    let residue = v["items"]
        .as_array()
        .expect("items is an array")
        .iter()
        .find(|item| item["id"] == "c")
        .expect("residue entity");
    assert_eq!(residue["type_bucket"], "other");
    assert_eq!(residue["type"], "*3. misc/notes/todo triage (11");
}

#[tokio::test]
async fn journal_summary_filters_by_bucket_and_by_name() {
    let j = Journal::new();
    seed_residue_typed_journal(j.path());
    let (_, other) = call(j.path(), "/app/entities/api/journal/summary?type=other").await;
    assert_eq!(other["total"], 2);
    assert_eq!(summary_ids(&other), vec!["c".to_owned(), "d".to_owned()]);
    assert_eq!(other["entity_total"], 4, "entity_total ignores the filter");
    let (_, named) = call(j.path(), "/app/entities/api/journal/summary?q=aC").await;
    assert_eq!(summary_ids(&named), vec!["b".to_owned()]);
    let (_, both) = call(
        j.path(),
        "/app/entities/api/journal/summary?type=person&q=zzz",
    )
    .await;
    assert_eq!(both["total"], 0);
    assert!(
        both["items"]
            .as_array()
            .expect("items is an array")
            .is_empty()
    );
}

#[tokio::test]
async fn journal_summary_finds_a_name_typed_without_its_accents() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "José Núñez");
    seed_entity(j.path(), "b", "Joss");
    for typed in ["jose", "JOSE%20nunez", "Jos%C3%A9"] {
        let url = format!("/app/entities/api/journal/summary?q={typed}");
        let (_, found) = call(j.path(), &url).await;
        assert_eq!(summary_ids(&found), vec!["a".to_owned()], "{typed}");
    }
}

#[tokio::test]
async fn journal_summary_breaks_page_ties_by_folder_in_both_orders() {
    let j = Journal::new();
    for i in 0..6 {
        seed_entity(
            j.path(),
            &format!("p{i}"),
            if i % 2 == 0 { "Lee" } else { "LEE" },
        );
    }
    for sort in ["", "&sort=name"] {
        let mut seen = Vec::new();
        for offset in [0, 2, 4] {
            let url = format!(
                "/app/entities/api/journal/summary?type=person&hidden=exclude&offset={offset}&limit=2{sort}"
            );
            let (status, page) = call(j.path(), &url).await;
            assert_eq!(status, 200);
            assert_eq!(page["total"], 6);
            seen.extend(summary_ids(&page));
        }
        assert_eq!(seen, ["p0", "p1", "p2", "p3", "p4", "p5"]);
    }
}

#[tokio::test]
async fn summary_and_tidy_share_detection_dates_but_muted_notes_prevent_hiding() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "plan", "plan.pdf");
    write(root, "facets/work/facet.json", json!({"title":"Work"}));
    seed_facet_entity(root, "work", "plan");
    seed_search_detected(
        root,
        "work",
        "20260105",
        &[json!({"id":"plan","type":"Person","name":"plan.pdf"})],
    );
    let summary = "/app/entities/api/journal/summary";
    let tidy = "/app/entities/api/journal/tidy-up";
    let (_, list) = call(root, summary).await;
    let (_, groups) = call(root, tidy).await;
    assert_eq!(list["items"][0]["last_active_day"], "20260105");
    assert_eq!(
        groups["id_shaped"]["items"][0]["last_active_day"],
        "20260105"
    );

    write(
        root,
        "facets/quiet/facet.json",
        json!({"title":"Quiet","muted":true}),
    );
    seed_facet_entity(root, "quiet", "plan");
    seed_moments(root, "quiet", "plan", &[(1, "note", "20260106")]);
    let (_, list) = call(root, summary).await;
    let (_, groups) = call(root, tidy).await;
    assert_eq!(list["items"][0]["total_observation_count"], 0);
    // The page draws a dot for each facet that isn't muted.
    let dots = list["items"][0]["facets"].as_array().unwrap();
    let muted = |name| &dots.iter().find(|dot| dot["name"] == name).unwrap()["muted"];
    assert_eq!(
        (muted("quiet"), muted("work")),
        (&json!(true), &Value::Null)
    );
    assert_eq!(groups["id_shaped"]["members"], json!([]));
}

#[tokio::test]
async fn journal_summary_pages_without_repeating_or_dropping_an_entity() {
    let j = Journal::new();
    for index in 0..5 {
        seed_typed_entity(
            j.path(),
            &format!("e{index}"),
            &format!("Entity {index}"),
            "Person",
        );
    }
    let mut seen = Vec::new();
    for offset in [0, 2, 4] {
        let (status, page) = call(
            j.path(),
            &format!("/app/entities/api/journal/summary?offset={offset}&limit=2"),
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(page["total"], 5);
        assert_eq!(page["offset"], offset);
        assert_eq!(page["limit"], 2);
        seen.extend(summary_ids(&page));
    }
    assert_eq!(
        seen,
        vec![
            "e0".to_owned(),
            "e1".to_owned(),
            "e2".to_owned(),
            "e3".to_owned(),
            "e4".to_owned()
        ]
    );
}

#[tokio::test]
async fn journal_summary_refuses_out_of_contract_paging_and_filter_values() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    assert_oracle_refusal(
        "summary limit ceiling",
        call(j.path(), "/app/entities/api/journal/summary?limit=101").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "summary negative offset",
        call(j.path(), "/app/entities/api/journal/summary?offset=-1").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "summary sort value",
        call(j.path(), "/app/entities/api/journal/summary?sort=sideways").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "summary type bucket",
        call(
            j.path(),
            "/app/entities/api/journal/summary?type=*3.%20ceo%2Fcfo",
        )
        .await,
        "invalid_entity_type",
        400,
    );
}

#[tokio::test]
async fn journal_summary_sorts_by_name_on_request() {
    let j = Journal::new();
    seed_typed_entity(j.path(), "z", "Zoe", "Person");
    seed_typed_entity(j.path(), "m", "Mallory", "Company");
    seed_typed_entity(j.path(), "a", "Anders", "Tool");
    let (_, v) = call(j.path(), "/app/entities/api/journal/summary?sort=name").await;
    assert_eq!(
        summary_ids(&v),
        vec!["a".to_owned(), "m".to_owned(), "z".to_owned()]
    );
}

#[tokio::test]
async fn journal_summary_carries_card_fields_without_facet_descriptions() {
    let journal = journal_assembly_fixture();
    let (status, summary) = call(journal.path(), "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    let items = summary["items"].as_array().expect("items is an array");
    assert_eq!(items.len(), 10);
    let expected: BTreeSet<String> = [
        "id",
        "entity_id",
        "name",
        "type",
        "type_bucket",
        "has_photo",
        "is_principal",
        "blocked",
        "total_observation_count",
        "last_active_ts",
        "last_active_day",
        "facets",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for item in items {
        assert_eq!(value_keys(item), expected, "summary item {}", item["id"]);
    }
    let ada = items
        .iter()
        .find(|item| item["id"] == "ada_lovelace")
        .expect("ada_lovelace summary row");
    let work = journal_facet(ada, "work");
    assert_eq!(
        value_keys(work),
        ["color", "name", "title"]
            .into_iter()
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
    );
    let personal = journal_facet(ada, "personal");
    assert_eq!(personal["detached"], true);
    // The detached `personal` relationship keeps its dot but stays out of the
    // badge count, exactly as the full read computes it.
    assert_eq!(ada["total_observation_count"], 2);
    assert_eq!(ada["last_active_day"], json!("20260115"));
    // The whole point of the summary read: no facet description text rides along.
    let serialized = serde_json::to_string(&summary).expect("summary serializes");
    assert!(
        !serialized.contains("Work context"),
        "summary must not carry facet descriptions"
    );
    // Blocked entities keep their card but never count toward a facet roster tally.
    assert_eq!(summary["facet_counts"]["work"], 5);
    assert_eq!(summary["facet_counts"]["empty_title"], 1);
    assert_eq!(
        summary["facet_counts"]["personal"],
        Value::Null,
        "a detached-only facet has no attached entities to tally"
    );
}

fn journal_assembly_fixture() -> Journal {
    let journal = Journal::new();
    let root = journal.path();
    write(
        root,
        "config/journal.json",
        json!({"setup":{"completed_at":1750000000}}),
    );
    for (facet, declaration) in [
        ("work", json!({"description":"Work context"})),
        (
            "personal",
            json!({"title":"Personal Life","color":"#ff0000","emoji":"🏠"}),
        ),
        ("empty_title", json!({"title":"","color":""})),
    ] {
        write(root, &format!("facets/{facet}/facet.json"), declaration);
    }
    write_raw(root, "facets/broken_facet/facet.json", b"not json");
    for (entity_dir, identity) in [
        (
            "ada_lovelace",
            json!({"id":"ada_lovelace","name":"Ada Lovelace","type":"Person","aka":["Ada"]}),
        ),
        (
            "grace_hopper",
            json!({"id":"grace_hopper","name":"Grace Hopper"}),
        ),
        (
            "principal_one",
            json!({"id":"principal_one","name":"Principal One","type":"Person","is_principal":true}),
        ),
        (
            "blocked_one",
            json!({"id":"blocked_one","name":"Blocked One","blocked":true}),
        ),
        (
            "margaret_hamilton",
            json!({"id":"margaret_hamilton","name":"Margaret Hamilton"}),
        ),
        (
            "control_kathryn",
            json!({"id":"control_kathryn","name":"Control Kathryn"}),
        ),
        (
            "dir_alpha",
            json!({"id":"ident_beta","name":"Kathryn Johnson","type":"Person"}),
        ),
        ("dup_a", json!({"id":"shared_ident","name":"Dup A"})),
        ("dup_b", json!({"id":"shared_ident","name":"Dup B"})),
        ("line_probe", json!({"id":"line_probe","name":"Line Probe"})),
    ] {
        write(
            root,
            &format!("entities/{entity_dir}/entity.json"),
            identity,
        );
    }
    write_raw(root, "entities/broken_entity/entity.json", b"not json");
    for (facet, relationship_dir, relationship) in [
        (
            "work",
            "ada_lovelace",
            json!({"entity_id":"ada_lovelace","last_seen":"20260115","attached_at":"2026-07-01","updated_at":1769000000000i64}),
        ),
        (
            "personal",
            "ada_lovelace",
            json!({"entity_id":"ada_lovelace","detached":true,"last_seen":"20260820"}),
        ),
        (
            "empty_title",
            "ada_lovelace",
            json!({"entity_id":"ada_lovelace"}),
        ),
        (
            "broken_facet",
            "ada_lovelace",
            json!({"entity_id":"ada_lovelace"}),
        ),
        ("work", "margaret_hamilton", json!({"last_seen":"20260601"})),
        (
            "work",
            "control_kathryn",
            json!({"entity_id":"control_kathryn"}),
        ),
        (
            "work",
            "katherine_johnson",
            json!({"entity_id":"ident_beta"}),
        ),
        ("work", "line_probe", json!({"entity_id":"line_probe"})),
        (
            "nofacetjson",
            "grace_hopper",
            json!({"entity_id":"grace_hopper"}),
        ),
    ] {
        write(
            root,
            &format!("facets/{facet}/entities/{relationship_dir}/entity.json"),
            relationship,
        );
    }
    write_raw(
        root,
        "facets/work/entities/broken_rel/entity.json",
        b"not json",
    );
    for (facet, relationship_dir, observations) in [
        ("work", "ada_lovelace", b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n".as_slice()),
        (
            "personal",
            "ada_lovelace",
            b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n{\"id\":4,\"content\":\"d\",\"source_day\":\"20260101\"}\n{\"id\":5,\"content\":\"e\",\"source_day\":\"20260101\"}\n".as_slice(),
        ),
        (
            "broken_facet",
            "ada_lovelace",
            b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n{\"id\":4,\"content\":\"d\",\"source_day\":\"20260101\"}\n{\"id\":5,\"content\":\"e\",\"source_day\":\"20260101\"}\n{\"id\":6,\"content\":\"f\",\"source_day\":\"20260101\"}\n{\"id\":7,\"content\":\"g\",\"source_day\":\"20260101\"}\n".as_slice(),
        ),
        ("work", "margaret_hamilton", b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n{\"id\":4,\"content\":\"d\",\"source_day\":\"20260101\"}\n".as_slice()),
        ("work", "control_kathryn", b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n".as_slice()),
        ("work", "katherine_johnson", b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n".as_slice()),
        ("work", "line_probe", b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n".as_slice()),
        (
            "nofacetjson",
            "grace_hopper",
            b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260101\"}\n{\"id\":3,\"content\":\"c\",\"source_day\":\"20260101\"}\n{\"id\":4,\"content\":\"d\",\"source_day\":\"20260101\"}\n{\"id\":5,\"content\":\"e\",\"source_day\":\"20260101\"}\n{\"id\":6,\"content\":\"f\",\"source_day\":\"20260101\"}\n{\"id\":7,\"content\":\"g\",\"source_day\":\"20260101\"}\n{\"id\":8,\"content\":\"h\",\"source_day\":\"20260101\"}\n{\"id\":9,\"content\":\"i\",\"source_day\":\"20260101\"}\n".as_slice(),
        ),
    ] {
        write_raw(
            root,
            &format!("facets/{facet}/entities/{relationship_dir}/observations.jsonl"),
            observations,
        );
    }
    write_raw(root, "entities/ada_lovelace/voiceprints.npz", b"native");
    write_raw(
        root,
        "facets/work/entities/margaret_hamilton/voiceprints.npz",
        b"reference",
    );
    journal
}

fn journal_record<'a>(records: &'a [Value], id: &str) -> &'a Value {
    records
        .iter()
        .find(|record| record["id"] == id)
        .unwrap_or_else(|| panic!("missing journal record {id}"))
}

fn journal_facet<'a>(record: &'a Value, name: &str) -> &'a Value {
    record["facets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|facet| facet["name"] == name)
        .unwrap_or_else(|| panic!("missing facet {name}"))
}

fn value_keys(value: &Value) -> BTreeSet<String> {
    value.as_object().unwrap().keys().cloned().collect()
}

#[tokio::test]
async fn journal_entity_assembly_matches_the_recorded_oracle() {
    let journal = journal_assembly_fixture();
    let (status, response) = call(journal.path(), "/app/entities/api/journal").await;
    assert_eq!(status, 200);
    let records = response["entities"]
        .as_array()
        .expect("entities is an array");
    assert_eq!(records.len(), 10);
    assert!(records.iter().all(|record| record["id"] != "broken_entity"));

    let entity_keys: BTreeSet<_> = [
        "id",
        "entity_id",
        "name",
        "type",
        "aka",
        "is_principal",
        "blocked",
        "has_photo",
        "facets",
        "total_observation_count",
        "last_active_ts",
        "last_active_day",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let facet_keys: BTreeSet<_> = [
        "name",
        "title",
        "color",
        "emoji",
        "icon",
        "icon_svg",
        "description",
        "last_seen",
        "attached_at",
        "updated_at",
        "observation_count",
        "has_voiceprint",
        "last_active_ts",
        "last_active_day",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    for record in records {
        assert_eq!(value_keys(record), entity_keys);
        for facet in record["facets"].as_array().unwrap() {
            let mut expected = facet_keys.clone();
            if facet["detached"] == true {
                expected.insert("detached".to_owned());
            }
            assert_eq!(value_keys(facet), expected);
        }
    }

    // Activity is the latest source day: a link's `last_seen` day or the
    // day its observations are about. With none, it is unknown rather than
    // a stand-in date.
    let zone = solstone_core_journal_config::owner_zone(journal.path());
    let day_start = |day| solstone_core_entity::journal_day_start_ms(day, &zone).unwrap();
    let jan_1 = day_start("20260101");
    let jan_15 = day_start("20260115");
    let jun_1 = day_start("20260601");
    for (
        id,
        name,
        entity_type,
        aka,
        principal,
        blocked,
        observation_count,
        activity_ts,
        facet_count,
    ) in [
        (
            "ada_lovelace",
            "Ada Lovelace",
            "Person",
            json!(["Ada"]),
            false,
            false,
            2,
            Some(jan_15),
            3,
        ),
        (
            "control_kathryn",
            "Control Kathryn",
            "",
            json!([]),
            false,
            false,
            3,
            Some(jan_1),
            1,
        ),
        (
            "margaret_hamilton",
            "Margaret Hamilton",
            "",
            json!([]),
            false,
            false,
            4,
            Some(jun_1),
            1,
        ),
        (
            "line_probe",
            "Line Probe",
            "",
            json!([]),
            false,
            false,
            2,
            Some(jan_1),
            1,
        ),
        (
            "grace_hopper",
            "Grace Hopper",
            "",
            json!([]),
            false,
            false,
            0,
            None,
            0,
        ),
        (
            "principal_one",
            "Principal One",
            "Person",
            json!([]),
            true,
            false,
            0,
            None,
            0,
        ),
        (
            "blocked_one",
            "Blocked One",
            "",
            json!([]),
            false,
            true,
            0,
            None,
            0,
        ),
        ("dup_a", "Dup A", "", json!([]), false, false, 0, None, 0),
        ("dup_b", "Dup B", "", json!([]), false, false, 0, None, 0),
        (
            "dir_alpha",
            "Kathryn Johnson",
            "Person",
            json!([]),
            false,
            false,
            3,
            Some(jan_1),
            1,
        ),
    ] {
        let record = journal_record(records, id);
        assert_eq!(record["id"], id);
        assert_eq!(record["name"], name);
        assert_eq!(record["type"], entity_type);
        assert_eq!(record["aka"], aka);
        assert_eq!(record["is_principal"], principal);
        assert_eq!(record["blocked"], blocked);
        assert_eq!(record["total_observation_count"], observation_count);
        assert_eq!(record["facets"].as_array().unwrap().len(), facet_count);
        assert_eq!(record["last_active_ts"], json!(activity_ts), "{id}");
        assert_eq!(
            record["last_active_day"],
            json!(
                activity_ts.and_then(|ts| solstone_core_entity::last_active_day_for_ts(ts, &zone))
            ),
            "{id}"
        );
    }

    let ada = journal_record(records, "ada_lovelace");
    assert_eq!(
        ada["facets"]
            .as_array()
            .unwrap()
            .iter()
            .map(|facet| facet["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["personal", "work", "empty_title"],
    );
    let personal = journal_facet(ada, "personal");
    assert_eq!(personal["title"], "Personal Life");
    assert_eq!(personal["color"], "#ff0000");
    assert_eq!(personal["emoji"], "🏠");
    assert_eq!(personal["description"], "");
    assert_eq!(personal["last_seen"], "20260820");
    assert_eq!(personal["last_active_day"], "20260820");
    assert!(personal["attached_at"].is_null());
    assert!(personal["updated_at"].is_null());
    assert_eq!(personal["observation_count"], 5);
    assert_eq!(personal["detached"], true);
    let work = journal_facet(ada, "work");
    assert_eq!(work["title"], "work");
    assert_eq!(work["color"], "");
    assert_eq!(work["emoji"], "");
    assert_eq!(work["description"], "");
    assert_eq!(work["last_seen"], "20260115");
    assert_eq!(work["last_active_ts"], jan_15);
    assert_eq!(work["last_active_day"], "20260115");
    assert_eq!(work["attached_at"], "2026-07-01");
    assert_eq!(work["updated_at"], 1_769_000_000_000i64);
    assert_eq!(work["observation_count"], 2);
    let empty_title = journal_facet(ada, "empty_title");
    assert_eq!(empty_title["title"], "");
    assert_eq!(empty_title["color"], "");
    assert_eq!(empty_title["emoji"], "");
    assert_eq!(empty_title["description"], "");
    assert!(empty_title["last_seen"].is_null());
    assert!(empty_title["attached_at"].is_null());
    assert!(empty_title["updated_at"].is_null());
    assert_eq!(empty_title["observation_count"], 0);
    assert!(empty_title["last_active_ts"].is_null());
    assert!(empty_title["last_active_day"].is_null());
    for facet in ada["facets"].as_array().unwrap() {
        assert_eq!(facet["has_voiceprint"], true);
    }
    let margaret = journal_facet(journal_record(records, "margaret_hamilton"), "work");
    assert_eq!(margaret["has_voiceprint"], false);
    assert_eq!(margaret["last_seen"], "20260601");
    assert_eq!(margaret["last_active_day"], "20260601");
    assert_eq!(margaret["observation_count"], 4);
    let control = journal_facet(journal_record(records, "control_kathryn"), "work");
    assert_eq!(control["last_active_ts"], jan_1);
    assert_eq!(control["last_active_day"], "20260101");
    let line_probe = journal_facet(journal_record(records, "line_probe"), "work");
    assert_eq!(line_probe["observation_count"], 2);
    assert_eq!(line_probe["last_active_ts"], jan_1);
    assert_eq!(
        journal_facet(journal_record(records, "dir_alpha"), "work"),
        journal_facet(journal_record(records, "control_kathryn"), "work"),
    );
}

#[tokio::test]
async fn journal_entity_detail_uses_the_shared_assembled_record() {
    let journal = journal_assembly_fixture();
    let (_, list) = call(journal.path(), "/app/entities/api/journal").await;
    let records = list["entities"].as_array().unwrap();
    let (status, detail) = call(
        journal.path(),
        "/app/entities/api/journal/entity/ada_lovelace",
    )
    .await;
    assert_eq!(status, 200);
    assert!(detail.get("entity").is_some());
    let mut expected = journal_record(records, "ada_lovelace").clone();
    expected["photo_state"] = json!("none");
    expected["clue_facet"] = json!("work");
    expected["active_facet_count"] = json!(3);
    assert_eq!(detail["entity"], expected);
    for entity_dir in ["dir_alpha", "dup_a", "dup_b"] {
        assert_eq!(
            call(
                journal.path(),
                &format!("/app/entities/api/journal/entity/{entity_dir}")
            )
            .await
            .0,
            200
        );
    }
    for entity_id in ["ident_beta", "shared_ident"] {
        let (status, response) = call(
            journal.path(),
            &format!("/app/entities/api/journal/entity/{entity_id}"),
        )
        .await;
        assert_eq!(status, 404);
        assert_eq!(response["reason_code"], "entity_not_found");
    }
}
#[tokio::test]
async fn corrupt_ambiguities_refuse_as_operation_failed() {
    let j = Journal::new();
    fs::create_dir_all(j.path().join("entities")).unwrap();
    fs::write(
        j.path().join("entities/ambiguities.jsonl"),
        "{\"ambiguity_id\":\"x\"}\n",
    )
    .unwrap();
    let (_, v) = call(j.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(v["reason_code"], "entity_operation_failed");
}

#[tokio::test]
async fn ambiguities_list_and_filter_valid_rows() {
    let journal = Journal::new();
    let row = record_ambiguity_observation(
        journal.path(),
        &AmbiguityObservation {
            scope: json!({"kind":"facet","facet":"work"}),
            query: "Alic".to_owned(),
            normalized_query: "alic".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![json!({"id":"alice","name":"Alice","tier":5,"score":90.0})],
            origin: json!({"lane":"test","field":"entity"}),
        },
    )
    .unwrap();
    let (_, all) = call(journal.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(all["total"], 1);
    assert_eq!(all["items"][0]["ambiguity_id"], row["ambiguity_id"]);
    let (_, open) = call(journal.path(), "/app/entities/api/ambiguities?status=open").await;
    assert_eq!(open["total"], 1);
    let (_, resolved) = call(
        journal.path(),
        "/app/entities/api/ambiguities?status=resolved",
    )
    .await;
    assert_eq!(resolved["total"], 0);
    let (_, bad) = call(journal.path(), "/app/entities/api/ambiguities?status=bogus").await;
    assert_eq!(bad["reason_code"], "invalid_request_value");
}

/// The reason such a question gives is that nobody it names is saved as a
/// person, so it's asked again as soon as the owner says that one of them is.
#[tokio::test]
async fn a_question_about_who_spoke_is_asked_once_someone_it_names_becomes_a_person() {
    for uri in [
        "/app/entities/api/journal/entity/robin",
        "/app/entities/api/work/update",
    ] {
        let j = Journal::new();
        seed_facet_entity(j.path(), "work", "robin");
        write(
            j.path(),
            "entities/robin/entity.json",
            json!({"id":"robin","name":"Robin","type":"Company"}),
        );
        let asked = record_ambiguity_observation(
            j.path(),
            &AmbiguityObservation {
                scope: json!({"kind":"journal"}),
                query: "Rob".to_owned(),
                normalized_query: "rob".to_owned(),
                observed_tier: 5,
                ranked_candidates: vec![json!({"id":"robin","name":"Robin","tier":5,"score":90.0})],
                origin: json!({"lane":"apps.speakers.attribution","speaker_id":"spk_1"}),
            },
        )
        .unwrap();
        let set_aside = |row: &Value| row.pointer("/review/suppression/reason").cloned();
        assert_eq!(set_aside(&asked), Some(json!("speaker_type")));
        let (status, answer) = put(
            j.path(),
            uri,
            json!({"old_name":"Robin","new_name":"Robin","name":"Robin","type":"Person","aka_list":""}),
        )
        .await;
        assert_eq!(status, 200, "{uri}: {answer}");
        let rows = fs::read_to_string(j.path().join("entities/ambiguities.jsonl")).unwrap();
        let row: Value = serde_json::from_str(rows.trim()).unwrap();
        assert_eq!(set_aside(&row), None, "{uri}");
    }
}

#[tokio::test]
async fn a_question_about_who_spoke_is_asked_once_a_restored_version_is_a_person() {
    let j = Journal::new();
    for kind in ["Company", "Person", "Company"] {
        let robin = json!({"id":"robin","name":"Robin","type":kind});
        solstone_core_entity::save_entity_identity(j.path(), "robin", &robin, None).unwrap();
    }
    record_ambiguity_observation(
        j.path(),
        &AmbiguityObservation {
            scope: json!({"kind":"journal"}),
            query: "Rob".to_owned(),
            normalized_query: "rob".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![json!({"id":"robin","name":"Robin","tier":5,"score":90.0})],
            origin: json!({"lane":"apps.speakers.attribution","speaker_id":"spk_1"}),
        },
    )
    .unwrap();
    let set_aside = || {
        let rows = fs::read_to_string(j.path().join("entities/ambiguities.jsonl")).unwrap();
        let row: Value = serde_json::from_str(rows.trim()).unwrap();
        row.pointer("/review/suppression/reason").cloned()
    };
    assert_eq!(set_aside(), Some(json!("speaker_type")));
    let history = solstone_core_entity::read_visible_history(j.path(), "robin").unwrap();
    let person = history
        .iter()
        .find(|event| event.value()["identity_after"]["type"] == "Person")
        .unwrap();
    let (status, answer) = post(
        j.path(),
        "/app/entities/api/journal/entity/robin/restore",
        json!({"version_id": person.value()["version_id"]}),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
    assert_eq!(set_aside(), None);
}

fn seed_facet_ambiguity(root: &Path, query: &str) -> Value {
    record_ambiguity_observation(
        root,
        &AmbiguityObservation {
            scope: json!({"kind":"facet","facet":"work"}),
            query: query.to_owned(),
            normalized_query: query.to_lowercase(),
            observed_tier: 5,
            ranked_candidates: vec![json!({"id":"a","name":"Alice","tier":5,"score":90.0})],
            origin: json!({"lane":"test","field":"entity"}),
        },
    )
    .unwrap()
}

#[tokio::test]
async fn a_spelling_without_marks_is_visible_and_can_be_confirmed_or_dismissed() {
    use solstone_core_entity as entity;
    for action in ["resolve", "dismiss"] {
        let j = Journal::new();
        seed_entity(j.path(), "dung", "Dũng");
        seed_facet_entity(j.path(), "work", "dung");
        let people = [entity::EntityResolutionEntity {
            id: Some("dung".into()),
            name: "Dũng".into(),
            emails: vec![],
            aka: vec![],
            blocked: false,
        }];
        let resolve = || {
            entity::resolve_activity_name(
                j.path(),
                "Dung",
                &people,
                "work",
                json!({"lane":"talent.participation"}),
                90.,
            )
            .unwrap()
        };
        assert_eq!(resolve(), None);
        let review = || call(j.path(), "/app/entities/api/review");
        let (_, list) = review().await;
        let card = &list["ambiguity_cards"][0];
        assert_eq!(card["candidates"][0]["id"], "dung");
        assert_eq!(card["members"][0]["original_query"], "Dung");
        let id = card["members"][0]["ambiguity_id"].as_str().unwrap();
        let (status, result) = if action == "resolve" {
            post(
                j.path(),
                "/app/entities/api/ambiguities/group-resolve",
                json!({"entity_id":"dung","member_ids":[id],"revision":card["revision"]}),
            )
            .await
        } else {
            post(
                j.path(),
                &format!("/app/entities/api/ambiguities/{id}/dismiss"),
                json!({}),
            )
            .await
        };
        assert_eq!(status, 200, "{result}");
        assert_eq!(
            resolve().as_deref(),
            (action == "resolve").then_some("dung")
        );
        assert_eq!(review().await.1["ambiguity_cards"], json!([]));
    }
}

#[tokio::test]
async fn resolve_ambiguity_resolves_facet_scoped_choice() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap();

    let (status, response) = post(
        j.path(),
        &format!("/app/entities/api/ambiguities/{ambiguity_id}/resolve"),
        json!({"entity_id":"a"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["ambiguity"]["status"], "resolved");
    assert_eq!(response["ambiguity"]["resolved_entity_id"], "a");
    assert_eq!(response["entity"]["id"], "a");
    let (_, rows) = call(j.path(), "/app/entities/api/ambiguities?status=resolved").await;
    assert_eq!(rows["total"], 1);
    assert_eq!(rows["items"][0]["ambiguity_id"], ambiguity_id);
}

// G2-B05: the durable "none of these" on a "names to clarify" row.
#[tokio::test]
async fn dismiss_ambiguity_takes_the_row_out_of_the_open_list() {
    let j = Journal::new();
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap();

    let (status, response) = post(
        j.path(),
        &format!("/app/entities/api/ambiguities/{ambiguity_id}/dismiss"),
        json!({}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "dismissed");
    assert_eq!(response["ambiguity"]["status"], "dismissed");
    assert!(
        response["ambiguity"]["dismissed_at"]
            .as_str()
            .is_some_and(|at| !at.is_empty())
    );
    let (_, open) = call(j.path(), "/app/entities/api/ambiguities?status=open").await;
    assert_eq!(open["total"], 0);
    let (_, all) = call(j.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(all["total"], 1);
    assert_eq!(all["items"][0]["status"], "dismissed");
}

#[tokio::test]
async fn dismiss_ambiguity_twice_reports_already_dismissed() {
    let j = Journal::new();
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap();
    let path = format!("/app/entities/api/ambiguities/{ambiguity_id}/dismiss");
    let (_, first) = post(j.path(), &path, json!({})).await;
    assert_eq!(first["status"], "dismissed");

    let (status, second) = post(j.path(), &path, json!({})).await;

    assert_eq!(status, 200);
    assert_eq!(second["status"], "already_dismissed");
    assert_eq!(
        second["ambiguity"]["dismissed_at"],
        first["ambiguity"]["dismissed_at"]
    );
}

#[tokio::test]
async fn dismiss_ambiguity_refuses_unknown_ambiguity_id() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/ambiguities/missing/dismiss",
        json!({}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn dismiss_ambiguity_refuses_a_resolved_row() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap();
    let (_, resolved) = post(
        j.path(),
        &format!("/app/entities/api/ambiguities/{ambiguity_id}/resolve"),
        json!({"entity_id":"a"}),
    )
    .await;
    assert_eq!(resolved["ambiguity"]["status"], "resolved");

    let (_, response) = post(
        j.path(),
        &format!("/app/entities/api/ambiguities/{ambiguity_id}/dismiss"),
        json!({}),
    )
    .await;

    assert_eq!(response["reason_code"], "invalid_request_value");
    let (_, rows) = call(j.path(), "/app/entities/api/ambiguities?status=resolved").await;
    assert_eq!(rows["total"], 1);
}

#[tokio::test]
async fn resolve_ambiguity_refuses_unknown_ambiguity_id() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/ambiguities/missing/resolve",
        json!({"entity_id":"a"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn resolve_ambiguity_refuses_entity_outside_scope() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let ambiguity_id = row["ambiguity_id"].as_str().unwrap();

    let (_, response) = post(
        j.path(),
        &format!("/app/entities/api/ambiguities/{ambiguity_id}/resolve"),
        json!({"entity_id":"outside"}),
    )
    .await;
    assert_eq!(response["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn resolve_ambiguity_requires_entity_id() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/ambiguities/any/resolve",
        json!({}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn entity_detail_enriches_attached_entity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    write_raw(
        j.path(),
        "facets/work/entities/a/observations.jsonl",
        b"{\"id\":1,\"source_day\":\"20260101\",\"content\":\"hi\"}\n",
    );
    fs::write(j.path().join("entities/a/voiceprints.npz"), b"x").unwrap();
    let (_, v) = call(j.path(), "/app/entities/api/work/entity/a").await;
    assert_eq!(v["entity"]["observation_count"], 1);
    assert_eq!(v["entity"]["has_voiceprint"], true);
    assert!(v["entity"].get("last_active_ts").is_some());
    assert_eq!(v["observations"].as_array().unwrap().len(), 1);
}
#[tokio::test]
async fn facet_views_show_the_entity_as_its_facet_link_holds_it() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    write(
        j.path(),
        "facets/work/entities/a/entity.json",
        json!({"entity_id":"a","description":"runs the lab","tags":["lab"],"detached":true}),
    );

    let (_, v) = call(j.path(), "/app/entities/api/work/entity/a").await;
    assert_eq!(v["entity"]["description"], "runs the lab");
    assert_eq!(v["entity"]["detached"], true);

    let (_, list) = call(j.path(), "/app/entities/api/work?include_detached=true").await;
    let card = &list["attached"][0];
    assert_eq!(card["description"], "runs the lab");
    assert_eq!(card["tags"], json!(["lab"]));
    assert_eq!(card["detached"], true);
}
#[tokio::test]
async fn entity_detail_falls_back_to_journal_entity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (_, v) = call(j.path(), "/app/entities/api/work/entity/a").await;
    assert_eq!(v["entity"]["needs_attachment"], true);
    assert_eq!(v["observations"], json!([]));
}
/// The page leaves connections out for someone hidden, in the facet or not.
#[tokio::test]
async fn a_facets_page_says_that_its_entity_is_hidden() {
    let j = Journal::new();
    seed_entity(j.path(), "in-it", "Alice");
    seed_facet_entity(j.path(), "work", "in-it");
    seed_entity(j.path(), "outside-it", "Bea");
    for id in ["in-it", "outside-it"] {
        for hidden in [true, false] {
            set_hidden(j.path(), id, hidden).await;
            let (_, page) = call(j.path(), &format!("/app/entities/api/work/entity/{id}")).await;
            assert_eq!(page["entity"]["blocked"] == true, hidden, "{page}");
        }
        let edited = json!({"id": id, "name": "Alice", "type": "Person", "blocked": "true"});
        write_raw(
            j.path(),
            &format!("entities/{id}/entity.json"),
            edited.to_string().as_bytes(),
        );
        let (_, page) = call(j.path(), &format!("/app/entities/api/work/entity/{id}")).await;
        assert_eq!(page["entity"]["blocked"], true, "{page}");
    }
}
#[tokio::test]
async fn entity_detail_missing_refuses() {
    let j = Journal::new();
    let (status, v) = call(j.path(), "/app/entities/api/work/entity/nope").await;
    assert_eq!(status, 404);
    assert_eq!(v["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn grid_returns_day_maps_and_coverage() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let path = j.path().join("facets/work/entities/a/observations.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        path,
        "{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"20260103\"}\n",
    )
    .unwrap();
    let (_, v) = call(j.path(), "/app/entities/api/work/entity/a/grid").await;
    assert_eq!(v["days"], json!({"20260101":1,"20260103":1}));
    assert_eq!(v["pending"], json!({}));
    assert_eq!(v["coverage"], json!({"start":"20260101","end":"20260103"}));
}
#[tokio::test]
async fn grid_empty_and_journal_fallback_are_empty() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (_, attached) = call(j.path(), "/app/entities/api/work/entity/a/grid").await;
    assert_eq!(attached["coverage"], Value::Null);
    let (_, fallback) = call(j.path(), "/app/entities/api/other/entity/a/grid").await;
    assert_eq!(fallback["days"], json!({}));
}
#[tokio::test]
async fn grid_missing_refuses() {
    let j = Journal::new();
    let (s, v) = call(j.path(), "/app/entities/api/work/entity/nope/grid").await;
    assert_eq!(s, 404);
    assert_eq!(v["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn history_marks_undone_merge() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    write(
        j.path(),
        "entities/a/history/events/0001-update.json",
        json!({"seq":1,"kind":"update"}),
    );
    write(
        j.path(),
        "entities/a/history/events/0002-merge.json",
        json!({"seq":2,"kind":"merge","operation":{"merge_id":"m1"}}),
    );
    write(
        j.path(),
        "entities/a/history/events/0003-undo.json",
        json!({"seq":3,"kind":"merge_undo","operation":{"undo_of":"m1"}}),
    );
    let (_, v) = call(j.path(), "/app/entities/api/journal/entity/a/history").await;
    assert_eq!(v["items"][0]["restore_available"], false);
    assert_eq!(v["items"][1]["merge_state"], "undone");
    assert!(v["items"][2].get("merge_id").is_none());
}
#[tokio::test]
async fn history_empty_and_missing() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let (_, empty) = call(j.path(), "/app/entities/api/journal/entity/a/history").await;
    assert_eq!(empty["items"], json!([]));
    let (s, missing) = call(j.path(), "/app/entities/api/journal/entity/nope/history").await;
    assert_eq!(s, 404);
    assert_eq!(missing["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn attach_creates_entity() {
    let j = Journal::new();
    let (status, created) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Alice","description":"friend"}),
    )
    .await;
    assert!(status == 200 || status == 201);
    assert_eq!(created["name"], "Alice");
    let (_, listed) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(listed["attached"][0]["name"], "Alice");
}
#[tokio::test]
async fn attach_refuses_invalid_and_missing() {
    let j = Journal::new();
    let (_, bad) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Animal","name":"Alice"}),
    )
    .await;
    assert_eq!(bad["reason_code"], "invalid_entity_type");
    let (_, missing) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person"}),
    )
    .await;
    assert_eq!(missing["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn update_description_updates_attached_entity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/update-description",
        json!({"entity_id":"a","description":"new description"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["entity"]["description"], "new description");
    let entities =
        solstone_core_facets::list_scoped_facet_entities(j.path(), "work", false, false).unwrap();
    assert_eq!(entities[0].relationship["description"], "new description");
}

#[tokio::test]
async fn update_description_requires_entity_id() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/update-description",
        json!({"description":"new description"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn update_description_refuses_unknown_entity() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/update-description",
        json!({"entity_id":"unknown","description":"new description"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn update_detected_updates_day_row() {
    let j = Journal::new();
    fs::create_dir_all(j.path().join("facets/work/entities")).unwrap();
    fs::write(
        j.path().join("facets/work/entities/20260101.jsonl"),
        "{\"id\":\"alice\",\"type\":\"Person\",\"name\":\"Alice\",\"description\":\"old\"}\n",
    )
    .unwrap();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/update-detected",
        json!({"day":"20260101","entity":"Alice","description":"new description"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["entity"]["description"], "new description");
    let (_, detected) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(detected["items"][0]["description"], "new description");
}

/// A day's row can be about a friend or the city they're named like. The
/// change says which when both are there, and touches no other.
#[tokio::test]
async fn update_detected_changes_the_row_of_the_type_it_names() {
    let j = Journal::new();
    let day = "facets/work/entities/20260101.jsonl";
    let found = ["Person", "Place"].map(|kind| solstone_core_facets::DetectedEntityInput {
        entity_type: kind.to_owned(),
        name: "Austin".to_owned(),
        description: format!("a {kind}"),
    });
    let segment = "20260101/mic/090000_300";
    solstone_core_facets::upsert_detection_segment(j.path(), "work", "20260101", segment, &found)
        .unwrap();
    let descriptions = || {
        fs::read_to_string(j.path().join(day))
            .unwrap()
            .lines()
            .map(|line| {
                let row: Value = serde_json::from_str(line).unwrap();
                let text = |key: &str| row[key].as_str().unwrap().to_owned();
                (text("type"), text("description"))
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = descriptions();
    let uri = "/app/entities/api/work/update-detected";
    let change = json!({"day":"20260101","entity":"Austin","description":"on the river"});

    let (_, unclear) = post(j.path(), uri, change.clone()).await;
    assert_eq!(unclear["reason_code"], "invalid_request_value");
    assert_eq!(descriptions(), before);

    let mut typed = change;
    typed["type"] = json!("Place");
    let (status, body) = post(j.path(), uri, typed).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["entity"]["type"], "Place");
    let after = descriptions();
    assert_eq!(after["Place"], "on the river");
    assert_eq!(after["Person"], before["Person"]);
}

#[tokio::test]
async fn an_exact_id_reaches_the_friend_or_the_city_of_one_name() {
    let j = Journal::new();
    for (id, kind) in [("austin", "Person"), ("austin__place", "Place")] {
        seed_search_entity(j.path(), id, "Austin", kind, &[]);
        seed_facet_entity(j.path(), "work", id);
    }
    let resolve = |name: &'static str| {
        let uri = format!("/app/entities/api/work/resolve?name={name}");
        let root = j.path().to_owned();
        async move { call(&root, &uri).await.1 }
    };
    for id in ["austin", "austin__place"] {
        let found = resolve(id).await;
        assert_eq!(found["resolved"]["id"], id, "{found}");
        assert_eq!(found["candidates"], json!([]));
        assert_eq!(found["blocked"], false);
    }
    let unclear = resolve("Austin").await;
    assert_eq!(unclear["resolved"], Value::Null);
    let mut offered: Vec<_> = unclear["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| (one["id"].as_str().unwrap(), one["type"].as_str().unwrap()))
        .collect();
    offered.sort_unstable();
    assert_eq!(offered, [("austin", "Person"), ("austin__place", "Place")]);

    // Renaming by the name alone says neither.
    let (status, refused) = put(
        j.path(),
        "/app/entities/api/work/update",
        json!({"old_name": "Austin", "new_name": "Austin, Texas"}),
    )
    .await;
    assert_eq!(status, 400, "{refused}");
    assert_eq!(refused["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn a_recorded_suggestion_points_to_the_saved_place_or_is_refused() {
    let j = Journal::new();
    for (id, name, kind) in [
        ("snooze__place", "Snooze", "Place"),
        ("austin", "Austin", "Person"),
        ("austin__place", "Austin", "Place"),
    ] {
        seed_search_entity(j.path(), id, name, kind, &[]);
    }
    let suggest = |source: &'static str, target: &'static str| {
        let root = j.path().to_owned();
        async move {
            let body = json!({
                "facet": "work", "day": "20260101",
                "source": source, "target": target, "evidence": "same address",
            });
            post(&root, "/app/entities/api/record-merge-candidate", body).await
        }
    };
    let (status, made) = suggest("Snooze Eatery", "Snooze").await;
    assert_eq!(status, 200, "{made}");
    assert_eq!(made["row"]["source_slug"], "snooze_eatery");
    assert_eq!(made["row"]["target_slug"], "snooze__place");
    // An exact id says which of the two is meant.
    for (written, id) in [("austin", "austin"), ("austin__place", "austin__place")] {
        let (status, made) = suggest(written, "Austin Inc").await;
        assert_eq!(status, 200, "{made}");
        assert_eq!(made["row"]["source_slug"], id);
    }
    // With only the city saved, its name still can't be merged into a friend.
    seed_search_entity(j.path(), "boulder__place", "Boulder", "Place", &[]);
    seed_search_entity(j.path(), "boulder_reyes", "Boulder Reyes", "Person", &[]);
    for (source, target, apart) in [
        ("Austin Inc", "Austin", false),
        ("Austin", "Austin Inc", false),
        ("Boulder", "Boulder Reyes", true),
        ("Boulder Reyes", "Boulder", true),
    ] {
        let (status, refused) = suggest(source, target).await;
        assert_eq!(status, 400, "{source} {target} {refused}");
        assert_eq!(refused["reason_code"], "invalid_request_value");
        // Said the same way whichever of the two would be merged into the other.
        let said = refused
            .to_string()
            .contains("can't merge a person with a place.");
        assert_eq!(said, apart, "{source} {target} {refused}");
    }
}

#[tokio::test]
async fn a_note_for_a_name_a_person_and_a_place_share_is_refused() {
    let j = Journal::new();
    for (id, kind) in [("austin", "Person"), ("austin__place", "Place")] {
        seed_search_entity(j.path(), id, "Austin", kind, &[]);
        seed_facet_entity(j.path(), "work", id);
    }
    let uri = "/app/entities/api/work/observe";
    let note = json!({"name":"Austin","content":"is warm"});
    let (status, body) = post(j.path(), uri, note).await;
    assert_eq!(status, 400, "{body}");
    assert_eq!(body["reason_code"], "invalid_request_value");
    for id in ["austin", "austin__place"] {
        let notes = format!("facets/work/entities/{id}/observations.jsonl");
        assert!(!j.path().join(notes).exists(), "{id}");
    }
}

#[tokio::test]
async fn update_detected_requires_description() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/update-detected",
        json!({"day":"20260101","entity":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn update_detected_refuses_unknown_entity() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/update-detected",
        json!({"day":"20260101","entity":"Alice","description":"new description"}),
    )
    .await;
    assert_eq!(response["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn move_transfers_facet_entity() {
    let j = Journal::new();
    write(j.path(), "facets/to/facet.json", json!({"title":"to"}));
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "from", "a");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/move",
        json!({"entity":"Alice","from_facet":"from","to_facet":"to"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        response,
        json!({
            "success":true,
            "entity":"Alice",
            "moved_from":"from",
            "moved_to":"to",
            "merged":false,
        })
    );
    let (_, source) = call(j.path(), "/app/entities/api/from").await;
    assert_eq!(source["attached"], json!([]));
    let (_, destination) = call(j.path(), "/app/entities/api/to").await;
    assert_eq!(destination["attached"][0]["name"], "Alice");
}

#[tokio::test]
async fn move_requires_destination_facet() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/move",
        json!({"entity":"Alice","from_facet":"from"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn move_missing_source_entity_is_operation_failure() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/move",
        json!({"entity":"Alice","from_facet":"from","to_facet":"to"}),
    )
    .await;
    assert_eq!(status, 500);
    assert_eq!(response["reason_code"], "entity_operation_failed");
}

#[tokio::test]
async fn detach_hides_facet_entity_but_preserves_journal_identity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = delete(j.path(), "/app/entities/api/work/entity/a").await;
    assert_eq!(status, 200);
    assert_eq!(response, json!({"success":true}));
    let (_, facet) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(facet["attached"], json!([]));
    let (journal_status, identity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(journal_status, 200);
    assert_eq!(identity["entity"]["name"], "Alice");
}

#[tokio::test]
async fn detach_missing_facet_entity_refuses() {
    let j = Journal::new();
    let (status, response) = delete(j.path(), "/app/entities/api/work/entity/missing").await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn path_description_update_persists_trimmed_description() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/entity/a/description",
        json!({"description":"  new description  "}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response, json!({"success":true}));
    let entities =
        solstone_core_facets::list_scoped_facet_entities(j.path(), "work", false, false).unwrap();
    assert_eq!(entities[0].relationship["description"], "new description");
}

#[tokio::test]
async fn path_description_update_defaults_missing_description_to_empty() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/entity/a/description",
        json!({"other":"value"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response, json!({"success":true}));
    let entities =
        solstone_core_facets::list_scoped_facet_entities(j.path(), "work", false, false).unwrap();
    assert_eq!(entities[0].relationship["description"], "");
}

#[tokio::test]
async fn path_description_update_refuses_unknown_entity() {
    let j = Journal::new();
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/entity/missing/description",
        json!({"description":"new description"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn observe_adds_facet_observation() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alice");
    seed_facet_entity(j.path(), "work", "alice");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Alice","content":"  prefers mornings  ","source_day":"20260101"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["result"]["count"], 1);
    assert_eq!(
        response["result"]["observations"][0]["content"],
        "prefers mornings"
    );
    let (_, observations) = call(j.path(), "/app/entities/api/work/observations?name=Alice").await;
    assert_eq!(observations["total"], 1);
    assert_eq!(observations["items"][0]["source_day"], "20260101");
}

#[tokio::test]
async fn observations_query_uses_the_stored_facet_directory_after_a_rename() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alicia");
    seed_facet_entity(j.path(), "work", "alice");
    fs::write(
        j.path()
            .join("facets/work/entities/alice/observations.jsonl"),
        "{\"id\":1,\"content\":\"existing\",\"source_day\":\"20260101\"}\n",
    )
    .unwrap();

    let (status, observations) =
        call(j.path(), "/app/entities/api/work/observations?name=Alicia").await;

    assert_eq!(status, 200);
    assert_eq!(observations["total"], 1);
    assert_eq!(observations["items"][0]["content"], "existing");
}

#[tokio::test]
async fn observe_uses_the_stored_facet_directory_after_a_rename() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alicia");
    seed_facet_entity(j.path(), "work", "alice");

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Alicia","content":"new observation"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["result"]["count"], 1);
    assert!(
        j.path()
            .join("facets/work/entities/alice/observations.jsonl")
            .is_file()
    );
    assert!(!j.path().join("facets/work/entities/alicia").exists());
}

#[tokio::test]
async fn facet_list_counts_observations_from_the_relationship_dir() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    seed_divergent_observation(j.path());
    let (_, v) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(v["attached"][0]["observation_count"], 1);
}

#[tokio::test]
async fn entity_detail_loads_observations_from_the_relationship_dir() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    seed_divergent_observation(j.path());
    let (_, v) = call(j.path(), "/app/entities/api/work/entity/id-a").await;
    assert_eq!(v["entity"]["observation_count"], 1);
    assert_eq!(v["observations"][0]["content"], "seen");
    assert_eq!(v["observations"][0]["source_day"], "20260810");
    assert_eq!(v["observations"][0]["id"], 1);
}

#[tokio::test]
async fn observations_and_observe_use_the_relationship_dir() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    seed_divergent_observation(j.path());
    let (status, observations) = call(
        j.path(),
        "/app/entities/api/work/observations?name=Ada%20Lovelace",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(observations["total"], 1);

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Ada Lovelace","content":"new"}),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        j.path()
            .join("facets/work/entities/rel-c/observations.jsonl")
            .is_file()
    );
    assert!(!j.path().join("facets/work/entities/ada_lovelace").exists());
    assert_eq!(response["result"]["count"], 2);
}

#[tokio::test]
async fn observations_query_reads_detached_and_blocked_relationship_dirs() {
    for relationship in [
        json!({"entity_id":"id-a","detached":true}),
        json!({"entity_id":"id-a"}),
    ] {
        let j = Journal::new();
        let mut identity = divergent_identity();
        if relationship.get("detached").is_none() {
            identity["blocked"] = json!(true);
        }
        seed_divergent(j.path(), relationship, identity);
        seed_divergent_observation(j.path());
        let (status, observations) = call(
            j.path(),
            "/app/entities/api/work/observations?name=Ada%20Lovelace",
        )
        .await;
        assert_eq!(status, 200);
        assert_eq!(observations["total"], 1);
    }
}

#[tokio::test]
async fn observe_prefers_an_attached_name_over_a_detached_duplicate() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    write(
        j.path(),
        "entities/dir-d/entity.json",
        json!({"id":"id-d","name":"Ada Lovelace","type":"Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/aaa-det/entity.json",
        json!({"entity_id":"id-d","detached":true}),
    );
    let (status, _) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Ada Lovelace","content":"new"}),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        j.path()
            .join("facets/work/entities/rel-c/observations.jsonl")
            .is_file()
    );
    assert!(
        !j.path()
            .join("facets/work/entities/aaa-det/observations.jsonl")
            .exists()
    );
}

#[tokio::test]
async fn a_note_by_name_alone_cannot_land_in_a_namesakes_folder() {
    let j = Journal::new();
    seed_entity(j.path(), "dung", "Dũng");
    seed_facet_entity(j.path(), "work", "dung");
    let (status, _) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Dung","content":"new"}),
    )
    .await;
    assert_eq!(status, 400);
    assert!(
        !j.path()
            .join("facets/work/entities/dung/observations.jsonl")
            .exists()
    );
}

#[tokio::test]
async fn observe_falls_back_to_the_entity_slug_for_an_unknown_name() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    seed_divergent_observation(j.path());
    let (status, _) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Ada Lovelace Missing","content":"gone"}),
    )
    .await;
    assert_eq!(status, 200);
    assert!(
        j.path()
            .join("facets/work/entities/ada_lovelace_missing/observations.jsonl")
            .is_file()
    );
    let original = fs::read_to_string(
        j.path()
            .join("facets/work/entities/rel-c/observations.jsonl"),
    )
    .unwrap();
    assert_eq!(original.matches("20260810").count(), 1);
    assert!(!original.contains("gone"));
}

#[tokio::test]
async fn grid_counts_observation_days_from_the_relationship_dir() {
    let j = Journal::new();
    seed_divergent(j.path(), json!({"entity_id":"id-a"}), divergent_identity());
    seed_divergent_observation(j.path());
    let (_, v) = call(j.path(), "/app/entities/api/work/entity/id-a/grid").await;
    assert_eq!(v["days"]["20260810"], 1);
}

#[tokio::test]
async fn observe_requires_content() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

fn seed_work_facet(root: &Path) {
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
}

fn hidden_names_file(root: &Path) -> PathBuf {
    root.join("facets/work/hidden-names.json")
}

#[tokio::test]
async fn hide_detected_moves_the_name_to_the_hidden_list_and_marks_its_rows() {
    let j = Journal::new();
    seed_work_facet(j.path());
    let today = solstone_core_time::day_key(
        jiff::Timestamp::now()
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .date(),
    );
    write_detected_day(
        j.path(),
        &today,
        "{\"type\":\"Person\",\"name\":\"Alice\"}\n{\"type\":\"Person\",\"name\":\"Bob\"}\n",
    );
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected/hide",
        json!({"name":"Alice"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["success"], true);
    assert_eq!(response["changed"], true);
    assert_eq!(response["search_queued"], true);

    let (_, facet) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(facet["hidden_unreadable"], false);
    let shown: Vec<_> = facet["detected"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["name"].clone())
        .collect();
    assert_eq!(shown, vec![json!("Bob")]);
    assert_eq!(facet["hidden"][0]["name"], "Alice");
    assert_eq!(facet["hidden"][0]["count"], 1);
    assert_eq!(facet["hidden"][0]["last_seen"], json!(today));

    let (_, day) = call(
        j.path(),
        &format!("/app/entities/api/work/detected?day={today}"),
    )
    .await;
    let alice = day["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Alice")
        .unwrap()
        .clone();
    assert_eq!(alice["hidden"], true);
    assert_eq!(alice["hidden_by"]["kind"], "owner");
    let bob = day["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["name"] == "Bob")
        .unwrap()
        .clone();
    assert!(bob.get("hidden").is_none());

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected/unhide",
        json!({"name":"alice"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["changed"], true);
    assert!(response.get("still_hidden_by").is_none());
    let (_, facet) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(facet["detected"].as_array().unwrap().len(), 2);
    assert_eq!(facet["hidden"], json!([]));
}

#[tokio::test]
async fn a_repeat_hide_and_an_unhide_of_nothing_succeed_unchanged() {
    let j = Journal::new();
    seed_work_facet(j.path());
    post(
        j.path(),
        "/app/entities/api/work/detected/hide",
        json!({"name":"Alice"}),
    )
    .await;
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected/hide",
        json!({"name":"ALICE"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["changed"], false);
    assert_eq!(response["search_queued"], true);
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected/unhide",
        json!({"name":"Carol"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["changed"], false);
    assert_eq!(response["search_queued"], true);
}

#[tokio::test]
async fn an_unhide_says_which_hidden_entity_still_matches_the_name() {
    let j = Journal::new();
    seed_work_facet(j.path());
    write(
        j.path(),
        "entities/bob/entity.json",
        json!({"id":"bob","name":"Bob Smith","type":"Person","blocked":true}),
    );
    write(
        j.path(),
        "facets/work/entities/bob/entity.json",
        json!({"entity_id":"bob","detached":true,"detached_by":"hide"}),
    );
    write_detected_day(
        j.path(),
        "20260101",
        "{\"type\":\"Person\",\"name\":\"Bob Smith\"}\n",
    );
    post(
        j.path(),
        "/app/entities/api/work/detected/hide",
        json!({"name":"Bob Smith"}),
    )
    .await;
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected/unhide",
        json!({"name":"Bob Smith"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        response["still_hidden_by"],
        json!({"id":"bob","name":"Bob Smith"})
    );
    let (_, day) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(day["items"][0]["hidden"], true);
    assert_eq!(
        day["items"][0]["hidden_by"],
        json!({"kind":"entity","id":"bob","name":"Bob Smith"})
    );
    let (_, facet) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(facet["detected"], json!([]));
    assert_eq!(facet["hidden"], json!([]));
}

#[tokio::test]
async fn an_unreadable_hidden_names_store_refuses_and_lists_no_detections() {
    let j = Journal::new();
    seed_work_facet(j.path());
    seed_entity(j.path(), "a", "Ada");
    seed_facet_entity(j.path(), "work", "a");
    write_detected_day(
        j.path(),
        "20260101",
        "{\"type\":\"Person\",\"name\":\"Alice\"}\n",
    );
    fs::write(hidden_names_file(j.path()), b"{\"names\": [").unwrap();
    for route in ["hide", "unhide"] {
        let (status, response) = post(
            j.path(),
            &format!("/app/entities/api/work/detected/{route}"),
            json!({"name":"Alice"}),
        )
        .await;
        assert_ne!(status, 200, "{route}");
        assert_eq!(response["reason_code"], "entity_record_damaged", "{route}");
    }
    assert_eq!(
        fs::read(hidden_names_file(j.path())).unwrap(),
        b"{\"names\": ["
    );
    let (status, facet) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(status, 200);
    assert_eq!(facet["hidden_unreadable"], true);
    assert_eq!(facet["detected"], json!([]));
    assert_eq!(facet["hidden"], json!([]));
    assert_eq!(facet["attached"][0]["id"], "a");
    let (status, _) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_ne!(status, 200);
}

#[tokio::test]
async fn hide_detected_requires_a_name() {
    let j = Journal::new();
    seed_work_facet(j.path());
    for body in [json!({"other":"value"}), json!({"name":"  "})] {
        let (_, response) = post(j.path(), "/app/entities/api/work/detected/hide", body).await;
        assert_eq!(response["reason_code"], "missing_required_field");
    }
    assert!(!hidden_names_file(j.path()).exists());
}

#[tokio::test]
async fn detections_can_no_longer_be_deleted() {
    let j = Journal::new();
    seed_work_facet(j.path());
    write_detected_day(
        j.path(),
        "20260101",
        "{\"type\":\"Person\",\"name\":\"Alice\"}\n",
    );
    let (status, _) = delete_json_status(
        j.path(),
        "/app/entities/api/work/detected",
        json!({"name":"Alice"}),
    )
    .await;
    assert_ne!(status, 200);
    let (_, day) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(day["items"][0]["name"], "Alice");
}

#[tokio::test]
async fn aka_adds_alias_to_facet_entity() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/aka",
        json!({"entity_id":"a","aka":"Al","exclude_name":"Alice"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["aka"], json!(["Al"]));
}

#[tokio::test]
async fn aka_refuses_alias_conflicting_with_another_entity_name() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_entity(j.path(), "b", "Bob");
    seed_facet_entity(j.path(), "work", "a");
    seed_facet_entity(j.path(), "work", "b");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/aka",
        json!({"entity_id":"a","aka":"Bob","exclude_name":"Alice"}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_alias_conflict");
}

#[tokio::test]
async fn aka_requires_alias() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/aka",
        json!({"entity_id":"a","exclude_name":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn create_entity_returns_created_relationship() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"type":"Person","name":"Alice","description":"friend"}),
    )
    .await;
    assert_eq!(status, 201);
    assert_eq!(response["id"], "alice");
    assert_eq!(response["name"], "Alice");
    assert_eq!(response["type"], "Person");
    assert_eq!(response["description"], "friend");
    assert!(response["attached_at"].is_string());
    assert!(response["updated_at"].is_string());
}

#[tokio::test]
async fn a_newly_created_entity_has_null_activity_and_sorts_after_dated_entity() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    let (status, _) = post(
        root,
        "/app/entities/api/work",
        json!({"type": "Person", "name": "Alice"}),
    )
    .await;
    assert_eq!(status, 201);

    write(
        root,
        "entities/zara/entity.json",
        json!({"id": "zara", "name": "Zara", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/zara/entity.json",
        json!({"entity_id": "zara", "last_seen": "20260101"}),
    );

    // 1. Facet list attached card
    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let card = facet["attached"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "Alice")
        .expect("Alice card");
    assert!(card["last_active_ts"].is_null());
    assert!(card["last_active_day"].is_null());

    // 2. Facet detail
    let (status, detail) = call(root, "/app/entities/api/work/entity/alice").await;
    assert_eq!(status, 200);
    assert!(detail["entity"]["last_active_ts"].is_null());
    assert!(detail["entity"]["last_active_day"].is_null());

    // 3. Summary item
    let (status, summary) = call(root, "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    let items = summary["items"].as_array().unwrap();
    let alice_item = items
        .iter()
        .find(|i| i["name"] == "Alice")
        .expect("Alice summary item");
    assert!(alice_item["last_active_ts"].is_null());
    assert!(alice_item["last_active_day"].is_null());
    assert_eq!(items[0]["name"], "Zara");
    assert_eq!(items[1]["name"], "Alice");

    // 4. Journal record and its work facet row
    let (status, journal) = call(root, "/app/entities/api/journal").await;
    assert_eq!(status, 200);
    let record = journal_record(journal["entities"].as_array().unwrap(), "alice");
    assert!(record["last_active_ts"].is_null());
    assert!(record["last_active_day"].is_null());
    let work_facet = journal_facet(record, "work");
    assert!(work_facet["last_active_ts"].is_null());
    assert!(work_facet["last_active_day"].is_null());
}

#[tokio::test]
async fn last_mentioned_normalizes_source_day_before_comparing() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    write(
        root,
        "entities/ida/entity.json",
        json!({"id": "ida", "name": "Ida", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/ida/entity.json",
        json!({"entity_id": "ida"}),
    );
    write_raw(
        root,
        "facets/work/entities/ida/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260925\"}\n{\"id\":2,\"content\":\"b\",\"source_day\":\"2026-09-30\"}\n",
    );
    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    assert_eq!(facet["attached"][0]["last_active_day"], "20260930");
}

#[tokio::test]
async fn last_mentioned_drops_a_future_day_before_the_detected_scan() {
    let j = Journal::new();
    let root = j.path();
    let zone = solstone_core_journal_config::owner_zone(root);
    let now = jiff::Timestamp::now().to_zoned_datetime(zone);
    let future_day =
        solstone_core_time::day_key(now.date().checked_add(jiff::Span::new().days(30)).unwrap());
    let past_day =
        solstone_core_time::day_key(now.date().checked_sub(jiff::Span::new().days(10)).unwrap());

    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    // Link 1: source_day = future_day alone
    write(
        root,
        "entities/future_only/entity.json",
        json!({"id": "future_only", "name": "Future Only", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/future_only/entity.json",
        json!({"entity_id": "future_only"}),
    );
    write_raw(
        root,
        "facets/work/entities/future_only/observations.jsonl",
        format!("{{\"id\":1,\"content\":\"a\",\"source_day\":\"{future_day}\"}}\n").as_bytes(),
    );

    // Link 2: last_seen = future_day, but detected file past_day
    write(
        root,
        "entities/future_last_seen/entity.json",
        json!({"id": "future_last_seen", "name": "Future Last Seen", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/future_last_seen/entity.json",
        json!({"entity_id": "future_last_seen", "last_seen": future_day}),
    );
    write_raw(
        root,
        &format!("facets/work/entities/{past_day}.jsonl"),
        b"{\"id\":\"future_last_seen\",\"name\":\"Future Last Seen\",\"type\":\"Person\"}\n",
    );

    // Link 3: a future observation beside an earlier one
    write(
        root,
        "entities/future_beside_past/entity.json",
        json!({"id": "future_beside_past", "name": "Future Beside Past", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/future_beside_past/entity.json",
        json!({"entity_id": "future_beside_past"}),
    );
    write_raw(
        root,
        "facets/work/entities/future_beside_past/observations.jsonl",
        format!(
            "{{\"id\":1,\"content\":\"a\",\"source_day\":\"{future_day}\"}}\n{{\"id\":2,\"content\":\"b\",\"source_day\":\"{past_day}\"}}\n"
        )
        .as_bytes(),
    );

    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let attached = facet["attached"].as_array().unwrap();
    let l3 = attached
        .iter()
        .find(|c| c["id"] == "future_beside_past")
        .unwrap();
    assert_eq!(l3["last_active_day"], past_day);
    let l1 = attached.iter().find(|c| c["id"] == "future_only").unwrap();
    assert!(l1["last_active_ts"].is_null());
    assert!(l1["last_active_day"].is_null());

    let l2 = attached
        .iter()
        .find(|c| c["id"] == "future_last_seen")
        .unwrap();
    assert_eq!(l2["last_active_day"], past_day);
}

#[tokio::test]
async fn last_mentioned_uses_the_later_detected_file_and_three_id_equalities() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    // Link 1: dir_one / entity dir: dir_one / entity id: ident_one
    write(
        root,
        "entities/dir_one/entity.json",
        json!({"id": "ident_one", "name": "One", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/rel_one/entity.json",
        json!({"entity_id": "ident_one"}),
    );

    // Link 2: dir_two / entity dir: dir_two / entity id: ident_two
    write(
        root,
        "entities/dir_two/entity.json",
        json!({"id": "ident_two", "name": "Two", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/rel_two/entity.json",
        json!({"entity_id": "ident_two"}),
    );

    // Link 3: dir_three / entity dir: dir_three / entity id: ident_three
    write(
        root,
        "entities/dir_three/entity.json",
        json!({"id": "ident_three", "name": "Three", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/rel_three/entity.json",
        json!({"entity_id": "ident_three"}),
    );

    // Day files:
    // 20260105 (earlier for link 1 - row id matches rel_one)
    write_raw(
        root,
        "facets/work/entities/20260105.jsonl",
        b"{\"id\":\"rel_one\",\"name\":\"One\",\"type\":\"Person\"}\n",
    );
    // 20260110 (later for link 1 - row id matches rel_one, with type Company)
    write_raw(
        root,
        "facets/work/entities/20260110.jsonl",
        b"{\"id\":\"rel_one\",\"name\":\"One\",\"type\":\"Company\"}\n",
    );
    // 20260115 (for link 2 - row id matches entity_dir "dir_two")
    write_raw(
        root,
        "facets/work/entities/20260115.jsonl",
        b"{\"id\":\"dir_two\",\"name\":\"Two\",\"type\":\"Person\"}\n",
    );
    // 20260120 (for link 3 - row id matches entity_id "ident_three")
    write_raw(
        root,
        "facets/work/entities/20260120.jsonl",
        b"{\"id\":\"ident_three\",\"name\":\"Three\",\"type\":\"Person\"}\n",
    );
    // 20260125 (newer file, matches nothing)
    write_raw(
        root,
        "facets/work/entities/20260125.jsonl",
        b"{\"id\":\"unrelated\",\"name\":\"Unrelated\",\"type\":\"Person\"}\n",
    );

    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let attached = facet["attached"].as_array().unwrap();

    let l1 = attached.iter().find(|c| c["name"] == "One").unwrap();
    assert_eq!(l1["last_active_day"], "20260110");

    let l2 = attached.iter().find(|c| c["name"] == "Two").unwrap();
    assert_eq!(l2["last_active_day"], "20260115");

    let l3 = attached.iter().find(|c| c["name"] == "Three").unwrap();
    assert_eq!(l3["last_active_day"], "20260120");
}

#[tokio::test]
async fn last_mentioned_days_are_the_ones_the_entity_pages_give() {
    let j = Journal::new();
    let root = j.path();
    let zone = solstone_core_journal_config::owner_zone(root);
    let now = jiff::Timestamp::now().to_zoned_datetime(zone);
    let future_day =
        solstone_core_time::day_key(now.date().checked_add(jiff::Span::new().days(30)).unwrap());

    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    write(
        root,
        "facets/quiet/facet.json",
        json!({"title": "Quiet", "muted": true}),
    );
    let entity = |id: &str, kind: &str, rest: Value| {
        let mut identity = json!({"id": id, "name": id, "type": kind});
        identity
            .as_object_mut()
            .unwrap()
            .extend(rest.as_object().unwrap().clone());
        write(root, &format!("entities/{id}/entity.json"), identity);
    };
    let link = |facet: &str, id: &str, rest: Value| {
        let mut link = json!({"entity_id": id});
        link.as_object_mut()
            .unwrap()
            .extend(rest.as_object().unwrap().clone());
        write(
            root,
            &format!("facets/{facet}/entities/{id}/entity.json"),
            link,
        );
    };

    entity("seen", "Person", json!({}));
    link("work", "seen", json!({"last_seen": "20260601"}));
    entity("noted", "Person", json!({}));
    link("work", "noted", json!({}));
    write_raw(
        root,
        "facets/work/entities/noted/observations.jsonl",
        b"{\"id\":1,\"content\":\"seen\",\"source_day\":\"20260701\"}\n",
    );
    entity("detected", "Person", json!({}));
    link("work", "detected", json!({"last_seen": "20260301"}));
    // Known only in a muted facet, which its page still dates it by.
    entity("muted", "Person", json!({}));
    link("quiet", "muted", json!({}));
    // A day still to come never counts, nor hides an earlier one.
    entity("ahead", "Person", json!({}));
    link("work", "ahead", json!({"last_seen": future_day}));
    entity("only_ahead", "Person", json!({"last_seen": future_day}));
    link("work", "only_ahead", json!({"last_seen": future_day}));
    // A facet that let go of it doesn't date it.
    entity("let_go", "Person", json!({}));
    link(
        "work",
        "let_go",
        json!({"detached": true, "last_seen": "20260102"}),
    );
    entity("own_record", "Person", json!({"last_seen": "20260901"}));
    entity("hidden", "Person", json!({"blocked": true}));
    link("work", "hidden", json!({"last_seen": "20260505"}));
    // A company's row under a name two entities here have: each page asks for
    // its own alone.
    entity("austin", "Person", json!({}));
    link("work", "austin", json!({}));
    entity("austin__place", "Place", json!({}));
    link("work", "austin__place", json!({}));
    // A second folder with an id another holds has none of its links.
    write(
        root,
        "entities/zz_copy/entity.json",
        json!({"id": "seen", "name": "seen", "type": "Person"}),
    );

    let detected = |facet: &str, day: &str, rows: &[Value]| {
        seed_search_detected(root, facet, day, rows);
    };
    detected(
        "work",
        "20260801",
        &[json!({"id": "detected", "name": "detected", "type": "Person"})],
    );
    detected(
        "work",
        "20260715",
        &[
            json!({"id": "ahead", "name": "ahead", "type": "Person"}),
            json!({"id": "austin", "name": "austin", "type": "Company"}),
        ],
    );
    detected(
        "quiet",
        "20260820",
        &[json!({"id": "muted", "name": "muted", "type": "Person"})],
    );

    let ids = [
        "seen",
        "noted",
        "detected",
        "muted",
        "ahead",
        "only_ahead",
        "let_go",
        "own_record",
        "hidden",
        "austin",
        "austin__place",
        "zz_copy",
    ];
    let asked = |ids: &[&str]| {
        let named: Vec<_> = ids.iter().map(|id| format!("entity={id}")).collect();
        format!(
            "/app/entities/api/journal/last-mentioned?{}",
            named.join("&")
        )
    };
    let (status, answer) = call(root, &asked(&ids)).await;
    assert_eq!(status, 200);
    assert_eq!(answer["days"].as_object().unwrap().len(), ids.len());
    for id in ids {
        let (status, page) = call(root, &format!("/app/entities/api/journal/entity/{id}")).await;
        assert_eq!(status, 200, "{id}");
        assert_eq!(
            answer["days"][id], page["entity"]["last_active_day"],
            "{id}"
        );
    }
    // And they are the days these were made to have.
    for (id, day) in [
        ("seen", json!("20260601")),
        ("noted", json!("20260701")),
        ("detected", json!("20260801")),
        ("muted", json!("20260820")),
        ("ahead", json!("20260715")),
        ("only_ahead", Value::Null),
        ("let_go", Value::Null),
        ("own_record", json!("20260901")),
        ("hidden", json!("20260505")),
        ("austin", json!("20260715")),
        ("austin__place", json!("20260715")),
        ("zz_copy", Value::Null),
    ] {
        assert_eq!(answer["days"][id], day, "{id}");
    }

    // One the journal doesn't hold, or whose name can't be a folder, has no
    // day, and the others keep theirs.
    let (status, answer) = call(root, &asked(&["seen", "nobody", "..%2Fseen"])).await;
    assert_eq!(status, 200);
    assert_eq!(
        answer["days"],
        json!({"seen": "20260601", "nobody": null, "../seen": null})
    );
}

#[tokio::test]
async fn last_mentioned_days_are_asked_for_a_few_at_a_time_and_only_by_the_owner() {
    let j = Journal::new();
    let root = j.path();
    let uri = "/app/entities/api/journal/last-mentioned";
    let many: Vec<_> = (0..13).map(|n| format!("entity=e{n}")).collect();
    for asked in [uri.to_owned(), format!("{uri}?{}", many.join("&"))] {
        let (status, response) = call(root, &asked).await;
        assert_eq!(status, 400, "{asked}");
        assert_eq!(response["reason_code"], "invalid_request_value");
    }
    let (status, _) = call(root, &format!("{uri}?{}", many[..12].join("&"))).await;
    assert_eq!(status, 200);

    let mut request = Request::get(format!("{uri}?entity=e1"))
        .body(Body::empty())
        .unwrap();
    request.extensions_mut().insert(AccessBasis::PairingPeer {
        carrier: Carrier::Direct,
    });
    let response = crate::router(root).oneshot(request).await.unwrap();
    assert_eq!(response.status().as_u16(), 503);
}

#[tokio::test]
async fn last_mentioned_does_not_cross_facets() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    write(
        root,
        "facets/personal/facet.json",
        json!({"title": "Personal"}),
    );

    // Entity 1: e1 attached in work and personal. Detected in work on 20260501.
    write(
        root,
        "entities/e1/entity.json",
        json!({"id": "e1", "name": "E One", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e1/entity.json",
        json!({"entity_id": "e1"}),
    );
    write(
        root,
        "facets/personal/entities/e1/entity.json",
        json!({"entity_id": "e1"}),
    );
    write_raw(
        root,
        "facets/work/entities/20260501.jsonl",
        b"{\"id\":\"e1\",\"name\":\"E One\",\"type\":\"Person\"}\n",
    );

    // Entity 2: e2 identity last_seen 20260901, work obs source_day 20260801, personal no sources
    write(
        root,
        "entities/e2/entity.json",
        json!({"id": "e2", "name": "E Two", "type": "Person", "last_seen": "20260901"}),
    );
    write(
        root,
        "facets/work/entities/e2/entity.json",
        json!({"entity_id": "e2"}),
    );
    write(
        root,
        "facets/personal/entities/e2/entity.json",
        json!({"entity_id": "e2"}),
    );
    write_raw(
        root,
        "facets/work/entities/e2/observations.jsonl",
        b"{\"id\":1,\"content\":\"seen\",\"source_day\":\"20260801\"}\n",
    );

    let (status, journal) = call(root, "/app/entities/api/journal").await;
    assert_eq!(status, 200);
    let records = journal["entities"].as_array().unwrap();

    let r1 = journal_record(records, "e1");
    assert_eq!(r1["last_active_day"], "20260501");
    assert_eq!(journal_facet(r1, "work")["last_active_day"], "20260501");
    assert!(journal_facet(r1, "personal")["last_active_day"].is_null());

    let r2 = journal_record(records, "e2");
    assert_eq!(r2["last_active_day"], "20260901");
    assert_eq!(journal_facet(r2, "work")["last_active_day"], "20260801");
    assert!(journal_facet(r2, "personal")["last_active_day"].is_null());
}

#[tokio::test]
async fn last_mentioned_dates_a_detached_row_without_the_journal_record() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    write(
        root,
        "entities/e1/entity.json",
        json!({"id": "e1", "name": "E One", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e1/entity.json",
        json!({"entity_id": "e1", "detached": true, "last_seen": "20260101"}),
    );
    write_raw(
        root,
        "facets/work/entities/20260301.jsonl",
        b"{\"id\":\"e1\",\"name\":\"E One\",\"type\":\"Person\"}\n",
    );

    let (status, journal) = call(root, "/app/entities/api/journal").await;
    assert_eq!(status, 200);
    let records = journal["entities"].as_array().unwrap();
    let r1 = journal_record(records, "e1");
    assert!(r1["last_active_ts"].is_null());
    assert!(r1["last_active_day"].is_null());
    let work = journal_facet(r1, "work");
    assert_eq!(work["last_active_day"], "20260301");
}

#[tokio::test]
async fn last_mentioned_counts_a_slug_id_only_when_the_row_has_no_id() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));
    write(
        root,
        "entities/juliet/entity.json",
        json!({"id": "juliet", "name": "Juliet", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/juliet/entity.json",
        json!({"entity_id": "juliet"}),
    );

    // Newer file has id "someone_else" and name "Juliet" -> must NOT match juliet
    write_raw(
        root,
        "facets/work/entities/20260510.jsonl",
        b"{\"id\":\"someone_else\",\"name\":\"Juliet\",\"type\":\"Person\"}\n",
    );
    // Older file has no id and name "Juliet" -> reader produces slug "juliet" -> matches juliet
    write_raw(
        root,
        "facets/work/entities/20260501.jsonl",
        b"{\"name\":\"Juliet\",\"type\":\"Person\"}\n",
    );

    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let card = &facet["attached"][0];
    assert_eq!(card["last_active_day"], "20260501");
}

#[tokio::test]
async fn last_mentioned_picks_the_latest_of_the_three_sources() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    // Link 1: last_seen wins (20260601 vs obs 20260401 vs detected 20260201)
    write(
        root,
        "entities/e1/entity.json",
        json!({"id": "e1", "name": "E One", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e1/entity.json",
        json!({"entity_id": "e1", "last_seen": "20260601"}),
    );
    write_raw(
        root,
        "facets/work/entities/e1/observations.jsonl",
        b"{\"id\":1,\"content\":\"seen\",\"source_day\":\"20260401\"}\n",
    );

    // Link 2: observation source_day wins (obs 20260701 vs last_seen 20260301 vs detected 20260201)
    write(
        root,
        "entities/e2/entity.json",
        json!({"id": "e2", "name": "E Two", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e2/entity.json",
        json!({"entity_id": "e2", "last_seen": "20260301"}),
    );
    write_raw(
        root,
        "facets/work/entities/e2/observations.jsonl",
        b"{\"id\":1,\"content\":\"seen\",\"source_day\":\"20260701\"}\n",
    );

    // Link 3: detected day wins (detected 20260801 vs last_seen 20260301 vs obs 20260401)
    write(
        root,
        "entities/e3/entity.json",
        json!({"id": "e3", "name": "E Three", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e3/entity.json",
        json!({"entity_id": "e3", "last_seen": "20260301"}),
    );
    write_raw(
        root,
        "facets/work/entities/e3/observations.jsonl",
        b"{\"id\":1,\"content\":\"seen\",\"source_day\":\"20260401\"}\n",
    );

    // Detected day files
    write_raw(
        root,
        "facets/work/entities/20260201.jsonl",
        b"{\"id\":\"e1\",\"name\":\"E One\",\"type\":\"Person\"}\n{\"id\":\"e2\",\"name\":\"E Two\",\"type\":\"Person\"}\n",
    );
    write_raw(
        root,
        "facets/work/entities/20260801.jsonl",
        b"{\"id\":\"e3\",\"name\":\"E Three\",\"type\":\"Person\"}\n",
    );

    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let attached = facet["attached"].as_array().unwrap();

    let l1 = attached.iter().find(|c| c["id"] == "e1").unwrap();
    assert_eq!(l1["last_active_day"], "20260601");

    let l2 = attached.iter().find(|c| c["id"] == "e2").unwrap();
    assert_eq!(l2["last_active_day"], "20260701");

    let l3 = attached.iter().find(|c| c["id"] == "e3").unwrap();
    assert_eq!(l3["last_active_day"], "20260801");
}

#[tokio::test]
async fn last_mentioned_skips_an_unreadable_day_file_outside_the_review_window() {
    let j = Journal::new();
    let root = j.path();
    let zone = solstone_core_journal_config::owner_zone(root);
    let now = jiff::Timestamp::now().to_zoned_datetime(zone);
    let bad_day =
        solstone_core_time::day_key(now.date().checked_sub(jiff::Span::new().days(35)).unwrap());
    let good_day =
        solstone_core_time::day_key(now.date().checked_sub(jiff::Span::new().days(40)).unwrap());
    let obs_day =
        solstone_core_time::day_key(now.date().checked_sub(jiff::Span::new().days(50)).unwrap());
    let last_seen_day =
        solstone_core_time::day_key(now.date().checked_sub(jiff::Span::new().days(60)).unwrap());

    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    // Link 1: only in detected files
    write(
        root,
        "entities/e1/entity.json",
        json!({"id": "e1", "name": "E One", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e1/entity.json",
        json!({"entity_id": "e1"}),
    );

    // Link 2: observation source_day
    write(
        root,
        "entities/e2/entity.json",
        json!({"id": "e2", "name": "E Two", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e2/entity.json",
        json!({"entity_id": "e2"}),
    );
    write_raw(
        root,
        "facets/work/entities/e2/observations.jsonl",
        format!("{{\"id\":1,\"content\":\"seen\",\"source_day\":\"{obs_day}\"}}\n").as_bytes(),
    );

    // Link 3: last_seen
    write(
        root,
        "entities/e3/entity.json",
        json!({"id": "e3", "name": "E Three", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/e3/entity.json",
        json!({"entity_id": "e3", "last_seen": last_seen_day.clone()}),
    );

    // Detected day files: bad_day is unreadable UTF-8
    write_raw(
        root,
        &format!("facets/work/entities/{bad_day}.jsonl"),
        &[0xff, 0xfe],
    );
    write_raw(
        root,
        &format!("facets/work/entities/{good_day}.jsonl"),
        b"{\"id\":\"e1\",\"name\":\"E One\",\"type\":\"Person\"}\n",
    );

    // Facet list
    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let attached = facet["attached"].as_array().unwrap();
    assert_eq!(
        attached.iter().find(|c| c["id"] == "e1").unwrap()["last_active_day"],
        good_day
    );
    assert_eq!(
        attached.iter().find(|c| c["id"] == "e2").unwrap()["last_active_day"],
        obs_day
    );
    assert_eq!(
        attached.iter().find(|c| c["id"] == "e3").unwrap()["last_active_day"],
        last_seen_day
    );

    // Facet detail for e1
    let (status, detail) = call(root, "/app/entities/api/work/entity/e1").await;
    assert_eq!(status, 200);
    assert_eq!(detail["entity"]["last_active_day"], good_day);

    // Summary
    let (status, summary) = call(root, "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    let items = summary["items"].as_array().unwrap();
    assert_eq!(
        items.iter().find(|i| i["id"] == "e1").unwrap()["last_active_day"],
        good_day
    );
}

#[tokio::test]
async fn last_mentioned_uses_the_source_day_when_record_timestamps_are_today() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    let now = jiff::Timestamp::now();
    let now_ms = now.as_millisecond();
    let zone = solstone_core_journal_config::owner_zone(root);
    let five_days_ago = solstone_core_time::day_key(
        now.to_zoned_datetime(zone)
            .date()
            .checked_sub(jiff::Span::new().days(5))
            .unwrap(),
    );

    write(
        root,
        "entities/ida/entity.json",
        json!({"id": "ida", "name": "Ida", "type": "Person", "created_at": now_ms}),
    );
    write(
        root,
        "facets/work/entities/ida/entity.json",
        json!({"entity_id": "ida", "attached_at": now_ms, "updated_at": now_ms}),
    );
    write_raw(
        root,
        "facets/work/entities/ida/observations.jsonl",
        format!("{{\"id\":1,\"content\":\"seen\",\"source_day\":\"{five_days_ago}\"}}\n")
            .as_bytes(),
    );

    // 1. GET /app/entities/api/work -> attached card
    let (status, facet) = call(root, "/app/entities/api/work").await;
    assert_eq!(status, 200);
    let card = &facet["attached"][0];
    assert_eq!(card["name"], "Ida");
    assert_eq!(card["last_active_day"], five_days_ago);

    // 2. GET /app/entities/api/work/entity/ida -> entity
    let (status, detail) = call(root, "/app/entities/api/work/entity/ida").await;
    assert_eq!(status, 200);
    assert_eq!(detail["entity"]["last_active_day"], five_days_ago);

    // 3. GET /app/entities/api/journal/summary -> summary item
    let (status, summary) = call(root, "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    assert_eq!(summary["items"][0]["last_active_day"], five_days_ago);

    // 4. GET /app/entities/api/journal -> record and work facet row
    let (status, journal) = call(root, "/app/entities/api/journal").await;
    assert_eq!(status, 200);
    let record = journal_record(journal["entities"].as_array().unwrap(), "ida");
    assert_eq!(record["last_active_day"], five_days_ago);
    assert_eq!(
        journal_facet(record, "work")["last_active_day"],
        five_days_ago
    );

    // 5. GET /app/entities/api/journal/entity/ida -> entity and work facet row
    let (status, journal_entity) = call(root, "/app/entities/api/journal/entity/ida").await;
    assert_eq!(status, 200);
    let entity = &journal_entity["entity"];
    assert_eq!(entity["last_active_day"], five_days_ago);
    assert_eq!(
        journal_facet(entity, "work")["last_active_day"],
        five_days_ago
    );
}

#[tokio::test]
async fn last_mentioned_is_null_when_the_observation_has_no_source_day() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title": "Work"}));

    let now_ms = jiff::Timestamp::now().as_millisecond();

    write(
        root,
        "entities/nora/entity.json",
        json!({"id": "nora", "name": "Nora", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/nora/entity.json",
        json!({"entity_id": "nora"}),
    );
    write_raw(
        root,
        "facets/work/entities/nora/observations.jsonl",
        format!("{{\"id\":1,\"content\":\"seen\",\"observed_at\":{now_ms}}}\n").as_bytes(),
    );

    write(
        root,
        "entities/gus/entity.json",
        json!({"id": "gus", "name": "Gus", "type": "Person"}),
    );
    write(
        root,
        "facets/work/entities/gus/entity.json",
        json!({"entity_id": "gus"}),
    );
    write_raw(
        root,
        "facets/work/entities/gus/observations.jsonl",
        format!("{{\"id\":1,\"content\":\"seen\",\"source_day\":\"garbage\",\"observed_at\":{now_ms}}}\n").as_bytes(),
    );

    for id in ["nora", "gus"] {
        // 1. GET /app/entities/api/work -> attached card
        let (status, facet) = call(root, "/app/entities/api/work").await;
        assert_eq!(status, 200);
        let card = facet["attached"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == id)
            .unwrap_or_else(|| panic!("missing attached card {id}"));
        assert!(
            card["last_active_ts"].is_null(),
            "card last_active_ts for {id}"
        );
        assert!(
            card["last_active_day"].is_null(),
            "card last_active_day for {id}"
        );

        // 2. GET /app/entities/api/work/entity/<id> -> entity
        let (status, detail) = call(root, &format!("/app/entities/api/work/entity/{id}")).await;
        assert_eq!(status, 200);
        assert!(
            detail["entity"]["last_active_ts"].is_null(),
            "detail last_active_ts for {id}"
        );
        assert!(
            detail["entity"]["last_active_day"].is_null(),
            "detail last_active_day for {id}"
        );

        // 3. GET /app/entities/api/journal/summary -> summary item
        let (status, summary) = call(root, "/app/entities/api/journal/summary").await;
        assert_eq!(status, 200);
        let item = summary["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == id)
            .unwrap_or_else(|| panic!("missing summary item {id}"));
        assert!(
            item["last_active_ts"].is_null(),
            "summary last_active_ts for {id}"
        );
        assert!(
            item["last_active_day"].is_null(),
            "summary last_active_day for {id}"
        );

        // 4. GET /app/entities/api/journal -> record and work facet row
        let (status, journal) = call(root, "/app/entities/api/journal").await;
        assert_eq!(status, 200);
        let record = journal_record(journal["entities"].as_array().unwrap(), id);
        assert!(
            record["last_active_ts"].is_null(),
            "journal record last_active_ts for {id}"
        );
        assert!(
            record["last_active_day"].is_null(),
            "journal record last_active_day for {id}"
        );
        let work_facet = journal_facet(record, "work");
        assert!(
            work_facet["last_active_ts"].is_null(),
            "journal facet last_active_ts for {id}"
        );
        assert!(
            work_facet["last_active_day"].is_null(),
            "journal facet last_active_day for {id}"
        );

        // 5. GET /app/entities/api/journal/entity/<id> -> entity and work facet row
        let (status, journal_entity) =
            call(root, &format!("/app/entities/api/journal/entity/{id}")).await;
        assert_eq!(status, 200);
        let entity = &journal_entity["entity"];
        assert!(
            entity["last_active_ts"].is_null(),
            "journal entity last_active_ts for {id}"
        );
        assert!(
            entity["last_active_day"].is_null(),
            "journal entity last_active_day for {id}"
        );
        let work_facet = journal_facet(entity, "work");
        assert!(
            work_facet["last_active_ts"].is_null(),
            "journal entity work facet last_active_ts for {id}"
        );
        assert!(
            work_facet["last_active_day"].is_null(),
            "journal entity work facet last_active_day for {id}"
        );
    }
}

#[tokio::test]
async fn create_entity_reattaches_detached_relationship() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (detach_status, _) = delete(j.path(), "/app/entities/api/work/entity/a").await;
    assert_eq!(detach_status, 200);
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"type":"Person","name":"Alice","description":"friend"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response, json!({"success":true,"reattached":true}));
}

#[tokio::test]
async fn create_entity_refuses_duplicate_active_name() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"type":"Person","name":"Alice"}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_already_exists");
}

#[tokio::test]
async fn create_entity_refuses_invalid_type() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"type":"Vehicle","name":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "invalid_entity_type");
}

#[tokio::test]
async fn update_entity_renames_and_adds_comma_delimited_aliases() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/update",
        json!({
            "old_name":"Alice",
            "new_name":"Alicia",
            "type":"Company",
            "aka_list":" Ally, A , , "
        }),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["entity"]["name"], "Alicia");
    assert_eq!(response["entity"]["type"], "Company");
    assert_eq!(response["entity"]["aka"], json!(["A", "Ally"]));
    let (_, identity) = call(j.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(identity["entity"]["name"], "Alicia");
    assert_eq!(identity["entity"]["aka"], json!(["A", "Ally"]));
}

#[tokio::test]
async fn update_entity_refuses_name_collision() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_entity(j.path(), "b", "Bob");
    seed_facet_entity(j.path(), "work", "a");
    seed_facet_entity(j.path(), "work", "b");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/update",
        json!({"old_name":"Alice","new_name":"Bob"}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_already_exists");
}

#[tokio::test]
async fn update_entity_refuses_alias_collision() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_entity(j.path(), "b", "Bob");
    seed_facet_entity(j.path(), "work", "a");
    seed_facet_entity(j.path(), "work", "b");
    let (status, response) = put(
        j.path(),
        "/app/entities/api/work/update",
        json!({"old_name":"Alice","new_name":"Alice","aka_list":"Bob"}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_alias_conflict");
}

#[tokio::test]
async fn update_entity_requires_new_name() {
    let j = Journal::new();
    let (_, response) = put(
        j.path(),
        "/app/entities/api/work/update",
        json!({"old_name":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn record_merge_candidate_creates_then_updates_pair() {
    let j = Journal::new();
    let path = "/app/entities/api/record-merge-candidate";
    let (created_status, created) = post(
        j.path(),
        path,
        json!({
            "facet":"work",
            "day":"20260101",
            "source":"Alice",
            "target":"Alicia",
            "evidence":"first evidence",
            "detections":"not a number",
            "needs":2,
        }),
    )
    .await;
    assert_eq!(created_status, 200);
    assert_eq!(created["created"], true);
    assert_eq!(created["row"]["source_slug"], "alice");
    assert_eq!(created["row"]["evidence"]["summary"], "first evidence");
    let (_, updated) = post(
        j.path(),
        path,
        json!({
            "facet":"work",
            "day":"20260102",
            "source":"Alice",
            "target":"Alicia",
            "evidence":"updated evidence",
            "detections":"3",
        }),
    )
    .await;
    assert_eq!(updated["created"], false);
    assert_eq!(updated["row"]["evidence"]["summary"], "updated evidence");
    assert_eq!(updated["row"]["evidence"]["detection_count"], 3);
    let (_, listed) = call(j.path(), "/app/entities/api/merge-candidates?facet=work").await;
    assert_eq!(listed["total"], 1);
    assert_eq!(listed["items"][0]["last_surfaced"], "20260102");
    assert_eq!(
        listed["items"][0]["evidence"]["summary"],
        "updated evidence"
    );
}

#[tokio::test]
async fn record_merge_candidate_refuses_same_slug_pair() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/record-merge-candidate",
        json!({
            "facet":"work",
            "day":"20260101",
            "source":"Alice",
            "target":" alice ",
            "evidence":"evidence",
        }),
    )
    .await;
    assert_eq!(response["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn record_merge_candidate_requires_evidence() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/record-merge-candidate",
        json!({
            "facet":"work",
            "day":"20260101",
            "source":"Alice",
            "target":"Alicia",
        }),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

fn merge_candidate_request(commit: bool) -> Value {
    json!({
        "facet": "work",
        "source_slug": "source",
        "target_slug": "target",
        "commit": commit,
    })
}

/// The suggestion a journal already held before its record of merges was
/// damaged or a merge stopped partway. Neither lets a new one be made.
fn suggested_earlier(root: &Path) {
    let row = json!({"facet": "work", "source": "source", "source_slug": "source",
        "target": "target", "target_slug": "target", "status": "open", "evidence": {}});
    let rows = format!("{row}\n");
    write_raw(root, "entities/review-candidates.jsonl", rows.as_bytes());
}

async fn seed_open_merge_candidate(root: &Path) {
    let (status, row) = post(
        root,
        "/app/entities/api/record-merge-candidate",
        json!({
            "facet": "work",
            "day": "20260101",
            "source": "Source",
            "target": "Target",
            "evidence": "matching evidence",
        }),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(row["created"], true);
}

#[tokio::test]
async fn accept_merge_candidate_previews_open_candidate() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    seed_open_merge_candidate(j.path()).await;

    let (status, response) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(false),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "preview");
    assert_eq!(response["kind"], "entity_merge");
    assert_eq!(response["key"], "work|source|target");
    // The merged name is kept as an alias, as the commit keeps it.
    assert_eq!(response["fields"]["akas_added"], 1);
    assert_eq!(response["fields"]["emails_added_count"], 0);
    assert_eq!(response["fields"]["other_changes_not_previewed"], true);
    assert!(response["fields"].get("facet_moved_count").is_none());
    assert!(response["fields"].get("observations_appended").is_none());
}

#[tokio::test]
async fn a_suggestion_ends_when_one_of_its_two_becomes_a_place() {
    for (place, person) in [("source", "target"), ("target", "source")] {
        let j = Journal::new();
        seed_search_entity(j.path(), "source", "Source", "Person", &[]);
        seed_search_entity(j.path(), "target", "Target", "Person", &[]);
        seed_open_merge_candidate(j.path()).await;
        let listed = || call(j.path(), "/app/entities/api/journal/tidy-up");
        assert_eq!(listed().await.1["duplicates"]["count"], 1);

        // A company and a place can still be one.
        for (kind, pairs) in [("Company", 1), ("Person", 0)] {
            seed_search_entity(j.path(), person, "Other", kind, &[]);
            seed_search_entity(j.path(), place, "Austin", "Place", &[]);
            assert_eq!(listed().await.1["duplicates"]["count"], pairs, "{kind}");
            for id in ["source", "target"] {
                let uri = format!("/app/entities/api/journal/entity/{id}");
                let page = call(j.path(), &uri).await.1;
                let offered = page["open_merge_suggestions"]
                    .as_array()
                    .unwrap_or_else(|| panic!("{page}"));
                assert_eq!(offered.len(), pairs, "{kind} {id}");
            }
        }
        for commit in [false, true] {
            let (_, answer) = post(
                j.path(),
                "/app/entities/api/accept-merge-candidate",
                merge_candidate_request(commit),
            )
            .await;
            assert_eq!(answer["status"], "error", "{place} {commit} {answer}");
        }
        for id in ["source", "target"] {
            let uri = format!("/app/entities/api/journal/entity/{id}");
            assert_eq!(call(j.path(), &uri).await.0, 200, "{id}");
        }
    }
}

#[tokio::test]
async fn accept_merge_candidate_commits_and_marks_candidate_accepted() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    seed_open_merge_candidate(j.path()).await;

    let (status, response) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "accepted");
    assert_eq!(response["kind"], "entity_merge");
    assert_eq!(response["candidate"]["status"], "accepted");
    assert_eq!(response["candidate"]["merge_id"], response["merge_id"]);
    assert!(response.get("undo").is_none());
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/source")
            .await
            .0,
        404
    );
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/target")
            .await
            .0,
        200
    );
    let (_, candidates) = call(j.path(), "/app/entities/api/merge-candidates?facet=work").await;
    assert_eq!(candidates["items"][0]["status"], "accepted");
    assert_eq!(candidates["items"][0]["merge_id"], response["merge_id"]);
    let target = solstone_core_entity::read_entity_identity(j.path(), "target")
        .unwrap()
        .unwrap();
    assert!(
        target.value()["aka"]
            .as_array()
            .is_some_and(|aka| aka.contains(&json!("Source"))),
        "{}",
        target.value()
    );
}

/// A journal where v2.0.19 stopped a merge of `source` into `target` before
/// its commit: the fixture the entity crate keeps from that build, with the
/// modes and empty directories git doesn't carry.
#[cfg(unix)]
fn journal_with_an_interrupted_v2019_merge(root: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../solstone-core-entity/tests/fixtures/merge-recovery-v2019");
    let manifest = fs::read_to_string(fixtures.with_extension("modes")).unwrap();
    let mut entries = manifest
        .lines()
        .filter_map(|line| {
            let (mode, path) = line.split_once(' ')?;
            let path = path.strip_prefix("merge-interrupted/")?;
            Some((u32::from_str_radix(mode, 8).unwrap(), path.to_owned()))
        })
        .collect::<Vec<_>>();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    for (_, path) in &entries {
        let from = fixtures.join("merge-interrupted").join(path);
        let to = root.join(path);
        if from.is_file() {
            fs::create_dir_all(to.parent().unwrap()).unwrap();
            fs::copy(&from, &to).unwrap();
        } else {
            fs::create_dir_all(&to).unwrap();
        }
    }
    for (mode, path) in entries.iter().rev() {
        fs::set_permissions(root.join(path), fs::Permissions::from_mode(*mode)).unwrap();
    }
}

#[cfg(unix)]
#[tokio::test]
async fn accept_merge_candidate_settles_an_interrupted_merge_and_merges_again() {
    let j = Journal::new();
    journal_with_an_interrupted_v2019_merge(j.path());
    assert!(!j.path().join("entities/source").exists());
    suggested_earlier(j.path());
    let (status, accepted) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200, "{accepted}");
    assert_eq!(accepted["status"], "accepted");
    let merge_id = accepted["merge_id"].as_str().unwrap();
    assert_ne!(merge_id, "em_18d91a39a8873760");
    let record: Value =
        serde_json::from_slice(&fs::read(j.path().join("entities/retired.json")).unwrap()).unwrap();
    assert_eq!(record["ids"]["source"]["merge_id"], merge_id);
    assert!(!j.path().join("health/entity-merge-recovery").exists());
}

#[tokio::test]
async fn accept_merge_candidate_reads_the_source_by_its_id_not_its_folder() {
    let candidate = |root: &Path| {
        solstone_core_entity::record_merge_candidate(
            root, "work", "20260101", "source", "source", "target", "target", "evidence", None,
            None, None,
        )
        .unwrap();
    };
    let record = json!({"ids":{"source":{"state":"merged","dir":"source_dir","successor":"target","merge_id":"em_1"}}});

    // Another entity in the folder named by the id: the recorded merge is reused.
    let j = Journal::new();
    seed_entity(j.path(), "target", "Target");
    write(
        j.path(),
        "entities/source/entity.json",
        json!({"id":"linus","name":"Linus"}),
    );
    write(j.path(), "entities/retired.json", record.clone());
    candidate(j.path());
    let (status, body) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["status"], "accepted", "{body}");
    assert_eq!(body["merge_id"], "em_1");
    assert!(body["merge"].is_null());

    // The source live in another folder: it is merged now, not taken as merged.
    let j = Journal::new();
    seed_entity(j.path(), "target", "Target");
    write(
        j.path(),
        "entities/restored/entity.json",
        json!({"id":"source","name":"Source"}),
    );
    write(j.path(), "entities/retired.json", record);
    candidate(j.path());
    let (status, body) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_ne!(body["merge_id"], "em_1", "{body}");
}

#[tokio::test]
async fn accept_merge_candidate_says_why_a_recorded_merge_cannot_be_read() {
    let j = Journal::new();
    seed_entity(j.path(), "target", "Target");
    fs::write(j.path().join("entities/retired.json"), b"{broken").unwrap();
    suggested_earlier(j.path());
    let (status, body) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["status"], "error");
    assert!(
        body["error"]
            .as_str()
            .is_some_and(|error| error.contains("entities/retired.json")),
        "{body}"
    );
}

#[cfg(unix)]
#[tokio::test]
async fn accept_merge_candidate_never_reuses_a_merge_that_stopped_before_its_commit() {
    let j = Journal::new();
    journal_with_an_interrupted_v2019_merge(j.path());
    // As a merge on this build leaves it when it stops after writing its
    // record entry: the source is gone and the record names the merge.
    write(
        j.path(),
        "entities/retired.json",
        json!({"ids":{"source":{"state":"merged","dir":"source","successor":"target","merge_id":"em_18d91a39a8873760"}}}),
    );
    suggested_earlier(j.path());
    let (status, accepted) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200, "{accepted}");
    assert_eq!(accepted["status"], "accepted", "{accepted}");
    assert_ne!(accepted["merge_id"], "em_18d91a39a8873760");
    assert!(accepted["merge"].is_object(), "the source was merged again");
}

#[tokio::test]
async fn accept_merge_candidate_reconciles_a_recorded_merge_without_remerging() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    seed_entity(j.path(), "other", "Other");
    seed_open_merge_candidate(j.path()).await;
    for (facet, source, target) in [
        ("personal", "Source", "Target"),
        ("work", "Other", "Source"),
    ] {
        let (status, _) = post(
            j.path(),
            "/app/entities/api/record-merge-candidate",
            json!({"facet":facet,"day":"20260101","source":source,"target":target,"evidence":"matching evidence"}),
        )
        .await;
        assert_eq!(status, 200);
    }
    let (status, merged) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"target","commit":true}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, accepted) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(accepted["status"], "accepted");
    assert_eq!(accepted["merge_id"], merged["merge_id"]);
    let rows = solstone_core_entity::load_merge_candidates(j.path(), None, None).unwrap();
    assert_eq!(rows.len(), 3);
    for row in rows.iter().filter(|row| row["source_slug"] == "source") {
        assert_eq!(row["status"], "accepted");
        assert_eq!(row["merge_id"], merged["merge_id"]);
    }
    let dangling = rows
        .iter()
        .find(|row| row["source_slug"] == "other")
        .unwrap();
    assert_eq!(dangling["status"], "resolved");
    assert_eq!(dangling["resolved_by_merge_id"], merged["merge_id"]);
}

#[tokio::test]
async fn accept_merge_candidate_does_not_adopt_an_older_merge_after_source_reappears() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    seed_open_merge_candidate(j.path()).await;
    let (status, first) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"target","commit":true}),
    )
    .await;
    assert_eq!(status, 200);
    seed_entity(j.path(), "source", "Source Again");
    let (status, accepted) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(true),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(accepted["status"], "accepted");
    assert_ne!(accepted["merge_id"], first["merge_id"]);
    assert!(
        solstone_core_entity::read_entity_identity(j.path(), "source")
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn accept_merge_candidate_reports_missing_candidate_at_ok_status() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        merge_candidate_request(false),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(
        response,
        json!({
            "status": "error",
            "kind": "entity_merge",
            "key": "work|source|target",
            "error": "candidate not found",
        })
    );
}

#[tokio::test]
async fn accept_merge_candidate_requires_source_slug() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/accept-merge-candidate",
        json!({"facet":"work", "target_slug":"target"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn merge_preview_returns_plan_without_mutating_entities() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"target"}),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(response["source_id"], "source");
    assert_eq!(response["target_id"], "target");
    assert!(response.get("undo").is_none());
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/source")
            .await
            .0,
        200
    );
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/target")
            .await
            .0,
        200
    );
}

#[tokio::test]
async fn merge_commit_merges_entities_and_reports_it_is_permanent() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"target","commit":true}),
    )
    .await;
    assert_eq!(status, 200);
    assert!(response["merge_id"].as_str().is_some());
    assert!(response.get("undo").is_none());
    assert_eq!(
        post(
            j.path(),
            &format!(
                "/app/entities/api/merge/{}/undo",
                response["merge_id"].as_str().unwrap()
            ),
            json!({}),
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/source")
            .await
            .0,
        404
    );
    assert_eq!(
        call(j.path(), "/app/entities/api/journal/entity/target")
            .await
            .0,
        200
    );
}

#[tokio::test]
async fn merge_repair_refusals_have_exact_variant_key_sets() {
    let merge_error = solstone_core_entity::EntityMergeError::Failed {
        failed_phase: "audit".to_owned(),
        report: Box::new(solstone_core_entity::EntityMergeReport {
            merge_id: "m1".to_owned(),
            source_id: "source".to_owned(),
            target_id: "target".to_owned(),
            completed_phases: vec!["identity".to_owned()],
            aliases_added: 1,
            emails_added: 0,
            counts: serde_json::Value::Null,
        }),
        rollback_error: None,
    };
    let (merge_status, merge) = response_value(crate::router::classify_merge_error(
        &merge_error,
        solstone_core_convey_http::window_catalog::ENGLISH,
    ))
    .await;
    assert_eq!(merge_status, 500);
    let merge_keys: BTreeSet<_> = merge.as_object().unwrap().keys().cloned().collect();
    assert_eq!(
        merge_keys,
        BTreeSet::from([
            "detail".to_owned(),
            "error".to_owned(),
            "failed_phase".to_owned(),
            "mutation_applied".to_owned(),
            "operation_state".to_owned(),
            "reason_code".to_owned(),
            "safe_remediation".to_owned(),
            "source_id".to_owned(),
            "source_state".to_owned(),
            "target_id".to_owned(),
            "target_state".to_owned(),
        ])
    );
    assert!(!merge_keys.contains("merge_id"));
    assert_oracle_refusal(
        "_entity_operation_error:257",
        (merge_status, merge),
        "entity_operation_failed",
        500,
    );
}

#[tokio::test]
async fn merge_classifier_precedence_handles_not_found_and_busy() {
    let not_found = solstone_core_entity::EntityMergeError::Refused(
        "Target entity NOT FOUND: target".to_owned(),
    );
    let (not_found_status, not_found_response) =
        response_value(crate::router::classify_merge_error(
            &not_found,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await;
    assert_oracle_refusal(
        "_entity_operation_error:282",
        (not_found_status, not_found_response),
        "entity_not_found",
        404,
    );

    let busy = solstone_core_entity::EntityMergeError::Refused("worker is BUSY".to_owned());
    let (busy_status, busy_response) = response_value(crate::router::classify_merge_error(
        &busy,
        solstone_core_convey_http::window_catalog::ENGLISH,
    ))
    .await;
    assert_oracle_refusal(
        "_entity_operation_error:288",
        (busy_status, busy_response),
        "entity_busy",
        503,
    );
}

#[tokio::test]
async fn classifier_refusal_sites_cover_remaining_message_branches() {
    let blocked =
        solstone_core_entity::EntityMergeError::Refused("target entity is hidden".to_owned());
    assert_oracle_refusal(
        "_entity_operation_error:284",
        response_value(crate::router::classify_merge_error(
            &blocked,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await,
        "entity_blocked",
        400,
    );

    let invalid_request = solstone_core_entity::EntityMergeError::Refused(
        "merge would create two principal entities".to_owned(),
    );
    assert_oracle_refusal(
        "_entity_operation_error:286",
        response_value(crate::router::classify_merge_error(
            &invalid_request,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await,
        "invalid_request_value",
        400,
    );

    let not_a_person = solstone_core_entity::EntityMergeError::Refused(
        "can't merge you into something that isn't a person.".to_owned(),
    );
    assert_oracle_refusal(
        "_entity_operation_error:286",
        response_value(crate::router::classify_merge_error(
            &not_a_person,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await,
        "invalid_request_value",
        400,
    );

    let generic = solstone_core_entity::EntityMergeError::Refused(
        "merge failed to publish durable history".to_owned(),
    );
    let generic_response = response_value(crate::router::classify_merge_error(
        &generic,
        solstone_core_convey_http::window_catalog::ENGLISH,
    ))
    .await;
    assert_oracle_refusal(
        "_entity_operation_error:289",
        generic_response,
        "entity_operation_failed",
        500,
    );
}

#[tokio::test]
async fn classifier_precedence_prefers_not_found_over_blocked_and_busy() {
    let combined = solstone_core_entity::EntityMergeError::Refused(
        "target was not found because it is hidden and the worker is busy".to_owned(),
    );
    assert_oracle_refusal(
        "_entity_operation_error:282",
        response_value(crate::router::classify_merge_error(
            &combined,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await,
        "entity_not_found",
        404,
    );
}

#[tokio::test]
async fn merge_refuses_missing_target_through_classifier() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"missing"}),
    )
    .await;
    assert_eq!(status, 404);
    assert_eq!(response["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn merge_refuses_identical_entities_through_classifier() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    let (status, response) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"source"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_request_value");
}

// The classifier reads refusal text, so each owner refusal from `plan_merge`
// goes through the real route: a rewording that loses its reason reds here.
#[tokio::test]
async fn merge_owner_refusals_keep_their_reason_through_classifier() {
    let cases = [
        (
            json!({"id":"source","name":"Source","type":"Person","blocked":true}),
            json!({"id":"target","name":"Target","type":"Person"}),
            "entity_blocked",
            "can't merge something that's hidden. unhide it first.",
        ),
        (
            json!({"id":"source","name":"Source","type":"Person"}),
            json!({"id":"target","name":"Target","type":"Person","blocked":true}),
            "entity_blocked",
            "can't merge into something that's hidden. unhide it first.",
        ),
        (
            json!({"id":"source","name":"Source","type":"Person","is_principal":true}),
            json!({"id":"target","name":"Target","type":"Person","is_principal":true}),
            "invalid_request_value",
            "can't merge these: both are marked as you.",
        ),
        (
            json!({"id":"source","name":"Source","type":"Person"}),
            json!({"id":"target","name":"Target","type":"Place"}),
            "invalid_request_value",
            "can't merge a person into something that isn't a person.",
        ),
        (
            json!({"id":"source","name":"Source","type":"Person","is_principal":true}),
            json!({"id":"target","name":"Target","type":"Place"}),
            "invalid_request_value",
            "can't merge you into something that isn't a person.",
        ),
    ];
    for (source, target, code, detail) in cases {
        for commit in [false, true] {
            let j = Journal::new();
            write(j.path(), "entities/source/entity.json", source.clone());
            write(j.path(), "entities/target/entity.json", target.clone());
            let (status, response) = post(
                j.path(),
                "/app/entities/api/merge",
                json!({"source_slug":"source","target_slug":"target","commit":commit}),
            )
            .await;
            assert_eq!(status, 400, "{detail} (commit {commit}): status");
            assert_eq!(response["reason_code"], code, "{detail} (commit {commit})");
            assert_eq!(response["detail"], detail, "commit {commit}");
        }
    }
}

#[tokio::test]
async fn merge_requires_source_slug() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"target_slug":"target"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

fn merge_candidate_dismiss_request() -> Value {
    json!({
        "facet": "work",
        "source_slug": "source",
        "target_slug": "target",
    })
}

#[tokio::test]
async fn dismiss_merge_candidate_marks_candidate_dismissed() {
    let j = Journal::new();
    seed_open_merge_candidate(j.path()).await;

    let (status, response) = post(
        j.path(),
        "/app/entities/api/dismiss-merge-candidate",
        merge_candidate_dismiss_request(),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "dismissed");
    assert_eq!(response["kind"], "entity_merge");
    assert_eq!(response["key"], "work|source|target");
    assert_eq!(response["candidate"]["status"], "dismissed");
    let (_, candidates) = call(j.path(), "/app/entities/api/merge-candidates?facet=work").await;
    assert_eq!(candidates["items"][0]["status"], "dismissed");
}

#[tokio::test]
async fn dismiss_merge_candidate_reports_already_dismissed() {
    let j = Journal::new();
    seed_open_merge_candidate(j.path()).await;
    let (_, first) = post(
        j.path(),
        "/app/entities/api/dismiss-merge-candidate",
        merge_candidate_dismiss_request(),
    )
    .await;
    assert_eq!(first["status"], "dismissed");

    let (status, second) = post(
        j.path(),
        "/app/entities/api/dismiss-merge-candidate",
        merge_candidate_dismiss_request(),
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(second["status"], "already_dismissed");
    assert_eq!(second["candidate"]["status"], "dismissed");
}

#[tokio::test]
async fn dismiss_merge_candidate_reports_missing_candidate_at_ok_status() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/dismiss-merge-candidate",
        merge_candidate_dismiss_request(),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(
        response,
        json!({
            "status": "error",
            "kind": "entity_merge",
            "key": "work|source|target",
            "error": "candidate not found",
        })
    );
}

#[tokio::test]
async fn dismiss_merge_candidate_requires_target_slug() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/dismiss-merge-candidate",
        json!({"facet":"work", "source_slug":"source"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn observations_requires_name() {
    let j = Journal::new();
    let (_, v) = call(j.path(), "/app/entities/api/work/observations").await;
    assert_eq!(v["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn resolve_exact_match_is_read_only() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alice Adams");
    seed_facet_entity(j.path(), "work", "alice");
    let ambiguities = j.path().join("entities/ambiguities.jsonl");
    let before = fs::read(&ambiguities).ok();

    let (status, response) = call(
        j.path(),
        "/app/entities/api/work/resolve?name=Alice%20Adams",
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["resolved"]["id"], "alice");
    assert_eq!(response["candidates"], json!([]));
    assert_eq!(fs::read(&ambiguities).ok(), before);
}

#[tokio::test]
async fn resolve_ambiguous_candidates_have_type_without_writing() {
    let j = Journal::new();
    seed_entity(j.path(), "sarah-connor", "Sarah Connor");
    seed_entity(j.path(), "sarah-lee", "Sarah Lee");
    seed_facet_entity(j.path(), "work", "sarah-connor");
    seed_facet_entity(j.path(), "work", "sarah-lee");
    let ambiguities = j.path().join("entities/ambiguities.jsonl");
    let before = fs::read(&ambiguities).ok();

    let (status, response) = call(j.path(), "/app/entities/api/work/resolve?name=Sarah").await;

    assert_eq!(status, 200);
    assert_eq!(response["resolved"], Value::Null);
    assert_eq!(response["candidates"].as_array().unwrap().len(), 2);
    assert!(
        response["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .all(|candidate| candidate["type"] == "Person")
    );
    assert_eq!(fs::read(&ambiguities).ok(), before);
}

#[tokio::test]
async fn resolve_no_match_supplies_closest_candidates() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alice Adams");
    seed_entity(j.path(), "bob", "Bob Brown");
    seed_facet_entity(j.path(), "work", "alice");
    seed_facet_entity(j.path(), "work", "bob");

    let (status, response) = call(j.path(), "/app/entities/api/work/resolve?name=Quasar").await;

    assert_eq!(status, 200);
    assert_eq!(response["resolved"], Value::Null);
    assert_eq!(response["candidates"].as_array().unwrap().len(), 2);
    assert!(
        response["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .all(|candidate| candidate.get("type").is_some())
    );
}

#[tokio::test]
async fn resolve_reports_a_blocked_match_without_resolving_it() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/blocked/entity.json",
        json!({"id":"blocked","name":"Blocked Person","type":"Person","blocked":true}),
    );
    seed_facet_entity(j.path(), "work", "blocked");

    let (status, response) = call(
        j.path(),
        "/app/entities/api/work/resolve?name=Blocked%20Person",
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["resolved"], Value::Null);
    assert_eq!(response["blocked"], true);
    assert_eq!(response["blocked_name"], "Blocked Person");
}

#[tokio::test]
async fn resolve_requires_name() {
    let j = Journal::new();
    let (status, response) = call(j.path(), "/app/entities/api/work/resolve").await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn detect_resolves_a_slug_variant_to_the_canonical_name() {
    let j = Journal::new();
    seed_entity(j.path(), "alice-adams", "Alice Adams");
    seed_facet_entity(j.path(), "work", "alice-adams");

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected",
        json!({
            "day":"20260101",
            "type":"Person",
            "entity":"alice-adams",
            "description":"mentioned in a call",
        }),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["name"], "Alice Adams");
    let (_, detected) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(detected["items"][0]["name"], "Alice Adams");
}

#[tokio::test]
async fn detect_ambiguous_query_records_ambiguity_and_raw_name() {
    let j = Journal::new();
    seed_entity(j.path(), "sarah-connor", "Sarah Connor");
    seed_entity(j.path(), "sarah-lee", "Sarah Lee");
    seed_facet_entity(j.path(), "work", "sarah-connor");
    seed_facet_entity(j.path(), "work", "sarah-lee");

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected",
        json!({
            "day":"20260101",
            "type":"Person",
            "entity":"Sarah",
            "description":"ambiguous mention",
        }),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["name"], "Sarah");
    let (_, detected) = call(j.path(), "/app/entities/api/work/detected?day=20260101").await;
    assert_eq!(detected["items"][0]["name"], "Sarah");
    let (_, ambiguities) = call(j.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(ambiguities["total"], 1);
    assert_eq!(ambiguities["items"][0]["latest_query"], "Sarah");
}

#[tokio::test]
async fn detect_blocked_probe_does_not_overwrite_recorded_ambiguity() {
    let j = Journal::new();
    seed_entity(j.path(), "sarah-connor", "Sarah Connor");
    seed_entity(j.path(), "sarah-lee", "Sarah Lee");
    seed_facet_entity(j.path(), "work", "sarah-connor");
    seed_facet_entity(j.path(), "work", "sarah-lee");
    let request = json!({
        "day":"20260101",
        "type":"Person",
        "entity":"Sarah",
        "description":"ambiguous mention",
    });
    let (first_status, _) =
        post(j.path(), "/app/entities/api/work/detected", request.clone()).await;
    assert_eq!(first_status, 200);
    let (_, before) = call(j.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(before["total"], 1);

    write(
        j.path(),
        "entities/sarah-blocked/entity.json",
        json!({"id":"sarah-blocked","name":"Sarah","type":"Person","blocked":true}),
    );
    seed_facet_entity(j.path(), "work", "sarah-blocked");
    let (status, response) = post(j.path(), "/app/entities/api/work/detected", request).await;

    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "entity_blocked");
    let (_, after) = call(j.path(), "/app/entities/api/ambiguities").await;
    assert_eq!(after["items"], before["items"]);
}

#[tokio::test]
async fn detect_refuses_a_blocked_exact_match() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/blocked/entity.json",
        json!({"id":"blocked","name":"Blocked Person","type":"Person","blocked":true}),
    );
    seed_facet_entity(j.path(), "work", "blocked");

    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected",
        json!({
            "day":"20260101",
            "type":"Person",
            "entity":"Blocked Person",
            "description":"blocked mention",
        }),
    )
    .await;

    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "entity_blocked");
}

#[tokio::test]
async fn detect_requires_description() {
    let j = Journal::new();
    let (_, response) = post(
        j.path(),
        "/app/entities/api/work/detected",
        json!({"day":"20260101","type":"Person","entity":"Alice"}),
    )
    .await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn detect_refuses_invalid_type() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/detected",
        json!({
            "day":"20260101",
            "type":"Organization",
            "entity":"Alice",
            "description":"invalid type",
        }),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(response["reason_code"], "invalid_entity_type");
    for kind in solstone_core_entity::ENTITY_TYPES {
        assert!(response["detail"].as_str().unwrap().contains(kind));
    }
}

fn seed_linked(root: &Path, id: &str, name: &str) {
    seed_entity(root, id, name);
    write(
        root,
        "facets/work/facet.json",
        json!({"title": "Work", "description": "", "color": "blue", "emoji": "💼"}),
    );
    write(
        root,
        &format!("facets/work/entities/{id}/entity.json"),
        json!({"entity_id": id}),
    );
}

#[tokio::test]
async fn deleting_an_entity_moves_it_and_its_links_to_the_trash() {
    let j = Journal::new();
    seed_linked(j.path(), "target", "Target");
    write(
        j.path(),
        "config/journal.json",
        json!({"identity": {"timezone": "America/Denver"}}),
    );
    let (status, preview) = call(j.path(), "/app/entities/api/journal/entity/target/delete").await;
    assert_eq!(status, 200, "{preview}");
    assert_eq!(preview["facets"], 1);
    assert_eq!(preview["voice"], false);

    let (status, response) = delete(j.path(), "/app/entities/api/journal/entity/target").await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(response["success"], true);
    let item = response["trash"]["id"].as_str().unwrap();
    assert!(response["trash"]["erase_at"].is_string());
    assert!(!j.path().join("entities/target").exists());
    assert!(!j.path().join("facets/work/entities/target").exists());
    let held = solstone_core_trash::item(j.path(), item).unwrap().unwrap();
    assert_eq!(held.unit, solstone_core_removals::Unit::Entity);
    // The day it is erased on, in the owner's zone, beside the time.
    assert_eq!(
        response["trash"]["erase_day"],
        solstone_core_journal_config::owner_day(j.path(), held.erase_at().unwrap())
    );
    assert_eq!(
        held.surface,
        solstone_core_removals::Surface::Web {
            page: solstone_core_removals::Page::Entities
        }
    );
    assert!(!j.path().join("config/entity-deletes").exists());

    let (status, again) = delete(j.path(), "/app/entities/api/journal/entity/target").await;
    assert_eq!(status, 404, "{again}");
    assert_eq!(again["reason"], "gone");
}

#[tokio::test]
async fn deleting_an_entity_with_erase_erases_it_at_once() {
    let j = Journal::new();
    seed_linked(j.path(), "target", "Target");
    let (status, response) = delete_json(
        j.path(),
        "/app/entities/api/journal/entity/target",
        json!({"erase": true}),
    )
    .await;
    assert_eq!(status, 200, "{response}");
    assert_eq!(response, json!({"success": true, "erased": true}));
    assert!(!j.path().join("entities/target").exists());
    assert!(solstone_core_trash::list(j.path()).unwrap().is_empty());
}

#[tokio::test]
async fn the_principal_entity_is_refused_and_stays() {
    let j = Journal::new();
    write(
        j.path(),
        "entities/principal/entity.json",
        json!({"id":"principal","name":"Me","type":"Person","is_principal":true}),
    );
    let (status, response) = delete(j.path(), "/app/entities/api/journal/entity/principal").await;
    assert_eq!(status, 400, "{response}");
    assert_eq!(response["success"], false);
    assert_eq!(response["reason"], "principal");
    assert!(j.path().join("entities/principal/entity.json").is_file());
    let (_, preview) = call(j.path(), "/app/entities/api/journal/entity/missing/delete").await;
    assert_eq!(preview["reason"], "gone");
}

#[tokio::test]
async fn a_set_moves_each_entity_and_names_each_refusal() {
    let j = Journal::new();
    seed_linked(j.path(), "ada", "Ada");
    seed_entity(j.path(), "bea", "Bea");
    write(
        j.path(),
        "entities/me/entity.json",
        json!({"id":"me","name":"Me","type":"Person","is_principal":true}),
    );
    let (status, response) = post(
        j.path(),
        "/app/entities/api/journal/delete",
        json!({"ids": ["ada", "bea", "me", "nobody", "ada"]}),
    )
    .await;
    assert_eq!(status, 200, "{response}");
    let done: Vec<&str> = response["done"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["id"].as_str().unwrap())
        .collect();
    assert_eq!(done, ["ada", "bea"]);
    assert!(response["done"][0]["result"]["trash"]["id"].is_string());
    let failed: Vec<(&str, &str)> = response["failed"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| (row["id"].as_str().unwrap(), row["reason"].as_str().unwrap()))
        .collect();
    assert_eq!(failed, [("nobody", "gone"), ("me", "principal")]);
    assert!(!j.path().join("entities/ada").exists());
    assert!(!j.path().join("entities/bea").exists());
    assert!(j.path().join("entities/me/entity.json").is_file());

    let (status, bad) = post(
        j.path(),
        "/app/entities/api/journal/delete",
        json!({"ids": []}),
    )
    .await;
    assert_eq!(status, 400, "{bad}");
    assert_eq!(bad["reason"], "bad_request");
}

#[tokio::test]
async fn accept_facet_candidate_creates_facet_and_marks_candidate_accepted() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "project-alpha", "Project Alpha", "open");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"project-alpha"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "accepted");
    assert_eq!(response["facet_slug"], "project-alpha");
    assert_eq!(response["candidate"]["status"], "accepted");
    assert!(j.path().join("facets/project-alpha/facet.json").is_file());
}

#[tokio::test]
async fn accept_facet_candidate_humanizes_a_slug_style_suggested_name() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "low_light_capture", "low_light_capture", "open");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"low_light_capture"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "accepted");
    assert_eq!(response["facet_slug"], "low-light-capture");
    let declaration = j.path().join("facets/low-light-capture/facet.json");
    assert!(declaration.is_file());
    let saved: Value = serde_json::from_slice(&fs::read(declaration).unwrap()).unwrap();
    assert_eq!(saved["title"], "low light capture");
}

#[tokio::test]
async fn accept_facet_candidate_takes_a_name_in_any_script() {
    let j = Journal::new();
    let mut made = std::collections::BTreeSet::new();
    for name in ["仕事", "工作", "事业", "失业", "会议A", "授课A"] {
        seed_facet_candidate(j.path(), name, name, "open");
        let (status, response) = post(
            j.path(),
            "/app/curation/api/facet/accept",
            json!({"name_key":name}),
        )
        .await;
        assert_eq!(status, 200, "{name}: {response}");
        let facet = response["facet_slug"].as_str().unwrap().to_owned();
        let declaration = j.path().join(format!("facets/{facet}/facet.json"));
        let saved: Value = serde_json::from_slice(&fs::read(declaration).unwrap()).unwrap();
        assert_eq!(saved["title"], name);
        assert!(made.insert(facet.clone()), "{name} shares {facet}");
    }
}

#[tokio::test]
async fn accept_facet_candidate_never_writes_over_a_damaged_facet() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "工作", "工作", "open");
    let folder = j
        .path()
        .join("facets")
        .join(solstone_core_facets::facet_slug("工作"));
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("facet.json"), b"{broken").unwrap();
    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"工作"}),
    )
    .await;
    assert_eq!(status, 400, "{response}");
    assert_eq!(fs::read(folder.join("facet.json")).unwrap(), b"{broken");
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1);
}

#[tokio::test]
async fn accept_facet_candidate_refuses_existing_facet_without_overwriting_it() {
    let j = Journal::new();
    write(
        j.path(),
        "facets/work/facet.json",
        json!({
            "id":"work",
            "title":"Existing Work",
            "description":"keep this",
            "color":"#123456",
            "emoji":"🛠️",
        }),
    );
    let declaration = j.path().join("facets/work/facet.json");
    let before = fs::read(&declaration).unwrap();
    seed_facet_candidate(j.path(), "work", "Work", "open");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"work"}),
    )
    .await;

    assert_eq!(status, 400);
    assert_eq!(response["status"], "error");
    assert_eq!(response["error"], "Facet 'work' already exists");
    assert_eq!(fs::read(declaration).unwrap(), before);
}

// The facet is made before its suggestion is marked, so a try can stop in between.
#[tokio::test]
async fn accept_facet_candidate_finishes_what_an_earlier_try_began() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "project-alpha", "Project Alpha", "open");
    solstone_core_facets::create_titled_facet(j.path(), "Project Alpha", "", "", "", None).unwrap();
    let declaration = j.path().join("facets/project-alpha/facet.json");
    let before = fs::read(&declaration).unwrap();

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"project-alpha"}),
    )
    .await;

    assert_eq!(status, 200, "{response}");
    assert_eq!(response["status"], "accepted");
    assert_eq!(response["facet_slug"], "project-alpha");
    assert_eq!(response["candidate"]["status"], "accepted");
    assert_eq!(fs::read(declaration).unwrap(), before);
}

#[tokio::test]
async fn a_facet_suggestion_that_cannot_be_restored_says_why() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "work", "Work", "accepted");
    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/restore",
        json!({"name_key":"work"}),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(
        response["error"],
        window_catalog::text(
            window_catalog::ENGLISH,
            "journal.window.entities.response.candidate.facet.candidate.restore.accepted",
        )
        .to_string()
    );
}

#[tokio::test]
async fn accept_facet_candidate_refuses_an_invalid_derived_slug() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "123-start", "123 Start", "open");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"123-start"}),
    )
    .await;

    assert_eq!(status, 400);
    assert_eq!(response["status"], "error");
    assert_eq!(
        response["error"],
        "Invalid facet name '123-start': must be lowercase, start with a letter, and contain only letters, digits, hyphens, or underscores"
    );
    assert!(!j.path().join("facets/123-start").exists());
}

#[tokio::test]
async fn accept_facet_candidate_reports_already_accepted() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "project-alpha", "Project Alpha", "accepted");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"project-alpha"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "already_accepted");
    assert_eq!(response["candidate"]["status"], "accepted");
}

#[tokio::test]
async fn accept_facet_candidate_reports_missing_candidate_at_bad_request() {
    let j = Journal::new();
    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/accept",
        json!({"name_key":"missing"}),
    )
    .await;

    assert_eq!(status, 400);
    assert_eq!(response["status"], "error");
    assert_eq!(response["kind"], "facet_candidate");
    assert_eq!(response["error"], "candidate not found");
}

#[tokio::test]
async fn dismiss_facet_candidate_marks_candidate_dismissed() {
    let j = Journal::new();
    seed_facet_candidate(j.path(), "project-alpha", "Project Alpha", "open");

    let (status, response) = post(
        j.path(),
        "/app/curation/api/facet/dismiss",
        json!({"name_key":"project-alpha"}),
    )
    .await;

    assert_eq!(status, 200);
    assert_eq!(response["status"], "dismissed");
    assert_eq!(response["candidate"]["status"], "dismissed");
    let (_, candidates) = call(j.path(), "/app/curation/api/facet/candidates").await;
    assert_eq!(candidates["items"][0]["status"], "dismissed");
}

// It can still be on a page that was opened before.
#[tokio::test]
async fn a_facet_suggestion_nothing_backs_any_more_is_not_listed_and_can_be_answered() {
    let j = Journal::new();
    write(
        j.path(),
        "facets/review-candidates.jsonl",
        json!({"name_key":"garden","name":"Garden","status":"open","count":4,"first_surfaced":"20200101","last_backed":"20200101"}),
    );
    for (answer, listed) in [
        (None, vec![]),
        (Some("dismiss"), vec!["dismissed"]),
        (Some("restore"), vec![]),
        (Some("accept"), vec!["accepted"]),
    ] {
        if let Some(answer) = answer {
            let path = format!("/app/curation/api/facet/{answer}");
            let (status, response) = post(j.path(), &path, json!({"name_key":"garden"})).await;
            assert_eq!(status, 200, "{response}");
        }
        let (_, read) = call(j.path(), "/app/curation/api/facet/candidates").await;
        let statuses = read["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["status"].as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(statuses, listed, "{answer:?}");
        assert_eq!(read["total"], listed.len());
    }
}

#[tokio::test]
async fn facet_candidate_routes_require_name_key() {
    let j = Journal::new();
    let (_, response) = post(j.path(), "/app/curation/api/facet/accept", json!({})).await;
    assert_eq!(response["reason_code"], "missing_required_field");
}

#[tokio::test]
async fn refusal_sites_batch_1_validation_are_exact() {
    let journal = Journal::new();

    assert_oracle_refusal(
        "_required_body_str:213",
        post(journal.path(), "/app/entities/api/work/aka", json!({})).await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "add_entity:1320",
        post_without_body(journal.path(), "/app/entities/api/work").await,
        "missing_request_body",
        400,
    );
    assert_oracle_refusal(
        "add_entity:1327",
        post(
            journal.path(),
            "/app/entities/api/work",
            json!({"type":"Person"}),
        )
        .await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "add_entity:1334",
        post(
            journal.path(),
            "/app/entities/api/work",
            json!({"type":"!","name":"Alice"}),
        )
        .await,
        "invalid_entity_type",
        400,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:607",
        post_without_body(journal.path(), "/app/entities/api/work/attach").await,
        "missing_request_body",
        400,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:620",
        post(
            journal.path(),
            "/app/entities/api/work/attach",
            json!({"type":"!","name":"Alice"}),
        )
        .await,
        "invalid_entity_type",
        400,
    );
}

#[tokio::test]
async fn refusal_sites_batch_1_store_conditions_are_exact() {
    let alias_conflict = Journal::new();
    seed_entity(alias_conflict.path(), "a", "Alice");
    seed_entity(alias_conflict.path(), "b", "Bob");
    seed_facet_entity(alias_conflict.path(), "work", "a");
    seed_facet_entity(alias_conflict.path(), "work", "b");
    assert_oracle_refusal(
        "add_aka_for_call:818",
        post(
            alias_conflict.path(),
            "/app/entities/api/work/aka",
            json!({"entity_id":"a","aka":"Bob","exclude_name":"Alice"}),
        )
        .await,
        "entity_alias_conflict",
        409,
    );
    assert_oracle_refusal(
        "add_aka_for_call:823",
        post(
            alias_conflict.path(),
            "/app/entities/api/work/aka",
            json!({"entity_id":"missing","aka":"Al","exclude_name":"Missing"}),
        )
        .await,
        "entity_not_found",
        404,
    );

    let duplicate = Journal::new();
    seed_entity(duplicate.path(), "alice", "Alice");
    seed_facet_entity(duplicate.path(), "work", "alice");
    assert_oracle_refusal(
        "add_entity:1381",
        post(
            duplicate.path(),
            "/app/entities/api/work",
            json!({"type":"Person","name":"Alice"}),
        )
        .await,
        "entity_already_exists",
        409,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:633",
        post(
            duplicate.path(),
            "/app/entities/api/work/attach",
            json!({"type":"Person","name":"Alice"}),
        )
        .await,
        "entity_already_exists",
        409,
    );

    let blocked = Journal::new();
    write(
        blocked.path(),
        "entities/alice/entity.json",
        json!({"id":"alice","name":"Alice","type":"Person","blocked":true}),
    );
    seed_facet_entity(blocked.path(), "work", "alice");
    assert_oracle_refusal(
        "add_entity:1379",
        post(
            blocked.path(),
            "/app/entities/api/work",
            json!({"type":"Person","name":"Alice"}),
        )
        .await,
        "entity_blocked",
        400,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:635",
        post(
            blocked.path(),
            "/app/entities/api/work/attach",
            json!({"type":"Person","name":"Alice"}),
        )
        .await,
        "entity_blocked",
        400,
    );

    let missing = Journal::new();
    assert_oracle_refusal(
        "api_grid:1296",
        call(missing.path(), "/app/entities/api/work/entity/missing/grid").await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "block_journal_entity_route:2086",
        post(
            missing.path(),
            "/app/entities/api/journal/entity/missing/block",
            json!({}),
        )
        .await,
        "entity_operation_failed",
        400,
    );

    let principal = Journal::new();
    write(
        principal.path(),
        "entities/owner/entity.json",
        json!({"id":"owner","name":"Owner","type":"Person","is_principal":true}),
    );
    let (status, body) = delete(principal.path(), "/app/entities/api/journal/entity/owner").await;
    assert_eq!(status, 400, "delete_journal_entity_route: status");
    assert_eq!(
        body["reason"], "principal",
        "delete_journal_entity_route: reason"
    );
}

#[tokio::test]
async fn refusal_sites_batch_1_unexpected_store_failures_are_exact() {
    let facet_read = Journal::new();
    fs::create_dir_all(facet_read.path().join("facets/work/entities/a")).unwrap();
    fs::write(
        facet_read.path().join("facets/work/entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "api_grid:1307",
        call(facet_read.path(), "/app/entities/api/work/entity/a/grid").await,
        "entity_operation_failed",
        500,
    );

    let malformed_block = Journal::new();
    seed_entity(malformed_block.path(), "a", "Alice");
    fs::create_dir_all(malformed_block.path().join("facets/work/entities/a")).unwrap();
    fs::write(
        malformed_block
            .path()
            .join("facets/work/entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "block_journal_entity_route:2089",
        post(
            malformed_block.path(),
            "/app/entities/api/journal/entity/a/block",
            json!({}),
        )
        .await,
        "entity_record_damaged",
        409,
    );

    let bad_identity = Journal::new();
    fs::create_dir_all(bad_identity.path().join("entities/a")).unwrap();
    fs::write(
        bad_identity.path().join("entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    let (status, body) = delete(bad_identity.path(), "/app/entities/api/journal/entity/a").await;
    assert_eq!(status, 404, "delete_journal_entity_route: status");
    assert_eq!(
        body["reason"], "gone",
        "delete_journal_entity_route: reason"
    );
}

#[tokio::test]
async fn refusal_sites_batch_1_direct_write_error_classifiers_are_exact() {
    assert_oracle_refusal(
        "add_entity:1386",
        response_value(crate::router::create_entity_write_error_response(
            std::path::Path::new("/nonexistent-journal"),
            solstone_core_facets::FacetEntityWriteError::TrustLock(
                solstone_core_facets::FacetTrustLockError::Lock(synthetic_lock_timeout()),
            ),
        ))
        .await,
        "entity_busy",
        503,
    );
    assert_oracle_refusal(
        "add_entity:1388",
        response_value(crate::router::create_entity_write_error_response(
            std::path::Path::new("/nonexistent-journal"),
            solstone_core_facets::FacetEntityWriteError::Io(std::io::Error::other("disk failed")),
        ))
        .await,
        "entity_operation_failed",
        500,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:637",
        response_value(crate::router::attach_entity_write_error_response(
            std::path::Path::new("/nonexistent-journal"),
            solstone_core_facets::FacetEntityWriteError::EntityNotFound {
                entity_id: "missing".to_owned(),
            },
        ))
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "attach_entity_for_call:639",
        response_value(crate::router::attach_entity_write_error_response(
            std::path::Path::new("/nonexistent-journal"),
            solstone_core_facets::FacetEntityWriteError::TrustLock(
                solstone_core_facets::FacetTrustLockError::Lock(synthetic_lock_timeout()),
            ),
        ))
        .await,
        "entity_busy",
        503,
    );
}

#[tokio::test]
async fn refusal_sites_batch_2_read_routes_are_exact() {
    let journal = Journal::new();
    assert_oracle_refusal(
        "get_detected_entities:525",
        call(journal.path(), "/app/entities/api/work/detected").await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "get_entity:1245",
        call(journal.path(), "/app/entities/api/work/entity/missing").await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "get_entity_ambiguities:1100",
        call(journal.path(), "/app/entities/api/ambiguities?status=bogus").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "get_journal_entity:1859",
        call(journal.path(), "/app/entities/api/journal/entity/missing").await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "get_journal_entity_version_history:1050",
        call(
            journal.path(),
            "/app/entities/api/journal/entity/missing/history",
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "get_observations_for_call:1173",
        call(journal.path(), "/app/entities/api/work/observations").await,
        "missing_required_field",
        400,
    );

    let malformed_facet = Journal::new();
    fs::create_dir_all(malformed_facet.path().join("facets/work/entities/a")).unwrap();
    fs::write(
        malformed_facet
            .path()
            .join("facets/work/entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "get_entities:489",
        call(malformed_facet.path(), "/app/entities/api/work").await,
        "entity_operation_failed",
        500,
    );
    assert_oracle_refusal(
        "get_entity:1284",
        call(malformed_facet.path(), "/app/entities/api/work/entity/a").await,
        "entity_operation_failed",
        500,
    );

    let malformed_ambiguity = Journal::new();
    fs::create_dir_all(malformed_ambiguity.path().join("entities")).unwrap();
    fs::write(
        malformed_ambiguity
            .path()
            .join("entities/ambiguities.jsonl"),
        "{\"ambiguity_id\":\"bad\"}\n",
    )
    .unwrap();
    assert_oracle_refusal(
        "get_entity_ambiguities:1107",
        call(malformed_ambiguity.path(), "/app/entities/api/ambiguities").await,
        "entity_operation_failed",
        500,
    );

    let malformed_identity = Journal::new();
    fs::create_dir_all(malformed_identity.path().join("entities/a")).unwrap();
    fs::write(
        malformed_identity.path().join("entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "get_journal_entity:1892",
        call(
            malformed_identity.path(),
            "/app/entities/api/journal/entity/a",
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "get_journal_entity_version_history:1054",
        call(
            malformed_identity.path(),
            "/app/entities/api/journal/entity/a/history",
        )
        .await,
        "entity_not_found",
        404,
    );
}

#[tokio::test]
async fn refusal_sites_batch_2_detection_is_exact() {
    let journal = Journal::new();
    assert_oracle_refusal(
        "detect_entity_route:552",
        post(
            journal.path(),
            "/app/entities/api/work/detected",
            json!({"day":"20260101","type":"!","entity":"Alice","description":"seen"}),
        )
        .await,
        "invalid_entity_type",
        400,
    );

    let blocked = Journal::new();
    write(
        blocked.path(),
        "entities/alice/entity.json",
        json!({"id":"alice","name":"Alice","type":"Person","blocked":true}),
    );
    seed_facet_entity(blocked.path(), "work", "alice");
    assert_oracle_refusal(
        "detect_entity_route:571",
        post(
            blocked.path(),
            "/app/entities/api/work/detected",
            json!({"day":"20260101","type":"Person","entity":"Alice","description":"seen"}),
        )
        .await,
        "entity_blocked",
        400,
    );
}

#[tokio::test]
async fn refusal_sites_batch_3_mutation_conditions_are_exact() {
    let journal = Journal::new();
    assert_oracle_refusal(
        "detach_entity:1418",
        delete(journal.path(), "/app/entities/api/work/entity/missing").await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "move_entity_for_call:763",
        post(
            journal.path(),
            "/app/entities/api/move",
            json!({"entity":"Alice","from_facet":"from","to_facet":"to"}),
        )
        .await,
        "entity_operation_failed",
        500,
    );
    assert_oracle_refusal(
        "observe_entity_for_call:1195",
        post(
            journal.path(),
            "/app/entities/api/work/observe",
            json!({"name":"Alice","content":""}),
        )
        .await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "record_merge_candidate_for_call:863",
        post(
            journal.path(),
            "/app/entities/api/record-merge-candidate",
            json!({
                "facet":"work",
                "day":"20260101",
                "source":"Alice",
                "target":" alice ",
                "evidence":"evidence",
            }),
        )
        .await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "resolve_facet_entity:497",
        call(journal.path(), "/app/entities/api/work/resolve").await,
        "missing_required_field",
        400,
    );

    let detached_failure = Journal::new();
    fs::create_dir_all(detached_failure.path().join("facets/work/entities/a")).unwrap();
    fs::write(
        detached_failure
            .path()
            .join("facets/work/entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "detach_entity:1425",
        delete(detached_failure.path(), "/app/entities/api/work/entity/a").await,
        "entity_operation_failed",
        500,
    );

    let destination_conflict = Journal::new();
    write(
        destination_conflict.path(),
        "facets/to/facet.json",
        json!({"title":"to"}),
    );
    seed_entity(destination_conflict.path(), "a", "Alice");
    seed_facet_entity(destination_conflict.path(), "from", "a");
    seed_facet_entity(destination_conflict.path(), "to", "a");
    assert_oracle_refusal(
        "move_entity_for_call:768",
        post(
            destination_conflict.path(),
            "/app/entities/api/move",
            json!({"entity":"Alice","from_facet":"from","to_facet":"to"}),
        )
        .await,
        "entity_already_exists",
        409,
    );
}

#[tokio::test]
async fn refusal_sites_batch_3_resolution_and_merge_conditions_are_exact() {
    let unknown_ambiguity = Journal::new();
    assert_oracle_refusal(
        "resolve_entity_ambiguity:1131",
        post(
            unknown_ambiguity.path(),
            "/app/entities/api/ambiguities/missing/resolve",
            json!({"entity_id":"a"}),
        )
        .await,
        "entity_not_found",
        404,
    );

    let outside_scope = Journal::new();
    seed_entity(outside_scope.path(), "a", "Alice");
    seed_entity(outside_scope.path(), "b", "Bob");
    seed_facet_entity(outside_scope.path(), "work", "a");
    let ambiguity = seed_facet_ambiguity(outside_scope.path(), "Alice");
    assert_oracle_refusal(
        "resolve_entity_ambiguity:1154",
        post(
            outside_scope.path(),
            &format!(
                "/app/entities/api/ambiguities/{}/resolve",
                ambiguity["ambiguity_id"].as_str().unwrap()
            ),
            json!({"entity_id":"b"}),
        )
        .await,
        "invalid_request_value",
        400,
    );

    let duplicate_detect = Journal::new();
    let body = json!({
        "day":"20260101",
        "type":"Person",
        "entity":"Alice",
        "description":"seen",
    });
    assert_eq!(
        post(
            duplicate_detect.path(),
            "/app/entities/api/work/detected",
            body.clone(),
        )
        .await
        .0,
        200,
    );
    assert_oracle_refusal(
        "detect_entity_route:584",
        post(
            duplicate_detect.path(),
            "/app/entities/api/work/detected",
            body,
        )
        .await,
        "invalid_request_value",
        400,
    );

    let merge = solstone_core_entity::EntityMergeError::Refused("worker is busy".to_owned());
    assert_oracle_refusal(
        "merge_entities_for_call:985",
        response_value(crate::router::classify_merge_error(
            &merge,
            solstone_core_convey_http::window_catalog::ENGLISH,
        ))
        .await,
        "entity_busy",
        503,
    );
    for (site, detail) in [
        (
            "accept_merge_candidate_for_call:924",
            "journal.window.entities.response.detail.merge.candidate.accept.failed",
        ),
        (
            "dismiss_merge_candidate_for_call:958",
            "journal.window.entities.response.detail.merge.candidate.dismiss.failed",
        ),
        (
            "record_merge_candidate_for_call:882",
            "journal.window.entities.response.detail.merge.candidate.record.failed",
        ),
    ] {
        assert_oracle_refusal(
            site,
            response_value(crate::router::entity_review_candidate_error_response(
                solstone_core_entity::EntityReviewCandidateError::Lock(synthetic_lock_timeout()),
                detail,
            ))
            .await,
            "entity_busy",
            503,
        );
    }
}

#[tokio::test]
async fn refusal_sites_batch_4_restore_and_update_validation_are_exact() {
    let journal = Journal::new();
    assert_oracle_refusal(
        "restore_journal_entity_version_for_call:1069",
        post(
            journal.path(),
            "/app/entities/api/journal/entity/missing/restore",
            json!({"version_id":"v1"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_description:1507",
        put_without_body(
            journal.path(),
            "/app/entities/api/work/entity/missing/description",
        )
        .await,
        "missing_request_body",
        400,
    );
    assert_oracle_refusal(
        "update_description:1531",
        put(
            journal.path(),
            "/app/entities/api/work/entity/missing/description",
            json!({"description":"new"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_description_for_call:687",
        post(
            journal.path(),
            "/app/entities/api/work/update-description",
            json!({"entity_id":"missing","description":"new"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_detected_for_call:723",
        post(
            journal.path(),
            "/app/entities/api/work/update-detected",
            json!({"day":"20260101","entity":"missing","description":"new"}),
        )
        .await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "update_entity:1433",
        put_without_body(journal.path(), "/app/entities/api/work/update").await,
        "missing_request_body",
        400,
    );
    assert_oracle_refusal(
        "update_entity:1441",
        put(
            journal.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice"}),
        )
        .await,
        "missing_required_field",
        400,
    );
    assert_oracle_refusal(
        "update_entity:1482",
        put(
            journal.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice","new_name":"Alicia"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_journal_entity:1901",
        put_without_body(journal.path(), "/app/entities/api/journal/entity/missing").await,
        "missing_request_body",
        400,
    );
    assert_oracle_refusal(
        "update_journal_entity:1906",
        put(
            journal.path(),
            "/app/entities/api/journal/entity/missing",
            json!({"name":"Alice"}),
        )
        .await,
        "entity_not_found",
        404,
    );

    let existing = Journal::new();
    seed_entity(existing.path(), "a", "Alice");
    assert_oracle_refusal(
        "restore_journal_entity_version_for_call:1081",
        post(
            existing.path(),
            "/app/entities/api/journal/entity/a/restore",
            json!({"version_id":"missing"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_journal_entity:1924",
        put(
            existing.path(),
            "/app/entities/api/journal/entity/a",
            json!({"type":"!"}),
        )
        .await,
        "invalid_entity_type",
        400,
    );
}

#[tokio::test]
async fn refusal_sites_batch_4_update_identity_conflicts_are_exact() {
    let journal = Journal::new();
    seed_entity(journal.path(), "a", "Alice");
    seed_entity(journal.path(), "b", "Bob");
    seed_facet_entity(journal.path(), "work", "a");
    seed_facet_entity(journal.path(), "work", "b");
    assert_oracle_refusal(
        "update_entity:1484",
        put(
            journal.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice","new_name":"Bob"}),
        )
        .await,
        "entity_already_exists",
        409,
    );
    assert_oracle_refusal(
        "update_entity:1489",
        put(
            journal.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice","new_name":"Alice","aka_list":"Bob"}),
        )
        .await,
        "entity_alias_conflict",
        409,
    );
    assert_oracle_refusal(
        "unblock_journal_entity_route:2110",
        post(
            journal.path(),
            "/app/entities/api/journal/entity/a/unblock",
            json!({}),
        )
        .await,
        "entity_operation_failed",
        400,
    );
}

#[tokio::test]
async fn refusal_sites_batch_6_forced_write_outcomes_cover_busy_and_success() {
    use crate::router::{ForcedWriteOutcome, force_write_outcome};

    fn attached(root: &Path) {
        seed_entity(root, "a", "Alice");
        seed_facet_entity(root, "work", "a");
    }
    fn detected(root: &Path) {
        fs::create_dir_all(root.join("facets/work/entities")).unwrap();
        fs::write(
            root.join("facets/work/entities/20260101.jsonl"),
            "{\"name\":\"Alice\",\"type\":\"Person\"}\n",
        )
        .unwrap();
    }

    fn prepare(root: &Path, kind: &str) -> String {
        match kind {
            "hide_detected" => {
                detected(root);
                write(root, "facets/work/facet.json", json!({"title": "Work"}));
                String::new()
            }
            "update_detected" => {
                detected(root);
                String::new()
            }
            "resolve_ambiguity" => {
                attached(root);
                seed_facet_ambiguity(root, "Alice")["ambiguity_id"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            }
            "restore_version" => solstone_core_entity::save_entity_identity(
                root,
                "a",
                &json!({"id":"a","name":"Alice","type":"Person"}),
                None,
            )
            .unwrap()
            .event
            .unwrap()["version_id"]
                .as_str()
                .unwrap()
                .to_owned(),
            _ => {
                attached(root);
                String::new()
            }
        }
    }

    fn snapshot(root: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
        fn visit(
            root: &Path,
            path: &Path,
            files: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>,
        ) {
            for entry in fs::read_dir(path).unwrap() {
                let entry = entry.unwrap();
                let path = entry.path();
                if path.is_dir() {
                    visit(root, &path, files);
                } else {
                    let relative = path.strip_prefix(root).unwrap();
                    if !relative.starts_with("health/locks") {
                        files.insert(relative.to_path_buf(), fs::read(path).unwrap());
                    }
                }
            }
        }

        let mut files = std::collections::BTreeMap::new();
        visit(root, root, &mut files);
        files
    }

    async fn drive(root: &Path, kind: &str, prepared: &str) -> (u16, Value) {
        match kind {
            "hide_detected" => {
                post(
                    root,
                    "/app/entities/api/work/detected/hide",
                    json!({"name":"Alice"}),
                )
                .await
            }
            "detach_entity" => delete(root, "/app/entities/api/work/entity/a").await,
            "detect_entity_route" => {
                post(
                    root,
                    "/app/entities/api/work/detected",
                    json!({"day":"20260101","type":"Person","entity":"Alice","description":"seen"}),
                )
                .await
            }
            "observe_entity" => {
                post(
                    root,
                    "/app/entities/api/work/observe",
                    json!({"name":"Alice","content":"seen"}),
                )
                .await
            }
            "resolve_ambiguity" => {
                post(
                    root,
                    &format!("/app/entities/api/ambiguities/{prepared}/resolve"),
                    json!({"entity_id":"a"}),
                )
                .await
            }
            "restore_version" => {
                post(
                    root,
                    "/app/entities/api/journal/entity/a/restore",
                    json!({"version_id":prepared}),
                )
                .await
            }
            "update_description_path" => {
                put(
                    root,
                    "/app/entities/api/work/entity/a/description",
                    json!({"description":"new"}),
                )
                .await
            }
            "update_description_call" => {
                post(
                    root,
                    "/app/entities/api/work/update-description",
                    json!({"entity_id":"a","description":"new"}),
                )
                .await
            }
            "update_detected" => {
                post(
                    root,
                    "/app/entities/api/work/update-detected",
                    json!({"day":"20260101","entity":"Alice","description":"new"}),
                )
                .await
            }
            "update_entity" => {
                put(
                    root,
                    "/app/entities/api/work/update",
                    json!({"old_name":"Alice","new_name":"Alicia"}),
                )
                .await
            }
            other => panic!("unknown route kind {other}"),
        }
    }

    for kind in [
        "hide_detected",
        "detach_entity",
        "detect_entity_route",
        "observe_entity",
        "resolve_ambiguity",
        "restore_version",
        "update_description_path",
        "update_description_call",
        "update_detected",
        "update_entity",
    ] {
        let journal = Journal::new();
        let prepared = prepare(journal.path(), kind);
        let before = snapshot(journal.path());
        let _guard = force_write_outcome(ForcedWriteOutcome::Contended);
        let (status, body) = drive(journal.path(), kind, &prepared).await;
        assert_eq!(status, 503, "{kind} contended status");
        assert_eq!(body["reason_code"], "entity_busy", "{kind} contended code");
        drop(_guard);
        assert_eq!(
            snapshot(journal.path()),
            before,
            "{kind} contended mutation"
        );

        let journal = Journal::new();
        let prepared = prepare(journal.path(), kind);
        let _guard = force_write_outcome(ForcedWriteOutcome::Acquired);
        let (status, body) = drive(journal.path(), kind, &prepared).await;
        assert_eq!(status, 200, "{kind} acquired status: {body}");
        match kind {
            "hide_detected" => {
                assert_eq!(body["changed"], true);
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/hidden-names.json"))
                        .unwrap()
                        .contains("Alice")
                );
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/entities/20260101.jsonl"))
                        .unwrap()
                        .contains("Alice")
                );
            }
            "detach_entity" => {
                assert_eq!(body, json!({"success":true}));
                let relationship: Value = serde_json::from_slice(
                    &fs::read(journal.path().join("facets/work/entities/a/entity.json")).unwrap(),
                )
                .unwrap();
                assert_eq!(relationship["detached"], true);
            }
            "detect_entity_route" => {
                assert_eq!(body, json!({"success":true,"name":"Alice"}));
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/entities/20260101.jsonl"))
                        .unwrap()
                        .contains("seen")
                );
            }
            "observe_entity" => {
                assert_eq!(body["result"]["count"], 1);
                assert_eq!(body["result"]["observations"][0]["content"], "seen");
                assert!(
                    journal
                        .path()
                        .join("facets/work/entities/a/observations.jsonl")
                        .is_file()
                );
            }
            "resolve_ambiguity" => {
                assert_eq!(body["ambiguity"]["status"], "resolved");
                assert_eq!(body["ambiguity"]["resolved_entity_id"], "a");
                assert_eq!(body["entity"]["id"], "a");
            }
            "restore_version" => {
                assert_eq!(body["restored"], true);
                assert_eq!(body["entity"]["name"], "Alice");
                assert!(body["event"].is_object());
            }
            "update_description_path" => {
                assert_eq!(body, json!({"success":true}));
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/entities/a/entity.json"))
                        .unwrap()
                        .contains("new")
                );
            }
            "update_description_call" => {
                assert_eq!(body["entity"]["description"], "new");
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/entities/a/entity.json"))
                        .unwrap()
                        .contains("new")
                );
            }
            "update_detected" => {
                assert_eq!(body["entity"]["description"], "new");
                assert!(
                    fs::read_to_string(journal.path().join("facets/work/entities/20260101.jsonl"))
                        .unwrap()
                        .contains("new")
                );
            }
            "update_entity" => {
                assert_eq!(body["entity"]["name"], "Alicia");
                assert_eq!(
                    solstone_core_entity::read_entity_identity(journal.path(), "a")
                        .unwrap()
                        .unwrap()
                        .value()["name"],
                    "Alicia"
                );
            }
            _ => unreachable!(),
        }
    }
}

#[tokio::test]
async fn refusal_sites_batch_7_real_catch_all_conditions_are_exact() {
    let malformed_identity = Journal::new();
    fs::create_dir_all(malformed_identity.path().join("entities/a")).unwrap();
    fs::write(
        malformed_identity.path().join("entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "restore_journal_entity_version_for_call:1084",
        post(
            malformed_identity.path(),
            "/app/entities/api/journal/entity/a/restore",
            json!({"version_id":"v1"}),
        )
        .await,
        "entity_not_found",
        404,
    );
    assert_oracle_refusal(
        "update_journal_entity:1970",
        put(
            malformed_identity.path(),
            "/app/entities/api/journal/entity/a",
            json!({"name":"Alicia"}),
        )
        .await,
        "entity_not_found",
        404,
    );

    let malformed_link = Journal::new();
    seed_entity(malformed_link.path(), "a", "Alice");
    fs::create_dir_all(malformed_link.path().join("facets/work/entities/a")).unwrap();
    fs::write(
        malformed_link
            .path()
            .join("facets/work/entities/a/entity.json"),
        "not json",
    )
    .unwrap();
    assert_oracle_refusal(
        "update_description:1538",
        put(
            malformed_link.path(),
            "/app/entities/api/work/entity/a/description",
            json!({"description":"new"}),
        )
        .await,
        "entity_operation_failed",
        500,
    );
    assert_oracle_refusal(
        "update_entity:1496",
        put(
            malformed_link.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice","new_name":"Alicia"}),
        )
        .await,
        "entity_operation_failed",
        500,
    );

    // Malformed identities are normalized to EntityNotFound by the lifecycle
    // reader, which deliberately takes this route's documented 400 override.
}

#[tokio::test]
async fn refusal_sites_batch_8_restore_guard_and_unblock_mutation_failure_are_exact() {
    let restore = Journal::new();
    let version = solstone_core_entity::save_entity_identity(
        restore.path(),
        "a",
        &json!({"id":"a","name":"Alice","type":"Person"}),
        None,
    )
    .unwrap()
    .event
    .unwrap()["version_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let event_path = fs::read_dir(restore.path().join("entities/a/history/events"))
        .unwrap()
        .map(Result::unwrap)
        .map(|entry| entry.path())
        .find(|path| fs::read_to_string(path).unwrap().contains(&version))
        .unwrap();
    let mut event: Value = serde_json::from_slice(&fs::read(&event_path).unwrap()).unwrap();
    event["kind"] = json!("merge");
    fs::write(event_path, serde_json::to_vec(&event).unwrap()).unwrap();
    assert_oracle_refusal(
        "restore_journal_entity_version_for_call:1083",
        post(
            restore.path(),
            "/app/entities/api/journal/entity/a/restore",
            json!({"version_id":version}),
        )
        .await,
        "invalid_request_value",
        400,
    );

    let unblock = Journal::new();
    solstone_core_entity::save_entity_identity(
        unblock.path(),
        "a",
        &json!({"id":"a","name":"Alice","type":"Person","blocked":true}),
        None,
    )
    .unwrap();
    write(
        unblock.path(),
        "entities/a/history/prepared/bad/event.json",
        Value::Null,
    );
    assert_oracle_refusal(
        "unblock_journal_entity_route:2113",
        post(
            unblock.path(),
            "/app/entities/api/journal/entity/a/unblock",
            json!({}),
        )
        .await,
        "entity_operation_failed",
        500,
    );
}

fn write_detected_day(root: &Path, day: &str, contents: &str) {
    let path = root
        .join("facets/work/entities")
        .join(format!("{day}.jsonl"));
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
}

#[tokio::test]
async fn every_success_envelope_branch_sets_success_true() {
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        let (status, body) = delete(j.path(), "/app/entities/api/journal/entity/a").await;
        assert_eq!(status, 200, "delete: status");
        assert_success_envelope("delete", &body, &json!({}));
        assert!(body["trash"]["id"].as_str().is_some(), "delete: trash id");
    }
    {
        let j = Journal::new();
        write(
            j.path(),
            "entities/a/entity.json",
            json!({"id":"a","name":"Alice","type":"Person","updated_at":123}),
        );
        let (status, body) = put(
            j.path(),
            "/app/entities/api/journal/entity/a",
            json!({"name":"Alice"}),
        )
        .await;
        assert_eq!(status, 200, "journal-update-noop: status");
        assert_success_envelope(
            "journal-update-noop",
            &body,
            &json!({"message":"No changes made"}),
        );
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        let (status, body) = put(
            j.path(),
            "/app/entities/api/journal/entity/a",
            json!({"name":"Alicia"}),
        )
        .await;
        assert_eq!(status, 200, "journal-update: status");
        assert_success_envelope("journal-update", &body, &json!({}));
        assert_eq!(body["entity"]["name"], "Alicia", "journal-update: entity");
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        delete(j.path(), "/app/entities/api/work/entity/a").await;
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/attach",
            json!({"type":"Person","name":"Alice"}),
        )
        .await;
        assert_eq!(status, 200, "attach-reactivated: status");
        assert_success_envelope("attach-reactivated", &body, &json!({}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = delete(j.path(), "/app/entities/api/work/entity/a").await;
        assert_eq!(status, 200, "detach: status");
        assert_success_envelope("detach", &body, &json!({}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = put(
            j.path(),
            "/app/entities/api/work/entity/a/description",
            json!({"description":"new"}),
        )
        .await;
        assert_eq!(status, 200, "path-description: status");
        assert_success_envelope("path-description", &body, &json!({}));
    }
    {
        let j = Journal::new();
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/detected",
            json!({"day":"20260101","type":"Person","entity":"Alice","description":"seen"}),
        )
        .await;
        assert_eq!(status, 200, "detect: status");
        assert_success_envelope("detect", &body, &json!({"name":"Alice"}));
    }
    {
        let j = Journal::new();
        let (status, body) = post(
            j.path(),
            "/app/entities/api/record-merge-candidate",
            json!({
                "facet":"work",
                "day":"20260101",
                "source":"Alice",
                "target":"Alicia",
                "evidence":"evidence",
            }),
        )
        .await;
        assert_eq!(status, 200, "record-merge-candidate: status");
        assert_success_envelope("record-merge-candidate", &body, &json!({"created":true}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        delete(j.path(), "/app/entities/api/work/entity/a").await;
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work",
            json!({"type":"Person","name":"Alice"}),
        )
        .await;
        assert_eq!(status, 200, "create-reattach: status");
        assert_success_envelope("create-reattach", &body, &json!({"reattached":true}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/update-description",
            json!({"entity_id":"a","description":"new"}),
        )
        .await;
        assert_eq!(status, 200, "update-description: status");
        assert_success_envelope("update-description", &body, &json!({}));
        assert_eq!(
            body["entity"]["description"], "new",
            "update-description: entity"
        );
    }
    {
        let j = Journal::new();
        write_detected_day(
            j.path(),
            "20260101",
            "{\"id\":\"alice\",\"type\":\"Person\",\"name\":\"Alice\",\"description\":\"old\"}\n",
        );
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/update-detected",
            json!({"day":"20260101","entity":"Alice","description":"new"}),
        )
        .await;
        assert_eq!(status, 200, "update-detected: status");
        assert_success_envelope("update-detected", &body, &json!({}));
        assert_eq!(
            body["entity"]["description"], "new",
            "update-detected: entity"
        );
    }
    {
        let j = Journal::new();
        write(j.path(), "facets/to/facet.json", json!({"title":"to"}));
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "from", "a");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/move",
            json!({"entity":"Alice","from_facet":"from","to_facet":"to"}),
        )
        .await;
        assert_eq!(status, 200, "move: status");
        assert_success_envelope(
            "move",
            &body,
            &json!({
                "entity":"Alice",
                "moved_from":"from",
                "moved_to":"to",
                "merged":false
            }),
        );
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "alice", "Alice");
        seed_facet_entity(j.path(), "work", "alice");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/observe",
            json!({"name":"Alice","content":"seen"}),
        )
        .await;
        assert_eq!(status, 200, "observe: status");
        assert_success_envelope("observe", &body, &json!({}));
        assert_eq!(body["result"]["count"], 1, "observe: count");
    }
    {
        let j = Journal::new();
        seed_work_facet(j.path());
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/detected/hide",
            json!({"name":"Alice"}),
        )
        .await;
        assert_eq!(status, 200, "hide-detected: status");
        assert_success_envelope("hide-detected", &body, &json!({"changed":true}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/aka",
            json!({"entity_id":"a","aka":"Al","exclude_name":"Alice"}),
        )
        .await;
        assert_eq!(status, 200, "aka: status");
        assert_success_envelope("aka", &body, &json!({"aka":["Al"]}));
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = put(
            j.path(),
            "/app/entities/api/work/update",
            json!({"old_name":"Alice","new_name":"Alicia"}),
        )
        .await;
        assert_eq!(status, 200, "update-entity: status");
        assert_success_envelope("update-entity", &body, &json!({}));
        assert_eq!(body["entity"]["name"], "Alicia", "update-entity: entity");
    }
}

#[tokio::test]
async fn attach_fresh_and_create_fresh_omit_success() {
    let j = Journal::new();
    let (attach_status, attached) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Alice"}),
    )
    .await;
    assert_eq!(attach_status, 200, "attach-fresh: status");
    assert_no_success_envelope("attach-fresh", &attached);
    assert_eq!(attached["name"], "Alice", "attach-fresh: name");

    let j = Journal::new();
    let (create_status, created) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"type":"Person","name":"Bob"}),
    )
    .await;
    assert_eq!(create_status, 201, "create-fresh: status");
    assert_no_success_envelope("create-fresh", &created);
    assert_eq!(created["name"], "Bob", "create-fresh: name");
}

#[tokio::test]
async fn collection_routes_remain_items_and_total() {
    let j = Journal::new();
    seed_entity(j.path(), "alice", "Alice");
    seed_facet_entity(j.path(), "work", "alice");
    write_detected_day(
        j.path(),
        "20260101",
        "{\"type\":\"Person\",\"name\":\"Bob\"}\n",
    );
    for (route, uri) in [
        ("detected", "/app/entities/api/work/detected?day=20260101"),
        ("merge-candidates", "/app/entities/api/merge-candidates"),
        ("curation-candidates", "/app/curation/api/facet/candidates"),
        ("ambiguities", "/app/entities/api/ambiguities"),
        (
            "observations",
            "/app/entities/api/work/observations?name=Alice",
        ),
    ] {
        let (status, body) = call(j.path(), uri).await;
        assert_eq!(status, 200, "{route}: status");
        assert_no_success_envelope(route, &body);
        assert!(body["items"].is_array(), "{route}: items");
        assert!(body["total"].is_number(), "{route}: total");
        let keys: BTreeSet<_> = body.as_object().unwrap().keys().cloned().collect();
        let expected_keys = if route == "observations" {
            BTreeSet::from([
                "has_more".to_owned(),
                "items".to_owned(),
                "limit".to_owned(),
                "offset".to_owned(),
                "total".to_owned(),
            ])
        } else {
            BTreeSet::from(["items".to_owned(), "total".to_owned()])
        };
        assert_eq!(keys, expected_keys, "{route}: keys");
    }
}

#[tokio::test]
async fn resource_mutation_routes_omit_success() {
    {
        let j = Journal::new();
        seed_entity(j.path(), "source", "Source");
        seed_entity(j.path(), "target", "Target");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/merge",
            json!({"source_slug":"source","target_slug":"target","commit":true}),
        )
        .await;
        assert_eq!(status, 200, "merge: status");
        assert_no_success_envelope("merge", &body);
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "source", "Source");
        seed_entity(j.path(), "target", "Target");
        seed_open_merge_candidate(j.path()).await;
        let (status, body) = post(
            j.path(),
            "/app/entities/api/accept-merge-candidate",
            merge_candidate_request(true),
        )
        .await;
        assert_eq!(status, 200, "accept-merge-candidate: status");
        assert_no_success_envelope("accept-merge-candidate", &body);
    }
    {
        let j = Journal::new();
        seed_open_merge_candidate(j.path()).await;
        let (status, body) = post(
            j.path(),
            "/app/entities/api/dismiss-merge-candidate",
            json!({"facet":"work","source_slug":"source","target_slug":"target"}),
        )
        .await;
        assert_eq!(status, 200, "dismiss-merge-candidate: status");
        assert_no_success_envelope("dismiss-merge-candidate", &body);
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let (status, body) = post(
            j.path(),
            "/app/entities/api/journal/entity/a/block",
            json!({}),
        )
        .await;
        assert_eq!(status, 200, "block: status");
        assert_no_success_envelope("block", &body);
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        post(
            j.path(),
            "/app/entities/api/journal/entity/a/block",
            json!({}),
        )
        .await;
        let (status, body) = post(
            j.path(),
            "/app/entities/api/journal/entity/a/unblock",
            json!({}),
        )
        .await;
        assert_eq!(status, 200, "unblock: status");
        assert_no_success_envelope("unblock", &body);
    }
    {
        let j = Journal::new();
        let before = json!({"id":"a","name":"Before","type":"Person"});
        let version = solstone_core_entity::save_entity_identity(j.path(), "a", &before, None)
            .unwrap()
            .event
            .unwrap()["version_id"]
            .as_str()
            .unwrap()
            .to_owned();
        solstone_core_entity::save_entity_identity(
            j.path(),
            "a",
            &json!({"id":"a","name":"After","type":"Person"}),
            None,
        )
        .unwrap();
        let (status, body) = post(
            j.path(),
            "/app/entities/api/journal/entity/a/restore",
            json!({"version_id":version}),
        )
        .await;
        assert_eq!(status, 200, "restore: status");
        assert_no_success_envelope("restore", &body);
    }
    {
        let j = Journal::new();
        seed_entity(j.path(), "a", "Alice");
        seed_facet_entity(j.path(), "work", "a");
        let row = seed_facet_ambiguity(j.path(), "Alic");
        let ambiguity_id = row["ambiguity_id"].as_str().unwrap();
        let (status, body) = post(
            j.path(),
            &format!("/app/entities/api/ambiguities/{ambiguity_id}/resolve"),
            json!({"entity_id":"a"}),
        )
        .await;
        assert_eq!(status, 200, "ambiguity-resolve: status");
        assert_no_success_envelope("ambiguity-resolve", &body);
    }
    {
        let j = Journal::new();
        seed_facet_candidate(j.path(), "project-alpha", "Project Alpha", "open");
        let (status, body) = post(
            j.path(),
            "/app/curation/api/facet/accept",
            json!({"name_key":"project-alpha"}),
        )
        .await;
        assert_eq!(status, 200, "curation-accept: status");
        assert_no_success_envelope("curation-accept", &body);
    }
    {
        let j = Journal::new();
        seed_facet_candidate(j.path(), "project-beta", "Project Beta", "open");
        let (status, body) = post(
            j.path(),
            "/app/curation/api/facet/dismiss",
            json!({"name_key":"project-beta"}),
        )
        .await;
        assert_eq!(status, 200, "curation-dismiss: status");
        assert_no_success_envelope("curation-dismiss", &body);
    }
}

#[tokio::test]
async fn observations_pagination_over_200_rows() {
    let j = Journal::new();
    seed_entity(j.path(), "bob", "Bob");
    seed_facet_entity(j.path(), "work", "bob");

    let path = j.path().join("facets/work/entities/bob/observations.jsonl");
    fs::create_dir_all(path.parent().unwrap()).unwrap();

    // >200 live rows, at least 3 pages of 50.
    // Interleave legacy rows (no id) and explicit-id rows so ascending id != file order.
    let mut content = String::new();
    for i in 1..=210 {
        if i % 3 == 0 {
            content.push_str(&format!(
                "{{\"id\":{},\"content\":\"observation {i}\",\"observed_at\":{i}}}\n",
                i * 10
            ));
        } else if i % 3 == 1 {
            content.push_str(&format!(
                "{{\"content\":\"observation {i}\",\"observed_at\":{i}}}\n"
            ));
        } else {
            content.push_str(&format!(
                "{{\"id\":{},\"content\":\"observation {i}\",\"observed_at\":{i}}}\n",
                i
            ));
        }
    }
    fs::write(path, content).unwrap();

    // Default: 50 newest
    let (status, body) = call(j.path(), "/app/entities/api/work/observations?name=Bob").await;
    assert_eq!(status, 200);
    assert_eq!(body["total"], 210);
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 50);
    assert_eq!(items[0]["content"], "observation 210");
    assert_eq!(items[49]["content"], "observation 161");

    // Walk all pages by id cursor from the start: ascending id, skip-free,
    // duplicate-free, regardless of the file's mixed legacy/explicit ids.
    let mut all_walked_contents = Vec::new();
    let mut all_walked_ids: Vec<u64> = Vec::new();
    let mut after_id: u64 = 0;
    let mut pages_count = 0;

    loop {
        let uri =
            format!("/app/entities/api/work/observations?name=Bob&limit=50&after_id={after_id}");
        let (status, body) = call(j.path(), &uri).await;
        assert_eq!(status, 200);
        assert_eq!(body["total"], 210);

        let items = body["items"].as_array().unwrap();
        if items.is_empty() {
            break;
        }
        pages_count += 1;

        for item in items {
            all_walked_contents.push(item["content"].as_str().unwrap().to_string());
            all_walked_ids.push(item["id"].as_u64().unwrap());
        }

        let has_more = body["has_more"].as_bool().unwrap();
        let last_id = items.last().unwrap()["id"].as_u64().unwrap();
        assert!(last_id > after_id, "cursor must advance");
        after_id = last_id;
        if !has_more {
            break;
        }
    }

    // 210 items at 50 per page is 5 pages
    assert_eq!(pages_count, 5);
    assert_eq!(all_walked_contents.len(), 210);

    // Ascending by id across the whole walk, no repeats, every row exactly once
    let mut sorted_ids = all_walked_ids.clone();
    sorted_ids.sort_unstable();
    sorted_ids.dedup();
    assert_eq!(
        all_walked_ids, sorted_ids,
        "cursor pages are ascending by id and skip-free"
    );
    assert_eq!(sorted_ids.len(), 210);
    let mut walked_set: Vec<String> = all_walked_contents.clone();
    walked_set.sort();
    let mut expected_set: Vec<String> = (1..=210).map(|i| format!("observation {i}")).collect();
    expected_set.sort();
    assert_eq!(walked_set, expected_set);

    // Limit > 200 refused
    let (status, body) = call(
        j.path(),
        "/app/entities/api/work/observations?name=Bob&limit=201",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(body["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn group_choice_rejects_non_string_members_without_answering_valid_members() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    seed_facet_entity(j.path(), "work", "a");
    let row = seed_facet_ambiguity(j.path(), "Alic");
    let revision = solstone_core_entity::ambiguity_group_revision(
        &["a".to_owned()],
        &[row.as_object().unwrap()],
    );
    let path = j.path().join("entities/ambiguities.jsonl");
    let before = fs::read(&path).unwrap();
    let (status, _) = post(
        j.path(),
        "/app/entities/api/ambiguities/group-resolve",
        json!({
            "entity_id":"a", "member_ids":[row["ambiguity_id"], 1], "revision":revision,
        }),
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[tokio::test]
async fn attaching_a_merged_name_is_refused_naming_the_entity_it_joined() {
    let j = Journal::new();
    seed_entity(j.path(), "source", "Source");
    seed_entity(j.path(), "target", "Target");
    let (status, _) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"source","target_slug":"target","commit":true,"keep_source_as_aka":false}),
    )
    .await;
    assert_eq!(status, 200);
    let (status, response) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Source"}),
    )
    .await;
    assert_eq!(status, 409);
    assert_eq!(response["reason_code"], "entity_merged");
    assert!(
        response["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("'target'"),
        "{response}"
    );
    assert!(!j.path().join("entities/source").exists());
}

/// Delete an entity as the owner does.
async fn owner_delete(root: &Path, entity_id: &str) {
    let (status, response) = delete(
        root,
        &format!("/app/entities/api/journal/entity/{entity_id}"),
    )
    .await;
    assert_eq!(status, 200, "{response}");
}

fn retired_record(root: &Path) -> Value {
    serde_json::from_slice(&fs::read(root.join("entities/retired.json")).unwrap()).unwrap()
}

#[tokio::test]
async fn a_deleted_name_the_owner_adds_again_is_a_new_entity_with_a_suffixed_id() {
    let j = Journal::new();
    let (status, _) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Alice","description":"friend"}),
    )
    .await;
    assert!(status == 200 || status == 201);
    owner_delete(j.path(), "alice").await;
    assert_eq!(retired_record(j.path())["ids"]["alice"]["state"], "deleted");
    assert!(!j.path().join("entities/alice").exists());

    let (status, again) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Alice","description":"a new friend"}),
    )
    .await;
    assert!(status == 200 || status == 201, "{again}");
    assert!(!j.path().join("entities/alice").exists());
    let identity: Value =
        serde_json::from_slice(&fs::read(j.path().join("entities/alice_2/entity.json")).unwrap())
            .unwrap();
    assert_eq!(identity["name"], "Alice");
    let link: Value = serde_json::from_slice(
        &fs::read(j.path().join("facets/work/entities/alice_2/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(link["entity_id"], "alice_2");
    // The tombstone stays.
    assert_eq!(retired_record(j.path())["ids"]["alice"]["state"], "deleted");
}

#[tokio::test]
async fn a_name_merged_into_an_entity_since_deleted_is_added_under_a_suffixed_id() {
    let j = Journal::new();
    for name in ["Aa", "Xx"] {
        post(
            j.path(),
            "/app/entities/api/work/attach",
            json!({"type":"Person","name":name,"description":""}),
        )
        .await;
    }
    let (status, merged) = post(
        j.path(),
        "/app/entities/api/merge",
        json!({"source_slug":"aa","target_slug":"xx","commit":true}),
    )
    .await;
    assert_eq!(status, 200, "{merged}");
    owner_delete(j.path(), "xx").await;
    let (status, again) = post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Aa","description":""}),
    )
    .await;
    assert!(status == 200 || status == 201, "{again}");
    assert!(j.path().join("entities/aa_2/entity.json").is_file());
}

#[tokio::test]
async fn a_damaged_entity_record_refuses_a_delete_and_nothing_moves() {
    let j = Journal::new();
    seed_entity(j.path(), "target", "Target");
    write_raw(j.path(), "entities/retired.json", b"{not json");
    let (status, body) = delete(j.path(), "/app/entities/api/journal/entity/target").await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["reason"], "record_damaged");
    assert!(j.path().join("entities/target/entity.json").is_file());
    assert_eq!(
        fs::read(j.path().join("entities/retired.json")).unwrap(),
        b"{not json"
    );
}

#[tokio::test]
async fn notes_about_a_deleted_name_are_refused_and_create_nothing() {
    let j = Journal::new();
    post(
        j.path(),
        "/app/entities/api/work/attach",
        json!({"type":"Person","name":"Bob","description":""}),
    )
    .await;
    owner_delete(j.path(), "bob").await;
    let (status, body) = post(
        j.path(),
        "/app/entities/api/work/observe",
        json!({"name":"Bob","content":"a note about bob"}),
    )
    .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["reason_code"], "entity_not_found");
    assert!(!j.path().join("facets/work/entities/bob").exists());
}

#[tokio::test]
async fn a_merge_that_can_not_be_finished_refuses_a_delete_as_busy() {
    let j = Journal::new();
    seed_entity(j.path(), "target", "Target");
    // A recovery record the journal can't settle.
    write_raw(
        j.path(),
        "health/entity-merge-recovery/state.json",
        b"{not json",
    );
    let (status, body) = delete(j.path(), "/app/entities/api/journal/entity/target").await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["reason"], "busy");
    assert!(j.path().join("entities/target/entity.json").is_file());
}

#[test]
fn entity_search_work_at_uses_owner_zone_today() {
    let now: jiff::Timestamp = "2026-09-30T12:00:00Z".parse().unwrap();
    let host_tz = solstone_core_journal_config::host_zone();
    let host_date = now.to_zoned_datetime(host_tz.clone()).date();
    let kiritimati = solstone_core_time::zone("Pacific/Kiritimati").unwrap();
    let gmt_minus_12 = solstone_core_time::zone("Etc/GMT+12").unwrap();
    let chosen_tz = if now.to_zoned_datetime(kiritimati.clone()).date() != host_date {
        kiritimati
    } else {
        gmt_minus_12
    };

    for tz in [chosen_tz, host_tz] {
        let j = Journal::new();
        write(
            j.path(),
            "config/journal.json",
            json!({ "identity": { "timezone": tz.iana_name().unwrap() } }),
        );
        write(
            j.path(),
            "entities/today_owner/entity.json",
            json!({
                "id": "today_owner",
                "name": "Today Owner",
                "type": "Person",
                "updated_at": solstone_core_time::utc_rfc3339(now),
            }),
        );
        write(
            j.path(),
            "entities/other_day/entity.json",
            json!({
                "id": "other_day",
                "name": "Other Day",
                "type": "Person",
                "updated_at": solstone_core_time::utc_rfc3339(now - jiff::SignedDuration::from_hours(24)),
            }),
        );

        scan_search_journal(j.path());

        let params = crate::router::EntitySearchParams {
            query: Some("today".to_owned()),
            limit: 10,
            ..Default::default()
        };
        let result =
            crate::router::entity_search_work_at(j.path(), &params, now).expect("search result");
        let ids = search_item_ids(&result);
        assert_eq!(ids, vec!["today_owner"]);
    }
}

#[tokio::test]
async fn connections_network_and_history_show_registry_name_for_scheduled_edges_without_names() {
    let journal = Journal::new();
    save_person(journal.path(), "owner", "Owner");
    save_person(journal.path(), "nurse_angela", "Nurse Angela");
    seed_edge_rows(
        journal.path(),
        &[(
            "owner",
            "nurse_angela",
            "scheduled-with",
            Some("20260501"),
            "p1",
        )],
    );

    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=owner").await;
    assert_eq!(status, 200);
    assert_eq!(body["neighbors"][0]["entity_id"], "nurse_angela");
    assert_eq!(body["neighbors"][0]["name"], "Nurse Angela");

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=owner&peer=nurse_angela",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["peer_id"], "nurse_angela");
    assert_eq!(body["peer_name"], "Nurse Angela");
}

#[tokio::test]
async fn connections_network_and_history_resolve_registry_name_when_written_id_differs_from_folder()
{
    let journal = Journal::new();
    save_person(journal.path(), "owner", "Owner");
    save_person(journal.path(), "nurse_angela", "Nurse Angela");
    rewrite_written_id(journal.path(), "nurse_angela", "nurse-angela");
    seed_edge_rows(
        journal.path(),
        &[(
            "owner",
            "nurse_angela",
            "scheduled-with",
            Some("20260501"),
            "p1",
        )],
    );

    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=owner").await;
    assert_eq!(status, 200);
    assert_eq!(body["neighbors"][0]["entity_id"], "nurse_angela");
    assert_eq!(body["neighbors"][0]["name"], "Nurse Angela");

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=owner&peer=nurse_angela",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["peer_id"], "nurse_angela");
    assert_eq!(body["peer_name"], "Nurse Angela");
}

#[tokio::test]
async fn connections_network_and_history_return_null_when_registry_name_is_empty() {
    let journal = Journal::new();
    save_person(journal.path(), "owner", "Owner");
    save_person(journal.path(), "nurse_angela", "");
    seed_edge_rows(
        journal.path(),
        &[(
            "owner",
            "nurse_angela",
            "scheduled-with",
            Some("20260501"),
            "p1",
        )],
    );

    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=owner").await;
    assert_eq!(status, 200);
    assert_eq!(body["neighbors"][0]["entity_id"], "nurse_angela");
    assert_eq!(body["neighbors"][0]["name"], Value::Null);
    assert!(!body["neighbors"][0]["name"].is_string());

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=owner&peer=nurse_angela",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["peer_id"], "nurse_angela");
    assert_eq!(body["peer_name"], Value::Null);
    assert!(!body["peer_name"].is_string());
}

#[tokio::test]
async fn collision_loser_folder_without_name_returns_null_and_does_not_inherit_winner_name() {
    let journal = Journal::new();
    save_person(journal.path(), "owner", "Owner");
    save_person(journal.path(), "winner_dir", "Winner Name");
    rewrite_written_id(journal.path(), "winner_dir", "shared_id");
    let loser_dir = journal.path().join("entities/shared_id");
    fs::create_dir_all(&loser_dir).unwrap();
    fs::write(
        loser_dir.join("entity.json"),
        serde_json::to_vec(&json!({"type": "Person"})).unwrap(),
    )
    .unwrap();
    seed_edge_rows(
        journal.path(),
        &[(
            "owner",
            "shared_id",
            "scheduled-with",
            Some("20260501"),
            "p1",
        )],
    );

    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=owner").await;
    assert_eq!(status, 200);
    assert_eq!(body["neighbors"][0]["entity_id"], "shared_id");
    assert_eq!(body["neighbors"][0]["name"], Value::Null);
    assert!(!body["neighbors"][0]["name"].is_string());

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=owner&peer=shared_id",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["peer_id"], "shared_id");
    assert_eq!(body["peer_name"], Value::Null);
    assert!(!body["peer_name"].is_string());
}

#[tokio::test]
async fn collision_loser_folder_with_own_name_returns_its_own_name_not_winner_name() {
    let journal = Journal::new();
    save_person(journal.path(), "owner", "Owner");
    save_person(journal.path(), "winner_dir", "Winner Name");
    rewrite_written_id(journal.path(), "winner_dir", "shared_id");
    let loser_dir = journal.path().join("entities/shared_id");
    fs::create_dir_all(&loser_dir).unwrap();
    fs::write(
        loser_dir.join("entity.json"),
        serde_json::to_vec(&json!({"name": "Loser Name", "type": "Person"})).unwrap(),
    )
    .unwrap();
    seed_edge_rows(
        journal.path(),
        &[(
            "owner",
            "shared_id",
            "scheduled-with",
            Some("20260501"),
            "p1",
        )],
    );

    let (status, body) = call(journal.path(), "/app/entities/api/network?entity=owner").await;
    assert_eq!(status, 200);
    assert_eq!(body["neighbors"][0]["entity_id"], "shared_id");
    assert_eq!(body["neighbors"][0]["name"], "Loser Name");

    let (status, body) = call(
        journal.path(),
        "/app/entities/api/history?entity=owner&peer=shared_id",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["peer_id"], "shared_id");
    assert_eq!(body["peer_name"], "Loser Name");
}

#[tokio::test]
async fn tidy_up_members_follow_the_id_rules() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));

    // 1. notes_v2.md - Person, notes_v2.md, last_seen 20260102, zero notes
    write(
        j.path(),
        "entities/notes_v2.md/entity.json",
        json!({"id": "notes_v2.md", "name": "notes_v2.md", "type": "Person", "last_seen": "20260102"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_notes/entity.json",
        json!({"entity_id": "notes_v2.md", "last_seen": "20260102"}),
    );

    // 2. plan.pdf - Person, plan.pdf, last_seen 20260102, zero notes
    write(
        j.path(),
        "entities/plan.pdf/entity.json",
        json!({"id": "plan.pdf", "name": "plan.pdf", "type": "Person", "last_seen": "20260102"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_plan/entity.json",
        json!({"entity_id": "plan.pdf", "last_seen": "20260102"}),
    );

    // Two entities sharing one ID-shaped name, same type, same day -> tiebroken by effective id
    write(
        j.path(),
        "entities/aaa_tie.md/entity.json",
        json!({"id": "aaa_tie.md", "name": "tkt_x7k2p9qa", "type": "Person", "last_seen": "20260101"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_aaa/entity.json",
        json!({"entity_id": "aaa_tie.md", "last_seen": "20260101"}),
    );

    write(
        j.path(),
        "entities/zzz_tie.md/entity.json",
        json!({"id": "zzz_tie.md", "name": "tkt_x7k2p9qa", "type": "Person", "last_seen": "20260101"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_zzz/entity.json",
        json!({"entity_id": "zzz_tie.md", "last_seen": "20260101"}),
    );

    // 3. brief.toml - Person, name brief.toml, no last_seen, zero notes
    write(
        j.path(),
        "entities/brief.toml/entity.json",
        json!({"id": "brief.toml", "name": "brief.toml", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_brief/entity.json",
        json!({"entity_id": "brief.toml"}),
    );
    write_raw(
        j.path(),
        "facets/work/entities/rel_brief/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\",\"retired\":{\"at\":1,\"by\":\"owner\"}}\n",
    );

    // 4. docs/plan - folder folder-ada, name docs/plan, Person, zero notes
    write(
        j.path(),
        "entities/folder-ada/entity.json",
        json!({"id": "docs/plan", "name": "docs/plan", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_docs/entity.json",
        json!({"entity_id": "docs/plan"}),
    );

    // 5. a3f9c2e1 - Tool, name a3f9c2e1, last_seen 20260103, zero notes
    write(
        j.path(),
        "entities/a3f9c2e1/entity.json",
        json!({"id": "a3f9c2e1", "name": "a3f9c2e1", "type": "Tool"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_hex/entity.json",
        json!({"entity_id": "a3f9c2e1", "last_seen": "20260103"}),
    );

    // Non-member: folder matches shape, name does not
    write(
        j.path(),
        "entities/folder_shape.md/entity.json",
        json!({"id": "real-person", "name": "Ada Lovelace", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_folder_shape/entity.json",
        json!({"entity_id": "real-person"}),
    );

    // --- Excluded cases ---
    // Attached kept note
    write(
        j.path(),
        "entities/kept_attached.txt/entity.json",
        json!({"id": "kept_attached.txt", "name": "kept_attached.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_kept_att/entity.json",
        json!({"entity_id": "kept_attached.txt"}),
    );
    write_raw(
        j.path(),
        "facets/work/entities/rel_kept_att/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n",
    );

    // Detached kept note
    write(
        j.path(),
        "entities/kept_detached.txt/entity.json",
        json!({"id": "kept_detached.txt", "name": "kept_detached.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_kept_det/entity.json",
        json!({"entity_id": "kept_detached.txt", "detached": true}),
    );
    write_raw(
        j.path(),
        "facets/work/entities/rel_kept_det/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n",
    );

    // Kept note in facet directory with no facet.json
    write(
        j.path(),
        "entities/nofacet_note.txt/entity.json",
        json!({"id": "nofacet_note.txt", "name": "nofacet_note.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/nofacet/entities/rel_nofacet/entity.json",
        json!({"entity_id": "nofacet_note.txt"}),
    );
    write_raw(
        j.path(),
        "facets/nofacet/entities/rel_nofacet/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n",
    );

    // Unreadable notes (a directory at observations.jsonl) attached
    write(
        j.path(),
        "entities/unreadable_att.txt/entity.json",
        json!({"id": "unreadable_att.txt", "name": "unreadable_att.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_unreadable_att/entity.json",
        json!({"entity_id": "unreadable_att.txt"}),
    );
    fs::create_dir_all(
        j.path()
            .join("facets/work/entities/rel_unreadable_att/observations.jsonl"),
    )
    .unwrap();

    // Unreadable notes detached
    write(
        j.path(),
        "entities/unreadable_det.txt/entity.json",
        json!({"id": "unreadable_det.txt", "name": "unreadable_det.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_unreadable_det/entity.json",
        json!({"entity_id": "unreadable_det.txt", "detached": true}),
    );
    fs::create_dir_all(
        j.path()
            .join("facets/work/entities/rel_unreadable_det/observations.jsonl"),
    )
    .unwrap();

    // Unparseable notes
    write(
        j.path(),
        "entities/unparseable.txt/entity.json",
        json!({"id": "unparseable.txt", "name": "unparseable.txt", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_unparseable/entity.json",
        json!({"entity_id": "unparseable.txt"}),
    );
    write_raw(
        j.path(),
        "facets/work/entities/rel_unparseable/observations.jsonl",
        b"not json",
    );

    // blocked: true
    write(
        j.path(),
        "entities/blocked_bool.txt/entity.json",
        json!({"id": "blocked_bool.txt", "name": "blocked_bool.txt", "type": "Person", "blocked": true}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_blocked_bool/entity.json",
        json!({"entity_id": "blocked_bool.txt"}),
    );

    // blocked: "true" raw
    write_raw(
        j.path(),
        "entities/blocked_str.txt/entity.json",
        br#"{"id":"blocked_str.txt","name":"blocked_str.txt","type":"Person","blocked":"true"}"#,
    );
    write(
        j.path(),
        "facets/work/entities/rel_blocked_str/entity.json",
        json!({"entity_id": "blocked_str.txt"}),
    );

    // is_principal: true Person
    write(
        j.path(),
        "entities/princ_person.txt/entity.json",
        json!({"id": "princ_person.txt", "name": "princ_person.txt", "type": "Person", "is_principal": true}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_princ_person/entity.json",
        json!({"entity_id": "princ_person.txt"}),
    );

    // Stray principal written raw
    write_raw(
        j.path(),
        "entities/stray_princ.txt/entity.json",
        br#"{"id":"stray_princ.txt","name":"stray_princ.txt","type":"Person","is_principal":"yes"}"#,
    );
    write(
        j.path(),
        "facets/work/entities/rel_stray_princ/entity.json",
        json!({"entity_id": "stray_princ.txt"}),
    );

    // Collision: winner folder ada-folder, loser folder lost_id.md
    write(
        j.path(),
        "entities/ada-folder/entity.json",
        json!({"id": "lost_id.md", "name": "Ada Lovelace", "type": "Person"}),
    );
    write(
        j.path(),
        "entities/lost_id.md/entity.json",
        json!({"name": "lost_id.md"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_lost/entity.json",
        json!({"entity_id": "lost_id.md"}),
    );

    // Attributed note on tkt_x7k2p9qa via other-name
    write(
        j.path(),
        "entities/tkt_x7k2p9qa/entity.json",
        json!({"id": "tkt_x7k2p9qa", "name": "tkt_x7k2p9qa", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/other-name/entity.json",
        json!({"entity_id": "tkt_x7k2p9qa"}),
    );
    write_raw(
        j.path(),
        "facets/work/entities/other-name/observations.jsonl",
        b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n",
    );

    // Attributed note on ops:reimbur via relationship folder named ops:reimbur with {}.
    // Windows refuses a colon in a folder name, so this case cannot exist there.
    #[cfg(not(windows))]
    {
        write(
            j.path(),
            "entities/ops:reimbur/entity.json",
            json!({"id": "ops:reimbur", "name": "ops:reimbur", "type": "Person"}),
        );
        write(
            j.path(),
            "facets/work/entities/ops:reimbur/entity.json",
            json!({}),
        );
        write_raw(
            j.path(),
            "facets/work/entities/ops:reimbur/observations.jsonl",
            b"{\"id\":1,\"content\":\"a\",\"source_day\":\"20260101\"}\n",
        );
    }

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);

    let members = resp["id_shaped"]["members"]
        .as_array()
        .expect("members is array");
    let member_ids: Vec<&str> = members.iter().map(|m| m.as_str().unwrap()).collect();
    assert_eq!(
        member_ids,
        vec![
            "notes_v2.md",
            "plan.pdf",
            "aaa_tie.md",
            "zzz_tie.md",
            "brief.toml",
            "docs/plan",
            "a3f9c2e1",
        ]
    );

    let items = resp["id_shaped"]["items"]
        .as_array()
        .expect("items is array");

    let notes_item = items
        .iter()
        .find(|item| item["id"] == "notes_v2.md")
        .expect("notes_v2.md item");
    assert_eq!(notes_item["name"], "notes_v2.md");
    assert_eq!(notes_item["last_active_day"], "20260102");

    let plan_item = items
        .iter()
        .find(|item| item["id"] == "plan.pdf")
        .expect("plan.pdf item");
    assert_eq!(plan_item["name"], "plan.pdf");
    assert_eq!(plan_item["last_active_day"], "20260102");

    let aaa_item = items
        .iter()
        .find(|item| item["id"] == "aaa_tie.md")
        .expect("aaa_tie.md item");
    assert_eq!(aaa_item["name"], "tkt_x7k2p9qa");
    assert_eq!(aaa_item["last_active_day"], "20260101");

    let zzz_item = items
        .iter()
        .find(|item| item["id"] == "zzz_tie.md")
        .expect("zzz_tie.md item");
    assert_eq!(zzz_item["name"], "tkt_x7k2p9qa");
    assert_eq!(zzz_item["last_active_day"], "20260101");

    let brief_item = items
        .iter()
        .find(|item| item["id"] == "brief.toml")
        .expect("brief.toml item");
    assert_eq!(brief_item["kept_notes_count"], 0);

    let docs_item = items
        .iter()
        .find(|item| item["id"] == "docs/plan")
        .expect("docs/plan item");
    assert_eq!(docs_item["name"], "docs/plan");
    assert_eq!(docs_item["kept_notes_count"], 0);
    let facets = docs_item["facets"].as_array().unwrap();
    assert!(facets.iter().any(|f| f == "work"));

    assert!(!member_ids.contains(&"folder-ada"));
    assert!(!member_ids.contains(&"lost_id.md"));
    assert!(!member_ids.contains(&"tkt_x7k2p9qa"));
    assert!(!member_ids.contains(&"ops:reimbur"));
    assert!(!member_ids.contains(&"blocked_bool.txt"));
    assert!(!member_ids.contains(&"blocked_str.txt"));
    assert!(!member_ids.contains(&"princ_person.txt"));
    assert!(!member_ids.contains(&"stray_princ.txt"));
    assert!(!member_ids.contains(&"real-person"));
    assert!(!member_ids.contains(&"folder_shape.md"));
}

#[tokio::test]
async fn tidy_up_duplicates_say_why_each_pair_was_suggested() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(j.path(), "facets/home/facet.json", json!({"title": "Home"}));
    for (id, name) in [
        ("ana", "Ana"),
        ("anna", "Anna"),
        ("bo", "Bo"),
        ("bob", "Bob"),
    ] {
        seed_entity(j.path(), id, name);
    }
    let candidates = [
        r#"{"facet":"work","source_slug":"ana","target_slug":"anna","status":"open","evidence":{"basis":"meeting-face","detection_count":0}}"#,
        r#"{"facet":"home","source_slug":"ana","target_slug":"anna","status":"open","evidence":{"detection_count":4}}"#,
        r#"{"facet":"work","source_slug":"bo","target_slug":"bob","status":"open","evidence":{"detection_count":2}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    let (status, full) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    let items = full["duplicates"]["items"].as_array().unwrap();
    let bases = |pair: [&str; 2]| {
        items
            .iter()
            .find(|item| item["pair"] == json!(pair))
            .map(|item| item["bases"].clone())
            .unwrap()
    };
    // A face basis rides beside the name basis of the same pair in another
    // facet; a row without a basis reads as the name-variant default.
    assert_eq!(
        bases(["ana", "anna"]),
        json!(["name-variant", "meeting-face"])
    );
    assert_eq!(bases(["bo", "bob"]), json!(["name-variant"]));
}

#[tokio::test]
async fn tidy_up_asks_about_a_pair_once_whichever_way_its_suggestions_point() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(j.path(), "facets/home/facet.json", json!({"title": "Home"}));
    seed_entity(j.path(), "python", "Python");
    seed_entity(j.path(), "python3", "python3");
    let candidates = [
        r#"{"facet":"work","source":"Python","source_slug":"python","target":"python3","target_slug":"python3","status":"open","evidence":{"detection_count":1}}"#,
        r#"{"facet":"home","source":"python3","source_slug":"python3","target":"Python","target_slug":"python","status":"open","evidence":{"detection_count":4}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    let (status, full) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    assert_eq!(full["duplicates"]["count"], 1);
    let item = &full["duplicates"]["items"][0];
    // Shown the way its strongest suggestion points, which is the row a merge
    // accepts; keeping them separate answers both rows.
    assert_eq!(item["pair"], json!(["python3", "python"]));
    assert_eq!(item["names"], json!(["python3", "Python"]));
    assert_eq!(item["facets"], json!(["home", "work"]));
    assert_eq!(
        item["rows"],
        json!([
            {"facet":"home","source_slug":"python3","target_slug":"python"},
            {"facet":"work","source_slug":"python","target_slug":"python3"},
        ])
    );
    assert_eq!(crate::count_possible_duplicates(j.path()).unwrap(), 1);
}

#[tokio::test]
async fn tidy_up_leaves_out_pairs_whose_entity_is_gone() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    seed_entity(j.path(), "ana", "Ana");
    seed_entity(j.path(), "anna", "Anna");
    seed_entity(j.path(), "cy", "Cy");
    // "gone" is no entity in the journal (deleted before its suggestions were
    // removed, or merged away), on either side of a pair.
    let candidates = [
        r#"{"facet":"work","source_slug":"ana","target_slug":"anna","status":"open","evidence":{"detection_count":1}}"#,
        r#"{"facet":"work","source_slug":"gone","target_slug":"anna","status":"open","evidence":{"detection_count":9}}"#,
        r#"{"facet":"work","source_slug":"cy","target_slug":"gone","status":"open","evidence":{"detection_count":9}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    let (status, full) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    assert_eq!(full["duplicates"]["count"], 1);
    let pairs = |group: &str| {
        full["duplicates"][group]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["pair"].clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(pairs("items"), [json!(["ana", "anna"])]);
    assert_eq!(pairs("members"), [json!(["ana", "anna"])]);
    assert_eq!(crate::count_possible_duplicates(j.path()).unwrap(), 1);
}

#[tokio::test]
async fn tidy_up_asks_only_about_pairs_it_can_stand_behind() {
    let duplicates = async |j: &Journal| {
        let (status, body) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
        assert_eq!(status, 200);
        body["duplicates"].clone()
    };
    for store in solstone_core_entity::test_refusals::REFUSAL_STORES {
        let j = Journal::new();
        for (id, name) in [
            ("ana", "Ana"),
            ("anna", "Anna Lee"),
            ("bo", "Bo"),
            ("bob", "Bob"),
        ] {
            seed_entity(j.path(), id, name);
        }
        write_raw(
            j.path(),
            "entities/review-candidates.jsonl",
            concat!(
                r#"{"facet":"work","source":"Ana","source_slug":"ana","target":"Anna","target_slug":"anna","status":"open"}"#, "\n",
                r#"{"facet":"work","source":"Bo","source_slug":"bo","target":"Bob","target_slug":"bob","status":"open"}"#, "\n",
                r#"{"facet":"work","source":"Bo","source_slug":"bo","target":"Bo","target_slug":"bo","status":"open"}"#, "\n",
            )
            .as_bytes(),
        );
        let shown = duplicates(&j).await;
        // Never an entity with itself, and each as it is named now.
        assert_eq!(shown["count"], 2, "{shown}");
        assert_eq!(shown["items"][0]["names"], json!(["Ana", "Anna Lee"]));
        assert_eq!(shown["members"][0]["names"], json!(["Ana", "Anna Lee"]));

        solstone_core_entity::test_refusals::keep_separate_in(j.path(), store, "bob", "bo");
        assert_eq!(duplicates(&j).await["count"], 1, "{store}");
        assert_eq!(crate::count_possible_duplicates(j.path()).unwrap(), 1);

        solstone_core_entity::test_refusals::damage_refusals(j.path(), store);
        let shown = duplicates(&j).await;
        assert!(shown["error"].is_string(), "{store}: {shown}");
        assert!(shown["count"].is_null(), "{store}: {shown}");
        assert!(crate::count_possible_duplicates(j.path()).is_err());
    }
}

#[tokio::test]
async fn tidy_up_shows_discovered_pairs_with_their_basis_and_real_facets() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(j.path(), "facets/home/facet.json", json!({"title": "Home"}));
    for (id, name) in [
        ("ann_lee", "Ann Lee"),
        ("annie", "Annie"),
        ("bo", "Bo"),
        ("bob", "Bob"),
        ("cat", "Cat"),
        ("catherine", "Catherine"),
        ("hidden_one", "Hidden One"),
    ] {
        seed_entity(j.path(), id, name);
    }
    write(
        j.path(),
        "entities/hidden_one/entity.json",
        json!({"id":"hidden_one","name":"Hidden One","type":"Person","blocked":true}),
    );
    let found = |facet: &str, source: &str, target: &str, basis: &str| {
        solstone_core_entity::DiscoveredMergeCandidate {
            facet: facet.to_owned(),
            source: source.to_owned(),
            source_slug: source.to_owned(),
            target: target.to_owned(),
            target_slug: target.to_owned(),
            basis: basis.to_owned(),
            summary: String::new(),
        }
    };
    solstone_core_entity::record_discovered_merge_candidates(
        j.path(),
        "20260110",
        &[
            found("work", "annie", "ann_lee", "same-email"),
            found("home", "bo", "bob", "shared-alias"),
            found("work", "cat", "catherine", "name-variant"),
            found("work", "hidden_one", "bob", "same-email"),
        ],
    )
    .unwrap();
    let (status, full) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    let items = full["duplicates"]["items"].as_array().unwrap();
    let item = |pair: [&str; 2]| {
        items
            .iter()
            .find(|item| item["pair"] == json!(pair))
            .unwrap_or_else(|| panic!("{pair:?} in {items:?}"))
    };
    assert_eq!(item(["annie", "ann_lee"])["bases"], json!(["same-email"]));
    assert_eq!(item(["bo", "bob"])["bases"], json!(["shared-alias"]));
    assert_eq!(item(["cat", "catherine"])["bases"], json!(["name-variant"]));
    // The live list renders `facets` as written: only real facet names.
    let real = ["work", "home"];
    for item in items {
        for facet in item["facets"].as_array().unwrap() {
            assert!(real.contains(&facet.as_str().unwrap()), "{item}");
        }
    }
    // A hidden side keeps its pair out, in the list and in the count.
    assert_eq!(full["duplicates"]["count"], 3);
    assert_eq!(crate::count_possible_duplicates(j.path()).unwrap(), 3);
}

#[tokio::test]
async fn an_entity_lists_each_possible_duplicate_once_by_facet_title() {
    let j = Journal::new();
    write(
        j.path(),
        "facets/work/facet.json",
        json!({"title": "Harbor Team"}),
    );
    write(
        j.path(),
        "facets/home/facet.json",
        json!({"title": "At Home"}),
    );
    for (id, name) in [("ann", "Ann"), ("annie", "Annie"), ("anna", "Anna")] {
        seed_entity(j.path(), id, name);
    }
    write(
        j.path(),
        "entities/hidden/entity.json",
        json!({"id":"hidden","name":"Hidden","type":"Person","blocked":true}),
    );
    let candidates = [
        r#"{"facet":"work","source_slug":"ann","target_slug":"annie","status":"open","evidence":{"basis":"same-email","detection_count":5}}"#,
        r#"{"facet":"home","source_slug":"annie","target_slug":"ann","status":"open","evidence":{"basis":"shared-alias","detection_count":3}}"#,
        r#"{"facet":"retired","source_slug":"ann","target_slug":"annie","status":"open","evidence":{"basis":"same-email","detection_count":2}}"#,
        r#"{"facet":"home","source_slug":"anna","target_slug":"ann","status":"open","evidence":{"basis":"name-variant","detection_count":1}}"#,
        r#"{"facet":"home","source_slug":"hidden","target_slug":"ann","status":"open","evidence":{"detection_count":9}}"#,
        r#"{"facet":"home","source_slug":"gone","target_slug":"ann","status":"open","evidence":{"detection_count":9}}"#,
        r#"{"facet":"home","source_slug":"annie","target_slug":"anna","status":"open","evidence":{"detection_count":9}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    let (status, body) = call(j.path(), "/app/entities/api/journal/entity/ann").await;
    assert_eq!(status, 200, "{body}");
    // Joined across facets and directions; a facet with no title is not named.
    assert_eq!(
        body["open_merge_suggestions"],
        json!([
            {
                "other_id": "annie", "other_dir": "annie", "other_name": "Annie",
                "other_type": "Person",
                "bases": ["same-email", "shared-alias"],
                "facets": ["Harbor Team", "At Home"],
            },
            {
                "other_id": "anna", "other_dir": "anna", "other_name": "Anna",
                "other_type": "Person",
                "bases": ["name-variant"],
                "facets": ["At Home"],
            },
        ])
    );
}

#[tokio::test]
async fn tidy_up_pages_both_groups() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(
        j.path(),
        "facets/personal/facet.json",
        json!({"title": "Personal"}),
    );
    write(j.path(), "facets/home/facet.json", json!({"title": "Home"}));

    // ID group entities
    for id in ["notes_v2.md", "plan.pdf", "brief.toml", "a3f9c2e1"] {
        write(
            j.path(),
            &format!("entities/{id}/entity.json"),
            json!({"id": id, "name": id, "type": "Person"}),
        );
        write(
            j.path(),
            &format!("facets/work/entities/rel_{id}/entity.json"),
            json!({"entity_id": id}),
        );
    }

    // Duplicates group fixture
    let candidates = [
        r#"{"facet":"work","source_slug":"echo","target_slug":"foxtrot","status":"open","evidence":{"detection_count":9}}"#,
        r#"{"facet":"personal","source_slug":"carol","target_slug":"dora","evidence":{"detection_count":5}}"#,
        r#"{"facet":"work","source_slug":"bravo","target_slug":"alpha","status":"open","evidence":{"detection_count":5}}"#,
        r#"{"facet":"home","source_slug":"alpha","target_slug":"bravo","status":"open","evidence":{"detection_count":"3"}}"#,
        r#"{"facet":"work","source_slug":"alpha","target_slug":"bravo","status":"open","evidence":{"detection_count":2}}"#,
        r#"{"facet":"work","source_slug":"alpha","target_slug":"carol","status":"open","evidence":{"detection_count":1}}"#,
        r#"{"facet":"work","source_slug":"golf","target_slug":"hotel","status":"open","evidence":{"detection_count":100},"review":{"suppression":{"reason":"stale","at":"2026-01-01T00:00:00Z","evidence_key":"work|golf|hotel"}}}"#,
        r#"{"facet":"work","source_slug":"india","target_slug":"juliet","status":"dismissed","evidence":{"detection_count":100}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    write_raw(
        j.path(),
        "entities/echo/entity.json",
        br#"{"id":"echo","name":"Echo","blocked":"true"}"#,
    );
    for (id, name) in [
        ("alpha", "Alpha"),
        ("bravo", "Bravo"),
        ("carol", "Carol"),
        ("dora", "Dora"),
        ("foxtrot", "Foxtrot"),
    ] {
        seed_entity(j.path(), id, name);
    }

    let (status, full) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);

    // Duplicates assertions
    // alpha and bravo are suggested both ways, in two facets: one question,
    // shown the way the strongest suggestion points.
    assert_eq!(full["duplicates"]["count"], 3);
    let dup_members = full["duplicates"]["members"].as_array().unwrap();
    assert_eq!(dup_members.len(), 3);
    assert_eq!(dup_members[0]["pair"], json!(["carol", "dora"]));
    assert_eq!(dup_members[1]["pair"], json!(["bravo", "alpha"]));
    assert_eq!(dup_members[2]["pair"], json!(["alpha", "carol"]));

    let dup_items = full["duplicates"]["items"].as_array().unwrap();
    assert_eq!(dup_items.len(), 3);
    assert_eq!(dup_items[0]["facets"], json!(["personal"]));
    assert_eq!(dup_items[0]["keys"], json!(["personal|carol|dora"]));
    assert_eq!(dup_items[1]["facets"], json!(["work", "home"]));
    assert_eq!(
        dup_items[1]["keys"],
        json!(["work|bravo|alpha", "home|alpha|bravo", "work|alpha|bravo"])
    );
    assert_eq!(dup_items[2]["facets"], json!(["work"]));
    assert_eq!(dup_items[2]["keys"], json!(["work|alpha|carol"]));

    // Pagination for duplicates: offset 1, limit 2
    let (status, paged_dups) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=1&limit=2",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(paged_dups["duplicates"]["count"], 3);
    let paged_dup_items = paged_dups["duplicates"]["items"].as_array().unwrap();
    assert_eq!(paged_dup_items.len(), 2);
    assert_eq!(paged_dup_items[0]["pair"], json!(["bravo", "alpha"]));
    assert_eq!(paged_dup_items[1]["pair"], json!(["alpha", "carol"]));

    // Two successive limit-2 pages concatenate to members
    let (_, p0) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=0&limit=2",
    )
    .await;
    let (_, p1) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=2&limit=2",
    )
    .await;
    let mut concatenated_pairs = Vec::new();
    for item in p0["duplicates"]["items"].as_array().unwrap() {
        concatenated_pairs.push(item["pair"].clone());
    }
    for item in p1["duplicates"]["items"].as_array().unwrap() {
        concatenated_pairs.push(item["pair"].clone());
    }
    let all_member_pairs: Vec<Value> = dup_members.iter().map(|m| m["pair"].clone()).collect();
    assert_eq!(concatenated_pairs, all_member_pairs);

    // Two successive pages for ID group concatenate to members
    let mut id_concat = Vec::new();
    let (_, id_p0) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=0&limit=2",
    )
    .await;
    let (_, id_p1) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=2&limit=2",
    )
    .await;
    for item in id_p0["id_shaped"]["items"].as_array().unwrap() {
        id_concat.push(item["id"].as_str().unwrap().to_owned());
    }
    for item in id_p1["id_shaped"]["items"].as_array().unwrap() {
        id_concat.push(item["id"].as_str().unwrap().to_owned());
    }
    let id_members_all: Vec<String> = full["id_shaped"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(id_concat, id_members_all);

    // Limit-100 pages concatenate to members for both groups
    let (_, dup_100_p0) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=0&limit=100",
    )
    .await;
    let (_, dup_100_p1) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=100&limit=100",
    )
    .await;
    let mut dup_100_concat = Vec::new();
    for item in dup_100_p0["duplicates"]["items"].as_array().unwrap() {
        dup_100_concat.push(item["pair"].clone());
    }
    for item in dup_100_p1["duplicates"]["items"].as_array().unwrap() {
        dup_100_concat.push(item["pair"].clone());
    }
    assert_eq!(dup_100_concat, all_member_pairs);

    let (_, id_100_p0) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=0&limit=100",
    )
    .await;
    let (_, id_100_p1) = call(
        j.path(),
        "/app/entities/api/journal/tidy-up?offset=100&limit=100",
    )
    .await;
    let mut id_100_concat = Vec::new();
    for item in id_100_p0["id_shaped"]["items"].as_array().unwrap() {
        id_100_concat.push(item["id"].as_str().unwrap().to_owned());
    }
    for item in id_100_p1["id_shaped"]["items"].as_array().unwrap() {
        id_100_concat.push(item["id"].as_str().unwrap().to_owned());
    }
    assert_eq!(id_100_concat, id_members_all);
}

#[tokio::test]
async fn tidy_up_refuses_bad_offset_and_limit() {
    let j = Journal::new();
    assert_oracle_refusal(
        "tidy negative offset",
        call(j.path(), "/app/entities/api/journal/tidy-up?offset=-1").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "tidy negative limit",
        call(j.path(), "/app/entities/api/journal/tidy-up?limit=-1").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "tidy limit above 100",
        call(j.path(), "/app/entities/api/journal/tidy-up?limit=101").await,
        "invalid_request_value",
        400,
    );
}

#[tokio::test]
async fn tidy_up_get_leaves_the_journal_unchanged() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(
        j.path(),
        "entities/brief.toml/entity.json",
        json!({"id": "brief.toml", "name": "brief.toml", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_brief/entity.json",
        json!({"entity_id": "brief.toml"}),
    );

    fn collect_files(
        root: &Path,
        dir: &Path,
        out: &mut std::collections::BTreeMap<String, Vec<u8>>,
    ) {
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.is_dir() {
                collect_files(root, &path, out);
            } else if path.is_file() {
                let rel = path
                    .strip_prefix(root)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .to_owned();
                let bytes = fs::read(&path).unwrap();
                out.insert(rel, bytes);
            }
        }
    }

    let mut before = std::collections::BTreeMap::new();
    collect_files(j.path(), j.path(), &mut before);

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    assert_eq!(resp["id_shaped"]["count"], 1);

    let mut after = std::collections::BTreeMap::new();
    collect_files(j.path(), j.path(), &mut after);

    assert_eq!(before, after);
}

#[tokio::test]
async fn tidy_up_damage_withholds_the_id_list_and_hide_names_the_first_path() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(
        j.path(),
        "entities/brief.toml/entity.json",
        json!({"id": "brief.toml", "name": "brief.toml", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_brief/entity.json",
        json!({"entity_id": "brief.toml"}),
    );

    // 1. dangling entity.json symlink
    let dangling = j
        .path()
        .join("facets/work/entities/rel_dangling/entity.json");
    fs::create_dir_all(dangling.parent().unwrap()).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(j.path().join("missing-target"), &dangling).unwrap();

    // 2. unparseable JSON
    write_raw(
        j.path(),
        "facets/work/entities/rel_unparseable/entity.json",
        b"not valid json",
    );

    // 3. non-object []
    write_raw(
        j.path(),
        "facets/work/entities/rel_nonobj/entity.json",
        b"[]",
    );

    // 4. damage inside a facet with no facet.json
    write_raw(
        j.path(),
        "facets/nofacet/entities/rel_bad/entity.json",
        b"not valid json",
    );

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);

    let damage = &resp["damage"];
    #[cfg_attr(unix, allow(unused_mut))]
    let mut expected_paths = vec![
        "facets/nofacet/entities/rel_bad/entity.json",
        "facets/work/entities/rel_dangling/entity.json",
        "facets/work/entities/rel_nonobj/entity.json",
        "facets/work/entities/rel_unparseable/entity.json",
    ];
    // Only unix plants the dangling symlink, so elsewhere its folder holds no record.
    #[cfg(not(unix))]
    expected_paths.retain(|path| *path != "facets/work/entities/rel_dangling/entity.json");
    assert_eq!(damage["count"], expected_paths.len());
    assert_eq!(damage["paths"], json!(expected_paths));
    let paths = damage["paths"].as_array().unwrap();
    let first_damaged_path = paths[0].as_str().unwrap().to_owned();

    assert_eq!(resp["id_shaped"]["actionable"], false);
    assert_eq!(resp["id_shaped"]["count"], 1);
    assert!(resp["id_shaped"]["items"].is_null());
    assert!(resp["id_shaped"]["members"].is_null());

    let hide_err = solstone_core_facets::block_journal_entity(j.path(), "brief.toml").unwrap_err();
    assert!(matches!(
        hide_err,
        solstone_core_facets::FacetEntityLifecycleError::RelationshipsUnreadable { ref path }
            if path == &first_damaged_path
    ));

    let (block_status, block_resp) = post(
        j.path(),
        "/app/entities/api/journal/entity/brief.toml/block",
        json!({}),
    )
    .await;
    assert_eq!(block_status, 409);
    assert_eq!(block_resp["reason_code"], "entity_record_damaged");
    assert_eq!(block_resp["detail"], first_damaged_path);
}

#[tokio::test]
async fn tidy_up_empty_and_null_links_are_not_damage() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(
        j.path(),
        "entities/brief.toml/entity.json",
        json!({"id": "brief.toml", "name": "brief.toml", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_brief/entity.json",
        json!({"entity_id": "brief.toml"}),
    );

    // Empty file
    write_raw(j.path(), "facets/work/entities/rel_empty/entity.json", b"");

    // JSON null
    write_raw(
        j.path(),
        "facets/work/entities/rel_null/entity.json",
        b"null",
    );

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);
    assert_eq!(resp["damage"]["count"], 0);
    assert_eq!(resp["id_shaped"]["actionable"], true);
    let members = resp["id_shaped"]["members"].as_array().unwrap();
    assert_eq!(members, &vec![json!("brief.toml")]);

    assert!(solstone_core_facets::block_journal_entity(j.path(), "brief.toml").is_ok());
}

#[tokio::test]
async fn tidy_up_candidate_load_failure_keeps_the_id_group() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(
        j.path(),
        "entities/brief.toml/entity.json",
        json!({"id": "brief.toml", "name": "brief.toml", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_brief/entity.json",
        json!({"entity_id": "brief.toml"}),
    );

    // Malformed review row where review.suppression is a string (fails validate_review_object)
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        b"{\"facet\":\"work\",\"source_slug\":\"a\",\"target_slug\":\"b\",\"status\":\"open\",\"review\":{\"suppression\":\"invalid string\"}}\n",
    );

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);

    assert!(resp["duplicates"]["error"].is_string());
    assert!(resp["duplicates"]["count"].is_null());
    assert!(resp["duplicates"]["items"].is_null());
    assert!(resp["duplicates"]["members"].is_null());

    assert_eq!(resp["id_shaped"]["count"], 1);
    assert_eq!(resp["id_shaped"]["actionable"], true);
    assert_eq!(resp["damage"]["count"], 0);
}

#[tokio::test]
async fn journal_summary_lists_places_apart_from_everything_else() {
    let j = Journal::new();
    for (id, kind) in [
        ("rome", "Place"),
        ("ada", "Person"),
        ("solder", "Tool"),
        ("moby_dick", "Book"),
        ("chess_club", "Organization"),
    ] {
        write(
            j.path(),
            &format!("entities/{id}/entity.json"),
            json!({"id": id, "name": id, "type": kind}),
        );
    }
    let (status, all) = call(j.path(), "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    assert_eq!(all["folder_counts"]["places"], 1);
    assert_eq!(all["folder_counts"]["other"], 1);
    let ids = |body: &Value| {
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["id"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        ids(&all),
        ["ada", "chess_club", "solder", "rome", "moby_dick"]
    );
    // A company shows as "organization", so an older entry stored as one is there too.
    assert_eq!(all["folder_counts"]["companies"], 1);
    let (_, companies) = call(j.path(), "/app/entities/api/journal/summary?type=company").await;
    assert_eq!(ids(&companies), ["chess_club"]);
    assert_eq!(companies["items"][0]["type"], "Organization");
    let (status, places) = call(j.path(), "/app/entities/api/journal/summary?type=place").await;
    assert_eq!(status, 200);
    assert_eq!(ids(&places), ["rome"]);
    assert_eq!(places["items"][0]["type_bucket"], "place");
}

#[tokio::test]
async fn journal_summary_hidden_splits_truthy_blocked_without_moving_folder_counts() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));

    // One visible person
    write(
        j.path(),
        "entities/folder-ada/entity.json",
        json!({"id": "folder-ada", "name": "Ada Lovelace", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_ada/entity.json",
        json!({"entity_id": "folder-ada"}),
    );

    // One blocked: true
    write(
        j.path(),
        "entities/ada-folder/entity.json",
        json!({"id": "ada-folder", "name": "Ada Blocked Bool", "type": "Person", "blocked": true}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_b1/entity.json",
        json!({"entity_id": "ada-folder"}),
    );

    // One blocked: "true"
    write(
        j.path(),
        "entities/notes_v2.md/entity.json",
        json!({"id": "notes_v2.md", "name": "Notes Str", "type": "Person", "blocked": "true"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_b2/entity.json",
        json!({"entity_id": "notes_v2.md"}),
    );

    let expected_folder_counts = json!({
        "all": 1,
        "people": 1,
        "companies": 0,
        "projects": 0,
        "tools": 0,
        "places": 0,
        "other": 0,
        "hidden": 2,
    });
    let expected_type_counts = json!([{"bucket": "person", "count": 3}]);

    // hidden=only returns exactly the two hidden ones, both with blocked: true
    let (status, resp_only) = call(j.path(), "/app/entities/api/journal/summary?hidden=only").await;
    assert_eq!(status, 200);
    assert_eq!(resp_only["total"], 2);
    assert_eq!(resp_only["entity_total"], 3);
    assert_eq!(resp_only["folder_counts"], expected_folder_counts);
    assert_eq!(resp_only["type_counts"], expected_type_counts);
    let items_only = resp_only["items"].as_array().expect("items array");
    assert_eq!(items_only.len(), 2);
    let ids_only: BTreeSet<&str> = items_only
        .iter()
        .map(|item| item["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids_only,
        ["ada-folder", "notes_v2.md"].into_iter().collect()
    );
    for item in items_only {
        assert_eq!(item["blocked"], true);
    }

    // hidden=exclude returns neither of the hidden rows
    let (status, resp_exclude) =
        call(j.path(), "/app/entities/api/journal/summary?hidden=exclude").await;
    assert_eq!(status, 200);
    assert_eq!(resp_exclude["total"], 1);
    assert_eq!(resp_exclude["entity_total"], 3);
    assert_eq!(resp_exclude["folder_counts"], expected_folder_counts);
    assert_eq!(resp_exclude["type_counts"], expected_type_counts);
    let items_exclude = resp_exclude["items"].as_array().expect("items array");
    assert_eq!(items_exclude.len(), 1);
    assert_eq!(items_exclude[0]["id"], "folder-ada");
    assert_eq!(items_exclude[0]["blocked"], false);

    // Absent hidden returns all three, both hidden rows have blocked: true, and facet_counts does not include them
    let (status, resp_all) = call(j.path(), "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    assert_eq!(resp_all["total"], 3);
    assert_eq!(resp_all["entity_total"], 3);
    assert_eq!(resp_all["folder_counts"], expected_folder_counts);
    assert_eq!(resp_all["type_counts"], expected_type_counts);
    assert_eq!(resp_all["facet_counts"]["work"], 1);
    let items_all = resp_all["items"].as_array().expect("items array");
    assert_eq!(items_all.len(), 3);
    for item in items_all {
        let is_hidden_id = item["id"] == "ada-folder" || item["id"] == "notes_v2.md";
        assert_eq!(item["blocked"], is_hidden_id);
    }

    // hidden=include is the absent default, spelled out
    let (status, resp_include) =
        call(j.path(), "/app/entities/api/journal/summary?hidden=include").await;
    assert_eq!(status, 200);
    assert_eq!(resp_include, resp_all);

    // Same folder_counts, entity_total, type_counts with type=person
    let (status, resp_type) = call(j.path(), "/app/entities/api/journal/summary?type=person").await;
    assert_eq!(status, 200);
    assert_eq!(resp_type["folder_counts"], expected_folder_counts);
    assert_eq!(resp_type["entity_total"], 3);
    assert_eq!(resp_type["type_counts"], expected_type_counts);

    // Same folder_counts, entity_total, type_counts with q set to the visible name
    let (status, resp_q) = call(
        j.path(),
        "/app/entities/api/journal/summary?q=Ada%20Lovelace",
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(resp_q["folder_counts"], expected_folder_counts);
    assert_eq!(resp_q["entity_total"], 3);
    assert_eq!(resp_q["type_counts"], expected_type_counts);

    // Same folder_counts, entity_total, type_counts with offset past the first page
    let (status, resp_offset) = call(j.path(), "/app/entities/api/journal/summary?offset=10").await;
    assert_eq!(status, 200);
    assert_eq!(resp_offset["folder_counts"], expected_folder_counts);
    assert_eq!(resp_offset["entity_total"], 3);
    assert_eq!(resp_offset["type_counts"], expected_type_counts);
}

#[tokio::test]
async fn journal_summary_refuses_unknown_hidden() {
    let j = Journal::new();
    seed_entity(j.path(), "folder-ada", "Ada");
    assert_oracle_refusal(
        "summary unknown hidden people",
        call(j.path(), "/app/entities/api/journal/summary?hidden=people").await,
        "invalid_request_value",
        400,
    );
    assert_oracle_refusal(
        "summary unknown hidden true",
        call(j.path(), "/app/entities/api/journal/summary?hidden=true").await,
        "invalid_request_value",
        400,
    );
}

#[tokio::test]
async fn journal_summary_entity_id_is_null_for_a_collision_loser() {
    let j = Journal::new();
    // Folder folder-ada written id notes_v2.md (winner)
    write(
        j.path(),
        "entities/folder-ada/entity.json",
        json!({"id": "notes_v2.md", "name": "Ada", "type": "Person"}),
    );
    // Folder named notes_v2.md written id docs/plan (winner of that other id)
    write(
        j.path(),
        "entities/notes_v2.md/entity.json",
        json!({"id": "docs/plan", "name": "Plan", "type": "Person"}),
    );
    // Folder ada-folder written id lost_id.md (winner)
    write(
        j.path(),
        "entities/ada-folder/entity.json",
        json!({"id": "lost_id.md", "name": "Lost Winner", "type": "Person"}),
    );
    // Folder lost_id.md with no written id (collision loser)
    write(
        j.path(),
        "entities/lost_id.md/entity.json",
        json!({"name": "Lost Loser", "type": "Person"}),
    );

    let (status, summary) = call(j.path(), "/app/entities/api/journal/summary").await;
    assert_eq!(status, 200);
    let items = summary["items"].as_array().expect("items array");
    assert_eq!(items.len(), 4);

    let folder_ada = items
        .iter()
        .find(|item| item["id"] == "folder-ada")
        .expect("folder-ada summary row");
    assert_eq!(folder_ada["entity_id"], "notes_v2.md");
    assert_eq!(folder_ada["blocked"], false);
    assert_eq!(folder_ada["id"], "folder-ada");

    let notes_v2 = items
        .iter()
        .find(|item| item["id"] == "notes_v2.md")
        .expect("notes_v2.md summary row");
    assert_eq!(notes_v2["entity_id"], "docs/plan");
    assert_eq!(notes_v2["blocked"], false);
    assert_eq!(notes_v2["id"], "notes_v2.md");

    let ada_folder = items
        .iter()
        .find(|item| item["id"] == "ada-folder")
        .expect("ada-folder summary row");
    assert_eq!(ada_folder["entity_id"], "lost_id.md");
    assert_eq!(ada_folder["blocked"], false);
    assert_eq!(ada_folder["id"], "ada-folder");

    let lost_id = items
        .iter()
        .find(|item| item["id"] == "lost_id.md")
        .expect("lost_id.md summary row");
    assert_eq!(lost_id["entity_id"], Value::Null);
    assert_eq!(lost_id["blocked"], false);
    assert_eq!(lost_id["id"], "lost_id.md");

    // Detail route for folder-ada
    let (detail_status, detail) =
        call(j.path(), "/app/entities/api/journal/entity/folder-ada").await;
    assert_eq!(detail_status, 200);
    assert_eq!(detail["entity"]["entity_id"], "notes_v2.md");
    assert_eq!(detail["entity"]["blocked"], false);
    assert_eq!(detail["entity"]["id"], "folder-ada");
}

#[tokio::test]
async fn tidy_up_items_carry_folder_names_and_rows() {
    let j = Journal::new();
    write(j.path(), "facets/work/facet.json", json!({"title": "Work"}));
    write(j.path(), "facets/home/facet.json", json!({"title": "Home"}));

    // ID shaped entities using synthetic collision style:
    // folder folder-ada written id notes_v2.md
    write(
        j.path(),
        "entities/folder-ada/entity.json",
        json!({"id": "notes_v2.md", "name": "notes_v2.md", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_notes/entity.json",
        json!({"entity_id": "notes_v2.md"}),
    );

    // folder notes_v2.md written id docs/plan
    write(
        j.path(),
        "entities/notes_v2.md/entity.json",
        json!({"id": "docs/plan", "name": "docs/plan", "type": "Person"}),
    );
    write(
        j.path(),
        "facets/work/entities/rel_docs/entity.json",
        json!({"entity_id": "docs/plan"}),
    );

    // Duplicates candidates: one duplicate pair with two facet rows
    // First row in cmp_composite_then_key order (higher detection_count 10 vs 5)
    // has source "" and non-string target (e.g. 123)
    let candidates = [
        r#"{"facet":"work","source_slug":"src_slug","target_slug":"tgt_slug","status":"open","source":"","target":123,"evidence":{"detection_count":10}}"#,
        r#"{"facet":"home","source_slug":"src_slug","target_slug":"tgt_slug","status":"open","source":"Home Src","target":"Home Tgt","evidence":{"detection_count":5}}"#,
    ]
    .join("\n")
        + "\n";
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        candidates.as_bytes(),
    );
    write(
        j.path(),
        "entities/source-folder/entity.json",
        json!({"id": "src_slug", "name": "Source", "type": "Person"}),
    );
    seed_entity(j.path(), "tgt_slug", "Target");

    let (status, resp) = call(j.path(), "/app/entities/api/journal/tidy-up").await;
    assert_eq!(status, 200);

    // ID shaped assertions
    let id_items = resp["id_shaped"]["items"]
        .as_array()
        .expect("id_shaped items array");
    let notes_item = id_items
        .iter()
        .find(|item| item["id"] == "notes_v2.md")
        .expect("notes_v2.md id item");
    assert_eq!(notes_item["folder"], "folder-ada");

    let docs_item = id_items
        .iter()
        .find(|item| item["id"] == "docs/plan")
        .expect("docs/plan id item");
    assert_eq!(docs_item["folder"], "notes_v2.md");

    let id_members = resp["id_shaped"]["members"]
        .as_array()
        .expect("id_shaped members array");
    let id_member_strings: Vec<&str> = id_members.iter().map(|m| m.as_str().unwrap()).collect();
    assert!(id_member_strings.contains(&"notes_v2.md"));
    assert!(id_member_strings.contains(&"docs/plan"));
    assert!(!id_member_strings.contains(&"folder-ada"));

    // Duplicates assertions
    let dup_items = resp["duplicates"]["items"]
        .as_array()
        .expect("duplicates items array");
    assert_eq!(dup_items.len(), 1);
    let dup_item = &dup_items[0];
    assert_eq!(dup_item["pair"], json!(["src_slug", "tgt_slug"]));
    assert_eq!(dup_item["folders"], json!(["source-folder", "tgt_slug"]));
    // As they are named now, whatever the suggestion was saved with.
    assert_eq!(dup_item["names"], json!(["Source", "Target"]));
    assert_eq!(
        dup_item["rows"],
        json!([
            {
                "facet": "work",
                "source_slug": "src_slug",
                "target_slug": "tgt_slug",
            },
            {
                "facet": "home",
                "source_slug": "src_slug",
                "target_slug": "tgt_slug",
            }
        ])
    );

    let dup_members = resp["duplicates"]["members"]
        .as_array()
        .expect("duplicates members array");
    assert_eq!(dup_members.len(), 1);
    let dup_member = &dup_members[0];
    assert_eq!(dup_member["names"], json!(["Source", "Target"]));
    assert_eq!(
        dup_member["rows"],
        json!([
            {
                "facet": "work",
                "source_slug": "src_slug",
                "target_slug": "tgt_slug",
            },
            {
                "facet": "home",
                "source_slug": "src_slug",
                "target_slug": "tgt_slug",
            }
        ])
    );
}

fn queued_keys(root: &Path) -> Vec<String> {
    solstone_core_indexer_store::todo::inspect(root)
        .map(|status| status.keys)
        .unwrap_or_default()
}

fn seed_linked_facets(root: &Path) {
    for facet in ["work", "personal", "other"] {
        write(
            root,
            &format!("facets/{facet}/facet.json"),
            json!({"title": facet}),
        );
    }
    seed_entity(root, "a", "Alice");
    seed_facet_entity(root, "work", "a");
    seed_facet_entity(root, "personal", "a");
}

#[tokio::test]
async fn hiding_an_entity_queues_the_detections_of_each_facet_it_is_linked_in() {
    let j = Journal::new();
    seed_linked_facets(j.path());
    let (status, _) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/block",
        json!({}),
    )
    .await;
    assert_eq!(status, 200);
    let keys = queued_keys(j.path());
    assert!(
        keys.contains(&"facets/work/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        keys.contains(&"facets/personal/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        !keys.contains(&"facets/other/entities".to_owned()),
        "{keys:?}"
    );
}

#[tokio::test]
async fn a_refused_unhide_still_queues_the_entitys_facets() {
    let j = Journal::new();
    seed_linked_facets(j.path());
    let (status, _) = post(
        j.path(),
        "/app/entities/api/journal/entity/a/unblock",
        json!({}),
    )
    .await;
    assert_ne!(status, 200);
    let keys = queued_keys(j.path());
    assert!(
        keys.contains(&"facets/work/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        keys.contains(&"facets/personal/entities".to_owned()),
        "{keys:?}"
    );
}

#[tokio::test]
async fn a_set_hide_and_its_undo_queue_the_facets_they_reach() {
    let j = Journal::new();
    seed_linked_facets(j.path());
    let (status, _) = post(
        j.path(),
        "/app/entities/api/journal/block",
        json!({"operation":"op-hide-set-1","ids":["a"]}),
    )
    .await;
    assert_eq!(status, 200);
    let keys = queued_keys(j.path());
    assert!(
        keys.contains(&"facets/work/entities".to_owned()),
        "{keys:?}"
    );
    assert!(
        !keys.contains(&"facets/other/entities".to_owned()),
        "{keys:?}"
    );

    let j = Journal::new();
    seed_linked_facets(j.path());
    let (status, _) = post(
        j.path(),
        "/app/entities/api/journal/unblock",
        json!({"operation":"op-hide-set-1","limit":10}),
    )
    .await;
    assert_eq!(status, 200);
    let keys = queued_keys(j.path());
    for facet in ["work", "personal", "other"] {
        assert!(
            keys.contains(&format!("facets/{facet}/entities")),
            "{keys:?}"
        );
    }
}

fn seed_moments(root: &Path, facet: &str, relationship_dir: &str, rows: &[(u64, &str, &str)]) {
    let contents = rows
        .iter()
        .map(|(id, content, day)| {
            json!({"id": id, "content": content, "source_day": day}).to_string() + "\n"
        })
        .collect::<String>();
    write_raw(
        root,
        &format!("facets/{facet}/entities/{relationship_dir}/observations.jsonl"),
        contents.as_bytes(),
    );
}

fn moment_keys(body: &Value) -> Vec<(String, u64)> {
    body["items"]
        .as_array()
        .expect("moment items")
        .iter()
        .map(|item| {
            (
                item["facet"].as_str().expect("facet").to_owned(),
                item["id"].as_u64().expect("id"),
            )
        })
        .collect()
}

#[tokio::test]
async fn journal_moments_gather_every_facet_newest_day_first_in_pages() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "ada", "Ada");
    write(
        root,
        "facets/work/facet.json",
        json!({"title":"Work","color":"#2f6fdd"}),
    );
    write(root, "facets/home/facet.json", json!({"title":"Home"}));
    seed_facet_entity(root, "work", "ada");
    seed_facet_entity(root, "home", "ada");
    seed_moments(
        root,
        "work",
        "ada",
        &[
            (1, "met at the lab", "20260105"),
            (2, "first call", "20260103"),
        ],
    );
    seed_moments(root, "home", "ada", &[(1, "came to dinner", "20260104")]);

    let (status, body) = call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["total"], 3);
    assert_eq!(body["has_more"], false);
    assert_eq!(
        moment_keys(&body),
        [
            ("work".to_owned(), 1),
            ("home".to_owned(), 1),
            ("work".to_owned(), 2)
        ]
    );
    let first = &body["items"][0];
    assert_eq!(first["facet_title"], "Work");
    assert_eq!(first["facet_color"], "#2f6fdd");
    assert_eq!(first["source_day"], "20260105");
    assert_eq!(first["content"], "met at the lab");

    let (status, page) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?offset=1&limit=1",
    )
    .await;
    assert_eq!(status, 200, "{page}");
    assert_eq!(page["total"], 3);
    assert_eq!(page["has_more"], true);
    assert_eq!(moment_keys(&page), [("home".to_owned(), 1)]);

    let (status, refused) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?limit=201",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(refused["reason_code"], "invalid_request_value");
    let (status, refused) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?offset=-1",
    )
    .await;
    assert_eq!(status, 400);
    assert_eq!(refused["reason_code"], "invalid_request_value");
}

#[tokio::test]
async fn journal_moments_leave_out_muted_and_detached_facets_and_hidden_entities() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "ada", "Ada");
    write(root, "facets/work/facet.json", json!({"title":"Work"}));
    write(
        root,
        "facets/quiet/facet.json",
        json!({"title":"Quiet","muted":true}),
    );
    write(root, "facets/old/facet.json", json!({"title":"Old"}));
    seed_facet_entity(root, "work", "ada");
    seed_facet_entity(root, "quiet", "ada");
    write(
        root,
        "facets/old/entities/ada/entity.json",
        json!({"entity_id":"ada","detached":true}),
    );
    // A facet with no declaration isn't one the view lists.
    seed_facet_entity(root, "undeclared", "ada");
    for facet in ["work", "quiet", "old", "undeclared"] {
        seed_moments(root, facet, "ada", &[(1, "a moment", "20260105")]);
    }

    let (status, body) = call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(moment_keys(&body), [("work".to_owned(), 1)]);
    assert_eq!(body["total"], 1);

    write(
        root,
        "entities/ada/entity.json",
        json!({"id":"ada","name":"Ada","type":"Person","blocked":true}),
    );
    let (status, body) = call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["total"], 0);
    assert!(
        moment_keys(&body).is_empty(),
        "a hidden entity shows no moments"
    );

    let (status, body) = call(root, "/app/entities/api/journal/entity/nobody/observations").await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["reason_code"], "entity_not_found");
}

#[tokio::test]
async fn journal_entity_notes_count_leaves_out_muted_facets_as_its_moments_do() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "ada", "Ada");
    write(root, "facets/work/facet.json", json!({"title":"Work"}));
    write(
        root,
        "facets/quiet/facet.json",
        json!({"title":"Quiet","muted":true}),
    );
    seed_facet_entity(root, "work", "ada");
    seed_facet_entity(root, "quiet", "ada");
    seed_moments(root, "work", "ada", &[(1, "a moment", "20260105")]);
    seed_moments(
        root,
        "quiet",
        "ada",
        &[(1, "a quiet one", "20260104"), (2, "another", "20260103")],
    );

    let (status, moments) = call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{moments}");
    let (status, body) = call(root, "/app/entities/api/journal/entity/ada").await;
    assert_eq!(status, 200, "{body}");
    let entity = &body["entity"];
    assert_eq!(entity["total_observation_count"], moments["total"]);
    let facets = entity["facets"].as_array().expect("facets");
    let facet = |name: &str| {
        facets
            .iter()
            .find(|facet| facet["name"] == name)
            .unwrap_or_else(|| panic!("{name} is on the record"))
    };
    assert_eq!(facet("quiet")["muted"], true, "the muted facet is marked");
    assert!(facet("work").get("muted").is_none());
}

#[tokio::test]
async fn move_route_accepts_entity_id_and_leave_detached_guard() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title":"Work"}));
    write(root, "facets/home/facet.json", json!({"title":"Home"}));
    seed_entity(root, "alex", "Alex");
    seed_facet_entity(root, "work", "alex");
    seed_moments(root, "work", "alex", &[(1, "family dinner", "20260105")]);

    let (status, body) = post(
        root,
        "/app/entities/api/move",
        json!({
            "entity_id": "alex",
            "from_facet": "work",
            "to_facet": "home",
            "merge": true,
            "leave_detached": true
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["success"], true);
    assert_eq!(body["entity_id"], "alex");
    assert_eq!(body["left_detached"], true);

    let source_link: Value = serde_json::from_str(
        &fs::read_to_string(root.join("facets/work/entities/alex/entity.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(source_link["detached"], true);
    assert!(
        !root
            .join("facets/work/entities/alex/observations.jsonl")
            .exists()
    );

    let (status, obs) = call(root, "/app/entities/api/journal/entity/alex/observations").await;
    assert_eq!(status, 200, "{obs}");
    assert_eq!(obs["total"], 1);
    assert_eq!(obs["items"][0]["facet"], "home");
}

#[tokio::test]
async fn owner_observation_curation_routes_edit_hide_unhide_move_and_update_clue_facet() {
    let j = Journal::new();
    let root = j.path();
    write(root, "facets/work/facet.json", json!({"title":"Work"}));
    write(root, "facets/home/facet.json", json!({"title":"Home"}));
    seed_entity(root, "ada", "Ada");
    seed_facet_entity(root, "work", "ada");
    seed_moments(root, "work", "ada", &[(1, "original note", "20260105")]);

    // 1. Journal entity route reports clue_facet = "work" and active_facet_count = 2.
    let (status, entity_resp) = call(root, "/app/entities/api/journal/entity/ada").await;
    assert_eq!(status, 200, "{entity_resp}");
    assert_eq!(entity_resp["entity"]["clue_facet"], "work");
    assert_eq!(entity_resp["entity"]["active_facet_count"], 2);

    // 2. PATCH edits the note as owner and records prior wording in history.
    let mut patch_req = Request::patch("/app/entities/api/work/entity/ada/observations/1")
        .header("content-type", "application/json")
        .body(Body::from(json!({"content": "updated note"}).to_string()))
        .unwrap();
    patch_req.extensions_mut().insert(AccessBasis::Localhost);
    let patch_resp = crate::router(root).oneshot(patch_req).await.unwrap();
    assert_eq!(patch_resp.status().as_u16(), 200);
    let patch_body: Value =
        serde_json::from_slice(&to_bytes(patch_resp.into_body(), usize::MAX).await.unwrap())
            .unwrap();
    assert_eq!(patch_body["observation"]["content"], "updated note");
    assert_eq!(patch_body["observation"]["by"], "owner");
    assert_eq!(patch_body["observation"]["edited"], true);

    // 3. POST /hide hides the note; ?include_hidden=true returns it; /unhide restores it.
    let (status, hide_body) = post(
        root,
        "/app/entities/api/work/entity/ada/observations/1/hide",
        json!({}),
    )
    .await;
    assert_eq!(status, 200, "{hide_body}");
    assert_eq!(hide_body["hidden"], true);

    let (status, with_hidden) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?include_hidden=true",
    )
    .await;
    assert_eq!(status, 200, "{with_hidden}");
    assert_eq!(with_hidden["total"], 0);
    assert_eq!(with_hidden["hidden_count"], 1);
    assert_eq!(with_hidden["hidden_items"][0]["content"], "updated note");

    let (status, unhide_body) = post(
        root,
        "/app/entities/api/work/entity/ada/observations/1/unhide",
        json!({}),
    )
    .await;
    assert_eq!(status, 200, "{unhide_body}");
    assert_eq!(unhide_body["hidden"], false);

    // 4. POST /move moves the note to home, attaching ada there and flipping clue_facet to "home".
    let (status, move_body) = post(
        root,
        "/app/entities/api/work/entity/ada/observations/1/move",
        json!({"to_facet": "home"}),
    )
    .await;
    assert_eq!(status, 200, "{move_body}");
    assert_eq!(move_body["moved_from"], "work");
    assert_eq!(move_body["moved_to"], "home");
    assert_eq!(move_body["attached_to_destination"], true);

    let (status, after_obs) = call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{after_obs}");
    assert_eq!(after_obs["total"], 1);
    assert_eq!(after_obs["items"][0]["facet"], "home");
    assert_eq!(after_obs["items"][0]["content"], "updated note");

    // 5. The moved note is not hidden: the hidden list leaves it out, and
    //    restoring the source row is refused, so it never lives in both facets.
    let (status, moved_hidden) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?include_hidden=true",
    )
    .await;
    assert_eq!(status, 200, "{moved_hidden}");
    assert_eq!(moved_hidden["total"], 1);
    assert_eq!(moved_hidden["hidden_count"], 0, "{moved_hidden}");

    let (status, restore_moved) = post(
        root,
        "/app/entities/api/work/entity/ada/observations/1/unhide",
        json!({}),
    )
    .await;
    assert_eq!(status, 404, "{restore_moved}");

    let (status, still_once) =
        call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{still_once}");
    assert_eq!(still_once["total"], 1, "{still_once}");
    assert_eq!(still_once["items"][0]["facet"], "home");

    let (status, after_entity) = call(root, "/app/entities/api/journal/entity/ada").await;
    assert_eq!(status, 200, "{after_entity}");
    assert_eq!(after_entity["entity"]["clue_facet"], "home");
}

#[tokio::test]
async fn journal_moments_report_full_store_facet_counts_and_filter_server_side() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "ada", "Ada");
    write(
        root,
        "facets/zeta/facet.json",
        json!({"title":"zeta","color":"#111111"}),
    );
    write(
        root,
        "facets/beta/facet.json",
        json!({"title":"Alpha","color":"#222222"}),
    );
    write(
        root,
        "facets/alpha/facet.json",
        json!({"title":"alpha","color":"#333333"}),
    );
    write(
        root,
        "facets/retired_only/facet.json",
        json!({"title":"Retired","color":"#444444"}),
    );
    write(
        root,
        "facets/muted/facet.json",
        json!({"title":"Muted","color":"#555555","muted":true}),
    );
    write(
        root,
        "facets/detached/facet.json",
        json!({"title":"Detached","color":"#666666"}),
    );
    for facet in ["zeta", "beta", "alpha", "retired_only", "muted"] {
        seed_facet_entity(root, facet, "ada");
    }
    write(
        root,
        "facets/detached/entities/ada/entity.json",
        json!({"entity_id":"ada","detached":true}),
    );
    seed_facet_entity(root, "undeclared", "ada");

    seed_moments(
        root,
        "zeta",
        "ada",
        &[
            (1, "zeta newest", "20260110"),
            (2, "zeta older", "20260108"),
        ],
    );
    seed_moments(root, "beta", "ada", &[(1, "beta note", "20260109")]);
    seed_moments(root, "alpha", "ada", &[(1, "alpha note", "20260107")]);
    seed_moments(
        root,
        "retired_only",
        "ada",
        &[(1, "hidden note", "20260106")],
    );
    seed_moments(root, "muted", "ada", &[(1, "muted note", "20260111")]);
    seed_moments(root, "detached", "ada", &[(1, "detached note", "20260111")]);
    seed_moments(
        root,
        "undeclared",
        "ada",
        &[(1, "undeclared note", "20260111")],
    );

    let (status, _) = post(
        root,
        "/app/entities/api/retired_only/entity/ada/observations/1/hide",
        json!({}),
    )
    .await;
    assert_eq!(status, 200);

    // limit=1 still reports full-store facet_counts and all_count, ordered by
    // count DESC, case-insensitive title ASC, facet slug ASC.
    let (status, body) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?limit=1",
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["total"], 4);
    assert_eq!(body["all_count"], 4);
    assert_eq!(body["has_more"], true);
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    assert_eq!(
        body["facet_counts"],
        json!([
            {"facet":"zeta","title":"zeta","color":"#111111","count":2},
            {"facet":"alpha","title":"alpha","color":"#333333","count":1},
            {"facet":"beta","title":"Alpha","color":"#222222","count":1}
        ])
    );

    // Single-facet filtering pages cleanly against that facet's total while
    // keeping all_count and facet_counts intact.
    let (status, page0) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?facet=%20zeta%20&offset=0&limit=1",
    )
    .await;
    assert_eq!(status, 200, "{page0}");
    assert_eq!(page0["total"], 2);
    assert_eq!(page0["all_count"], 4);
    assert_eq!(page0["has_more"], true);
    assert_eq!(moment_keys(&page0), [("zeta".to_owned(), 1)]);
    assert_eq!(page0["facet_counts"].as_array().unwrap().len(), 3);

    let (status, page1) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?facet=zeta&offset=1&limit=1",
    )
    .await;
    assert_eq!(status, 200, "{page1}");
    assert_eq!(page1["total"], 2);
    assert_eq!(page1["has_more"], false);
    assert_eq!(moment_keys(&page1), [("zeta".to_owned(), 2)]);

    // Empty and "all" facet parameters behave identically to unfiltered all view.
    for query in ["facet=", "facet=all", "facet=ALL"] {
        let (status, all_resp) = call(
            root,
            &format!("/app/entities/api/journal/entity/ada/observations?{query}"),
        )
        .await;
        assert_eq!(status, 200, "{query}: {all_resp}");
        assert_eq!(all_resp["total"], 4, "{query}");
        assert_eq!(all_resp["all_count"], 4, "{query}");
    }

    // Muted, detached, retired-only, or unknown facet filter returns 200 empty
    // items with accurate active all_count, facet_counts, and hidden_items.
    for ignored in ["muted", "detached", "retired_only", "unknown"] {
        let (status, empty) = call(
            root,
            &format!(
                "/app/entities/api/journal/entity/ada/observations?facet={ignored}&include_hidden=true"
            ),
        )
        .await;
        assert_eq!(status, 200, "{ignored}: {empty}");
        assert_eq!(empty["total"], 0, "{ignored}");
        assert_eq!(empty["has_more"], false, "{ignored}");
        assert!(empty["items"].as_array().unwrap().is_empty(), "{ignored}");
        assert_eq!(empty["all_count"], 4, "{ignored}");
        assert_eq!(
            empty["facet_counts"].as_array().unwrap().len(),
            3,
            "{ignored}"
        );
        assert_eq!(empty["hidden_count"], 1, "{ignored}");
        assert_eq!(
            empty["hidden_items"][0]["facet"], "retired_only",
            "{ignored}"
        );
    }

    // Hidden entity returns empty counts and facet_counts.
    write(
        root,
        "entities/ada/entity.json",
        json!({"id":"ada","name":"Ada","type":"Person","blocked":true}),
    );
    let (_, hidden) = call(root, "/app/entities/api/journal/summary?hidden=only").await;
    assert_eq!(hidden["items"][0]["total_observation_count"], 0);
    let (_, detail) = call(root, "/app/entities/api/journal/entity/ada").await;
    assert_eq!(detail["entity"]["total_observation_count"], 0);
    let (status, hidden_entity) =
        call(root, "/app/entities/api/journal/entity/ada/observations").await;
    assert_eq!(status, 200, "{hidden_entity}");
    assert_eq!(hidden_entity["total"], 0);
    assert_eq!(hidden_entity["all_count"], 0);
    assert_eq!(hidden_entity["facet_counts"], json!([]));
    assert_eq!(hidden_entity["has_more"], false);
}

#[tokio::test]
async fn journal_moments_fold_cross_facet_duplicates_in_all_view_only_and_page_after_folding() {
    let j = Journal::new();
    let root = j.path();
    seed_entity(root, "ada", "Ada");
    write(
        root,
        "facets/work/facet.json",
        json!({"title":"Work","color":"#2f6fdd"}),
    );
    write(
        root,
        "facets/home/facet.json",
        json!({"title":"Home","color":"#3a7a42"}),
    );
    seed_facet_entity(root, "work", "ada");
    seed_facet_entity(root, "home", "ada");

    // Seed cross-facet duplicate differing in case, whitespace, and trailing
    // punctuation; older home copy is edited while newer work copy is unedited;
    // plus a same-facet duplicate in work and two punctuation-only rows.
    fs::write(
        root.join("facets/work/entities/ada/observations.jsonl"),
        [
            json!({"id":1,"content":"Newest single work note","observed_at":1700000005,"source_day":"20260110"}),
            json!({"id":2,"content":"Prefers async.","observed_at":1700000004,"source_day":"20260109"}),
            json!({"id":3,"content":"Same facet repeat","observed_at":1700000003,"source_day":"20260107"}),
            json!({"id":4,"content":"Same facet repeat","observed_at":1700000002,"source_day":"20260106"}),
            json!({"id":5,"content":"...","observed_at":1700000001,"source_day":"20260105"}),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
            + "\n",
    )
    .unwrap();
    fs::write(
        root.join("facets/home/entities/ada/observations.jsonl"),
        [
            json!({
                "id":1,
                "content":"  prefers   async! ",
                "observed_at":1700000000,
                "source_day":"20260104",
                "by":"owner",
                "history":[{"content":"old","observed_at":1699999999,"source_day":"20260103"}]
            }),
            json!({"id":2,"content":"...","observed_at":1699999998,"source_day":"20260102"}),
        ]
        .iter()
        .map(Value::to_string)
        .collect::<Vec<_>>()
        .join("\n")
            + "\n",
    )
    .unwrap();

    for (url, path) in [
        ("/app/entities/api/journal/summary", "/items/0"),
        ("/app/entities/api/journal/entity/ada", "/entity"),
    ] {
        let (status, page) = call(root, url).await;
        assert_eq!(status, 200, "{page}");
        assert_eq!(page.pointer(path).unwrap()["total_observation_count"], 6);
    }

    // 7 raw rows -> 6 folded groups (only "Prefers async." / "  prefers   async! " folds).
    // Paging at offset=1&limit=1 slices AFTER folding so the folded item lands at index 1.
    let (status, paged) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?offset=1&limit=1",
    )
    .await;
    assert_eq!(status, 200, "{paged}");
    assert_eq!(paged["total"], 6);
    assert_eq!(paged["all_count"], 6);
    assert_eq!(paged["has_more"], true);
    assert_eq!(
        paged["facet_counts"],
        json!([
            {"facet":"work","title":"Work","color":"#2f6fdd","count":5},
            {"facet":"home","title":"Home","color":"#3a7a42","count":2}
        ])
    );

    let folded = &paged["items"][0];
    assert_eq!(folded["facet"], "work");
    assert_eq!(folded["id"], 2);
    assert_eq!(folded["content"], "Prefers async.");
    assert_eq!(folded["source_day"], "20260109");
    assert_eq!(
        folded["edited"], true,
        "edited ORs across older edited copy"
    );
    let copies = folded["copies"]
        .as_array()
        .expect("folded row carries copies");
    assert_eq!(copies.len(), 2);
    assert_eq!(copies[0]["facet"], "work");
    assert_eq!(copies[0]["id"], 2);
    assert_eq!(copies[0]["edited"], false);
    assert_eq!(copies[1]["facet"], "home");
    assert_eq!(copies[1]["id"], 1);
    assert_eq!(copies[1]["source_day"], "20260104");
    assert_eq!(copies[1]["edited"], true);

    // Full all-view read verifies single-facet items omit copies, same-facet repeats stay
    // distinct, and empty normalized texts ("...") do not fold across facets.
    let (status, all_items) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?facet=all",
    )
    .await;
    assert_eq!(status, 200, "{all_items}");
    let items = all_items["items"].as_array().unwrap();
    assert_eq!(items.len(), 6);
    assert!(
        items[0].get("copies").is_none(),
        "single-facet row omits copies"
    );
    assert!(
        items[1].get("copies").is_some(),
        "cross-facet duplicate folds"
    );
    assert_eq!(items[2]["content"], "Same facet repeat");
    assert!(items[2].get("copies").is_none());
    assert_eq!(items[3]["content"], "Same facet repeat");
    assert!(items[3].get("copies").is_none());
    assert_eq!(items[4]["content"], "...");
    assert!(
        items[4].get("copies").is_none(),
        "empty normalized text never folds"
    );
    assert_eq!(items[5]["content"], "...");
    assert!(items[5].get("copies").is_none());

    // Single-facet view returns unfolded rows for home with home's raw count (2)
    // while keeping folded all_count (6).
    let (status, home_only) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?facet=home",
    )
    .await;
    assert_eq!(status, 200, "{home_only}");
    assert_eq!(home_only["total"], 2);
    assert_eq!(home_only["all_count"], 6);
    assert_eq!(home_only["has_more"], false);
    let home_items = home_only["items"].as_array().unwrap();
    assert_eq!(home_items.len(), 2);
    assert!(home_items.iter().all(|item| item.get("copies").is_none()));
    assert_eq!(home_items[0]["id"], 1);
    assert_eq!(home_items[0]["facet"], "home");

    // A copy in a third facet must not collapse the two repeats in work.
    write(root, "facets/club/facet.json", json!({"title":"Club"}));
    seed_facet_entity(root, "club", "ada");
    let file = root.join("facets/club/entities/ada/observations.jsonl");
    fs::write(
        &file,
        json!({"id":1,"content":"same facet repeat!","observed_at":1700000000}).to_string(),
    )
    .unwrap();
    let (_, list) = call(root, "/app/entities/api/journal/summary").await;
    let (_, page) = call(root, "/app/entities/api/journal/entity/ada").await;
    let (_, notes) = call(
        root,
        "/app/entities/api/journal/entity/ada/observations?facet=work",
    )
    .await;
    assert_eq!(list["items"][0]["total_observation_count"], 6);
    assert_eq!(page["entity"]["total_observation_count"], 6);
    assert_eq!(notes["all_count"], 6);
    assert_eq!(notes["total"], 5);

    fs::write(file, [0xff]).unwrap();
    let (_, list) = call(root, "/app/entities/api/journal/summary").await;
    let (_, page) = call(root, "/app/entities/api/journal/entity/ada").await;
    assert_eq!(
        list["items"][0].get("total_observation_count"),
        Some(&Value::Null)
    );
    assert_eq!(
        page["entity"].get("total_observation_count"),
        Some(&Value::Null)
    );
    write(
        root,
        "facets/club/facet.json",
        json!({"title":"Club","muted":true}),
    );
    let (_, list) = call(root, "/app/entities/api/journal/summary").await;
    assert_eq!(list["items"][0]["total_observation_count"], 6);
}

#[tokio::test]
async fn journal_entity_route_surfaces_looks_like_id_voice_count_and_hydrated_voice_samples() {
    let journal = Journal::new();
    let root = journal.path();

    // 1. ID-like entity with 0 notes sets looks_like_id = true.
    solstone_core_entity::save_entity_identity(
        root,
        "tkt_8f3a2c",
        &json!({ "id": "tkt_8f3a2c", "name": "tkt_8f3a2c", "type": "Project" }),
        None,
    )
    .unwrap();
    let (status, id_payload) = call(root, "/app/entities/api/journal/entity/tkt_8f3a2c").await;
    assert_eq!(status, 200, "{id_payload}");
    assert_eq!(id_payload["looks_like_id"], true);
    assert_eq!(id_payload["voice_sample_count"], 0);
    assert_eq!(id_payload["open_merge_suggestions"], json!([]));

    // 2. Person with saved voiceprints + segment audio + transcript reports count
    //    on detail and hydrates audio_url/text/offset_s/end_s when ?hydrate=1.
    solstone_core_entity::save_entity_identity(
        root,
        "maya",
        &json!({ "id": "maya", "name": "Maya Chen", "type": "Person" }),
        None,
    )
    .unwrap();
    let encoder = solstone_core_entity::EncoderIdentity {
        id: "test-enc".to_owned(),
        sha256: "a".repeat(64),
        width: 256,
    };
    let sample_meta = json!({
        "day": "20261120",
        "stream_layout": "named",
        "stream": "watch",
        "segment_key": "085000_120",
        "source": "audio",
        "sentence_id": 1,
    });
    let sample_meta_2 = json!({
        "day": "20261120",
        "stream_layout": "named",
        "stream": "watch",
        "segment_key": "085000_120",
        "source": "audio",
        "sentence_id": 2,
    });
    let mut emb1 = vec![0.0f32; 256];
    emb1[0] = 1.0;
    let mut emb2 = vec![0.0f32; 256];
    emb2[1] = 1.0;
    solstone_core_entity::save_voiceprints_batch(
        root,
        "maya",
        &[
            solstone_core_entity::VoiceprintItem {
                embedding: emb1,
                metadata: sample_meta,
            },
            solstone_core_entity::VoiceprintItem {
                embedding: emb2,
                metadata: sample_meta_2,
            },
        ],
        &encoder,
    )
    .unwrap();
    let seg_dir = root.join("chronicle/20261120/watch/085000_120");
    fs::create_dir_all(&seg_dir).unwrap();
    fs::write(seg_dir.join("audio.flac"), b"audio-bytes").unwrap();
    fs::write(
        seg_dir.join("audio.jsonl"),
        concat!(
            "{\"created_at\": 1}\n",
            "{\"sentence_id\": 1, \"text\": \"hello from the watch\", \"timing\": {\"start\": 2.0, \"end\": 5.5}}\n",
            "{\"sentence_id\": 2, \"text\": \"second sentence\", \"timing\": {\"start\": 6.0, \"end\": 8.0}}\n",
        ),
    )
    .unwrap();

    let (status, maya_payload) = call(root, "/app/entities/api/journal/entity/maya").await;
    assert_eq!(status, 200, "{maya_payload}");
    assert_eq!(maya_payload["looks_like_id"], false);
    assert_eq!(maya_payload["voice_sample_count"], 2);

    // Default unhydrated voice-samples stays lean without audio_url/text.
    let (status, plain) = call(root, "/app/entities/api/journal/entity/maya/voice-samples").await;
    assert_eq!(status, 200, "{plain}");
    assert_eq!(plain["total"], 2);
    assert!(plain["items"][0].get("audio_url").is_none());
    assert!(plain["items"][0].get("text").is_none());

    // Hydrated with limit=1 returns playback fields and next cursor.
    let (status, hydrated) = call(
        root,
        "/app/entities/api/journal/entity/maya/voice-samples?hydrate=1&limit=1",
    )
    .await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(hydrated["total"], 2);
    assert_eq!(hydrated["cursor"], 1);
    assert_eq!(hydrated["items"].as_array().unwrap().len(), 1);
    assert_eq!(hydrated["items"][0]["removed"], false);
    assert_eq!(
        hydrated["items"][0]["audio_url"],
        "/app/speakers/api/serve_audio/20261120/watch/085000_120/audio.flac"
    );
    assert_eq!(hydrated["items"][0]["text"], "second sentence");
    assert_eq!(hydrated["items"][0]["offset_s"], 6.0);
    assert_eq!(hydrated["items"][0]["end_s"], 8.0);
    assert_eq!(hydrated["items"][0]["duration_s"], 2.0);
}

#[tokio::test]
async fn a_linkedin_connection_is_shown_apart_and_can_be_someone_else() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice Orr");
    let page = "/app/entities/api/journal/entity/a";
    let route = "/app/entities/api/journal/entity/a/linkedin";
    let (_, before) = call(j.path(), page).await;
    assert_eq!(call(j.path(), route).await.1["connection"], json!(null));
    let segment = "chronicle/20230105/import.linkedin/120000_299/connections.jsonl";
    write(
        j.path(),
        segment,
        json!({"first":"Alice","last":"Orr","link":"https://www.linkedin.com/in/alice-orr",
            "day":"20230105","company":"Fen & Co","title":"Editor","exported":"20261203"}),
    );
    let (status, shown) = call(j.path(), route).await;
    assert_eq!(status, 200);
    assert_eq!(
        shown["connection"],
        json!({"connected":"20230105","title":"Editor","company":"Fen & Co","exported":"20261203",
            "day":"20230105","stream":"import.linkedin","segment":"120000_299"})
    );
    // It is nobody's note: the person's own page and record are as they were.
    assert_eq!(call(j.path(), page).await.1, before);

    let (_, gone) = post(j.path(), route, json!({"not_them": true})).await;
    assert_eq!(gone["connection"], json!(null));
    let (_, back) = post(j.path(), route, json!({"not_them": false})).await;
    assert_eq!(back, shown);
}

#[tokio::test]
async fn journal_list_and_detail_share_projection_edge_cases() {
    let journal = Journal::new();
    let root = journal.path();
    let ent = |d, id, name, day: &str, blk: Value| {
        let mut obj = json!({"id": id, "name": name, "type": "Person"});
        if !day.is_empty() {
            obj["last_seen"] = json!(day);
        }
        if !blk.is_null() {
            obj["blocked"] = blk;
        }
        write(root, &format!("entities/{d}/entity.json"), obj);
    };
    let lnk = |f, r, id, day: &str, det: bool| {
        let mut obj = json!({"entity_id": id});
        if !day.is_empty() {
            obj["last_seen"] = json!(day);
        }
        if det {
            obj["detached"] = json!(true);
        }
        write(root, &format!("facets/{f}/entities/{r}/entity.json"), obj);
    };
    let obs = |f, r, rows| seed_moments(root, f, r, rows);
    for (f, muted) in [
        ("alpha", false),
        ("beta", false),
        ("gamma", false),
        ("quiet", true),
    ] {
        let body = json!({"title": f, "muted": muted});
        write(root, &format!("facets/{f}/facet.json"), body);
    }
    write_raw(root, "facets/bad_decl/facet.json", b"{");

    // `a_win` < `z_lose` lexically so `a_win` wins the shared `shared_p` id.
    ent("a_win", "shared_p", "Winner", "20260101", Value::Null);
    ent(
        "z_lose",
        "shared_p",
        "usr_9f8e7d6c",
        "20260103",
        Value::Null,
    );
    ent("note_p", "note_p", "Note Person", "", Value::Null);
    ent("tkt_7c4a1b", "tkt_7c4a1b", "tkt_7c4a1b", "", Value::Null);
    ent("muted_p", "muted_p", "Muted", "20260101", Value::Null);
    ent("blk_bool", "blk_bool", "BlkB", "20260101", json!(true));
    ent("blk_yes", "blk_yes", "BlkY", "20260101", json!("yes"));
    write_raw(root, "entities/a_win/photo.jpg", b"synthetic");
    let mut emb = vec![0.0f32; 256];
    emb[0] = 1.0;
    let meta = json!({"day":"20260115","stream_layout":"named","stream":"watch","segment_key":"080000_060","source":"audio","sentence_id":1});
    let enc = solstone_core_entity::EncoderIdentity {
        id: "enc".into(),
        sha256: "a".repeat(64),
        width: 256,
    };
    let vp = [solstone_core_entity::VoiceprintItem {
        embedding: emb,
        metadata: meta,
    }];
    solstone_core_entity::save_voiceprints_batch(root, "shared_p", &vp, &enc).unwrap();
    let faces: Vec<_> = (0..5usize)
        .map(|i| {
            use solstone_core_entity::faceprints as fp;
            let mut e = vec![0.0f32; 128];
            (e[0], e[i + 1]) = (0.8, 0.6);
            let key = fp::FaceKey {
                day: "20260115".into(),
                stream: "screen".into(),
                stream_layout: "named".into(),
                segment_key: format!("{i:06}_300"),
                source_name: "screen.webm".into(),
                frame_id: i as u64,
                face_idx: 0,
            };
            let crop = format!(
                "{}-crops/{i}-0.jpg",
                fp::accumulation::source_prefix("screen.webm")
            );
            let path = fp::crop_path(root, &key, &crop).unwrap();
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, b"synthetic").unwrap();
            fp::Face {
                embedding: e,
                metadata: fp::Metadata {
                    schema_version: 1,
                    key,
                    activities: BTreeSet::new(),
                    source: fp::Source::Anchored,
                    label_text: None,
                    quality: i as f32 / 10.0,
                    det_score: 1.0,
                    face_w: 100.0,
                    category: "meeting".into(),
                    crop: Some(crop),
                    added_at: "now".into(),
                    rejected: false,
                },
            }
        })
        .collect();
    solstone_core_entity::faceprints::reconcile(
        root,
        &json!(["alpha", "20260115", "meeting"]).to_string(),
        &solstone_core_entity::faceprints::Encoder {
            id: "syn".into(),
            sha256: "0".repeat(64),
            width: 128,
        },
        &std::collections::BTreeMap::from([("shared_p".into(), faces)]),
    )
    .unwrap();
    solstone_core_entity::record_discovered_merge_candidates(
        root,
        "20260115",
        &[solstone_core_entity::DiscoveredMergeCandidate {
            facet: "alpha".into(),
            source: "Winner".into(),
            source_slug: "shared_p".into(),
            target: "Note Person".into(),
            target_slug: "note_p".into(),
            basis: "same-email".into(),
            summary: String::new(),
        }],
    )
    .unwrap();

    lnk("alpha", "shared_link", "shared_p", "20260115", false);
    lnk("alpha", "note_a", "note_p", "20260110", false);
    lnk("beta", "note_b1", "note_p", "20260110", false);
    lnk("beta", "note_b2", "note_p", "", false);
    lnk("gamma", "note_c", "note_p", "20260115", false);
    lnk("alpha", "tkt_7c4a1b", "tkt_7c4a1b", "", false);
    lnk("alpha", "muted_p", "muted_p", "20260105", false);
    lnk("quiet", "muted_p", "muted_p", "20260120", false);
    lnk("quiet", "muted_bad_quiet", "muted_p", "", false);
    lnk("gamma", "muted_p", "muted_p", "20260125", true);
    lnk("beta", "muted_bad_det", "muted_p", "", true);
    lnk("no_decl", "muted_p", "muted_p", "", false);
    lnk("bad_decl", "muted_p", "muted_p", "", false);
    lnk("alpha", "blk_bool", "blk_bool", "20260110", false);
    lnk("beta", "blk_bool", "blk_bool", "20260128", true);
    lnk("alpha", "blk_yes", "blk_yes", "20260112", false);
    lnk("quiet", "blk_yes", "blk_yes", "20260118", false);
    lnk("beta", "blk_yes", "blk_yes", "20260129", true);

    obs("alpha", "shared_link", &[(1, "Winner", "20260115")]);
    obs(
        "alpha",
        "note_a",
        &[(1, "  Shared   note! ", "20260110"), (2, "...", "20260110")],
    );
    obs(
        "beta",
        "note_b1",
        &[
            (1, "Shared note", "20260110"),
            (2, "Only B+C", "20260110"),
            (3, "...", "20260110"),
        ],
    );
    // Empty `source_day` and omitted `last_seen` keep `note_b2` at `last_active_ts: null`.
    obs("beta", "note_b2", &[(1, "Shared note", "")]);
    obs(
        "gamma",
        "note_c",
        &[
            (1, "shared note", "20260115"),
            (2, "  only B+C! ", "20260115"),
        ],
    );
    obs("alpha", "muted_p", &[(1, "a1", "20260105")]);
    obs(
        "quiet",
        "muted_p",
        &[(1, "q1", "20260120"), (2, "q2", "20260120")],
    );
    obs(
        "gamma",
        "muted_p",
        &[
            (1, "g1", "20260125"),
            (2, "g2", "20260125"),
            (3, "g3", "20260125"),
        ],
    );
    obs(
        "alpha",
        "blk_bool",
        &[(1, "b1", "20260110"), (2, "b2", "20260110")],
    );
    obs("beta", "blk_bool", &[(1, "bd1", "20260128")]);
    obs(
        "alpha",
        "blk_yes",
        &[(1, "y1", "20260112"), (2, "y2", "20260112")],
    );
    obs(
        "quiet",
        "blk_yes",
        &[(1, "yq1", "20260118"), (2, "yq2", "20260118")],
    );
    obs(
        "beta",
        "blk_yes",
        &[
            (1, "yd1", "20260129"),
            (2, "yd2", "20260129"),
            (3, "yd3", "20260129"),
            (4, "yd4", "20260129"),
        ],
    );
    write_raw(
        root,
        "facets/alpha/entities/tkt_7c4a1b/observations.jsonl",
        &[0xff],
    );
    write_raw(
        root,
        "facets/quiet/entities/muted_bad_quiet/observations.jsonl",
        &[0xff],
    );
    write_raw(
        root,
        "facets/beta/entities/muted_bad_det/observations.jsonl",
        &[0xff],
    );
    write_raw(root, "entities/bad_json/entity.json", b"{");
    #[cfg(unix)]
    let _escape = {
        let outside = tempfile::tempdir().unwrap();
        let file = outside.path().join("escaped.json");
        fs::write(&file, r#"{"id":"escaped_e","name":"Esc","type":"Person"}"#).unwrap();
        fs::create_dir_all(root.join("entities/escaped_e")).unwrap();
        std::os::unix::fs::symlink(&file, root.join("entities/escaped_e/entity.json")).unwrap();
        outside
    };

    let (status, list_body) = call(root, "/app/entities/api/journal").await;
    assert_eq!(status, 200, "{list_body}");
    let list = list_body["entities"].as_array().unwrap();
    assert!(
        list.iter()
            .all(|r| r["id"] != "bad_json" && r["id"] != "escaped_e")
    );

    let mut details = std::collections::BTreeMap::new();
    let dirs = [
        "a_win",
        "z_lose",
        "note_p",
        "tkt_7c4a1b",
        "muted_p",
        "blk_bool",
        "blk_yes",
    ];
    for dir in dirs {
        let (st, body) = call(root, &format!("/app/entities/api/journal/entity/{dir}")).await;
        assert_eq!(st, 200, "{dir}: {body}");
        let mut shared = body["entity"].clone();
        for key in ["photo_state", "clue_facet", "active_facet_count"] {
            shared.as_object_mut().unwrap().remove(key);
        }
        assert_eq!(&shared, journal_record(list, dir), "{dir}");
        details.insert(dir, body);
    }
    let e = |k| &details[k]["entity"];

    assert_eq!(e("a_win")["entity_id"], "shared_p");
    assert_eq!(e("a_win")["has_photo"], true);
    assert_eq!(e("a_win")["photo_state"], "suggested");
    assert_eq!(e("a_win")["clue_facet"], "alpha");
    assert_eq!(e("a_win")["active_facet_count"], 3);
    assert_eq!(e("a_win")["total_observation_count"], 1);
    assert_eq!(e("a_win")["last_active_day"], "20260115");
    assert_eq!(e("a_win")["facets"][0]["has_voiceprint"], true);
    assert_eq!(details["a_win"]["voice_sample_count"], 1);
    assert_eq!(
        details["a_win"]["open_merge_suggestions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(e("z_lose")["entity_id"], Value::Null);
    assert_eq!(e("z_lose")["facets"], json!([]));
    assert_eq!(e("z_lose")["total_observation_count"], 0);
    assert_eq!(e("z_lose")["last_active_day"], "20260103");
    assert_eq!(e("z_lose")["photo_state"], "none");
    assert_eq!(e("z_lose")["clue_facet"], Value::Null);
    assert_eq!(e("z_lose")["active_facet_count"], 3);
    assert_eq!(details["z_lose"]["voice_sample_count"], 0);
    assert_eq!(details["z_lose"]["looks_like_id"], false);
    assert_eq!(details["z_lose"]["open_merge_suggestions"], json!([]));

    assert_eq!(e("note_p")["total_observation_count"], 5);
    let note_facets = e("note_p")["facets"].as_array().unwrap();
    let order: Vec<_> = note_facets
        .iter()
        .map(|f| f["name"].as_str().unwrap())
        .collect();
    assert_eq!(order, vec!["gamma", "alpha", "beta", "beta"]);
    assert_eq!(note_facets[0]["last_active_day"], "20260115");
    assert_eq!(note_facets[2]["last_active_day"], "20260110");
    assert_eq!(note_facets[3]["last_active_ts"], Value::Null);

    assert_eq!(e("tkt_7c4a1b")["total_observation_count"], Value::Null);
    assert_eq!(
        journal_facet(e("tkt_7c4a1b"), "alpha")["observation_count"],
        Value::Null
    );
    assert_eq!(details["tkt_7c4a1b"]["looks_like_id"], false);
    assert_eq!(e("tkt_7c4a1b")["clue_facet"], "alpha");

    assert_eq!(e("muted_p")["total_observation_count"], 1);
    assert_eq!(e("muted_p")["last_active_day"], "20260120");
    assert_eq!(e("muted_p")["clue_facet"], "alpha");
    assert_eq!(e("muted_p")["active_facet_count"], 3);
    assert_eq!(e("muted_p")["facets"].as_array().unwrap().len(), 5);
    assert_eq!(journal_facet(e("muted_p"), "gamma")["detached"], true);
    assert_eq!(journal_facet(e("muted_p"), "gamma")["observation_count"], 3);
    assert_eq!(journal_facet(e("muted_p"), "beta")["detached"], true);
    assert_eq!(
        journal_facet(e("muted_p"), "beta")["observation_count"],
        Value::Null
    );
    let quiet_links: Vec<_> = e("muted_p")["facets"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|f| f["name"] == "quiet")
        .map(|f| (f["muted"].clone(), f["observation_count"].clone()))
        .collect();
    assert_eq!(
        quiet_links,
        vec![(json!(true), json!(2)), (json!(true), Value::Null)]
    );

    assert_eq!(e("blk_bool")["total_observation_count"], 0);
    assert_eq!(e("blk_bool")["last_active_day"], "20260110");
    assert_eq!(e("blk_bool")["clue_facet"], Value::Null);
    assert_eq!(
        journal_facet(e("blk_bool"), "alpha")["observation_count"],
        2
    );
    assert_eq!(journal_facet(e("blk_bool"), "beta")["observation_count"], 1);

    assert_eq!(e("blk_yes")["blocked"], true);
    assert_eq!(e("blk_yes")["total_observation_count"], 0);
    assert_eq!(e("blk_yes")["last_active_day"], "20260118");
    assert_eq!(e("blk_yes")["clue_facet"], "alpha");
    assert_eq!(e("blk_yes")["active_facet_count"], 3);
    assert_eq!(journal_facet(e("blk_yes"), "beta")["detached"], true);
    assert_eq!(journal_facet(e("blk_yes"), "beta")["observation_count"], 4);

    let bad = call(root, "/app/entities/api/journal/entity/bad_json").await;
    assert_oracle_refusal("detail:bad-json", bad, "entity_not_found", 404);
    let miss = call(root, "/app/entities/api/journal/entity/absent_p").await;
    assert_oracle_refusal("detail:missing", miss, "entity_not_found", 404);
    #[cfg(unix)]
    {
        let esc = call(root, "/app/entities/api/journal/entity/escaped_e").await;
        assert_oracle_refusal("detail:escape", esc, "entity_operation_failed", 500);
    }
}

#[test]
fn journal_list_and_detail_cutoff_and_targeted_reads() {
    use crate::router::{
        LinkReadRecorderGuard, assemble_journal_entity_records, assemble_journal_entity_records_at,
        read_single_journal_entity_payload, read_single_journal_entity_payload_at,
    };
    use solstone_core_entity::test_instrumentation as counters;

    let now: jiff::Timestamp = "2026-09-30T12:00:00Z".parse().unwrap();
    for (tz, is_oct1) in [("Pacific/Kiritimati", true), ("Etc/GMT+12", false)] {
        let j = Journal::new();
        let root = j.path();
        write(
            root,
            "config/journal.json",
            json!({"identity":{"timezone":tz}}),
        );
        write(root, "facets/work/facet.json", json!({"title":"Work"}));
        for (id, name, id_day, rel_day) in [
            ("id_day", "Id Day", "20261001", "20260925"),
            ("rel_day", "Rel Day", "20260920", "20261001"),
            ("obs_day", "Obs Day", "20260920", "20260920"),
            ("det_day", "Det Day", "20260925", "20260925"),
        ] {
            let ent = json!({"id":id,"name":name,"type":"Person","last_seen":id_day});
            write(root, &format!("entities/{id}/entity.json"), ent);
            let rel = json!({"entity_id":id,"last_seen":rel_day});
            write(root, &format!("facets/work/entities/{id}/entity.json"), rel);
        }
        seed_moments(
            root,
            "work",
            "obs_day",
            &[(1, "past", "20260925"), (2, "now", "20261001")],
        );
        seed_search_detected(
            root,
            "work",
            "20261001",
            &[json!({"name":"Det Day","type":"Person"})],
        );
        let list = assemble_journal_entity_records_at(root, now).unwrap();
        let expected = if is_oct1 {
            [
                ("id_day", json!("20261001"), json!("20260925")),
                ("rel_day", json!("20261001"), json!("20261001")),
                ("obs_day", json!("20261001"), json!("20261001")),
                ("det_day", json!("20261001"), json!("20261001")),
            ]
        } else {
            [
                ("id_day", json!("20260925"), json!("20260925")),
                ("rel_day", json!("20260920"), Value::Null),
                ("obs_day", json!("20260920"), json!("20260920")),
                ("det_day", json!("20260925"), json!("20260925")),
            ]
        };
        for (id, want_ent, want_fac) in expected {
            let detail = read_single_journal_entity_payload_at(root, id, now)
                .unwrap()
                .unwrap();
            let list_rec = journal_record(&list, id);
            assert_eq!(list_rec["last_active_day"], want_ent, "{tz}:{id}");
            assert_eq!(detail["entity"]["last_active_day"], want_ent, "{tz}:{id}");
            assert_eq!(
                list_rec["facets"][0]["last_active_day"], want_fac,
                "{tz}:{id}"
            );
            assert_eq!(
                detail["entity"]["facets"][0]["last_active_day"], want_fac,
                "{tz}:{id}"
            );
        }
    }

    let build = |facet_count: usize| {
        let j = Journal::new();
        let root = j.path();
        let win = json!({"id":"target_id","name":"Target","type":"Person"});
        let lose = json!({"id":"target_id","name":"Loser","type":"Person"});
        write(root, "entities/target_a_win/entity.json", win);
        write(root, "entities/target_z_lose/entity.json", lose);
        for i in 0..15 {
            seed_entity(root, &format!("b_{i:02}"), &format!("Bystander {i:02}"));
        }
        for f in 0..facet_count {
            let facet = format!("f_{f:02}");
            write(
                root,
                &format!("facets/{facet}/facet.json"),
                json!({"title":facet}),
            );
            let rel = json!({"entity_id":"target_id"});
            write(
                root,
                &format!("facets/{facet}/entities/target_rel/entity.json"),
                rel,
            );
            seed_moments(root, &facet, "target_rel", &[(1, "target", "20260110")]);
            for i in 0..15 {
                let id = format!("b_{i:02}");
                seed_facet_entity(root, &facet, &id);
                seed_moments(root, &facet, &id, &[(1, "other", "20260110")]);
            }
        }
        j
    };
    let (j1, j10) = (build(1), build(10));
    let recorder = LinkReadRecorderGuard::start();

    counters::reset_test_counters();
    let d1 = read_single_journal_entity_payload(j1.path(), "target_a_win")
        .unwrap()
        .unwrap();
    let l1 = counters::entities_dir_listing_count();
    assert_eq!(d1["entity"]["total_observation_count"], 1);
    assert_eq!(recorder.take(), vec![("f_00".into(), "target_rel".into())]);

    counters::reset_test_counters();
    let d10 = read_single_journal_entity_payload(j10.path(), "target_a_win")
        .unwrap()
        .unwrap();
    let l10 = counters::entities_dir_listing_count();
    let r10 = recorder.take();
    assert_eq!(d10["entity"]["total_observation_count"], 1);
    assert_eq!(r10.len(), 10);
    assert!(r10.iter().all(|(_, rel)| rel == "target_rel"));
    assert_eq!(l10, l1);
    assert!((1..=4).contains(&l1));

    counters::reset_test_counters();
    let loser = read_single_journal_entity_payload(j10.path(), "target_z_lose")
        .unwrap()
        .unwrap();
    assert_eq!(loser["entity"]["entity_id"], Value::Null);
    assert!(recorder.take().is_empty());
    assert_eq!(counters::entities_dir_listing_count(), 1);

    let _ = assemble_journal_entity_records(j10.path()).unwrap();
    assert_eq!(recorder.take().len(), 16 * 10);
}

#[tokio::test]
async fn entity_search_truthy_flags_raw_facets_duplicates_and_outer_errors() {
    let j = Journal::new();
    let root = j.path();
    let lnk = |f, r, id, det: Value| {
        let obj = json!({"entity_id": id, "detached": det});
        write(root, &format!("facets/{f}/entities/{r}/entity.json"), obj);
    };
    for f in ["work", "home", "club", "lab"] {
        write(root, &format!("facets/{f}/facet.json"), json!({"title":f}));
    }
    for (id, blk) in [
        ("b_yes", json!("yes")),
        ("b_num", json!(1)),
        ("ok_zero", json!(0)),
        ("ok_empty", json!("")),
    ] {
        let obj = json!({"id":id,"name":id,"type":"Person","blocked":blk});
        write(root, &format!("entities/{id}/entity.json"), obj);
    }
    seed_search_entity(root, "ada", "Ada", "Person", &[]);
    seed_search_entity(root, "ben", "Ben", "Person", &[]);
    let active = json!({"entity_id":"ada","description":"Active"});
    write(
        root,
        "facets/work/entities/ada_attached/entity.json",
        active,
    );
    lnk("work", "ada_detached", "ada", json!("yes"));
    lnk("home", "ada", "ada", json!(1));
    lnk("club", "ada", "ada", json!([1]));
    lnk("lab", "ada", "ada", json!(0));
    lnk("work", "ben", "ben", json!(""));
    lnk("home", "ben", "ben", Value::Null);
    lnk("club", "ben", "ben", json!(false));
    lnk("raw_only", "ada", "ada", json!("yes"));
    write_raw(root, "facets/work/entities/bad_link/entity.json", b"{");
    fs::create_dir_all(root.join("facets/work/entities/empty_link")).unwrap();
    write_raw(root, "entities/bad_ent/entity.json", b"{");
    fs::create_dir_all(root.join("entities/empty_ent")).unwrap();
    scan_search_journal(root);

    let (st, all) = call(root, "/app/entities/api/search").await;
    assert_eq!(st, 200, "{all}");
    let ids = search_item_ids(&all);
    assert!(
        ["ada", "ben", "ok_zero", "ok_empty"]
            .iter()
            .all(|k| ids.contains(k))
    );
    assert!(
        ["b_yes", "b_num", "bad_ent"]
            .iter()
            .all(|k| !ids.contains(k))
    );
    let items = all["items"].as_array().unwrap();
    let item = |id| items.iter().find(|i| i["entity_id"] == id).unwrap();
    assert_eq!(item("ada")["facets"], json!(["lab"]));
    let ben = item("ben")["facets"].as_array().unwrap();
    let mut ben_facets: Vec<_> = ben.iter().map(|v| v.as_str().unwrap()).collect();
    ben_facets.sort_unstable();
    assert_eq!(ben_facets, vec!["club", "home", "work"]);
    let work_only = call(root, "/app/entities/api/search?facet=work").await.1;
    assert_eq!(search_item_ids(&work_only), vec!["ben"]);

    #[cfg(unix)]
    {
        let outside = tempfile::tempdir().unwrap();
        fs::remove_dir_all(root.join("facets/raw_only/entities")).unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("facets/raw_only/entities")).unwrap();
        let raw_err = call(root, "/app/entities/api/search").await;
        assert_oracle_refusal(
            "search:raw-outer",
            raw_err,
            "entity_search_index_stale",
            503,
        );

        let j_f = Journal::new();
        seed_search_entity(j_f.path(), "ada", "Ada", "Person", &[]);
        scan_search_journal(j_f.path());
        std::os::unix::fs::symlink(outside.path(), j_f.path().join("facets")).unwrap();
        let f_err = call(j_f.path(), "/app/entities/api/search").await;
        assert_oracle_refusal(
            "search:facets-outer",
            f_err,
            "entity_search_index_stale",
            503,
        );

        let j_e = Journal::new();
        write(
            j_e.path(),
            "facets/work/facet.json",
            json!({"title":"Work"}),
        );
        std::os::unix::fs::symlink(outside.path(), j_e.path().join("entities")).unwrap();
        assert!(matches!(
            crate::router::eligible_entity_records(j_e.path(), Vec::new()),
            Err(crate::router::EntitySearchFailure::IndexStale)
        ));
    }
}

#[test]
fn entity_search_bounds_identity_map_reads_and_skips_zero_facets() {
    use crate::router::{
        EntitySearchParams, assemble_journal_entity_records, eligible_entity_records,
        entity_search_work_at,
    };
    use solstone_core_entity::test_instrumentation as counters;

    let now: jiff::Timestamp = "2026-09-30T12:00:00Z".parse().unwrap();
    let params = EntitySearchParams {
        limit: 50,
        ..Default::default()
    };

    let z = Journal::new();
    for i in 0..10 {
        seed_search_entity(
            z.path(),
            &format!("p_{i:02}"),
            &format!("P {i:02}"),
            "Person",
            &[],
        );
    }
    scan_search_journal(z.path());
    let z_recs = assemble_journal_entity_records(z.path()).unwrap();
    counters::reset_test_counters();
    assert_eq!(eligible_entity_records(z.path(), z_recs).unwrap().len(), 10);
    assert_eq!(counters::entities_dir_listing_count(), 0);
    assert_eq!(counters::identity_read_count(), 0);
    counters::reset_test_counters();
    let z_res = entity_search_work_at(z.path(), &params, now).unwrap();
    assert_eq!(search_item_ids(&z_res).len(), 10);
    assert_eq!(counters::entities_dir_listing_count(), 1);

    let build = |facet_count: usize| {
        let j = Journal::new();
        for i in 0..200 {
            seed_search_entity(
                j.path(),
                &format!("p_{i:03}"),
                &format!("P {i:03}"),
                "Person",
                &[],
            );
        }
        for f in 0..facet_count {
            let facet = format!("f_{f:02}");
            write(
                j.path(),
                &format!("facets/{facet}/facet.json"),
                json!({"title":facet}),
            );
            for off in 0..3 {
                let id = format!("p_{:03}", (f * 3 + off) % 200);
                let det = if off == 0 { json!("yes") } else { json!(false) };
                let body = json!({"entity_id":id,"detached":det});
                write(
                    j.path(),
                    &format!("facets/{facet}/entities/{id}/entity.json"),
                    body,
                );
            }
        }
        scan_search_journal(j.path());
        j
    };
    let (j1, j20) = (build(1), build(20));
    let recs_20 = assemble_journal_entity_records(j20.path()).unwrap();
    counters::reset_test_counters();
    let elig_20 = eligible_entity_records(j20.path(), recs_20).unwrap();
    assert_eq!(elig_20.len(), 200);
    assert_eq!(counters::entities_dir_listing_count(), 1);
    let reads_20 = counters::identity_read_count();
    assert!(reads_20 <= 260, "unexpected reads: {reads_20}");
    let facets_of = |id| {
        elig_20.iter().find(|r| r["id"] == id).unwrap()["facets"]
            .as_array()
            .unwrap()
    };
    assert!(facets_of("p_000").is_empty());
    assert!(!facets_of("p_001").is_empty());

    counters::reset_test_counters();
    assert_eq!(
        search_item_ids(&entity_search_work_at(j1.path(), &params, now).unwrap()).len(),
        50
    );
    let l1 = counters::entities_dir_listing_count();
    counters::reset_test_counters();
    assert_eq!(
        search_item_ids(&entity_search_work_at(j20.path(), &params, now).unwrap()).len(),
        50
    );
    let l20 = counters::entities_dir_listing_count();
    assert_eq!(l20, l1);
    assert!((1..=2).contains(&l20));
}

fn seed_labeled(root: &Path, id: &str, name: &str, label: Option<(&str, &str)>, blocked: bool) {
    let mut entity = json!({"id": id, "name": name, "type": "Person", "blocked": blocked});
    if let Some((text, set_by)) = label {
        entity["label"] = json!({"text": text, "set_by": set_by, "at": 1});
    }
    write(root, &format!("entities/{id}/entity.json"), entity);
}

#[tokio::test]
async fn a_label_becomes_a_filter_once_three_entities_share_it() {
    let j = Journal::new();
    for (id, name, label, blocked) in [
        ("a", "Pepper", Some("cat"), false),
        ("b", "Miso", Some("Cat"), false),
        ("c", "Tofu", Some("cat"), false),
        ("d", "Hugo", Some("friend"), false),
        ("e", "Ines", Some("friend"), false),
        ("f", "Omar", Some("friend"), true),
        ("g", "Rosa", None, false),
    ] {
        seed_labeled(
            j.path(),
            id,
            name,
            label.map(|text| (text, "journal")),
            blocked,
        );
    }
    // The owner's own entity shows no label, whatever a merge left on it.
    write(
        j.path(),
        "entities/me/entity.json",
        json!({"id": "me", "name": "Vera", "type": "Person", "is_principal": true,
            "label": {"text": "cat", "set_by": "owner", "at": 1}}),
    );
    let summary = |query: &'static str| {
        let root = j.path().to_owned();
        async move {
            let uri = format!("/app/entities/api/journal/summary?hidden=exclude{query}");
            let (status, body) = call(&root, &uri).await;
            assert_eq!(status, 200);
            body
        }
    };
    let names = |body: &Value| -> Vec<String> {
        body["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["name"].as_str().unwrap().to_owned())
            .collect()
    };
    let all = summary("").await;
    assert_eq!(
        all["label_counts"],
        json!([{"key": "cat", "label": "cat", "count": 3}]),
        "a hidden entity doesn't count toward three"
    );
    for unlabeled in ["Rosa", "Vera"] {
        let row = all["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| item["name"] == unlabeled);
        assert_eq!(row.unwrap().get("label"), None, "{unlabeled}");
    }

    let cats = summary("&label=CAT&sort=name").await;
    assert_eq!(names(&cats), ["Miso", "Pepper", "Tofu"]);

    let friends = summary("&label=friend&sort=name").await;
    assert_eq!(names(&friends), ["Hugo", "Ines"]);
    assert_eq!(
        friends["label_counts"],
        json!([{"key": "cat", "label": "cat", "count": 3}, {"key": "friend", "label": "friend", "count": 2}]),
        "the filter being looked at stays offered"
    );
    let gone = summary("&label=dog").await;
    assert_eq!(gone["total"], 0);
    assert_eq!(
        gone["label_counts"][1],
        json!({"key": "dog", "label": "dog", "count": 0})
    );
    let accented = summary("&label=M%C3%A9dico").await;
    assert_eq!(accented["label_counts"][1]["key"], "medico");
}

#[tokio::test]
async fn search_finds_labels_and_marks_only_the_rows_a_label_found() {
    let j = Journal::new();
    seed_labeled(j.path(), "a", "Pepper", Some(("cat", "journal")), false);
    seed_labeled(
        j.path(),
        "b",
        "Catrin",
        Some(("cat sitter", "owner")),
        false,
    );
    seed_labeled(j.path(), "c", "Hugo", Some(("friend", "journal")), false);
    let (_, found) = call(
        j.path(),
        "/app/entities/api/journal/summary?q=cat&sort=name",
    )
    .await;
    let rows: Vec<_> = found["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| (item["name"].clone(), item.get("label_matched").cloned()))
        .collect();
    assert_eq!(
        rows,
        [
            (json!("Catrin"), None),
            (json!("Pepper"), Some(json!(true)))
        ]
    );
}

#[tokio::test]
async fn an_edit_makes_a_label_the_owners_only_when_it_carries_one() {
    let j = Journal::new();
    seed_labeled(j.path(), "a", "Pepper", Some(("dog", "journal")), false);
    seed_facet_entity(j.path(), "work", "a");
    let stored = || {
        let bytes = fs::read(j.path().join("entities/a/entity.json")).unwrap();
        serde_json::from_slice::<Value>(&bytes)
            .unwrap()
            .get("label")
            .cloned()
    };
    let journal_uri = "/app/entities/api/journal/entity/a";

    let (status, body) = put(j.path(), journal_uri, json!({"name": "Pepper Pot"})).await;
    assert_eq!((status, &body["entity"]["label"]), (200, &json!("dog")));
    assert_eq!(stored().unwrap()["set_by"], "journal");

    let (status, body) = put(j.path(), journal_uri, json!({"label": " old  cat "})).await;
    assert_eq!((status, &body["entity"]["label"]), (200, &json!("old cat")));
    assert_eq!(stored().unwrap()["set_by"], "owner");
    let (_, shown) = call(j.path(), journal_uri).await;
    assert_eq!(shown["entity"]["label"], "old cat");

    let long = "x".repeat(41);
    let (status, _) = put(j.path(), journal_uri, json!({"label": long})).await;
    assert_eq!(status, 400);
    let update =
        |label: Value| json!({"old_name": "Pepper Pot", "new_name": "Pepper Pot", "label": label});
    let work_uri = "/app/entities/api/work/update";
    let (status, _) = put(j.path(), work_uri, update(json!(long))).await;
    assert_eq!(status, 400);
    assert_eq!(stored().unwrap()["text"], "old cat");

    let (status, body) = put(j.path(), work_uri, update(json!("tabby"))).await;
    assert_eq!((status, &body["entity"]["label"]), (200, &json!("tabby")));
    let (_, list) = call(j.path(), "/app/entities/api/work").await;
    assert_eq!(list["attached"][0]["label"], "tabby");

    let (status, body) = put(j.path(), journal_uri, json!({"label": ""})).await;
    assert_eq!(status, 200);
    assert_eq!(body["entity"].get("label"), None);
    assert_eq!(stored(), None, "a cleared label leaves nothing behind");
}

#[tokio::test]
async fn a_note_never_lands_with_someone_who_only_shares_a_latin_spelling() {
    let j = Journal::new();
    seed_entity(j.path(), "shan_ben", "山本");
    seed_facet_entity(j.path(), "work", "shan_ben");
    let notes = j
        .path()
        .join("facets/work/entities/shan_ben/observations.jsonl");
    for (name, lands) in [("杉本", false), ("Shan Ben", false), ("山 本", true)] {
        let (status, body) = post(
            j.path(),
            "/app/entities/api/work/observe",
            json!({"name":name,"content":"new"}),
        )
        .await;
        assert_eq!(status == 200, lands, "{name}: {status} {body}");
        assert_eq!(notes.exists(), lands, "{name}: {status} {body}");
    }
}

/// Add an entity the way the page does (`""`) or the command line (`"/attach"`).
async fn add_by_name(
    root: &Path,
    route: &str,
    facet: &str,
    kind: &str,
    name: &str,
) -> (u16, Value) {
    post(
        root,
        &format!("/app/entities/api/{facet}{route}"),
        json!({"type": kind, "name": name, "description": "added by hand"}),
    )
    .await
}

fn saved_entities(root: &Path) -> std::collections::BTreeMap<String, (String, String)> {
    fs::read_dir(root.join("entities"))
        .unwrap()
        .filter_map(|entry| {
            let entry = entry.unwrap();
            let bytes = fs::read(entry.path().join("entity.json")).ok()?;
            let identity: Value = serde_json::from_slice(&bytes).unwrap();
            let text = |key: &str| identity[key].as_str().unwrap_or_default().to_owned();
            Some((
                entry.file_name().into_string().unwrap(),
                (text("name"), text("type")),
            ))
        })
        .collect()
}

fn attached_ids(root: &Path, facet: &str) -> BTreeSet<String> {
    solstone_core_facets::list_scoped_facet_entities(root, facet, false, false)
        .unwrap()
        .into_iter()
        .map(|entity| entity.entity_id)
        .collect()
}

/// What is wrong when `(kind, name)` is added to `facet` while `held`, the only
/// entity saved and in `home`, isn't what was meant.
async fn wrong_when_added_beside(
    root: &Path,
    route: &str,
    facet: &str,
    held: &str,
    kind: &str,
    name: &str,
) -> Option<String> {
    let about = format!("{kind} {name:?} added to {facet} by {route:?}");
    let held_file = root.join(format!("entities/{held}/entity.json"));
    let before = fs::read(&held_file).unwrap();
    let home = attached_ids(root, "home");
    let (status, answer) = add_by_name(root, route, facet, kind, name).await;
    if status != 200 && status != 201 {
        return Some(format!("{about}: refused, {status} {answer}"));
    }
    let saved = saved_entities(root);
    let made: Vec<_> = saved.iter().filter(|(id, _)| *id != held).collect();
    if made.len() != 1 {
        return Some(format!("{about}: answered {answer}, saved {saved:?}"));
    }
    let (id, (saved_name, saved_type)) = made[0];
    let mut expected = if facet == "home" {
        home
    } else {
        attached_ids(root, "work")
    };
    expected.insert(id.clone());
    let right = answer["id"] == json!(id)
        && answer["name"] == json!(name)
        && answer["type"] == json!(kind)
        && (saved_name.as_str(), saved_type.as_str()) == (name, kind)
        && attached_ids(root, facet) == expected
        && !(facet == "work" && expected.contains(held))
        && fs::read(&held_file).unwrap() == before;
    (!right).then(|| format!("{about}: answered {answer}, saved {saved:?}"))
}

#[tokio::test]
async fn a_name_written_differently_is_somebody_else_even_with_the_same_slug() {
    let mut wrong = Vec::new();
    for (held, added) in [
        ("Trần Thủy", "Trần Thúy"),
        ("杉本", "山本"),
        ("José Marsh", "Jose Marsh"),
    ] {
        for route in ["", "/attach"] {
            for facet in ["work", "home"] {
                let j = Journal::new();
                let (_, first) = add_by_name(j.path(), route, "home", "Person", held).await;
                let id = first["id"].as_str().unwrap();
                wrong.extend(
                    wrong_when_added_beside(j.path(), route, facet, id, "Person", added).await,
                );
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn a_name_somebody_was_renamed_from_is_free_for_somebody_new() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for facet in ["work", "home"] {
            let j = Journal::new();
            add_by_name(j.path(), route, "home", "Person", "Nadia Brook").await;
            let (status, renamed) = put(
                j.path(),
                "/app/entities/api/journal/entity/nadia_brook",
                json!({"name": "Nadia Brook-Hale"}),
            )
            .await;
            assert_eq!(status, 200, "{renamed}");
            assert!(renamed["entity"].get("aka").is_none(), "{renamed}");
            wrong.extend(
                wrong_when_added_beside(
                    j.path(),
                    route,
                    facet,
                    "nadia_brook",
                    "Person",
                    "Nadia Brook",
                )
                .await,
            );
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn one_name_added_as_a_person_and_as_a_thing_is_two_entities() {
    let mut wrong = Vec::new();
    for (held, added) in [
        ("Person", "Tool"),
        ("Person", "Project"),
        ("Person", "Company"),
        ("Person", "Place"),
        ("Tool", "Person"),
        ("Project", "Person"),
        ("Company", "Person"),
        ("Place", "Person"),
    ] {
        for route in ["", "/attach"] {
            for facet in ["work", "home"] {
                let j = Journal::new();
                let (_, first) = add_by_name(j.path(), route, "home", held, "Atlas").await;
                let id = first["id"].as_str().unwrap();
                wrong.extend(
                    wrong_when_added_beside(j.path(), route, facet, id, added, "Atlas")
                        .await
                        .map(|said| format!("{held} held, {said}")),
                );
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A detected name's type is often a model's reading, which can call one thing
/// a tool on one day and a project on another.
#[tokio::test]
async fn one_thing_added_as_another_type_stays_one_entity_of_its_saved_type() {
    let mut wrong = Vec::new();
    for (saved, added) in [
        ("Tool", "Project"),
        ("Project", "Tool"),
        ("Company", "Tool"),
        ("Place", "Company"),
        ("Organization", "Company"),
    ] {
        for route in ["", "/attach"] {
            for (facet, removed) in [("work", false), ("home", true)] {
                let about = format!("{saved} saved, {added} added to {facet} by {route:?}");
                let j = Journal::new();
                let identity = json!({"id": "atlas", "name": "Atlas", "type": saved});
                write(j.path(), "entities/atlas/entity.json", identity);
                seed_facet_entity(j.path(), "home", "atlas");
                if removed {
                    let (status, _) = delete(j.path(), "/app/entities/api/home/entity/atlas").await;
                    assert_eq!(status, 200);
                }
                let file = j.path().join("entities/atlas/entity.json");
                let before = fs::read(&file).unwrap();
                let (status, answer) = add_by_name(j.path(), route, facet, added, "Atlas").await;
                let right = (status == 200 || status == 201)
                    && saved_entities(j.path()).len() == 1
                    && attached_ids(j.path(), facet) == BTreeSet::from(["atlas".to_owned()])
                    && fs::read(&file).unwrap() == before
                    && (removed
                        || (&answer["id"], &answer["type"]) == (&json!("atlas"), &json!(saved)));
                if !right {
                    let saved = saved_entities(j.path());
                    wrong.push(format!("{about}: {status} {answer}, saved {saved:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn a_project_of_a_name_a_person_and_a_tool_have_is_the_tool() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        let j = Journal::new();
        for (id, kind) in [("atlas", "Person"), ("atlas_2", "Tool")] {
            seed_search_entity(j.path(), id, "Atlas", kind, &[]);
            seed_facet_entity(j.path(), "home", id);
        }
        let (status, answer) = add_by_name(j.path(), route, "work", "Project", "Atlas").await;
        if attached_ids(j.path(), "work") != BTreeSet::from(["atlas_2".to_owned()])
            || answer["type"] != "Tool"
        {
            wrong.push(format!("{route:?}: {status} {answer}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn a_removed_person_stays_a_person_when_a_tool_of_the_name_is_added() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        let j = Journal::new();
        add_by_name(j.path(), route, "home", "Person", "Atlas").await;
        let (status, _) = delete(j.path(), "/app/entities/api/home/entity/atlas").await;
        assert_eq!(status, 200);
        wrong.extend(
            wrong_when_added_beside(j.path(), route, "home", "atlas", "Tool", "Atlas").await,
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn adding_somebody_again_attaches_them_and_says_who_was_attached() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (id, name, kind, added_name, added_kind) in [
            // Written the same way but for case and spacing.
            (
                "sam_rivera",
                "Sam Rivera",
                json!("Person"),
                "SAM  RIVERA",
                "Person",
            ),
            (
                "sam_rivera",
                "Sam Rivera",
                json!("Person"),
                "Sam Rivera",
                "Person",
            ),
            // One saved with no type is read as a person.
            (
                "sam_rivera",
                "Sam Rivera",
                Value::Null,
                "Sam Rivera",
                "Person",
            ),
            // A company and a place of one name are the same kind of thing.
            (
                "snooze__place",
                "Snooze",
                json!("Place"),
                "Snooze",
                "Company",
            ),
            // An id written as it is says who.
            (
                "sam_rivera",
                "Sam Rivera-Lund",
                json!("Person"),
                "sam_rivera",
                "Person",
            ),
        ] {
            let j = Journal::new();
            let mut identity = json!({"id": id, "name": name});
            if !kind.is_null() {
                identity["type"] = kind.clone();
            }
            write(j.path(), &format!("entities/{id}/entity.json"), identity);
            seed_facet_entity(j.path(), "home", id);
            let file = j.path().join(format!("entities/{id}/entity.json"));
            let before = fs::read(&file).unwrap();
            let (status, answer) =
                add_by_name(j.path(), route, "work", added_kind, added_name).await;
            let saved = saved_entities(j.path());
            assert_eq!(
                (status == 200 || status == 201, saved.len()),
                (true, 1),
                "{added_kind} {added_name:?} by {route:?} is {id}: {answer}, {saved:?}"
            );
            assert_eq!(
                attached_ids(j.path(), "work"),
                BTreeSet::from([id.to_owned()])
            );
            assert_eq!(fs::read(&file).unwrap(), before);
            if (&answer["id"], &answer["name"], &answer["type"])
                != (&json!(id), &json!(name), &kind)
            {
                wrong.push(format!(
                    "{added_kind} {added_name:?} by {route:?} attached {name:?} ({kind}): {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn attaching_the_one_the_page_shows_answers_with_what_is_saved() {
    let j = Journal::new();
    seed_entity(j.path(), "sam_rivera", "Sam Rivera");
    seed_facet_entity(j.path(), "home", "sam_rivera");
    let (status, answer) = post(
        j.path(),
        "/app/entities/api/work",
        json!({"entity_id": "sam_rivera", "folder": "sam_rivera", "type": "Tool", "name": "Sammy"}),
    )
    .await;
    assert_eq!(status, 201, "{answer}");
    assert_eq!(
        (&answer["id"], &answer["name"], &answer["type"]),
        (&json!("sam_rivera"), &json!("Sam Rivera"), &json!("Person")),
        "{answer}"
    );
}

/// The files that say who is saved, attached and noted, to see that a refusal
/// changed none of them.
fn kept(root: &Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut kept = std::collections::BTreeMap::new();
    let mut folders = vec![root.join("entities"), root.join("facets")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder).into_iter().flatten() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|ending| ending != "lock") {
                kept.insert(path.clone(), fs::read(path).unwrap());
            }
        }
    }
    kept
}

/// Two entities, each `(id, name, type)`, both in the facet `work`, beside an
/// empty facet `home`.
fn two_in_one_facet(two: [(&str, &str, &str); 2]) -> Journal {
    let j = Journal::new();
    for facet in ["work", "home"] {
        write(
            j.path(),
            &format!("facets/{facet}/facet.json"),
            json!({"title": facet}),
        );
    }
    for (id, name, kind) in two {
        seed_search_entity(j.path(), id, name, kind, &[]);
        seed_facet_entity(j.path(), "work", id);
    }
    j
}

/// Which of a person and a tool called Atlas has the plain id.
const EITHER_WAY: [(&str, &str); 2] = [("atlas", "atlas_2"), ("atlas_2", "atlas")];

fn both_called(name: &str, person: &str, tool: &str) -> Journal {
    two_in_one_facet([(person, name, "Person"), (tool, name, "Tool")])
}

#[tokio::test]
async fn a_name_a_person_and_a_tool_share_is_refused_with_both_ids() {
    let mut wrong = Vec::new();
    for (person, tool) in EITHER_WAY {
        let j = both_called("Atlas", person, tool);
        let before = kept(j.path());
        let api = |rest: &str| format!("/app/entities/api/{rest}");
        let answers = [
            (
                "reading notes",
                call(j.path(), &api("work/observations?name=Atlas")).await,
            ),
            (
                "adding a note",
                post(
                    j.path(),
                    &api("work/observe"),
                    json!({"name": "Atlas", "content": "is on the desk"}),
                )
                .await,
            ),
            (
                "reading notes of ATLAS",
                call(j.path(), &api("work/observations?name=ATLAS")).await,
            ),
            (
                "adding a note to ATLAS",
                post(
                    j.path(),
                    &api("work/observe"),
                    json!({"name": "ATLAS", "content": "is on the desk"}),
                )
                .await,
            ),
            (
                "renaming",
                put(
                    j.path(),
                    &api("work/update"),
                    json!({"old_name": "Atlas", "new_name": "Compass"}),
                )
                .await,
            ),
            (
                "moving",
                post(
                    j.path(),
                    &api("move"),
                    json!({"entity": "Atlas", "from_facet": "work", "to_facet": "home"}),
                )
                .await,
            ),
            (
                "suggesting a merge",
                post(
                    j.path(),
                    &api("record-merge-candidate"),
                    json!({"facet": "work", "day": "20260101", "source": "Atlas",
                        "target": "Compass", "evidence": "same maps"}),
                )
                .await,
            ),
        ];
        for (doing, (status, answer)) in answers {
            let said = answer.to_string();
            let both = said.contains("atlas_2") && said.replace("atlas_2", "").contains("atlas");
            if status != 400 || !both {
                wrong.push(format!("{doing}, tool {tool}: {status} {said}"));
            }
        }
        if kept(j.path()) != before {
            wrong.push(format!("tool {tool}: something was written"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Written in lower case, the name is also one of the two ids.
#[tokio::test]
async fn an_exact_id_says_which_of_a_person_and_a_tool_is_meant() {
    let mut wrong = Vec::new();
    for (name, (person, tool)) in ["Atlas", "atlas"]
        .into_iter()
        .flat_map(|name| EITHER_WAY.map(|ids| (name, ids)))
    {
        for (id, kind) in [(person, "Person"), (tool, "Tool")] {
            let other = if id == person { tool } else { person };
            let j = both_called(name, person, tool);
            let about = format!("{kind} {id} called {name}");
            let (_, found) = call(
                j.path(),
                &format!("/app/entities/api/work/resolve?name={id}"),
            )
            .await;
            if found["resolved"]["type"] != kind {
                wrong.push(format!("{about} found: {found}"));
            }
            let (status, noted) = post(
                j.path(),
                "/app/entities/api/work/observe",
                json!({"name": name, "entity_id": id, "content": "is on the desk"}),
            )
            .await;
            let notes = |id: &str| {
                j.path()
                    .join(format!("facets/work/entities/{id}/observations.jsonl"))
                    .exists()
            };
            if status != 200 || !notes(id) || notes(other) {
                wrong.push(format!("{about} noted: {status} {noted}"));
            }
            let (status, noted) = post(
                j.path(),
                "/app/entities/api/work/observe",
                json!({"name": id, "content": "is by the window"}),
            )
            .await;
            let (_, read) = call(
                j.path(),
                &format!("/app/entities/api/work/observations?name={id}"),
            )
            .await;
            if status != 200 || read["total"] != 2 || notes(other) {
                wrong.push(format!(
                    "{about} noted by id alone: {status} {noted}, read {read}"
                ));
            }
            let (status, made) = post(
                j.path(),
                "/app/entities/api/record-merge-candidate",
                json!({"facet": "work", "day": "20260101", "source": id,
                    "target": "Compass", "evidence": "same maps"}),
            )
            .await;
            if status != 200 || made["row"]["source_slug"] != id {
                wrong.push(format!("{about} suggested: {status} {made}"));
            }
            let (status, renamed) = put(
                j.path(),
                "/app/entities/api/work/update",
                json!({"old_name": name, "new_name": "Compass", "entity_id": id}),
            )
            .await;
            let names = saved_entities(j.path());
            if status != 200 || names[id].0 != "Compass" || names[other].0 != name {
                wrong.push(format!("{about} renamed: {status} {renamed}"));
            }
            let (status, moved) = post(
                j.path(),
                "/app/entities/api/move",
                json!({"entity": "Compass", "entity_id": id, "from_facet": "work", "to_facet": "home"}),
            )
            .await;
            if status != 200 || attached_ids(j.path(), "work") != BTreeSet::from([other.to_owned()])
            {
                wrong.push(format!("{about} moved: {status} {moved}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn a_suggestion_is_about_the_one_with_the_written_name() {
    let suggested = |j: &Journal, source: &'static str| {
        let root = j.path().to_owned();
        async move {
            let (status, made) = post(
                &root,
                "/app/entities/api/record-merge-candidate",
                json!({"facet": "work", "day": "20260101", "source": source,
                    "target": "Mai Lan", "evidence": "same address"}),
            )
            .await;
            (status == 200).then(|| made["row"]["source_slug"].as_str().unwrap().to_owned())
        }
    };
    let mut wrong = Vec::new();
    let mut expect = |about: String, got: Option<String>, id: Option<&str>| {
        if got.as_deref() != id {
            wrong.push(format!("{about}: {got:?}, not {id:?}"));
        }
    };
    for (first, second) in [("tran_thuy", "tran_thuy_2"), ("tran_thuy_2", "tran_thuy")] {
        let j = two_in_one_facet([
            (first, "Trần Thủy", "Person"),
            (second, "Trần Thúy", "Person"),
        ]);
        expect(
            format!("Trần Thủy is {first}"),
            suggested(&j, "Trần Thủy").await,
            Some(first),
        );
        expect(
            format!("Trần Thúy is {second}"),
            suggested(&j, "Trần Thúy").await,
            Some(second),
        );
    }
    // Only the other one is saved, under the id this name would have.
    let j = Journal::new();
    seed_entity(j.path(), "tran_thuy", "Trần Thủy");
    seed_entity(j.path(), "shan_ben", "杉本");
    seed_search_entity(j.path(), "acme_inc", "Acme Inc", "Company", &[]);
    seed_entity(j.path(), "nadia_brook", "Nadia Brook-Hale");
    seed_entity(j.path(), "sam_ito", "Sam Ito");
    seed_entity(j.path(), "sam_ito_2", "Sam Ito");
    for written in ["Trần Thúy", "山本"] {
        expect(
            format!("{written}, not saved"),
            suggested(&j, written).await,
            None,
        );
    }
    // Punctuation, an old name and two of one name mean what they did.
    for (written, id) in [
        ("Acme, Inc.", "acme_inc"),
        ("Nadia Brook", "nadia_brook"),
        ("Sam Ito", "sam_ito"),
        ("Somebody New", "somebody_new"),
    ] {
        expect(written.to_owned(), suggested(&j, written).await, Some(id));
    }
    // 田中 was renamed, and has kept an id that other names have too. Only one
    // in plain letters can be the old name.
    let j = Journal::new();
    seed_entity(j.path(), "shan_ben", "田中");
    for (written, id) in [("杉本", None), ("Shan Ben", Some("shan_ben"))] {
        expect(
            format!("{written}, beside 田中"),
            suggested(&j, written).await,
            id,
        );
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Two names in one facet that a day's row could be about, and what each
/// name's own row was read as.
type Alike = [(&'static str, &'static str, &'static str); 2];

const ALIKE: [Alike; 9] = [
    [
        ("tran_thuy", "Trần Thủy", "Person"),
        ("tran_thuy_2", "Trần Thúy", "Person"),
    ],
    [
        ("tran_thuy_2", "Trần Thủy", "Person"),
        ("tran_thuy", "Trần Thúy", "Person"),
    ],
    // The first was renamed and kept the id.
    [
        ("nadia_brook", "Nadia Brook-Hale", "Person"),
        ("nadia_brook_2", "Nadia Brook", "Person"),
    ],
    [("atlas", "Compass", "Tool"), ("atlas_2", "Atlas", "Person")],
    [("atlas", "Atlas", "Person"), ("atlas_2", "Atlas", "Tool")],
    [("atlas_2", "Atlas", "Person"), ("atlas", "Atlas", "Tool")],
    // The first was renamed from Atlas and the second to it.
    [("atlas", "Zephyr", "Tool"), ("compass", "Atlas", "Tool")],
    [("atlas", "Zephyr", "Tool"), ("compass", "Atlas", "Person")],
    // The first has the plain id, and the second is the project that came up.
    [("atlas", "Atlas", "Tool"), ("compass", "Atlas", "Project")],
];

#[tokio::test]
async fn each_of_two_alike_was_last_seen_on_the_day_of_its_own_name() {
    let mut wrong = Vec::new();
    for two in ALIKE {
        let j = two_in_one_facet(two);
        let mut expected = std::collections::BTreeMap::new();
        for ((id, name, kind), day) in two.into_iter().zip(["20260105", "20260106"]) {
            let heard = solstone_core_facets::DetectedEntityInput {
                entity_type: kind.to_owned(),
                name: name.to_owned(),
                description: "came up".to_owned(),
            };
            let recording = format!("{day}/mic/090000_300");
            solstone_core_facets::upsert_detection_segment(
                j.path(),
                "work",
                day,
                &recording,
                &[heard],
            )
            .unwrap();
            expected.insert(id.to_owned(), json!(day));
        }
        // The facet asks for both at once, an entity's page for one alone, and
        // the list of everybody for each in a set of its own.
        let (_, facet) = call(j.path(), "/app/entities/api/work").await;
        let together: std::collections::BTreeMap<_, _> = facet["attached"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| {
                (
                    one["id"].as_str().unwrap().to_owned(),
                    one["last_active_day"].clone(),
                )
            })
            .collect();
        let mut alone = std::collections::BTreeMap::new();
        for (id, _, _) in two {
            let (_, page) = call(j.path(), &format!("/app/entities/api/work/entity/{id}")).await;
            alone.insert(id.to_owned(), page["entity"]["last_active_day"].clone());
        }
        let uri = format!(
            "/app/entities/api/journal/last-mentioned?entity={}&entity={}",
            two[0].0, two[1].0
        );
        let (_, listed) = call(j.path(), &uri).await;
        if together != expected || alone != expected || listed["days"] != json!(expected) {
            wrong.push(format!(
                "{two:?}: together {together:?}, alone {alone:?}, listed {listed}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Whose a row is can depend on every name in the journal. Those are read once,
/// however many facets ask, and not at all while each row is plainly somebody's.
#[test]
fn telling_whose_a_row_is_reads_each_entity_at_most_once_more() {
    use solstone_core_entity::test_instrumentation as counters;

    let reads = |tools: &[&str], came_up_as: Option<&str>| {
        let j = Journal::new();
        for id in ["ada", "grace", "nadia"] {
            seed_entity(j.path(), id, id);
        }
        for id in tools {
            seed_search_entity(j.path(), id, "Atlas", "Tool", &[]);
        }
        for facet in ["work", "home", "club", "school"] {
            write(
                j.path(),
                &format!("facets/{facet}/facet.json"),
                json!({"title": facet}),
            );
            for id in tools {
                seed_facet_entity(j.path(), facet, id);
            }
            if let Some(kind) = came_up_as {
                let row = json!({"name": "Atlas", "type": kind});
                seed_search_detected(j.path(), facet, "20260105", &[row]);
            }
        }
        counters::reset_test_counters();
        crate::router::assemble_journal_entity_records(j.path()).unwrap();
        counters::identity_read_count()
    };
    let one = ["atlas"];
    assert_eq!(reads(&one, Some("Tool")), reads(&one, None));
    let several = ["atlas", "atlas_2", "atlas_3"];
    let more = reads(&several, Some("Project")) - reads(&several, None);
    assert!(more <= 3 + several.len(), "{more} more reads");
}

/// Entities, each `(id, name, type)`, with the facet each is in and whether it
/// was removed from it.
type Placed<'a> = &'a [(&'a str, &'a str, &'a str, &'a str, bool)];

/// The id a name is taken for, or the two it could be.
type Meant<'a> = Result<&'a str, [&'a str; 2]>;

fn placed(entities: Placed<'_>) -> Journal {
    let j = Journal::new();
    for (id, name, kind, facet, removed) in entities {
        seed_search_entity(j.path(), id, name, kind, &[]);
        write(
            j.path(),
            &format!("facets/{facet}/entities/{id}/entity.json"),
            json!({"entity_id": id, "detached": removed}),
        );
    }
    j
}

#[tokio::test]
async fn several_with_the_name_are_refused_with_their_ids() {
    let cases: [(Placed<'_>, &str, &str, [&str; 2]); 4] = [
        (
            &[
                ("sam_ito", "Sam Ito", "Person", "home", false),
                ("sam_ito_2", "Sam Ito", "Person", "home", false),
            ],
            "Person",
            "Sam Ito",
            ["sam_ito", "sam_ito_2"],
        ),
        // Both were in this facet once.
        (
            &[
                ("sam_ito", "Sam Ito", "Person", "work", true),
                ("sam_ito_2", "Sam Ito", "Person", "work", true),
            ],
            "Person",
            "Sam Ito",
            ["sam_ito", "sam_ito_2"],
        ),
        // Neither is a project, and each is as near to one as the other.
        (
            &[
                ("atlas", "Atlas", "Tool", "home", false),
                ("atlas_2", "Atlas", "Company", "home", false),
            ],
            "Project",
            "Atlas",
            ["atlas", "atlas_2"],
        ),
        (
            &[
                ("atlas", "Atlas", "Tool", "work", true),
                ("atlas_2", "Atlas", "Company", "work", true),
            ],
            "Project",
            "Atlas",
            ["atlas", "atlas_2"],
        ),
    ];
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (entities, kind, name, [first, second]) in cases {
            let j = placed(entities);
            let before = kept(j.path());
            let (status, answer) = add_by_name(j.path(), route, "work", kind, name).await;
            let said = answer["detail"].as_str().unwrap_or_default();
            let right = status == 400
                && answer["reason_code"] == "invalid_request_value"
                && said.contains(second)
                && said.replace(second, "").contains(first);
            if !right || kept(j.path()) != before {
                wrong.push(format!(
                    "{route:?}, {kind} {name:?} with {entities:?}: {status} {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// In lower case the name is also one of the ids the refusal says to use.
#[tokio::test]
async fn an_id_typed_as_a_name_says_which_of_several_is_meant() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        // In another facet, and removed from this one.
        for (facet, removed) in [("home", false), ("work", true)] {
            let two = [
                ("atlas", "Atlas", "Tool", facet, removed),
                ("atlas_2", "Atlas", "Tool", facet, removed),
            ];
            // The plain id is a project's, so it isn't one of the two tools.
            let and_a_project = [
                ("atlas", "Atlas", "Project", facet, removed),
                ("atlas_2", "Atlas", "Tool", facet, removed),
                ("atlas_3", "Atlas", "Tool", facet, removed),
            ];
            let cases: [(Placed<'_>, &str, Meant<'_>); 5] = [
                (&two, "atlas", Ok("atlas")),
                (&two, "atlas_2", Ok("atlas_2")),
                (&two, "Atlas", Err(["atlas", "atlas_2"])),
                (&and_a_project, "atlas", Err(["atlas_2", "atlas_3"])),
                (&and_a_project, "atlas_3", Ok("atlas_3")),
            ];
            for (entities, name, expected) in cases {
                let j = placed(entities);
                let (before, saved) = (kept(j.path()), saved_entities(j.path()));
                let (status, answer) = add_by_name(j.path(), route, "work", "Tool", name).await;
                let right = match expected {
                    Ok(id) => {
                        matches!(status, 200 | 201)
                            && attached_ids(j.path(), "work") == BTreeSet::from([id.to_owned()])
                            && saved_entities(j.path()) == saved
                    }
                    Err([first, second]) => {
                        let said = answer["detail"].as_str().unwrap_or_default();
                        status == 400
                            && said.contains(second)
                            && said.replace(second, "").contains(first)
                            && kept(j.path()) == before
                    }
                };
                if !right {
                    wrong.push(format!(
                        "{route:?}, {name:?} with {entities:?} isn't {expected:?}: {status} {answer}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn one_of_several_with_the_name_is_this_facets_own_then_the_nearest_type() {
    let cases: [(Placed<'_>, &str, &str, &str); 7] = [
        // Put back here, not brought in from elsewhere.
        (
            &[
                ("sam_ito", "Sam Ito", "Person", "home", false),
                ("sam_ito_2", "Sam Ito", "Person", "work", true),
            ],
            "Person",
            "Sam Ito",
            "sam_ito_2",
        ),
        (
            &[
                ("sam_ito", "Sam Ito", "Person", "work", true),
                ("sam_ito_2", "Sam Ito", "Person", "home", false),
            ],
            "Person",
            "Sam Ito",
            "sam_ito",
        ),
        // This facet's own comes before a nearer type.
        (
            &[
                ("atlas", "Atlas", "Tool", "home", false),
                ("atlas_2", "Atlas", "Project", "work", true),
            ],
            "Tool",
            "Atlas",
            "atlas_2",
        ),
        // A person here isn't the tool.
        (
            &[
                ("atlas", "Atlas", "Tool", "home", false),
                ("atlas_2", "Atlas", "Person", "work", true),
            ],
            "Tool",
            "Atlas",
            "atlas",
        ),
        (
            &[
                ("atlas", "Atlas", "Tool", "home", false),
                ("atlas_2", "Atlas", "Project", "home", false),
            ],
            "Project",
            "Atlas",
            "atlas_2",
        ),
        (
            &[
                ("atlas", "Atlas", "Project", "home", false),
                ("atlas_2", "Atlas", "Tool", "home", false),
            ],
            "Project",
            "Atlas",
            "atlas",
        ),
        (
            &[
                ("atlas", "Atlas", "Tool", "work", true),
                ("atlas_2", "Atlas", "Project", "work", true),
            ],
            "Project",
            "Atlas",
            "atlas_2",
        ),
    ];
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (entities, kind, name, expected) in cases {
            let j = placed(entities);
            let saved = saved_entities(j.path());
            let (status, answer) = add_by_name(j.path(), route, "work", kind, name).await;
            if attached_ids(j.path(), "work") != BTreeSet::from([expected.to_owned()])
                || saved_entities(j.path()) != saved
            {
                wrong.push(format!(
                    "{route:?}, {kind} {name:?} with {entities:?} isn't {expected}: {status} {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[tokio::test]
async fn an_id_typed_as_a_name_is_that_entity_only_when_nobody_has_the_name() {
    let nadia: Placed<'_> = &[("nadia", "Nadia Brook", "Person", "home", false)];
    let and_her_namesake: Placed<'_> = &[
        ("nadia", "Nadia Brook", "Person", "home", false),
        ("nadia_2", "Nadia", "Person", "home", false),
    ];
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (entities, kind, name, expected) in [
            (nadia, "Person", "nadia", "nadia"),
            // Not as the id is written, so it's a name.
            (nadia, "Person", "Nadia", "nadia_2"),
            (nadia, "Tool", "nadia", "nadia_2"),
            (and_her_namesake, "Person", "nadia", "nadia_2"),
        ] {
            let j = placed(entities);
            let before = saved_entities(j.path());
            let (status, answer) = add_by_name(j.path(), route, "work", kind, name).await;
            let mut after = saved_entities(j.path());
            let expected_name = match before.get(expected) {
                Some((name, _)) => name.clone(),
                None => {
                    assert_eq!(
                        after.remove(expected),
                        Some((name.to_owned(), kind.to_owned())),
                        "{answer}"
                    );
                    name.to_owned()
                }
            };
            if (&answer["id"], &answer["name"]) != (&json!(expected), &json!(expected_name))
                || attached_ids(j.path(), "work") != BTreeSet::from([expected.to_owned()])
                || after != before
            {
                wrong.push(format!(
                    "{route:?}, {kind} {name:?} with {entities:?} isn't {expected}: {status} {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Spacing, punctuation and which vowel carries a tone don't make another
/// person. Whoever has the name exactly as typed still comes first.
#[tokio::test]
async fn a_person_is_found_by_another_spelling_of_the_same_name() {
    let cases: [(Placed<'_>, &str, Meant<'_>); 8] = [
        (
            &[("shan_ben", "山本", "Person", "home", false)],
            "山 本",
            Ok("shan_ben"),
        ),
        (
            &[("shan_ben_2", "山本", "Person", "home", false)],
            "山 本",
            Ok("shan_ben_2"),
        ),
        // Put back where they were removed from.
        (
            &[("shan_ben", "山本", "Person", "work", true)],
            "山 本",
            Ok("shan_ben"),
        ),
        (
            &[("tran_hoa", "Trần Hoà", "Person", "home", false)],
            "Trần Hòa",
            Ok("tran_hoa"),
        ),
        (
            &[
                ("shan_ben", "山本", "Person", "work", true),
                ("shan_ben_2", "山 本", "Person", "home", false),
            ],
            "山 本",
            Ok("shan_ben_2"),
        ),
        // One who only shares the id isn't either of them.
        (
            &[
                ("shan_ben", "杉本", "Person", "home", false),
                ("shan_ben_2", "山本", "Person", "home", false),
            ],
            "山 本",
            Ok("shan_ben_2"),
        ),
        (
            &[
                ("shan_ben", "山本", "Person", "home", false),
                ("shan_ben_2", "山本", "Person", "home", false),
            ],
            "山 本",
            Err(["shan_ben", "shan_ben_2"]),
        ),
        (
            &[
                ("tran_hoa", "Trần Hoà", "Person", "work", true),
                ("tran_hoa_2", "Trần Hoà", "Person", "work", true),
            ],
            "Trần Hòa",
            Err(["tran_hoa", "tran_hoa_2"]),
        ),
    ];
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (entities, name, expected) in cases {
            let j = placed(entities);
            let (before, saved) = (kept(j.path()), saved_entities(j.path()));
            let (status, answer) = add_by_name(j.path(), route, "work", "Person", name).await;
            let right = match expected {
                Ok(id) => {
                    // The answer for one put back doesn't say who it is.
                    let says_who = answer["id"] == id
                        && answer["name"] == saved[id].0
                        && answer["type"] == "Person";
                    matches!(status, 200 | 201)
                        && (answer["success"] == true || says_who)
                        && attached_ids(j.path(), "work") == BTreeSet::from([id.to_owned()])
                        && saved_entities(j.path()) == saved
                }
                Err([first, second]) => {
                    let said = answer["detail"].as_str().unwrap_or_default();
                    status == 400
                        && said.contains(second)
                        && said.replace(second, "").contains(first)
                        && kept(j.path()) == before
                }
            };
            if !right {
                wrong.push(format!(
                    "{route:?}, {name:?} with {entities:?} isn't {expected:?}: {status} {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Another spelling of a person's name gets the answer the name itself gets.
#[tokio::test]
async fn somebody_hidden_merged_or_already_here_is_so_by_any_spelling() {
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (why, reason) in [
            ("hidden", "entity_blocked"),
            ("merged", "entity_merged"),
            ("here", "entity_already_exists"),
        ] {
            for name in ["Trần Hoà", "Trần Hòa"] {
                let j = placed(&[("mai_lan", "Mai Lan", "Person", "home", false)]);
                let hoa = json!({"id": "tran_hoa", "name": "Trần Hoà", "type": "Person",
                    "blocked": why == "hidden"});
                if why == "merged" {
                    let merged = json!({"state": "merged", "dir": "tran_hoa",
                        "successor": "mai_lan", "name": "Trần Hoà"});
                    write(
                        j.path(),
                        "entities/retired.json",
                        json!({"ids": {"tran_hoa": merged}}),
                    );
                } else {
                    write(j.path(), "entities/tran_hoa/entity.json", hoa);
                    let facet = if why == "here" { "work" } else { "home" };
                    seed_facet_entity(j.path(), facet, "tran_hoa");
                }
                let before = kept(j.path());
                let (status, answer) = add_by_name(j.path(), route, "work", "Person", name).await;
                if answer["reason_code"] != reason || kept(j.path()) != before {
                    wrong.push(format!("{route:?}, {why} {name:?}: {status} {answer}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The entities left, what was merged, what is added, and the entity it's
/// refused for or the id the new one has.
type AfterAMerge<'a> = (
    Placed<'a>,
    Value,
    (&'a str, &'a str),
    Result<&'a str, &'a str>,
);

/// A merge can't be undone, so its name stays with the entity it went into, and
/// only its name: another spelling, or something it can't be, is new.
#[tokio::test]
async fn a_name_merged_away_is_refused_and_one_like_it_is_new() {
    let mai_lan = ("mai_lan", "Mai Lan", "Person", "home", false);
    let thuy = ("tran_thuy", "Trần Thúy", "Person", "home", false);
    let merged = |id: &str, into: &str, name: Option<&str>| {
        let mut entry = json!({"state": "merged", "dir": id, "successor": into});
        if let Some(name) = name {
            entry["name"] = json!(name);
        }
        json!({"ids": {id: entry}})
    };
    let into_mai_lan = |id: &str| merged(id, "mai_lan", Some("Trần Thủy"));
    let tool_merged = |id: &str| merged(id, "mai_lan", Some("Atlas"));
    let cases: [AfterAMerge<'_>; 11] = [
        (
            &[mai_lan],
            into_mai_lan("tran_thuy"),
            ("Person", "Trần Thủy"),
            Err("mai_lan"),
        ),
        (
            &[mai_lan],
            into_mai_lan("tran_thuy"),
            ("Person", "TRẦN  THỦY"),
            Err("mai_lan"),
        ),
        (
            &[mai_lan],
            into_mai_lan("tran_thuy"),
            ("Person", "Trần Thúy"),
            Ok("tran_thuy_2"),
        ),
        (
            &[mai_lan],
            into_mai_lan("tran_thuy"),
            ("Tool", "Trần Thủy"),
            Ok("tran_thuy_2"),
        ),
        // It had a numbered id, beside the one whose slug it shares.
        (
            &[mai_lan, thuy],
            into_mai_lan("tran_thuy_2"),
            ("Person", "Trần Thủy"),
            Err("mai_lan"),
        ),
        // A tool was merged into a person, so the name is free for a tool.
        (
            &[mai_lan],
            tool_merged("atlas"),
            ("Tool", "Atlas"),
            Ok("atlas_2"),
        ),
        (
            &[mai_lan],
            tool_merged("atlas_2"),
            ("Person", "Atlas"),
            Err("mai_lan"),
        ),
        (
            &[mai_lan],
            tool_merged("atlas_2"),
            ("Tool", "Atlas"),
            Ok("atlas"),
        ),
        // The one it went into is gone too.
        (
            &[thuy],
            into_mai_lan("tran_thuy_2"),
            ("Person", "Trần Thủy"),
            Ok("tran_thuy_3"),
        ),
        // No name was kept with an older merge, so its id says it.
        (
            &[mai_lan],
            merged("tran_thuy", "mai_lan", None),
            ("Person", "Trần Thủy"),
            Err("mai_lan"),
        ),
        (
            &[mai_lan],
            merged("tran_thuy_2", "mai_lan", None),
            ("Person", "Trần Thủy"),
            Ok("tran_thuy"),
        ),
    ];
    let mut wrong = Vec::new();
    for route in ["", "/attach"] {
        for (entities, record, (kind, name), expected) in &cases {
            let j = placed(entities);
            write(j.path(), "entities/retired.json", record.clone());
            let before = kept(j.path());
            let (status, answer) = add_by_name(j.path(), route, "work", kind, name).await;
            let right = match expected {
                Ok(id) => {
                    (status == 200 || status == 201)
                        && answer["id"] == *id
                        && saved_entities(j.path()).get(*id)
                            == Some(&((*name).to_owned(), (*kind).to_owned()))
                }
                Err(survivor) => {
                    answer["reason_code"] == "entity_merged"
                        && answer.to_string().contains(survivor)
                        && kept(j.path()) == before
                }
            };
            if !right {
                wrong.push(format!(
                    "{route:?}, {kind} {name:?} after {record}, not {expected:?}: {status} {answer}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// An answered suggestion isn't one set aside, and a name listed twice in a
/// question is one choice, so its card can still be answered.
#[tokio::test]
async fn the_review_lists_open_rows_and_answers_a_card_that_names_someone_twice() {
    let j = Journal::new();
    seed_entity(j.path(), "a", "Alice");
    let aside = json!({"suppression": {"reason": "stale", "at": "2026-01-01T00:00:00Z",
        "evidence_key": "stale:b"}, "history": [], "released": []});
    let suggested = |source: &str, status: &str| {
        json!({"facet": "work", "source": source, "source_slug": source, "target": "b",
            "target_slug": "b", "status": status, "review": aside.clone()})
    };
    let rows = format!(
        "{}\n{}\n",
        suggested("a", "open"),
        suggested("c", "dismissed")
    );
    write_raw(
        j.path(),
        "entities/review-candidates.jsonl",
        rows.as_bytes(),
    );
    let candidate = json!({"id": "a", "name": "Alice", "tier": 5, "score": 90.0});
    let row = record_ambiguity_observation(
        j.path(),
        &AmbiguityObservation {
            scope: json!({"kind": "journal"}),
            query: "Al".to_owned(),
            normalized_query: "al".to_owned(),
            observed_tier: 5,
            ranked_candidates: vec![candidate.clone(), candidate],
            origin: json!({"lane": "test"}),
        },
    )
    .unwrap();
    let (_, list) = call(j.path(), "/app/entities/api/review").await;
    let shown = list["set_aside_merge_candidates"].as_array().unwrap();
    assert_eq!(shown.len(), 1, "{list}");
    assert_eq!(shown[0]["source"], "a");
    let card = &list["ambiguity_cards"][0];
    assert_eq!(card["candidate_ids"], json!(["a"]));
    let (status, answer) = post(
        j.path(),
        "/app/entities/api/ambiguities/group-resolve",
        json!({"entity_id": "a", "member_ids": [row["ambiguity_id"]], "revision": card["revision"]}),
    )
    .await;
    assert_eq!(status, 200, "{answer}");
}
