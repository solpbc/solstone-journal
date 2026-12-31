// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use rusqlite::{Connection, params};
use serde::Serialize;
use solstone_core_indexer_store::db::{db_path, open_index};

use crate::edges::EVIDENCE_ORDER_SQL;
use crate::test_support::reserve_temp_path;
use crate::{
    EdgeAliases, EdgeEvidenceRequest, EdgeEvidenceResponse, EdgeFilters, EdgeQueryError,
    EntityTypeLookup, NETWORK_EVIDENCE_LIMIT_MAX, NETWORK_NEIGHBOR_LIMIT_MAX, NetworkNeighbor,
    NetworkOverviewRequest, NetworkOverviewResponse, NetworkRequest, NetworkResponse,
    network_bound_detail, open_edges_reader,
};

// The pre-alias tests read the index as stored.
fn load_entity_network(
    journal: &std::path::Path,
    entity_id: &str,
    request: &NetworkRequest,
    principal_id: Option<&str>,
    attendance_kinds: &[&str],
) -> Result<NetworkResponse, EdgeQueryError> {
    crate::load_entity_network(
        journal,
        entity_id,
        request,
        principal_id,
        attendance_kinds,
        &EdgeAliases::default(),
    )
}
fn load_edge_evidence(
    journal: &std::path::Path,
    entity_id: &str,
    peer_id: &str,
    request: &EdgeEvidenceRequest,
) -> Result<EdgeEvidenceResponse, EdgeQueryError> {
    crate::load_edge_evidence(
        journal,
        entity_id,
        peer_id,
        request,
        ATTENDANCE,
        &EdgeAliases::default(),
    )
}
fn load_network_overview(
    journal: &std::path::Path,
    request: &NetworkOverviewRequest,
    attendance_kinds: &[&str],
    entity_type_lookup: &EntityTypeLookup<'_>,
) -> Result<NetworkOverviewResponse, EdgeQueryError> {
    crate::load_network_overview(
        journal,
        request,
        attendance_kinds,
        entity_type_lookup,
        &EdgeAliases::default(),
    )
}

const ATTENDANCE: &[&str] = &["attended-with", "co-present", "scheduled-with"];

#[derive(Clone)]
struct SeedEdge<'a> {
    src: &'a str,
    dst: &'a str,
    kind: &'a str,
    directed: i64,
    day: Option<&'a str>,
    src_name: Option<&'a str>,
    dst_name: Option<&'a str>,
    facet: &'a str,
    path: &'a str,
    anchor: Option<&'a str>,
    ts: Option<i64>,
    weight: i64,
}

impl<'a> SeedEdge<'a> {
    fn new(src: &'a str, dst: &'a str, kind: &'a str, day: Option<&'a str>, path: &'a str) -> Self {
        Self {
            src,
            dst,
            kind,
            directed: 0,
            day,
            src_name: None,
            dst_name: None,
            facet: "work",
            path,
            anchor: None,
            ts: Some(1),
            weight: 1,
        }
    }
}

fn root(name: &str) -> PathBuf {
    reserve_temp_path(&format!("solstone-edge-query-{name}"))
}

fn seed(name: &str, rows: &[SeedEdge<'_>]) -> PathBuf {
    let root = root(name);
    let connection = open_index(&root).expect("seed native schema");
    insert_all(&connection, rows);
    drop(connection);
    root
}

fn insert_all(connection: &Connection, rows: &[SeedEdge<'_>]) {
    for row in rows {
        connection.execute(
            "INSERT INTO edges(src,dst,kind,directed,src_name,dst_name,day,facet,source,path,anchor,label,ts,weight) VALUES(?,?,?,?,?,?,?,?, 'test',?,?,?, ?, ?)",
            params![row.src, row.dst, row.kind, row.directed, row.src_name, row.dst_name, row.day, row.facet, row.path, row.anchor, row.path, row.ts, row.weight],
        ).expect("seed edge");
    }
}

fn cleanup(root: PathBuf) {
    fs::remove_dir_all(root).expect("remove temporary journal");
}
fn json_keys(value: &impl Serialize) -> BTreeSet<String> {
    serde_json::to_value(value)
        .unwrap()
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect()
}
fn default_network(reference_day: &str) -> NetworkRequest {
    NetworkRequest {
        reference_day: Some(reference_day.to_string()),
        ..NetworkRequest::default()
    }
}
fn default_overview(reference_day: &str) -> NetworkOverviewRequest {
    NetworkOverviewRequest {
        reference_day: Some(reference_day.to_string()),
        ..NetworkOverviewRequest::default()
    }
}

#[test]
fn network_has_exact_shape_undated_rows_and_truncation() {
    let mut alpha_dated = SeedEdge::new("self", "alpha", "works-with", Some("20260501"), "a");
    alpha_dated.dst_name = Some("Alpha");
    alpha_dated.weight = 2;
    let mut alpha_undated = SeedEdge::new("self", "alpha", "works-with", None, "a-undated");
    alpha_undated.dst_name = Some("Alpha");
    let mut beta = SeedEdge::new("self", "beta", "attended-with", None, "b");
    beta.dst_name = Some("Beta");
    let gamma = SeedEdge::new("self", "gamma", "mentioned", Some("20260502"), "c");
    let root = seed("network-shape", &[alpha_dated, alpha_undated, beta, gamma]);
    let mut request = default_network("20260530");
    request.limit = 1;
    request.evidence_limit = 1;
    let response = load_entity_network(&root, "self", &request, None, ATTENDANCE).unwrap();
    assert_eq!(
        json_keys(&response),
        BTreeSet::from(
            [
                "entity_id",
                "evidence_class_totals",
                "evidence_limit",
                "filters",
                "limit",
                "neighbors",
                "reference_day",
                "total_neighbors"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(
        json_keys(&response.filters),
        BTreeSet::from(
            ["day_from", "day_to", "facet", "include_principal", "kinds"].map(str::to_string)
        )
    );
    assert_eq!(response.total_neighbors, 3);
    assert_eq!(response.neighbors.len(), 1);
    let neighbor = &response.neighbors[0];
    assert_eq!(neighbor.entity_id, "alpha");
    assert_eq!(neighbor.count, 2);
    let dated_decay = (-(29.0_f64) * std::f64::consts::LN_2 / 90.0).exp();
    assert!((neighbor.score - (8.0 * dated_decay + 4.0)).abs() < 1e-12);
    assert_eq!(
        json_keys(neighbor),
        BTreeSet::from(
            [
                "count",
                "directed",
                "entity_id",
                "evidence",
                "evidence_class",
                "first_seen",
                "kinds",
                "last_seen",
                "name",
                "score"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(
        json_keys(&neighbor.directed),
        BTreeSet::from(["in", "out"].map(str::to_string))
    );
    assert_eq!(
        json_keys(neighbor.kinds.values().next().unwrap()),
        BTreeSet::from(["count", "weighted"].map(str::to_string))
    );
    cleanup(root);
}

#[test]
fn history_has_exact_shape_boolean_direction_and_leaves_out_future_rows() {
    let mut old = SeedEdge::new("a", "b", "mentioned", Some("20260501"), "same");
    old.directed = 1;
    old.ts = Some(1);
    old.anchor = Some("z");
    let mut future = SeedEdge::new("b", "a", "mentioned", Some("20990101"), "future");
    future.directed = 1;
    future.ts = Some(2);
    let root = seed("history-shape", &[old, future]);
    let response = load_edge_evidence(&root, "a", "b", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(
        json_keys(&response),
        BTreeSet::from(
            [
                "entity_id",
                "evidence",
                "evidence_class",
                "filters",
                "limit",
                "offset",
                "peer_id",
                "peer_name",
                "total"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(
        json_keys(&response.filters),
        BTreeSet::from(["day_from", "day_to", "facet", "kinds"].map(str::to_string))
    );
    assert_eq!(response.total, 1);
    assert_eq!(response.evidence[0].day.as_deref(), Some("20260501"));
    assert!(response.evidence[0].directed);
    assert_eq!(
        json_keys(&response.evidence[0]),
        BTreeSet::from(
            [
                "anchor", "day", "directed", "dst", "dst_name", "facet", "kind", "label", "path",
                "source", "src", "src_name", "ts", "weight"
            ]
            .map(str::to_string)
        )
    );
    let network =
        load_entity_network(&root, "a", &default_network("20260530"), None, ATTENDANCE).unwrap();
    let neighbor = network
        .neighbors
        .iter()
        .find(|item| item.entity_id == "b")
        .unwrap();
    assert_eq!(neighbor.evidence.len(), 1);
    assert_eq!(neighbor.evidence[0].day.as_deref(), Some("20260501"));
    cleanup(root);
}

#[test]
fn evidence_order_is_reference_chain_and_rowid_breaks_full_ties() {
    assert_eq!(
        EVIDENCE_ORDER_SQL,
        "ORDER BY day IS NULL ASC, day DESC,\n         ts IS NULL ASC, ts DESC,\n         path ASC, anchor IS NULL ASC, anchor ASC, rowid ASC"
    );
    let first = SeedEdge::new("a", "b", "works-with", Some("20260501"), "same");
    let second = SeedEdge::new("a", "b", "attended-with", Some("20260501"), "same");
    let root = seed("evidence-order", &[first, second]);
    let response = load_edge_evidence(&root, "a", "b", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(
        response
            .evidence
            .iter()
            .map(|row| row.kind.as_str())
            .collect::<Vec<_>>(),
        vec!["works-with", "attended-with"]
    );
    cleanup(root);
}

#[test]
fn overview_has_exact_shape_counts_self_edge_once_and_uses_best_effort_types() {
    let mut self_edge = SeedEdge::new("a", "a", "works-with", Some("20260501"), "self");
    self_edge.src_name = Some("Alice");
    let mut peer = SeedEdge::new("a", "b", "attended-with", Some("20260502"), "peer");
    peer.dst_name = Some("Bob");
    let root = seed("overview-shape", &[self_edge, peer]);
    let response = load_network_overview(&root, &default_overview("20260530"), ATTENDANCE, &|id| {
        (id == "a").then(|| "person".to_string())
    })
    .unwrap();
    assert_eq!(
        json_keys(&response),
        BTreeSet::from(
            [
                "entities",
                "filters",
                "kinds",
                "limit",
                "reference_day",
                "totals"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(
        json_keys(&response.filters),
        BTreeSet::from(["day_from", "day_to", "facet", "kinds"].map(str::to_string))
    );
    assert_eq!(response.totals.edges, 2);
    assert_eq!(response.totals.entities, 2);
    let a = response
        .entities
        .iter()
        .find(|item| item.entity_id == "a")
        .unwrap();
    assert_eq!(a.count, 2);
    assert_eq!(a.r#type.as_deref(), Some("person"));
    let b = response
        .entities
        .iter()
        .find(|item| item.entity_id == "b")
        .unwrap();
    assert!(b.r#type.is_none());
    assert_eq!(
        json_keys(a),
        BTreeSet::from(
            [
                "count",
                "entity_id",
                "evidence_class",
                "first_seen",
                "kinds",
                "last_seen",
                "name",
                "score",
                "type"
            ]
            .map(str::to_string)
        )
    );
    cleanup(root);
}

#[test]
fn overview_truncation_keeps_totals_and_highest_scoring_entity() {
    let root = seed(
        "overview-truncation",
        &[
            SeedEdge::new("a", "b", "works-with", Some("20260501"), "high"),
            SeedEdge::new("a", "c", "mentioned", Some("20260501"), "low"),
        ],
    );
    let mut request = default_overview("20260530");
    request.limit = 1;
    let response = load_network_overview(&root, &request, ATTENDANCE, &|_| None).unwrap();
    assert_eq!(response.entities.len(), 1);
    assert_eq!(response.totals.entities, 3);
    assert_eq!(response.entities[0].entity_id, "a");
    cleanup(root);
}

#[test]
fn network_orders_equal_scores_by_entity_id() {
    let root = seed(
        "network-tiebreak",
        &[
            SeedEdge::new("self", "zeta", "works-with", Some("20260501"), "z"),
            SeedEdge::new("self", "alpha", "works-with", Some("20260501"), "a"),
        ],
    );
    let response = load_entity_network(
        &root,
        "self",
        &default_network("20260530"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    assert_eq!(
        response
            .neighbors
            .iter()
            .map(|item| item.entity_id.as_str())
            .collect::<Vec<_>>(),
        vec!["alpha", "zeta"]
    );
    cleanup(root);
}

#[test]
fn network_principal_and_self_guards_match_reference() {
    let root = seed(
        "principal",
        &[
            SeedEdge::new("subject", "principal", "works-with", Some("20260501"), "p"),
            SeedEdge::new("subject", "subject", "works-with", Some("20260502"), "self"),
        ],
    );
    let hidden = load_entity_network(
        &root,
        "subject",
        &default_network("20260530"),
        Some("principal"),
        ATTENDANCE,
    )
    .unwrap();
    assert!(hidden.neighbors.is_empty());
    let mut request = default_network("20260530");
    request.include_principal = true;
    let shown =
        load_entity_network(&root, "subject", &request, Some("principal"), ATTENDANCE).unwrap();
    assert_eq!(
        shown
            .neighbors
            .iter()
            .map(|item| item.entity_id.as_str())
            .collect::<Vec<_>>(),
        vec!["principal"]
    );
    cleanup(root);
}

#[test]
fn network_treats_an_empty_principal_id_as_absent() {
    let root = seed(
        "empty-principal",
        &[SeedEdge::new(
            "subject",
            "",
            "works-with",
            Some("20260501"),
            "empty-peer",
        )],
    );
    let response = load_entity_network(
        &root,
        "subject",
        &default_network("20260530"),
        Some(""),
        ATTENDANCE,
    )
    .unwrap();
    assert_eq!(
        response
            .neighbors
            .iter()
            .map(|item| item.entity_id.as_str())
            .collect::<Vec<_>>(),
        vec![""]
    );
    cleanup(root);
}

#[test]
fn evidence_class_and_future_ranking_cap_match_reference() {
    let root = seed(
        "classes",
        &[
            SeedEdge::new("self", "att", "attended-with", Some("20260501"), "a"),
            SeedEdge::new("self", "mixed", "attended-with", Some("20260501"), "b"),
            SeedEdge::new("self", "mixed", "works-with", Some("20260501"), "c"),
            SeedEdge::new("self", "sem", "works-with", Some("20260501"), "semantic"),
            SeedEdge::new("self", "future", "works-with", Some("20270101"), "d"),
        ],
    );
    let response = load_entity_network(
        &root,
        "self",
        &default_network("20260530"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    let classes = response
        .neighbors
        .iter()
        .map(|item| (item.entity_id.as_str(), item.evidence_class.as_str()))
        .collect::<Vec<_>>();
    assert!(classes.contains(&("att", "attendance")));
    assert!(classes.contains(&("mixed", "mixed")));
    assert!(classes.contains(&("sem", "semantic")));
    assert!(!classes.iter().any(|(id, _)| *id == "future"));
    cleanup(root);
}

#[test]
fn no_connection_dated_after_today_is_read_whatever_day_is_asked_for() {
    let root = seed(
        "after-today",
        &[
            SeedEdge::new("self", "past", "attended-with", Some("20260501"), "a"),
            SeedEdge::new("self", "undated", "works-with", None, "b"),
            SeedEdge::new("self", "later", "scheduled-with", Some("20990101"), "c"),
            SeedEdge::new("past", "later", "scheduled-with", Some("20990101"), "d"),
        ],
    );
    // Even a caller whose reference day is in the future.
    let response = load_entity_network(
        &root,
        "self",
        &default_network("20991231"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    let ids = response
        .neighbors
        .iter()
        .map(|item| item.entity_id.as_str())
        .collect::<BTreeSet<_>>();
    assert_eq!(ids, BTreeSet::from(["past", "undated"]));
    let history =
        load_edge_evidence(&root, "self", "later", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(history.total, 0);
    assert!(history.evidence.is_empty());
    let overview =
        load_network_overview(&root, &default_overview("20991231"), ATTENDANCE, &|_| None).unwrap();
    assert!(
        !overview
            .entities
            .iter()
            .any(|item| item.entity_id == "later"),
        "{:?}",
        overview.entities
    );
    cleanup(root);
}

#[test]
fn evidence_class_scheduled_only_is_scheduled() {
    let root = seed(
        "scheduled_classes",
        &[
            SeedEdge::new("self", "sch", "scheduled-with", Some("20260501"), "p_sch"),
            SeedEdge::new("self", "att", "attended-with", Some("20260501"), "p_att"),
            SeedEdge::new("self", "co_sch", "co-present", Some("20260501"), "p_co"),
            SeedEdge::new(
                "self",
                "co_sch",
                "scheduled-with",
                Some("20260501"),
                "p_co_sch",
            ),
            SeedEdge::new("self", "sem", "works-with", Some("20260501"), "p_sem"),
            SeedEdge::new(
                "self",
                "sch_sem",
                "scheduled-with",
                Some("20260501"),
                "p_sch_sem1",
            ),
            SeedEdge::new(
                "self",
                "sch_sem",
                "mentioned",
                Some("20260501"),
                "p_sch_sem2",
            ),
            SeedEdge::new(
                "self",
                "att_sem",
                "attended-with",
                Some("20260501"),
                "p_att_sem1",
            ),
            SeedEdge::new(
                "self",
                "att_sem",
                "works-with",
                Some("20260501"),
                "p_att_sem2",
            ),
        ],
    );
    let response = load_entity_network(
        &root,
        "self",
        &default_network("20260530"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    fn class_of<'a>(id: &str, neighbors: &'a [NetworkNeighbor]) -> Option<&'a str> {
        neighbors
            .iter()
            .find(|n| n.entity_id == id)
            .map(|n| n.evidence_class.as_str())
    }
    assert_eq!(class_of("sch", &response.neighbors), Some("scheduled"));
    assert_eq!(class_of("att", &response.neighbors), Some("attendance"));
    assert_eq!(class_of("co_sch", &response.neighbors), Some("attendance"));
    assert_eq!(class_of("sem", &response.neighbors), Some("semantic"));
    assert_eq!(class_of("sch_sem", &response.neighbors), Some("mixed"));
    assert_eq!(class_of("att_sem", &response.neighbors), Some("mixed"));

    let shorter_attendance: &[&str] = &["attended-with", "co-present"];
    let response_shorter = load_entity_network(
        &root,
        "self",
        &default_network("20260530"),
        None,
        shorter_attendance,
    )
    .unwrap();
    assert_eq!(
        class_of("sch", &response_shorter.neighbors),
        Some("scheduled")
    );
    assert_eq!(
        class_of("co_sch", &response_shorter.neighbors),
        Some("attendance")
    );
    assert_eq!(
        class_of("sch_sem", &response_shorter.neighbors),
        Some("mixed")
    );
    assert_eq!(
        class_of("sem", &response_shorter.neighbors),
        Some("semantic")
    );
    assert_eq!(
        class_of("att", &response_shorter.neighbors),
        Some("attendance")
    );

    cleanup(root);
}

#[test]
fn sharing_moments_with_a_place_is_coming_up_never_attendance() {
    let root = seed(
        "place_classes",
        &[
            SeedEdge::new("me", "rome", "co-present", Some("20260501"), "p_1"),
            SeedEdge::new("me", "ada", "co-present", Some("20260501"), "p_2"),
            SeedEdge::new("me", "paris", "co-present", Some("20260501"), "p_3"),
            SeedEdge::new("me", "paris", "mentioned", Some("20260501"), "p_4"),
            SeedEdge::new("ada", "rome", "co-present", Some("20260501"), "p_5"),
            SeedEdge::new("bo", "rome", "co-present", Some("20260501"), "p_7"),
            // A row stored under the id a merge folded into a place.
            SeedEdge::new("me", "roma", "co-present", Some("20260502"), "p_6"),
        ],
    );
    let mut aliases = EdgeAliases::default();
    aliases.insert("roma", "rome", None);
    aliases.set_places(["rome".to_owned(), "paris".to_owned()]);
    let network = |id: &str, request: &NetworkRequest| {
        crate::load_entity_network(&root, id, request, None, ATTENDANCE, &aliases).unwrap()
    };
    let read = |response: &NetworkResponse| {
        response
            .neighbors
            .iter()
            .map(|row| {
                (
                    row.entity_id.clone(),
                    (row.evidence_class.clone(), row.with_place),
                )
            })
            .collect::<BTreeMap<_, _>>()
    };
    let said = |class: &str, with_place: bool| (class.to_owned(), with_place);

    // Whichever of the two is the place.
    let mine = network("me", &default_network("20260530"));
    assert_eq!(
        read(&mine),
        BTreeMap::from([
            ("ada".to_owned(), said("attendance", false)),
            ("paris".to_owned(), said("mixed", true)),
            ("rome".to_owned(), said("came-up", true)),
        ])
    );
    assert_eq!(mine.evidence_class_totals["came-up"], 1);
    let of_rome = network("rome", &default_network("20260530"));
    assert_eq!(
        read(&of_rome),
        BTreeMap::from([
            ("ada".to_owned(), said("came-up", true)),
            ("bo".to_owned(), said("came-up", true)),
            ("me".to_owned(), said("came-up", true)),
        ])
    );

    // Leaving them out takes them out of the totals, and spends no room.
    let without = network(
        "me",
        &NetworkRequest {
            leave_out_came_up: true,
            limit: 2,
            ..default_network("20260530")
        },
    );
    assert_eq!(
        read(&without).into_keys().collect::<Vec<_>>(),
        ["ada", "paris"]
    );
    assert_eq!(without.total_neighbors, 2);

    let history = |peer: &str| {
        crate::load_edge_evidence(
            &root,
            "me",
            peer,
            &EdgeEvidenceRequest::default(),
            ATTENDANCE,
            &aliases,
        )
        .unwrap()
    };
    let rome = history("rome");
    assert_eq!(rome.evidence_class.as_deref(), Some("came-up"));
    assert!(rome.with_place);
    assert_eq!(rome.total, 2);
    // A pair with no place in it answers as it always did.
    let ada = serde_json::to_value(history("ada")).unwrap();
    assert_eq!(ada["evidence_class"], "attendance");
    assert!(ada.get("with_place").is_none());

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260530"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let class = |id: &str| {
        overview
            .entities
            .iter()
            .find(|row| row.entity_id == id)
            .map(|row| row.evidence_class.as_str())
    };
    assert_eq!(class("rome"), Some("came-up"));
    assert_eq!(class("ada"), Some("attendance"));
    assert_eq!(
        class("bo"),
        Some("came-up"),
        "beside a place and nobody else"
    );
    cleanup(root);
}

#[test]
fn beside_a_place_someone_gone_or_an_invite_is_still_only_coming_up() {
    let root = seed(
        "place_and_nobody_else",
        &[
            SeedEdge::new("me", "rome", "co-present", Some("20260501"), "p_1"),
            SeedEdge::new("me", "gone", "co-present", Some("20260501"), "p_2"),
            SeedEdge::new("bo", "rome", "co-present", Some("20260501"), "p_3"),
            // An invite says nobody was there.
            SeedEdge::new("bo", "ada", "scheduled-with", Some("20260501"), "p_4"),
            SeedEdge::new("cy", "rome", "co-present", Some("20260501"), "p_5"),
            SeedEdge::new("cy", "ada", "co-present", Some("20260501"), "p_6"),
        ],
    );
    let mut aliases = EdgeAliases::default();
    aliases.set_places(["rome".to_owned()]);
    aliases.set_live_entities(["me", "bo", "cy", "ada", "rome"].map(str::to_owned));
    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260530"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let class = |id: &str| {
        let row = overview.entities.iter().find(|row| row.entity_id == id);
        row.map(|row| row.evidence_class.as_str())
    };
    assert_eq!(class("bo"), Some("came-up"), "a place and an invite");
    assert_eq!(class("cy"), Some("attendance"), "a place and someone");
    assert_eq!(class("me"), Some("came-up"), "a place and someone gone");
    cleanup(root);
}

#[test]
fn history_evidence_class_reads_every_matching_row_not_the_page() {
    let root = seed(
        "history_classes",
        &[
            SeedEdge::new("self", "sch", "scheduled-with", Some("20260501"), "p_sch"),
            // Later day ensures scheduled-with appears on the page ahead of mentioned.
            SeedEdge::new("self", "mixed", "scheduled-with", Some("20260502"), "p_m1"),
            SeedEdge::new("self", "mixed", "mentioned", Some("20260401"), "p_m2"),
            SeedEdge::new("self", "sem", "mentioned", Some("20260501"), "p_sem"),
        ],
    );
    let sch = crate::load_edge_evidence(
        &root,
        "self",
        "sch",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &EdgeAliases::default(),
    )
    .unwrap();
    assert_eq!(sch.evidence_class.as_deref(), Some("scheduled"));

    let mixed_request = EdgeEvidenceRequest {
        limit: 1,
        ..EdgeEvidenceRequest::default()
    };
    let mixed = crate::load_edge_evidence(
        &root,
        "self",
        "mixed",
        &mixed_request,
        ATTENDANCE,
        &EdgeAliases::default(),
    )
    .unwrap();
    assert_eq!(mixed.total, 2);
    assert_eq!(mixed.evidence.len(), 1);
    assert_eq!(mixed.evidence[0].kind, "scheduled-with");
    assert_eq!(mixed.evidence_class.as_deref(), Some("mixed"));

    let sem = crate::load_edge_evidence(
        &root,
        "self",
        "sem",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &EdgeAliases::default(),
    )
    .unwrap();
    assert_eq!(sem.evidence_class.as_deref(), Some("semantic"));

    let empty = crate::load_edge_evidence(
        &root,
        "self",
        "absent",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &EdgeAliases::default(),
    )
    .unwrap();
    assert_eq!(empty.total, 0);
    assert_eq!(empty.evidence_class, None);

    cleanup(root);
}

#[test]
fn filters_and_negative_pagination_are_invalid_before_query() {
    let root = seed(
        "filters",
        &[SeedEdge::new("a", "b", "works-with", Some("20260501"), "x")],
    );
    let invalid_kind = EdgeEvidenceRequest {
        filters: EdgeFilters {
            kinds: Some(vec!["bogus".to_string()]),
            ..EdgeFilters::default()
        },
        ..EdgeEvidenceRequest::default()
    };
    assert!(matches!(
        load_edge_evidence(&root, "a", "b", &invalid_kind),
        Err(EdgeQueryError::InvalidRequestValue { .. })
    ));
    let invalid_limit = EdgeEvidenceRequest {
        limit: -1,
        ..EdgeEvidenceRequest::default()
    };
    match load_edge_evidence(&root, "a", "b", &invalid_limit) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(detail, "limit must be >= 0");
        }
        result => panic!("expected invalid limit, got {result:?}"),
    }
    let invalid_evidence_limit = NetworkRequest {
        evidence_limit: -1,
        ..NetworkRequest::default()
    };
    match load_entity_network(&root, "a", &invalid_evidence_limit, None, ATTENDANCE) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(detail, "evidence_limit must be between 0 and 5");
        }
        result => panic!("expected invalid evidence limit, got {result:?}"),
    }
    let invalid_offset = EdgeEvidenceRequest {
        offset: -1,
        ..EdgeEvidenceRequest::default()
    };
    match load_edge_evidence(&root, "a", "b", &invalid_offset) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(detail, "offset must be >= 0");
        }
        result => panic!("expected invalid offset, got {result:?}"),
    }
    let empty_kinds = EdgeEvidenceRequest {
        filters: EdgeFilters {
            kinds: Some(Vec::new()),
            ..EdgeFilters::default()
        },
        ..EdgeEvidenceRequest::default()
    };
    assert_eq!(
        load_edge_evidence(&root, "a", "b", &empty_kinds)
            .unwrap()
            .total,
        0
    );
    let empty_facet = EdgeEvidenceRequest {
        filters: EdgeFilters {
            facet: Some(String::new()),
            ..EdgeFilters::default()
        },
        ..EdgeEvidenceRequest::default()
    };
    let response = load_edge_evidence(&root, "a", "b", &empty_facet).unwrap();
    assert_eq!(response.filters.facet.as_deref(), Some(""));
    assert_eq!(response.total, 0);
    cleanup(root);
}

#[test]
fn empty_partial_and_absent_indexes_have_distinct_results_without_writes() {
    let empty = seed("empty", &[]);
    let network =
        load_entity_network(&empty, "a", &default_network("20260530"), None, ATTENDANCE).unwrap();
    assert_eq!(
        json_keys(&network),
        BTreeSet::from(
            [
                "entity_id",
                "evidence_class_totals",
                "evidence_limit",
                "filters",
                "limit",
                "neighbors",
                "reference_day",
                "total_neighbors"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(network.total_neighbors, 0);
    assert!(network.neighbors.is_empty());
    let history = load_edge_evidence(&empty, "a", "b", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(
        json_keys(&history),
        BTreeSet::from(
            [
                "entity_id",
                "evidence",
                "evidence_class",
                "filters",
                "limit",
                "offset",
                "peer_id",
                "peer_name",
                "total"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(history.total, 0);
    assert!(history.evidence.is_empty());
    let overview =
        load_network_overview(&empty, &default_overview("20260530"), ATTENDANCE, &|_| None)
            .unwrap();
    assert_eq!(
        json_keys(&overview),
        BTreeSet::from(
            [
                "entities",
                "filters",
                "kinds",
                "limit",
                "reference_day",
                "totals"
            ]
            .map(str::to_string)
        )
    );
    assert_eq!(overview.totals.edges, 0);
    assert_eq!(overview.totals.entities, 0);
    assert!(overview.entities.is_empty());
    cleanup(empty);
    let partial = seed("partial", &[]);
    let conn = Connection::open(db_path(&partial)).unwrap();
    conn.execute("DROP TABLE edges", []).unwrap();
    drop(conn);
    assert!(matches!(
        load_network_overview(&partial, &default_overview("20260530"), ATTENDANCE, &|_| {
            None
        }),
        Err(EdgeQueryError::EdgeIndexUnavailable { .. })
    ));
    let conn = Connection::open(db_path(&partial)).unwrap();
    assert_eq!(
        conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='edges'",
            [],
            |row| row.get::<_, i64>(0)
        )
        .unwrap(),
        0
    );
    drop(conn);
    cleanup(partial);
    let absent = root("absent");
    fs::create_dir_all(&absent).unwrap();
    assert!(matches!(
        open_edges_reader(&absent),
        Err(EdgeQueryError::EdgeIndexUnavailable { .. })
    ));
    assert!(!absent.join("indexer").exists());
    cleanup(absent);
}

#[test]
fn stored_unknown_kind_fails_loudly_as_internal_error() {
    let root = seed("stored-kind", &[]);
    let connection = Connection::open(db_path(&root)).unwrap();
    connection.execute("INSERT INTO edges(src,dst,kind,directed,source,path,weight) VALUES ('a','b','foreign',0,'test','foreign',1)", []).unwrap();
    drop(connection);
    assert!(matches!(
        load_network_overview(&root, &default_overview("20260530"), ATTENDANCE, &|_| None),
        Err(EdgeQueryError::Internal { .. })
    ));
    cleanup(root);
}

#[test]
fn stored_decode_failures_are_internal_not_index_unavailable() {
    let root = seed("decode-failure", &[]);
    let connection = Connection::open(db_path(&root)).unwrap();
    connection
        .execute(
            "INSERT INTO edges(src,dst,kind,directed,source,path,weight) VALUES ('a','b','works-with',X'FF','test','bad-directed',1)",
            [],
        )
        .unwrap();
    drop(connection);
    assert!(matches!(
        load_edge_evidence(&root, "a", "b", &EdgeEvidenceRequest::default()),
        Err(EdgeQueryError::Internal { .. })
    ));
    cleanup(root);
}

#[test]
fn peer_and_endpoint_names_choose_first_nonnull_evidence_order() {
    let mut older = SeedEdge::new("a", "b", "works-with", Some("20260501"), "old");
    older.dst_name = Some("Old");
    let mut newer = SeedEdge::new("a", "b", "works-with", Some("20260502"), "new");
    newer.dst_name = None;
    let root = seed("names", &[older, newer]);
    let history = load_edge_evidence(&root, "a", "b", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(history.peer_name.as_deref(), Some("Old"));
    let overview =
        load_network_overview(&root, &default_overview("20260530"), ATTENDANCE, &|_| None).unwrap();
    assert_eq!(
        overview
            .entities
            .iter()
            .find(|item| item.entity_id == "b")
            .unwrap()
            .name
            .as_deref(),
        Some("Old")
    );
    cleanup(root);
}

#[test]
fn overview_type_lookup_skips_unsafe_entity_component() {
    let root = seed(
        "unsafe-type",
        &[SeedEdge::new(
            "safe",
            "../unsafe",
            "works-with",
            Some("20260501"),
            "unsafe",
        )],
    );
    let calls = std::cell::RefCell::new(Vec::new());
    let response = load_network_overview(&root, &default_overview("20260530"), ATTENDANCE, &|id| {
        calls.borrow_mut().push(id.to_string());
        Some("person".to_string())
    })
    .unwrap();
    let calls = calls.into_inner();
    assert!(calls.contains(&"safe".to_string()));
    assert!(!calls.contains(&"../unsafe".to_string()));
    assert!(
        response
            .entities
            .iter()
            .find(|item| item.entity_id == "../unsafe")
            .unwrap()
            .r#type
            .is_none()
    );
    cleanup(root);
}

#[test]
fn reference_day_defaults_to_owner_zone_time() {
    let root = seed("owner-zone-day", &[]);
    let response = load_network_overview(
        &root,
        &NetworkOverviewRequest::default(),
        ATTENDANCE,
        &|_| None,
    )
    .unwrap();
    let zone = solstone_core_journal_config::owner_zone(&root);
    assert_eq!(
        response.reference_day,
        jiff::Timestamp::now()
            .to_zoned_datetime(zone)
            .strftime("%Y%m%d")
            .to_string()
    );
    cleanup(root);
}

#[test]
fn reader_opens_real_schema_without_creating_a_second_database() {
    let root = seed("reader", &[]);
    assert!(db_path(&root).is_file());
    let connection = open_edges_reader(&root).unwrap();
    assert_eq!(
        connection
            .query_row("PRAGMA query_only", [], |row| row.get::<_, i64>(0))
            .unwrap(),
        1
    );
    drop(connection);
    cleanup(root);
}

#[test]
fn network_limits_reject_before_the_index_is_opened() {
    let root = root("network-limits-reject");
    fs::create_dir(&root).expect("create dir");

    let invalid_limit_neg = NetworkRequest {
        limit: -1,
        ..NetworkRequest::default()
    };
    match load_entity_network(&root, "a", &invalid_limit_neg, None, ATTENDANCE) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(
                detail,
                network_bound_detail("limit", NETWORK_NEIGHBOR_LIMIT_MAX)
            );
            assert_eq!(detail, "limit must be between 0 and 100");
        }
        result => panic!("expected invalid limit, got {result:?}"),
    }

    let invalid_limit_high = NetworkRequest {
        limit: 101,
        ..NetworkRequest::default()
    };
    match load_entity_network(&root, "a", &invalid_limit_high, None, ATTENDANCE) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(
                detail,
                network_bound_detail("limit", NETWORK_NEIGHBOR_LIMIT_MAX)
            );
            assert_eq!(detail, "limit must be between 0 and 100");
        }
        result => panic!("expected invalid limit, got {result:?}"),
    }

    let invalid_ev_neg = NetworkRequest {
        evidence_limit: -1,
        ..NetworkRequest::default()
    };
    match load_entity_network(&root, "a", &invalid_ev_neg, None, ATTENDANCE) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(
                detail,
                network_bound_detail("evidence_limit", NETWORK_EVIDENCE_LIMIT_MAX)
            );
            assert_eq!(detail, "evidence_limit must be between 0 and 5");
        }
        result => panic!("expected invalid evidence_limit, got {result:?}"),
    }

    let invalid_ev_high = NetworkRequest {
        evidence_limit: 6,
        ..NetworkRequest::default()
    };
    match load_entity_network(&root, "a", &invalid_ev_high, None, ATTENDANCE) {
        Err(EdgeQueryError::InvalidRequestValue { detail }) => {
            assert_eq!(
                detail,
                network_bound_detail("evidence_limit", NETWORK_EVIDENCE_LIMIT_MAX)
            );
            assert_eq!(detail, "evidence_limit must be between 0 and 5");
        }
        result => panic!("expected invalid evidence_limit, got {result:?}"),
    }

    // Inclusive ends pass validation and attempt to open the index, failing with EdgeIndexUnavailable
    for limit in [0, 100] {
        let req = NetworkRequest {
            limit,
            ..NetworkRequest::default()
        };
        assert!(matches!(
            load_entity_network(&root, "a", &req, None, ATTENDANCE),
            Err(EdgeQueryError::EdgeIndexUnavailable { .. })
        ));
    }
    for evidence_limit in [0, 5] {
        let req = NetworkRequest {
            evidence_limit,
            ..NetworkRequest::default()
        };
        assert!(matches!(
            load_entity_network(&root, "a", &req, None, ATTENDANCE),
            Err(EdgeQueryError::EdgeIndexUnavailable { .. })
        ));
    }

    assert!(!solstone_core_indexer_store::db::db_path(&root).exists());
    cleanup(root);
}

#[test]
fn network_preview_caps_high_degree_and_zero_limit() {
    let ids: Vec<String> = (0..=100).map(|n| format!("p{n:03}")).collect();
    let mut rows: Vec<SeedEdge<'_>> = ids
        .iter()
        .map(|id| SeedEdge::new("self", id, "works-with", None, "p"))
        .collect();
    let mut prin = SeedEdge::new("self", "prin", "works-with", None, "prin");
    prin.weight = 100;
    rows.push(prin);

    rows.push(SeedEdge::new("self", "seen", "attended-with", None, "seen"));

    let mut future = SeedEdge::new("self", "future", "works-with", Some("20270101"), "future");
    future.weight = 100;
    rows.push(future);

    let root = seed("network-high-degree", &rows);

    let req = NetworkRequest {
        limit: 100,
        evidence_limit: 1,
        include_principal: false,
        reference_day: Some("20260530".to_string()),
        ..NetworkRequest::default()
    };
    let response = load_entity_network(&root, "self", &req, Some("prin"), ATTENDANCE).unwrap();
    assert_eq!(response.total_neighbors, 102);
    assert_eq!(response.neighbors.len(), 100);
    for n in 0..100 {
        assert_eq!(response.neighbors[n].entity_id, format!("p{n:03}"));
    }
    assert!(!response.neighbors.iter().any(|n| n.entity_id == "prin"));
    assert!(!response.neighbors.iter().any(|n| n.entity_id == "future"));
    assert_eq!(response.neighbors[0].score, response.neighbors[99].score);

    let zero_req = NetworkRequest {
        limit: 0,
        evidence_limit: 0,
        include_principal: false,
        reference_day: Some("20260530".to_string()),
        ..NetworkRequest::default()
    };
    let zero_resp =
        load_entity_network(&root, "self", &zero_req, Some("prin"), ATTENDANCE).unwrap();
    assert!(zero_resp.neighbors.is_empty());
    assert_eq!(zero_resp.total_neighbors, 102);
    // Every neighbor is counted in its class, returned or not.
    assert_eq!(
        zero_resp.evidence_class_totals,
        BTreeMap::from([("attendance".to_string(), 1), ("semantic".to_string(), 101)])
    );

    cleanup(root);
}

#[test]
fn network_preview_rank_filters_and_evidence_follow_the_request() {
    // 1. Multi-group score beats a heavier single group.
    {
        let root = seed(
            "score-groups",
            &[
                SeedEdge::new("self", "summed", "works-with", Some("20260530"), "s1"),
                SeedEdge::new("self", "summed", "works-with", Some("20260501"), "s2"),
                SeedEdge::new("self", "heavy", "works-with", Some("20260530"), "h1"),
            ],
        );
        let req = NetworkRequest {
            limit: 1,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp = load_entity_network(&root, "self", &req, None, ATTENDANCE).unwrap();
        assert_eq!(resp.total_neighbors, 2);
        assert_eq!(resp.neighbors.len(), 1);
        let n = &resp.neighbors[0];
        assert_eq!(n.entity_id, "summed");
        assert_eq!(n.first_seen.as_deref(), Some("20260501"));
        assert_eq!(n.last_seen.as_deref(), Some("20260530"));
        let expected_score = 4.0 + 4.0 * (-29.0 * std::f64::consts::LN_2 / 90.0).exp();
        assert!((n.score - expected_score).abs() < 1e-12);
        cleanup(root);
    }

    // 2. Principal toggle.
    {
        let mut prin_edge = SeedEdge::new("self", "prin", "works-with", Some("20260530"), "p");
        prin_edge.weight = 10;
        let root = seed(
            "principal-toggle",
            &[
                prin_edge,
                SeedEdge::new("self", "alpha", "works-with", Some("20260530"), "a"),
                SeedEdge::new("self", "beta", "mentioned", Some("20260530"), "b"),
            ],
        );
        let req_excl = NetworkRequest {
            limit: 1,
            include_principal: false,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp_excl =
            load_entity_network(&root, "self", &req_excl, Some("prin"), ATTENDANCE).unwrap();
        assert_eq!(resp_excl.total_neighbors, 2);
        assert_eq!(resp_excl.neighbors.len(), 1);
        assert_eq!(resp_excl.neighbors[0].entity_id, "alpha");
        assert!(!resp_excl.neighbors.iter().any(|n| n.entity_id == "prin"));

        let req_incl = NetworkRequest {
            limit: 1,
            include_principal: true,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp_incl =
            load_entity_network(&root, "self", &req_incl, Some("prin"), ATTENDANCE).unwrap();
        assert_eq!(resp_incl.total_neighbors, 3);
        assert_eq!(resp_incl.neighbors.len(), 1);
        assert_eq!(resp_incl.neighbors[0].entity_id, "prin");
        cleanup(root);
    }

    // 3. Evidence window and name outside the cap.
    {
        let mut e1 = SeedEdge::new("self", "solo", "works-with", Some("20260501"), "e1");
        e1.dst_name = Some("Canonical");
        let root = seed(
            "evidence-window",
            &[
                SeedEdge::new("self", "solo", "works-with", Some("20260506"), "e6"),
                SeedEdge::new("self", "solo", "works-with", Some("20260505"), "e5"),
                SeedEdge::new("self", "solo", "works-with", Some("20260504"), "e4"),
                SeedEdge::new("self", "solo", "works-with", Some("20260503"), "e3"),
                SeedEdge::new("self", "solo", "works-with", Some("20260502"), "e2"),
                e1,
            ],
        );

        let req5 = NetworkRequest {
            evidence_limit: 5,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp5 = load_entity_network(&root, "self", &req5, None, ATTENDANCE).unwrap();
        assert_eq!(resp5.neighbors.len(), 1);
        assert_eq!(resp5.neighbors[0].name.as_deref(), Some("Canonical"));
        let paths5: Vec<_> = resp5.neighbors[0]
            .evidence
            .iter()
            .map(|e| e.path.as_str())
            .collect();
        assert_eq!(paths5, vec!["e6", "e5", "e4", "e3", "e2"]);

        let req1 = NetworkRequest {
            evidence_limit: 1,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp1 = load_entity_network(&root, "self", &req1, None, ATTENDANCE).unwrap();
        assert_eq!(resp1.neighbors[0].name.as_deref(), Some("Canonical"));
        let paths1: Vec<_> = resp1.neighbors[0]
            .evidence
            .iter()
            .map(|e| e.path.as_str())
            .collect();
        assert_eq!(paths1, vec!["e6"]);

        let req0 = NetworkRequest {
            evidence_limit: 0,
            reference_day: Some("20260530".to_string()),
            ..NetworkRequest::default()
        };
        let resp0 = load_entity_network(&root, "self", &req0, None, ATTENDANCE).unwrap();
        assert_eq!(resp0.neighbors[0].name.as_deref(), Some("Canonical"));
        assert!(resp0.neighbors[0].evidence.is_empty());
        cleanup(root);
    }

    // 4. Combined filters drop higher peers, and kept peer's name and evidence ignore non-matching rows.
    {
        let mut hi_future = SeedEdge::new(
            "self",
            "hi-future",
            "works-with",
            Some("20270101"),
            "hi-future",
        );
        hi_future.weight = 100;
        let mut hi_kind =
            SeedEdge::new("self", "hi-kind", "spoke-with", Some("20260510"), "hi-kind");
        hi_kind.weight = 100;
        let mut hi_facet = SeedEdge::new(
            "self",
            "hi-facet",
            "works-with",
            Some("20260510"),
            "hi-facet",
        );
        hi_facet.facet = "other";
        hi_facet.weight = 100;
        let mut hi_early = SeedEdge::new(
            "self",
            "hi-early",
            "works-with",
            Some("20260101"),
            "hi-early",
        );
        hi_early.weight = 100;
        let mut hi_late =
            SeedEdge::new("self", "hi-late", "works-with", Some("20260615"), "hi-late");
        hi_late.weight = 100;

        let mut kept_match = SeedEdge::new("self", "kept", "works-with", Some("20260510"), "kept");
        kept_match.dst_name = Some("Kept");
        let mut kept_future = SeedEdge::new(
            "self",
            "kept",
            "works-with",
            Some("20270101"),
            "kept-future",
        );
        kept_future.dst_name = Some("Future");
        let mut kept_late =
            SeedEdge::new("self", "kept", "works-with", Some("20260615"), "kept-late");
        kept_late.dst_name = Some("AfterTo");
        let mut kept_kind = SeedEdge::new(
            "self",
            "kept",
            "attended-with",
            Some("20260520"),
            "kept-kind",
        );
        kept_kind.dst_name = Some("WrongKind");
        let mut kept_facet =
            SeedEdge::new("self", "kept", "works-with", Some("20260518"), "kept-facet");
        kept_facet.facet = "other";
        kept_facet.dst_name = Some("WrongFacet");
        let mut kept_early =
            SeedEdge::new("self", "kept", "works-with", Some("20260401"), "kept-early");
        kept_early.dst_name = Some("BeforeFrom");

        let root = seed(
            "combined-filters",
            &[
                hi_future,
                hi_kind,
                hi_facet,
                hi_early,
                hi_late,
                kept_match,
                kept_future,
                kept_late,
                kept_kind,
                kept_facet,
                kept_early,
            ],
        );

        let req = NetworkRequest {
            filters: EdgeFilters {
                kinds: Some(vec!["works-with".to_string()]),
                facet: Some("work".to_string()),
                day_from: Some("20260501".to_string()),
                day_to: Some("20260530".to_string()),
            },
            limit: 25,
            evidence_limit: 5,
            reference_day: Some("20260620".to_string()),
            ..NetworkRequest::default()
        };
        let resp = load_entity_network(&root, "self", &req, None, ATTENDANCE).unwrap();
        assert_eq!(resp.total_neighbors, 1);
        assert_eq!(resp.neighbors.len(), 1);
        let neighbor = &resp.neighbors[0];
        assert_eq!(neighbor.entity_id, "kept");
        assert_eq!(neighbor.name.as_deref(), Some("Kept"));
        let paths: Vec<_> = neighbor.evidence.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(paths, vec!["kept"]);
        let expected_score = 4.0 * (-41.0 * std::f64::consts::LN_2 / 90.0).exp();
        assert!((neighbor.score - expected_score).abs() < 1e-12);
        cleanup(root);
    }
}

fn sunstone_aliases() -> EdgeAliases {
    let mut aliases = EdgeAliases::default();
    aliases.insert("sunstone", "solstone", Some("Solstone".to_string()));
    aliases
}

/// Rows extracted before `sunstone` was merged into `solstone`, plus one after.
fn merged_rows() -> Vec<SeedEdge<'static>> {
    let mut old_alice = SeedEdge::new("sunstone", "alice", "works-with", Some("20260101"), "p1");
    old_alice.src_name = Some("Sunstone");
    old_alice.dst_name = Some("Alice");
    let mut alice_old = SeedEdge::new("alice", "sunstone", "knows", Some("20260102"), "p2");
    alice_old.src_name = Some("Alice");
    alice_old.dst_name = Some("Sunstone");
    alice_old.directed = 1;
    let mut new_bob = SeedEdge::new("solstone", "bob", "works-with", Some("20260103"), "p3");
    new_bob.src_name = Some("Solstone");
    new_bob.dst_name = Some("Bob");
    // Between the two names for one entity: an alias-made self-edge.
    let between = SeedEdge::new("sunstone", "solstone", "works-with", Some("20260104"), "p4");
    vec![old_alice, alice_old, new_bob, between]
}

#[test]
fn merged_rows_combine_under_the_survivor() {
    let root = seed("alias-network", &merged_rows());
    let aliases = sunstone_aliases();
    let request = default_network("20260110");

    let survivor =
        crate::load_entity_network(&root, "solstone", &request, None, ATTENDANCE, &aliases)
            .unwrap();
    let peers: Vec<_> = survivor
        .neighbors
        .iter()
        .map(|n| (n.entity_id.as_str(), n.count))
        .collect();
    assert_eq!(peers, vec![("alice", 2), ("bob", 1)]);
    let alice = &survivor.neighbors[0];
    assert_eq!(alice.name.as_deref(), Some("Alice"));
    assert_eq!((alice.directed.out, alice.directed.r#in), (0, 1));

    let from_alice =
        crate::load_entity_network(&root, "alice", &request, None, ATTENDANCE, &aliases).unwrap();
    assert_eq!(from_alice.total_neighbors, 1);
    assert_eq!(from_alice.neighbors[0].entity_id, "solstone");
    assert_eq!(from_alice.neighbors[0].count, 2);
    // The newest row still says "Sunstone"; the label is the survivor's name.
    assert_eq!(from_alice.neighbors[0].name.as_deref(), Some("Solstone"));

    // Asking for the merged id reads the survivor's connections.
    let merged =
        crate::load_entity_network(&root, "sunstone", &request, None, ATTENDANCE, &aliases)
            .unwrap();
    assert_eq!(merged.entity_id, "sunstone");
    assert_eq!(merged.neighbors, survivor.neighbors);

    // Read as stored, the old rows stay under their own id.
    let stored = load_entity_network(&root, "solstone", &request, None, ATTENDANCE).unwrap();
    let stored_peers: Vec<_> = stored
        .neighbors
        .iter()
        .map(|n| n.entity_id.as_str())
        .collect();
    assert_eq!(stored_peers, vec!["sunstone", "bob"]);
    cleanup(root);
}

#[test]
fn merged_evidence_carries_survivor_ids_and_names_as_seen() {
    let mut rows = merged_rows();
    // A full tie with the old row on everything but rowid.
    let mut tie = SeedEdge::new("solstone", "alice", "works-with", Some("20260101"), "p1");
    tie.src_name = Some("Solstone");
    tie.dst_name = Some("Alice");
    rows.push(tie);
    let root = seed("alias-evidence", &rows);
    let aliases = sunstone_aliases();

    let history = crate::load_edge_evidence(
        &root,
        "solstone",
        "alice",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.total, 3);
    assert_eq!(history.peer_name.as_deref(), Some("Alice"));
    let seen: Vec<_> = history
        .evidence
        .iter()
        .map(|e| {
            (
                e.src.as_str(),
                e.dst.as_str(),
                e.src_name.as_deref(),
                e.path.as_str(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        vec![
            ("alice", "solstone", Some("Alice"), "p2"),
            ("solstone", "alice", Some("Sunstone"), "p1"),
            ("solstone", "alice", Some("Solstone"), "p1"),
        ]
    );

    let reverse = crate::load_edge_evidence(
        &root,
        "alice",
        "sunstone",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(reverse.peer_id, "sunstone");
    assert_eq!(reverse.peer_name.as_deref(), Some("Solstone"));
    assert_eq!(reverse.total, 3);

    // Nothing is shown between the two names of one entity.
    let between = crate::load_edge_evidence(
        &root,
        "solstone",
        "sunstone",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(between.total, 0);
    cleanup(root);
}

#[test]
fn merged_overview_counts_each_row_once_under_the_survivor() {
    let mut rows = merged_rows();
    // A stored self-edge still counts, once.
    rows.push(SeedEdge::new(
        "solstone",
        "solstone",
        "mentioned",
        Some("20260105"),
        "p5",
    ));
    let root = seed("alias-overview", &rows);
    let aliases = sunstone_aliases();

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    assert_eq!(overview.totals.edges, 4);
    let counts: Vec<_> = overview
        .entities
        .iter()
        .map(|e| (e.entity_id.as_str(), e.count, e.name.as_deref()))
        .collect();
    assert_eq!(
        counts,
        vec![
            ("solstone", 4, Some("Solstone")),
            ("alice", 2, Some("Alice")),
            ("bob", 1, Some("Bob")),
        ]
    );
    assert_eq!(overview.totals.entities, 3);

    let stored =
        load_network_overview(&root, &default_overview("20260110"), ATTENDANCE, &|_| None).unwrap();
    assert_eq!(stored.totals.edges, 5);
    assert!(stored.entities.iter().any(|e| e.entity_id == "sunstone"));
    cleanup(root);
}

#[test]
fn an_alias_for_unrelated_ids_changes_nothing() {
    let root = seed("alias-unrelated", &merged_rows());
    let mut aliases = EdgeAliases::default();
    aliases.insert("nobody", "noone", None);
    aliases.insert("same", "same", None);
    assert_eq!(aliases.len(), 1);
    let request = default_network("20260110");
    for id in ["solstone", "sunstone", "alice"] {
        assert_eq!(
            crate::load_entity_network(&root, id, &request, None, ATTENDANCE, &aliases).unwrap(),
            load_entity_network(&root, id, &request, None, ATTENDANCE).unwrap()
        );
    }
    assert_eq!(
        crate::load_network_overview(
            &root,
            &default_overview("20260110"),
            ATTENDANCE,
            &|_| None,
            &aliases
        )
        .unwrap(),
        load_network_overview(&root, &default_overview("20260110"), ATTENDANCE, &|_| None).unwrap()
    );
    cleanup(root);
}

#[test]
fn leftover_edge_repair_files_are_ignored() {
    let root = seed(
        "leftover-repair",
        &[SeedEdge::new(
            "alice",
            "bob",
            "works-with",
            Some("20260101"),
            "seed",
        )],
    );
    for dir in ["jobs", "progress", "failures"] {
        let dir = root.join("health/entity-edge-repair").join(dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("merge-m1.json"), b"{}").unwrap();
    }
    let network = load_entity_network(
        &root,
        "alice",
        &default_network("20260102"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    assert_eq!(network.total_neighbors, 1);
    assert!(!json_keys(&network).contains("edge_repair_state"));
    let history =
        load_edge_evidence(&root, "alice", "bob", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(history.total, 1);
    let overview =
        load_network_overview(&root, &default_overview("20260102"), ATTENDANCE, &|_| None).unwrap();
    assert_eq!(overview.totals.edges, 1);
    cleanup(root);
}

fn many_aliases(count: usize) -> EdgeAliases {
    let mut aliases = sunstone_aliases();
    for i in 0..count {
        aliases.insert(&format!("old{i}"), &format!("hub{}", i % 50), None);
    }
    aliases
}

#[test]
fn thousands_of_merges_leave_every_read_working_and_unchanged() {
    let root = seed("alias-scale", &merged_rows());
    let few = sunstone_aliases();
    let many = many_aliases(3000);
    let request = default_network("20260110");
    for id in ["solstone", "alice", "bob"] {
        assert_eq!(
            crate::load_entity_network(&root, id, &request, None, ATTENDANCE, &many).unwrap(),
            crate::load_entity_network(&root, id, &request, None, ATTENDANCE, &few).unwrap(),
            "{id}"
        );
    }
    assert_eq!(
        crate::load_edge_evidence(
            &root,
            "solstone",
            "alice",
            &EdgeEvidenceRequest::default(),
            ATTENDANCE,
            &many
        )
        .unwrap(),
        crate::load_edge_evidence(
            &root,
            "solstone",
            "alice",
            &EdgeEvidenceRequest::default(),
            ATTENDANCE,
            &few
        )
        .unwrap()
    );
    let overview = |aliases: &EdgeAliases| {
        crate::load_network_overview(
            &root,
            &default_overview("20260110"),
            ATTENDANCE,
            &|_| None,
            aliases,
        )
        .unwrap()
    };
    assert_eq!(overview(&many), overview(&few));
    cleanup(root);
}

#[test]
fn filters_apply_to_merged_rows_like_any_other() {
    let root = seed("alias-filters", &merged_rows());
    let aliases = sunstone_aliases();
    let request = NetworkRequest {
        filters: EdgeFilters {
            kinds: Some(vec!["knows".to_string()]),
            day_from: Some("20260102".to_string()),
            day_to: Some("20260102".to_string()),
            facet: Some("work".to_string()),
        },
        ..default_network("20260110")
    };
    let network =
        crate::load_entity_network(&root, "solstone", &request, None, ATTENDANCE, &aliases)
            .unwrap();
    assert_eq!(network.total_neighbors, 1);
    assert_eq!(network.neighbors[0].entity_id, "alice");
    assert_eq!(network.neighbors[0].count, 1);
    assert_eq!(
        (
            network.neighbors[0].directed.out,
            network.neighbors[0].directed.r#in
        ),
        (0, 1)
    );
    cleanup(root);
}

#[test]
fn a_principal_merged_away_is_still_excluded_under_its_survivor() {
    let mut to_me = SeedEdge::new("alice", "me_old", "works-with", Some("20260101"), "p1");
    to_me.dst_name = Some("Me");
    let root = seed(
        "alias-principal",
        &[
            to_me,
            SeedEdge::new("alice", "bob", "works-with", Some("20260102"), "p2"),
        ],
    );
    let mut aliases = EdgeAliases::default();
    aliases.insert("me_old", "me", Some("Me".to_string()));
    let request = default_network("20260110");
    let hidden =
        crate::load_entity_network(&root, "alice", &request, Some("me"), ATTENDANCE, &aliases)
            .unwrap();
    let ids: Vec<_> = hidden
        .neighbors
        .iter()
        .map(|n| n.entity_id.as_str())
        .collect();
    assert_eq!(ids, vec!["bob"]);
    let shown = crate::load_entity_network(
        &root,
        "alice",
        &NetworkRequest {
            include_principal: true,
            ..request
        },
        Some("me"),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    let ids: Vec<_> = shown
        .neighbors
        .iter()
        .map(|n| n.entity_id.as_str())
        .collect();
    assert_eq!(ids, vec!["bob", "me"]);
    cleanup(root);
}

#[test]
fn several_merged_ids_on_both_sides_of_a_pair_combine() {
    let root = seed(
        "alias-both-sides",
        &[
            SeedEdge::new("a1", "b1", "works-with", Some("20260101"), "p1"),
            SeedEdge::new("b2", "a2", "works-with", Some("20260102"), "p2"),
            SeedEdge::new("a", "b", "works-with", Some("20260103"), "p3"),
            SeedEdge::new("a1", "a2", "works-with", Some("20260104"), "p4"),
        ],
    );
    let mut aliases = EdgeAliases::default();
    for (raw, canonical) in [("a1", "a"), ("a2", "a"), ("b1", "b"), ("b2", "b")] {
        aliases.insert(raw, canonical, Some(canonical.to_uppercase()));
    }
    let history = crate::load_edge_evidence(
        &root,
        "a",
        "b",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.total, 3);
    assert_eq!(history.peer_name.as_deref(), Some("B"));
    let network = crate::load_entity_network(
        &root,
        "a",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(network.total_neighbors, 1);
    assert_eq!(network.neighbors[0].count, 3);
    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    assert_eq!(overview.totals.edges, 3);
    cleanup(root);
}

#[test]
fn retired_edge_kinds_survive_in_store_and_complete_reads() {
    let root = seed(
        "retired-kinds",
        &[
            SeedEdge::new("self", "other", "committed-to", Some("20260530"), "p1"),
            SeedEdge::new("self", "other", "decided-with", Some("20260530"), "p2"),
            SeedEdge::new("self", "other", "works-with", Some("20260530"), "p3"),
        ],
    );

    let evidence =
        load_edge_evidence(&root, "self", "other", &EdgeEvidenceRequest::default()).unwrap();
    assert_eq!(evidence.evidence.len(), 3);

    let network = load_entity_network(
        &root,
        "self",
        &default_network("20260530"),
        None,
        ATTENDANCE,
    )
    .unwrap();
    assert_eq!(network.neighbors.len(), 1);
    assert_eq!(network.neighbors[0].entity_id, "other");
    assert_eq!(network.neighbors[0].kinds.len(), 1);
    assert!(network.neighbors[0].kinds.contains_key("works-with"));

    let overview =
        load_network_overview(&root, &default_overview("20260530"), ATTENDANCE, &|_| None).unwrap();
    assert_eq!(overview.entities.len(), 2);

    cleanup(root);
}

#[test]
fn connections_fallback_to_registry_name_when_unmerged_and_edges_have_no_names() {
    let root = seed(
        "fallback-unmerged",
        &[SeedEdge::new(
            "me",
            "angela",
            "scheduled-with",
            Some("20260105"),
            "p1",
        )],
    );
    let mut aliases = EdgeAliases::default();
    aliases.set_entity_names([("angela".to_string(), "Nurse Angela".to_string())]);

    let network = crate::load_entity_network(
        &root,
        "me",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(network.neighbors[0].name.as_deref(), Some("Nurse Angela"));

    let history = crate::load_edge_evidence(
        &root,
        "me",
        "angela",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.peer_name.as_deref(), Some("Nurse Angela"));

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let peer = overview
        .entities
        .iter()
        .find(|e| e.entity_id == "angela")
        .expect("peer");
    assert_eq!(peer.name.as_deref(), Some("Nurse Angela"));

    cleanup(root);
}

#[test]
fn connections_fallback_to_registry_name_when_other_merges_exist_but_peer_is_unmerged() {
    let root = seed(
        "fallback-other-merges",
        &[SeedEdge::new(
            "me",
            "angela",
            "scheduled-with",
            Some("20260105"),
            "p1",
        )],
    );
    let mut aliases = EdgeAliases::default();
    aliases.insert("other_raw", "other_canonical", Some("Other Person".into()));
    aliases.set_entity_names([("angela".to_string(), "Nurse Angela".to_string())]);

    let network = crate::load_entity_network(
        &root,
        "me",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(network.neighbors[0].name.as_deref(), Some("Nurse Angela"));

    let history = crate::load_edge_evidence(
        &root,
        "me",
        "angela",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.peer_name.as_deref(), Some("Nurse Angela"));

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let peer = overview
        .entities
        .iter()
        .find(|e| e.entity_id == "angela")
        .expect("peer");
    assert_eq!(peer.name.as_deref(), Some("Nurse Angela"));

    cleanup(root);
}

#[test]
fn an_entity_is_listed_by_its_name_now_and_by_the_stored_one_without_an_entity() {
    let mut angela = SeedEdge::new("me", "angela", "scheduled-with", Some("20260105"), "p1");
    angela.dst_name = Some("Stored Name");
    let mut gone = SeedEdge::new("me", "gone", "scheduled-with", Some("20260105"), "p2");
    gone.dst_name = Some("Gone Name");
    let root = seed("name-now-over-stored", &[angela, gone]);
    let mut aliases = EdgeAliases::default();
    aliases.set_entity_names([("angela".to_string(), "Name Now".to_string())]);

    let network = crate::load_entity_network(
        &root,
        "me",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    for (id, name) in [("angela", "Name Now"), ("gone", "Gone Name")] {
        let neighbor = network.neighbors.iter().find(|row| row.entity_id == id);
        assert_eq!(neighbor.unwrap().name.as_deref(), Some(name));
        let listed = overview.entities.iter().find(|row| row.entity_id == id);
        assert_eq!(listed.unwrap().name.as_deref(), Some(name));
        let history = crate::load_edge_evidence(
            &root,
            "me",
            id,
            &EdgeEvidenceRequest::default(),
            ATTENDANCE,
            &aliases,
        )
        .unwrap();
        assert_eq!(history.peer_name.as_deref(), Some(name));
    }

    cleanup(root);
}

#[test]
fn no_names_configured_yields_none() {
    let root = seed(
        "no-names-none",
        &[SeedEdge::new(
            "me",
            "angela",
            "scheduled-with",
            Some("20260105"),
            "p1",
        )],
    );
    let aliases = EdgeAliases::default();

    let network = crate::load_entity_network(
        &root,
        "me",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(network.neighbors[0].name, None);

    let history = crate::load_edge_evidence(
        &root,
        "me",
        "angela",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.peer_name, None);

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let peer = overview
        .entities
        .iter()
        .find(|e| e.entity_id == "angela")
        .expect("peer");
    assert_eq!(peer.name, None);

    cleanup(root);
}

#[test]
fn survivor_name_overrides_both_stored_edge_name_and_registry_name() {
    let mut edge = SeedEdge::new("me", "ada_old", "scheduled-with", Some("20260105"), "p1");
    edge.dst_name = Some("Stored Name");
    let root = seed("survivor-overrides-both", &[edge]);
    let mut aliases = EdgeAliases::default();
    aliases.insert("ada_old", "ada", Some("Survivor Name".into()));
    aliases.set_entity_names([
        ("ada".to_string(), "Registry Name".to_string()),
        ("ada_old".to_string(), "Registry Name".to_string()),
    ]);

    let network = crate::load_entity_network(
        &root,
        "me",
        &default_network("20260110"),
        None,
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(network.neighbors[0].entity_id, "ada");
    assert_eq!(network.neighbors[0].name.as_deref(), Some("Survivor Name"));

    let history = crate::load_edge_evidence(
        &root,
        "me",
        "ada_old",
        &EdgeEvidenceRequest::default(),
        ATTENDANCE,
        &aliases,
    )
    .unwrap();
    assert_eq!(history.peer_name.as_deref(), Some("Survivor Name"));

    let overview = crate::load_network_overview(
        &root,
        &default_overview("20260110"),
        ATTENDANCE,
        &|_| None,
        &aliases,
    )
    .unwrap();
    let peer = overview
        .entities
        .iter()
        .find(|e| e.entity_id == "ada")
        .expect("peer");
    assert_eq!(peer.name.as_deref(), Some("Survivor Name"));

    cleanup(root);
}

#[test]
fn speaker_connections_are_served_as_indexed() {
    // The scan re-indexes a speaker label file when its recording's evidence
    // changes; readers serve the rows the index holds, stamped or not, current
    // or not, until it does.
    let root = root("speaker-edges-as-stored");
    let stale = "20261120/watch/090000_300/talents/speaker_labels.json";
    let file = root.join("chronicle").join(stale);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(
        &file,
        r#"{"labels":[{"sentence_id":1,"speaker":null,"candidate":"guest","method":"acoustic","confidence":"medium","attribution_policy":2}]}"#,
    )
    .unwrap();
    let unstamped = "20261121/watch/090000_300/talents/speaker_labels.json";
    let stored = open_index(&root).unwrap();
    for rel in [stale, unstamped] {
        stored.execute("INSERT INTO edges(src,dst,kind,directed,source,path,weight) VALUES('owner','guest','spoke-with',0,'speaker',?,1)",[rel]).unwrap();
        stored
            .execute("INSERT INTO edge_files(path,mtime) VALUES(?,1)", [rel])
            .unwrap();
    }
    stored
        .execute(
            "INSERT INTO speaker_edge_inputs VALUES(?,?)",
            params![stale, "a fingerprint the recording no longer has"],
        )
        .unwrap();
    let served = |rel: &str| {
        open_edges_reader(&root)
            .unwrap()
            .query_row(
                "SELECT count(*) FROM edges WHERE path=? AND src='owner' AND dst='guest' AND kind='spoke-with'",
                [rel],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
    };
    assert_eq!(served(stale), 1);
    assert_eq!(served(unstamped), 1);
    drop(stored);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn activity_connections_are_served_as_indexed_through_speaker_changes() {
    let root = root("activity-edges-as-stored");
    let segment = root.join("chronicle/20261120/watch/090000_300");
    fs::create_dir_all(segment.join("talents")).unwrap();
    fs::write(
        segment.join("audio.jsonl"),
        r#"{"start":"00:00:01","text":"I will send the report."}"#,
    )
    .unwrap();
    let labels = segment.join("talents/speaker_labels.json");
    let matched = serde_json::json!({"sentence_id":1,"speaker":"ada","method":"acoustic","confidence":"high","attribution_policy":2});
    let independent = "facets/work/activities/20261120.jsonl";
    let activity = root.join(independent);
    fs::create_dir_all(activity.parent().unwrap()).unwrap();
    // Written before attribution named anyone in the recording.
    fs::write(&activity,r#"{"id":"call","title":"Call with Ada","stream":"watch","segments":["090000_300"],"created_at":42,"relations":[{"from_entity_id":"ada","to_entity_id":"bob","kind":"knows","note":"Ada mentioned Bob"}]}"#).unwrap();
    solstone_core_indexer_store::scan::rescan_file(&root, std::path::Path::new(independent))
        .unwrap();
    let stored = open_index(&root).unwrap();
    let visible = || {
        open_edges_reader(&root)
            .unwrap()
            .query_row(
                "SELECT count(*) FROM edges WHERE path=?",
                [independent],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
    };
    assert_eq!(visible(), 1);
    type Change<'a> = (&'a str, Box<dyn Fn() + 'a>);
    let changes: [Change; 5] = [
        (
            "Ada matched on line 1",
            Box::new(|| {
                fs::write(
                    &labels,
                    serde_json::json!({"attribution_policy":2,"labels":[matched.clone()]})
                        .to_string(),
                )
                .unwrap();
            }),
        ),
        (
            "a suggestion",
            Box::new(|| {
                fs::write(&labels, serde_json::json!({"attribution_policy":2,"labels":[matched.clone(),{"sentence_id":2,"speaker":null,"candidate":"bob","method":"acoustic","confidence":"medium","attribution_policy":2}]}).to_string()).unwrap();
            }),
        ),
        (
            "a metadata rewrite",
            Box::new(|| {
                fs::write(&labels, serde_json::json!({"labels":[matched.clone()],"attribution_policy":2,"generated_at":"2026-11-20T00:00:00Z"}).to_string()).unwrap();
            }),
        ),
        (
            "an owner answer",
            Box::new(|| {
                fs::write(
                    segment.join("talents/owner_line_labels.json"),
                    serde_json::json!({"version":1,"entries":[{"source":"audio","sentence_id":1,"start":"00:00:01","text_sha256":"0","speaker":"ada","set_at":"2026-11-20T00:00:00Z"}]}).to_string(),
                )
                .unwrap();
            }),
        ),
        (
            "line 1 demoted",
            Box::new(|| {
                fs::write(&labels, serde_json::json!({"attribution_policy":2,"labels":[{"sentence_id":1,"speaker":null,"candidate":"ada","method":"acoustic","confidence":"medium","attribution_policy":2}]}).to_string()).unwrap();
            }),
        ),
    ];
    for (change, apply) in changes {
        apply();
        assert_eq!(visible(), 1, "{change}");
        // Neither the speaker tier marker nor a pending refresh gates them.
        stored
            .execute(
                "DELETE FROM edge_files WHERE path='edges:speaker-tiers'",
                [],
            )
            .unwrap();
        assert_eq!(visible(), 1, "{change}: before the tier marker");
        stored
            .execute(
                "INSERT INTO edge_files(path,mtime) VALUES('edges:speaker-tiers',1)",
                [],
            )
            .unwrap();
        stored
            .execute("UPDATE edge_files SET mtime=-1 WHERE path=?", [independent])
            .unwrap();
        assert_eq!(visible(), 1, "{change}: awaiting refresh");
        // A rescan leaves the file's connections as its bytes give them.
        stored
            .execute("UPDATE edge_files SET mtime=0 WHERE path=?", [independent])
            .unwrap();
        solstone_core_indexer_store::scan::rescan_file(&root, std::path::Path::new(independent))
            .unwrap();
        assert_eq!(visible(), 1, "{change}: rescanned");
    }
    drop(stored);
    fs::remove_dir_all(root).unwrap();
}
