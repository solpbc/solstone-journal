// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;
use rusqlite::trace::{TraceEvent, TraceEventCodes};
use rusqlite::{Connection, OpenFlags, params};
use solstone_core_indexer_store::db::{db_path, open_index};
use solstone_core_indexer_store::scan::scan_journal;

use crate::execute::{
    agents_with_connection_for_test, order_for_plan, search_with_connection_for_test,
};
use crate::test_support::reserve_temp_path;
use crate::{
    ActivityObservation, ActivityObservationRead, AdmittedCategory, CompileOutcome,
    ConnectionBoundary, ConnectionCorpusRefusal, ConnectionScope, ConnectionSearchRequest,
    CoverageState, IndexAccessError, IndexBuildCounts, IndexDegraded, Order, OwnerBoundary,
    QueryBoundary, SearchRequest, compile_query, coverage as owner_coverage,
    hit_at as owner_hit_at, indexed_entity_ids as owner_indexed_entity_ids, open_owner_index,
    read_activity_observation, search as owner_search, search_counts as owner_search_counts,
};

const REFERENCE_DATE: &str = "2026-01-07";
thread_local! {
    static SQL_TRACE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn record_sql(event: TraceEvent<'_>) {
    if let TraceEvent::Stmt(_, sql) = event {
        SQL_TRACE.with(|trace| trace.borrow_mut().push(sql.to_string()));
    }
}

fn reference_date() -> Date {
    Date::strptime("%Y-%m-%d", REFERENCE_DATE).expect("reference date")
}

fn temp_root(name: &str) -> PathBuf {
    reserve_temp_path(&format!("solstone-core-indexer-query-{name}"))
}

#[allow(clippy::too_many_arguments)]
fn insert(
    connection: &Connection,
    content: &str,
    path: &str,
    day: &str,
    facet: &str,
    agent: &str,
    stream: &str,
    idx: i64,
) {
    connection
        .execute(
            "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, '')",
            params![content, path, day, facet, agent, stream, idx],
        )
        .expect("seed chunk");
    record_chunk_source(connection);
}

/// Record the chunk just inserted in the path lookup, as every index writer
/// does in the same transaction.
fn record_chunk_source(connection: &Connection) {
    connection
        .execute(
            "INSERT OR REPLACE INTO chunk_sources(rowid, path, stream) \
             SELECT rowid, path, stream FROM chunks WHERE rowid = last_insert_rowid()",
            [],
        )
        .expect("record chunk source");
}

fn read_only(root: &Path) -> Connection {
    Connection::open_with_flags(db_path(root), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("open seeded database read-only")
}

fn seeded_root(name: &str) -> (PathBuf, Connection) {
    let root = temp_root(name);
    let connection = open_index(&root).expect("create test index");
    seed_complete_state(&connection);
    (root, connection)
}

fn building_root(name: &str) -> (PathBuf, Connection) {
    let root = temp_root(name);
    let connection = open_index(&root).expect("create test index");
    connection
        .execute(
            "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'building', 0, 0)",
            [],
        )
        .expect("seed building state");
    (root, connection)
}

fn absent_state_root(name: &str) -> (PathBuf, Connection) {
    let root = temp_root(name);
    let connection = open_index(&root).expect("create test index");
    (root, connection)
}

fn seed_complete_state(connection: &Connection) {
    connection
        .execute(
            "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'complete', 0, 0)",
            [],
        )
        .expect("seed complete state");
}

fn seed_classification(
    connection: &Connection,
    path: &str,
    category: &str,
    basis: &str,
    facet_ids: &[&str],
) {
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, ?2, ?3, 1, 0)",
            params![path, category, basis],
        )
        .expect("seed classification");
    for facet_id in facet_ids {
        connection
            .execute(
                "INSERT INTO chunk_classification_facets(path, facet_id) VALUES (?1, ?2)",
                params![path, facet_id],
            )
            .expect("seed classification facet");
    }
}

fn finish_classification(connection: &Connection) {
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, '', 1, 0, NULL, 0)",
            [],
        )
        .expect("finish classification");
}

fn connection_boundary(categories: &[&str], scope: ConnectionScope) -> ConnectionBoundary {
    ConnectionBoundary::from_category_tokens(categories, scope).expect("connection boundary")
}

fn connection_search(
    root: &Path,
    boundary: &ConnectionBoundary,
    query: &str,
) -> crate::ConnectionSearchResponse {
    crate::search_connection(
        root,
        boundary,
        &ConnectionSearchRequest {
            query: query.to_string(),
            limit: 50,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .expect("connection search")
}

fn request(query: &str) -> SearchRequest {
    SearchRequest::new(query, Order::Relevance)
}

fn search(
    journal: &Path,
    request: &SearchRequest,
    reference_date: Date,
) -> Result<crate::SearchResponse, IndexAccessError> {
    owner_search(journal, OwnerBoundary, request, reference_date)
}

fn search_counts(
    journal: &Path,
    request: &SearchRequest,
    reference_date: Date,
) -> Result<crate::CountsResponse, IndexAccessError> {
    owner_search_counts(journal, OwnerBoundary, request, reference_date)
}

fn hit_at(journal: &Path, path: &str, idx: i64) -> Result<bool, IndexAccessError> {
    owner_hit_at(journal, QueryBoundary::Owner, path, idx)
}

fn agents(journal: &Path) -> Result<Vec<String>, IndexAccessError> {
    crate::agents(journal, QueryBoundary::Owner)
}

fn coverage(journal: &Path) -> Result<crate::CoverageResponse, IndexAccessError> {
    owner_coverage(journal, QueryBoundary::Owner)
}

fn indexed_entity_ids(
    journal: &Path,
) -> Result<std::collections::BTreeSet<String>, IndexAccessError> {
    owner_indexed_entity_ids(journal, QueryBoundary::Owner)
}

fn building_degraded(files: u64, chunks: u64) -> IndexDegraded {
    IndexDegraded::Building {
        state_schema_version: 1,
        recorded_counts: IndexBuildCounts {
            files: 0,
            chunks: 0,
        },
        observed_counts: IndexBuildCounts { files, chunks },
    }
}

#[test]
fn request_deserialization_rejects_unknown_order() {
    let valid: SearchRequest =
        serde_json::from_str(r#"{"query":"needle","limit":10,"offset":0,"order":"recency"}"#)
            .expect("recency is a request order");
    assert_eq!(valid.order, Order::Recency);
    assert!(
        serde_json::from_str::<SearchRequest>(
            r#"{"query":"needle","limit":10,"offset":0,"order":"unexpected_order"}"#
        )
        .is_err()
    );
}

/// Deliberately wrong: this is the defect D0/AC9a guard against.
fn order_from_compile_outcome_for_test(outcome: &CompileOutcome) -> Order {
    match outcome {
        CompileOutcome::Compiled { .. } => Order::Relevance,
        CompileOutcome::NoInput
        | CompileOutcome::FiltersOnly
        | CompileOutcome::NoTokenizableTerm => Order::Relevance,
    }
}

#[test]
fn absent_index_is_classified_without_creating_it() {
    let root = temp_root("absent");
    let error = search(&root, &request("needle"), reference_date()).expect_err("missing index");
    assert!(matches!(error, IndexAccessError::Absent { .. }));
    assert!(!root.join("indexer").exists());
}

#[test]
fn transaction_decimal_checks_the_live_amount_before_counting_and_paging() {
    let root = temp_root("decimal-field");
    let dir = root.join("chronicle/20260107/lunchmoney.123/120000_300");
    fs::create_dir_all(&dir).unwrap();
    let rows = dir.join("transaction_rows.jsonl");
    let row = |payee: &str, amount: &str| serde_json::json!({"date":"2026-01-07","payee":payee,"amount":amount,"currency":"usd"});
    let near = row("Cafe", "4.7501");
    let crossed = row("Store 4", "75.0000");
    let first = row("First", "4.7500");
    let last = row("Last", "4.75");
    let run = |term: &str, offset: usize| {
        let mut req = request(term);
        req.relax = true;
        req.counts = true;
        req.limit = 1;
        req.offset = offset;
        req.transactions = crate::TransactionSearch::Only;
        search(&root, &req, reference_date()).unwrap()
    };
    fs::write(&rows, format!("{near}\n{crossed}\n")).unwrap();
    scan_journal(&root, true).unwrap();
    for term in [
        "4.75",
        "4.750",
        "4.7500",
        "$4.750",
        "Store 4.75",
        "Cafe $4.75?",
        "4,75",
    ] {
        assert_eq!(run(term, 0).total, Some(0), "{term}");
    }
    fs::write(&rows, format!("{near}\n{first}\n{last}\n{crossed}\n")).unwrap();
    scan_journal(&root, true).unwrap();
    for term in [
        "4.75",
        "4.750",
        "4.7500",
        "$4.750",
        "4.7500000",
        "$4.75?",
        "4,75",
    ] {
        let page = run(term, 0);
        assert_eq!(page.total, Some(2), "{term} {page:?}");
        assert_eq!(page.counts.unwrap().total, 2);
        let other = run(term, 1);
        assert_ne!(page.results[0].id, other.results[0].id);
        assert!(run(term, 2).results.is_empty());
    }
    assert_eq!(run("First 4.750", 0).total, Some(1));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn transaction_decimals_preserve_word_relaxation_on_other_kinds() {
    let (root, connection) = seeded_root("decimal-text");
    for (idx, text) in ["release notes", "a crowd", "about 4.75"]
        .into_iter()
        .enumerate()
    {
        insert(
            &connection,
            text,
            "20260107/default/120000_300/note_transcript.md",
            "20260107",
            "",
            "notes",
            "default",
            idx as i64,
        );
    }
    drop(connection);
    for term in ["release 2.0.115", "crowd 1,200", "crowd 1.200"] {
        let mut req = request(term);
        req.relax = true;
        let page = search(&root, &req, reference_date()).unwrap();
        assert!(page.relaxed, "{term}");
        assert_eq!(page.results.len(), 1, "{term}");
    }
    assert!(
        search(&root, &request("4.750"), reference_date())
            .unwrap()
            .results
            .is_empty()
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn transaction_sense_stays_out_of_search_and_stale_entry_reads() {
    let (root, connection) = seeded_root("transaction-sense");
    let path = "20260107/lunchmoney.123/120000_300/talents/sense.json";
    let file = root.join("chronicle").join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(&file, r#"{"activity_summary":"Cedar Cafe"}"#).unwrap();
    fs::write(
        file.with_file_name("shape.json"),
        r#"{"sense.json":"Sense"}"#,
    )
    .unwrap();
    assert!(!solstone_core_indexer_store::scan::publication_path_is_indexable(&root, &file));
    // Simulate a row left behind until a rescan.
    connection
        .execute("INSERT INTO files(path,mtime) VALUES (?1,0)", [path])
        .unwrap();
    insert(
        &connection,
        "Cedar Cafe",
        path,
        "20260107",
        "",
        "sense",
        "lunchmoney.123",
        0,
    );
    insert(
        &connection,
        "Cedar Grove",
        "20260107/default/120000_300/talents/sense.json",
        "20260107",
        "",
        "sense",
        "default",
        0,
    );
    drop(connection);
    let hits = search(&root, &request("Cedar"), reference_date()).unwrap();
    assert_eq!(hits.results.len(), 1);
    assert!(hits.results[0].text.contains("Grove"));
    assert_eq!(
        search_counts(&root, &request("Cedar"), reference_date())
            .unwrap()
            .total,
        1
    );
    assert!(!hit_at(&root, path, 0).unwrap());
    scan_journal(&root, true).unwrap();
    let count: i64 = read_only(&root)
        .query_row("SELECT COUNT(*) FROM chunks WHERE path=?", [path], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(count, 0);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn exact_hit_lookup_requires_both_indexed_path_and_chunk_index() {
    let (root, connection) = seeded_root("exact-hit");
    insert(
        &connection,
        "indexed note",
        "notes/with:colon.txt",
        "20260107",
        "work",
        "operator",
        "default",
        7,
    );
    drop(connection);

    assert!(hit_at(&root, "notes/with:colon.txt", 7).expect("exact hit query"));
    assert!(!hit_at(&root, "notes/with:colon.txt", 8).expect("different index query"));
    assert!(!hit_at(&root, "notes/missing.txt", 7).expect("different path query"));
    fs::remove_dir_all(root).expect("cleanup exact hit index");
}

#[test]
fn untokenizable_query_succeeds_without_an_index() {
    let root = temp_root("untokenizable");
    let response =
        search(&root, &request("📅"), reference_date()).expect("not tokenizable succeeds");
    assert!(response.results.is_empty());
    assert_eq!(response.reason.as_deref(), Some("not_tokenizable"));
    assert_eq!(response.cleaned_query, "📅");
    assert_eq!(response.order, Order::Recency);
    assert!(!root.join("indexer").exists());
}

mod country_week {
    use super::*;

    #[test]
    fn week_search_and_counts_follow_the_country_without_moving_explicit_dates() {
        let (root, connection) = seeded_root("week-search");
        for day in ["20260103", "20260104", "20260105"] {
            insert(
                &connection,
                "meeting",
                &format!("notes/{day}.md"),
                day,
                "work",
                "flow",
                "default",
                0,
            );
        }
        drop(connection);
        fs::create_dir_all(root.join("config")).unwrap();
        for (country, expected) in [("US", 2), ("ES", 1), ("EG", 3)] {
            fs::write(
                root.join("config/journal.json"),
                serde_json::json!({"identity":{"region":country}}).to_string(),
            )
            .unwrap();
            let mut req = request("meeting this week");
            let hits = search(&root, &req, reference_date()).unwrap();
            assert_eq!(hits.results.len(), expected, "{country}");
            let counts = search_counts(&root, &req, reference_date()).unwrap();
            assert_eq!(counts.total, expected as u64);
            assert!(
                hits.results
                    .iter()
                    .all(|hit| counts.days.contains_key(&hit.metadata.day))
            );
            let last = search(&root, &request("meeting last week"), reference_date()).unwrap();
            assert_eq!(last.results.len(), 3 - expected);
            req.day_from = Some("20260103".into());
            req.day_to = Some("20260104".into());
            assert_eq!(
                search(&root, &req, reference_date()).unwrap().results.len(),
                2
            );
            req.day = Some("20260104".into());
            assert_eq!(
                search(&root, &req, reference_date()).unwrap().results[0]
                    .metadata
                    .day,
                "20260104"
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
}

#[test]
fn search_response_reports_temporal_stripped_cleaned_query() {
    let (root, connection) = seeded_root("cleaned-query");
    insert(
        &connection,
        "meeting notes from yesterday",
        "notes/yesterday.md",
        "20260106",
        "work",
        "flow",
        "default",
        0,
    );
    insert(
        &connection,
        "meeting notes from earlier",
        "notes/earlier.md",
        "20260105",
        "work",
        "flow",
        "default",
        1,
    );
    drop(connection);

    let plain = search(&root, &request("meeting"), reference_date()).expect("plain search");
    assert_eq!(plain.cleaned_query, "meeting");

    let temporal_request = request("meeting yesterday");
    let compilation = compile_query(&temporal_request.query, reference_date(), || {
        jiff::civil::Weekday::Sunday
    });
    assert_eq!(compilation.temporal.remaining_text, "meeting");
    assert_eq!(compilation.temporal.day_from.as_deref(), Some("20260106"));
    assert_eq!(compilation.temporal.day_to.as_deref(), Some("20260106"));
    let temporal = search(&root, &temporal_request, reference_date()).expect("temporal search");
    assert_eq!(temporal.cleaned_query, "meeting");
    assert_eq!(temporal.results.len(), 1);
    assert_eq!(temporal.results[0].metadata.day, "20260106");
    fs::remove_dir_all(root).expect("cleanup cleaned query index");
}

#[test]
fn empty_and_undated_indexes_have_distinct_states() {
    let (empty_root, empty_connection) = seeded_root("empty");
    drop(empty_connection);
    assert!(matches!(
        coverage(&empty_root),
        Err(IndexAccessError::Empty { .. })
    ));
    fs::remove_dir_all(&empty_root).expect("cleanup empty index");

    let (root, connection) = seeded_root("undated");
    insert(
        &connection,
        "undated content",
        "notes/undated.md",
        "",
        "",
        "note",
        "",
        0,
    );
    drop(connection);
    assert_eq!(
        coverage(&root).expect("coverage"),
        crate::CoverageResponse {
            state: CoverageState::NoDatedChunks,
            start: None,
            end: None,
            degraded: None,
        }
    );
    fs::remove_dir_all(root).expect("cleanup undated index");
}

#[test]
fn an_index_holding_only_later_days_answers_zero_results_not_empty() {
    let (root, connection) = seeded_root("only-later-days");
    insert(
        &connection,
        "needle listed far ahead",
        "notes/ahead.md",
        "99990101",
        "work",
        "note",
        "planner",
        0,
    );
    drop(connection);

    let response = search(&root, &request("needle"), reference_date()).expect("search");
    assert!(response.results.is_empty());
    let counts = search_counts(&root, &request("needle"), reference_date()).expect("counts");
    assert_eq!(counts.total, 0);
    assert_eq!(agents(&root).expect("agents"), Vec::<String>::new());
    assert_eq!(
        coverage(&root).expect("coverage").state,
        CoverageState::NoDatedChunks
    );
    fs::remove_dir_all(root).expect("cleanup only-later-days index");
}

#[test]
fn indexed_entity_ids_are_distinct_and_exclude_detected_rows() {
    let root = temp_root("indexed-entity-ids");
    write_rel(
        &root,
        "entities/alice/entity.json",
        r#"{"id":"alice","name":"Alice","type":"Person"}"#,
    );
    write_rel(
        &root,
        "entities/beta/entity.json",
        r#"{"id":"beta","name":"Beta","type":"Tool"}"#,
    );
    write_rel(
        &root,
        "facets/work/entities/alice/entity.json",
        r#"{"entity_id":"alice","description":"Works with the platform team."}"#,
    );
    write_rel(
        &root,
        "facets/work/entities/20260101.jsonl",
        r#"{"type":"Person","name":"Alice","description":"Mentioned today."}"#,
    );
    scan_journal(&root, true).expect("scan journal");

    assert_eq!(
        indexed_entity_ids(&root).expect("indexed entity ids"),
        ["alice".to_owned(), "beta".to_owned()]
            .into_iter()
            .collect()
    );

    fs::remove_dir_all(root).expect("cleanup indexed entity ids");
}

#[test]
fn building_state_is_reported_across_search_counts_and_coverage() {
    let (root, connection) = building_root("building-degraded");
    insert(
        &connection,
        "needle while indexing",
        "notes/building.md",
        "20260107",
        "work",
        "flow",
        "default",
        0,
    );
    drop(connection);

    let expected = building_degraded(0, 1);
    assert_eq!(
        search(&root, &request("needle"), reference_date())
            .expect("search")
            .degraded,
        Some(expected.clone())
    );
    assert_eq!(
        search_counts(&root, &request("needle"), reference_date())
            .expect("counts")
            .degraded,
        Some(expected.clone())
    );
    assert_eq!(coverage(&root).expect("coverage").degraded, Some(expected));
    fs::remove_dir_all(root).expect("cleanup building degraded index");
}

#[test]
fn absent_state_is_reported_as_unknown_across_read_responses() {
    let (root, connection) = absent_state_root("unknown-degraded");
    insert(
        &connection,
        "needle without a state row",
        "notes/unknown.md",
        "20260107",
        "work",
        "flow",
        "default",
        0,
    );
    drop(connection);

    assert_eq!(
        search(&root, &request("needle"), reference_date())
            .expect("search")
            .degraded,
        Some(IndexDegraded::Unknown)
    );
    assert_eq!(
        search_counts(&root, &request("needle"), reference_date())
            .expect("counts")
            .degraded,
        Some(IndexDegraded::Unknown)
    );
    assert_eq!(
        coverage(&root).expect("coverage").degraded,
        Some(IndexDegraded::Unknown)
    );
    fs::remove_dir_all(root).expect("cleanup unknown degraded index");
}

#[test]
fn complete_state_is_omitted_across_read_responses() {
    let (root, connection) = seeded_root("complete-degraded");
    insert(
        &connection,
        "needle after indexing",
        "notes/complete.md",
        "20260107",
        "work",
        "flow",
        "default",
        0,
    );
    drop(connection);

    assert_eq!(
        search(&root, &request("needle"), reference_date())
            .expect("search")
            .degraded,
        None
    );
    assert_eq!(
        search_counts(&root, &request("needle"), reference_date())
            .expect("counts")
            .degraded,
        None
    );
    assert_eq!(coverage(&root).expect("coverage").degraded, None);
    fs::remove_dir_all(root).expect("cleanup complete degraded index");
}

#[test]
fn browse_uses_recency_and_rowid_instead_of_bm25_ties() {
    let (root, connection) = seeded_root("recency");
    for day in 1..=7 {
        for idx in 0..3 {
            let date = format!("2026010{day}");
            insert(
                &connection,
                "browse fixture",
                &format!("{date}/default/090000_60/talents/{idx}.md"),
                &date,
                "work",
                "flow",
                "default",
                idx,
            );
        }
    }
    drop(connection);

    let mut first_page = request("");
    first_page.limit = 5;
    let first = search(&root, &first_page, reference_date()).expect("browse results");
    assert_eq!(first.order, Order::Recency);
    assert_eq!(
        first
            .results
            .iter()
            .map(|hit| hit.metadata.day.as_str())
            .collect::<Vec<_>>(),
        vec!["20260107", "20260107", "20260107", "20260106", "20260106"]
    );

    let mut second_page = first_page.clone();
    second_page.offset = 5;
    let second = search(&root, &second_page, reference_date()).expect("next browse page");
    let mut full_request = first_page.clone();
    full_request.limit = 10;
    let full = search(&root, &full_request, reference_date()).expect("full browse page");
    let paged_ids: Vec<&str> = first
        .results
        .iter()
        .chain(&second.results)
        .map(|hit| hit.id.as_str())
        .collect();
    let full_ids: Vec<&str> = full.results.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(paged_ids, full_ids);

    let old_connection = read_only(&root);
    let old_order: Vec<String> = old_connection
        .prepare("SELECT day FROM chunks ORDER BY bm25(chunks) ASC LIMIT 12")
        .expect("prepare old ordering")
        .query_map([], |row| row.get(0))
        .expect("query old ordering")
        .collect::<Result<_, _>>()
        .expect("collect old ordering");
    assert_eq!(old_order.first().map(String::as_str), Some("20260101"));
    assert_ne!(old_order[0], first.results[0].metadata.day);
    drop(old_connection);
    fs::remove_dir_all(root).expect("cleanup recency index");
}

#[test]
fn connection_recency_uses_day_path_idx_and_start_after_not_rowid() {
    const Z_PATH: &str = "20260107/import.audio/120000_60/z_transcript.md";
    const M_PATH: &str = "20260107/import.audio/120000_60/m_transcript.md";
    let (root, connection) = seeded_root("connection-recency-start-after");
    for (path, idx) in [(Z_PATH, 1), (Z_PATH, 0), (M_PATH, 9)] {
        insert(
            &connection,
            "connection-recency",
            path,
            "20260107",
            "",
            "fixture-stream",
            "fixture-stream",
            idx,
        );
    }
    seed_classification(&connection, Z_PATH, "transcripts", "journal_wide", &[]);
    seed_classification(&connection, M_PATH, "transcripts", "journal_wide", &[]);
    finish_classification(&connection);
    drop(connection);

    let boundary = connection_boundary(&["Transcripts"], ConnectionScope::WholeJournal);
    let request = ConnectionSearchRequest {
        query: "connection-recency".to_owned(),
        limit: 2,
        order: Order::Recency,
        ..ConnectionSearchRequest::default()
    };
    let first = crate::search_connection(&root, &boundary, &request, reference_date()).unwrap();
    let first_coordinates = first
        .results
        .iter()
        .map(|hit| (hit.metadata.path.as_str(), hit.metadata.idx))
        .collect::<Vec<_>>();
    assert_eq!(first_coordinates, [(Z_PATH, 1), (Z_PATH, 0)]);

    let anchor = first.results.last().unwrap();
    let second = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            start_after: Some(crate::ConnectionStartAfter {
                day: anchor.metadata.day.clone(),
                path: anchor.metadata.path.clone(),
                idx: anchor.metadata.idx,
                score_bits: None,
            }),
            ..request
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(
        second
            .results
            .iter()
            .map(|hit| (hit.metadata.path.as_str(), hit.metadata.idx))
            .collect::<Vec<_>>(),
        [(M_PATH, 9)]
    );
    fs::remove_dir_all(root).expect("cleanup connection recency index");
}

/// Every page of a connection's recency search for `query`, two hits at a
/// time, as (day, path, idx).
fn connection_pages(root: &Path, query: &str) -> Vec<Vec<(String, String, i64)>> {
    let boundary = connection_boundary(&["Transcripts"], ConnectionScope::WholeJournal);
    let mut pages = Vec::new();
    let mut start_after = None;
    loop {
        let response = crate::search_connection(
            root,
            &boundary,
            &ConnectionSearchRequest {
                query: query.to_owned(),
                limit: 2,
                order: Order::Recency,
                start_after: start_after.clone(),
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
        )
        .expect("connection search");
        let page: Vec<_> = response
            .results
            .iter()
            .map(|hit| {
                (
                    hit.metadata.day.clone(),
                    hit.metadata.path.clone(),
                    hit.metadata.idx,
                )
            })
            .collect();
        let Some(last) = response.results.last() else {
            break;
        };
        start_after = Some(crate::ConnectionStartAfter {
            day: last.metadata.day.clone(),
            path: last.metadata.path.clone(),
            idx: last.metadata.idx,
            score_bits: None,
        });
        pages.push(page);
    }
    pages
}

#[test]
fn connection_recency_from_the_path_lookup_keys_answers_as_the_rows_do() {
    const UNDATED: &str = "20260101/import.audio/090000_60/d_transcript.md";
    let (root, connection) = seeded_root("connection-keys");
    let rows = [
        ("20260101/default/100000_60/talents/audio.md", "20260101", 0),
        ("20260101/default/100000_60/talents/audio.md", "20260101", 1),
        ("20260103/default/100000_60/talents/audio.md", "20260103", 0),
        (
            "20260102/import.audio/100000_60/c_transcript.md",
            "20260102",
            0,
        ),
        (
            "20260102/import.audio/100000_60/c_transcript.md",
            "20260104",
            1,
        ),
        (UNDATED, "", 0),
        ("20260105/default/100000_60/talents/audio.md", "20260105", 2),
    ];
    for (path, day, idx) in rows {
        insert(&connection, "copper kettle", path, day, "", "flow", "", idx);
    }
    // Newest of all, and refused without an admission: the keys' first
    // candidates are refused by the plan, so the search reads past them.
    let names = "20260106/default/100000_60/talents/possible_names.json";
    for idx in 0..3 {
        insert(
            &connection,
            "possible name: copper",
            names,
            "20260106",
            "",
            "possible_names",
            "default",
            idx,
        );
    }
    // Body data, which a connection without the body permission is only told
    // it would have found.
    let body = "20260102/body.md";
    insert(
        &connection,
        "copper reading",
        body,
        "20260102",
        "",
        "body",
        "",
        0,
    );
    for path in rows.iter().map(|row| row.0).chain([names, body]) {
        if connection
            .query_row(
                "SELECT 1 FROM chunk_classification WHERE path = ?1",
                [path],
                |_| Ok(()),
            )
            .is_err()
        {
            seed_classification(&connection, path, "transcripts", "journal_wide", &[]);
        }
    }
    finish_classification(&connection);
    drop(connection);

    let set_keys_ready = |ready: i64| {
        Connection::open(db_path(&root))
            .expect("open writer")
            .execute("UPDATE chunk_source_keys SET ready = ?1", [ready])
            .expect("set keys readiness");
    };
    let withheld = |query: &str| {
        crate::connection_search_withheld_body(
            &root,
            &connection_boundary(&["Transcripts", "Body"], ConnectionScope::WholeJournal),
            &ConnectionSearchRequest {
                query: query.to_owned(),
                limit: 1,
                relax: true,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
            std::sync::Arc::new(|_: &str, _: i64, _: &str| true),
            None,
            None,
        )
        .expect("withheld body probe")
    };
    let keyed = (
        connection_pages(&root, "copper"),
        withheld("copper"),
        withheld("kettle"),
    );
    let blank = connection_pages(&root, "");
    set_keys_ready(0);
    assert_eq!(blank, connection_pages(&root, ""));
    assert_eq!(blank, keyed.0);
    let from_rows = connection_pages(&root, "copper");
    assert_eq!(keyed, (from_rows.clone(), true, false));
    assert_eq!((withheld("copper"), withheld("kettle")), (true, false));
    assert_eq!(
        from_rows.concat().len(),
        rows.len(),
        "every row but the refused possible names"
    );

    // A matched row the lookup doesn't hold, as a binary from before it
    // wrote, reads the rows instead.
    set_keys_ready(1);
    Connection::open(db_path(&root))
        .expect("open writer")
        .execute("DELETE FROM chunk_sources WHERE path = ?1", [UNDATED])
        .expect("drop a lookup row");
    assert_eq!(connection_pages(&root, "copper"), from_rows);
    assert_eq!(connection_pages(&root, ""), blank);
    fs::remove_dir_all(root).expect("cleanup connection keys index");
}

#[test]
fn relevance_pagination_uses_rowid_without_gaps_or_repeats() {
    let (root, connection) = seeded_root("relevance-pagination");
    for idx in 0..12 {
        insert(
            &connection,
            "needle",
            &format!("notes/relevance-{idx}.md"),
            "20260101",
            "work",
            "flow",
            "default",
            idx,
        );
    }
    drop(connection);

    let mut first_page = request("needle");
    first_page.limit = 6;
    let first = search(&root, &first_page, reference_date()).expect("first relevance page");
    assert_eq!(first.order, Order::Relevance);
    assert_eq!(first.results.len(), 6);

    let mut second_page = first_page.clone();
    second_page.offset = 6;
    let second = search(&root, &second_page, reference_date()).expect("second relevance page");
    assert_eq!(second.results.len(), 6);

    let mut full_request = first_page.clone();
    full_request.limit = 12;
    let full = search(&root, &full_request, reference_date()).expect("full relevance page");
    let paged_ids: Vec<&str> = first
        .results
        .iter()
        .chain(&second.results)
        .map(|hit| hit.id.as_str())
        .collect();
    let full_ids: Vec<&str> = full.results.iter().map(|hit| hit.id.as_str()).collect();
    assert_eq!(paged_ids, full_ids);
    fs::remove_dir_all(root).expect("cleanup relevance pagination index");
}

#[test]
fn final_plan_order_is_falsifiable_against_compile_outcome_and_request_intent() {
    let (root, connection) = seeded_root("order-counterfactual");
    insert(
        &connection,
        "dated browse row",
        "20260106/default/090000_60/talents/flow.md",
        "20260106",
        "work",
        "flow",
        "default",
        0,
    );
    drop(connection);

    let filter_only = request("yesterday");
    let filter_only_compilation = compile_query(&filter_only.query, reference_date(), || {
        jiff::civil::Weekday::Sunday
    });
    let filter_only_response = search(&root, &filter_only, reference_date()).expect("filter-only");
    assert_eq!(filter_only_response.order, Order::Recency);
    assert_eq!(
        order_from_compile_outcome_for_test(&filter_only_compilation.outcome),
        Order::Relevance
    );
    assert_eq!(filter_only.order, Order::Relevance);

    let mut rung_three = request("what did i do yesterday");
    rung_three.relax = true;
    let compilation = compile_query(&rung_three.query, reference_date(), || {
        jiff::civil::Weekday::Sunday
    });
    assert!(matches!(
        compilation.outcome,
        CompileOutcome::Compiled { .. }
    ));
    let response = search(&root, &rung_three, reference_date()).expect("rung three result");
    assert!(response.relaxed);
    assert_eq!(response.order, Order::Recency);
    assert_eq!(
        order_from_compile_outcome_for_test(&compilation.outcome),
        Order::Relevance
    );
    assert_eq!(order_for_plan(false), Order::Recency);
    fs::remove_dir_all(root).expect("cleanup counterfactual index");
}

#[test]
fn relevance_uses_live_match() {
    let (root, connection) = seeded_root("relevance");
    insert(
        &connection,
        "needle needle",
        "notes/first.md",
        "20260101",
        "",
        "flow",
        "default",
        0,
    );
    insert(
        &connection,
        "other needle",
        "notes/needle.md",
        "20260102",
        "work",
        "flow",
        "",
        0,
    );
    drop(connection);
    let response = search(&root, &request("needle"), reference_date()).expect("term search");
    assert_eq!(response.order, Order::Relevance);
    assert_eq!(response.results.len(), 2);
    fs::remove_dir_all(root).expect("cleanup relevance index");
}

#[test]
fn search_prepares_no_distinct_path_statement() {
    let (root, mut connection) = seeded_root("no-distinct-path");
    insert(
        &connection,
        "needle",
        "notes/needle.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    SQL_TRACE.with(|trace| trace.borrow_mut().clear());
    connection
        .trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(record_sql))
        .expect("install the statement trace");
    let response = search_with_connection_for_test(
        connection,
        db_path(&root),
        &request("needle"),
        reference_date(),
    )
    .expect("search with trace");
    assert_eq!(response.0.results.len(), 1);
    assert!(SQL_TRACE.with(|trace| {
        trace
            .borrow()
            .iter()
            .all(|sql| !sql.contains("SELECT DISTINCT path"))
    }));
    fs::remove_dir_all(root).expect("cleanup trace index");
}

#[test]
fn counts_only_run_when_requested() {
    let (root, connection) = seeded_root("counts");
    insert(
        &connection,
        "needle child",
        "20260101/default/090000_60/talents/flow.md",
        "20260101",
        "work",
        "flow",
        "default",
        0,
    );
    insert(
        &connection,
        "needle second child",
        "20260102/default/100000_60/talents/news.md",
        "20260102",
        "work",
        "news",
        "default",
        0,
    );
    drop(connection);

    let connection = read_only(&root);
    let no_counts = request("needle");
    let (response, counters) =
        search_with_connection_for_test(connection, db_path(&root), &no_counts, reference_date())
            .expect("search without counts");
    assert_eq!(counters.aggregate_calls, 0);
    assert_eq!(response.total, None);
    assert_eq!(response.results.len(), 2);

    let connection = read_only(&root);
    let mut with_counts = request("needle");
    with_counts.counts = true;
    let (response, counters) =
        search_with_connection_for_test(connection, db_path(&root), &with_counts, reference_date())
            .expect("search with counts");
    assert_eq!(counters.aggregate_calls, 1);
    assert_eq!(response.total, Some(2));
    let counts = response.counts.expect("counts response");
    assert_eq!(counts.total, 2);
    assert_eq!(counts.agents.get("flow"), Some(&1));
    assert_eq!(counts.agents.get("news"), Some(&1));

    let independent =
        search_counts(&root, &with_counts, reference_date()).expect("independent counts");
    assert_eq!(independent.total, 2);
    assert_eq!(independent.agents.get("flow"), Some(&1));
    assert_eq!(independent.agents.get("news"), Some(&1));
    fs::remove_dir_all(root).expect("cleanup count index");
}

#[test]
fn agents_are_explicit_and_search_never_queries_them() {
    let (root, connection) = seeded_root("agents");
    insert(
        &connection,
        "needle",
        "notes/needle.md",
        "20260101",
        "",
        "Flow",
        "",
        0,
    );
    insert(
        &connection,
        "other",
        "notes/empty-agent.md",
        "20260101",
        "",
        "",
        "",
        0,
    );
    drop(connection);

    let (response, counters) = search_with_connection_for_test(
        read_only(&root),
        db_path(&root),
        &request("needle"),
        reference_date(),
    )
    .expect("search");
    assert_eq!(response.results.len(), 1);
    assert_eq!(counters.agents_calls, 0);
    let (agents, counters) =
        agents_with_connection_for_test(read_only(&root), db_path(&root)).expect("agents query");
    assert_eq!(agents, vec!["Flow"]);
    assert_eq!(counters.agents_calls, 1);
    fs::remove_dir_all(root).expect("cleanup agents index");
}

#[test]
fn unicode_ladder_never_rescues_an_unrelated_row() {
    let (root, connection) = seeded_root("unicode-ladder");
    insert(
        &connection,
        "José handoff",
        "notes/jose.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    insert(
        &connection,
        "unrelated meeting",
        "notes/unrelated.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    drop(connection);
    let mut query = request("qué José");
    query.relax = true;
    let response = search(&root, &query, reference_date()).expect("unicode ladder");
    assert!(response.relaxed);
    assert_eq!(response.results.len(), 1);
    assert_eq!(response.results[0].metadata.path, "notes/jose.md");
    fs::remove_dir_all(root).expect("cleanup unicode ladder index");
}

#[test]
fn relaxation_bails_for_a_bare_operator() {
    let (root, connection) = seeded_root("operator-bail");
    insert(
        &connection,
        "needle",
        "notes/needle.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    drop(connection);

    let mut query = request("what AND needle");
    query.relax = true;
    let response = search(&root, &query, reference_date()).expect("operator query");
    assert!(response.results.is_empty());
    assert!(!response.relaxed);
    fs::remove_dir_all(root).expect("cleanup operator index");
}

#[test]
fn relaxation_bails_for_balanced_quotes() {
    let (root, connection) = seeded_root("balanced-quote-bail");
    insert(
        &connection,
        "needle",
        "notes/needle.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    drop(connection);

    let mut query = request("\"what\" needle");
    query.relax = true;
    let response = search(&root, &query, reference_date()).expect("balanced quote query");
    assert!(response.results.is_empty());
    assert!(!response.relaxed);
    fs::remove_dir_all(root).expect("cleanup balanced quote index");
}

#[test]
fn relaxation_strips_an_odd_quote_count_before_retrying() {
    let (root, connection) = seeded_root("odd-quote-relax");
    insert(
        &connection,
        "needle",
        "notes/needle.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    drop(connection);

    let mut query = request("what \"needle");
    query.relax = true;
    let response = search(&root, &query, reference_date()).expect("odd quote query");
    assert_eq!(response.results.len(), 1);
    assert!(response.relaxed);
    fs::remove_dir_all(root).expect("cleanup odd quote index");
}

fn write_rel(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    fs::write(path, text).expect("write fixture");
}

fn chronicle_tree(root: &Path) -> Vec<(String, Vec<u8>)> {
    let chronicle = root.join("chronicle");
    let mut entries = Vec::new();
    fn walk(dir: &Path, base: &Path, entries: &mut Vec<(String, Vec<u8>)>) {
        let mut children: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap())
            .collect();
        children.sort_by_key(|entry| entry.file_name());
        for child in children {
            let path = child.path();
            if path.is_dir() {
                walk(&path, base, entries);
            } else {
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_str()
                    .unwrap()
                    .replace('\\', "/");
                entries.push((rel, fs::read(&path).unwrap()));
            }
        }
    }
    if chronicle.is_dir() {
        walk(&chronicle, &chronicle, &mut entries);
    }
    entries
}

fn count_path(conn: &Connection, table: &str, path: &str) -> i64 {
    conn.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE path=?1"),
        [path],
        |row| row.get(0),
    )
    .expect("count path")
}

fn seed_file_row(conn: &Connection, path: &str) {
    conn.execute("INSERT INTO files(path, mtime) VALUES (?1, 1)", [path])
        .expect("seed files row");
}

fn seed_chunk(
    conn: &Connection,
    content: &str,
    path: &str,
    day: &str,
    agent: &str,
    stream: Option<&str>,
) {
    conn.execute(
        "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
         VALUES (?1, ?2, ?3, '', ?4, ?5, 0, '')",
        params![content, path, day, agent, stream],
    )
    .expect("seed chunk");
    record_chunk_source(conn);
}

#[test]
fn search_excludes_authored_chat_rows_and_leaves_cleanup_to_indexing() {
    let (root, connection) = seeded_root("purge-authored-chat");

    const PATH_A: &str = "20260508/chat/120000_300/chat.jsonl";
    const PATH_B: &str = "20260509/chat/130000_300/chat.jsonl";
    const PATH_C: &str = "20260508/talents/chat.md";
    const PATH_D: &str = "20260508/import.chatgpt/thread/conversation_transcript.jsonl";
    const PATH_E: &str = "facets/chat/logs/chat.jsonl";
    const TOKEN_A: &str = "NeedADiffNullStream";
    const TOKEN_B: &str = "NeedADiffChatStream";
    const TOKEN_C: &str = "TalentChatMdControl";
    const TOKEN_D: &str = "ImportChatgptControl";
    const TOKEN_E: &str = "FacetsChatActionLogControl";
    const MATCH_ALL: &str = "NeedADiffNullStream OR NeedADiffChatStream OR TalentChatMdControl OR ImportChatgptControl OR FacetsChatActionLogControl";

    write_rel(
        &root,
        &format!("chronicle/{PATH_A}"),
        &format!(r#"{{"kind":"owner_message","ts":1,"text":"{TOKEN_A}"}}"#),
    );
    write_rel(
        &root,
        &format!("chronicle/{PATH_B}"),
        &format!(r#"{{"kind":"owner_message","ts":1,"text":"{TOKEN_B}"}}"#),
    );
    write_rel(
        &root,
        "chronicle/20260509/chat/130000_300/stream.json",
        r#"{"stream":"chat"}"#,
    );
    write_rel(
        &root,
        &format!("chronicle/{PATH_C}"),
        &format!("# Chat\n\n{TOKEN_C}\n"),
    );
    write_rel(
        &root,
        &format!("chronicle/{PATH_D}"),
        &format!(
            "{{\"model\":\"gpt\"}}\n{{\"start\":\"00:00:01\",\"speaker\":\"User\",\"text\":\"{TOKEN_D}\"}}\n"
        ),
    );
    write_rel(
        &root,
        PATH_E,
        &format!(
            r#"{{"action":"identity_update","timestamp":"2026-05-08T00:00:00+00:00","note":"{TOKEN_E}"}}"#
        ),
    );

    seed_chunk(&connection, TOKEN_A, PATH_A, "20260508", "chat", None);
    seed_chunk(
        &connection,
        TOKEN_B,
        PATH_B,
        "20260509",
        "chat",
        Some("chat"),
    );
    seed_chunk(&connection, TOKEN_C, PATH_C, "20260508", "chat", None);
    seed_chunk(&connection, TOKEN_D, PATH_D, "20260508", "import", None);
    seed_chunk(&connection, TOKEN_E, PATH_E, "20260508", "", None);
    write_rel(
        &root,
        "entities/owner/entity.json",
        r#"{"id":"owner","name":"Owner"}"#,
    );
    seed_chunk(
        &connection,
        "entity search survives owner lookup",
        "entity_search:owner",
        "20260508",
        "entity",
        Some(""),
    );
    for path in [PATH_A, PATH_B, PATH_C, PATH_D, PATH_E] {
        seed_file_row(&connection, path);
    }
    for (path, category, basis, eligible) in [
        (PATH_A, None, None, 0),
        (PATH_B, None, None, 0),
        (PATH_C, Some("facets"), Some("journal_wide"), 1),
        (PATH_D, Some("transcripts"), Some("segment_assigned"), 1),
        (PATH_E, None, None, 0),
        ("entity_search:owner", None, None, 0),
    ] {
        connection
            .execute(
                "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, ?2, ?3, ?4, 0)",
                params![path, category, basis, eligible],
            )
            .expect("seed classification");
    }
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, '', 1, 0, NULL, 0)",
            [],
        )
        .expect("seed classification state");
    connection
        .execute(
            "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'building', 0, 0)",
            [],
        )
        .expect("seed building state");
    drop(connection);

    let before = chronicle_tree(&root);
    let pre = read_only(&root);
    assert_eq!(count_path(&pre, "chunks", PATH_A), 1);
    assert_eq!(count_path(&pre, "files", PATH_A), 1);
    assert_eq!(count_path(&pre, "chunks", PATH_B), 1);
    assert_eq!(count_path(&pre, "files", PATH_B), 1);
    assert_eq!(count_path(&pre, "chunks", PATH_C), 1);
    assert_eq!(count_path(&pre, "files", PATH_C), 1);
    assert_eq!(count_path(&pre, "chunks", PATH_D), 1);
    assert_eq!(count_path(&pre, "files", PATH_D), 1);
    assert_eq!(count_path(&pre, "chunks", PATH_E), 1);
    assert_eq!(count_path(&pre, "files", PATH_E), 1);
    let stream_a: Option<String> = pre
        .query_row("SELECT stream FROM chunks WHERE path=?1", [PATH_A], |row| {
            row.get(0)
        })
        .expect("stream a");
    assert_eq!(stream_a, None);
    let stream_b: Option<String> = pre
        .query_row("SELECT stream FROM chunks WHERE path=?1", [PATH_B], |row| {
            row.get(0)
        })
        .expect("stream b");
    assert_eq!(stream_b.as_deref(), Some("chat"));
    let mut matched = pre
        .prepare("SELECT DISTINCT path FROM chunks WHERE chunks MATCH ?1")
        .expect("prepare match")
        .query_map([MATCH_ALL], |row| row.get::<_, String>(0))
        .expect("query match")
        .map(|row| row.expect("match path"))
        .collect::<Vec<_>>();
    matched.sort();
    let mut expected_paths = vec![
        PATH_A.to_string(),
        PATH_B.to_string(),
        PATH_C.to_string(),
        PATH_D.to_string(),
        PATH_E.to_string(),
    ];
    expected_paths.sort();
    assert_eq!(matched, expected_paths);
    drop(pre);

    let mut query = request(MATCH_ALL);
    query.limit = 20;
    let response = search(&root, &query, reference_date()).expect("search");
    let mut hit_paths: Vec<_> = response
        .results
        .iter()
        .map(|hit| hit.metadata.path.as_str())
        .collect();
    hit_paths.sort();
    hit_paths.dedup();
    assert!(!hit_paths.contains(&PATH_A));
    assert!(!hit_paths.contains(&PATH_B));
    assert!(hit_paths.contains(&PATH_C));
    assert!(hit_paths.contains(&PATH_D));
    assert!(hit_paths.contains(&PATH_E));

    let connection_boundary = ConnectionBoundary::from_category_tokens(
        ["Transcripts", "Entities", "Facets"],
        ConnectionScope::WholeJournal,
    )
    .expect("whole journal boundary");
    let connection_response = crate::search_connection(
        &root,
        &connection_boundary,
        &ConnectionSearchRequest {
            query: MATCH_ALL.to_string(),
            limit: 20,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .expect("connection search");
    assert!(
        connection_response
            .results
            .iter()
            .all(|hit| hit.metadata.path != PATH_A && hit.metadata.path != PATH_B)
    );
    assert_eq!(
        indexed_entity_ids(&root).expect("owner entity ids"),
        ["owner".to_string()].into_iter().collect()
    );
    assert_eq!(
        search(&root, &request(TOKEN_C), reference_date())
            .expect("owner building state")
            .degraded,
        Some(building_degraded(5, 6))
    );

    let post = Connection::open(db_path(&root)).expect("open after search");
    assert_eq!(count_path(&post, "chunks", PATH_A), 1);
    assert_eq!(count_path(&post, "files", PATH_A), 1);
    assert_eq!(count_path(&post, "chunks", PATH_B), 1);
    assert_eq!(count_path(&post, "files", PATH_B), 1);
    assert_eq!(count_path(&post, "chunks", PATH_C), 1);
    assert_eq!(count_path(&post, "files", PATH_C), 1);
    assert_eq!(count_path(&post, "chunks", PATH_D), 1);
    assert_eq!(count_path(&post, "files", PATH_D), 1);
    assert_eq!(count_path(&post, "chunks", PATH_E), 1);
    assert_eq!(count_path(&post, "files", PATH_E), 1);
    drop(post);

    assert_eq!(chronicle_tree(&root), before);

    let second = search(&root, &query, reference_date()).expect("second search");
    let mut second_paths: Vec<_> = second
        .results
        .iter()
        .map(|hit| hit.metadata.path.as_str())
        .collect();
    second_paths.sort();
    second_paths.dedup();
    assert_eq!(second_paths, hit_paths);
    let after_second = Connection::open(db_path(&root)).expect("open after second search");
    assert_eq!(count_path(&after_second, "chunks", PATH_A), 1);
    assert_eq!(count_path(&after_second, "files", PATH_A), 1);
    assert_eq!(count_path(&after_second, "chunks", PATH_B), 1);
    assert_eq!(count_path(&after_second, "files", PATH_B), 1);
    drop(after_second);

    scan_journal(&root, true).expect("scan after purge");
    let after_scan = Connection::open(db_path(&root)).expect("open after scan");
    assert_eq!(count_path(&after_scan, "chunks", PATH_A), 0);
    assert_eq!(count_path(&after_scan, "chunks", PATH_B), 0);
    drop(after_scan);

    fs::remove_dir_all(root).expect("cleanup purge authored chat");
}

#[test]
fn connection_search_uses_classification_and_never_serializes_scores() {
    let (root, connection) = seeded_root("connection-boundary");
    let path = "20260107/default/123456_300/talents/audio.md";
    insert(
        &connection,
        "visible boundary text",
        path,
        "20260107",
        "",
        "brief",
        "",
        0,
    );
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?, 'transcripts', 'segment_assigned', 1, 0)",
            [path],
        )
        .unwrap();
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, ?, 1, 0, NULL, 0)",
            [path],
        )
        .unwrap();
    drop(connection);

    let boundary =
        ConnectionBoundary::from_category_tokens(["Transcripts"], ConnectionScope::WholeJournal)
            .unwrap();
    let response = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "visible".to_string(),
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(response.results.len(), 1);
    assert!(response.coverage_complete);
    let json = serde_json::to_value(response).unwrap();
    assert!(json["results"][0].get("score").is_none());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn connection_scope_contracts_cover_categories_and_facet_bases() {
    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const SEGMENT_ONE: &str = "20260101/default/100000_60/talents/audio.md";
    const ENTITY_ONE: &str = "facets/work/entities/20260102.jsonl";
    const FACET_ONE: &str = "facets/work/events/20260103.jsonl";
    const DAY_WIDE: &str = "20260104/talents/daily.md";
    const REFLECTION_WIDE: &str = "reflections/weekly/2026-W01.md";
    const IMPORT_WIDE: &str = "imports/20260106_090000/summary.md";
    const SEGMENT_TWO: &str = "20260107/default/100000_60/talents/audio.md";
    const SEGMENT_ZERO: &str = "20260108/default/100000_60/talents/audio.md";
    const FACET_TWO: &str = "facets/outside/events/20260109.jsonl";
    let (root, connection) = seeded_root("connection-scope-contracts");
    write_rel(
        &root,
        "imports/20260106_090000/manifest.json",
        r#"{"import_id":"20260106_090000","source_type":"chatgpt"}"#,
    );
    write_rel(&root, IMPORT_WIDE, "scopefixture import-wide");
    let rows = [
        (
            "scopefixture transcript-one",
            SEGMENT_ONE,
            "20260101",
            "work",
            "transcripts",
            "segment_assigned",
            vec![A],
        ),
        (
            "scopefixture entity-one",
            ENTITY_ONE,
            "20260102",
            "work",
            "entities",
            "facet_owned",
            vec![A],
        ),
        (
            "scopefixture facet-one",
            FACET_ONE,
            "20260103",
            "work",
            "facets",
            "facet_owned",
            vec![A],
        ),
        (
            "scopefixture day-wide",
            DAY_WIDE,
            "20260104",
            "",
            "facets",
            "journal_wide",
            vec![],
        ),
        (
            "scopefixture reflection-wide",
            REFLECTION_WIDE,
            "20260105",
            "",
            "facets",
            "journal_wide",
            vec![],
        ),
        (
            "scopefixture import-wide",
            IMPORT_WIDE,
            "20260106",
            "",
            "transcripts",
            "journal_wide",
            vec![],
        ),
        (
            "scopefixture segment-two",
            SEGMENT_TWO,
            "20260107",
            "work",
            "transcripts",
            "segment_assigned",
            vec![A, B],
        ),
        (
            "scopefixture segment-zero",
            SEGMENT_ZERO,
            "20260108",
            "",
            "transcripts",
            "segment_assigned",
            vec![],
        ),
        (
            "scopefixture facet-two",
            FACET_TWO,
            "20260109",
            "outside",
            "facets",
            "facet_owned",
            vec![B],
        ),
    ];
    for (content, path, day, facet, category, basis, ids) in &rows {
        insert(&connection, content, path, day, facet, "fixture", "", 0);
        seed_classification(&connection, path, category, basis, ids);
    }
    write_rel(&root, REFLECTION_WIDE, "scopefixture reflection-wide");
    finish_classification(&connection);
    drop(connection);

    let all_categories = ["Transcripts", "Entities", "Facets"];
    let chosen_a = connection_boundary(
        &all_categories,
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    let chosen_a_paths = connection_search(&root, &chosen_a, "scopefixture")
        .results
        .into_iter()
        .map(|hit| hit.metadata.path)
        .collect::<std::collections::BTreeSet<_>>();
    // AC8: all three categories can reach their corresponding material.
    assert_eq!(
        chosen_a_paths,
        [ENTITY_ONE, FACET_ONE, SEGMENT_ONE]
            .into_iter()
            .map(str::to_owned)
            .collect()
    );

    // AC9: the three journal-wide patterns are whole-journal only.
    let whole = connection_boundary(&all_categories, ConnectionScope::WholeJournal);
    let whole_paths = connection_search(&root, &whole, "scopefixture")
        .results
        .into_iter()
        .map(|hit| hit.metadata.path)
        .collect::<std::collections::BTreeSet<_>>();
    for path in [DAY_WIDE, REFLECTION_WIDE, IMPORT_WIDE] {
        assert!(whole_paths.contains(path));
        assert!(!chosen_a_paths.contains(path));
    }

    // AC10: a partial category grant hides the other two categories.
    for (category, expected) in [
        ("Transcripts", SEGMENT_ONE),
        ("Entities", ENTITY_ONE),
        ("Facets", FACET_ONE),
    ] {
        let boundary = connection_boundary(
            &[category],
            ConnectionScope::ChosenFacets {
                ids: [A.to_string()].into_iter().collect(),
            },
        );
        let paths = connection_search(&root, &boundary, "scopefixture")
            .results
            .into_iter()
            .map(|hit| hit.metadata.path)
            .collect::<Vec<_>>();
        assert_eq!(paths, vec![expected]);
    }

    // AC19: segment assignments require the complete chosen set; zero remains
    // available to whole-journal transcript access.
    let chosen_both = connection_boundary(
        &["Transcripts"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string(), B.to_string()].into_iter().collect(),
        },
    );
    assert_eq!(
        connection_search(&root, &chosen_both, "segment-two")
            .results
            .len(),
        1
    );
    let transcripts_a = connection_boundary(
        &["Transcripts"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    assert!(
        connection_search(&root, &transcripts_a, "segment-two")
            .results
            .is_empty()
    );
    let transcripts_whole = connection_boundary(&["Transcripts"], ConnectionScope::WholeJournal);
    assert_eq!(
        connection_search(&root, &transcripts_whole, "segment-zero")
            .results
            .len(),
        1
    );

    // AC27: an out-of-scope path-shape facet is indistinguishable from absent.
    let request_with_facet = |facet: &str| ConnectionSearchRequest {
        query: "scopefixture".to_string(),
        facet: Some(facet.to_string()),
        limit: 50,
        ..ConnectionSearchRequest::default()
    };
    let outside = crate::search_connection(
        &root,
        &chosen_a,
        &request_with_facet("outside"),
        reference_date(),
    )
    .expect("outside facet");
    let missing = crate::search_connection(
        &root,
        &chosen_a,
        &request_with_facet("missing"),
        reference_date(),
    )
    .expect("missing facet");
    assert_eq!(
        serde_json::to_vec(&outside).expect("serialize outside"),
        serde_json::to_vec(&missing).expect("serialize missing")
    );
    fs::remove_dir_all(root).expect("cleanup connection scope contracts");
}

#[test]
fn connection_serialization_and_empty_contracts() {
    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let (root, connection) = seeded_root("connection-serialization-contracts");
    insert(
        &connection,
        "stable visible",
        "visible",
        "20260101",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "visible", "facets", "facet_owned", &[A]);
    insert(
        &connection,
        "stable hidden",
        "hidden",
        "20260102",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "hidden", "facets", "facet_owned", &[B]);
    finish_classification(&connection);
    drop(connection);
    let chosen_a = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );

    // AC30: adding a hidden document leaves the response byte-identical.
    let before = serde_json::to_vec(&connection_search(&root, &chosen_a, "stable"))
        .expect("serialize before");
    let connection = Connection::open(db_path(&root)).expect("open writable index");
    insert(
        &connection,
        "stable hidden later",
        "hidden-later",
        "20260103",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "hidden-later", "facets", "facet_owned", &[B]);
    drop(connection);
    let after_hidden = serde_json::to_vec(&connection_search(&root, &chosen_a, "stable"))
        .expect("serialize after hidden");
    assert_eq!(before, after_hidden);

    // AC31: an admitted row does change the response.
    let connection = Connection::open(db_path(&root)).expect("open writable index");
    insert(
        &connection,
        "stable visible later",
        "visible-later",
        "20260104",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "visible-later", "facets", "facet_owned", &[A]);
    connection
        .execute(
            "REPLACE INTO index_build_state(id, schema_version, state, files_count, chunks_count) VALUES (1, 1, 'building', 0, 0)",
            [],
        )
        .expect("building state");
    drop(connection);
    let after_visible = connection_search(&root, &chosen_a, "stable");
    assert_ne!(
        before,
        serde_json::to_vec(&after_visible).expect("serialize visible")
    );

    // AC32: connection output omits score and whole-index counts, even degraded.
    let json = serde_json::to_value(after_visible).expect("connection json");
    assert!(json.to_string().contains("building"));
    assert!(!json.to_string().contains("score"));
    assert!(!json.to_string().contains("recorded_counts"));
    assert!(!json.to_string().contains("observed_counts"));

    // AC33: recency is deterministic for a fixed index state.
    let first = connection_search(&root, &chosen_a, "stable");
    let second = connection_search(&root, &chosen_a, "stable");
    assert_eq!(
        first.results.iter().map(|hit| &hit.id).collect::<Vec<_>>(),
        second.results.iter().map(|hit| &hit.id).collect::<Vec<_>>()
    );

    // AC34: a populated but unauthorized index remains an ordinary empty view.
    let none = connection_boundary(&["Entities"], ConnectionScope::WholeJournal);
    assert!(connection_search(&root, &none, "stable").results.is_empty());
    let (empty_root, empty_connection) = seeded_root("connection-empty-contract");
    drop(empty_connection);
    assert!(
        connection_search(&empty_root, &none, "stable")
            .results
            .is_empty()
    );
    fs::remove_dir_all(empty_root).expect("cleanup connection empty contract");
    fs::remove_dir_all(root).expect("cleanup connection serialization contracts");
}

#[test]
fn connection_refusals_and_unknown_categories_are_typed() {
    let unknown =
        ConnectionBoundary::from_category_tokens(["Everything"], ConnectionScope::WholeJournal);
    assert!(matches!(
        unknown,
        Err(crate::ConnectionBoundaryError::UnknownCategory { .. })
    ));
    let boundary =
        ConnectionBoundary::from_category_tokens(["Facets"], ConnectionScope::WholeJournal)
            .unwrap();
    let root = temp_root("connection-refusals");
    let errors = [
        (
            crate::search_counts_connection(Path::new("unused"), &boundary).unwrap_err(),
            ConnectionCorpusRefusal::Counts,
        ),
        (
            crate::agents(&root, QueryBoundary::Connection(boundary.clone())).unwrap_err(),
            ConnectionCorpusRefusal::Agents,
        ),
        (
            crate::coverage(&root, QueryBoundary::Connection(boundary.clone())).unwrap_err(),
            ConnectionCorpusRefusal::CoverageSpan,
        ),
        (
            crate::indexed_entity_ids(&root, QueryBoundary::Connection(boundary.clone()))
                .unwrap_err(),
            ConnectionCorpusRefusal::IndexedEntityIds,
        ),
        (
            crate::hit_at(&root, QueryBoundary::Connection(boundary), "missing", 0).unwrap_err(),
            ConnectionCorpusRefusal::HitAt,
        ),
    ];
    for (error, expected) in errors {
        match error {
            IndexAccessError::ConnectionCorpusRefusal(refusal) => {
                assert_eq!(refusal, expected);
                assert_eq!(refusal.needs_owner(), crate::NeedsOwner);
            }
            other => panic!("expected connection corpus refusal, got {other:?}"),
        }
    }

    // AC29: empty known grants are empty views, never wildcards or refusals.
    let (root, connection) = seeded_root("connection-empty-grants");
    insert(
        &connection,
        "would be visible",
        "visible.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "visible.md", "facets", "journal_wide", &[]);
    finish_classification(&connection);
    drop(connection);
    let empty_categories = connection_boundary(&[], ConnectionScope::WholeJournal);
    let empty_chosen = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: Default::default(),
        },
    );
    assert!(
        connection_search(&root, &empty_categories, "visible")
            .results
            .is_empty()
    );
    assert!(
        connection_search(&root, &empty_chosen, "visible")
            .results
            .is_empty()
    );
    fs::remove_dir_all(root).expect("cleanup empty grants");
}

#[test]
fn connection_no_tokenizable_query_probes_coverage_and_degraded_state() {
    let (root, connection) = building_root("connection-no-tokenizable");
    let path = "20260107/default/123456_300/talents/audio.md";
    insert(
        &connection,
        "visible boundary text",
        path,
        "20260107",
        "",
        "brief",
        "",
        0,
    );
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, 'transcripts', 'segment_assigned', 1, 0)",
            [path],
        )
        .expect("classification");
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, ?1, 1, 0, NULL, 0)",
            [path],
        )
        .expect("backfill state");
    drop(connection);

    let boundary =
        ConnectionBoundary::from_category_tokens(["Transcripts"], ConnectionScope::WholeJournal)
            .expect("boundary");
    let response = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "📅".to_string(),
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .expect("ordinary connection empty response");
    assert!(response.results.is_empty());
    assert!(response.coverage_complete);
    assert!(matches!(
        response.degraded,
        Some(crate::ConnectionIndexDegraded::Building { .. })
    ));
    fs::remove_dir_all(root).expect("cleanup connection no-tokenizable");
}

#[test]
fn a_day_bounded_connection_listing_needs_no_words_and_keeps_its_scope() {
    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let (root, connection) = seeded_root("connection-day-listing");
    for (content, path, day, facet) in [
        (
            "in scope that day",
            "20260107/default/090000_300/talents/a.md",
            "20260107",
            A,
        ),
        (
            "out of scope that day",
            "20260107/default/100000_300/talents/b.md",
            "20260107",
            B,
        ),
        (
            "in scope another day",
            "20260106/default/090000_300/talents/a.md",
            "20260106",
            A,
        ),
    ] {
        insert(&connection, content, path, day, "", "fixture", "default", 0);
        seed_classification(
            &connection,
            path,
            "transcripts",
            "segment_assigned",
            &[facet],
        );
    }
    finish_classification(&connection);
    drop(connection);
    let chosen = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    let whole = connection_boundary(&["Facets"], ConnectionScope::WholeJournal);
    let listing = |boundary: &ConnectionBoundary, query: &str, day: Option<&str>| {
        crate::search_connection(
            &root,
            boundary,
            &ConnectionSearchRequest {
                query: query.to_string(),
                limit: 50,
                day: day.map(str::to_string),
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
        )
        .expect("connection listing")
        .results
        .into_iter()
        .map(|hit| hit.text)
        .collect::<Vec<_>>()
    };
    // No words and no searchable term both list the bounded day, inside the scope.
    for query in ["", "📅"] {
        assert_eq!(
            listing(&chosen, query, Some("20260107")),
            vec!["in scope that day".to_string()],
            "{query:?}"
        );
        let mut whole_day = listing(&whole, query, Some("20260107"));
        whole_day.sort();
        assert_eq!(
            whole_day,
            vec![
                "in scope that day".to_string(),
                "out of scope that day".to_string()
            ],
            "{query:?}"
        );
    }
    // Without a day bound, a query with no searchable term still finds nothing.
    assert!(listing(&whole, "📅", None).is_empty());
    fs::remove_dir_all(root).expect("cleanup connection day listing");
}

#[test]
fn connection_coverage_fails_closed_for_every_incomplete_state() {
    let boundary = connection_boundary(&["Facets"], ConnectionScope::WholeJournal);

    // AC21: absent classification tables authorize no old, unfiltered rows.
    let (absent_root, absent) = seeded_root("connection-coverage-absent");
    insert(
        &absent,
        "coverage needle",
        "row.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    absent
        .execute_batch(
            "DROP TABLE chunk_classification_facets; DROP TABLE chunk_classification; DROP TABLE chunk_classification_backfill;",
        )
        .expect("drop classification tables");
    drop(absent);
    let absent_response = connection_search(&absent_root, &boundary, "coverage");
    assert!(absent_response.results.is_empty());
    assert!(!absent_response.coverage_complete);
    fs::remove_dir_all(absent_root).expect("cleanup absent tables");

    let (root, connection) = seeded_root("connection-coverage-states");
    insert(
        &connection,
        "coverage needle",
        "row.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "row.md", "facets", "journal_wide", &[]);
    // Created tables with no completed backfill are incomplete.
    assert!(!connection_search(&root, &boundary, "coverage").coverage_complete);
    for (completed, stalled) in [(false, false), (false, true)] {
        connection
            .execute(
                "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, '', ?1, ?2, CASE WHEN ?2 THEN '' ELSE NULL END, 0)",
                params![i64::from(completed), i64::from(stalled)],
            )
            .expect("write incomplete state");
        assert!(!connection_search(&root, &boundary, "coverage").coverage_complete);
    }
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES ('unclassified.md', NULL, NULL, 0, 1)",
            [],
        )
        .expect("seed unclassified source");
    finish_classification(&connection);
    assert!(!connection_search(&root, &boundary, "coverage").coverage_complete);
    drop(connection);
    fs::remove_dir_all(root).expect("cleanup coverage states");
}

#[test]
fn relaxed_connection_candidates_keep_the_classification_prefilter() {
    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let (root, connection) = seeded_root("connection-relax-prefilter");
    insert(
        &connection,
        "hidden relaxation candidate",
        "hidden.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    seed_classification(&connection, "hidden.md", "facets", "facet_owned", &[B]);
    finish_classification(&connection);
    drop(connection);
    let boundary = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    // AC26: a relaxation rung that could match the hidden text still returns no row.
    let response = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "hidden relaxation unrelated".to_string(),
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .expect("relaxed connection search");
    assert!(response.results.is_empty());
    fs::remove_dir_all(root).expect("cleanup connection relax");
}

#[test]
fn indexed_entry_is_bounded_and_does_not_prune_or_open_source_files() {
    use crate::IndexedEntry;
    let read_indexed_entry = |journal: &Path, path: &str, idx, row_id, max_bytes| {
        crate::read_indexed_entry(journal, QueryBoundary::Owner, path, idx, row_id, max_bytes)
    };
    let (root, connection) = seeded_root("entry-read");
    let path = "chronicle/20260107/talents/review.md";
    let content = "é".repeat(8192);
    insert(&connection, &content, path, "20260107", "", "review", "", 7);
    let id = connection.last_insert_rowid();
    let chat_path = "chronicle/20260107/chat/owner/chat.jsonl";
    insert(
        &connection,
        "authored",
        chat_path,
        "20260107",
        "",
        "",
        "",
        0,
    );
    let chat_id = connection.last_insert_rowid();
    drop(connection);
    let before = fs::read(db_path(&root)).unwrap();
    assert_eq!(
        read_indexed_entry(&root, path, 7, id, 16384).unwrap(),
        IndexedEntry::Found(content.clone())
    );
    assert_eq!(
        read_indexed_entry(&root, path, 7, id, 16383).unwrap(),
        IndexedEntry::TooLarge
    );
    assert_eq!(
        read_indexed_entry(&root, path, 8, id, 16384).unwrap(),
        IndexedEntry::NotFound
    );
    assert_eq!(
        read_indexed_entry(&root, "different", 7, id, 16384).unwrap(),
        IndexedEntry::NotFound
    );
    // A row id that is gone, at a position the path still holds, reads as
    // reindexed through the path lookup.
    assert_eq!(
        read_indexed_entry(&root, path, 7, chat_id + 1, 16384).unwrap(),
        IndexedEntry::Reindexed(content.clone())
    );
    assert_eq!(
        read_indexed_entry(&root, chat_path, 0, chat_id, 16384).unwrap(),
        IndexedEntry::NotFound
    );
    assert_eq!(fs::read(db_path(&root)).unwrap(), before);
    assert!(!root.join(path).exists());
    let absent = temp_root("entry-absent");
    assert!(matches!(
        read_indexed_entry(&absent, path, 7, id, 16384),
        Err(IndexAccessError::Absent { .. })
    ));
    assert!(!absent.exists());

    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let writable = Connection::open(db_path(&root)).expect("open classification writer");
    seed_classification(&writable, path, "facets", "facet_owned", &[A]);
    finish_classification(&writable);
    drop(writable);
    let inside = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    let outside = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [B.to_string()].into_iter().collect(),
        },
    );
    // AC35: authorized bounded reads succeed; outside/too-large collapse to
    // the indistinguishable connection not-found response.
    assert_eq!(
        crate::read_indexed_entry(&root, QueryBoundary::Connection(inside), path, 7, id, 16384,)
            .expect("inside connection read"),
        IndexedEntry::Found(content.clone())
    );
    assert_eq!(
        crate::read_indexed_entry(
            &root,
            QueryBoundary::Connection(outside),
            path,
            7,
            id,
            16384,
        )
        .expect("outside connection read"),
        IndexedEntry::NotFound
    );
    let inside = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    assert_eq!(
        crate::read_indexed_entry(&root, QueryBoundary::Connection(inside), path, 7, id, 1,)
            .expect("too large connection read"),
        IndexedEntry::NotFound
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn connection_indexed_entry_hides_absent_empty_and_outside_states() {
    use crate::IndexedEntry;

    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let boundary = || {
        connection_boundary(
            &["Facets"],
            ConnectionScope::ChosenFacets {
                ids: [B.to_string()].into_iter().collect(),
            },
        )
    };

    let absent = temp_root("connection-entry-absent");
    assert_eq!(
        crate::read_indexed_entry(
            &absent,
            QueryBoundary::Connection(boundary()),
            "missing.md",
            0,
            1,
            1,
        )
        .expect("connection absent index read"),
        IndexedEntry::NotFound
    );
    assert!(!absent.exists());

    let (empty, connection) = seeded_root("connection-entry-empty");
    drop(connection);
    assert_eq!(
        crate::read_indexed_entry(
            &empty,
            QueryBoundary::Connection(boundary()),
            "missing.md",
            0,
            1,
            1,
        )
        .expect("connection empty index read"),
        IndexedEntry::NotFound
    );
    fs::remove_dir_all(empty).expect("cleanup empty index");

    let (tables_absent, connection) = seeded_root("connection-entry-tables-absent");
    insert(
        &connection,
        "unclassified index row",
        "unclassified.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    connection
        .execute("DROP TABLE chunk_classification_facets", [])
        .expect("drop classification facets");
    connection
        .execute("DROP TABLE chunk_classification", [])
        .expect("drop classification");
    connection
        .execute("DROP TABLE chunk_classification_backfill", [])
        .expect("drop classification backfill");
    drop(connection);
    assert_eq!(
        crate::read_indexed_entry(
            &tables_absent,
            QueryBoundary::Connection(boundary()),
            "unclassified.md",
            0,
            1,
            1,
        )
        .expect("connection missing classification read"),
        IndexedEntry::NotFound
    );
    fs::remove_dir_all(tables_absent).expect("cleanup missing classification index");

    let (outside, connection) = seeded_root("connection-entry-outside");
    insert(
        &connection,
        "outside boundary row",
        "outside.md",
        "20260107",
        "",
        "fixture",
        "",
        0,
    );
    let row_id = connection.last_insert_rowid();
    seed_classification(&connection, "outside.md", "facets", "facet_owned", &[A]);
    finish_classification(&connection);
    drop(connection);
    assert_eq!(
        crate::read_indexed_entry(
            &outside,
            QueryBoundary::Connection(boundary()),
            "outside.md",
            0,
            row_id,
            1,
        )
        .expect("connection outside-boundary read"),
        IndexedEntry::NotFound
    );
    fs::remove_dir_all(outside).expect("cleanup outside-boundary index");
}

#[test]
fn owner_response_retains_score_offset_and_wire_shape() {
    let (root, connection) = seeded_root("owner-wire-shape");
    for (path, day) in [("first.md", "20260101"), ("second.md", "20260102")] {
        insert(&connection, "owner stable", path, day, "", "fixture", "", 0);
    }
    drop(connection);
    let mut owner_request = request("owner");
    owner_request.limit = 1;
    owner_request.offset = 1;
    owner_request.counts = true;
    let response = search(&root, &owner_request, reference_date()).expect("owner search");
    // AC38: owner pagination, score, and its established response keys remain.
    assert_eq!(response.results.len(), 1);
    assert_eq!(response.total, Some(2));
    let json = serde_json::to_value(response).expect("owner json");
    let object = json.as_object().expect("owner response object");
    for key in [
        "results",
        "order",
        "relaxed",
        "total",
        "counts",
        "cleaned_query",
    ] {
        assert!(object.contains_key(key), "{key}");
    }
    assert!(!object.contains_key("coverage_complete"));
    assert!(json["results"][0].get("score").is_some());
    fs::remove_dir_all(root).expect("cleanup owner wire shape");
}

#[test]
fn search_reads_committed_rows_while_an_index_writer_is_active() {
    let (root, connection) = seeded_root("search-during-index-write");
    seed_chunk(
        &connection,
        "visible record",
        "20260107/talents/pulse.md",
        "20260107",
        "pulse",
        None,
    );
    seed_chunk(
        &connection,
        "private authored message",
        "20260107/chat/owner/chat.jsonl",
        "20260107",
        "chat",
        None,
    );
    connection
        .execute_batch("BEGIN IMMEDIATE")
        .expect("hold writer transaction");
    let query = request("visible");
    let response =
        search(&root, &query, reference_date()).expect("search must not acquire a writer lock");
    assert_eq!(response.results.len(), 1);
    assert_eq!(
        response.results[0].metadata.path,
        "20260107/talents/pulse.md"
    );
    assert_eq!(
        search_counts(&root, &request(""), reference_date())
            .unwrap()
            .total,
        1
    );
    assert!(!hit_at(&root, "20260107/chat/owner/chat.jsonl", 0).unwrap());
    assert_eq!(agents(&root).unwrap(), vec!["pulse"]);
    assert_eq!(coverage(&root).unwrap().state, CoverageState::Available);
    connection.execute_batch("ROLLBACK").unwrap();
    assert_eq!(
        count_path(&connection, "chunks", "20260107/chat/owner/chat.jsonl"),
        1
    );
    drop(connection);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_one_statement_no_union() {
    let (root, connection) = seeded_root("fetch-day-hits-one-stmt");
    insert(
        &connection,
        "statementterm entry alpha",
        "20260101/pulse.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "statementterm entry beta",
        "20260102/pulse.md",
        "20260102",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "statementterm entry gamma",
        "20260103/pulse.md",
        "20260103",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("statementterm");
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");
    assert_eq!(resolved.counts.total, 3);

    owner_index.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(record_sql));
    SQL_TRACE.with(|trace| trace.borrow_mut().clear());

    let days = vec![
        "20260103".to_string(),
        "20260102".to_string(),
        "20260101".to_string(),
    ];
    let hits = owner_index
        .fetch_day_hits(&resolved.plan, &days, 5)
        .expect("fetch day hits");

    let trace = SQL_TRACE.with(|trace| trace.borrow().clone());
    owner_index.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        None::<fn(TraceEvent<'_>)>,
    );

    let fetch_stmts: Vec<&String> = trace
        .iter()
        .filter(|sql| sql.contains("SELECT content, path, day, facet, agent, stream, idx,"))
        .collect();

    assert_eq!(fetch_stmts.len(), 1, "exactly one fetch statement executed");
    assert!(
        fetch_stmts[0].contains("day IN (?, ?, ?)"),
        "fetch statement must use day IN (?, ?, ?)"
    );
    assert!(
        !fetch_stmts[0].to_uppercase().contains("UNION"),
        "fetch statement must not contain UNION"
    );

    let counters = owner_index.query_counters();
    assert_eq!(counters.aggregate_calls, 1);
    assert_eq!(counters.fetch_hits_calls, 1);
    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].0, "20260103");
    assert_eq!(hits[1].0, "20260102");
    assert_eq!(hits[2].0, "20260101");

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_out_of_date_match_gives_its_place_to_the_next_that_says_the_same() {
    let root = temp_root("out-of-date");
    let root = root.as_path();
    // Best first: the out-of-date one, one of its moment, and one of its source.
    let files = [
        ("100000_300/talents/screen_text.md", "kiln kiln kiln kiln"),
        ("100000_300/talents/activity.md", "kiln kiln fired"),
        (
            "110000_300/talents/screen_text.md",
            "kiln fired again later on, while the shelves cooled by the river",
        ),
    ]
    .map(|(name, text)| {
        let path = root.join("chronicle/20260102/desk").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
        path
    });
    scan_journal(root, true).unwrap();
    let said = |hit: &crate::SearchHit| {
        let path = &hit.metadata.path;
        let moment = path.contains("/100000_300/").then(|| "moment".to_owned());
        let source = path
            .ends_with("/screen_text.md")
            .then(|| "source".to_owned());
        Some(crate::Said {
            keys: source.into_iter().chain(moment).collect(),
            time: Some(path.clone()),
            ..Default::default()
        })
    };
    let read = |limit| {
        let mut owner_index = open_owner_index(root, OwnerBoundary).unwrap();
        let resolved = owner_index
            .resolve_counts(
                &SearchRequest::new("kiln", Order::Relevance),
                reference_date(),
            )
            .unwrap();
        let mut days = owner_index
            .fetch_day_hits_said_once(
                &resolved.plan,
                &["20260102".to_owned()],
                limit,
                false,
                &said,
            )
            .unwrap();
        let day = days.remove(0);
        let shown: Vec<_> = day
            .hits
            .iter()
            .map(|hit| hit.metadata.path.clone())
            .collect();
        let times = day.said_at.values().map(Vec::len).sum::<usize>();
        (shown, times, day.repeats, day.out_of_date)
    };
    let (shown, times, repeats, out_of_date) = read(5);
    assert!(
        shown[0].ends_with("/100000_300/talents/screen_text.md"),
        "{shown:?}"
    );
    assert_eq!((shown.len(), times, repeats, out_of_date), (1, 3, 2, 0));

    // The other two say nothing in common, so each is a hit with its own time.
    fs::write(&files[0], "something else since").unwrap();
    let (shown, times, repeats, out_of_date) = read(5);
    assert!(shown[0].ends_with("/activity.md"), "{shown:?}");
    assert_eq!((shown.len(), times, repeats, out_of_date), (2, 2, 0, 1));
    // A full day opens no more screen entries: this changed one goes unnoticed.
    fs::write(&files[2], "and this has changed since").unwrap();
    assert_eq!(read(1).3, 1);
    assert_eq!(read(5).3, 2);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_moment_is_one_hit_that_says_what_else_matched_in_it() {
    let root = temp_root("one-moment");
    let root = root.as_path();
    // Best first within each moment. The third moment's best says what the
    // first moment's does, so its next best stands for it.
    for (name, text) in [
        ("100000_300/talents/activity.md", "kiln kiln kiln kiln"),
        ("100000_300/talents/topics.md", "kiln kiln fired today"),
        (
            "100000_300/talents/screen_text.md",
            "kiln shelves cooled by the river while the others waited",
        ),
        ("110000_300/talents/activity.md", "kiln kiln kiln cold"),
        ("120000_300/talents/activity.md", "kiln kiln kiln kiln"),
        (
            "120000_300/talents/topics.md",
            "kiln glaze and shelves again",
        ),
        ("130000_300/talents/activity.md", "kiln note one"),
        ("130000_300/talents/topics.md", "kiln note two"),
    ] {
        let path = root.join("chronicle/20260102/desk").join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, text).unwrap();
    }
    scan_journal(root, true).unwrap();
    let said = |hit: &crate::SearchHit| {
        let path = &hit.metadata.path;
        Some(crate::Said {
            keys: vec![hit.text.clone()],
            time: Some(path.clone()),
            // The last moment's entries each stand on their own.
            moment: path
                .split_once("/talents/")
                .map(|(moment, _)| moment.to_owned())
                .filter(|moment| !moment.ends_with("/130000_300")),
            ..Default::default()
        })
    };
    let read = |limit| {
        let mut owner_index = open_owner_index(root, OwnerBoundary).unwrap();
        let resolved = owner_index
            .resolve_counts(
                &SearchRequest::new("kiln", Order::Relevance),
                reference_date(),
            )
            .unwrap();
        owner_index
            .fetch_day_hits_said_once(
                &resolved.plan,
                &["20260102".to_owned()],
                limit,
                false,
                &said,
            )
            .unwrap()
            .remove(0)
    };
    let day = read(10);
    let shown = day
        .hits
        .iter()
        .map(|hit| {
            let (_, name) = hit.metadata.path.split_once("/desk/").unwrap();
            let beside = day.beside.get(&hit.row_id).map_or(0, Vec::len);
            let times = day.said_at.get(&hit.row_id).map_or(0, Vec::len);
            (name, (beside, times))
        })
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(
        shown,
        std::collections::BTreeMap::from([
            ("100000_300/talents/activity.md", (2, 2)),
            ("110000_300/talents/activity.md", (0, 1)),
            ("120000_300/talents/topics.md", (0, 1)),
            ("130000_300/talents/activity.md", (0, 1)),
            ("130000_300/talents/topics.md", (0, 1)),
        ])
    );
    let beside = day
        .beside
        .values()
        .flatten()
        .map(|(agent, _)| agent.as_str())
        .collect::<Vec<_>>();
    assert_eq!(beside, ["topics", "screen_text"]);
    assert_eq!(day.repeats, 3);
    // The day has one count of its hits however many are shown.
    for limit in 1..6 {
        assert_eq!(read(limit).repeats, 3, "{limit}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_per_day_limit_and_row_bound() {
    let (root, connection) = seeded_root("fetch-day-hits-bound");
    for i in 0..10 {
        insert(
            &connection,
            &format!("boundterm alpha {i}"),
            &format!("20260101/item_{i}.md"),
            "20260101",
            "work",
            "pulse",
            "stream",
            i,
        );
        insert(
            &connection,
            &format!("boundterm beta {i}"),
            &format!("20260102/item_{i}.md"),
            "20260102",
            "work",
            "pulse",
            "stream",
            i,
        );
    }
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("boundterm");
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");
    assert_eq!(resolved.counts.total, 20);

    let days = vec!["20260102".to_string(), "20260101".to_string()];
    let hits = owner_index
        .fetch_day_hits(&resolved.plan, &days, 3)
        .expect("fetch day hits");

    assert_eq!(hits.len(), 2);
    assert_eq!(hits[0].0, "20260102");
    assert_eq!(hits[0].1.len(), 3);
    assert_eq!(hits[1].0, "20260101");
    assert_eq!(hits[1].1.len(), 3);

    let total_fetched: usize = hits.iter().map(|(_, h)| h.len()).sum();
    assert_eq!(total_fetched, 6);

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_preserves_day_and_relevance_order() {
    let (root, connection) = seeded_root("fetch-day-hits-order");
    insert(
        &connection,
        "orderterm match on day 1",
        "20260101/item.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "orderterm match on day 2",
        "20260102/item.md",
        "20260102",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "orderterm match on day 3",
        "20260103/item.md",
        "20260103",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("orderterm");
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");

    let requested_days = vec![
        "20260102".to_string(),
        "20260101".to_string(),
        "20260103".to_string(),
    ];
    let hits = owner_index
        .fetch_day_hits(&resolved.plan, &requested_days, 5)
        .expect("fetch day hits");

    assert_eq!(hits.len(), 3);
    assert_eq!(hits[0].0, "20260102");
    assert_eq!(hits[1].0, "20260101");
    assert_eq!(hits[2].0, "20260103");

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_reuses_resolved_plan_without_reresolve() {
    let (root, connection) = seeded_root("fetch-day-hits-reuse");
    insert(
        &connection,
        "reuseterm match a",
        "20260101/item.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "reuseterm match b",
        "20260102/item.md",
        "20260102",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("reuseterm");
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");

    let counters_before = owner_index.query_counters();
    assert_eq!(counters_before.aggregate_calls, 1);
    assert_eq!(counters_before.fetch_hits_calls, 0);

    let subset_a = vec!["20260101".to_string()];
    let hits_a = owner_index
        .fetch_day_hits(&resolved.plan, &subset_a, 5)
        .expect("fetch day hits a");
    assert_eq!(hits_a.len(), 1);

    let subset_b = vec!["20260102".to_string()];
    let hits_b = owner_index
        .fetch_day_hits(&resolved.plan, &subset_b, 5)
        .expect("fetch day hits b");
    assert_eq!(hits_b.len(), 1);

    let counters_after = owner_index.query_counters();
    assert_eq!(
        counters_after.aggregate_calls, 1,
        "no re-aggregation occurred"
    );
    assert_eq!(
        counters_after.fetch_hits_calls, 2,
        "two fetch_day_hits calls"
    );

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn resolve_counts_identical_requests_are_not_implicitly_deduped() {
    let (root, connection) = seeded_root("resolve-counts-no-hidden-cache");
    insert(
        &connection,
        "dedupetest match",
        "20260101/item.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("dedupetest");

    let _res1 = owner_index
        .resolve_counts(&req, reference_date())
        .expect("first resolve");
    let _res2 = owner_index
        .resolve_counts(&req, reference_date())
        .expect("second resolve");

    let counters = owner_index.query_counters();
    assert_eq!(
        counters.aggregate_calls, 2,
        "indexer-query executes each resolve_counts independently without implicit cache"
    );

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn has_rows_does_not_count_as_fetch_or_aggregate() {
    let (root, connection) = seeded_root("has-rows-probe-counting");
    insert(
        &connection,
        "firstterm unmatchedsecond",
        "20260101/item.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    // "firstterm missingterm" relaxes ladder, executing has_rows probe(s)
    let mut req = request("firstterm missingterm");
    req.relax = true;
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");

    assert!(resolved.counts.relaxed);
    let counters = owner_index.query_counters();
    assert_eq!(counters.aggregate_calls, 1);
    assert_eq!(
        counters.fetch_hits_calls, 0,
        "probes must not count as fetch_hits_calls"
    );

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_empty_days_does_not_query() {
    let (root, connection) = seeded_root("fetch-day-hits-empty");
    insert(
        &connection,
        "emptytest match",
        "20260101/item.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    let req = request("emptytest");
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");

    let counters_before = owner_index.query_counters();
    let hits = owner_index
        .fetch_day_hits(&resolved.plan, &[], 5)
        .expect("fetch empty days");

    assert!(hits.is_empty());
    let counters_after = owner_index.query_counters();
    assert_eq!(
        counters_after.fetch_hits_calls, counters_before.fetch_hits_calls,
        "empty days must not dispatch fetch query"
    );

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn fetch_day_hits_without_live_match_uses_recency() {
    let (root, connection) = seeded_root("fetch-day-hits-no-match");
    insert(
        &connection,
        "first entry on day",
        "20260101/pulse_1.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        0,
    );
    insert(
        &connection,
        "second entry on day",
        "20260101/pulse_2.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        1,
    );
    insert(
        &connection,
        "third entry on day",
        "20260101/pulse_3.md",
        "20260101",
        "work",
        "pulse",
        "stream",
        2,
    );
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open index");
    // Filter-only query has no live MATCH expression
    let req = SearchRequest {
        facet: Some("work".to_string()),
        ..SearchRequest::default()
    };
    let resolved = owner_index
        .resolve_counts(&req, reference_date())
        .expect("resolve counts");
    assert_eq!(resolved.counts.total, 3);
    assert!(!resolved.plan.0.has_live_match_expression);

    owner_index.trace_v2(TraceEventCodes::SQLITE_TRACE_STMT, Some(record_sql));
    SQL_TRACE.with(|trace| trace.borrow_mut().clear());

    let days = vec!["20260101".to_string()];
    let hits = owner_index
        .fetch_day_hits(&resolved.plan, &days, 10)
        .expect("fetch day hits");

    let trace = SQL_TRACE.with(|trace| trace.borrow().clone());
    owner_index.trace_v2(
        TraceEventCodes::SQLITE_TRACE_STMT,
        None::<fn(TraceEvent<'_>)>,
    );

    let fetch_stmts: Vec<&String> = trace
        .iter()
        .filter(|sql| sql.contains("SELECT content, path, day, facet, agent, stream, idx,"))
        .collect();

    assert_eq!(fetch_stmts.len(), 1, "exactly one fetch statement executed");
    assert!(
        fetch_stmts[0].contains("ORDER BY day DESC, rowid DESC"),
        "must order by recency (rowid DESC) when no live match: {}",
        fetch_stmts[0]
    );
    assert!(
        !fetch_stmts[0].contains("bm25"),
        "must not contain bm25 when no live match: {}",
        fetch_stmts[0]
    );

    assert_eq!(hits.len(), 1);
    let day_hits = &hits[0].1;
    assert_eq!(day_hits.len(), 3);
    // Verify rowid DESC order within the day (third inserted -> highest rowid -> first in results)
    assert!(day_hits[0].row_id > day_hits[1].row_id);
    assert!(day_hits[1].row_id > day_hits[2].row_id);
    assert_eq!(day_hits[0].metadata.path, "20260101/pulse_3.md");
    assert_eq!(day_hits[1].metadata.path, "20260101/pulse_2.md");
    assert_eq!(day_hits[2].metadata.path, "20260101/pulse_1.md");

    drop(owner_index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn activity_saved_details_stay_one_fetchable_entry_per_activity() {
    use crate::IndexedEntry;
    use solstone_core_indexer_store::scan::rescan_file;
    let rel = "facets/work/activities/20260107.jsonl";
    let rows = |root: &Path| -> Vec<(i64, i64, String)> {
        read_only(root)
            .prepare("SELECT rowid, idx, content FROM chunks WHERE path=?1 ORDER BY idx")
            .expect("prepare activity rows")
            .query_map([rel], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .expect("query activity rows")
            .collect::<Result<_, _>>()
            .expect("activity rows")
    };
    let fetch = |root: &Path, (row_id, idx, _): &(i64, i64, String), limit| {
        crate::read_indexed_entry(root, QueryBoundary::Owner, rel, *idx, *row_id, limit)
            .expect("read activity entry")
    };
    let hits = |root: &Path, query: &str| {
        owner_search(
            root,
            OwnerBoundary,
            &SearchRequest {
                query: query.to_string(),
                limit: 10,
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .expect("search activities")
        .results
        .into_iter()
        .map(|hit| (hit.metadata.path, hit.metadata.idx))
        .collect::<Vec<_>>()
    };
    let journal = |relations: Vec<serde_json::Value>| {
        [
            serde_json::json!({"id": "a", "title": "Planning", "story": {"body": "Planned the week."}, "relations": relations}),
            serde_json::json!({"id": "b", "title": "Review", "story": {"body": "Reviewed the draft."}}),
        ]
        .map(|record| record.to_string())
        .join("\n")
    };

    let root = temp_root("activity-saved-details");
    write_rel(
        &root,
        rel,
        &journal(vec![
            serde_json::json!({"note": "ship", "quote": "quarterlysentinel"}),
        ]),
    );
    scan_journal(&root, true).expect("scan activities");
    let before = rows(&root);
    assert_eq!(before.len(), 2);
    assert!(before[0].2.starts_with("### Planning"));
    assert!(before[0].2.contains("quarterlysentinel"));
    assert!(before[1].2.starts_with("### Review"));
    for row in &before {
        for limit in [16 * 1024, 64 * 1024] {
            assert_eq!(fetch(&root, row, limit), IndexedEntry::Found(row.2.clone()));
        }
    }
    assert_eq!(hits(&root, "quarterlysentinel"), [(rel.to_string(), 0)]);

    // An index built before saved details were added: an unchanged file keeps
    // its entries through an ordinary scan and takes the new text on rescan,
    // without its source being touched.
    let old_text = before[0]
        .2
        .split("\n\nSaved relation")
        .next()
        .unwrap()
        .to_string();
    Connection::open(db_path(&root))
        .expect("open index")
        .execute(
            "UPDATE chunks SET content=?1 WHERE rowid=?2",
            params![old_text, before[0].0],
        )
        .expect("simulate the earlier rendering");
    let source = root.join(rel);
    let (bytes, mtime) = (
        fs::read(&source).unwrap(),
        fs::metadata(&source).unwrap().modified().unwrap(),
    );
    scan_journal(&root, false).expect("incremental scan");
    assert_eq!(rows(&root)[0].2, old_text);
    assert!(hits(&root, "quarterlysentinel").is_empty());
    rescan_file(&root, Path::new(rel)).expect("rescan activity file");
    assert_eq!(rows(&root)[0].2, before[0].2);
    assert_eq!(hits(&root, "quarterlysentinel"), [(rel.to_string(), 0)]);
    assert_eq!(fs::read(&source).unwrap(), bytes);
    assert_eq!(fs::metadata(&source).unwrap().modified().unwrap(), mtime);

    // Growing and shrinking the first activity's additions never moves an
    // entry: both stay one row each, and a reference taken earlier reads its
    // own activity or nothing.
    let before = rows(&root);
    let mut grown: Vec<_> = (0..40)
        .map(|index| serde_json::json!({"note": format!("{index} {}", "g".repeat(1_000))}))
        .collect();
    grown.push(serde_json::json!({"note": "ship", "quote": "quarterlysentinel"}));
    for relations in [grown, Vec::new()] {
        write_rel(&root, rel, &journal(relations));
        rescan_file(&root, Path::new(rel)).expect("rescan activity file");
        let after = rows(&root);
        assert_eq!(after.len(), 2);
        assert!(after[0].2.starts_with("### Planning"));
        assert_eq!(after[1].2, before[1].2);
        for row in &after {
            assert!(row.2.len() <= 16 * 1024);
            assert_eq!(
                fetch(&root, row, 16 * 1024),
                IndexedEntry::Found(row.2.clone())
            );
        }
        for old in &before {
            match fetch(&root, old, 64 * 1024) {
                IndexedEntry::Found(text) | IndexedEntry::Reindexed(text) => {
                    assert_eq!(text, after[old.1 as usize].2)
                }
                IndexedEntry::NotFound => {}
                IndexedEntry::TooLarge => panic!("a fetchable entry became too large"),
            }
        }
    }

    fs::remove_file(&source).expect("delete activity file");
    scan_journal(&root, true).expect("scan after delete");
    assert!(rows(&root).is_empty());
    fs::remove_dir_all(root).expect("cleanup activity saved details");
}

#[test]
fn the_last_relaxed_rung_lets_a_word_match_as_a_prefix() {
    // An agent asks for `commit`; the journal says `commitment`.
    let (root, connection) = seeded_root("prefix-ladder");
    insert(
        &connection,
        "Saved commitment: send the numbers",
        "notes/promise.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    insert(
        &connection,
        "commuting by train",
        "notes/train.md",
        "20260101",
        "",
        "flow",
        "",
        0,
    );
    drop(connection);
    let mut query = request("commit");
    let strict = search(&root, &query, reference_date()).expect("strict search");
    assert!(strict.results.is_empty(), "a whole word stays a whole word");
    query.relax = true;
    let relaxed = search(&root, &query, reference_date()).expect("prefix rung");
    assert!(relaxed.relaxed);
    assert_eq!(relaxed.results.len(), 1);
    assert_eq!(relaxed.results[0].metadata.path, "notes/promise.md");
    let mut short = request("com");
    short.relax = true;
    let short = search(&root, &short, reference_date()).expect("short prefix");
    assert!(
        short.results.is_empty(),
        "a three-letter prefix is not tried"
    );
    fs::remove_dir_all(root).expect("cleanup prefix ladder index");
}

#[test]
fn retained_owner_search_observes_commits_and_releases_wal_snapshots() {
    let (root, writer) = seeded_root("retained-owner-search");
    insert(
        &writer,
        "copper first",
        "20260107/talents/first.md",
        "20260107",
        "",
        "first",
        "",
        0,
    );
    let request = SearchRequest {
        query: "copper".into(),
        ..Default::default()
    };
    let mut reader = open_owner_index(&root, OwnerBoundary).expect("owner reader");
    let first = reader
        .search(&request, reference_date())
        .expect("first search");
    assert_eq!(first.results.len(), 1);
    assert_eq!(
        serde_json::to_value(&first).unwrap(),
        serde_json::to_value(
            owner_search(&root, OwnerBoundary, &request, reference_date()).unwrap()
        )
        .unwrap()
    );
    writer.execute_batch("BEGIN; UPDATE chunks SET content='copper changed' WHERE path='20260107/talents/first.md'; COMMIT;").expect("writer commit");
    let changed = reader
        .search(&request, reference_date())
        .expect("fresh committed search");
    assert_eq!(changed.results[0].text, "copper changed");
    // An unfinished statement/read transaction would pin these committed WAL frames.
    let checkpoint: (i64, i64, i64) = writer
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("checkpoint with retained reader");
    assert_eq!(checkpoint, (0, 0, 0));
    assert_eq!(
        fs::metadata(db_path(&root).with_extension("sqlite-wal"))
            .unwrap()
            .len(),
        0
    );
    insert(
        &writer,
        "copper second",
        "20260107/talents/second.md",
        "20260107",
        "",
        "second",
        "",
        0,
    );
    assert_eq!(
        reader
            .search(&request, reference_date())
            .unwrap()
            .results
            .len(),
        2
    );
    let punctuation = SearchRequest {
        query: "!!!".into(),
        ..Default::default()
    };
    assert_eq!(
        serde_json::to_value(reader.search(&punctuation, reference_date()).unwrap()).unwrap(),
        serde_json::to_value(
            owner_search(&root, OwnerBoundary, &punctuation, reference_date()).unwrap()
        )
        .unwrap()
    );
    drop(reader);
    drop(writer);
    fs::remove_dir_all(root).expect("remove fixture");
}

#[test]
fn repaired_memberships_deny_partial_rows_then_restore_only_authorized_results() {
    use solstone_core_indexer_store::{
        chunk_sources::apply_path_lookup,
        classification_batch::{apply_classification_batch, drain_classifications},
    };
    let (root, conn) = seeded_root("membership-repair-boundary");
    let a = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let b = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    for (name, id) in [("A", a), ("B", b)] {
        fs::create_dir_all(root.join(format!("facets/{name}"))).unwrap();
        fs::write(
            root.join(format!("facets/{name}/facet.json")),
            format!(r#"{{"id":"{id}"}}"#),
        )
        .unwrap();
    }
    for i in 0..140 {
        let path = format!("facets/A/events/{i:03}.jsonl");
        insert(
            &conn,
            if i == 139 {
                "repairmarker lateauthorized"
            } else {
                "repairmarker"
            },
            &path,
            "20260107",
            "a",
            "events",
            "",
            0,
        );
        seed_classification(&conn, &path, "facets", "facet_owned", &[a]);
    }
    insert(
        &conn,
        "repairmarker foreign",
        "facets/B/events/one.jsonl",
        "20260107",
        "b",
        "events",
        "",
        0,
    );
    seed_classification(
        &conn,
        "facets/B/events/one.jsonl",
        "facets",
        "facet_owned",
        &[b],
    );
    finish_classification(&conn);
    drop(conn);
    apply_path_lookup(&root).unwrap();
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute_batch("DROP TABLE chunk_classification_facets")
        .unwrap();
    drop(conn);
    drop(open_index(&root).unwrap());
    let chosen = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [a.to_string()].into_iter().collect(),
        },
    );
    assert!(
        !owner_search(
            &root,
            OwnerBoundary,
            &request("repairmarker"),
            reference_date()
        )
        .unwrap()
        .results
        .is_empty()
    );
    assert!(
        connection_search(&root, &chosen, "repairmarker")
            .results
            .is_empty()
    );
    let partial = apply_classification_batch(&root).unwrap();
    assert!(!partial.completed);
    assert!(partial.remaining > 0);
    let partial_results = connection_search(&root, &chosen, "repairmarker").results;
    assert!(partial_results.iter().all(|r| !r.text.contains("foreign")));
    assert!(
        connection_search(&root, &chosen, "foreign")
            .results
            .is_empty()
    );
    assert!(
        connection_search(&root, &chosen, "lateauthorized")
            .results
            .is_empty()
    );
    drain_classifications(&root).unwrap();
    assert_eq!(
        connection_search(&root, &chosen, "lateauthorized")
            .results
            .len(),
        1
    );
    let final_results = connection_search(&root, &chosen, "repairmarker").results;
    assert!(!final_results.is_empty());
    assert!(final_results.iter().all(|r| !r.text.contains("foreign")));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn protected_video_notes_are_indexed_and_searchable_by_owner_but_excluded_from_connections() {
    let root = temp_root("protected-video-scan");
    let file_rel = "chronicle/20260910/desk/120000_60/120000_60_protected_video.jsonl";
    let indexed_rel = "20260910/desk/120000_60/120000_60_protected_video.jsonl";
    let fixture_a = r#"{"t":"protected_video","ts":1792027800000,"end_ts":1792030500000,"service":"Netflix","app":"Comet","title":"Netflix"}"#;
    let malformed = "{";
    let fixture_b = r#"{"t":"protected_video","ts":1000,"end_ts":91000,"service":"Apple TV"}"#;
    write_rel(
        &root,
        file_rel,
        &format!("{fixture_a}\n{malformed}\n{fixture_b}\n"),
    );

    scan_journal(&root, false).expect("scan journal");

    let chunks: Vec<(String, String)> = read_only(&root)
        .prepare("SELECT content, agent FROM chunks WHERE path = ?1")
        .expect("prepare chunk query")
        .query_map([indexed_rel], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("query chunks")
        .collect::<Result<_, _>>()
        .expect("collect chunks");
    assert_eq!(chunks.len(), 2);
    assert!(chunks.iter().all(|(_, agent)| agent == "protected_video"));

    let owner_response = owner_search(&root, OwnerBoundary, &request("netflix"), reference_date())
        .expect("owner search");
    assert_eq!(owner_response.results.len(), 1);
    assert_eq!(owner_response.results[0].metadata.path, indexed_rel);

    let boundary = connection_boundary(
        &["Transcripts", "Entities", "Facets"],
        ConnectionScope::WholeJournal,
    );
    let connection_response = connection_search(&root, &boundary, "netflix");
    assert!(
        connection_response
            .results
            .iter()
            .all(|hit| hit.metadata.path != indexed_rel)
    );

    fs::remove_dir_all(root).expect("cleanup protected video index");
}

#[test]
fn desktop_activity_notes_are_indexed_and_searchable_by_owner_but_excluded_from_connections() {
    let root = temp_root("desktop-activity-scan");
    let file_rel = "chronicle/20260910/desk/120000_60/120000_60_desktop_activity.jsonl";
    let indexed_rel = "20260910/desk/120000_60/120000_60_desktop_activity.jsonl";
    let fixture_a = r#"{"v":1,"t":"desktop_activity","kind":"foreground","method":"nsworkspace","ts":1792027800000,"end_ts":1792027800000,"app":"Finder","title":"Documents"}"#;
    let malformed = "{\"v\":1";
    let fixture_b = r#"{"v":1,"t":"desktop_activity","kind":"terminal","method":"tmux","ts":1000,"end_ts":2000,"exe":"bash"}"#;
    write_rel(
        &root,
        file_rel,
        &format!("{fixture_a}\n{malformed}\n{fixture_b}\n"),
    );

    // Sibling shape sidecar does not admit it to connections
    write_rel(
        &root,
        "chronicle/20260910/desk/120000_60/shape.json",
        r#"{"120000_60_desktop_activity.jsonl":"Browser"}"#,
    );

    scan_journal(&root, false).expect("scan journal");

    let chunks: Vec<(i64, String, String)> = read_only(&root)
        .prepare("SELECT rowid, content, agent FROM chunks WHERE path = ?1")
        .expect("prepare chunk query")
        .query_map([indexed_rel], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("query chunks")
        .collect::<Result<_, _>>()
        .expect("collect chunks");
    assert_eq!(chunks.len(), 2);
    assert!(
        chunks
            .iter()
            .all(|(_, _, agent)| agent == "desktop_activity")
    );

    let owner_response = owner_search(&root, OwnerBoundary, &request("Finder"), reference_date())
        .expect("owner search");
    assert_eq!(owner_response.results.len(), 1);
    assert_eq!(owner_response.results[0].metadata.path, indexed_rel);
    assert_eq!(owner_response.results[0].metadata.agent, "desktop_activity");

    let boundary = connection_boundary(
        &["Transcripts", "Entities", "Facets"],
        ConnectionScope::WholeJournal,
    );
    let connection_response = connection_search(&root, &boundary, "Finder");
    assert!(
        connection_response
            .results
            .iter()
            .all(|hit| hit.metadata.path != indexed_rel)
    );

    let row_id = chunks[0].0;
    let owner_entry = crate::read_indexed_entry(
        &root,
        crate::QueryBoundary::Owner,
        indexed_rel,
        0,
        row_id,
        16384,
    )
    .expect("owner entry");
    assert!(matches!(owner_entry, crate::IndexedEntry::Found(_)));

    let connection_entry = crate::read_indexed_entry(
        &root,
        crate::QueryBoundary::Connection(boundary),
        indexed_rel,
        0,
        row_id,
        16384,
    )
    .expect("connection entry");
    assert_eq!(connection_entry, crate::IndexedEntry::NotFound);

    fs::remove_dir_all(root).expect("cleanup desktop activity index");
}

#[test]
fn activity_observation_returns_the_stored_proof_or_nothing() {
    const A: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    const B: &str = "b1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";
    let (root, connection) = seeded_root("activity-observation");
    let path = "facets/work/activities/20260107.jsonl";
    let stored = "stored activity prose";
    insert(
        &connection,
        stored,
        path,
        "20260107",
        "work",
        "activity",
        "",
        0,
    );
    let row_id = connection.last_insert_rowid();
    let digest = [0x11_u8; 32];
    connection
        .execute(
            "INSERT INTO activity_provenance(rowid, digest, hidden) VALUES (?1, ?2, 1)",
            params![row_id, digest.as_slice()],
        )
        .expect("seed proof");
    insert(
        &connection,
        "visible activity prose",
        path,
        "20260107",
        "work",
        "activity",
        "",
        1,
    );
    let visible_id = connection.last_insert_rowid();
    connection
        .execute(
            "INSERT INTO activity_provenance(rowid, digest, hidden) VALUES (?1, ?2, 0)",
            params![visible_id, digest.as_slice()],
        )
        .expect("seed visible proof");
    insert(
        &connection,
        "no proof prose",
        path,
        "20260107",
        "work",
        "activity",
        "",
        2,
    );
    let bare_id = connection.last_insert_rowid();
    insert(
        &connection,
        "bad proof prose",
        path,
        "20260107",
        "work",
        "activity",
        "",
        3,
    );
    let bad_id = connection.last_insert_rowid();
    connection
        .execute(
            "INSERT INTO activity_provenance(rowid, digest, hidden) VALUES (?1, ?2, 0)",
            params![bad_id, vec![1_u8, 2, 3]],
        )
        .expect("seed short proof");
    insert(
        &connection,
        "text proof prose",
        path,
        "20260107",
        "work",
        "activity",
        "",
        4,
    );
    let text_id = connection.last_insert_rowid();
    connection
        .execute(
            "INSERT INTO activity_provenance(rowid, digest, hidden) VALUES (?1, ?2, 0)",
            params![text_id, "not-a-thirty-two-byte-digest"],
        )
        .expect("seed text proof");
    insert(
        &connection,
        "wide proof prose",
        path,
        "20260107",
        "work",
        "activity",
        "",
        5,
    );
    let wide_id = connection.last_insert_rowid();
    connection
        .execute(
            "INSERT INTO activity_provenance(rowid, digest, hidden) VALUES (?1, ?2, 0)",
            params![wide_id, vec![0xab_u8; 64]],
        )
        .expect("seed oversized proof");
    seed_classification(&connection, path, "facets", "facet_owned", &[A]);
    finish_classification(&connection);
    drop(connection);
    assert!(!root.join(path).exists());

    let read = |idx, row, max_bytes| {
        read_activity_observation(&root, QueryBoundary::Owner, path, idx, row, max_bytes)
            .expect("owner observation")
    };
    assert_eq!(
        read(0, row_id, 64 * 1024),
        ActivityObservationRead::Ready(ActivityObservation {
            content: stored.to_string(),
            digest,
            hidden: true,
        })
    );
    assert_eq!(
        read(1, visible_id, 64 * 1024),
        ActivityObservationRead::Ready(ActivityObservation {
            content: "visible activity prose".to_string(),
            digest,
            hidden: false,
        })
    );
    assert_eq!(
        read(2, bare_id, 64 * 1024),
        ActivityObservationRead::Unproven
    );
    assert_eq!(
        read(3, bad_id, 64 * 1024),
        ActivityObservationRead::Unavailable
    );
    let text_digest =
        read_activity_observation(&root, QueryBoundary::Owner, path, 4, text_id, 64 * 1024);
    assert!(
        matches!(text_digest, Ok(ActivityObservationRead::Unavailable)),
        "a text digest is unavailable, not an index error: {text_digest:?}"
    );
    assert_eq!(
        read(5, wide_id, 64 * 1024),
        ActivityObservationRead::Unavailable
    );
    assert_eq!(read(0, row_id, 4), ActivityObservationRead::Unavailable);
    assert_eq!(read(9, row_id, 64 * 1024), ActivityObservationRead::Absent);

    let inside = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [A.to_string()].into_iter().collect(),
        },
    );
    let outside = connection_boundary(
        &["Facets"],
        ConnectionScope::ChosenFacets {
            ids: [B.to_string()].into_iter().collect(),
        },
    );
    assert_eq!(
        read_activity_observation(
            &root,
            QueryBoundary::Connection(inside),
            path,
            0,
            row_id,
            64 * 1024
        )
        .expect("inside observation"),
        ActivityObservationRead::Ready(ActivityObservation {
            content: stored.to_string(),
            digest,
            hidden: true,
        })
    );
    assert_eq!(
        read_activity_observation(
            &root,
            QueryBoundary::Connection(outside),
            path,
            0,
            row_id,
            64 * 1024
        )
        .expect("outside observation"),
        ActivityObservationRead::Absent
    );

    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute("DROP TABLE activity_provenance", []).unwrap();
    drop(conn);
    assert_eq!(
        read(0, row_id, 64 * 1024),
        ActivityObservationRead::Unproven
    );
    assert!(!root.join(path).exists());
    fs::remove_dir_all(root).expect("cleanup activity observation");
}

#[test]
fn group_offset_populates_when_present_and_none_when_absent() {
    let (root, connection) = seeded_root("group-offset-presence");
    let normal_path = "20260101/default/100000_60/talents/audio.md";
    let screen_path = "20260101/default/100000_60/talents/screen_text.md";
    insert(
        &connection,
        "audio content",
        normal_path,
        "20260101",
        "work",
        "transcripts",
        "default",
        0,
    );
    insert(
        &connection,
        "screen content",
        screen_path,
        "20260101",
        "work",
        "screen_text",
        "default",
        0,
    );
    let screen_file_path = root.join("chronicle").join(screen_path);
    std::fs::create_dir_all(screen_file_path.parent().unwrap()).unwrap();
    std::fs::write(&screen_file_path, "screen content").unwrap();
    let hex_digest = "88a67de787e2e89a916694b7bf13a7a54602f6c18ae2a74ffece7154681630dd";
    connection.execute(
        "CREATE TABLE IF NOT EXISTS screen_text_source(path TEXT PRIMARY KEY, sha256 TEXT NOT NULL, bytes INTEGER NOT NULL, indexed_ms INTEGER NOT NULL)",
        [],
    ).unwrap();
    connection
        .execute(
            "INSERT INTO screen_text_source(path, sha256, bytes, indexed_ms) VALUES (?, ?, ?, ?)",
            rusqlite::params![screen_path, hex_digest, 14, 1000],
        )
        .unwrap();
    connection.execute(
        "CREATE TABLE IF NOT EXISTS chunk_group_offset(path TEXT NOT NULL, idx INTEGER NOT NULL, offset_ms INTEGER NOT NULL, PRIMARY KEY(path, idx))",
        [],
    ).unwrap();
    connection
        .execute(
            "INSERT INTO chunk_group_offset(path, idx, offset_ms) VALUES (?, ?, ?)",
            rusqlite::params![screen_path, 0, 42_000],
        )
        .unwrap();
    drop(connection);

    let mut owner_index = open_owner_index(&root, OwnerBoundary).expect("open owner index");
    let request = SearchRequest {
        query: "content".to_string(),
        limit: 10,
        offset: 0,
        day: None,
        day_from: None,
        day_to: None,
        facet: None,
        agent: None,
        stream: None,
        time_bucket: None,
        relax: false,
        counts: false,
        order: Order::Relevance,
        body_owner_words: false,
        glow_owner_text: false,
        transactions: Default::default(),
        without_entity_entries: false,
    };
    let response = owner_index
        .search(&request, jiff::civil::date(2026, 1, 1))
        .expect("search");
    assert_eq!(response.results.len(), 2);
    let screen_hit = response
        .results
        .iter()
        .find(|h| h.metadata.path == screen_path)
        .unwrap();
    assert_eq!(screen_hit.metadata.group_offset_ms, Some(42_000));
    let audio_hit = response
        .results
        .iter()
        .find(|h| h.metadata.path == normal_path)
        .unwrap();
    assert_eq!(audio_hit.metadata.group_offset_ms, None);
    assert!(owner_index.screen_text_hit_current(screen_hit));
    std::fs::write(&screen_file_path, "screen replacement").unwrap();
    solstone_core_indexer_store::scan::rescan_file(&root, &screen_file_path).unwrap();
    assert!(!owner_index.screen_text_hit_current(screen_hit));
    let replaced = owner_index
        .search(
            &SearchRequest::new("replacement", Order::Relevance),
            reference_date(),
        )
        .unwrap();
    assert_eq!(replaced.results.len(), 1);
    assert!(owner_index.screen_text_hit_current(&replaced.results[0]));
    drop(owner_index);
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn flat_and_day_searches_describe_each_row_in_full() {
    const DAY: &str = "20260102";
    const TRANSCRIPT: &str = "20260102/desk/100000_300/talents/audio.md";
    const SCREEN: &str = "20260102/desk/101000_300/talents/screen_text.md";
    const CALENDAR: &str = "20260102/phone_calendar/102000_300/calendar_00.jsonl";
    const CONVERSATION: &str = "20260102/import.claude/103000_300/conversation_transcript.jsonl";
    const BARE: &str = "notes/bare.md";
    const DIGEST: &str = "a2e08f02f9a2457b4235105c423dfe23ccc23d30984e1ba634552ded7a181a90";
    let stamp = "ab".repeat(32);
    let latest_idx = solstone_core_indexer_store::calendar::LISTING_IDX_BASE;

    let (root, connection) = seeded_root("hit-fields");
    let mut expected = Vec::new();
    let mut add = |text: &str, path: &str, labels: Option<[&str; 3]>, idx: i64| {
        connection
            .execute(
                "INSERT INTO chunks(content, path, day, facet, agent, stream, idx, time_bucket) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, '')",
                params![
                    text,
                    path,
                    DAY,
                    labels.map(|labels| labels[0]),
                    labels.map(|labels| labels[1]),
                    labels.map(|labels| labels[2]),
                    idx
                ],
            )
            .unwrap();
        record_chunk_source(&connection);
        let [facet, agent, stream] = labels.unwrap_or_default().map(str::to_owned);
        expected.push(crate::SearchHit {
            display_stamp: None,
            match_spans: Vec::new(),
            row_id: connection.last_insert_rowid(),
            id: format!("{path}:{idx}"),
            text: text.to_owned(),
            metadata: crate::SearchMetadata {
                day: DAY.to_owned(),
                facet,
                agent,
                stream,
                path: path.to_owned(),
                idx,
                group_offset_ms: None,
                source_digest: None,
                calendar: None,
            },
            score: 0.0,
        });
        expected.len() - 1
    };
    let transcript = add(
        "kestrel overhead",
        TRANSCRIPT,
        Some(["work", "audio", "desk"]),
        3,
    );
    let screen = add(
        "kestrel on screen",
        SCREEN,
        Some(["work", "screen_text", "desk"]),
        1,
    );
    let recorded = add(
        "kestrel walk booked",
        CALENDAR,
        Some(["", "calendar", "phone_calendar"]),
        0,
    );
    let latest = add(
        "kestrel walk",
        CALENDAR,
        Some(["", "calendar", "phone_calendar"]),
        latest_idx,
    );
    let conversation = add(
        "café kestrel",
        CONVERSATION,
        Some(["", "conversation", "import.claude"]),
        0,
    );
    add("kestrel alone", BARE, None, 0);

    write_rel(&root, &format!("chronicle/{SCREEN}"), "kestrel on screen");
    connection
        .execute(
            "INSERT INTO screen_text_source(path, sha256, bytes, indexed_ms) VALUES (?1, ?2, 17, 1000)",
            params![SCREEN, DIGEST],
        )
        .unwrap();
    connection
        .execute(
            "INSERT INTO chunk_group_offset(path, idx, offset_ms) VALUES (?1, 1, 42000)",
            [SCREEN],
        )
        .unwrap();
    expected[screen].metadata.group_offset_ms = Some(42_000);
    expected[screen].metadata.source_digest = Some(DIGEST.to_owned());
    for (hit, version, changed_at, continues) in [
        (recorded, "recorded", "2026-01-01T09:00:00-07:00", false),
        (latest, "latest", "2026-01-01T10:00:00-07:00", true),
    ] {
        connection
            .execute(
                "INSERT INTO calendar_hits(rowid, path, idx, version, event, occurrence, changed_at, continues) \
                 VALUES (?1, ?2, ?3, ?4, 'walk', '', ?5, ?6)",
                params![
                    expected[hit].row_id,
                    CALENDAR,
                    expected[hit].metadata.idx,
                    version,
                    changed_at,
                    continues
                ],
            )
            .unwrap();
        expected[hit].metadata.calendar = Some(crate::CalendarHit {
            version: if hit == latest {
                crate::CalendarVersion::Latest
            } else {
                crate::CalendarVersion::Recorded
            },
            changed_at: changed_at.to_owned(),
            continues,
        });
    }
    connection
        .execute(
            "INSERT INTO files(path, mtime, display_stamp) VALUES (?1, 1, ?2)",
            params![TRANSCRIPT, stamp],
        )
        .unwrap();
    drop(connection);

    // Scores are SQLite's. Both readers must give a row the same one, and the
    // better match first.
    let take_scores = |hits: &mut Vec<crate::SearchHit>| {
        assert!(hits.is_sorted_by(|a, b| a.score <= b.score));
        hits.sort_by_key(|hit| hit.row_id);
        hits.iter_mut()
            .map(|hit| std::mem::take(&mut hit.score))
            .collect::<Vec<_>>()
    };
    let mut index = open_owner_index(&root, OwnerBoundary).unwrap();
    let request = SearchRequest {
        query: "kestrel".to_owned(),
        limit: 50,
        ..SearchRequest::default()
    };
    let mut flat = index.search(&request, reference_date()).unwrap().results;
    let flat_scores = take_scores(&mut flat);
    assert_eq!(flat, expected);
    assert!(flat_scores.iter().all(|score| *score < 0.0));

    let plan = index
        .resolve_counts(&request, reference_date())
        .unwrap()
        .plan;
    let days = [DAY.to_owned()];
    expected[conversation]
        .match_spans
        .push("café ".len().."café kestrel".len());
    let mut by_day = index
        .fetch_day_hits_with_passages(&plan, &days, 50)
        .unwrap()
        .remove(0)
        .1;
    assert_eq!(take_scores(&mut by_day), flat_scores);
    assert_eq!(by_day, expected);

    expected[transcript].display_stamp = Some(stamp);
    let mut localized = index
        .fetch_localized_day_hits(&plan, &days, 50)
        .unwrap()
        .remove(0)
        .1;
    take_scores(&mut localized);
    assert_eq!(localized, expected);

    drop(index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn three_category_boundary_count_is_zero_for_screen_text_path_even_when_stored_as_transcripts() {
    let (root, connection) = seeded_root("three-category-screen-text-leak");
    let screen_path = "20260101/default/100000_60/talents/screen_text.md";
    insert(
        &connection,
        "stale screen text row",
        screen_path,
        "20260101",
        "work",
        "transcripts",
        "default",
        0,
    );
    drop(connection);

    let boundary = connection_boundary(
        &["transcripts", "entities", "facets"],
        ConnectionScope::WholeJournal,
    );
    let response = connection_search(&root, &boundary, "screen");
    assert_eq!(response.results.len(), 0);
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn screen_text_schema_absence_preserves_ordinary_search() {
    let (root, connection) = seeded_root("before-screen-text-schema");
    insert(
        &connection,
        "ordinary upgrade witness",
        "20260101/default/100000_60/talents/audio.md",
        "20260101",
        "work",
        "transcripts",
        "default",
        0,
    );
    connection
        .execute_batch("DROP TABLE chunk_group_offset; DROP TABLE screen_text_source;")
        .unwrap();
    drop(connection);
    let mut index = open_owner_index(&root, OwnerBoundary).unwrap();
    let request = SearchRequest::new("ordinary upgrade witness", Order::Relevance);
    let result = index.search(&request, reference_date()).unwrap();
    assert_eq!(result.results.len(), 1);
    assert_eq!(result.results[0].metadata.group_offset_ms, None);
    let resolved = index.resolve_counts(&request, reference_date()).unwrap();
    let days = index
        .fetch_day_hits(&resolved.plan, &["20260101".to_owned()], 5)
        .unwrap();
    assert_eq!(days[0].1.len(), 1);
    drop(index);
    let connection = read_only(&root);
    let recreated: bool = connection
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE name='chunk_group_offset')",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(!recreated, "reader must not upgrade the schema");
    drop(connection);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn screen_text_denial_preserves_case_and_near_name_siblings() {
    let (root, connection) = seeded_root("screen-text-exact-family");
    for (idx, name) in [
        "screen_text.md",
        "screen-text.md",
        "screenXtext.md",
        "SCREEN_TEXT.md",
        "screen_text_extra.md",
    ]
    .iter()
    .enumerate()
    {
        let path = format!("20260101/default/10{idx:02}00_60/talents/{name}");
        insert(
            &connection,
            "nearname witness",
            &path,
            "20260101",
            "work",
            "transcripts",
            "default",
            0,
        );
        seed_classification(&connection, &path, "transcripts", "segment_assigned", &[]);
    }
    drop(connection);
    let boundary = connection_boundary(&["facets"], ConnectionScope::WholeJournal);
    let response = connection_search(&root, &boundary, "nearname witness");
    assert_eq!(response.results.len(), 4);
    assert!(
        response
            .results
            .iter()
            .all(|hit| !hit.metadata.path.ends_with("/screen_text.md"))
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn possible_name_rows_return_only_through_an_admission_that_runs_inside_the_query() {
    let (root, connection) = seeded_root("possible-name-admission");
    let names = "20260101/default/100000_60/talents/possible_names.json";
    let brief = "20260101/default/100000_60/talents/audio.md";
    insert(
        &connection,
        "possible name: Friar",
        names,
        "20260101",
        "",
        "possible_names",
        "default",
        0,
    );
    insert(
        &connection,
        "possible name: Ana Lima",
        names,
        "20260101",
        "",
        "possible_names",
        "default",
        1,
    );
    insert(
        &connection,
        "the brief mentions Friar",
        brief,
        "20260101",
        "",
        "brief",
        "default",
        0,
    );
    insert(
        &connection,
        "Lima beans",
        brief,
        "20260101",
        "",
        "brief",
        "default",
        1,
    );
    for path in [names, brief] {
        connection
            .execute(
                "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?, 'transcripts', 'segment_assigned', 1, 0)",
                [path],
            )
            .unwrap();
    }
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, ?, 1, 0, NULL, 0)",
            [brief],
        )
        .unwrap();
    drop(connection);

    // Without an admission, neither owner nor connection searches return them.
    let owner = search(&root, &request("Friar"), reference_date()).unwrap();
    assert_eq!(
        owner
            .results
            .iter()
            .map(|h| (h.metadata.path.as_str(), h.metadata.idx))
            .collect::<Vec<_>>(),
        [(brief, 0)]
    );
    let boundary = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);
    let plain = connection_search(&root, &boundary, "Friar");
    assert_eq!(plain.results.len(), 1);

    // The admission sees each row's path, index and content, and decides.
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let recorded = std::sync::Arc::clone(&seen);
    let admission: crate::PossibleNameAdmission =
        std::sync::Arc::new(move |path: &str, idx: i64, content: &str| {
            recorded
                .lock()
                .unwrap()
                .push((path.to_owned(), idx, content.to_owned()));
            idx == 0
        });
    // Browsing checks only rows inside the requested dates, once per candidate.
    for (day, expected) in [("20260102", 0), ("20260101", 2)] {
        seen.lock().unwrap().clear();
        let page = crate::search_connection_with_possible_names(
            &root,
            &boundary,
            &ConnectionSearchRequest {
                day_from: Some(day.into()),
                day_to: Some(day.into()),
                limit: 50,
                relax: true,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
            std::sync::Arc::clone(&admission),
            std::sync::Arc::new(|_: &str, _: i64, _: &str| false),
        )
        .unwrap();
        assert!(!page.relaxed);
        assert_eq!(seen.lock().unwrap().len(), expected);
    }
    seen.lock().unwrap().clear();
    let admitted = crate::search_connection_with_possible_names(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "possible name".to_string(),
            limit: 50,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
        std::sync::Arc::clone(&admission),
        std::sync::Arc::new(|_: &str, _: i64, _: &str| false),
    )
    .unwrap();
    assert_eq!(
        admitted
            .results
            .iter()
            .map(|h| (h.metadata.path.as_str(), h.metadata.idx))
            .collect::<Vec<_>>(),
        [(names, 0)]
    );
    assert!(seen.lock().unwrap().contains(&(
        names.to_owned(),
        1,
        "possible name: Ana Lima".to_owned()
    )));
    // A refused row is not there to hold off relaxing: only it holds every
    // word, so the query relaxes to the brief that holds one.
    let refused = crate::search_connection_with_possible_names(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "Ana Lima".to_string(),
            limit: 50,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
        admission,
        std::sync::Arc::new(|_: &str, _: i64, _: &str| false),
    )
    .unwrap();
    assert_eq!(
        refused
            .results
            .iter()
            .map(|h| (h.metadata.path.as_str(), h.metadata.idx))
            .collect::<Vec<_>>(),
        [(brief, 1)]
    );
    assert!(refused.relaxed);

    // An older writer left the exact hit out of the lookup. Relaxation
    // must still prefer that row over a partial match.
    Connection::open(db_path(&root))
        .unwrap()
        .execute("DELETE FROM chunk_sources WHERE path = ?1", [brief])
        .unwrap();
    let exact = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "Lima beans".into(),
            day: Some("20260101".into()),
            limit: 5,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert!(!exact.relaxed);
    assert_eq!(exact.results.len(), 1);
    assert_eq!(exact.results[0].metadata.path, brief);

    // Owner sessions count only what they admit.
    let mut owner_index = open_owner_index(&root, OwnerBoundary).unwrap();
    let counts = owner_index
        .resolve_counts(&request("possible"), reference_date())
        .unwrap();
    assert_eq!(counts.counts.total, 0);
    owner_index
        .admit_possible_names(std::sync::Arc::new(|_: &str, _: i64, content: &str| {
            content.ends_with("Ana Lima")
        }))
        .unwrap();
    let counts = owner_index
        .resolve_counts(&request("possible"), reference_date())
        .unwrap();
    assert_eq!(counts.counts.total, 1);
    drop(owner_index);
    fs::remove_dir_all(root).expect("cleanup");
}

#[test]
fn coverage_finds_a_chunk_without_a_classification_with_or_without_the_path_lookup() {
    let root = temp_root("coverage-path-lookup");
    let note = "chronicle/20260107/talents/note.md";
    write_rel(&root, note, "# Note\n\nfirst kestrel words\n");
    // Another classified file, so only the missing row can read as incomplete.
    write_rel(
        &root,
        "chronicle/20260107/talents/other.md",
        "# Other\n\nunrelated words\n",
    );
    scan_journal(&root, true).expect("scan");
    let indexed = indexed_rows(&root, "talents/note.md");
    let path = indexed[0].1.clone();
    let boundary = connection_boundary(&["Transcripts", "Facets"], ConnectionScope::WholeJournal);
    let writable = Connection::open(db_path(&root)).unwrap();
    writable
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, '', 1, 0, NULL, 0)",
            [],
        )
        .unwrap();
    assert!(solstone_core_indexer_store::chunk_sources::path_lookup_ready(&writable));
    assert!(connection_search(&root, &boundary, "kestrel").coverage_complete);

    let (category, basis, eligible): (Option<String>, Option<String>, i64) = writable
        .query_row(
            "SELECT category, basis, eligible FROM chunk_classification WHERE path=?1",
            [&path],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    writable
        .execute("DELETE FROM chunk_classification WHERE path=?1", [&path])
        .unwrap();
    assert!(!connection_search(&root, &boundary, "kestrel").coverage_complete);

    let set_ready = |ready: i64| {
        writable
            .execute("UPDATE chunk_source_readiness SET ready = ?1", [ready])
            .unwrap();
    };
    set_ready(0);
    assert!(!connection_search(&root, &boundary, "kestrel").coverage_complete);

    writable
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?1, ?2, ?3, ?4, 0)",
            params![path, category, basis, eligible],
        )
        .unwrap();
    assert!(connection_search(&root, &boundary, "kestrel").coverage_complete);
    set_ready(1);
    assert!(connection_search(&root, &boundary, "kestrel").coverage_complete);
    drop(writable);
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn a_path_reads_the_same_entries_with_or_without_the_path_lookup() {
    let root = temp_root("path-entries-lookup");
    let note = "chronicle/20260107/talents/note.md";
    let other = "chronicle/20260107/talents/other.md";
    write_rel(
        &root,
        note,
        "# One\n\nfirst words\n\n# Two\n\nsecond words\n",
    );
    write_rel(&root, other, "# Other\n\nunrelated words\n");
    scan_journal(&root, true).expect("scan");
    let indexed = indexed_rows(&root, "talents/note.md");
    assert!(indexed.len() > 1, "{indexed:?}");
    let path = indexed[0].1.clone();
    let boundary = connection_boundary(&["Transcripts", "Facets"], ConnectionScope::WholeJournal);
    let read = || {
        let entries = crate::read_indexed_path_entries(&root, &boundary, &path, 50, 16384).unwrap();
        (
            entries.entries,
            entries.truncated,
            crate::indexed_path_has_later_chunk(&root, &boundary, &path).unwrap(),
        )
    };
    assert!(solstone_core_indexer_store::chunk_sources::path_lookup_ready(&read_only(&root)));
    let through_lookup = read();
    assert_eq!(through_lookup.0.len(), indexed.len());
    assert!(
        through_lookup.0[0].contains("first words"),
        "{through_lookup:?}"
    );
    assert!(through_lookup.2);
    Connection::open(db_path(&root))
        .unwrap()
        .execute("UPDATE chunk_source_readiness SET ready = 0", [])
        .unwrap();
    assert_eq!(read(), through_lookup);
    fs::remove_dir_all(&root).unwrap();
}

/// The row ids a search would have named for `rel`, read the way a test may.
fn indexed_rows(root: &Path, rel: &str) -> Vec<(i64, String, i64)> {
    let conn = read_only(root);
    let mut statement = conn
        .prepare(
            "SELECT s.rowid, s.path, c.idx FROM chunk_sources AS s \
             CROSS JOIN chunks AS c ON c.rowid = s.rowid \
             WHERE s.path LIKE '%' || ?1 ORDER BY s.rowid",
        )
        .unwrap();
    statement
        .query_map([rel], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn reindex(root: &Path, rel: &str, text: &str) {
    write_rel(root, rel, text);
    solstone_core_indexer_store::scan::rescan_file(root, &root.join(rel)).expect("re-index file");
}

#[test]
fn overlapping_weeks_drop_deleted_memories_before_search_catches_up() {
    let root = temp_root("week-trash");
    let sunday = "reflections/weekly/20251228.md";
    let monday = "reflections/weekly/20251229.md";
    let neighbour = "reflections/weekly/20260104.md";
    for path in [sunday, monday] {
        write_rel(
            &root,
            path,
            "kestrelgarden 20260103/talents/morning_briefing\n",
        );
    }
    write_rel(
        &root,
        neighbour,
        "kestrelgarden 20260105/talents/morning_briefing\n",
    );
    scan_journal(&root, true).unwrap();
    let days = |word| {
        search(&root, &request(word), reference_date())
            .unwrap()
            .results
            .into_iter()
            .map(|hit| hit.metadata.day)
            .collect::<BTreeSet<_>>()
    };
    let all = BTreeSet::from(["20251228".into(), "20251229".into(), "20260104".into()]);
    assert_eq!(days("kestrelgarden"), all);
    let store = "health/owner-asks.json";
    // No scan, rewriting or fallback to a different copy while uncertain.
    write_rel(&root, store, "{");
    assert!(days("kestrelgarden").is_empty());
    for rel in [sunday, monday, neighbour] {
        assert!(
            !solstone_core_indexer_store::SearchVisibility::default().admits_whole_week(&root, rel)
        );
        assert!(root.join(rel).is_file());
    }
    write_rel(&root, store, r#"{"version":1,"asks":{}}"#);
    assert_eq!(days("kestrelgarden"), all);
    write_rel(
        &root,
        store,
        r#"{"version":1,"asks":{"a":{"day":"20260103","cause":"trash:t","week":{}}}}"#,
    );
    let kept = BTreeSet::from(["20260104".to_owned()]);
    assert_eq!(days("kestrelgarden"), kept);
    assert!(
        !solstone_core_indexer_store::SearchVisibility::default().admits_whole_week(&root, monday)
    );

    // The deletion finished, but the writer hasn't refreshed the old rows yet.
    fs::remove_file(root.join(sunday)).unwrap();
    write_rel(
        &root,
        monday,
        "orchardgate 20260103/talents/morning_briefing\n",
    );
    fs::remove_file(root.join(store)).unwrap();
    assert_eq!(days("kestrelgarden"), kept);
    solstone_core_indexer_store::todo::refresh_now(
        &root,
        &[sunday.to_owned(), monday.to_owned()],
        solstone_core_indexer_store::todo::REFRESH_NOW_WAIT,
    )
    .unwrap();
    assert_eq!(days("orchardgate"), BTreeSet::from(["20251229".into()]));
    assert_eq!(days("kestrelgarden"), kept);
    let whole = |rel| {
        solstone_core_indexer_store::SearchVisibility::default().admits_whole_week(&root, rel)
    };
    let marker = "health/weekly-publication/20251229";
    write_rel(&root, marker, "pending");
    assert!(!whole(monday));
    assert!(days("orchardgate").is_empty());
    assert_eq!(days("kestrelgarden"), kept);
    fs::remove_file(root.join(marker)).unwrap();
    assert!(whole(monday));
    write_rel(
        &root,
        "reflections/weekly/20251229.json",
        r#"{"memories":[{"key":"orchard"}]}"#,
    );
    write_rel(
        &root,
        "reflections/weekly/20260104.json",
        r#"{"memories":[{"key":"garden"}]}"#,
    );
    write_rel(
        &root,
        "health/week-left-out.json",
        r#"{"keys":["orchard"]}"#,
    );
    assert!(!whole(monday));
    assert!(whole(neighbour));
    assert!(days("orchardgate").is_empty());
    assert_eq!(days("kestrelgarden"), kept);
    fs::remove_file(root.join("health/week-left-out.json")).unwrap();
    assert!(whole(monday));
    assert_eq!(days("orchardgate"), BTreeSet::from(["20251229".into()]));
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn an_entry_opened_after_its_file_was_indexed_again_reads_and_says_so() {
    use crate::IndexedEntry;
    let note = "chronicle/20260107/talents/note.md";
    let other = "chronicle/20260107/talents/other.md";

    // Another file indexed between the search and the re-index moves the rows.
    let root = temp_root("entry-reindexed-moved");
    write_rel(&root, note, "# Note\n\nfirst kestrel words\n");
    scan_journal(&root, true).expect("first scan");
    let (searched, path, idx) = indexed_rows(&root, "talents/note.md")[0].clone();
    reindex(&root, other, "# Other\n\nunrelated words\n");
    reindex(&root, note, "# Note\n\nsecond kestrel words\n");
    let now = indexed_rows(&root, "talents/note.md");
    assert!(now.iter().all(|(row, _, _)| *row != searched), "rows moved");
    let read = crate::read_indexed_entry(&root, QueryBoundary::Owner, &path, idx, searched, 16384)
        .unwrap();
    let IndexedEntry::Reindexed(content) = read else {
        panic!("expected the re-indexed entry, got {read:?}");
    };
    assert!(content.contains("second kestrel"));

    // A lookup that is not ready falls back to today's answer: gone.
    let writable = Connection::open(db_path(&root)).unwrap();
    writable
        .execute("UPDATE chunk_source_readiness SET ready = 0", [])
        .unwrap();
    drop(writable);
    assert_eq!(
        crate::read_indexed_entry(&root, QueryBoundary::Owner, &path, idx, searched, 16384)
            .unwrap(),
        IndexedEntry::NotFound
    );
    fs::remove_dir_all(&root).unwrap();

    // With nothing written in between, the re-index can hand back the same row
    // ids. The entry still reads, with its new text, and nothing here can tell
    // that it changed.
    let root = temp_root("entry-reindexed-same-rows");
    write_rel(&root, note, "# Note\n\nfirst kestrel words\n");
    scan_journal(&root, true).expect("first scan");
    let (searched, path, idx) = indexed_rows(&root, "talents/note.md")[0].clone();
    reindex(&root, note, "# Note\n\nsecond kestrel words\n");
    let read = crate::read_indexed_entry(&root, QueryBoundary::Owner, &path, idx, searched, 16384)
        .unwrap();
    assert!(
        read.content()
            .is_some_and(|text| text.contains("second kestrel")),
        "{read:?}"
    );
    if indexed_rows(&root, "talents/note.md")[0].0 == searched {
        assert!(matches!(read, IndexedEntry::Found(_)));
    } else {
        assert!(matches!(read, IndexedEntry::Reindexed(_)));
    }
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn finding_a_reindexed_entry_never_reads_all_of_chunks() {
    let (root, connection) = seeded_root("entry-reindexed-plan");
    drop(connection);
    let conn = read_only(&root);
    crate::execute::register_today_anywhere(&conn).expect("today");
    crate::execute::register_visibility(&conn, Some(root.clone())).unwrap();
    crate::execute::register_body_data_open(&conn, None).expect("body data");
    let whole_scan = |sql: &str| {
        let mut plan = conn
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .expect("explain");
        let unbound = vec![rusqlite::types::Value::Null; plan.parameter_count()];
        plan.query_map(rusqlite::params_from_iter(unbound), |row| {
            row.get::<_, String>(3)
        })
        .expect("plan")
        .map(Result::unwrap)
        .any(|step| step.contains("chunks VIRTUAL TABLE") && step.ends_with("INDEX 0:"))
    };
    // Control: matching `path` on `chunks` is the whole-index read.
    assert!(whole_scan("SELECT 1 FROM chunks WHERE path = ?"));
    assert!(!whole_scan(crate::execute::REINDEXED_ROWS));
    let (clause, _) = crate::execute::entry_row_predicate(&QueryBoundary::Owner, "p", 0);
    assert!(!whole_scan(&format!(
        "SELECT 1 FROM chunks WHERE {clause} LIMIT 1"
    )));
    drop(conn);
    fs::remove_dir_all(root).unwrap();
}

/// A journal with a complete index, whose file then took `damage`.
fn damaged_journal(name: &str, damage: fn(&Path)) -> PathBuf {
    let root = temp_root(name);
    fs::create_dir_all(root.join("config")).unwrap();
    fs::write(
        root.join("config/journal.json"),
        r#"{"identity":{"timezone":"UTC"}}"#,
    )
    .unwrap();
    for index in 0..80 {
        let source = root.join(format!(
            "chronicle/20260103/desktop/12{index:02}00_300/talents/activity.md"
        ));
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        fs::write(
            &source,
            format!("# note {index}\nkestrel note {}\n", "word ".repeat(60)),
        )
        .unwrap();
    }
    scan_journal(&root, true).unwrap();
    let db = db_path(&root);
    Connection::open(&db)
        .unwrap()
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .unwrap();
    damage(&db);
    root
}

fn scribble_header(db: &Path) {
    use std::io::Write;
    let mut file = fs::OpenOptions::new().write(true).open(db).unwrap();
    file.write_all(&[0x5a; 4096]).unwrap();
}

/// Noise over most pages but the first, so opening the file still works and the
/// failure comes from a real read.
fn scribble_pages(db: &Path) {
    use std::io::{Seek, SeekFrom, Write};
    let pages = fs::metadata(db).unwrap().len() / 4096;
    let mut file = fs::OpenOptions::new().write(true).open(db).unwrap();
    for page in 1..pages {
        file.seek(SeekFrom::Start(page * 4096)).unwrap();
        file.write_all(&[0x5a; 4096]).unwrap();
    }
}

/// SQLite says "malformed database schema" for this one, in other words.
fn scribble_schema(db: &Path) {
    let connection = Connection::open(db).unwrap();
    connection
        .execute_batch(
            "PRAGMA writable_schema=ON;
             UPDATE sqlite_master SET sql='not sql at all' WHERE name='files';
             PRAGMA writable_schema=OFF;
             PRAGMA wal_checkpoint(TRUNCATE);",
        )
        .unwrap();
}

fn check_is_listed(root: &Path) -> bool {
    solstone_core_indexer_store::todo::listed_attempts(
        root,
        solstone_core_indexer_store::todo::Token::IndexCheck,
    )
    .unwrap()
    .is_some()
}

#[test]
fn a_reader_failure_reaches_the_check() {
    type Read = fn(&Path) -> bool;
    let readers: [(&str, Read); 3] = [
        ("search", |root| {
            search(root, &request("kestrel"), reference_date()).is_err()
        }),
        ("connections", |root| {
            crate::load_edge_evidence(
                root,
                "a",
                "b",
                &crate::EdgeEvidenceRequest::default(),
                &[],
                &crate::EdgeAliases::default(),
            )
            .is_err()
        }),
        ("memory", |root| {
            crate::open_own_memory_index(root, std::time::Duration::from_secs(1)).is_err()
        }),
    ];
    for (name, read) in readers {
        for (shape, damage) in [
            ("header", scribble_header as fn(&Path)),
            ("pages", scribble_pages as fn(&Path)),
            ("schema", scribble_schema as fn(&Path)),
        ] {
            let root = damaged_journal(&format!("reader-damage-{name}-{shape}"), damage);
            assert!(!check_is_listed(&root));
            assert!(read(&root), "{name} on {shape} should fail");
            assert!(check_is_listed(&root), "{name} on {shape}");
            fs::remove_dir_all(&root).unwrap();
        }
    }
}

#[test]
fn a_reader_on_a_sound_index_asks_for_nothing() {
    let root = damaged_journal("reader-sound", |_| {});
    let answer = search(&root, &request("kestrel"), reference_date()).unwrap();
    assert!(!answer.results.is_empty());
    assert!(!check_is_listed(&root));
    fs::remove_dir_all(&root).unwrap();
}

/// Everything from a failing search to search answering again. The wait between
/// checks is moved along by hand, since the clock seam is the store's.
#[test]
fn search_recovers_by_itself_after_a_real_failure() {
    use solstone_core_indexer_store::todo::{DrainOptions, drain};
    let root = damaged_journal("reader-recovers", scribble_header);
    assert!(search(&root, &request("kestrel"), reference_date()).is_err());
    assert!(check_is_listed(&root));
    let first = drain(&root, DrainOptions::default()).unwrap();
    assert!(first.timed_out, "held for the second check");
    let due = fs::read_dir(root.join("indexer/todo"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| fs::read_to_string(path).is_ok_and(|text| text.contains("@index-check")))
        .unwrap();
    let mut entry: serde_json::Value = serde_json::from_slice(&fs::read(&due).unwrap()).unwrap();
    assert_eq!(entry["attempts"], 1);
    entry["not_before_ms"] = serde_json::json!(0);
    fs::write(&due, serde_json::to_vec(&entry).unwrap()).unwrap();
    for _ in 0..5 {
        drain(&root, DrainOptions::default()).unwrap();
    }
    assert!(!check_is_listed(&root));
    let answer = search(&root, &request("kestrel"), reference_date()).unwrap();
    assert!(!answer.results.is_empty());
    assert_eq!(answer.degraded, None, "the build finished");
    fs::remove_dir_all(&root).unwrap();
}

/// A day file holding an ordinary record, a body record with no owner words
/// and one with them, and the index rows for it: the ordinary record's entry at
/// position 0, whose words happen to hold a body entry's line, and the body
/// record's after it.
/// An ordinary record whose own words hold the body entry's line.
fn body_fixture_ordinary() -> serde_json::Value {
    serde_json::json!({"id": "a1", "activity": "meeting", "title": "Kestrel",
        "description": "of note\n- Kind: in a description"})
}

fn body_fixture_ordinary_entry() -> String {
    let record = body_fixture_ordinary().as_object().unwrap().clone();
    solstone_core_format::content::ordinary_entries(
        "facets/body/activities/20260107.jsonl",
        &[record],
    )
    .remove(0)
}

fn body_entry_root(name: &str) -> (PathBuf, &'static str) {
    const FILE: &str = "facets/body/activities/20260107.jsonl";
    let (root, connection) = seeded_root(name);
    let held = serde_json::json!({
        "id": "body_held", "source": "body", "activity": "workout", "title": "Kestrel Zebra",
        "edits": [{"timestamp": "2026-01-08T00:00:00Z", "actor": "owner:update",
            "fields": ["title"], "note": ""}],
    });
    let bare = serde_json::json!({"id": "body_bare", "source": "body", "activity": "sleep"});
    let other = body_fixture_ordinary();
    write_rel(&root, FILE, &format!("{bare}\n{held}\n{other}\n"));
    insert(
        &connection,
        &body_fixture_ordinary_entry(),
        FILE,
        "20260107",
        "body",
        "activity",
        "",
        0,
    );
    insert(
        &connection,
        "### Kestrel Zebra\n- Kind: workout\n- Day: 20260107",
        FILE,
        "20260107",
        "body",
        "activity",
        "",
        1,
    );
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?, 'facets', 'facet_owned', 1, 0)",
            [FILE],
        )
        .unwrap();
    connection
        .execute(
            "REPLACE INTO chunk_classification_backfill(id, cursor, completed, stalled, stalled_path, resume_count) VALUES (1, ?, 1, 0, NULL, 0)",
            [FILE],
        )
        .unwrap();
    drop(connection);
    (root, FILE)
}

fn hit_positions<'a>(hits: impl Iterator<Item = &'a crate::SearchHit>) -> Vec<i64> {
    let mut positions = hits.map(|hit| hit.metadata.idx).collect::<Vec<_>>();
    positions.sort_unstable();
    positions
}

const KESTREL_FILE: &str = "facets/body/activities/20260107.jsonl";

fn kestrel_sense_line() -> serde_json::Value {
    serde_json::json!({"id": "exercise_1", "activity": "exercise", "title": "Kestrel Ride",
        "stream": "import.strava", "segments": ["070000_300"], "created_at": 1})
}

/// A search for a Strava line in the index, its file as `extra` lines leave it.
fn sense_line_hits(name: &str, extra: &[serde_json::Value], marker: bool) -> Vec<i64> {
    let (root, connection) = seeded_root(name);
    let line = kestrel_sense_line();
    let entry = solstone_core_format::content::ordinary_entries(
        KESTREL_FILE,
        &[line.as_object().unwrap().clone()],
    )
    .remove(0);
    let mut text = format!("{line}\n");
    for other in extra {
        text.push_str(&format!("{other}\n"));
    }
    write_rel(&root, KESTREL_FILE, &text);
    if marker {
        write_rel(&root, "imports/.strava-converted", "");
    }
    insert(
        &connection,
        &entry,
        KESTREL_FILE,
        "20260107",
        "body",
        "activity",
        "",
        0,
    );
    connection
        .execute(
            "INSERT INTO chunk_classification(path, category, basis, eligible, unclassified) VALUES (?, 'transcript', 'test', 1, 0)",
            [KESTREL_FILE],
        )
        .ok();
    drop(connection);
    let mut asked = request("Kestrel");
    asked.body_owner_words = true;
    let results = search(&root, &asked, reference_date()).unwrap();
    let positions = hit_positions(results.results.iter());
    fs::remove_dir_all(root).unwrap();
    positions
}

fn kestrel_code_record(key: &str) -> serde_json::Value {
    serde_json::json!({"id": "body_code", "source": "body", "activity": "workout",
        "account": {"key": "import.strava\u{1f}1"},
        "converted": {"primary": key, "decided_at": "t",
            "lines": {key: {"sha256": "x", "hidden": false, "fields": {}}}}})
}

#[test]
fn a_strava_line_a_code_record_holds_comes_back_to_no_search() {
    assert_eq!(sense_line_hits("sense-open", &[], false), [0]);
    let other = kestrel_code_record("20260107|body|exercise_2");
    assert_eq!(sense_line_hits("sense-other", &[other], false), [0]);
    let held = kestrel_code_record("20260107|body|exercise_1");
    assert_eq!(
        sense_line_hits("sense-held", std::slice::from_ref(&held), false),
        [] as [i64; 0]
    );
    // Nothing left to convert: the search doesn't look.
    assert_eq!(sense_line_hits("sense-marker", &[held], true), [0]);
}

#[test]
fn a_body_entry_shows_from_one_side_of_an_open_move() {
    let (root, file) = body_entry_root("body-entry-move");
    let text = fs::read_to_string(root.join(file)).unwrap();
    let keyed = text.replace(
        r#""id":"body_held""#,
        r#""account":{"key":"k"},"id":"body_held""#,
    );
    assert_ne!(keyed, text);
    write_rel(&root, file, &keyed);
    let log = |placed: bool| {
        let intent = serde_json::json!({"move": "m", "key": "k", "record": "body_held",
            "from": {"day": "20260101", "facet": "other"},
            "to": {"day": "20260107", "facet": "body"}, "copy": {"id": "body_held"}});
        let done = serde_json::json!({"placed": "m", "appended": true});
        if placed {
            format!("{intent}\n{done}\n")
        } else {
            format!("{intent}\n")
        }
    };
    let mut opened = request("Kestrel");
    opened.body_owner_words = true;
    write_rel(&root, "imports/.body-moves.jsonl", &log(false));
    let waiting = search(&root, &opened, reference_date()).unwrap();
    assert_eq!(
        hit_positions(waiting.results.iter()),
        [0],
        "the target waits"
    );
    write_rel(&root, "imports/.body-moves.jsonl", &log(true));
    let placed = search(&root, &opened, reference_date()).unwrap();
    assert_eq!(
        hit_positions(placed.results.iter()),
        [0, 1],
        "the target shows"
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_body_entry_comes_back_only_to_a_search_that_asks_for_one() {
    let (root, _) = body_entry_root("body-entry-owner");
    // The default is closed: a talent's search, or any new caller, gets none.
    let closed = search(&root, &request("Kestrel"), reference_date()).unwrap();
    assert_eq!(hit_positions(closed.results.iter()), [0]);
    let mut opened = request("Kestrel");
    opened.body_owner_words = true;
    let open = search(&root, &opened, reference_date()).unwrap();
    assert_eq!(hit_positions(open.results.iter()), [0, 1]);
    fs::remove_dir_all(root).unwrap();
}

/// A default search, the only kind a talent makes, after the file changed and
/// before the indexer reached it.
fn default_positions_after_rewrite(name: &str, lines: &[serde_json::Value]) -> Vec<i64> {
    let (root, file) = body_entry_root(name);
    let text = lines
        .iter()
        .map(|line| format!("{line}\n"))
        .collect::<String>();
    write_rel(&root, file, &text);
    let results = search(&root, &request("Kestrel"), reference_date()).unwrap();
    let positions = hit_positions(results.results.iter());
    fs::remove_dir_all(root).unwrap();
    positions
}

fn body_fixture_held(edits: serde_json::Value) -> serde_json::Value {
    serde_json::json!({"id": "body_held", "source": "body", "activity": "workout",
        "title": "Kestrel Zebra", "edits": edits})
}

#[test]
fn an_ordinary_record_added_before_a_reindex_lets_no_body_words_through() {
    let held = body_fixture_held(serde_json::json!([{"timestamp": "2026-01-08T00:00:00Z",
        "actor": "owner:update", "fields": ["title"], "note": ""}]));
    let added = serde_json::json!({"id": "a2", "activity": "email", "title": "Other"});
    // The body entry's position 1 now falls in the ordinary range.
    assert_eq!(
        default_positions_after_rewrite("body-gate-added", &[held, body_fixture_ordinary(), added]),
        [0]
    );
}

#[test]
fn an_owner_edit_removed_before_a_reindex_lets_no_body_words_through() {
    let held = body_fixture_held(serde_json::json!([{"timestamp": "2026-01-08T00:00:00Z",
        "actor": "owner:update", "fields": ["title"], "note": "",
        "removed": "2026-01-09T00:00:00Z"}]));
    assert_eq!(
        default_positions_after_rewrite("body-gate-removed", &[held, body_fixture_ordinary()]),
        [0]
    );
}

#[test]
fn an_ordinary_entry_the_file_no_longer_says_is_held_back_until_reindexed() {
    let changed = serde_json::json!({"id": "a1", "activity": "meeting", "title": "Renamed"});
    assert!(default_positions_after_rewrite("body-gate-stale", &[changed]).is_empty());
}

#[test]
fn an_unreadable_day_file_vouches_for_nothing() {
    let (root, file) = body_entry_root("body-gate-unreadable");
    fs::remove_file(root.join(file)).unwrap();
    let results = search(&root, &request("Kestrel"), reference_date()).unwrap();
    assert!(results.results.is_empty());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_indexer_stores_what_an_ordinary_entry_is_compared_with() {
    let root = temp_root("body-gate-real-index");
    let file = "facets/body/activities/20260107.jsonl";
    write_rel(&root, "facets/body/facet.json", r#"{"title":"Body"}"#);
    let record = body_fixture_ordinary();
    write_rel(&root, file, &format!("{record}\n"));
    solstone_core_indexer_store::scan::scan_journal(&root, false).unwrap();
    let results = search(&root, &request("Kestrel"), reference_date()).unwrap();
    assert_eq!(hit_positions(results.results.iter()), [0]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn each_query_reads_the_day_file_as_it_is_then() {
    let (root, file) = body_entry_root("body-gate-each-query");
    let mut index = crate::open_owner_index(&root, OwnerBoundary).unwrap();
    let first = index.search(&request("Kestrel"), reference_date()).unwrap();
    assert_eq!(hit_positions(first.results.iter()), [0]);
    write_rel(&root, file, "");
    let second = index.search(&request("Kestrel"), reference_date()).unwrap();
    assert!(second.results.is_empty());
    drop(index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_session_answers_each_request_by_that_requests_own_setting() {
    let (root, _) = body_entry_root("body-entry-session");
    let mut index = crate::open_owner_index(&root, OwnerBoundary).unwrap();
    let mut opened = request("Kestrel");
    opened.body_owner_words = true;
    let open = index.search(&opened, reference_date()).unwrap();
    assert_eq!(hit_positions(open.results.iter()), [0, 1]);
    let closed = index.search(&request("Kestrel"), reference_date()).unwrap();
    assert_eq!(hit_positions(closed.results.iter()), [0]);
    drop(index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_connection_gets_a_body_entry_only_as_its_admission_says_and_a_refused_one_leaves_no_trace() {
    let (root, file) = body_entry_root("body-entry-connection");
    let boundary = connection_boundary(&["facets"], ConnectionScope::WholeJournal);
    // A connection search with no admission returns none.
    let plain = connection_search(&root, &boundary, "Kestrel");
    assert_eq!(
        plain
            .results
            .iter()
            .map(|hit| hit.metadata.idx)
            .collect::<Vec<_>>(),
        [0]
    );

    let admitted = |answer: bool, query: &str, relax: bool| {
        let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let recorded = std::sync::Arc::clone(&seen);
        let body: crate::BodyEntryAdmission =
            std::sync::Arc::new(move |path: &str, idx: i64, _: &str| {
                recorded.lock().unwrap().push((path.to_owned(), idx));
                answer
            });
        let response = crate::search_connection_with_possible_names(
            &root,
            &boundary,
            &ConnectionSearchRequest {
                query: query.to_string(),
                limit: 50,
                relax,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
            std::sync::Arc::new(|_: &str, _: i64, _: &str| false),
            body,
        )
        .unwrap();
        (response, seen)
    };
    let (allowed, seen) = admitted(true, "Kestrel", false);
    assert_eq!(allowed.results.len(), 2);
    // Only the body record's entry is asked about: the ordinary record's words
    // holding the same line don't make it one.
    assert_eq!(*seen.lock().unwrap(), [(file.to_owned(), 1)]);

    // Every word matches only the refused entry, so the query relaxes to the
    // ordinary record's, as if the entry were not there.
    let (relaxed, _) = admitted(false, "Kestrel Zebra", true);
    assert!(relaxed.relaxed, "a refused entry doesn't stop a relax");
    assert_eq!(
        relaxed
            .results
            .iter()
            .map(|hit| hit.metadata.idx)
            .collect::<Vec<_>>(),
        [0]
    );
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn connection_text_search_ranks_multi_term_and_rare_matches_ahead_of_newer_common_word_flood() {
    let root = temp_root("connection-bm25-relevance");
    for day in 1..=12 {
        write_rel(
            &root,
            &format!("chronicle/202512{day:02}/talk/180000_300/talents/audio.md"),
            "Quiet supper at home with soup and bread.\n",
        );
    }
    write_rel(
        &root,
        "chronicle/20250220/talk/194000_720/audio.jsonl",
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"19:41:16\",\"speaker\":\"(the templar)\",\"text\":\"Southwell verses by heart and a stranger at supper\"}\n",
        ),
    );
    scan_journal(&root, true).expect("scan");
    let boundary = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);

    // Relaxed OR query ("Southwell supper stranger quicksilver") must rank the
    // February multi-term hit #1 ahead of all 12 December single-word "supper" hits.
    let response = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "Southwell supper stranger quicksilver".to_string(),
            limit: 20,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(response.order, Order::Relevance);
    assert!(response.relaxed);
    assert!(response.speech_transcripts_indexed);
    assert!(!response.results.is_empty());
    assert_eq!(response.results[0].metadata.day, "20250220");
    assert_eq!(
        response.results[0].metadata.path,
        "20250220/talk/194000_720/audio.jsonl"
    );

    // Blank-query browsing stays Recency (newest December day first).
    let browse = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: String::new(),
            day_from: Some("20250101".to_string()),
            day_to: Some("20251231".to_string()),
            limit: 5,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(browse.order, Order::Recency);
    assert_eq!(browse.results[0].metadata.day, "20251212");
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn connection_relevance_pagination_matches_between_keyed_and_fallback_paths() {
    let root = temp_root("connection-bm25-cursor");
    // Mix of distinct scores (1, 2, 3 term occurrences) and identical-score ties across days.
    for (day, text) in [
        ("20250110", "kestrel kestrel kestrel rareword"),
        ("20250210", "kestrel kestrel"),
        ("20250310", "kestrel"),
        ("20250410", "kestrel"),
        ("20250510", "kestrel"),
        ("20250610", "kestrel kestrel"),
        ("20250710", "kestrel"),
    ] {
        write_rel(
            &root,
            &format!("chronicle/{day}/talk/100000_300/talents/audio.md"),
            text,
        );
    }
    // Keep the best score decisive, then force a continuation through
    // a tie that the bounded ranking window cannot settle.
    for index in 0..260 {
        write_rel(
            &root,
            &format!("chronicle/20250710/talk{index}/100000_300/talents/audio.md"),
            "kestrel",
        );
    }
    scan_journal(&root, true).expect("scan");
    let boundary = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);

    let paginate_all = |root: &Path| -> Vec<(String, i64)> {
        let mut collected = Vec::new();
        let mut cursor = None;
        loop {
            let response = crate::search_connection(
                root,
                &boundary,
                &ConnectionSearchRequest {
                    query: "kestrel rareword missingterm".to_string(),
                    limit: if cursor.is_none() { 1 } else { 37 },
                    relax: true,
                    start_after: cursor.clone(),
                    ..ConnectionSearchRequest::default()
                },
                reference_date(),
            )
            .unwrap();
            assert_eq!(response.order, Order::Relevance);
            assert!(response.relaxed);
            if response.results.is_empty() {
                break;
            }
            let last = response.results.last().unwrap();
            cursor = Some(crate::types::ConnectionStartAfter {
                day: last.metadata.day.clone(),
                path: last.metadata.path.clone(),
                idx: last.metadata.idx,
                score_bits: Some(last.score.to_bits()),
            });
            for hit in response.results {
                collected.push((hit.metadata.path, hit.metadata.idx));
            }
        }
        collected
    };

    assert!(solstone_core_indexer_store::chunk_sources::path_lookup_ready(&read_only(&root)));
    let single_shot: Vec<(String, i64)> = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "kestrel rareword missingterm".to_string(),
            limit: 300,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap()
    .results
    .into_iter()
    .map(|hit| (hit.metadata.path, hit.metadata.idx))
    .collect();
    assert_eq!(single_shot.len(), 267);
    assert_eq!(
        single_shot[0].0,
        "20250110/talk/100000_300/talents/audio.md"
    );

    let paged_keyed = paginate_all(&root);
    assert_eq!(paged_keyed, single_shot);

    // Disable chunk_source_readiness to exercise the fallback CTE path.
    Connection::open(db_path(&root))
        .unwrap()
        .execute("UPDATE chunk_source_readiness SET ready = 0", [])
        .unwrap();
    let paged_fallback = paginate_all(&root);
    assert_eq!(paged_fallback, single_shot);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn selected_email_search_requires_messages_permission_and_excludes_spoken_only() {
    let root = temp_root("selected-email-messages-gate");
    write_rel(&root, "facets/work/facet.json", r#"{"title":"Work"}"#);
    write_rel(
        &root,
        "chronicle/20250618/import.email/101600_300/facets.json",
        r#"{"facets":["work"]}"#,
    );
    let header = serde_json::json!({
        "source": "email",
        "provider": "gmail",
        "first_sent_at": "2025-06-18T17:16:00Z",
        "last_sent_at": "2025-06-18T17:16:00Z",
        "email_schema": 1
    });
    let row = serde_json::json!({
        "start": "10:16:00",
        "source_ms": 1750266960000_i64,
        "sent_at": "2025-06-18T10:16:00-07:00",
        "speaker": "Robin",
        "is_owner": true,
        "to": ["Casey"],
        "cc": ["Lee"],
        "text": "Yes, the afternoon works.\n\nI've attached the revised agenda.",
        "reply_to": {
            "author": "Casey",
            "sent_at": "2025-06-17T16:20:00-07:00",
            "text": "Could we meet on Thursday afternoon?",
            "truncated": true
        },
        "attachments": [
            { "name": "agenda.pdf", "item_ref": "fixture-document-01" },
            { "name": "site-photo.jpg" }
        ],
        "email": { "provider": "gmail", "key": "gm:1" }
    });
    write_rel(
        &root,
        "chronicle/20250618/import.email/101600_300/conversation_transcript.jsonl",
        &format!("{header}\n{row}\n"),
    );
    write_rel(
        &root,
        "chronicle/20250618/import.email/101600_300/document_transcript.md",
        "Plan B is in room seven.\n",
    );
    scan_journal(&root, true).expect("scan");

    // Messages-only connection finds the owner turn, the answered message, and shared filenames,
    // and never finds the sibling extracted PDF.
    let messages_only = connection_boundary(&["messages"], ConnectionScope::WholeJournal);
    let hit_owner = connection_search(&root, &messages_only, "revised agenda");
    assert_eq!(hit_owner.results.len(), 1);
    let hit_reply = connection_search(&root, &messages_only, "Thursday afternoon");
    assert_eq!(hit_reply.results.len(), 1);
    let hit_pdf = connection_search(&root, &messages_only, "room seven");
    assert!(hit_pdf.results.is_empty());

    // Transcripts-only connection finds neither the email nor the PDF.
    let spoken_only = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);
    assert!(
        connection_search(&root, &spoken_only, "revised agenda")
            .results
            .is_empty()
    );
    assert!(
        connection_search(&root, &spoken_only, "Thursday afternoon")
            .results
            .is_empty()
    );

    // Documents-only connection finds the sibling PDF, never the email.
    let docs_only = connection_boundary(&["documents"], ConnectionScope::WholeJournal);
    assert_eq!(
        connection_search(&root, &docs_only, "room seven")
            .results
            .len(),
        1
    );
    assert!(
        connection_search(&root, &docs_only, "revised agenda")
            .results
            .is_empty()
    );

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn relevance_collapse_key_and_tie_priority_cover_segments_exclusions_and_fidelity() {
    use crate::execute::{relevance_collapse_key, relevance_tie_priority};

    // Chronicle segments collapse across all primary and derived files.
    for path in [
        "20250211/talk/082200_480/audio.jsonl",
        "chronicle/20250211/talk/082200_480/audio.jsonl",
        "20250211/talk/082200_480/mic_audio.jsonl",
        "20250211/talk/082200_480/sys_audio.jsonl",
        "20250211/talk/082200_480/session_transcript.jsonl",
        "20250211/talk/082200_480/talents/topics.md",
        "20250211/talk/082200_480/talents/activity.md",
        "20250211/talk/082200_480/talents/sense.md",
        "20250211/talk/082200_480/talents/company/notes.md",
    ] {
        assert_eq!(
            relevance_collapse_key(path),
            Some("20250211/talk/082200_480"),
            "{path}"
        );
    }
    assert_eq!(
        relevance_collapse_key("20250508/import.image/170500_0/image_transcript.md"),
        Some("20250508/import.image/170500_0")
    );
    assert_eq!(
        relevance_collapse_key("20251124/obsidian/202000_240/note_transcript.md"),
        Some("20251124/obsidian/202000_240")
    );
    assert_eq!(
        relevance_collapse_key("20250311/desk/061500_180/talents/screen_text.md"),
        Some("20250311/desk/061500_180")
    );
    assert_eq!(
        relevance_collapse_key("20250512/import.document/150000_0/document_transcript.md"),
        Some("20250512/import.document/150000_0")
    );
    // Legacy streamless chronicle segment collapses consistently across direct and talents files.
    assert_eq!(
        relevance_collapse_key("20250211/082200_480/audio.jsonl"),
        Some("20250211/082200_480")
    );
    assert_eq!(
        relevance_collapse_key("20250211/082200_480/talents/topics.md"),
        Some("20250211/082200_480")
    );
    // Day-level location document stays collapsed per path.
    assert_eq!(
        relevance_collapse_key("20250211/location.md"),
        Some("20250211/location.md")
    );

    // Exclusions stay uncollapsed.
    for uncollapsed in [
        "20250101/calendar/070000_300/calendar_001903b5.jsonl",
        "20250211/talk/082200_480/talents/possible_names.json",
        "20251230/import.apple_health/060000_300/body.jsonl",
        "20251230/body.md",
        "20251230/talents/summary.md",
        "facets/company/activities/20250922.jsonl",
        "facets/household/entities/20250616.jsonl",
        "facets/writing/entities/william_shakespeare/observations.jsonl",
        "reflections/weekly/20250921.md",
        "imports/job1/summary.md",
    ] {
        assert_eq!(relevance_collapse_key(uncollapsed), None, "{uncollapsed}");
    }

    // Tie-break priority: speech (0) < primary transcript/screen_text (1) < derived talents/other (2).
    assert_eq!(
        relevance_tie_priority("20250211/talk/082200_480/audio.jsonl"),
        0
    );
    assert_eq!(
        relevance_tie_priority("20250211/talk/082200_480/mic_audio.jsonl"),
        0
    );
    assert_eq!(
        relevance_tie_priority("20250211/talk/082200_480/note_transcript.md"),
        1
    );
    assert_eq!(
        relevance_tie_priority("20250311/desk/061500_180/talents/screen_text.md"),
        1
    );
    assert_eq!(
        relevance_tie_priority("20250211/talk/082200_480/talents/topics.md"),
        2
    );
    assert_eq!(
        relevance_tie_priority("20250211/talk/082200_480/talents/sense.md"),
        2
    );
    assert_eq!(
        relevance_tie_priority("facets/household/entities/20250616.jsonl"),
        2
    );
}

#[test]
fn connection_relevance_collapses_chronicle_segments_prefers_audio_on_tie_and_paginates_cleanly() {
    let root = temp_root("connection-segment-collapse");
    // Segment A: 4 files (audio.jsonl with 2 matching lines, topics.md, activity.md, sense.md).
    // Give topics.md the strongest multi-term score; audio.jsonl and sense.md also match.
    write_rel(
        &root,
        "chronicle/20250211/talk/082200_480/audio.jsonl",
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"08:22:16\",\"speaker\":\"davy\",\"text\":\"Raleigh gold in Guiana\"}\n",
            "{\"start\":\"08:23:26\",\"speaker\":\"sailor\",\"text\":\"faces chests gold in Guiana\"}\n",
        ),
    );
    write_rel(
        &root,
        "chronicle/20250211/talk/082200_480/talents/topics.md",
        "## Topics\n\n- Raleigh city of gold faces chests\n\n## Quotes\n\n- Raleigh gold faces chests\n",
    );
    write_rel(
        &root,
        "chronicle/20250211/talk/082200_480/talents/activity.md",
        "Raleigh gold faces chests summary.\n",
    );
    write_rel(
        &root,
        "chronicle/20250211/talk/082200_480/talents/sense.md",
        "Raleigh gold discussion.\n",
    );

    // Segment B: exact BM25 tie between audio.jsonl and talents/sense.md (identical rendered tokens,
    // since audio.jsonl renders `[start] speaker: text` into FTS5).
    write_rel(
        &root,
        "chronicle/20250922/talk/091500_840/audio.jsonl",
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"09:15:44\",\"speaker\":\"clerk\",\"text\":\"Raleigh pillar rumour\"}\n",
        ),
    );
    write_rel(
        &root,
        "chronicle/20250922/talk/091500_840/talents/sense.md",
        "[09:15:44] clerk: Raleigh pillar rumour\n",
    );

    // Segment C: separate conversation matching Raleigh.
    write_rel(
        &root,
        "chronicle/20250315/talk/073000_480/audio.jsonl",
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"07:30:50\",\"speaker\":\"kemp\",\"text\":\"Raleigh sailed away\"}\n",
        ),
    );
    write_rel(
        &root,
        "chronicle/20250315/talk/073000_480/talents/activity.md",
        "Raleigh sailing note.\n",
    );

    scan_journal(&root, true).expect("scan");

    let run_checks = |boundary: &ConnectionBoundary, query: &str, expect_seg_a_audio: bool| {
        let single_shot = crate::search_connection(
            &root,
            boundary,
            &ConnectionSearchRequest {
                query: query.to_string(),
                limit: 20,
                relax: true,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
        assert_eq!(single_shot.order, Order::Relevance);
        let keys: Vec<String> = single_shot
            .results
            .iter()
            .filter_map(|hit| {
                crate::execute::relevance_collapse_key(&hit.metadata.path).map(str::to_owned)
            })
            .collect();
        let unique_keys: BTreeSet<&str> = keys.iter().map(String::as_str).collect();
        assert_eq!(
            keys.len(),
            unique_keys.len(),
            "duplicate chronicle segments in single_shot: {keys:?}"
        );
        assert_eq!(
            unique_keys.len(),
            3,
            "all 3 distinct segments surface: {keys:?}"
        );
        if expect_seg_a_audio {
            let seg_a = single_shot
                .results
                .iter()
                .find(|hit| hit.metadata.path.starts_with("20250211/talk/082200_480/"))
                .expect("segment A must not vanish when topics.md is denied by row_clause");
            assert!(
                !seg_a.metadata.path.ends_with("/talents/topics.md"),
                "denied topics.md leaked: {}",
                seg_a.metadata.path
            );
        }

        // Paginate limit=1 across both keyed and fallback paths and assert exact parity.
        let paginate = || -> Vec<(String, i64)> {
            let mut collected = Vec::new();
            let mut cursor = None;
            loop {
                let page = crate::search_connection(
                    &root,
                    boundary,
                    &ConnectionSearchRequest {
                        query: query.to_string(),
                        limit: 1,
                        relax: true,
                        start_after: cursor.clone(),
                        ..ConnectionSearchRequest::default()
                    },
                    reference_date(),
                )
                .unwrap();
                if page.results.is_empty() {
                    break;
                }
                let last = page.results.last().unwrap();
                cursor = Some(crate::types::ConnectionStartAfter {
                    day: last.metadata.day.clone(),
                    path: last.metadata.path.clone(),
                    idx: last.metadata.idx,
                    score_bits: Some(last.score.to_bits()),
                });
                for hit in page.results {
                    collected.push((hit.metadata.path, hit.metadata.idx));
                }
            }
            collected
        };

        let expected: Vec<(String, i64)> = single_shot
            .results
            .iter()
            .map(|hit| (hit.metadata.path.clone(), hit.metadata.idx))
            .collect();
        assert_eq!(paginate(), expected, "keyed limit=1 pagination parity");

        Connection::open(db_path(&root))
            .unwrap()
            .execute("UPDATE chunk_source_readiness SET ready = 0", [])
            .unwrap();
        assert_eq!(paginate(), expected, "fallback limit=1 pagination parity");
        Connection::open(db_path(&root))
            .unwrap()
            .execute("UPDATE chunk_source_readiness SET ready = 1", [])
            .unwrap();
    };

    // 1. Full categories including messages (enabling legacy topics.md alongside transcripts + facets):
    //    Use a relaxed-OR query (no single chunk holds every word) AND a single-term strict-AND
    //    query so both rungs prove multi-chunk segment collapse and limit=1 pagination parity.
    let full = connection_boundary(
        &[
            "transcripts",
            "messages",
            "facets",
            "entities",
            "screen_text",
            "body",
            "notes",
            "documents",
            "calendar",
            "photos",
        ],
        ConnectionScope::WholeJournal,
    );
    run_checks(&full, "Raleigh city gold faces chests ElDorado", false);
    run_checks(&full, "Raleigh", false);

    // Exact tie-break check on Segment B: audio.jsonl beats talents/sense.md on identical BM25 score.
    let tie = crate::search_connection(
        &root,
        &full,
        &ConnectionSearchRequest {
            query: "pillar rumour".to_string(),
            limit: 10,
            relax: false,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(tie.results.len(), 1);
    assert_eq!(
        tie.results[0].metadata.path,
        "20250922/talk/091500_840/audio.jsonl"
    );

    // 2. Without messages (topics.md passes key_clause via solstone_is_topic, then fails
    //    solstone_current_topic_chunk in row_clause): Segment A MUST fall through to its
    //    admitted audio/activity hit rather than disappearing, on page 1 and across pages.
    let no_messages =
        connection_boundary(&["transcripts", "facets"], ConnectionScope::WholeJournal);
    run_checks(
        &no_messages,
        "Raleigh city gold faces chests ElDorado",
        true,
    );

    // 3. Without transcripts (only facets): Segment A/B/C still return their admitted facets hits
    //    and zero audio.jsonl or topics.md leaks.
    let facets_only = connection_boundary(&["facets"], ConnectionScope::WholeJournal);
    let facets_res = crate::search_connection(
        &root,
        &facets_only,
        &ConnectionSearchRequest {
            query: "Raleigh".to_string(),
            limit: 10,
            relax: false,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(facets_res.results.len(), 3);
    assert!(facets_res.results.iter().all(|hit| {
        !hit.metadata.path.ends_with("/audio.jsonl")
            && !hit.metadata.path.ends_with("/talents/topics.md")
    }));

    // 4. Blank-query browse stays Order::Recency and is NOT collapsed across files of a segment.
    let browse = crate::search_connection(
        &root,
        &no_messages,
        &ConnectionSearchRequest {
            query: String::new(),
            day: Some("20250922".to_string()),
            limit: 10,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    assert_eq!(browse.order, Order::Recency);
    assert_eq!(browse.results.len(), 2);

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn speech_line_admission_runs_before_segment_collapse_and_supports_uncollapsed_paging() {
    use std::sync::Arc;

    let root = temp_root("speech-admission-collapse");
    let seg_a = root.join("chronicle/20251001/talk/193000_720");
    let seg_b = root.join("chronicle/20251002/talk/090000_360");
    fs::create_dir_all(seg_a.join("talents")).unwrap();
    fs::create_dir_all(&seg_b).unwrap();

    // Segment A: other speaker has a shorter, higher-BM25 "lantern" line AND a talent summary also
    // mentions "lantern", while owner has two longer "lantern" utterances.
    fs::write(
        seg_a.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"19:30:05\",\"speaker\":\"other\",\"text\":\"lantern\"}\n",
            "{\"start\":\"19:30:20\",\"speaker\":\"owner\",\"text\":\"we spoke about carrying the brass lantern down the river lane before dusk\"}\n",
            "{\"start\":\"19:30:40\",\"speaker\":\"owner\",\"text\":\"and I will return the brass lantern to the gatehouse tomorrow morning\"}\n",
        ),
    )
    .unwrap();
    fs::write(seg_a.join("talents/activity.md"), "lantern\n").unwrap();
    fs::write(
        seg_b.join("audio.jsonl"),
        concat!(
            "{\"raw\":\"audio.flac\"}\n",
            "{\"start\":\"09:00:10\",\"speaker\":\"owner\",\"text\":\"the lantern oil is ready in the cellar\"}\n",
        ),
    )
    .unwrap();
    scan_journal(&root, true).unwrap();

    let boundary = connection_boundary(&["transcripts", "facets"], ConnectionScope::WholeJournal);

    // Without speech admission, S4 collapses seg_a onto its highest-BM25 row (activity.md when
    // facets is granted, or other's idx 0 when transcripts-only).
    let unfiltered = crate::search_connection(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "lantern".to_string(),
            limit: 10,
            relax: false,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    let seg_a_unfiltered = unfiltered
        .results
        .iter()
        .find(|hit| hit.metadata.path.starts_with("20251001/talk/193000_720/"))
        .expect("seg_a present");
    assert_eq!(
        seg_a_unfiltered.metadata.path,
        "20251001/talk/193000_720/talents/activity.md"
    );

    let transcripts_only = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);
    let unfiltered_tx = crate::search_connection(
        &root,
        &transcripts_only,
        &ConnectionSearchRequest {
            query: "lantern".to_string(),
            limit: 10,
            relax: false,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
    )
    .unwrap();
    let seg_a_unfiltered_tx = unfiltered_tx
        .results
        .iter()
        .find(|hit| hit.metadata.path == "20251001/talk/193000_720/audio.jsonl")
        .expect("seg_a audio present");
    assert_eq!(seg_a_unfiltered_tx.metadata.idx, 0);

    let only_owner: crate::SpeechLineAdmission =
        Arc::new(|_path, _idx, content| content.contains("owner:"));
    let deny_pn: crate::PossibleNameAdmission = Arc::new(|_, _, _| false);
    let deny_body: crate::BodyEntryAdmission = Arc::new(|_, _, _| false);

    // With speech admission + S4 segment collapse: seg_a MUST survive with an owner line (never
    // evicted by other's higher-BM25 idx 0 or by talents/activity.md), returning 2 segments total.
    let collapsed = crate::search_connection_with_admissions(
        &root,
        &boundary,
        &ConnectionSearchRequest {
            query: "lantern".to_string(),
            limit: 10,
            relax: false,
            collapse_segments: true,
            ..ConnectionSearchRequest::default()
        },
        reference_date(),
        Arc::clone(&deny_pn),
        Arc::clone(&deny_body),
        Some(Arc::clone(&only_owner)),
    )
    .unwrap();
    assert_eq!(collapsed.results.len(), 2);
    assert!(collapsed.results.iter().all(|h| h.text.contains("owner:")));
    assert!(collapsed.results.iter().any(|h| h.metadata.path
        == "20251001/talk/193000_720/audio.jsonl"
        && (h.metadata.idx == 1 || h.metadata.idx == 2)));

    // With collapse_segments = false, all 3 owner utterances return cleanly across pages (limit=2).
    let mut start_after = None;
    let mut seen = Vec::new();
    loop {
        let page = crate::search_connection_with_admissions(
            &root,
            &boundary,
            &ConnectionSearchRequest {
                query: "lantern".to_string(),
                limit: 2,
                start_after: start_after.clone(),
                relax: false,
                collapse_segments: false,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
            Arc::clone(&deny_pn),
            Arc::clone(&deny_body),
            Some(Arc::clone(&only_owner)),
        )
        .unwrap();
        if page.results.is_empty() {
            break;
        }
        for hit in &page.results {
            seen.push((hit.metadata.path.clone(), hit.metadata.idx));
        }
        if page.results.len() < 2 {
            break;
        }
        let last = page.results.last().unwrap();
        start_after = Some(crate::ConnectionStartAfter {
            day: last.metadata.day.clone(),
            path: last.metadata.path.clone(),
            idx: last.metadata.idx,
            score_bits: Some(last.score.to_bits()),
        });
    }
    assert_eq!(seen.len(), 3, "seen={seen:?}");
    let unique: std::collections::BTreeSet<_> = seen.iter().cloned().collect();
    assert_eq!(unique.len(), 3);
    assert!(unique.contains(&("20251001/talk/193000_720/audio.jsonl".to_string(), 1)));
    assert!(unique.contains(&("20251001/talk/193000_720/audio.jsonl".to_string(), 2)));
    assert!(unique.contains(&("20251002/talk/090000_360/audio.jsonl".to_string(), 0)));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn withheld_body_fast_matches_row_fallback_across_common_words_scopes_dates_and_relaxation() {
    use std::sync::Arc;

    let (root, connection) = seeded_root("withheld-body-fast");
    let day_a = "20251001";
    let day_b = "20251002";
    let day_c = "20251003";
    let day_d = "20251004";
    let day_empty = "20251005";

    // Seed > 256 ordinary transcript rows matching "commonword" so
    // `withheld_body_fast` takes the large-match inversion path (Step 2)
    // instead of the <= 256 small-match shortcut (Step 1).
    for idx in 0..270_i64 {
        let path = format!("{day_a}/audio/{idx:06}_60/talents/transcript.md");
        let text = if idx == 0 {
            "commonword ordinaryonly"
        } else {
            "commonword general transcript note"
        };
        insert(
            &connection,
            text,
            &path,
            day_a,
            "",
            "transcribe",
            "audio",
            0,
        );
        seed_classification(&connection, &path, "transcripts", "journal_wide", &[]);
    }

    // Ordinary activity file whose JSON contains `"story":{"body":...}` — must
    // NOT be treated as a body-record source or trigger false withheld_body.
    let ordinary_act_path = format!("facets/work/activities/{day_a}.jsonl");
    let ordinary_act_disk = root.join(&ordinary_act_path);
    fs::create_dir_all(ordinary_act_disk.parent().unwrap()).unwrap();
    fs::write(
        &ordinary_act_disk,
        concat!(
            "{\"id\":\"a1\",\"source\":\"observed\",\"activity\":\"meeting\",",
            "\"story\":{\"body\":\"commonword story body text\"}}\n"
        ),
    )
    .unwrap();
    insert(
        &connection,
        "commonword story body text",
        &ordinary_act_path,
        day_a,
        "work",
        "activity",
        "",
        0,
    );
    seed_classification(
        &connection,
        &ordinary_act_path,
        "facets",
        "facet_owned",
        &["facet-work"],
    );

    // Non-body import summary (`granola`) — must NOT count as body material.
    let granola_dir = root.join("imports/imp-granola");
    fs::create_dir_all(&granola_dir).unwrap();
    fs::write(
        granola_dir.join("manifest.json"),
        r#"{"source_type":"granola"}"#,
    )
    .unwrap();
    fs::write(
        granola_dir.join("summary.md"),
        "commonword granola summary\n",
    )
    .unwrap();
    let granola_summary = "imports/imp-granola/summary.md";
    insert(
        &connection,
        "commonword granola summary",
        granola_summary,
        day_a,
        "",
        "import",
        "",
        0,
    );
    seed_classification(
        &connection,
        granola_summary,
        "transcripts",
        "journal_wide",
        &[],
    );

    finish_classification(&connection);
    drop(connection);

    let set_keys_ready = |ready: i64| {
        Connection::open(db_path(&root))
            .expect("open writer")
            .execute("UPDATE chunk_source_keys SET ready = ?1", [ready])
            .expect("set keys readiness");
    };
    let check_both = |boundary: &ConnectionBoundary,
                      req: &ConnectionSearchRequest,
                      admit: crate::BodyEntryAdmission|
     -> bool {
        set_keys_ready(1);
        let fast = crate::connection_search_withheld_body(
            &root,
            boundary,
            req,
            reference_date(),
            Arc::clone(&admit),
            None,
            None,
        )
        .expect("fast withheld body");
        set_keys_ready(0);
        let fallback = crate::connection_search_withheld_body(
            &root,
            boundary,
            req,
            reference_date(),
            admit,
            None,
            None,
        )
        .expect("fallback withheld body");
        set_keys_ready(1);
        assert_eq!(
            fast,
            fallback,
            "fast path disagreed with fallback for query={:?} day={:?} scope={:?}",
            req.query,
            req.day,
            boundary.scope()
        );
        fast
    };

    let whole_with_body = connection_boundary(
        &["Transcripts", "Facets", "Entities", "Body"],
        ConnectionScope::WholeJournal,
    );
    let admit_all: crate::BodyEntryAdmission = Arc::new(|_, _, _| true);
    let deny_all: crate::BodyEntryAdmission = Arc::new(|_, _, _| false);

    // 1. Zero body data (despite `"story":{"body":...}` in activity JSON and granola summary).
    let common_req = ConnectionSearchRequest {
        query: "commonword".to_owned(),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(!check_both(
        &whole_with_body,
        &common_req,
        Arc::clone(&admit_all)
    ));

    // 2. Add > 64 direct body chunks (to exercise the streaming HashSet intersection
    //    path in `any_rowid_matches_plan`) on day_a, assigned to `facet-health`.
    let conn = Connection::open(db_path(&root)).expect("open writer");
    let body_doc_path = format!("{day_a}/body.md");
    for idx in 0..70_i64 {
        let text = if idx == 69 {
            "commonword sleep recovery applehealthneedle"
        } else {
            "resting heart rate sixty bpm"
        };
        insert(&conn, text, &body_doc_path, day_a, "", "body", "", idx);
    }
    seed_classification(
        &conn,
        &body_doc_path,
        "transcripts",
        "segment_assigned",
        &["facet-health"],
    );

    // Also add a body import summary (`oura`) on day_b.
    let oura_dir = root.join("imports/imp-oura");
    fs::create_dir_all(&oura_dir).unwrap();
    fs::write(oura_dir.join("manifest.json"), r#"{"source_type":"oura"}"#).unwrap();
    fs::write(oura_dir.join("summary.md"), "commonword ourasummarytoken\n").unwrap();
    let oura_summary = "imports/imp-oura/summary.md";
    insert(
        &conn,
        "commonword ourasummarytoken",
        oura_summary,
        day_b,
        "",
        "import",
        "",
        0,
    );
    seed_classification(&conn, oura_summary, "transcripts", "journal_wide", &[]);

    // Activity file with a real `"source" : "body"` entry (spaced JSON) on day_c.
    let body_act_path = format!("facets/health/activities/{day_c}.jsonl");
    let body_act_disk = root.join(&body_act_path);
    fs::create_dir_all(body_act_disk.parent().unwrap()).unwrap();
    fs::write(
        &body_act_disk,
        "{\"id\":\"b1\",\"source\" : \"body\",\"title\":\"Morning Run\"}\n",
    )
    .unwrap();
    insert(
        &conn,
        "Morning Run\n- Kind: Workout\ncommonword bodyrecordtoken",
        &body_act_path,
        day_c,
        "health",
        "activity",
        "",
        0,
    );
    seed_classification(
        &conn,
        &body_act_path,
        "facets",
        "facet_owned",
        &["facet-health"],
    );

    // Activity file with an unconverted `import.strava` line on day_d.
    let strava_act_path = format!("facets/fitness/activities/{day_d}.jsonl");
    let strava_act_disk = root.join(&strava_act_path);
    fs::create_dir_all(strava_act_disk.parent().unwrap()).unwrap();
    let strava_record = serde_json::json!({
        "id": "strava_1",
        "stream": "import.strava",
        "activity": "exercise",
        "title": "Trail Ride commonword stravalinetoken"
    });
    fs::write(&strava_act_disk, format!("{strava_record}\n")).unwrap();
    let strava_entry = solstone_core_format::content::ordinary_entries(
        &strava_act_path,
        &[strava_record.as_object().unwrap().clone()],
    )
    .into_iter()
    .next()
    .expect("strava entry");
    assert!(
        strava_entry.contains("stravalinetoken"),
        "rendered strava entry missing token: {strava_entry}"
    );
    insert(
        &conn,
        &strava_entry,
        &strava_act_path,
        day_d,
        "fitness",
        "activity",
        "",
        0,
    );
    seed_classification(
        &conn,
        &strava_act_path,
        "facets",
        "facet_owned",
        &["facet-fitness"],
    );
    drop(conn);

    // 3. Common word (> 256 FTS matches, > 64 body rowids): hits `body.md` on day_a.
    assert!(check_both(
        &whole_with_body,
        &common_req,
        Arc::clone(&admit_all)
    ));

    // Common word present in all 270 transcripts (`general`) but absent from all 70+ body rows.
    let miss_common_req = ConnectionSearchRequest {
        query: "general".to_owned(),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(!check_both(
        &whole_with_body,
        &miss_common_req,
        Arc::clone(&admit_all),
    ));

    // 4. Date bounds + Step 2 (> 256 FTS matches) across every body source type:
    //    day_a (`body.md`), day_b (`oura` summary), day_c (`"source" : "body"`),
    //    day_d (`import.strava`), and day_empty (no body match).
    let common_on = |day: &str| ConnectionSearchRequest {
        query: "commonword".to_owned(),
        day: Some(day.to_owned()),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(check_both(
        &whole_with_body,
        &common_on(day_a),
        Arc::clone(&admit_all),
    ));
    assert!(check_both(
        &whole_with_body,
        &common_on(day_b),
        Arc::clone(&admit_all),
    ));
    assert!(check_both(
        &whole_with_body,
        &common_on(day_c),
        Arc::clone(&admit_all),
    ));
    assert!(!check_both(
        &whole_with_body,
        &common_on(day_c),
        Arc::clone(&deny_all),
    ));
    assert!(check_both(
        &whole_with_body,
        &common_on(day_d),
        Arc::clone(&deny_all),
    ));
    assert!(!check_both(
        &whole_with_body,
        &common_on(day_empty),
        Arc::clone(&admit_all),
    ));

    // 5. ChosenFacets scope: `facet-health` sees `body.md`; `facet-work` does not.
    let health_scope = connection_boundary(
        &["Transcripts", "Facets", "Body"],
        ConnectionScope::ChosenFacets {
            ids: BTreeSet::from(["facet-health".to_owned()]),
        },
    );
    let work_scope = connection_boundary(
        &["Transcripts", "Facets", "Body"],
        ConnectionScope::ChosenFacets {
            ids: BTreeSet::from(["facet-work".to_owned()]),
        },
    );
    assert!(check_both(
        &health_scope,
        &common_req,
        Arc::clone(&admit_all)
    ));
    assert!(!check_both(
        &work_scope,
        &common_req,
        Arc::clone(&admit_all)
    ));

    // 6. Body import summary (`oura`).
    let oura_req = ConnectionSearchRequest {
        query: "ourasummarytoken".to_owned(),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(check_both(
        &whole_with_body,
        &oura_req,
        Arc::clone(&admit_all)
    ));

    // 7. Activity body record (`"source" : "body"`) respects BodyEntryAdmission.
    let body_record_req = ConnectionSearchRequest {
        query: "bodyrecordtoken".to_owned(),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(check_both(
        &whole_with_body,
        &body_record_req,
        Arc::clone(&admit_all),
    ));
    assert!(!check_both(
        &whole_with_body,
        &body_record_req,
        Arc::clone(&deny_all),
    ));

    // 8. Unconverted Strava activity line.
    let strava_req = ConnectionSearchRequest {
        query: "stravalinetoken".to_owned(),
        limit: 1,
        relax: true,
        ..ConnectionSearchRequest::default()
    };
    assert!(check_both(
        &whole_with_body,
        &strava_req,
        Arc::clone(&deny_all)
    ));

    // 9. Relaxation: strict misses all rows -> relaxes to `commonword` and hits body;
    //    strict hits an ordinary transcript (`commonword ordinaryonly`) -> does NOT relax to body.
    assert!(check_both(
        &whole_with_body,
        &ConnectionSearchRequest {
            query: "commonword nonexistenttoken".to_owned(),
            limit: 1,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        Arc::clone(&admit_all),
    ));
    assert!(!check_both(
        &whole_with_body,
        &ConnectionSearchRequest {
            query: "commonword ordinaryonly".to_owned(),
            limit: 1,
            relax: true,
            ..ConnectionSearchRequest::default()
        },
        Arc::clone(&admit_all),
    ));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn note_readers_agree_in_every_scope_and_lookup_state() {
    const FACET_A: &str = "10000000-0000-4000-8000-000000000001";
    const FACET_B: &str = "10000000-0000-4000-8000-000000000002";
    const PATH_A: &str = "facets/alpha/entities/alice/observations.jsonl";
    const PATH_B: &str = "facets/beta/entities/alice/observations.jsonl";
    const MAX_BYTES: u64 = 4_096;
    let root = temp_root("notes-by-path");
    for (name, id) in [("alpha", FACET_A), ("beta", FACET_B)] {
        write_rel(
            &root,
            &format!("facets/{name}/facet.json"),
            &format!(r#"{{"id":"{id}","name":"{name}"}}"#),
        );
    }
    let write_notes = |path: &str, notes: &[(&str, Option<&str>)]| {
        let lines = notes
            .iter()
            .map(|(content, day)| match day {
                Some(day) => serde_json::json!({"content": content, "source_day": day}),
                None => serde_json::json!({"content": content}),
            })
            .map(|note| note.to_string() + "\n")
            .collect::<String>();
        write_rel(&root, path, &lines);
    };
    let oversized = "x".repeat(5_000);
    write_notes(
        PATH_A,
        &[
            (&oversized, Some("20250712")),
            ("later note", Some("20250710")),
            ("early note", Some("20250701")),
            ("undated fact", None),
            // The newest note the cutoff admits, on the cutoff day itself.
            (&oversized, Some("2025-07-06")),
            ("next note", Some("2025-07-04")),
            ("shared note", None),
            (" shared note", None),
        ],
    );
    write_notes(
        PATH_B,
        &[
            ("beta early", Some("20250703")),
            ("beta later", Some("20250720")),
        ],
    );
    scan_journal(&root, true).expect("scan");
    let writable = Connection::open(db_path(&root)).unwrap();
    // Text the indexer itself would have trimmed.
    for (idx, text) in [(8, " \n"), (9, " - shared note\n")] {
        insert(&writable, text, PATH_A, "", "", "entities", "", idx);
    }

    let whole = connection_boundary(&["Entities"], ConnectionScope::WholeJournal);
    let only_alpha = connection_boundary(
        &["Entities"],
        ConnectionScope::ChosenFacets {
            ids: [FACET_A.to_owned()].into_iter().collect(),
        },
    );
    let summary = |counts: [usize; 3], latest: &str, notes: &[&str]| {
        let [note_count, dated_note_count, oversized_count] = counts;
        crate::IndexedObservationSummary {
            note_count,
            dated_note_count,
            latest_day: Some(latest.to_owned()),
            cleaned_notes: notes.iter().map(|note| (*note).to_owned()).collect(),
            oversized_count,
        }
    };
    let undated = ["undated fact", "shared note"];
    let early = [
        "early note (observed: 20250701)",
        "next note (observed: 2025-07-04)",
    ];
    let later = ["later note (observed: 20250710)"];
    let alpha_cut = summary([8, 3, 1], "20250706", &[&undated[..], &early].concat());
    let alpha_all = summary(
        [10, 5, 2],
        "20250712",
        &[&undated[..], &early, &later].concat(),
    );
    let beta_cut = summary([1, 1, 0], "20250703", &["beta early (observed: 20250703)"]);
    let beta_all = summary(
        [2, 2, 0],
        "20250720",
        &[
            "beta early (observed: 20250703)",
            "beta later (observed: 20250720)",
        ],
    );

    for ready in [true, false] {
        writable
            .execute("UPDATE chunk_source_readiness SET ready = ?1", [ready])
            .unwrap();
        assert_eq!(
            solstone_core_indexer_store::chunk_sources::path_lookup_ready(&writable),
            ready
        );
        for (day_to, alpha, beta) in [
            (Some("20250706"), &alpha_cut, &beta_cut),
            (None, &alpha_all, &beta_all),
        ] {
            for (boundary, expected) in [
                (&whole, vec![(PATH_A, alpha), (PATH_B, beta)]),
                (&only_alpha, vec![(PATH_A, alpha)]),
            ] {
                let case = format!("ready {ready}, day_to {day_to:?}, {} paths", expected.len());
                let summaries = crate::indexed_observation_summaries_by_path(
                    &root, boundary, day_to, MAX_BYTES,
                )
                .unwrap();
                assert_eq!(
                    summaries
                        .iter()
                        .map(|(path, summary)| (path.as_str(), summary))
                        .collect::<Vec<_>>(),
                    expected,
                    "{case}"
                );
                let stats =
                    crate::indexed_observation_stats_by_path(&root, boundary, day_to).unwrap();
                assert_eq!(
                    stats.into_iter().collect::<Vec<_>>(),
                    expected
                        .into_iter()
                        .map(|(path, summary)| (
                            path.to_owned(),
                            crate::IndexedObservationStats {
                                note_count: summary.note_count,
                                dated_note_count: summary.dated_note_count,
                                latest_day: summary.latest_day.clone(),
                            }
                        ))
                        .collect::<Vec<_>>(),
                    "{case}"
                );
            }
        }
        // One file's ordered scan applies the same scope and cutoff.
        let scan = |boundary: &ConnectionBoundary, path: &str, day_to: &str| {
            crate::scan_indexed_observation_entries(&root, boundary, path, Some(day_to), MAX_BYTES)
                .unwrap()
        };
        let alpha = scan(&only_alpha, PATH_A, "20250706");
        assert!(alpha.oversized_skipped);
        assert_eq!(alpha.latest_day.as_deref(), Some("20250706"));
        assert_eq!(
            alpha
                .rows
                .iter()
                .map(|row| (row.idx, row.observed_day.as_deref()))
                .collect::<Vec<_>>(),
            [
                (2, Some("20250701")),
                (3, None),
                (5, Some("20250704")),
                (6, None),
                (7, None),
                (8, None),
                (9, None),
            ]
        );
        assert_eq!(alpha.rows[0].content, "- early note (observed: 20250701)");
        // A note the cutoff leaves out isn't reported as skipped for its size.
        assert!(!scan(&only_alpha, PATH_A, "20250705").oversized_skipped);
        assert_eq!(scan(&whole, PATH_B, "20250706").rows.len(), 1);
        assert_eq!(
            scan(&only_alpha, PATH_B, "20250706"),
            crate::IndexedObservationScan::default()
        );
    }

    drop(writable);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_note_that_says_only_when_it_was_written_has_the_day_it_is_filed_under() {
    let path = "facets/work/entities/ada/observations.jsonl";
    let root = indexed(
        "written-notes",
        &[
            ("facets/work/facet.json", r#"{"title":"Work"}"#),
            (
                "entities/ada/entity.json",
                r#"{"id":"ada","name":"Ada Reyes","type":"Person"}"#,
            ),
            (
                "facets/work/entities/ada/entity.json",
                r#"{"entity_id":"ada"}"#,
            ),
            (
                path,
                "{\"content\":\"says so\",\"source_day\":\"20260103\"}\n\
                 {\"content\":\"was written\",\"observed_at\":1767700800000}\n\
                 {\"content\":\"no day\"}\n",
            ),
        ],
    );
    let whole = connection_boundary(&["Entities"], ConnectionScope::WholeJournal);
    let read = |day_to| {
        let scan =
            crate::scan_indexed_observation_entries(&root, &whole, path, day_to, 4_096).unwrap();
        let days: Vec<_> = scan.rows.into_iter().map(|row| row.observed_day).collect();
        let stats = crate::indexed_observation_stats_by_path(&root, &whole, day_to).unwrap();
        let stats = stats[path].clone();
        assert_eq!(scan.latest_day, stats.latest_day);
        (days, stats.note_count, stats.dated_note_count)
    };
    let [said, written] = ["20260103", "20260106"].map(|day| Some(day.to_owned()));
    assert_eq!(read(None), (vec![said.clone(), written, None], 3, 2));
    assert_eq!(read(Some("20260105")), (vec![said, None], 2, 1));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn note_totals_are_empty_without_an_index_and_an_error_over_a_damaged_one() {
    let whole = connection_boundary(&["Entities"], ConnectionScope::WholeJournal);
    let read = |root: &Path| {
        (
            crate::indexed_observation_stats_by_path(root, &whole, None),
            crate::indexed_observation_summaries_by_path(root, &whole, None, 4_096),
        )
    };

    let absent = temp_root("notes-absent");
    let (stats, summaries) = read(&absent);
    assert!(stats.unwrap().is_empty());
    assert!(summaries.unwrap().is_empty());
    assert!(!absent.exists());

    let (root, connection) = seeded_root("notes-empty");
    drop(connection);
    let (stats, summaries) = read(&root);
    assert!(stats.unwrap().is_empty());
    assert!(summaries.unwrap().is_empty());

    fs::write(db_path(&root), [0x5a; 8_192]).unwrap();
    let (stats, summaries) = read(&root);
    assert!(stats.is_err());
    assert!(summaries.is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn excluded_days_leave_out_only_those_days_and_the_rank_test_matches_paging() {
    let root = temp_root("excluded-days");
    for (day, seg, text) in [
        ("20251001", "090000_300", "the lantern lantern by the door"),
        ("20251001", "110000_300", "a lantern on the stair"),
        ("20251002", "090000_300", "lantern oil for the hall"),
        ("20251003", "090000_300", "we lit the lantern late"),
    ] {
        let seg_dir = root.join(format!("chronicle/{day}/talk/{seg}"));
        fs::create_dir_all(&seg_dir).unwrap();
        fs::write(
            seg_dir.join("audio.jsonl"),
            format!(
                "{{\"raw\":\"audio.flac\"}}\n{{\"start\":\"09:00:10\",\"speaker\":\"owner\",\"text\":\"{text}\"}}\n"
            ),
        )
        .unwrap();
    }
    scan_journal(&root, true).unwrap();
    let boundary = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal);
    let search = |exclude_days: Vec<String>, limit: usize, start_after| {
        crate::search_connection(
            &root,
            &boundary,
            &ConnectionSearchRequest {
                query: "lantern".to_string(),
                limit,
                start_after,
                relax: false,
                exclude_days,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
        )
        .unwrap()
        .results
    };
    let days = |hits: &[crate::ConnectionSearchHit]| {
        hits.iter()
            .map(|hit| hit.metadata.day.clone())
            .collect::<Vec<_>>()
    };

    let all = search(Vec::new(), 10, None);
    assert_eq!(all.len(), 4);
    // A blank or malformed entry never excludes anything, undated rows included.
    let unchanged = search(vec![String::new(), "2025-10-01".to_owned()], 10, None);
    assert_eq!(days(&unchanged), days(&all));
    let without_first = search(vec!["20251001".to_owned()], 10, None);
    let mut kept = days(&without_first);
    kept.sort();
    assert_eq!(kept, vec!["20251002", "20251003"]);

    // Every hit on the next page ranks after the cursor; every earlier hit does not.
    let page_one = search(Vec::new(), 2, None);
    let last = page_one.last().unwrap();
    let anchor = crate::ConnectionStartAfter {
        day: last.metadata.day.clone(),
        path: last.metadata.path.clone(),
        idx: last.metadata.idx,
        score_bits: Some(last.score.to_bits()),
    };
    let page_two = search(Vec::new(), 10, Some(anchor.clone()));
    assert_eq!(page_one.len() + page_two.len(), all.len());
    let ranks_after = |hit: &crate::ConnectionSearchHit| {
        crate::connection_hit_ranks_after(
            &anchor,
            hit.score,
            &hit.metadata.day,
            &hit.metadata.path,
            hit.metadata.idx,
        )
    };
    assert!(page_one.iter().all(|hit| !ranks_after(hit)));
    assert!(page_two.iter().all(ranks_after));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn allows_topic_and_classification_reject_unprovenanced_topics_under_any_kind_filter() {
    use solstone_core_format::content::topics::{
        POSSIBLE_INPUTS, PROVENANCE_FILE, TopicDocument, provenance,
    };
    use solstone_core_indexer_store::db::ChunkClassification;

    let root = temp_root("allows-topic-kind-filter");
    let legacy_rel = "20250601/import.image/100000_0/talents/topics.md";
    let corrupt_rel = "20250602/obsidian/110000_0/talents/topics.md";
    let unknown_field_rel = "20250603/desk/120000_0/talents/topics.md";
    let mismatch_rel = "20250604/talk/130000_300/talents/topics.md";
    let mixed_rel = "20250605/talk/140000_300/talents/topics.md";

    for (rel, text) in [
        (legacy_rel, "## Topics\n\n- legacy photo\n"),
        (corrupt_rel, "## Topics\n\n- corrupt note\n"),
        (unknown_field_rel, "## Topics\n\n- unknown field screen\n"),
        (mismatch_rel, "## Topics\n\n- mismatched talk\n"),
        (mixed_rel, "## Topics\n\n- mixed talk screen\n"),
    ] {
        write_rel(&root, &format!("chronicle/{rel}"), text);
    }
    write_rel(
        &root,
        &format!("chronicle/20250602/obsidian/110000_0/talents/{PROVENANCE_FILE}"),
        "{not valid json",
    );
    let mut extra_field = provenance(
        "## Topics\n\n- unknown field screen\n",
        Some(&BTreeSet::from([AdmittedCategory::ScreenText])),
    );
    extra_field["future_gate"] = serde_json::json!(true);
    write_rel(
        &root,
        &format!("chronicle/20250603/desk/120000_0/talents/{PROVENANCE_FILE}"),
        &extra_field.to_string(),
    );
    write_rel(
        &root,
        &format!("chronicle/20250604/talk/130000_300/talents/{PROVENANCE_FILE}"),
        &provenance(
            "## Topics\n\n- stale text\n",
            Some(&BTreeSet::from([AdmittedCategory::Transcripts])),
        )
        .to_string(),
    );
    write_rel(
        &root,
        &format!("chronicle/20250605/talk/140000_300/talents/{PROVENANCE_FILE}"),
        &provenance(
            "## Topics\n\n- mixed talk screen\n",
            Some(&BTreeSet::from([
                AdmittedCategory::Transcripts,
                AdmittedCategory::ScreenText,
            ])),
        )
        .to_string(),
    );

    let all_eight_tokens: Vec<&str> = POSSIBLE_INPUTS.iter().map(|k| k.as_str()).collect();
    let all_eight_set: BTreeSet<AdmittedCategory> = POSSIBLE_INPUTS.iter().copied().collect();
    let unfiltered = connection_boundary(&all_eight_tokens, ConnectionScope::WholeJournal);
    let filtered_tx = unfiltered
        .clone()
        .filtered_to(Some(AdmittedCategory::Transcripts));
    let filtered_all_eight = unfiltered
        .clone()
        .with_kind_filter(Some(all_eight_set.clone()));
    let filtered_screen = unfiltered
        .clone()
        .filtered_to(Some(AdmittedCategory::ScreenText));
    let filtered_notes = unfiltered
        .clone()
        .filtered_to(Some(AdmittedCategory::Notes));

    let make_cls = |rel: &str| ChunkClassification {
        path: rel.to_owned(),
        eligible: true,
        unclassified: false,
        category: Some("transcripts"),
        basis: Some("segment_assigned"),
        facet_ids: Vec::new(),
    };

    for rel in [legacy_rel, corrupt_rel, unknown_field_rel, mismatch_rel] {
        let doc = TopicDocument::read(&root, rel).unwrap();
        assert!(doc.kinds.is_none(), "{rel} should read as unprovenanced");
        let cls = make_cls(rel);

        assert!(unfiltered.allows_topic(&doc), "unfiltered {rel}");
        assert!(
            unfiltered.allows_classification(&root, &cls),
            "unfiltered cls {rel}"
        );
        assert!(!filtered_tx.allows_topic(&doc), "filtered_tx {rel}");
        assert!(
            !filtered_tx.allows_classification(&root, &cls),
            "filtered_tx cls {rel}"
        );
        // selection == grant (all 8 POSSIBLE_INPUTS granted AND selected in kind_filter)
        assert!(
            !filtered_all_eight.allows_topic(&doc),
            "selection == grant filter must still reject unprovenanced {rel}"
        );
        assert!(
            !filtered_all_eight.allows_classification(&root, &cls),
            "selection == grant cls must still reject unprovenanced {rel}"
        );
    }

    let mixed_doc = TopicDocument::read(&root, mixed_rel).unwrap();
    let mixed_cls = make_cls(mixed_rel);
    assert!(unfiltered.allows_topic(&mixed_doc));
    assert!(filtered_tx.allows_topic(&mixed_doc));
    assert!(filtered_screen.allows_topic(&mixed_doc));
    assert!(filtered_all_eight.allows_topic(&mixed_doc));
    assert!(!filtered_notes.allows_topic(&mixed_doc));
    assert!(!filtered_notes.allows_classification(&root, &mixed_cls));

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn kind_filtered_pagination_excludes_unprovenanced_topics_and_falls_through_on_both_sql_plans() {
    use solstone_core_format::content::topics::{POSSIBLE_INPUTS, PROVENANCE_FILE, provenance};

    let root = temp_root("kind-filtered-topic-pagination");

    // Four spoken segments whose unprovenanced topics.md (missing, corrupt JSON,
    // unknown-field JSON, digest-mismatched) all score higher in BM25 than audio.jsonl.
    let spoken = [
        ("20250401", "090000_300", "missing"),
        ("20250402", "090000_300", "corrupt"),
        ("20250403", "090000_300", "unknown_field"),
        ("20250404", "090000_300", "mismatch"),
    ];
    for (day, seg, mode) in spoken {
        write_rel(
            &root,
            &format!("chronicle/{day}/talk/{seg}/audio.jsonl"),
            &format!(
                "{{\"raw\":\"audio.flac\"}}\n{{\"start\":\"09:00:10\",\"speaker\":\"owner\",\"text\":\"we baked a loaf on {day}\"}}\n"
            ),
        );
        let topic_text =
            "## Topics\n\n- loaf bakery loaf sourdough loaf\n\n## Quotes\n\n- loaf loaf\n";
        write_rel(
            &root,
            &format!("chronicle/{day}/talk/{seg}/talents/topics.md"),
            topic_text,
        );
        match mode {
            "missing" => {}
            "corrupt" => write_rel(
                &root,
                &format!("chronicle/{day}/talk/{seg}/talents/{PROVENANCE_FILE}"),
                "{broken",
            ),
            "unknown_field" => {
                let mut record = provenance(
                    topic_text,
                    Some(&BTreeSet::from([AdmittedCategory::Transcripts])),
                );
                record["extra"] = serde_json::json!(1);
                write_rel(
                    &root,
                    &format!("chronicle/{day}/talk/{seg}/talents/{PROVENANCE_FILE}"),
                    &record.to_string(),
                );
            }
            "mismatch" => write_rel(
                &root,
                &format!("chronicle/{day}/talk/{seg}/talents/{PROVENANCE_FILE}"),
                &provenance(
                    "## Topics\n\n- other bytes\n",
                    Some(&BTreeSet::from([AdmittedCategory::Transcripts])),
                )
                .to_string(),
            ),
            _ => unreachable!(),
        }
    }

    // Non-transcript segments with unprovenanced topics.md that must never enter kind=["transcripts"]
    // or an explicit all-8 kind filter.
    for (day, stream, seg) in [
        ("20250405", "import.image", "120000_0"),
        ("20250406", "obsidian", "130000_0"),
        ("20250407", "desk", "140000_300"),
    ] {
        write_rel(
            &root,
            &format!("chronicle/{day}/{stream}/{seg}/talents/topics.md"),
            "## Topics\n\n- loaf loaf loaf\n",
        );
    }

    scan_journal(&root, true).expect("scan");

    let all_eight_tokens: Vec<&str> = POSSIBLE_INPUTS.iter().map(|k| k.as_str()).collect();
    let all_eight_set: BTreeSet<AdmittedCategory> = POSSIBLE_INPUTS.iter().copied().collect();
    let full_tx = connection_boundary(&all_eight_tokens, ConnectionScope::WholeJournal)
        .filtered_to(Some(AdmittedCategory::Transcripts));
    let full_all_eight = connection_boundary(&all_eight_tokens, ConnectionScope::WholeJournal)
        .with_kind_filter(Some(all_eight_set));
    let no_messages_tx = connection_boundary(&["transcripts"], ConnectionScope::WholeJournal)
        .filtered_to(Some(AdmittedCategory::Transcripts));

    let paginate_all = |boundary: &ConnectionBoundary| -> Vec<(String, i64)> {
        let mut collected = Vec::new();
        let mut cursor: Option<crate::types::ConnectionStartAfter> = None;
        loop {
            let page = crate::search_connection(
                &root,
                boundary,
                &ConnectionSearchRequest {
                    query: "loaf".to_owned(),
                    limit: 1,
                    start_after: cursor.clone(),
                    relax: false,
                    ..ConnectionSearchRequest::default()
                },
                reference_date(),
            )
            .unwrap();
            if page.results.is_empty() {
                break;
            }
            assert_eq!(page.results.len(), 1);
            let hit = &page.results[0];
            cursor = Some(crate::types::ConnectionStartAfter {
                day: hit.metadata.day.clone(),
                path: hit.metadata.path.clone(),
                idx: hit.metadata.idx,
                score_bits: Some(hit.score.to_bits()),
            });
            collected.push((hit.metadata.path.clone(), hit.metadata.idx));
        }
        collected
    };

    let expected_audio = paginate_all(&no_messages_tx);
    assert_eq!(expected_audio.len(), 4, "{expected_audio:?}");
    assert!(
        expected_audio
            .iter()
            .all(|(path, _)| path.ends_with("/audio.jsonl")),
        "{expected_audio:?}"
    );

    for ready in [1_i64, 0_i64] {
        Connection::open(db_path(&root))
            .unwrap()
            .execute("UPDATE chunk_source_readiness SET ready = ?1", [ready])
            .unwrap();
        let got_tx = paginate_all(&full_tx);
        assert_eq!(got_tx, expected_audio, "ready={ready} full_tx mismatch");
        let got_all_eight = paginate_all(&full_all_eight);
        assert_eq!(
            got_all_eight, expected_audio,
            "ready={ready} selection==grant mismatch"
        );
    }

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn indexed_activity_words_stay_searchable_through_speaker_changes() {
    let root = temp_root("speech-chunks-as-stored");
    let rel = "facets/work/activities/20260105.jsonl";
    let activity = root.join(rel);
    fs::create_dir_all(activity.parent().unwrap()).unwrap();
    let segment = root.join("chronicle/20260105/desk/090000_300");
    fs::create_dir_all(segment.join("talents")).unwrap();
    fs::write(
        segment.join("audio.jsonl"),
        r#"{"start":"00:00:01","text":"I will send the report."}"#,
    )
    .unwrap();
    let label = segment.join("talents/speaker_labels.json");
    let matched = serde_json::json!({"sentence_id":1,"speaker":"quinn","method":"acoustic","confidence":"high","attribution_policy":2});
    let labels = |body: serde_json::Value| fs::write(&label, body.to_string()).unwrap();
    let rows = [
        serde_json::json!({"id":"call","activity":"meeting","title":"Quinn promised the report","stream":"desk","segments":["090000_300"],"participation":[{"entity_id":"quinn","name":"Quinn","source":"speaker_label","role":"attendee"}]}),
        serde_json::json!({"id":"note","activity":"work","title":"Quinn in my written notes"}),
    ];
    fs::write(
        &activity,
        rows.iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n"),
    )
    .unwrap();
    let find = || {
        owner_search(
            &root,
            OwnerBoundary,
            &SearchRequest {
                query: "Quinn".into(),
                limit: 10,
                ..Default::default()
            },
            reference_date(),
        )
        .unwrap()
        .results
        .len()
    };
    // Written before attribution named anyone in the recording.
    scan_journal(&root, true).unwrap();
    assert_eq!(find(), 2);
    type Change<'a> = (&'a str, Box<dyn Fn() + 'a>);
    let changes: [Change; 5] = [
        (
            "Quinn matched on line 1",
            Box::new(|| {
                labels(serde_json::json!({"attribution_policy":2,"labels":[matched.clone()]}))
            }),
        ),
        (
            "a suggestion",
            Box::new(|| {
                labels(
                    serde_json::json!({"attribution_policy":2,"labels":[matched.clone(),{"sentence_id":2,"speaker":null,"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":2}]}),
                )
            }),
        ),
        (
            "a metadata rewrite",
            Box::new(|| {
                labels(
                    serde_json::json!({"labels":[matched.clone()],"attribution_policy":2,"generated_at":"2026-01-05T00:00:00Z"}),
                )
            }),
        ),
        (
            "an owner answer",
            Box::new(|| {
                fs::write(
                    segment.join("talents/owner_line_labels.json"),
                    serde_json::json!({"version":1,"entries":[{"source":"audio","sentence_id":1,"start":"00:00:01","text_sha256":"0","speaker":"quinn","set_at":"2026-01-05T00:00:00Z"}]}).to_string(),
                )
                .unwrap();
            }),
        ),
        (
            "line 1 demoted",
            Box::new(|| {
                labels(
                    serde_json::json!({"attribution_policy":2,"labels":[{"sentence_id":1,"speaker":null,"candidate":"quinn","method":"acoustic","confidence":"medium","attribution_policy":2}]}),
                )
            }),
        ),
    ];
    for (change, apply) in changes {
        apply();
        assert_eq!(find(), 2, "{change}: read");
        // Indexed afresh after the change, the words are the same.
        scan_journal(&root, true).unwrap();
        assert_eq!(find(), 2, "{change}: reindexed");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_view_an_earlier_build_left_in_the_index_is_dropped_on_open() {
    let root = temp_root("stale-index-view");
    let rel = root.join("facets/work/activities/20260105.jsonl");
    fs::create_dir_all(rel.parent().unwrap()).unwrap();
    fs::write(&rel, r#"{"id":"note","activity":"work","title":"A note"}"#).unwrap();
    scan_journal(&root, true).unwrap();
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute_batch("CREATE VIEW left_behind AS SELECT path FROM files")
        .unwrap();
    drop(conn);
    let reopened = open_index(&root).unwrap();
    assert_eq!(
        reopened
            .query_row(
                "SELECT count(*) FROM sqlite_schema WHERE type='view'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        0
    );
    drop(reopened);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn range_reader_refreshes_provenance_without_an_index_write() {
    use solstone_core_format::content::topics::{PROVENANCE_FILE, provenance};
    let root = temp_root("range-reader-provenance");
    let dir = "chronicle/20250402/talk/090000_300/talents";
    let text = "## Topics\n\n- loaf bakery loaf sourdough loaf\n";
    write_rel(&root, &format!("{dir}/topics.md"), text);
    let proof = format!("{dir}/{PROVENANCE_FILE}");
    write_rel(
        &root,
        &proof,
        &provenance(text, Some(&BTreeSet::from([AdmittedCategory::Transcripts]))).to_string(),
    );
    scan_journal(&root, true).unwrap();
    let open = || {
        crate::ConnectionIndexReader::new(
            &root,
            connection_boundary(&["transcripts"], ConnectionScope::WholeJournal)
                .filtered_to(Some(AdmittedCategory::Transcripts)),
            None,
            None,
        )
    };
    let search = |reader: &mut crate::ConnectionIndexReader| {
        reader
            .search_connection(
                &ConnectionSearchRequest {
                    day_from: Some("20250401".into()),
                    day_to: Some("20250403".into()),
                    limit: 10,
                    ..Default::default()
                },
                reference_date(),
                std::sync::Arc::new(|_, _, _| false),
            )
            .unwrap()
            .results
    };
    let mut first = open();
    assert!(!search(&mut first).is_empty());
    fs::remove_file(root.join(proof)).unwrap();
    let mut next = open();
    next.reuse_index(first).unwrap();
    assert_eq!(next.coverage_calls(), 1);
    assert_eq!(next.mapping_calls(), 1);
    assert!(search(&mut next).is_empty());
    assert_eq!(next.mapping_calls(), 1);
    assert_eq!(next.coverage_calls(), 1);
    drop(next);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn connection_index_reader_caches_coverage_and_observes_live_writes() {
    use std::sync::Arc;

    let root = temp_root("conn-reader-reuse");
    let rel = root.join("facets/work/activities/20260105.jsonl");
    fs::create_dir_all(rel.parent().unwrap()).unwrap();
    fs::write(
        &rel,
        r#"{"id":"a1","activity":"meeting","title":"Nebula planning"}"#,
    )
    .unwrap();
    let tx = root.join("chronicle/20260105/desk/090000_300/talents/audio.md");
    fs::create_dir_all(tx.parent().unwrap()).unwrap();
    fs::write(&tx, "Nebula spoken recap\n").unwrap();
    scan_journal(&root, true).unwrap();

    // Mark classification incomplete so we verify `false` is preserved across cached calls.
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute_batch("UPDATE chunk_classification_backfill SET completed = 0")
        .unwrap();
    drop(conn);

    let boundary = ConnectionBoundary::from_category_tokens(
        ["facets", "transcripts"],
        ConnectionScope::WholeJournal,
    )
    .unwrap();
    let allow_possible: crate::PossibleNameAdmission = Arc::new(|_: &str, _: i64, _: &str| false);
    let allow_body = || -> crate::BodyEntryAdmission { Arc::new(|_: &str, _: i64, _: &str| false) };
    let mut reader = crate::ConnectionIndexReader::new(
        &root,
        boundary.clone(),
        Some(Arc::clone(&allow_possible)),
        None,
    );
    let req = ConnectionSearchRequest {
        query: "Nebula".to_owned(),
        limit: 10,
        ..ConnectionSearchRequest::default()
    };

    let first = reader
        .search_connection(&req, reference_date(), allow_body())
        .unwrap();
    let free = crate::search_connection_with_admissions(
        &root,
        &boundary,
        &req,
        reference_date(),
        Arc::clone(&allow_possible),
        allow_body(),
        None,
    )
    .unwrap();
    assert_eq!(first.results.len(), free.results.len());
    assert!(!first.coverage_complete);
    assert_eq!(reader.coverage_calls(), 1);

    // Second search reuses cached `coverage_complete` (`false`) without re-running the scan.
    let second = reader
        .search_connection(&req, reference_date(), allow_body())
        .unwrap();
    assert!(!second.coverage_complete);
    assert_eq!(reader.coverage_calls(), 1);

    let mut next = crate::ConnectionIndexReader::new(&root, boundary.clone(), None, None);
    next.reuse_index(reader).unwrap();
    let mut reader = next;
    assert_eq!(reader.coverage_calls(), 1);
    assert!(
        !reader
            .search_connection(&req, reference_date(), allow_body())
            .unwrap()
            .coverage_complete
    );
    assert_eq!(reader.coverage_calls(), 1);
    let writer = Connection::open(db_path(&root)).unwrap();
    writer
        .execute_batch("UPDATE chunk_classification_backfill SET completed=1")
        .unwrap();
    drop(writer);
    assert!(
        reader
            .search_connection(&req, reference_date(), allow_body())
            .unwrap()
            .coverage_complete
    );
    assert_eq!(reader.coverage_calls(), 2);

    // Reused reader observes live in-place index mutations on `read_activity_observation`.
    let conn = Connection::open(db_path(&root)).unwrap();
    let (row_id, path, idx): (i64, String, i64) = conn
        .query_row(
            "SELECT rowid, path, idx FROM chunks WHERE path = '20260105/desk/090000_300/talents/audio.md' LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap();
    drop(conn);

    let blank = ConnectionSearchRequest {
        day_from: Some("20260105".into()),
        day_to: Some("20260105".into()),
        limit: 10,
        ..Default::default()
    };
    let read_blank = |reader: &mut crate::ConnectionIndexReader| {
        reader
            .search_connection(&blank, reference_date(), allow_body())
            .unwrap()
            .results
            .into_iter()
            .map(|r| r.row_id)
            .collect::<Vec<_>>()
    };
    let ids = read_blank(&mut reader);
    assert!(ids.contains(&row_id));
    let before = reader.mapping_calls();
    assert_eq!(read_blank(&mut reader), ids);
    assert_eq!(reader.mapping_calls(), before);
    let writer = Connection::open(db_path(&root)).unwrap();
    assert_eq!(
        writer
            .execute("DELETE FROM chunk_sources WHERE rowid=?", [row_id])
            .unwrap(),
        1
    );
    drop(writer);
    assert_eq!(read_blank(&mut reader), ids);
    assert_eq!(reader.mapping_calls(), before + 1);

    let obs_before = reader
        .read_activity_observation(&path, idx, row_id, 64 * 1024)
        .unwrap();
    let obs_free = read_activity_observation(
        &root,
        QueryBoundary::Connection(boundary),
        &path,
        idx,
        row_id,
        64 * 1024,
    )
    .unwrap();
    assert_eq!(format!("{obs_before:?}"), format!("{obs_free:?}"));

    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute(
        "UPDATE chunks SET content = 'Updated nebula recap' WHERE rowid = ?",
        params![row_id],
    )
    .unwrap();
    drop(conn);

    let obs_after = reader
        .read_activity_observation(&path, idx, row_id, 64 * 1024)
        .unwrap();
    assert!(matches!(
        obs_after,
        ActivityObservationRead::NonActivity(ref text) if text == "Updated nebula recap"
    ));

    // Windows refuses to remove the directory while the reader holds the index open.
    drop(reader);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn activity_records_only_relevance_pushdown_with_and_without_chunk_keys() {
    use std::sync::Arc;

    let root = temp_root("activity-only-relevance");
    let fdir = root.join("facets/work");
    fs::create_dir_all(&fdir).unwrap();
    fs::write(
        fdir.join("facet.json"),
        r#"{"id":"11111111-1111-4111-8111-111111111111","title":"Work"}"#,
    )
    .unwrap();
    let act = fdir.join("activities/20260105.jsonl");
    fs::create_dir_all(act.parent().unwrap()).unwrap();
    fs::write(
        &act,
        r#"{"id":"a1","activity":"meeting","title":"Quasar real activity"}"#,
    )
    .unwrap();
    let tx = root.join("chronicle/20260105/desk/090000_300/talents/audio.md");
    fs::create_dir_all(tx.parent().unwrap()).unwrap();
    fs::write(&tx, "Quasar transcript noise\n").unwrap();
    scan_journal(&root, true).unwrap();

    // Add a non-activity row under `facets/work/activities/` (`is_activity = 0`)
    // and a legacy `agent = 'activity'` row without provenance/membership.
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute(
        "INSERT INTO chunks (content, path, day, facet, agent, stream, idx)
         VALUES ('Quasar excluded row', 'facets/work/activities/20260106.jsonl', '20260106', 'work', 'activity', 'activities', 0)",
        [],
    )
    .unwrap();
    let excluded_rid = conn.last_insert_rowid();
    conn.execute(
        "INSERT OR REPLACE INTO chunk_sources (rowid, path, day, idx)
         VALUES (?1, 'facets/work/activities/20260106.jsonl', '20260106', 0)",
        params![excluded_rid],
    )
    .unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO activity_membership (rowid, is_activity) VALUES (?1, 0)",
        params![excluded_rid],
    )
    .unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO chunk_classification (path, eligible, unclassified, category, basis)
         VALUES ('facets/work/activities/20260106.jsonl', 1, 0, 'facets', 'facet_owned')",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO chunks (content, path, day, facet, agent, stream, idx)
         VALUES ('Quasar legacy row', '20260104/desk/090000_300/talents/audio.md', '20260104', 'work', 'activity', 'desk', 0)",
        [],
    )
    .unwrap();
    let legacy_rid = conn.last_insert_rowid();
    conn.execute(
        "INSERT OR REPLACE INTO chunk_sources (rowid, path, day, idx)
         VALUES (?1, '20260104/desk/090000_300/talents/audio.md', '20260104', 0)",
        params![legacy_rid],
    )
    .unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO chunk_classification (path, eligible, unclassified, category, basis)
         VALUES ('20260104/desk/090000_300/talents/audio.md', 1, 0, 'transcripts', 'segment_assigned')",
        [],
    )
    .unwrap();
    assert!(solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&conn));
    drop(conn);

    let boundary = ConnectionBoundary::from_category_tokens(
        ["facets", "transcripts"],
        ConnectionScope::WholeJournal,
    )
    .unwrap();
    // A blank query is how a person browse arrives: it takes the browse
    // branch, whose activity-only narrowing must hold on its own.
    let run = |query: &str, limit: usize| {
        let mut reader = crate::ConnectionIndexReader::new(
            &root,
            boundary.clone(),
            Some(Arc::new(|_: &str, _: i64, _: &str| false)),
            None,
        );
        let resp = reader
            .search_connection(
                &ConnectionSearchRequest {
                    query: query.to_owned(),
                    limit,
                    activity_records_only: true,
                    ..ConnectionSearchRequest::default()
                },
                reference_date(),
                Arc::new(|_: &str, _: i64, _: &str| false),
            )
            .unwrap();
        let mut paths: Vec<String> = resp.results.into_iter().map(|h| h.metadata.path).collect();
        paths.sort();
        paths
    };

    // With chunk_keys_ready = true (both default and >256 limit skipping first_relevance_page).
    for (query, limit) in [("Quasar", 20), ("Quasar", 300), ("", 20)] {
        let paths = run(query, limit);
        assert!(
            paths.iter().any(|p| p.ends_with("20260105.jsonl")),
            "missing real activity (query={query:?}, limit={limit}): {paths:?}"
        );
        assert!(
            paths.iter().any(|p| p.contains("20260104")),
            "missing legacy activity row (query={query:?}, limit={limit}): {paths:?}"
        );
        assert!(
            !paths.iter().any(|p| p.contains("20260105/desk")),
            "transcript leaked (query={query:?}, limit={limit}): {paths:?}"
        );
        assert!(
            !paths.iter().any(|p| p.ends_with("20260106.jsonl")),
            "is_activity=0 row leaked (query={query:?}, limit={limit}): {paths:?}"
        );
    }

    // With chunk_keys_ready = false (while path_lookup_ready stays true) so
    // `fetch_connection_hits_relevance` exercises `plan.where_clause` directly.
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute_batch("DROP TABLE chunk_source_keys;").unwrap();
    assert!(!solstone_core_indexer_store::chunk_sources::chunk_keys_ready(&conn));
    assert!(solstone_core_indexer_store::chunk_sources::path_lookup_ready(&conn));
    drop(conn);
    for query in ["Quasar", ""] {
        let paths_fallback = run(query, 300);
        assert!(paths_fallback.iter().any(|p| p.ends_with("20260105.jsonl")));
        assert!(paths_fallback.iter().any(|p| p.contains("20260104")));
        assert!(!paths_fallback.iter().any(|p| p.contains("20260105/desk")));
        assert!(!paths_fallback.iter().any(|p| p.ends_with("20260106.jsonl")));
    }

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn imported_ai_chats_and_coding_sessions_search_under_messages_only() {
    const WORK: &str = "22222222-2222-4222-8222-222222222222";
    let root = temp_root("ai-chat-messages-search");
    write_rel(
        &root,
        "facets/work/facet.json",
        &format!(r#"{{"id":"{WORK}","title":"Work"}}"#),
    );
    // The importer's coding-session shape: the reply has no clock of its own.
    let coding = concat!(
        "{\"source\":\"claude_code\",\"first_sent_at\":\"2025-06-18T17:00:00Z\",\"last_sent_at\":\"2025-06-18T17:00:00Z\"}\n",
        "{\"start\":null,\"text\":\"Here is the plan for quillwort.\",\"speaker\":\"Assistant\",\"is_owner\":false,\"source\":\"claude_code\",\"sent_at\":null}\n",
        "{\"start\":\"10:00:00\",\"text\":\"rename the zyzzogeton module\",\"speaker\":\"You\",\"is_owner\":true,\"source\":\"claude_code\",\"sent_at\":\"2025-06-18T17:00:00Z\"}\n",
    );
    write_rel(
        &root,
        "chronicle/20250618/laptop/100000_300/claude_code_transcript.jsonl",
        coding,
    );
    write_rel(
        &root,
        "chronicle/20250618/laptop/100000_300/talents/facets.json",
        r#"[{"facet":"work"}]"#,
    );
    // Unassigned coding session: never reaches a chosen-facet connection.
    write_rel(
        &root,
        "chronicle/20250618/laptop/110000_300/codex_transcript.jsonl",
        "{\"source\":\"codex\"}\n{\"start\":\"11:00:00\",\"text\":\"tune the marblewing parser\",\"speaker\":\"You\",\"is_owner\":true}\n",
    );
    write_rel(
        &root,
        "chronicle/20250618/import.claude/120000_300/conversation_transcript.jsonl",
        "{\"source\":\"claude\"}\n{\"start\":\"12:00:00\",\"text\":\"what about the bellflower route\",\"speaker\":\"You\"}\n",
    );
    write_rel(
        &root,
        "chronicle/20250618/import.chatgpt/130000_300/imported_audio.jsonl",
        "{\"start\":\"13:00:00\",\"text\":\"draft the saltmarsh letter\",\"speaker\":\"You\"}\n",
    );
    // A generic text conversation stays out of agent search.
    write_rel(
        &root,
        "chronicle/20250618/import.text/140000_300/conversation_transcript.jsonl",
        "{\"start\":\"14:00:00\",\"text\":\"the duskberry note\",\"speaker\":\"You\"}\n",
    );
    scan_journal(&root, true).expect("scan");

    let messages = connection_boundary(&["messages"], ConnectionScope::WholeJournal);
    for word in [
        "zyzzogeton",
        "quillwort",
        "marblewing",
        "bellflower",
        "saltmarsh",
    ] {
        assert_eq!(
            connection_search(&root, &messages, word).results.len(),
            1,
            "{word}"
        );
    }
    assert!(
        connection_search(&root, &messages, "duskberry")
            .results
            .is_empty()
    );

    for categories in [&["transcripts"][..], &["facets", "entities"][..]] {
        let without = connection_boundary(categories, ConnectionScope::WholeJournal);
        for word in [
            "zyzzogeton",
            "quillwort",
            "marblewing",
            "bellflower",
            "saltmarsh",
        ] {
            assert!(
                connection_search(&root, &without, word).results.is_empty(),
                "{categories:?} {word}"
            );
        }
    }

    let chosen = connection_boundary(
        &["messages"],
        ConnectionScope::ChosenFacets {
            ids: [WORK.to_string()].into_iter().collect(),
        },
    );
    assert_eq!(
        connection_search(&root, &chosen, "zyzzogeton")
            .results
            .len(),
        1
    );
    assert!(
        connection_search(&root, &chosen, "marblewing")
            .results
            .is_empty()
    );

    // Owner search is unchanged: it always covered these chats.
    for word in ["zyzzogeton", "duskberry"] {
        assert!(
            !search(&root, &request(word), reference_date())
                .expect("owner search")
                .results
                .is_empty(),
            "{word}"
        );
    }

    fs::remove_dir_all(root).unwrap();
}

#[test]
fn segmented_words_are_searchable_with_original_passage_offsets() {
    let root = temp_root("words-search");
    const DAY: &str = "20250618";
    let turn = "今天的预算是1200元。";
    write_rel(
        &root,
        "chronicle/20250618/import.claude/120000_300/conversation_transcript.jsonl",
        &format!(
            "{{\"source\":\"claude\"}}\n{{\"start\":\"12:00:00\",\"text\":\"说明会议目的\",\"speaker\":\"You\"}}\n{{\"start\":\"12:01:00\",\"text\":\"{turn}\",\"speaker\":\"You\"}}\n"
        ),
    );
    for (path, text) in [
        ("130000_300", "ฉันไปเที่ยวกับเพื่อนเมื่อวาน"),
        ("140000_300", "သူကျောင်းသွားတယ်"),
    ] {
        write_rel(
            &root,
            &format!("chronicle/{DAY}/notes/{path}/note_transcript.md"),
            text,
        );
    }
    write_rel(
        &root,
        "chronicle/20250618/import.chatgpt/150000_300/conversation_transcript.jsonl",
        "{\"source\":\"chatgpt\"}\n{\"start\":\"15:00:00\",\"text\":\"a daylily in the garden\",\"speaker\":\"You\"}\n",
    );
    write_rel(
        &root,
        "chronicle/20250618/import.text/151000_300/conversation_transcript.jsonl",
        "{\"source\":\"text\"}\n{\"start\":\"15:10:00\",\"text\":\"daylily daylily daylily\",\"speaker\":\"You\"}\n",
    );
    scan_journal(&root, false).expect("index the synthetic journal");
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();
    for (query, expected) in [
        ("的", Some(turn)),
        ("预算", Some(turn)),
        ("预", None),
        ("เพื่อน", Some("เพื่อน")),
        ("เพือน", None),
        ("ကျောင်း", Some("ကျောင်း")),
        ("ကျော", None),
    ] {
        let request = SearchRequest {
            query: query.into(),
            relax: true,
            ..SearchRequest::default()
        };
        let hits = owner.search(&request, reference_date()).unwrap().results;
        if let Some(expected) = expected {
            assert_eq!(hits.len(), 1, "{query}: {hits:?}");
            assert!(hits[0].text.contains(expected));
        } else {
            assert!(hits.is_empty(), "{query}: {hits:?}");
        }
    }

    let request = SearchRequest {
        query: "预算".into(),
        ..SearchRequest::default()
    };
    let resolved = owner.resolve_counts(&request, reference_date()).unwrap();
    assert_eq!(resolved.counts.total, 1);
    let days = owner
        .fetch_day_hits_with_passages(&resolved.plan, &[DAY.to_owned()], 5)
        .unwrap();
    let hit = &days[0].1[0];
    let start = hit.text.find("预算").unwrap();
    assert!(start > 0);
    assert_eq!(hit.match_spans.len(), 1);
    assert_eq!(hit.match_spans[0], start..start + "预算".len());
    assert!(hit.text.contains(turn));

    let mixed = SearchRequest {
        query: "预算 OR daylily".into(),
        ..SearchRequest::default()
    };
    let hits = owner.search(&mixed, reference_date()).unwrap().results;
    assert_eq!(hits.len(), 3, "{hits:?}");
    assert!(
        hits.iter()
            .any(|hit| hit.metadata.path.contains("/import.text/"))
    );
    assert_eq!(
        owner
            .resolve_counts(&mixed, reference_date())
            .unwrap()
            .counts
            .total,
        3
    );
    let boundary = connection_boundary(&["messages"], ConnectionScope::WholeJournal);
    let mut request = ConnectionSearchRequest {
        query: mixed.query,
        order: Order::Relevance,
        limit: 8,
        ..ConnectionSearchRequest::default()
    };
    let all = crate::search_connection(&root, &boundary, &request, reference_date()).unwrap();
    assert_eq!(all.results.len(), 2, "{all:?}");
    request.limit = 1;
    let first = crate::search_connection(&root, &boundary, &request, reference_date())
        .unwrap()
        .results
        .remove(0);
    request.start_after = Some(crate::ConnectionStartAfter {
        day: first.metadata.day.clone(),
        path: first.metadata.path.clone(),
        idx: first.metadata.idx,
        score_bits: Some(first.score.to_bits()),
    });
    let second = crate::search_connection(&root, &boundary, &request, reference_date())
        .unwrap()
        .results
        .remove(0);
    assert_eq!(vec![first, second], all.results);
    // An older calendar-style rewrite leaves the rowid and mapping alone.
    // The old posting must disappear, and both search responses must expose
    // the missing new posting before an admitted writer repairs it.
    let replacement = Connection::open(db_path(&root)).unwrap();
    let prior_reader =
        Connection::open_with_flags(db_path(&root), OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let previous = crate::matching::WordCoverage::read(&prior_reader, "预算").unwrap();
    assert!(previous.still_complete(&prior_reader).unwrap());
    replacement
        .execute(
            "UPDATE chunks SET content='今天的旅行安排' WHERE rowid=?",
            [hit.row_id],
        )
        .unwrap();
    assert!(!previous.still_complete(&prior_reader).unwrap());
    drop(prior_reader);
    let old = owner
        .search(
            &SearchRequest {
                query: "预算".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(old.results.is_empty());
    assert!(matches!(old.degraded, Some(IndexDegraded::Unknown)));
    let absent = connection_search(&root, &boundary, "旅行");
    assert!(absent.results.is_empty());
    assert!(!absent.coverage_complete);
    scan_journal(&root, false).expect("repair the pending older write");
    let repaired = connection_search(&root, &boundary, "旅行");
    assert_eq!(repaired.results.len(), 1);
    assert!(repaired.coverage_complete);
    let resolved = owner
        .resolve_counts(
            &SearchRequest {
                query: "旅行".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert_eq!(resolved.counts.total, 1);

    // An older reset can drop the source mapping and recreate the base table,
    // while a plan from before the reset still holds the projected query.
    replacement
        .execute_batch(
            "DROP TABLE chunk_sources;
         UPDATE chunks SET content='a completely different entry'
          WHERE path GLOB '*/conversation_transcript.jsonl';",
        )
        .unwrap();
    let after_reset = owner
        .fetch_day_hits_with_passages(&resolved.plan, &[DAY.to_owned()], 5)
        .unwrap();
    assert!(after_reset[0].1.is_empty());
    drop(replacement);
    drop(owner);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn partial_word_coverage_does_not_degrade_other_searches() {
    let (root, conn) = seeded_root("words-pending");
    insert(
        &conn,
        "今天的预算是1200元",
        "chinese.md",
        "20260104",
        "",
        "note",
        "notes",
        0,
    );
    insert(
        &conn,
        "daylily",
        "english.md",
        "20260104",
        "",
        "note",
        "notes",
        0,
    );
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();
    let base = owner
        .search(
            &SearchRequest {
                query: "daylily".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(base.degraded.is_none());
    assert_eq!(base.results.len(), 1);
    let partial = owner
        .search(
            &SearchRequest {
                query: "预算".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(matches!(partial.degraded, Some(IndexDegraded::Unknown)));
    assert!(partial.results.is_empty());
    let request = SearchRequest::new("شركة", Order::Relevance);
    let arabic = owner.resolve_counts(&request, reference_date()).unwrap();
    assert!(arabic.counts.degraded.is_some());
    drop(owner);
    drop(conn);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn saved_hides_apply_before_indexing_and_before_ranking_and_counts() {
    let root = temp_root("current-hides");
    let experiences = "facets/work/experiences/20260102.jsonl";
    let detections = "facets/work/entities/20260102.jsonl";
    let names = "facets/work/hidden-names.json";
    let person = "entities/elm/entity.json";
    let first = r#"{"title":"Ormolu katydid","primary_facet":"work","hidden":false}
{"title":"Ormolu moth","primary_facet":"work"}"#;
    write_rel(&root, experiences, first);
    write_rel(
        &root,
        detections,
        r#"{"name":"Grace","description":"uncommonneedle"}
{"name":"Ada","description":"siblingneedle"}"#,
    );
    write_rel(
        &root,
        person,
        r#"{"id":"elm","name":"Elmneedle","created_at":1767312000000}"#,
    );
    scan_journal(&root, true).unwrap();
    let totals = |q| search_counts(&root, &request(q), reference_date()).unwrap();
    let hits = |q| {
        let mut r = request(q);
        r.limit = 1;
        search(&root, &r, reference_date()).unwrap().results
    };
    assert_eq!(totals("ormolu").total, 2);
    assert_eq!(totals("katydid").total, 1);
    assert_eq!(totals("uncommonneedle").total, 1);
    assert_eq!(totals("elmneedle").total, 1);
    write_rel(&root, experiences, &first.replace("false", "true"));
    write_rel(
        &root,
        names,
        r#"{"names":[{"name":"Grace","hidden_at":"2026-01-03T12:00:00Z"}]}"#,
    );
    write_rel(
        &root,
        person,
        r#"{"id":"elm","name":"Elmneedle","blocked":true}"#,
    );
    assert_eq!(totals("elmneedle").total, 0);
    assert_eq!(totals("uncommonneedle").total, 0);
    assert_eq!(totals("siblingneedle").total, 1);
    assert_eq!(totals("katydid").total, 0);
    assert!(totals("katydid").days.is_empty());
    assert_eq!(totals("ormolu").days["20260102"], 1);
    assert_eq!(hits("ormolu")[0].metadata.idx, 1);
    let mut query = request("ormolu katydid");
    query.relax = true;
    let relaxed = search(&root, &query, reference_date()).unwrap();
    assert!(relaxed.relaxed);
    assert_eq!(relaxed.results[0].metadata.idx, 1);
    write_rel(&root, experiences, &first.replace("katydid", "beetle"));
    assert!(hits("katydid").is_empty());
    write_rel(&root, names, "{");
    assert!(hits("siblingneedle").is_empty());
    write_rel(&root, names, r#"{"names":[]}"#);
    write_rel(&root, experiences, first);
    assert_eq!(totals("ormolu").total, 2);
    assert_eq!(totals("uncommonneedle").total, 1);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn marathi_and_hindi_search_finds_whole_words_with_their_endings_and_either_digits() {
    const DAY: &str = "20250618";
    let root = temp_root("mr-hi-search");
    for (index, text) in [
        "पुणे येथे नवीन कार्यालय सुरू झाले.",
        "आम्ही पुण्यात दोन दिवस राहिलो.",
        "पाणी बिल भरायचे राहिले आहे.",
        "आजचे काम पूर्ण झाले.",
        "कुमार यांनी फोन केला.",
        "तो घरी आहे.",
        "ती घरी आहे.",
        "१२ मार्चला भाडे भरायचे.",
        "12 मार्च रोजी तपासणी आहे.",
        "घर का दाम १२,३४,५६७ रुपये है।",
        "The flat costs 12,34,567 rupees.",
        "लड़कों ने फ़ाइल भेजी।",
        "माता-पिताओं से बात हुई।",
        "उमेश उद्या येणार.",
    ]
    .into_iter()
    .enumerate()
    {
        write_rel(
            &root,
            &format!(
                "chronicle/{DAY}/notes/{}0000_300/note_transcript.md",
                index + 10
            ),
            text,
        );
    }
    write_rel(
        &root,
        &format!("chronicle/{DAY}/import.claude/080000_300/conversation_transcript.jsonl"),
        "{\"source\":\"claude\"}\n{\"start\":\"08:00:00\",\"text\":\"सातारा सोडले, साताऱ्यात थांबलो नाही.\",\"speaker\":\"You\"}\n",
    );
    scan_journal(&root, false).expect("index synthetic Marathi and Hindi journal");
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();
    for (query, expected) in [
        ("पुणे", vec!["पुणे येथे", "पुण्यात"]),
        ("पाणी", vec!["पाणी बिल"]),
        ("काम", vec!["काम पूर्ण"]),
        ("\"पुणे\"", vec!["पुणे येथे"]),
        ("पुणे NOT कार्यालय", vec!["पुण्यात"]),
        ("तो", vec!["तो घरी"]),
        ("१२ मार्च", vec!["१२ मार्चला", "12 मार्च रोजी"]),
        ("12 मार्च", vec!["१२ मार्चला", "12 मार्च रोजी"]),
        ("१२३४५६७", vec!["१२,३४,५६७", "12,34,567 rupees"]),
        ("1234567", vec!["12,34,567 rupees"]),
        ("लड़का फाइल", vec!["लड़कों ने"]),
        ("घरों", vec!["घर का"]),
        ("माता-पिता", vec!["माता-पिताओं"]),
        ("लड़का-", vec!["लड़कों ने"]),
        ("उमा", vec![]),
    ] {
        let hits = owner
            .search(
                &SearchRequest {
                    query: query.into(),
                    relax: false,
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap()
            .results;
        assert_eq!(hits.len(), expected.len(), "query={query}: {hits:?}");
        for part in expected {
            assert!(
                hits.iter().any(|hit| hit.text.contains(part)),
                "query={query} missing {part}: {hits:?}"
            );
        }
    }

    let resolved = owner
        .resolve_counts(
            &SearchRequest {
                query: "सातारा".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    let days = owner
        .fetch_day_hits_with_passages(&resolved.plan, &[DAY.to_owned()], 5)
        .unwrap();
    let hit = &days[0].1[0];
    let shown: Vec<&str> = hit
        .match_spans
        .iter()
        .map(|span| &hit.text[span.clone()])
        .collect();
    assert_eq!(shown, ["सातारा", "साताऱ्यात"]);
    drop(owner);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn vietnamese_search_finds_marked_words_typed_without_marks_and_never_a_part_of_them() {
    const DAY: &str = "20250619";
    let root = temp_root("vi-search");
    for (index, text) in [
        "Đỗ Mai gặp Đặng Sơn ở quán.",
        "Mai gọi điện cho mẹ.",
        "Nguyễn Văn An ký hợp đồng.",
        "Nguyễn Ân nghỉ phép.",
        "Con đường này dài.",
        "Dương nấu cơm.",
        "Hạ đi Huế, Hà ở nhà.",
        "Nguye\u{302}\u{303}n Lan chuyển nhà.",
        "Mò têp mói trên màn hình.",
        "Đô đốc đến muộn.",
        "Xe đi Đắk Lắk.",
    ]
    .into_iter()
    .enumerate()
    {
        write_rel(
            &root,
            &format!(
                "chronicle/{DAY}/notes/{}0000_300/note_transcript.md",
                index + 10
            ),
            text,
        );
    }
    scan_journal(&root, false).expect("index synthetic Vietnamese journal");
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();
    for (query, relax, relaxed, expected) in [
        // Both words have to be there: Mai alone isn't Đỗ Mai.
        ("do mai", false, false, vec!["Đỗ Mai"]),
        ("do mai", true, false, vec!["Đỗ Mai"]),
        ("Dang Son", false, false, vec!["Đặng Sơn"]),
        ("nguyen", false, false, vec!["Văn An", "Nguyễn Ân", "Lan"]),
        ("nguyen an", true, false, vec!["Văn An", "Nguyễn Ân"]),
        ("hop dong", false, false, vec!["hợp đồng"]),
        ("dak lak", false, false, vec!["Đắk Lắk"]),
        ("duong", false, false, vec!["Con đường", "Dương"]),
        ("o nha", false, false, vec!["Hà ở nhà"]),
        // Typed with its marks, a word is that word.
        ("Đỗ", false, false, vec!["Đỗ Mai"]),
        ("đường", false, false, vec!["Con đường"]),
        ("Dương", false, false, vec!["Dương"]),
        ("Nguyễn", false, false, vec!["Văn An", "Nguyễn Ân"]),
        // As typed, when the owner asks for that.
        ("\"do mai\"", false, false, vec![]),
        ("do NOT mai", false, false, vec!["Đô đốc"]),
        // Text read from a screen can lose its marks. Only a retry ignores them.
        ("mở tệp mới", false, false, vec![]),
        ("mở tệp mới", true, true, vec!["Mò têp mói"]),
        ("mở tệp mới?", true, true, vec!["Mò têp mói"]),
        ("Nguyễn, Lan", true, true, vec!["Lan chuyển"]),
    ] {
        let response = owner
            .search(
                &SearchRequest {
                    query: query.into(),
                    relax,
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap();
        let hits = &response.results;
        assert_eq!(hits.len(), expected.len(), "query={query}: {hits:?}");
        assert_eq!(response.relaxed, relaxed, "query={query}");
        for part in expected {
            assert!(
                hits.iter().any(|hit| hit.text.contains(part)),
                "query={query} missing {part}: {hits:?}"
            );
        }
    }
    drop(owner);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_search_says_when_a_retry_found_its_results() {
    let (root, connection) = seeded_root("which-retry");
    for (index, text) in ["weather report", "Mò têp mói", "running shoes"]
        .into_iter()
        .enumerate()
    {
        let path = format!("20260107/import.audio/12000{index}_60/note_transcript.md");
        insert(&connection, text, &path, "20260107", "", "fixture", "", 0);
        seed_classification(&connection, &path, "transcripts", "journal_wide", &[]);
    }
    finish_classification(&connection);
    drop(connection);
    let boundary = connection_boundary(&["Transcripts"], ConnectionScope::WholeJournal);
    for (query, relaxed) in [
        ("weather report", false),
        ("mở tệp mới", true),
        ("what is the weather", true),
        ("weather umbrella", true),
        ("runn", true),
    ] {
        let response = crate::search_connection(
            &root,
            &boundary,
            &ConnectionSearchRequest {
                query: query.to_string(),
                relax: true,
                ..ConnectionSearchRequest::default()
            },
            reference_date(),
        )
        .expect("connection search");
        assert_eq!(response.results.len(), 1, "{query}");
        assert_eq!(response.relaxed, relaxed, "{query}");
    }
    fs::remove_dir_all(root).expect("cleanup which retry");
}

#[test]
fn telugu_search_finds_a_word_with_its_endings_and_not_one_with_another_vowel_sign() {
    const DAY: &str = "20250618";
    let root = temp_root("te-search");
    for (index, text) in [
        "ఈ పాట బాగుంది.",
        "పాటలు వింటూ వంట చేశాను.",
        "పేట దాటాక ఆగాం.",
        "నియమాలు పాటించాలి.",
        "నీటి బిల్లు కట్టాను.",
        "నారు పోశారు.",
        "ఫోన్‌లో మాట్లాడాం.",
        "రవికి జ్వరం.",
        "రవికిరణ్ చేరాడు.",
        "పుస్తకం ఇచ్చాను.",
        "Zoomలో మీటింగ్.",
        "Teamsలో కాల్.",
        "రేపు మాట్లాడాను.",
        "ఆ రాగంలో పాటలో వీణ ఉంది.",
        "నీళ్ళు మరిగించు.",
        "రావి ఆకులు రాలాయి.",
        "సీతారామ్ వచ్చాడు.",
        "సీతకి మందు ఇచ్చాను.",
        "రాముడికి డబ్బు పంపాను.",
        "బస్సు ఆలస్యం.",
    ]
    .into_iter()
    .enumerate()
    {
        write_rel(
            &root,
            &format!(
                "chronicle/{DAY}/notes/{}0000_300/note_transcript.md",
                index + 10
            ),
            text,
        );
    }
    scan_journal(&root, false).expect("index synthetic Telugu journal");
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();
    let relaxed = |owner: &mut crate::OwnerIndex, query: &str| {
        let request = SearchRequest {
            query: query.into(),
            relax: true,
            ..SearchRequest::default()
        };
        owner.search(&request, reference_date()).unwrap()
    };
    // Verb endings aren't listed, so a stem is found as the last resort.
    let verb = relaxed(&mut owner, "మాట్లాడ");
    assert!(verb.relaxed);
    assert_eq!(verb.results.len(), 2);
    assert!(verb.results.iter().all(|hit| hit.text.contains("మాట్లాడా")));
    for (query, expected) in [
        ("పాట", vec!["ఈ పాట", "పాటలు", "పాటలో"]),
        ("Zoomలో", vec!["Zoomలో"]),
        ("పేట", vec!["పేట"]),
        ("పాటలు", vec!["ఈ పాట", "పాటలు", "పాటలో"]),
        ("\"పాట\"", vec!["ఈ పాట"]),
        ("పాట*", vec!["ఈ పాట", "పాటలు", "పాటించాలి", "పాటలో"]),
        ("పాట NOT బాగుంది", vec!["పాటలు", "పాటలో"]),
        ("పాట OR నీళ్ళు", vec!["ఈ పాట", "పాటలు", "పాటలో", "నీటి", "నీళ్ళు"]),
        ("నీరు", vec!["నీటి", "నీళ్ళు"]),
        ("నీళ్లు", vec!["నీటి", "నీళ్ళు"]),
        ("రావి", vec!["రావి"]),
        ("సీత", vec!["సీతకి"]),
        ("రాము", vec![]),
        ("రాముడు", vec!["రాముడికి"]),
        ("బస్", vec!["బస్సు"]),
        ("నారు", vec!["నారు"]),
        ("ఫోను", vec!["ఫోన్"]),
        ("రవి", vec!["రవికి "]),
        ("పుస్తకాల్లో", vec!["పుస్తకం"]),
    ] {
        let hits = owner
            .search(
                &SearchRequest {
                    query: query.into(),
                    relax: false,
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap()
            .results;
        assert_eq!(hits.len(), expected.len(), "query={query}: {hits:?}");
        for part in expected {
            assert!(
                hits.iter().any(|hit| hit.text.contains(part)),
                "query={query} missing {part}: {hits:?}"
            );
        }
    }
    drop(owner);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn japanese_and_korean_search_recall_passages_ladder_and_v1_upgrade() {
    const DAY: &str = "20250618";
    let root = temp_root("ja-ko-search");
    let ja_turn =
        "会議室の予約を田中さんに頼んだ。プロジェクトの進捗を確認するミーティングを設定しました。";
    write_rel(
        &root,
        &format!("chronicle/{DAY}/import.claude/120000_300/conversation_transcript.jsonl"),
        &format!(
            "{{\"source\":\"claude\"}}\n{{\"start\":\"12:00:00\",\"text\":\"{ja_turn}\",\"speaker\":\"You\"}}\n"
        ),
    );
    for (seg, text) in [
        ("130000_300", "東京都の補助金について調べた。"),
        ("131000_300", "自転車で駅まで走った。"),
        ("132000_300", "東京駅で山田太郎さんと待ち合わせ。"),
        ("133000_300", "田中さんに電話した。"),
        ("134000_300", "今天的会议讨论了预算。"),
        ("140000_300", "서울로 출장을 간다."),
        ("141000_300", "병원에서 검사 결과를 들었다."),
        ("142000_300", "민수가 전화했다."),
        ("143000_300", "도서관에서 책을 빌렸다."),
        ("144000_300", "책상을 새로 샀다."),
        ("145000_300", "차를 정비소에 맡겼다."),
        ("146000_300", "차이가 크지 않다."),
    ] {
        write_rel(
            &root,
            &format!("chronicle/{DAY}/notes/{seg}/note_transcript.md"),
            text,
        );
    }
    scan_journal(&root, false).expect("index synthetic ja/ko journal");
    let mut owner = open_owner_index(&root, OwnerBoundary).unwrap();

    // Japanese recall & negative controls + Chinese preservation.
    for (query, expected_count) in [
        ("会議室", 1),
        ("ミーティング", 1),
        ("プロジェクト", 1),
        ("東京", 2),
        ("山田太郎", 1),
        ("京都", 0),
        ("車", 0),
        ("田中 NOT 会議室", 1),
        ("预算", 1),
    ] {
        let hits = owner
            .search(
                &SearchRequest {
                    query: query.into(),
                    relax: true,
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap()
            .results;
        assert_eq!(hits.len(), expected_count, "ja query={query}: {hits:?}");
    }

    // Japanese transcript passage spans for both kana-bearing and kanji-only queries.
    for (query, needle) in [("ミーティング", "ミーティング"), ("会議室", "会議室")]
    {
        let resolved = owner
            .resolve_counts(
                &SearchRequest {
                    query: query.into(),
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap();
        assert_eq!(resolved.counts.total, 1, "passage query={query}");
        let days = owner
            .fetch_day_hits_with_passages(&resolved.plan, &[DAY.to_owned()], 5)
            .unwrap();
        let hit = &days[0].1[0];
        let start = hit.text.find(needle).unwrap();
        assert_eq!(
            hit.match_spans,
            vec![start..start + needle.len()],
            "{query}"
        );
    }

    // Korean multi-word AND (rung 1, relax: false), particle-stripped, and 1-syllable controls.
    for (query, expected_count) in [
        ("서울 출장", 1),
        ("병원 검사", 1),
        ("민수 전화", 1),
        ("서울에서", 1),
        ("민수에게", 1),
        ("책", 1),
        ("차", 1),
    ] {
        let response = owner
            .search(
                &SearchRequest {
                    query: query.into(),
                    relax: false,
                    ..SearchRequest::default()
                },
                reference_date(),
            )
            .unwrap();
        assert!(
            !response.relaxed,
            "ko query={query} must match on rung 1 without relaxation"
        );
        assert_eq!(
            response.results.len(),
            expected_count,
            "ko query={query}: {:?}",
            response.results
        );
    }

    // Rung-3 ladder skips pure-Hangul atoms (including punctuated forms):
    // a pure-Hangul 2-term query gets only rung-2 OR (no rung-3 plan), and a
    // mixed Hangul+English query adds a prefix only to the English term.
    let compilation = compile_query("회의에서? 없는단어", reference_date(), || {
        jiff::civil::Weekday::Sunday
    });
    let req = SearchRequest {
        query: "회의에서? 없는단어".into(),
        relax: true,
        ..SearchRequest::default()
    };
    let relaxed = crate::ladder::relaxed_candidate_plans(
        &compilation,
        &req,
        reference_date(),
        None,
        crate::execute::PlanOptions::default(),
    );
    assert_eq!(
        relaxed.len(),
        1,
        "pure-Hangul query must produce only rung-2 OR and no rung-3 prefix plan: {:?}",
        relaxed
            .iter()
            .map(|(_, plan)| &plan.params)
            .collect::<Vec<_>>()
    );

    let mixed_compilation = compile_query("회의에서? project", reference_date(), || {
        jiff::civil::Weekday::Sunday
    });
    let mixed_req = SearchRequest {
        query: "회의에서? project".into(),
        relax: true,
        ..SearchRequest::default()
    };
    let mixed_relaxed = crate::ladder::relaxed_candidate_plans(
        &mixed_compilation,
        &mixed_req,
        reference_date(),
        None,
        crate::execute::PlanOptions::default(),
    );
    assert_eq!(
        mixed_relaxed.len(),
        2,
        "mixed Hangul+English query should produce rung-2 OR and rung-3 prefix: {:?}",
        mixed_relaxed
            .iter()
            .map(|(_, plan)| &plan.params)
            .collect::<Vec<_>>()
    );
    let rung3_params = &mixed_relaxed[1].1.params;
    assert!(
        rung3_params.iter().any(|p| p.contains("\"project\"*")),
        "rung 3 should prefix the English atom: {rung3_params:?}"
    );
    assert!(
        rung3_params.iter().all(|p| !p.contains("\"회의에서?\"*")),
        "rung 3 must not prefix Hangul atoms: {rung3_params:?}"
    );

    // Downgrade state to revision=1 read-only: Japanese search degrades visibly
    // while Korean and English stay undegraded.
    drop(owner);
    let conn = Connection::open(db_path(&root)).unwrap();
    conn.execute("UPDATE word_search_state SET revision=1 WHERE id=1", [])
        .unwrap();
    drop(conn);

    let mut ro_owner = open_owner_index(&root, OwnerBoundary).unwrap();
    let ja_v1 = ro_owner
        .search(
            &SearchRequest {
                query: "ミーティング".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(matches!(ja_v1.degraded, Some(IndexDegraded::Unknown)));
    let ko_v1 = ro_owner
        .search(
            &SearchRequest {
                query: "서울 출장".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(ko_v1.degraded.is_none());
    assert_eq!(ko_v1.results.len(), 1);
    drop(ro_owner);

    scan_journal(&root, false).expect("upgrade revision 1 to current");
    let mut upgraded = open_owner_index(&root, OwnerBoundary).unwrap();
    let ja_v2 = upgraded
        .search(
            &SearchRequest {
                query: "ミーティング".into(),
                ..SearchRequest::default()
            },
            reference_date(),
        )
        .unwrap();
    assert!(ja_v2.degraded.is_none());
    assert_eq!(ja_v2.results.len(), 1);
    drop(upgraded);
    fs::remove_dir_all(root).unwrap();
}

/// Write `files` under the journal and index them.
fn indexed(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = temp_root(name);
    for (path, text) in files {
        let path = root.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    scan_journal(&root, true).unwrap();
    root
}

/// The words of each entry an owner's search finds, in order.
fn found(root: &Path, query: &str) -> Vec<String> {
    let request = SearchRequest {
        limit: 50,
        relax: true,
        ..SearchRequest::new(query, Order::Relevance)
    };
    let mut texts: Vec<String> = search(root, &request, reference_date())
        .unwrap()
        .results
        .into_iter()
        .map(|hit| hit.text)
        .collect();
    texts.sort();
    texts
}

/// What a search finds in a text that holds a name, in every language that reads
/// words its own way. The Search page and an agent's list of people read the same
/// table (`tests/fixtures/searched_names.json`). A `broader` row is found only by
/// a retry.
#[test]
fn a_searched_name_is_found_by_the_shared_table() {
    let table: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../tests/fixtures/searched_names.json")).unwrap();
    for (at, row) in table.iter().enumerate() {
        let [query, name] = ["query", "name"].map(|field| row[field].as_str().unwrap());
        let text = format!("Met {name} there.");
        let root = indexed(
            &format!("name-{at}"),
            &[("chronicle/20260102/desk/100000_300/talents/a.md", &text)],
        );
        let marked = !row["marks"].as_array().unwrap().is_empty();
        assert_eq!(
            found(&root, query).len(),
            usize::from(marked),
            "{query} in {text}"
        );
        let exact = SearchRequest::new(query, Order::Relevance);
        let exact = search(&root, &exact, reference_date()).unwrap().results;
        let broader = row["broader"].as_bool().unwrap_or(false);
        assert_eq!(
            exact.len(),
            usize::from(marked && !broader),
            "{query} alone in {text}"
        );
        fs::remove_dir_all(root).unwrap();
    }
}

/// The page marks the words a search comes with, so a day read out of it is
/// never marked.
#[test]
fn a_day_read_out_of_a_search_is_not_one_of_its_words() {
    let text = "As yesterday, dinner was late.";
    let root = indexed(
        "date-words",
        &[("chronicle/20260102/desk/100000_300/talents/a.md", text)],
    );
    let mut index = open_owner_index(&root, OwnerBoundary).unwrap();
    for (query, marked) in [
        ("dinner yesterday", vec!["dinner"]),
        ("dinner \"yesterday\"", vec!["yesterday", "dinner"]),
    ] {
        let request = SearchRequest::new(query, Order::Relevance);
        let words = index
            .resolve_counts(&request, reference_date())
            .unwrap()
            .words;
        let shown: Vec<_> = (words.spans(text).into_iter())
            .map(|(start, end)| &text[start..end])
            .collect();
        assert_eq!(shown, marked, "{query}");
    }
    drop(index);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_japanese_name_with_an_honorific_finds_the_person() {
    let root = indexed(
        "honorific",
        &[
            (
                "chronicle/20260102/desk/100000_300/talents/a.md",
                "田中と会議の予定",
            ),
            (
                "chronicle/20260102/desk/110000_300/talents/b.md",
                "佐藤花子が来た",
            ),
            (
                "chronicle/20260102/desk/120000_300/talents/c.md",
                "김민수 대리가 왔다",
            ),
            (
                "chronicle/20260102/desk/130000_300/talents/d.md",
                "奥の部屋を片付けた",
            ),
        ],
    );
    for (query, count) in [
        ("田中さん", 1),
        ("田中様", 1),
        ("田中 さん", 1),
        ("佐藤花子さん", 1),
        ("김민수 씨", 1),
        ("\"田中さん\"", 0),
        ("奥さん", 0),
    ] {
        let request = SearchRequest {
            relax: false,
            ..SearchRequest::new(query, Order::Relevance)
        };
        let results = search(&root, &request, reference_date()).unwrap().results;
        assert_eq!(results.len(), count, "{query}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_marked_vietnamese_word_finds_unmarked_text_and_not_other_languages() {
    let root = indexed(
        "vietnamese-retries",
        &[
            (
                "chronicle/20260102/desk/100000_300/talents/a.md",
                "Nguyen Van Duc called",
            ),
            (
                "chronicle/20260102/desk/110000_300/talents/b.md",
                "there is no more time than that",
            ),
            (
                "chronicle/20260102/desk/120000_300/talents/c.md",
                "the domain was renewed",
            ),
            (
                "chronicle/20260102/desk/130000_300/talents/d.md",
                "రమ్యకృష్ణ వచ్చింది",
            ),
        ],
    );
    assert_eq!(found(&root, "about Nguyễn"), ["Nguyen Van Duc called"]);
    assert_eq!(found(&root, "Nguyễn Trần"), ["Nguyen Van Duc called"]);
    assert_eq!(found(&root, "trả nợ"), [""; 0]);
    assert_eq!(found(&root, "thần linh"), [""; 0]);
    // Two letters and two marks aren't a word long enough to begin others.
    assert_eq!(found(&root, "th??"), [""; 0]);
    assert_eq!(found(&root, "do??"), [""; 0]);
    // Four characters of Telugu are.
    assert_eq!(found(&root, "రమ్య"), ["రమ్యకృష్ణ వచ్చింది"]);
    assert_eq!(found(&root, "call"), ["Nguyen Van Duc called"]);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn an_ordinary_activity_that_answers_the_search_leaves_nothing_withheld() {
    use std::sync::Arc;

    let (root, connection) = seeded_root("withheld-ordinary-activity");
    let body = "20260102/body.md";
    let activities = "facets/work/activities/20260102.jsonl";
    let file = root.join(activities);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        "{\"id\":\"a1\",\"source\":\"observed\",\"activity\":\"meeting\"}\n",
    )
    .unwrap();
    insert(
        &connection,
        "copper reading",
        body,
        "20260102",
        "",
        "body",
        "",
        0,
    );
    insert(
        &connection,
        "copper kettle",
        activities,
        "20260102",
        "work",
        "activity",
        "",
        0,
    );
    let names = "20260102/desk/100000_60/talents/possible_names.json";
    insert(
        &connection,
        "possible name: copper lantern",
        names,
        "20260102",
        "",
        "possible_names",
        "desk",
        0,
    );
    for path in [body, names] {
        seed_classification(&connection, path, "transcripts", "journal_wide", &[]);
    }
    seed_classification(
        &connection,
        activities,
        "facets",
        "facet_owned",
        &["facet-work"],
    );
    finish_classification(&connection);
    drop(connection);
    let boundary = connection_boundary(
        &["Transcripts", "Facets", "Body"],
        ConnectionScope::WholeJournal,
    );
    for ready in [1, 0] {
        Connection::open(db_path(&root))
            .unwrap()
            .execute("UPDATE chunk_source_keys SET ready = ?1", [ready])
            .unwrap();
        let withheld = |query: &str, names: bool| {
            crate::connection_search_withheld_body(
                &root,
                &boundary,
                &ConnectionSearchRequest {
                    query: query.to_owned(),
                    limit: 5,
                    relax: true,
                    ..ConnectionSearchRequest::default()
                },
                reference_date(),
                Arc::new(|_: &str, _: i64, _: &str| true),
                Some(Arc::new(move |_: &str, _: i64, _: &str| names)),
                None,
            )
            .unwrap()
        };
        // The activity holds both words, so nothing is relaxed onto the body.
        assert!(!withheld("copper kettle", true), "keys ready: {ready}");
        assert!(withheld("copper reading", true), "keys ready: {ready}");
        // A possible name answers a search only while it still holds.
        assert!(!withheld("copper lantern", true), "keys ready: {ready}");
        assert!(withheld("copper lantern", false), "keys ready: {ready}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_two_script_entry_is_found_by_either_while_entries_are_read_again() {
    let root = indexed(
        "two-scripts",
        &[
            (
                "chronicle/20260102/desk/100000_300/talents/a.md",
                "पुणे में బ్యాంకు meeting",
            ),
            (
                "chronicle/20260102/desk/110000_300/talents/b.md",
                "预算 meeting బ్యాంకు",
            ),
        ],
    );
    // As an index left by the version before Telugu was added: every entry
    // still has its other script's words, and is to be read again.
    let connection = Connection::open(db_path(&root)).unwrap();
    connection
        .execute_batch("UPDATE word_search_state SET cursor=9223372036854775807;")
        .unwrap();
    let projected: Vec<(i64, String)> = connection
        .prepare("SELECT rowid, content FROM word_chunks")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(projected.len(), 2);
    let telugu = solstone_core_indexer_store::word_search::project_expression("\"బ్యాంకు\"");
    let telugu = telugu.trim_matches(['"', ' ']);
    for (rowid, content) in projected {
        assert!(content.contains(telugu), "{content}");
        connection
            .execute(
                "INSERT OR REPLACE INTO word_chunks(rowid, content) VALUES (?1, ?2)",
                params![rowid, content.replace(telugu, "బ య క")],
            )
            .unwrap();
    }
    drop(connection);
    for (query, count) in [
        ("బ్యాంకు", 2),
        ("पुणे", 1),
        ("预算", 1),
        ("meeting బ్యాంకు", 2),
        ("meeting NOT 预算", 1),
        // Neither index alone can say that the first entry lacks the word.
        ("బ్యాంకు NOT 预算", 0),
    ] {
        for order in [Order::Relevance, Order::Recency] {
            let request = SearchRequest {
                relax: false,
                ..SearchRequest::new(query, order)
            };
            let found = search(&root, &request, reference_date()).unwrap().results;
            assert_eq!(found.len(), count, "{query} {order:?}");
        }
        let counts = search_counts(
            &root,
            &SearchRequest {
                relax: false,
                ..SearchRequest::new(query, Order::Relevance)
            },
            reference_date(),
        )
        .unwrap();
        assert_eq!(counts.total, count as u64, "{query}");
    }
    fs::remove_dir_all(root).unwrap();
}
